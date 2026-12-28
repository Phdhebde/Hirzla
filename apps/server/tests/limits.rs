//! Connection bounds of `hirzlad` (ADR 0051, internal review R1): ceilings per source and in
//! total, refused at once before any TLS work; total handshake deadline; deadline to
//! authenticate on the device port. Frame ceiling before authentication, quota of
//! attachment chunks per locker and exclusive use of the data directory (ADR 0093,
//! internal review R12, R14 and R15).

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::panic, missing_docs)]

mod common;

use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{init_data, Pki, Server, R, SERVER_NAME};
use hirzla_access::Role;
use hirzla_server::client::{Client, NetError};
use hirzla_server::net::{Limits, PREAUTH_MAX_FRAME};
use hirzla_server::proto::{self, code, kind, Auth, Hello, Message, PutChunk, MAX_FRAME};
use hirzla_sync::net::client::connect_tls;
use hirzla_sync::testing::TestMember;
use hirzla_sync::AccessAuthorizer;
use hirzla_vault::model::Id16;
use hirzla_vault::secret::{Field, FieldValue, SecretEdit, SecretType};

/// What a read on a connection says within `wait`.
#[derive(Debug, PartialEq, Eq)]
enum Fate {
    /// Still open: nothing to read, no close.
    Open,
    /// Closed by the server (end of stream or reset).
    Closed,
}

/// Reads once from `s`, whose underlying socket must already carry the read
/// timeout: on Windows a timeout set on a `try_clone` does not apply to the
/// original handle.
fn fate(s: &mut impl Read) -> Fate {
    let mut b = [0u8; 64];
    match s.read(&mut b) {
        Ok(0) => Fate::Closed,
        Ok(n) => panic!("unexpected {n} bytes"),
        Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => Fate::Open,
        Err(_) => Fate::Closed,
    }
}

fn raw(addr: SocketAddr) -> TcpStream {
    TcpStream::connect(addr).unwrap()
}

fn fate_raw(t: &mut TcpStream, wait: Duration) -> Fate {
    t.set_read_timeout(Some(wait)).unwrap();
    fate(t)
}

fn server(device: Limits, admin: Limits) -> (tempfile::TempDir, Server) {
    let tmp = tempfile::tempdir().unwrap();
    let data = init_data(&tmp.path().join("data"));
    let pki = Pki::new(tmp.path());
    let s = Server::start_with_limits(pki, &data, device, admin);
    (tmp, s)
}

/// Lets the accept loop (polling every 50 ms) take the pending connections.
fn settle() {
    std::thread::sleep(Duration::from_millis(300));
}

#[test]
fn ceiling_per_source_refuses_at_once_and_frees_on_close() {
    let device = Limits {
        max_connections: 64,
        max_per_source: 2,
        ..Limits::DEVICE
    };
    let (_tmp, s) = server(device, Limits::ADMIN);
    let addr = s.running.addr;
    let mut a = raw(addr);
    let mut b = raw(addr);
    settle();
    let mut c = raw(addr);
    let t = Instant::now();
    assert_eq!(fate_raw(&mut c, Duration::from_secs(5)), Fate::Closed);
    assert!(t.elapsed() < Duration::from_secs(2), "refused at once");
    assert_eq!(fate_raw(&mut a, Duration::from_millis(200)), Fate::Open);
    assert_eq!(fate_raw(&mut b, Duration::from_millis(200)), Fate::Open);
    drop(a);
    settle();
    let mut d = raw(addr);
    settle();
    assert_eq!(fate_raw(&mut d, Duration::from_millis(300)), Fate::Open);
    // The administration port has its own count.
    s.admin().status().unwrap();
}

