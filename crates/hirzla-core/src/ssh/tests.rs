//! The SSH key operations, in process: wire round trips and strict decoding, what a client
//! learns of each kind of key, signatures and their refusals, the vault locked meanwhile, the
//! automatic lock left alone, and a log that names nothing.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use std::cell::{Cell, RefCell, RefMut};
use std::time::{Duration, Instant};

use hirzla_crypto::ssh::test_keys::{key_file, Request as AuthRequest};
use hirzla_crypto::ssh::{SshKeyFile, SshKeyType, MAX_AUTH_REQUEST};
use hirzla_vault::cbor::{self, Value};
use hirzla_vault::model::Id16;
use zeroize::Zeroizing;

use super::proto::{
    is_ssh_request, ConsentOutcome, IdentityState, SshIdentity, SshOp, SshReply, SshRequest,
    MAX_HOST_KEY, SSH_VERSION,
};
use super::service::serve;
use crate::connections::proto::{ConnectionReply, ConnectionRequest};
use crate::events::LockReason;
use crate::proto::{ErrorCode, Request, Selector};
use crate::service::Core;
use crate::test_support::{open_core, tempdir, z};

const SESSION: [u8; 32] = [0x5a; 32];
const HOST: &[u8] = b"cle-d-hote-4d2c";
const PHRASE: &str = "Phrase-De-Passe-91be";

fn store(
    core: &RefCell<Core>,
    title: &str,
    file: Zeroizing<Vec<u8>>,
    passphrase: Option<&str>,
) -> (Id16, Id16) {
    let reply = core
        .borrow_mut()
        .handle_connection(ConnectionRequest::SshKeyCreate {
            locker: None,
            title: z(title),
            private_key: file,
            public_key: None,
            passphrase: passphrase.map(z),
            username: None,
            tags: Vec::new(),
        })
        .unwrap();
    match reply {
        ConnectionReply::Created { locker, id } => (locker, id),
        other => panic!("unexpected {other:?}"),
    }
}

fn call(core: &RefCell<Core>, r: SshRequest) -> Result<SshReply, ErrorCode> {
    serve(|| core.borrow_mut(), r)
}

fn identities(core: &RefCell<Core>) -> Vec<SshIdentity> {
    match call(core, SshRequest::Identities).unwrap() {
        SshReply::Identities(l) => l,
        other => panic!("unexpected {other:?}"),
    }
}

/// The request OpenSSH would send for the key of `file`, host-bound.
fn auth(file: &[u8], session: &[u8], host: &[u8]) -> Vec<u8> {
    let key = SshKeyFile::parse(file).unwrap();
    AuthRequest::new(key.key_type(), key.public_blob(), session, Some(host)).encode()
}

fn sign((locker, id): (Id16, Id16), request: Vec<u8>) -> SshRequest {
    SshRequest::Sign {
        locker,
        id,
        session: SESSION.to_vec(),
        host_key: HOST.to_vec(),
        request,
    }
}

#[test]
fn requests_and_replies_round_trip() {
    for r in [
        SshRequest::Identities,
        sign(([1; 16], [2; 16]), vec![3; MAX_AUTH_REQUEST]),
        SshRequest::Consent(ConsentOutcome::HostChanged),
    ] {
        let frame = r.encode(7).unwrap();
        assert!(is_ssh_request(&frame));
        let (id, back) = SshRequest::decode(&frame).unwrap();
        assert!(id == 7 && back == r, "{r:?}");
    }
    let identity = |n: u8, state| SshIdentity {
        locker: [n; 16],
        id: [n; 16],
        title: z("Clé"),
        state,
    };
    for (op, reply) in [
        (
            SshOp::SshIdentities,
            SshReply::Identities(vec![
                identity(1, IdentityState::Usable(SshKeyType::Ed25519, vec![1])),
                identity(
                    2,
                    IdentityState::PassphraseMissing(SshKeyType::EcdsaP384, vec![2]),
                ),
                identity(3, IdentityState::TypeRefused),
                identity(4, IdentityState::Unreadable),
            ]),
        ),
        (SshOp::SshSign, SshReply::Signature(vec![9; 64])),
        (SshOp::SshConsent, SshReply::Done),
    ] {
        let frame = SshReply::encode(9, &Ok(reply.clone())).unwrap();
        let (id, back) = SshReply::decode(op, &frame).unwrap();
        assert!(id == 9 && back.unwrap() == reply);
    }
    let frame = SshReply::encode(3, &Err(ErrorCode::Unsupported)).unwrap();
    assert_eq!(
        SshReply::decode(SshOp::SshSign, &frame).unwrap(),
        (3, Err(ErrorCode::Unsupported))
    );
}

