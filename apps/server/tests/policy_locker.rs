//! The policy locker on `hirzlad` (ADR 0086): registration by the administrator (once, the
//! fingerprint checked against the `LockerCreate`), `GetPolicyLocker` (71), the invitation
//! link version 2 read from the clear header, the data directory version 6, and the refusal at
//! `Auth` of an account past its deadline.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

mod common;

use std::process::Command;
use std::sync::Arc;

use common::{init_data, Pki, Server, R};
use hirzla_server::client::NetError;
use hirzla_server::store::{SealHeader, STORE_VERSION};
use hirzla_server::ServerError;
use hirzla_sync::testing::TestMember;
use hirzla_sync::text::Invitation;
use hirzla_sync::AccessAuthorizer;
use hirzla_vault::model::policy_locker_fingerprint;

fn invitation(data: &std::path::Path, ca: &std::path::Path, v1: bool) -> Invitation {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_hirzlad"));
    cmd.arg("invitation")
        .arg("--data")
        .arg(data)
        .arg("--address")
        .arg("hirzla://coffre.exemple:7443")
        .arg("--ca")
        .arg(ca);
    if v1 {
        cmd.arg("--v1");
    }
    let out = cmd.output().unwrap();
    assert!(out.status.success());
    Invitation::decode(String::from_utf8(out.stdout).unwrap().trim()).unwrap()
}

#[test]
fn the_policy_locker_is_registered_once_and_served() {
    let tmp = tempfile::tempdir().unwrap();
    let pki = Pki::new(tmp.path());
    let ca = pki.ca.clone();
    let data = init_data(&tmp.path().join("data"));
    let server = Server::start(pki, &data);

    let alice = TestMember::new();
    let bob = TestMember::new();
    server.register(&alice);
    server.register(&bob);
    let a_dev = alice.device();
    let b_dev = bob.device();

    // Before any registration: no policy locker, a version 1 link.
    let mut bob_c = server.connect(&b_dev);
    assert_eq!(bob_c.policy_locker().unwrap(), None);
    assert!(invitation(&data.dir, &ca, false).policy_locker.is_none());

    let mut alice_c = server.connect(&a_dev);
    let mut ra =
        R::create_locker(Arc::clone(&a_dev), AccessAuthorizer, false, "Politique").unwrap();
    let mut cursor = 0;
    alice_c.sync(&mut ra, &mut cursor).unwrap();
    let locker = ra.locker_id();
    let genesis = ra.genesis().unwrap();
    let fp = policy_locker_fingerprint(&locker, &genesis).unwrap();

    let mut admin = server.admin();
    let refused = |r: Result<_, ServerError>| match r {
        Err(ServerError::Refused(c)) => c,
        other => panic!("not refused: {:?}", other.map(|_| ())),
    };
    // Unknown locker, a personal locker, another fingerprint: refused, nothing recorded.
    assert_eq!(refused(admin.register_policy_locker(&[9; 16], &fp)), 4);
    let mut personal =
        R::create_locker(Arc::clone(&a_dev), AccessAuthorizer, true, "Personnel").unwrap();
    let mut pc = 0;
    alice_c.sync(&mut personal, &mut pc).unwrap();
    let pfp =
        policy_locker_fingerprint(&personal.locker_id(), &personal.genesis().unwrap()).unwrap();
    assert_eq!(
        refused(admin.register_policy_locker(&personal.locker_id(), &pfp)),
        4
    );
    let other = policy_locker_fingerprint(&locker, &[0; 48]).unwrap();
    assert_eq!(refused(admin.register_policy_locker(&locker, &other)), 7);
    assert_eq!(bob_c.policy_locker().unwrap(), None);

    // The right one: recorded once.
    assert_eq!(admin.register_policy_locker(&locker, &fp).unwrap(), genesis);
    assert_eq!(refused(admin.register_policy_locker(&locker, &fp)), 6);
    let served = bob_c.policy_locker().unwrap().unwrap();
    assert_eq!((served.locker, served.create_op), (locker, genesis));

    // The clear header carries it, at version 6: the link is version 2, or 1 with --v1.
    let header = SealHeader::read(&data.dir).unwrap();
    assert_eq!(header.version, STORE_VERSION);
    assert_eq!(header.policy_locker, Some(served));
    assert_eq!(
        invitation(&data.dir, &ca, false).policy_locker,
        Some(served)
    );
    assert_eq!(invitation(&data.dir, &ca, true).policy_locker, None);

    // An account past its deadline opens no session (code 3); another one, with a deadline
    // to come, still does.
    let carol = TestMember::new();
    server.register(&carol);
    let c_dev = carol.device();
    ra.account_put(bob.id(), 2, Some(1)).unwrap();
    ra.account_put(carol.id(), 2, Some(u64::MAX)).unwrap();
    alice_c.sync(&mut ra, &mut cursor).unwrap();
    drop(bob_c);
    assert!(matches!(
        server.try_connect(&b_dev),
        Err(NetError::Refused(3))
    ));
    server.connect(&c_dev);
    // A later AccountPut without deadline lets Bob back in: the greatest one wins.
    ra.account_put(bob.id(), 1, None).unwrap();
    alice_c.sync(&mut ra, &mut cursor).unwrap();
    server.connect(&b_dev);
}

#[test]
fn a_registration_survives_a_restart() {
    let tmp = tempfile::tempdir().unwrap();
    let pki = Pki::new(tmp.path());
    let data = init_data(&tmp.path().join("data"));
    let alice = TestMember::new();
    let a_dev = alice.device();
    let (locker, genesis) = {
        let server = Server::start(pki, &data);
        server.register(&alice);
        let mut c = server.connect(&a_dev);
        let mut ra =
            R::create_locker(Arc::clone(&a_dev), AccessAuthorizer, false, "Politique").unwrap();
        let mut cursor = 0;
        c.sync(&mut ra, &mut cursor).unwrap();
        let (locker, genesis) = (ra.locker_id(), ra.genesis().unwrap());
        let fp = policy_locker_fingerprint(&locker, &genesis).unwrap();
        server.admin().register_policy_locker(&locker, &fp).unwrap();
        c.bye().unwrap();
        server.running.stop();
        (locker, genesis)
    };
    let pki2 = tmp.path().join("pki2");
    std::fs::create_dir_all(&pki2).unwrap();
    let server = Server::start(Pki::new(&pki2), &data);
    let mut c = server.connect(&a_dev);
    let served = c.policy_locker().unwrap().unwrap();
    assert_eq!((served.locker, served.create_op), (locker, genesis));
}
