//! Connection bounds of `hirzlad` (ADR 0051, internal review R1): ceilings per source and in
//! total, refused at once before any TLS work; total handshake deadline; deadline to
//! authenticate on the device port. Frame ceiling before authentication (ADR 0092).

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::panic, missing_docs)]

mod common;

use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::{Duration, Instant};

use common::{init_data, Pki, Server, SERVER_NAME};
use hirzla_server::net::{Limits, PREAUTH_MAX_FRAME};
use hirzla_server::proto::{self, kind, Auth, Hello, Message, MAX_FRAME};
use hirzla_sync::net::client::connect_tls;
use hirzla_sync::testing::TestMember;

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
        let len = u32::try_from(len).unwrap();
        tls.write_all(&len.to_be_bytes()).unwrap();
        tls.write_all(&[0xa0; 1024]).unwrap();
        tls.flush().unwrap();
        tls.sock
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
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