#[test]
fn decoding_is_strict() {
    let frame = |v: u64, op: u64, args: Option<Value>| {
        let mut e = vec![
            (1, Value::Uint(v)),
            (2, Value::Uint(5)),
            (3, Value::Uint(op)),
        ];
        e.extend(args.map(|a| (4, a)));
        cbor::encode(&Value::map(e)).unwrap()
    };
    let args = |session: usize, host: usize, request: usize| {
        let mut e = vec![
            (1, Value::bytes(&[1; 16])),
            (2, Value::bytes(&[2; 16])),
            (3, Value::bytes(&vec![0; session])),
            (4, Value::bytes(&vec![0; host])),
            (5, Value::bytes(&vec![0; request])),
        ];
        (Value::map(e.clone()), {
            e.push((6, Value::Bool(true)));
            Value::map(e)
        })
    };
    assert!(SshRequest::decode(&frame(SSH_VERSION, 231, Some(args(32, 1, 1).0))).is_ok());
    for (what, bytes, code) in [
        (
            "version",
            frame(25, 230, None),
            ErrorCode::UnsupportedVersion,
        ),
        (
            "operation",
            frame(SSH_VERSION, 233, None),
            ErrorCode::UnknownOperation,
        ),
        (
            "arguments of a list",
            frame(SSH_VERSION, 230, Some(Value::map(Vec::new()))),
            ErrorCode::Malformed,
        ),
        (
            "no arguments",
            frame(SSH_VERSION, 231, None),
            ErrorCode::Malformed,
        ),
        (
            "unknown key",
            frame(SSH_VERSION, 231, Some(args(32, 1, 1).1)),
            ErrorCode::Malformed,
        ),
        (
            "empty session",
            frame(SSH_VERSION, 231, Some(args(0, 1, 1).0)),
            ErrorCode::Malformed,
        ),
        (
            "long host key",
            frame(SSH_VERSION, 231, Some(args(32, MAX_HOST_KEY + 1, 1).0)),
            ErrorCode::Malformed,
        ),
        (
            "long request",
            frame(SSH_VERSION, 231, Some(args(32, 1, MAX_AUTH_REQUEST + 1).0)),
            ErrorCode::Malformed,
        ),
    ] {
        assert_eq!(SshRequest::decode(&bytes).err(), Some((5, code)), "{what}");
    }
    // A client refuses a state that does not match what comes with it.
    let bad = Value::map(vec![(
        1,
        Value::Array(vec![Value::map(vec![
            (1, Value::bytes(&[1; 16])),
            (2, Value::bytes(&[2; 16])),
            (3, Value::text("x")),
            (4, Value::Uint(0)),
        ])]),
    )]);
    let reply = crate::proto::wire::encode_reply(SSH_VERSION, 1, 0, Some(bad)).unwrap();
    assert_eq!(
        SshReply::decode(SshOp::SshIdentities, &reply).err(),
        Some(ErrorCode::Malformed)
    );
}

#[test]
fn each_key_is_listed_with_what_it_can_do() {
    let dir = tempdir();
    let (c, _) = open_core(dir.path());
    let c = RefCell::new(c);
    let plain = key_file(SshKeyType::Ed25519, None);
    let locked = key_file(SshKeyType::EcdsaP384, Some((PHRASE, 1)));
    let blob = |f: &[u8]| SshKeyFile::parse(f).unwrap().public_blob().to_vec();
    store(
        &c,
        "d illisible",
        Zeroizing::new(b"-----BEGIN OPENSSH PRIVATE KEY-----".to_vec()),
        None,
    );
    store(&c, "C sans phrase", locked.clone(), None);
    store(&c, "b avec phrase", locked.clone(), Some(PHRASE));
    store(&c, "A simple", plain.clone(), None);
    let trashed = store(&c, "corbeille", plain.clone(), None);
    c.borrow_mut()
        .handle(Request::Delete {
            selector: Selector::Id {
                locker: trashed.0,
                id: trashed.1,
            },
            purge: false,
        })
        .unwrap();
    let list = identities(&c);
    let seen: Vec<_> = list
        .iter()
        .map(|i| (i.title.as_str(), i.state.clone()))
        .collect();
    assert_eq!(
        seen,
        [
            (
                "A simple",
                IdentityState::Usable(SshKeyType::Ed25519, blob(&plain))
            ),
            (
                "b avec phrase",
                IdentityState::Usable(SshKeyType::EcdsaP384, blob(&locked))
            ),
            (
                "C sans phrase",
                IdentityState::PassphraseMissing(SshKeyType::EcdsaP384, blob(&locked))
            ),
            ("d illisible", IdentityState::Unreadable),
        ]
    );
    // In the trash, a key does not sign either.
    assert_eq!(
        call(&c, sign(trashed, auth(&plain, &SESSION, HOST))).err(),
        Some(ErrorCode::NotFound)
    );
}