#[test]
fn global_ceiling_refuses_beyond_it() {
    let device = Limits {
        max_connections: 3,
        max_per_source: 100,
        ..Limits::DEVICE
    };
    let (_tmp, s) = server(device, Limits::ADMIN);
    let addr = s.running.addr;
    let mut held: Vec<TcpStream> = (0..3).map(|_| raw(addr)).collect();
    settle();
    let mut over = raw(addr);
    assert_eq!(fate_raw(&mut over, Duration::from_secs(5)), Fate::Closed);
    for h in &mut held {
        assert_eq!(fate_raw(h, Duration::from_millis(100)), Fate::Open);
    }
}

#[test]
fn silent_handshake_is_cut_at_its_deadline() {
    let fast = Limits {
        handshake_timeout: Duration::from_millis(500),
        ..Limits::DEVICE
    };
    let admin = Limits {
        handshake_timeout: Duration::from_millis(500),
        ..Limits::ADMIN
    };
    let (_tmp, s) = server(fast, admin);
    for addr in [s.running.addr, s.running.admin_addr] {
        let mut t = raw(addr);
        let start = Instant::now();
        assert_eq!(fate_raw(&mut t, Duration::from_secs(5)), Fate::Closed);
        let e = start.elapsed();
        assert!(e >= Duration::from_millis(400), "{e:?}");
        assert!(e < Duration::from_secs(4), "{e:?}");
    }
}

#[test]
fn device_that_does_not_authenticate_is_closed() {
    let device = Limits {
        auth_timeout: Duration::from_millis(600),
        ..Limits::DEVICE
    };
    let (_tmp, s) = server(device, Limits::ADMIN);
    // A complete TLS handshake, then nothing: no `Hello`, no `Auth`.
    let mut tls = connect_tls(s.running.addr, SERVER_NAME, &s.device_tls).unwrap();
    tls.sock
        .set_read_timeout(Some(Duration::from_millis(200)))
        .unwrap();
    assert_eq!(fate(&mut tls), Fate::Open);
    tls.sock
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    assert_eq!(fate(&mut tls), Fate::Closed);
}

#[test]
fn zero_ceiling_is_a_configuration_error() {
    let tmp = tempfile::tempdir().unwrap();
    let data = init_data(&tmp.path().join("data"));
    let pki = Pki::new(tmp.path());
    let config = common::config(&pki, &data);
    let zero = Limits {
        max_per_source: 0,
        ..Limits::DEVICE
    };
    assert!(hirzla_server::net::start_with_limits(config, zero, Limits::ADMIN).is_err());
}

/// A `Hello`, then a length prefix above the ceiling before authentication: the server cuts
/// the connection without waiting for the body. A prefix at the ceiling is waited for.
#[test]
fn a_large_frame_before_auth_cuts_the_connection() {
    let (_tmp, s) = server(Limits::DEVICE, Limits::ADMIN);
    let device = TestMember::new().device();
    let hello = Hello {
        versions: vec![proto::VERSION],
        member: device.member_id(),
        device: device.device_id(),
        nonce: [7; 32],
    };
    let hello = Message::new(kind::HELLO, 1, hello.to_value());

    for (len, expected) in [
        (PREAUTH_MAX_FRAME + 1, Fate::Closed),
        (MAX_FRAME, Fate::Closed),
        (PREAUTH_MAX_FRAME, Fate::Open),
    ] {
        let mut tls = connect_tls(s.running.addr, SERVER_NAME, &s.device_tls).unwrap();
        proto::write_message(&mut tls, &hello).unwrap();
        let ack = proto::read_message(&mut tls).unwrap();
        assert_eq!(ack.kind, kind::HELLO_ACK);
        // Everything the socket needs is set before the bytes leave, and they leave in one
        // write: the server may cut at once, and macOS then refuses the option (`EINVAL`).
        tls.sock
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let len = u32::try_from(len).unwrap();
        let mut sent = len.to_be_bytes().to_vec();
        sent.extend_from_slice(&[0xa0; 1024]);
        tls.write_all(&sent).unwrap();
        tls.flush().unwrap();
        assert_eq!(fate(&mut tls), expected, "frame of {len} bytes");
    }
}

