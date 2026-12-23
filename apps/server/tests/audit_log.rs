//! The audit log of a running server (ADR 0102): failed authentications of one origin are
//! grouped, the file rotates, and the whole stays verifiable with the server key alone.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::panic, missing_docs)]

mod common;

use std::io::{Read, Write};
use std::net::{IpAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{init_data, Pki, Server, R};
use hirzla_audit::field::{AuthFailure, Count, DeviceId};
use hirzla_audit::{
    parse_file, verify_continuation, verify_file, Event, Keeper, Record, Report, VerifyOptions,
};
use hirzla_server::audit::AuditFileMax;
use hirzla_server::client::NetError;
use hirzla_server::net::Limits;
use hirzla_server::proto::code;
use hirzla_server::store::SealHeader;
use hirzla_sync::testing::TestMember;
use hirzla_sync::AccessAuthorizer;

const LOOPBACK: IpAddr = IpAddr::V4(std::net::Ipv4Addr::LOCALHOST);

fn events(records: &[Record]) -> Vec<Event> {
    records
        .iter()
        .filter_map(|r| match r {
            Record::Entry(e) => Some(e.event.clone()),
            _ => None,
        })
        .collect()
}

/// Every log file of a stopped server, oldest first, each verified with the server key and
/// checked to continue the one before.
fn verified_chain(data: &Path) -> Vec<(PathBuf, Vec<Record>)> {
    let key = SealHeader::read(data).unwrap().server_key;
    let mut files: Vec<PathBuf> = std::fs::read_dir(data.join("audit"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    // Follow the links: the names of files closed in the same second do not sort them.
    let mut out: Vec<(PathBuf, Vec<Record>)> = Vec::new();
    let mut previous: Option<Report> = None;
    while !files.is_empty() {
        let found = files.iter().enumerate().find_map(|(i, f)| {
            let options = VerifyOptions {
                key: &key,
                keeper: Keeper::Server,
                known: &[],
                // The current file of a server just stopped may end without checkpoint.
                allow_uncovered: f.ends_with("server.log"),
            };
            let (parsed, report) = verify_file(&std::fs::read(f).unwrap(), &options).unwrap();
            let next = match &previous {
                None => hirzla_audit::previous_log(&parsed.records).is_none(),
                Some(p) => verify_continuation(p, &parsed.records).is_ok(),
            };
            next.then_some((i, parsed.records, report))
        });
        let Some((i, records, report)) = found else {
            panic!("no file continues the previous one");
        };
        out.push((files.remove(i), records));
        previous = Some(report);
    }
    out
}

fn refused_auth(server: &Server, m: &TestMember, times: usize) {
    let device = m.device();
    for _ in 0..times {
        assert!(matches!(
            server.try_connect(&device),
            Err(NetError::Refused(c)) if c == code::AUTH
        ));
    }
}

#[test]
fn a_flood_of_failures_is_grouped_and_hides_nobody_else() {
    let tmp = tempfile::tempdir().unwrap();
    let pki = Pki::new(tmp.path());
    let data = init_data(&tmp.path().join("data"));
    // Room for every attempt below: a connection above the ceiling is closed before its
    // handshake and is not a failed login. A slow disk keeps the previous ones open while they
    // wait to be recorded.
    let admin = Limits {
        max_connections: 64,
        max_per_source: 64,
        ..Limits::ADMIN
    };
    let server = Server::start_with_limits(pki, &data, Limits::DEVICE, admin);

    let alice = TestMember::new();
    server.register(&alice);
    let e = alice.device();
    let mut ec = server.connect(&e);
    let mut personal =
        R::create_locker(Arc::clone(&e), AccessAuthorizer, true, "Personnel").unwrap();
    let mut cp = 0;
    ec.sync(&mut personal, &mut cp).unwrap();

    // Someone without an account, over and over, on both ports.
    refused_auth(&server, &TestMember::new(), 30);
    for _ in 0..20 {
        let mut t = TcpStream::connect(server.running.admin_addr).unwrap();
        t.write_all(b"not a TLS handshake at all").unwrap();
        let _ = t.read(&mut [0u8; 64]);
    }
    // From the same address, a device that proves its key but is not in the personal locker:
    // its failure is not drowned in the flood.
    let n = alice.device();
    assert!(server.try_connect(&n).is_err());

    drop(ec);
    server.running.stop();
    let chain = verified_chain(&data.dir);
    let events = events(&chain[0].1);
    let failed: Vec<_> = events
        .iter()
        .filter_map(|e| match e {
            Event::AuthenticationFailed { device, .. } => *device,
            _ => None,
        })
        .collect();
    assert_eq!(failed.len(), 8 + 1);
    let n_id = DeviceId::from_bytes(n.device_id());
    assert_eq!(failed.iter().filter(|d| **d == n_id).count(), 1);
    assert!(events.contains(&Event::AuthenticationFailed {
        device: Some(n_id),
        ip: LOOPBACK,
        reason: AuthFailure::UnknownDevice,
    }));
    assert!(events.contains(&Event::AuthenticationFailuresGrouped {
        device: None,
        ip: Some(LOOPBACK),
        count: Count(30 - 8),
    }));
    let admin_failed = events
        .iter()
        .filter(|e| matches!(e, Event::AdminLoginFailed { .. }))
        .count();
    assert_eq!(admin_failed, 8);
    assert!(events.contains(&Event::AdminLoginFailuresGrouped {
        ip: Some(LOOPBACK),
        count: Count(20 - 8),
    }));
}

/// A window that ends is recorded by itself, without anyone connecting.
#[test]
fn a_group_is_recorded_when_its_window_ends() {
    static NOW: AtomicU64 = AtomicU64::new(1_800_000_000_000);
    let tmp = tempfile::tempdir().unwrap();
    let pki = Pki::new(tmp.path());
    let data = init_data(&tmp.path().join("data"));
    let server = Server::start(pki, &data);
    server
        .running
        .with_core(|c| c.set_clock(|| NOW.load(Ordering::SeqCst)))
        .unwrap();
    refused_auth(&server, &TestMember::new(), 10);
    let grouped = || {
        let bytes = std::fs::read(data.dir.join("audit/server.log")).unwrap();
        // The server may be writing: a cut last record is not an error here.
        parse_file(&bytes).map_or(0, |p| {
            events(&p.records)
                .iter()
                .filter(|e| {
                    matches!(e, Event::AuthenticationFailuresGrouped { count, .. } if count.0 == 2)
                })
                .count()
        })
    };
    assert_eq!(grouped(), 0);
    NOW.fetch_add(10 * 60 * 1000, Ordering::SeqCst);
    let start = Instant::now();
    while grouped() == 0 {
        assert!(start.elapsed() < Duration::from_secs(20), "never recorded");
        std::thread::sleep(Duration::from_millis(100));
    }
    server.running.stop();
}

#[test]
fn the_log_rotates_and_stays_one_verifiable_chain() {
    let tmp = tempfile::tempdir().unwrap();
    let pki = Pki::new(tmp.path());
    let data = init_data(&tmp.path().join("data"));
    let small = AuditFileMax::from_bytes_for_tests(16 * 1024);
    let server = Server::start_configured(pki, &data, |c| c.audit_file_max = small);
    let alice = TestMember::new();
    server.register(&alice);
    let device = alice.device();
    for _ in 0..80 {
        server.connect(&device).bye().unwrap();
    }
    let Server { running, pki, .. } = server;
    running.stop();
    let before = verified_chain(&data.dir);
    assert!(before.len() >= 3, "{} files", before.len());
    for (path, _) in &before {
        // One record may pass the size, and the last checkpoint follows.
        assert!(std::fs::metadata(path).unwrap().len() < 28 * 1024);
    }
    let count = |chain: &[(PathBuf, Vec<Record>)]| {
        chain
            .iter()
            .flat_map(|(_, r)| events(r))
            .filter(|e| matches!(e, Event::SessionOpened { .. }))
            .count()
    };
    assert_eq!(count(&before), 80, "no event lost");

    // After a restart the chain goes on.
    let server = Server::start_configured(pki, &data, |c| c.audit_file_max = small);
    server.connect(&device).bye().unwrap();
    server.running.stop();
    assert_eq!(count(&verified_chain(&data.dir)), 81);
}