#[test]
fn signatures_and_refusals() {
    let dir = tempdir();
    let (c, sink) = open_core(dir.path());
    let c = RefCell::new(c);
    for t in [
        SshKeyType::Ed25519,
        SshKeyType::EcdsaP256,
        SshKeyType::EcdsaP384,
    ] {
        let file = key_file(t, Some((PHRASE, 1)));
        let request = auth(&file, &SESSION, HOST);
        let good = store(&c, "Titre-Secret-7f", file.clone(), Some(PHRASE));
        let SshReply::Signature(s) = call(&c, sign(good, request.clone())).unwrap() else {
            panic!("no signature");
        };
        // An SSH string: the algorithm name comes first.
        assert_eq!(&s[4..4 + t.name().len()], t.name().as_bytes());
        for (what, bad) in [
            ("arbitrary bytes", b"commit".to_vec()),
            ("other session", auth(&file, &[1; 32], HOST)),
            ("other host", auth(&file, &SESSION, b"autre")),
            ("other key", auth(&key_file(t, None), &SESSION, HOST)),
        ] {
            assert_eq!(
                call(&c, sign(good, bad)).err(),
                Some(ErrorCode::InvalidInput),
                "{what}"
            );
        }
        for wrong in [None, Some("Autre-Phrase-3c")] {
            let s = store(&c, "Titre-Secret-7f", file.clone(), wrong);
            assert_eq!(
                call(&c, sign(s, request.clone())).err(),
                Some(ErrorCode::Unsupported)
            );
        }
        for unknown in [(good.0, [9; 16]), ([9; 16], good.1)] {
            assert_eq!(
                call(&c, sign(unknown, request.clone())).err(),
                Some(ErrorCode::NotFound)
            );
        }
    }
    let log = sink.text();
    assert!(log.contains("event=ssh_request op=ssh_sign result=ok"));
    assert!(log.contains("event=ssh_request op=ssh_sign result=invalid_input"));
    for leak in [
        "Titre-Secret-7f",
        PHRASE,
        "Autre-Phrase-3c",
        "admin",
        "ecdsa",
        "ed25519",
    ] {
        assert!(!log.contains(leak), "{leak} in the log");
    }
}

#[test]
fn a_locked_vault_lists_and_signs_nothing() {
    let dir = tempdir();
    let (c, _) = open_core(dir.path());
    let c = RefCell::new(c);
    let file = key_file(SshKeyType::Ed25519, None);
    let key = store(&c, "Clé", file.clone(), None);
    let request = sign(key, auth(&file, &SESSION, HOST));
    // Locked between the reading of the key and the end of the signature: thrown away.
    let calls = Cell::new(0);
    let lock = || -> RefMut<'_, Core> {
        calls.set(calls.get() + 1);
        let mut core = c.borrow_mut();
        if calls.get() == 2 {
            core.lock(LockReason::Request);
        }
        core
    };
    assert_eq!(serve(lock, request.clone()).err(), Some(ErrorCode::Locked));
    for r in [SshRequest::Identities, request] {
        assert_eq!(call(&c, r).err(), Some(ErrorCode::Locked));
    }
}

#[test]
fn only_a_signature_is_an_activity() {
    let dir = tempdir();
    let (c, _) = open_core(dir.path());
    let c = RefCell::new(c);
    let file = key_file(SshKeyType::Ed25519, None);
    let key = store(&c, "Clé", file.clone(), None);
    let old = Instant::now().checked_sub(Duration::from_secs(1)).unwrap();
    c.borrow_mut().last_activity = old;
    identities(&c);
    assert_eq!(c.borrow().last_activity, old);
    call(&c, sign(key, auth(&file, &SESSION, HOST))).unwrap();
    assert!(c.borrow().last_activity > old);
}

#[test]
fn an_outcome_is_one_log_line_and_no_activity() {
    let outcome = |n: u64| {
        let v = Value::map(vec![
            (1, Value::Uint(SSH_VERSION)),
            (2, Value::Uint(5)),
            (3, Value::Uint(232)),
            (4, Value::map(vec![(1, Value::Uint(n))])),
        ]);
        SshRequest::decode(&cbor::encode(&v).unwrap())
    };
    for n in [0, 9] {
        assert_eq!(outcome(n).err(), Some((5, ErrorCode::Malformed)));
    }
    let dir = tempdir();
    let (core, sink) = open_core(dir.path());
    let core = RefCell::new(core);
    let quiet = core.borrow().last_activity;
    for o in ConsentOutcome::ALL {
        assert!(outcome(o as u64).unwrap().1 == SshRequest::Consent(o));
        assert!(call(&core, SshRequest::Consent(o)).unwrap() == SshReply::Done);
    }
    assert_eq!(core.borrow().last_activity, quiet);
    // A refusal may be due to the lock itself.
    core.borrow_mut().lock(LockReason::Request);
    let locked = SshRequest::Consent(ConsentOutcome::Refused);
    assert!(call(&core, locked).unwrap() == SshReply::Done);
    assert_eq!(sink.text().matches("event=ssh_consent outcome=").count(), 9);
}