/// The ceiling before authentication leaves room for the largest message allowed then:
/// `Auth` with its certificate.
#[test]
fn the_ceiling_before_auth_holds_an_auth_with_its_certificate() {
    let device = TestMember::new().device();
    let auth = Auth {
        sig: device.sign_session(&[1; 200]).unwrap(),
        cert: Some(device.cert().clone()),
    };
    let frame = Message::new(kind::AUTH, u64::MAX, auth.to_value())
        .to_frame()
        .unwrap();
    assert!(
        frame.len() * 3 <= PREAUTH_MAX_FRAME,
        "{} bytes leave too little margin",
        frame.len()
    );
}

fn edit(password: &str) -> SecretEdit {
    SecretEdit {
        set: vec![
            (Field::Title, FieldValue::text("Routeur")),
            (Field::Password, FieldValue::text(password)),
        ],
        ..SecretEdit::default()
    }
}

fn refusal(r: Result<Message, NetError>) -> u64 {
    match r {
        Err(NetError::Refused(c)) => c,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// Size of a test chunk: above the frame ceiling before authentication, so that an
/// authenticated session is seen to take the full frame size.
const CHUNK: usize = 96 * 1024;

fn put(locker: &Id16, attachment: &Id16, chunk: u64, chunks: u64) -> hirzla_vault::cbor::Value {
    PutChunk {
        locker: *locker,
        attachment: *attachment,
        chunk,
        chunks,
        sealed: vec![u8::try_from(chunk).unwrap(); CHUNK],
    }
    .to_value()
}

/// A chunk the server keeps: `PutChunk` has no answer, `Ping` proves it was processed.
fn put_ok(c: &mut Client, locker: &Id16, attachment: &Id16, chunk: u64, chunks: u64) {
    c.send(kind::PUT_CHUNK, put(locker, attachment, chunk, chunks))
        .unwrap();
    c.ping().unwrap();
}

/// A writer of a locker fills its chunk quota: the next chunk is refused with code 8, a
/// chunk announcing another total for the same attachment with code 1; the writers still
/// push operations (separate quota); the count survives a restart.
#[test]
fn attachment_chunks_are_bounded_per_locker_and_counted_again_at_restart() {
    let tmp = tempfile::tempdir().unwrap();
    let data = init_data(&tmp.path().join("data"));
    let pki_dir = tmp.path().join("pki");
    std::fs::create_dir_all(&pki_dir).unwrap();
    let server = Server::start(Pki::new(&pki_dir), &data);
    let (alice, bob) = (TestMember::new(), TestMember::new());
    server.register(&alice);
    server.register(&bob);
    let (a_dev, b_dev) = (alice.device(), bob.device());
    server.connect(&b_dev).bye().unwrap();

    let mut ac = server.connect(&a_dev);
    let mut ra = R::create_locker(Arc::clone(&a_dev), AccessAuthorizer, false, "Équipe").unwrap();
    let locker = ra.locker_id();
    let mk = ac.member_keys(&bob.id()).unwrap();
    ra.grant_with_proof(
        bob.keys.clone(),
        Role::Editor,
        mk.devices,
        None,
        mk.keylog_proof,
    )
    .unwrap();
    let mut ca = 0;
    ac.sync(&mut ra, &mut ca).unwrap();

    let quota = 3 * (CHUNK as u64 + 8);
    server
        .running
        .with_core(|c| c.set_chunk_quota_for_tests(quota))
        .unwrap();
    let mut bc = server.connect(&b_dev);
    let (a1, a2) = ([0xa1; 16], [0xa2; 16]);
    put_ok(&mut bc, &locker, &a1, 0, 2);
    // Another total for the same attachment.
    assert_eq!(
        refusal(bc.request(kind::PUT_CHUNK, put(&locker, &a1, 1, 3))),
        code::MALFORMED
    );
    put_ok(&mut bc, &locker, &a1, 1, 2);
    put_ok(&mut bc, &locker, &a2, 0, 4);
    let held = server
        .running
        .with_core(|c| c.chunk_bytes(&locker))
        .unwrap();
    assert_eq!(
        held,
        3 * CHUNK as u64,
        "the sealed bytes of each chunk, once"
    );
    // Beyond the quota.
    assert_eq!(
        refusal(bc.request(kind::PUT_CHUNK, put(&locker, &a2, 1, 4))),
        code::QUOTA
    );
    // A chunk already held is not counted twice.
    put_ok(&mut bc, &locker, &a1, 0, 2);
    // The quota of all lockers together, below that of this one.
    server
        .running
        .with_core(|c| {
            c.set_chunk_quota_for_tests(2 * quota);
            c.set_total_chunk_quota_for_tests(quota);
        })
        .unwrap();
    assert_eq!(
        refusal(bc.request(kind::PUT_CHUNK, put(&locker, &a2, 1, 4))),
        code::QUOTA
    );
    // The chunks do not take the place of the operations.
    ra.put_secret(None, SecretType::Password, edit("v0"))
        .unwrap();
    ac.sync(&mut ra, &mut ca).unwrap();
    ac.bye().unwrap();
    bc.bye().unwrap();

    let before = server.running.with_core(|c| c.state_digest()).unwrap();
    server.running.stop();
    let pki_dir = tmp.path().join("pki2");
    std::fs::create_dir_all(&pki_dir).unwrap();
    let server = Server::start(Pki::new(&pki_dir), &data);
    let (after, again) = server
        .running
        .with_core(|c| (c.state_digest(), c.chunk_bytes(&locker)))
        .unwrap();
    assert_eq!(before, after, "same state after a restart");
    assert_eq!(again, held, "the count is rebuilt from the journal");
    server
        .running
        .with_core(|c| c.set_chunk_quota_for_tests(quota))
        .unwrap();
    let mut bc = server.connect(&b_dev);
    assert_eq!(
        refusal(bc.request(kind::PUT_CHUNK, put(&locker, &a2, 1, 4))),
        code::QUOTA
    );
    let back = bc
        .request(kind::GET_CHUNK, proto::get_chunk_value(&locker, &a1, 1))
        .unwrap();
    assert_eq!(
        proto::read_blob(&back.body, MAX_FRAME).unwrap(),
        vec![1; CHUNK]
    );
}

/// Only the roles that write store chunks: a reader holds the key of an attachment and could
/// seal another content in the place of a chunk not yet sent. Another content for a rank
/// already held is refused, the first one stays (ADR 0100).
#[test]
fn a_reader_stores_no_chunk_and_a_held_chunk_is_not_replaced() {
    let tmp = tempfile::tempdir().unwrap();
    let data = init_data(&tmp.path().join("data"));
    let pki_dir = tmp.path().join("pki");
    std::fs::create_dir_all(&pki_dir).unwrap();
    let server = Server::start(Pki::new(&pki_dir), &data);
    let (alice, bob) = (TestMember::new(), TestMember::new());
    server.register(&alice);
    server.register(&bob);
    let (a_dev, b_dev) = (alice.device(), bob.device());
    server.connect(&b_dev).bye().unwrap();

    let mut ac = server.connect(&a_dev);
    let mut ra = R::create_locker(Arc::clone(&a_dev), AccessAuthorizer, false, "Équipe").unwrap();
    let locker = ra.locker_id();
    let mk = ac.member_keys(&bob.id()).unwrap();
    ra.grant_with_proof(
        bob.keys.clone(),
        Role::Reader,
        mk.devices,
        None,
        mk.keylog_proof,
    )
    .unwrap();
    let mut ca = 0;
    ac.sync(&mut ra, &mut ca).unwrap();

    let mut bc = server.connect(&b_dev);
    let att = [0xa1; 16];
    assert_eq!(
        refusal(bc.request(kind::PUT_CHUNK, put(&locker, &att, 0, 1))),
        code::ACCESS
    );
    assert_eq!(
        server
            .running
            .with_core(|c| c.chunk_bytes(&locker))
            .unwrap(),
        0
    );
    put_ok(&mut ac, &locker, &att, 0, 1);
    let other = PutChunk {
        locker,
        attachment: att,
        chunk: 0,
        chunks: 1,
        sealed: vec![0xee; CHUNK],
    };
    assert_eq!(
        refusal(ac.request(kind::PUT_CHUNK, other.to_value())),
        code::MALFORMED
    );
    // The reader still reads the chunk of the owner.
    let back = bc
        .request(kind::GET_CHUNK, proto::get_chunk_value(&locker, &att, 0))
        .unwrap();
    assert_eq!(
        proto::read_blob(&back.body, MAX_FRAME).unwrap(),
        vec![0; CHUNK]
    );
}

/// A device revoked in the key log only (`PostRevocation`, ADR 0066) is still active in the
/// locker: its open session stores no chunk any more, as it reads none.
#[test]
fn a_device_revoked_in_the_key_log_stores_no_chunk() {
    let tmp = tempfile::tempdir().unwrap();
    let data = init_data(&tmp.path().join("data"));
    let pki_dir = tmp.path().join("pki");
    std::fs::create_dir_all(&pki_dir).unwrap();
    let server = Server::start(Pki::new(&pki_dir), &data);
    let (alice, bob) = (TestMember::new(), TestMember::new());
    server.register(&alice);
    server.register(&bob);
    let (a_dev, kept, lost) = (alice.device(), bob.device(), bob.device());
    server.connect(&kept).bye().unwrap();
    server.connect(&lost).bye().unwrap();

    let mut ac = server.connect(&a_dev);
    let mut ra = R::create_locker(Arc::clone(&a_dev), AccessAuthorizer, false, "Équipe").unwrap();
    let locker = ra.locker_id();
    let mk = ac.member_keys(&bob.id()).unwrap();
    assert_eq!(mk.devices.len(), 2);
    ra.grant_with_proof(
        bob.keys.clone(),
        Role::Editor,
        mk.devices,
        None,
        mk.keylog_proof,
    )
    .unwrap();
    let mut ca = 0;
    ac.sync(&mut ra, &mut ca).unwrap();

    // The session is open before the revocation, and writes.
    let mut lc = server.connect(&lost);
    let att = [0xa2; 16];
    put_ok(&mut lc, &locker, &att, 0, 3);
    let mut kc = server.connect(&kept);
    kc.post_revocation(&bob.revoke(&lost.device_id())).unwrap();

    let held = |s: &Server| s.running.with_core(|c| c.chunk_bytes(&locker)).unwrap();
    let before = held(&server);
    assert_eq!(
        refusal(lc.request(kind::PUT_CHUNK, put(&locker, &att, 1, 3))),
        code::ACCESS
    );
    assert_eq!(held(&server), before);
    // The other device of the member still writes.
    put_ok(&mut kc, &locker, &att, 1, 3);
    assert!(held(&server) > before);
}

/// A second server on the same data directory is refused while the first runs, and starts
/// once the first has stopped (ADR 0093).
#[test]
fn a_data_directory_serves_one_process_at_a_time() {
    let tmp = tempfile::tempdir().unwrap();
    let data = init_data(&tmp.path().join("data"));
    let pki = Pki::new(tmp.path());
    let first = hirzla_server::net::start(common::config(&pki, &data)).unwrap();
    match hirzla_server::net::start(common::config(&pki, &data)) {
        Err(hirzla_server::ServerError::Config(_)) => {}
        Err(e) => panic!("expected a configuration error, got {e:?}"),
        Ok(_) => panic!("a second server started on the same directory"),
    }
    first.stop();
    hirzla_server::net::start(common::config(&pki, &data))
        .unwrap()
        .stop();
}
