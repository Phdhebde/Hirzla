//! Round trips and refusals of the local API messages (`docs/api-locale.md` § 4 to § 7).
#![allow(clippy::unwrap_used, clippy::panic)]

use super::*;
use crate::test_support::z;
use hirzla_keystore::platform::HardeningStatus;

fn round_trip(r: &Request) {
    let bytes = r.encode(7).unwrap();
    let (id, back) = Request::decode(&bytes).unwrap();
    assert_eq!(id, 7);
    assert!(back == *r, "{r:?}");
}

#[test]
fn every_request_round_trips() {
    let sel = Selector::Id {
        locker: [1; 16],
        id: [2; 16],
    };
    for r in [
        Request::Status,
        Request::Lock,
        Request::Shutdown,
        Request::ShowApp,
        Request::AppPoll,
        Request::AutoTyped {
            what: Typed::UsernameAndPassword,
            terminal: true,
        },
        Request::AutoTyped {
            what: Typed::Other,
            terminal: false,
        },
        Request::Init {
            password: z("mot de passe"),
            kdf: None,
        },
        Request::Init {
            password: z("p"),
            kdf: Some(KdfParams {
                m_kib: 65536,
                t: 3,
                p: 1,
            }),
        },
        Request::Unlock { password: z("p") },
        Request::List {
            query: None,
            include_trash: false,
            logins: false,
        },
        Request::List {
            query: Some(z("git")),
            include_trash: true,
            logins: false,
        },
        Request::Read {
            selector: sel.clone(),
            field: Field::Password,
        },
        Request::Read {
            selector: Selector::Title(z("GitHub")),
            field: Field::Username,
        },
        Request::Create {
            locker: None,
            secret_type: SecretType::Password,
            // In key order: maps are decoded in their canonical order.
            fields: vec![
                (Field::Title, ApiValue::Text(z("t"))),
                (Field::Favorite, ApiValue::Bool(true)),
                (Field::Password, ApiValue::Text(z("s"))),
            ],
            urls: vec![z("https://example.org")],
            tags: vec![z("perso")],
        },
        Request::Create {
            locker: Some([3; 16]),
            secret_type: SecretType::Note,
            fields: vec![(Field::Title, ApiValue::Text(z("n")))],
            urls: vec![],
            tags: vec![],
        },
        Request::Update {
            selector: sel.clone(),
            set: vec![(Field::Password, ApiValue::Text(z("new")))],
            clear: vec![Field::Notes],
            sets: Default::default(),
        },
        Request::Match {
            origin: "https://bank.example".into(),
            logins: false,
        },
        Request::Fill {
            locker: [1; 16],
            id: [2; 16],
            origin: "https://bank.example:8443".into(),
            login: None,
        },
        Request::Delete {
            selector: sel.clone(),
            purge: true,
        },
        Request::Delete {
            selector: sel,
            purge: false,
        },
        Request::Generate {
            length: 24,
            classes: classes::ALL,
        },
    ] {
        round_trip(&r);
    }
}

fn specs() -> Vec<Spec> {
    use crate::generator::{rules, Profile};
    let mut specs: Vec<Spec> = Profile::ALL.into_iter().map(Profile::spec).collect();
    specs.extend([
        Spec::characters(8, classes::LOWER),
        Spec::Characters {
            length: 256,
            classes: classes::ALL,
            minimums: [9, 0, 3, 1],
            symbols: Some("+-".to_owned()),
            excluded: "aB3".to_owned(),
            rules: rules::ALL & !rules::NO_SEQUENCE,
        },
        Spec::Passphrase {
            words: 6,
            separator: '-',
            capitalize: false,
            digits: 0,
        },
        Spec::Passphrase {
            words: 24,
            separator: ' ',
            capitalize: true,
            digits: 4,
        },
        Spec::Pronounceable {
            syllables: 9,
            capitalize: true,
            digits: 2,
            rules: rules::NO_AMBIGUOUS,
        },
        Spec::Pin {
            length: 6,
            rules: rules::NO_REPEAT | rules::NO_SEQUENCE,
        },
        Spec::Pin {
            length: 4,
            rules: 0,
        },
        Spec::Template {
            template: r"Aa-9999-aaa-AA \x".to_owned(),
            symbols: Some("#".to_owned()),
            excluded: "0".to_owned(),
            rules: rules::NO_REPEAT,
        },
        Spec::Template {
            template: "****".to_owned(),
            symbols: None,
            excluded: String::new(),
            rules: 0,
        },
    ]);
    specs
}

/// `GenerateWith` (version 7): every mode round trips, in version 7.
#[test]
fn generator_settings_round_trip() {
    for spec in specs() {
        let r = Request::GenerateWith { spec };
        round_trip(&r);
        let bytes = r.encode(1).unwrap();
        assert_eq!(Request::decode_versioned(&bytes).unwrap().1, 7);
    }
    // The operation does not exist before version 7.
    for version in [1, 2] {
        let b = encode_map(vec![
            (1, Value::Uint(version)),
            (2, Value::Uint(7)),
            (3, Value::Uint(Op::GenerateWith as u64)),
            (
                4,
                Value::map(vec![(1, Value::Uint(4)), (2, Value::Uint(6))]),
            ),
        ]);
        assert_eq!(refused(&b), (7, ErrorCode::UnknownOperation));
    }
    // The earlier operations exist in version 7.
    let b = encode_map(vec![
        (1, Value::Uint(7)),
        (2, Value::Uint(7)),
        (3, Value::Uint(Op::Status as u64)),
    ]);
    assert!(Request::decode_versioned(&b).unwrap() == (7, 7, Request::Status));
}

#[test]
fn generator_settings_are_checked() {
    let req = |args: Vec<(u64, Value)>| {
        encode_map(vec![
            (1, Value::Uint(7)),
            (2, Value::Uint(3)),
            (3, Value::Uint(Op::GenerateWith as u64)),
            (4, Value::map(args)),
        ])
    };
    let u = Value::Uint;
    let mins = |n: u64, len: usize| Value::Array(vec![Value::Uint(n); len]);
    // Accepted: explicit defaults.
    assert!(Request::decode(&req(vec![(1, u(4)), (2, u(6)), (7, u(0))])).is_ok());
    for (args, code) in [
        // No mode, mode of the wrong type, unknown mode.
        (vec![(2, u(6))], ErrorCode::Malformed),
        (
            vec![(1, Value::text("pin")), (2, u(6))],
            ErrorCode::Malformed,
        ),
        (vec![(1, u(0)), (2, u(6))], ErrorCode::InvalidInput),
        (vec![(1, u(6)), (2, u(6))], ErrorCode::InvalidInput),
        // A key of another mode, an unknown key, a missing key.
        (vec![(1, u(4)), (2, u(6)), (3, u(15))], ErrorCode::Malformed),
        (vec![(1, u(4)), (2, u(6)), (12, u(1))], ErrorCode::Malformed),
        (vec![(1, u(4))], ErrorCode::Malformed),
        (
            vec![(1, u(5)), (2, u(6)), (11, Value::text("a"))],
            ErrorCode::Malformed,
        ),
        (vec![(1, u(2)), (2, u(6))], ErrorCode::Malformed),
        (
            vec![(1, u(1)), (2, u(16)), (3, u(15))],
            ErrorCode::Malformed,
        ),
        // Values out of bounds.
        (vec![(1, u(4)), (2, u(1 << 40))], ErrorCode::InvalidInput),
        (
            vec![(1, u(4)), (2, u(6)), (7, u(32))],
            ErrorCode::InvalidInput,
        ),
        (
            vec![(1, u(1)), (2, u(16)), (3, u(16)), (4, mins(0, 4))],
            ErrorCode::InvalidInput,
        ),
        (
            vec![(1, u(1)), (2, u(16)), (3, u(15)), (4, mins(10, 4))],
            ErrorCode::InvalidInput,
        ),
        (
            vec![(1, u(1)), (2, u(16)), (3, u(15)), (4, mins(1, 3))],
            ErrorCode::Malformed,
        ),
        (
            vec![(1, u(1)), (2, u(16)), (3, u(15)), (4, mins(1, 5))],
            ErrorCode::Malformed,
        ),
        (
            vec![(1, u(2)), (2, u(6)), (8, Value::text("--"))],
            ErrorCode::InvalidInput,
        ),
        (
            vec![(1, u(2)), (2, u(6)), (8, Value::text(""))],
            ErrorCode::InvalidInput,
        ),
        (
            vec![(1, u(5)), (11, Value::text(&"a".repeat(257)))],
            ErrorCode::InvalidInput,
        ),
        (
            vec![
                (1, u(5)),
                (11, Value::text("a")),
                (5, Value::text(&"+".repeat(95))),
            ],
            ErrorCode::InvalidInput,
        ),
    ] {
        assert_eq!(refused(&req(args.clone())), (3, code), "{args:?}");
    }
}

fn reply_round_trip(op: Op, r: Result<Reply, ErrorReply>) {
    let bytes = Reply::encode(9, &r).unwrap();
    let (id, back) = Reply::decode(op, &bytes).unwrap();
    assert_eq!(id, 9);
    assert!(back == r, "{op:?}");
}

#[test]
fn every_reply_round_trips() {
    reply_round_trip(Op::Lock, Ok(Reply::Done));
    reply_round_trip(
        Op::Status,
        Ok(Reply::Status(StatusInfo {
            state: VaultState::Locked,
            auto_lock_s: 300,
            clipboard_clear_s: 30,
            hardening: HardeningReport {
                memory_locked: HardeningStatus::Failed,
                dumps_disabled: HardeningStatus::Applied,
                tracing_blocked: HardeningStatus::Partial,
            },
            core_version: "0.0.0".into(),
            versions: vec![1],
        })),
    );
    reply_round_trip(
        Op::List,
        Ok(Reply::List {
            entries: vec![ListEntry {
                locker: [1; 16],
                id: [2; 16],
                secret_type: 1,
                title: z("GitHub"),
                username: Some(z("max")),
                hosts: vec!["github.com".into()],
                tags: vec![z("dev")],
                favorite: true,
                state: 0,
                logins: Vec::new(),
            }],
            lockers: vec![LockerEntry {
                id: [1; 16],
                name: z("Personnel"),
                personal: true,
            }],
        }),
    );
    reply_round_trip(Op::Read, Ok(Reply::Value(ApiValue::Text(z("s3cr3t")))));
    reply_round_trip(Op::Read, Ok(Reply::Value(ApiValue::Bool(false))));
    reply_round_trip(
        Op::Create,
        Ok(Reply::Created {
            locker: [1; 16],
            id: [2; 16],
        }),
    );
    reply_round_trip(Op::Generate, Ok(Reply::Generated(z("abc"))));
    for pool in [0, 2048] {
        reply_round_trip(
            Op::GenerateWith,
            Ok(Reply::GeneratedWith(Generated {
                value: z("cuivre-lanterne"),
                estimate: Estimate {
                    entropy_millibits: 22_000,
                    pool,
                },
            })),
        );
    }
    reply_round_trip(Op::Match, Ok(Reply::Matches(vec![])));
    reply_round_trip(
        Op::Match,
        Ok(Reply::Matches(vec![ListEntry {
            locker: [1; 16],
            id: [2; 16],
            secret_type: 1,
            title: z("Banque"),
            username: None,
            hosts: vec!["bank.example".into()],
            tags: vec![],
            favorite: false,
            state: 0,
            logins: Vec::new(),
        }])),
    );
    reply_round_trip(
        Op::Fill,
        Ok(Reply::Filled {
            username: Some(z("max")),
            password: z("s3cr3t"),
        }),
    );
    reply_round_trip(
        Op::Fill,
        Ok(Reply::Filled {
            username: None,
            password: z("s3cr3t"),
        }),
    );
    reply_round_trip(Op::Read, Err(ErrorReply::new(ErrorCode::NotFound)));
    reply_round_trip(
        Op::Unlock,
        Err(ErrorReply {
            code: ErrorCode::Throttled,
            retry_after_s: Some(4),
            versions: vec![],
            detail: None,
        }),
    );
    // Version 18 refusals answer `Unlock` too, with their detail (§ 27.3).
    reply_round_trip(
        Op::Unlock,
        Err(ErrorReply::with_detail(
            ErrorCode::AccountExpired,
            1_700_000_000_000,
        )),
    );
    reply_round_trip(
        Op::Unlock,
        Err(ErrorReply::new(ErrorCode::PolicyUnreadable)),
    );
    reply_round_trip(
        Op::Status,
        Err(ErrorReply::new(ErrorCode::UnsupportedVersion)),
    );
}

fn encode_map(entries: Vec<(u64, Value)>) -> Zeroizing<Vec<u8>> {
    cbor::encode(&Value::map(entries)).unwrap()
}

fn refused(bytes: &[u8]) -> (u64, ErrorCode) {
    match Request::decode(bytes) {
        Ok(_) => panic!("accepted"),
        Err(e) => e,
    }
}

#[test]
fn malformed_requests_are_refused() {
    // Not CBOR, trailing bytes, not a map.
    assert_eq!(refused(&[0xff]), (0, ErrorCode::Malformed));
    let mut ok = Request::Status.encode(1).unwrap().to_vec();
    ok.push(0);
    assert_eq!(refused(&ok), (0, ErrorCode::Malformed));
    assert_eq!(
        refused(&cbor::encode(&Value::Uint(1)).unwrap()),
        (0, ErrorCode::Malformed)
    );
    // Unknown top-level key.
    let b = encode_map(vec![
        (1, Value::Uint(1)),
        (2, Value::Uint(5)),
        (3, Value::Uint(1)),
        (9, Value::Null),
    ]);
    assert_eq!(refused(&b), (0, ErrorCode::Malformed));
    // Missing identifier.
    let b = encode_map(vec![(1, Value::Uint(1)), (3, Value::Uint(1))]);
    assert_eq!(refused(&b).1, ErrorCode::Malformed);
}

#[test]
fn non_canonical_encoding_is_refused() {
    // {1: 1, 2: 5, 3: 1} with the integer 5 on two bytes (0x18 0x05) instead of one.
    let bytes = [0xa3, 0x01, 0x01, 0x02, 0x18, 0x05, 0x03, 0x01];
    assert_eq!(refused(&bytes).1, ErrorCode::Malformed);
    // Keys out of order: {2: 5, 1: 1, 3: 1}.
    let bytes = [0xa3, 0x02, 0x05, 0x01, 0x01, 0x03, 0x01];
    assert_eq!(refused(&bytes).1, ErrorCode::Malformed);
}

#[test]
fn unknown_version_and_operation_are_refused_with_the_identifier() {
    let b = encode_map(vec![
        (1, Value::Uint(3)),
        (2, Value::Uint(5)),
        (3, Value::Uint(1)),
    ]);
    assert_eq!(refused(&b), (5, ErrorCode::UnsupportedVersion));
    let b = encode_map(vec![
        (1, Value::Uint(1)),
        (2, Value::Uint(6)),
        (3, Value::Uint(99)),
    ]);
    assert_eq!(refused(&b), (6, ErrorCode::UnknownOperation));
    // The operations of version 2 do not exist in version 1.
    for op in [Op::Match, Op::Fill] {
        let b = encode_map(vec![
            (1, Value::Uint(1)),
            (2, Value::Uint(7)),
            (3, Value::Uint(op as u64)),
            (4, Value::map(vec![(1, Value::text("https://a.example"))])),
        ]);
        assert_eq!(refused(&b), (7, ErrorCode::UnknownOperation));
    }
}

/// Each request is sent in the first version that knows its operation; the reply carries
/// the version of the request.
#[test]
fn versions_of_requests_and_replies() {
    let version_of = |bytes: &[u8]| {
        let v = cbor::decode(bytes).unwrap();
        let f = Fields::new(&v, &[1, 2, 3, 4]).unwrap();
        uint(f.req(1).unwrap()).unwrap()
    };
    assert_eq!(version_of(&Request::Status.encode(1).unwrap()), 1);
    let m = Request::Match {
        origin: "https://a.example".into(),
        logins: false,
    };
    let bytes = m.encode(1).unwrap();
    assert_eq!(version_of(&bytes), 2);
    assert_eq!(Request::decode_versioned(&bytes).unwrap().1, 2);
    assert_eq!(
        Request::decode_versioned(&Request::Lock.encode(4).unwrap())
            .unwrap()
            .1,
        1
    );
    // A refusal of an unsupported version is written in version 1.
    let b = encode_map(vec![
        (1, Value::Uint(9)),
        (2, Value::Uint(5)),
        (3, Value::Uint(1)),
    ]);
    assert_eq!(
        Request::decode_versioned(&b).unwrap_err(),
        (5, 1, ErrorCode::UnsupportedVersion)
    );
    let r = Reply::encode_versioned(1, 3, &Ok(Reply::Done)).unwrap();
    assert_eq!(version_of(&r), 1);
    let r = Reply::encode_versioned(2, 3, &Ok(Reply::Done)).unwrap();
    assert_eq!(version_of(&r), 2);
    assert_eq!(Reply::decode(Op::Lock, &r).unwrap(), (3, Ok(Reply::Done)));
    // A reply of version 2 cannot be written for a request of version 1.
    assert!(Reply::encode_versioned(1, 3, &Ok(Reply::Matches(vec![]))).is_err());
    assert!(Reply::encode_versioned(3, 3, &Ok(Reply::Done)).is_err());
    // Nor a reply of version 7 for a request of version 2.
    let g = Reply::GeneratedWith(Generated {
        value: z("x"),
        estimate: Estimate {
            entropy_millibits: 1,
            pool: 0,
        },
    });
    assert!(Reply::encode_versioned(2, 3, &Ok(g.clone())).is_err());
    assert_eq!(version_of(&Reply::encode(3, &Ok(g)).unwrap()), 7);
}

#[test]
fn origin_arguments_are_checked() {
    let req2 = |op: Op, args: Value| {
        encode_map(vec![
            (1, Value::Uint(2)),
            (2, Value::Uint(3)),
            (3, Value::Uint(op as u64)),
            (4, args),
        ])
    };
    for args in [
        Value::map(vec![]),
        Value::map(vec![(1, Value::text(""))]),
        Value::map(vec![(1, Value::Uint(1))]),
        Value::map(vec![(1, Value::text(&"a".repeat(MAX_ORIGIN + 1)))]),
        Value::map(vec![
            (1, Value::text("https://a.example")),
            (2, Value::Null),
        ]),
    ] {
        assert_eq!(refused(&req2(Op::Match, args)).1, ErrorCode::Malformed);
    }
    for args in [
        Value::map(vec![
            (1, Value::bytes(&[1; 16])),
            (2, Value::bytes(&[2; 16])),
        ]),
        Value::map(vec![
            (1, Value::bytes(&[1; 15])),
            (2, Value::bytes(&[2; 16])),
            (3, Value::text("https://a.example")),
        ]),
    ] {
        assert_eq!(refused(&req2(Op::Fill, args)).1, ErrorCode::Malformed);
    }
}

fn request(op: Op, args: Option<Value>) -> Zeroizing<Vec<u8>> {
    let mut m = vec![
        (1, Value::Uint(1)),
        (2, Value::Uint(3)),
        (3, Value::Uint(op as u64)),
    ];
    if let Some(a) = args {
        m.push((4, a));
    }
    encode_map(m)
}

#[test]
fn bad_arguments_are_refused() {
    let cases: Vec<(Op, Option<Value>, ErrorCode)> = vec![
        // Arguments where none are expected, or missing where required.
        (Op::Status, Some(Value::map(vec![])), ErrorCode::Malformed),
        (Op::Unlock, None, ErrorCode::Malformed),
        // Empty or too long password.
        (
            Op::Unlock,
            Some(Value::map(vec![(1, Value::text(""))])),
            ErrorCode::InvalidInput,
        ),
        (
            Op::Unlock,
            Some(Value::map(vec![(
                1,
                Value::text(&"a".repeat(MAX_PASSWORD + 1)),
            )])),
            ErrorCode::Malformed,
        ),
        // Wrong type.
        (
            Op::Unlock,
            Some(Value::map(vec![(1, Value::bytes(b"p"))])),
            ErrorCode::Malformed,
        ),
        // Unknown argument key.
        (
            Op::List,
            Some(Value::map(vec![(3, Value::Bool(true))])),
            ErrorCode::Malformed,
        ),
        // Identifier of the wrong length.
        (
            Op::Read,
            Some(Value::map(vec![
                (
                    1,
                    Value::map(vec![
                        (1, Value::bytes(&[0; 15])),
                        (2, Value::bytes(&[0; 16])),
                    ]),
                ),
                (2, Value::Uint(11)),
            ])),
            ErrorCode::Malformed,
        ),
        // Selector with both an identifier and a title.
        (
            Op::Read,
            Some(Value::map(vec![
                (
                    1,
                    Value::map(vec![
                        (1, Value::bytes(&[0; 16])),
                        (2, Value::bytes(&[0; 16])),
                        (3, Value::text("t")),
                    ]),
                ),
                (2, Value::Uint(11)),
            ])),
            ErrorCode::Malformed,
        ),
        // Field not exposed by the API (passkey private key).
        (
            Op::Read,
            Some(Value::map(vec![
                (1, Value::map(vec![(3, Value::text("t"))])),
                (2, Value::Uint(44)),
            ])),
            ErrorCode::Unsupported,
        ),
        // Type not creatable through the API (passkey).
        (
            Op::Create,
            Some(Value::map(vec![
                (2, Value::Uint(4)),
                (3, Value::map(vec![(1, Value::text("t"))])),
            ])),
            ErrorCode::Unsupported,
        ),
        // Boolean field given as text.
        (
            Op::Create,
            Some(Value::map(vec![
                (2, Value::Uint(1)),
                (3, Value::map(vec![(3, Value::text("yes"))])),
            ])),
            ErrorCode::Malformed,
        ),
        // Update with nothing to do, or setting and clearing the same field.
        (
            Op::Update,
            Some(Value::map(vec![(
                1,
                Value::map(vec![(3, Value::text("t"))]),
            )])),
            ErrorCode::InvalidInput,
        ),
        (
            Op::Update,
            Some(Value::map(vec![
                (1, Value::map(vec![(3, Value::text("t"))])),
                (2, Value::map(vec![(11, Value::text("x"))])),
                (3, Value::Array(vec![Value::Uint(11)])),
            ])),
            ErrorCode::InvalidInput,
        ),
        // Generator bounds.
        (
            Op::Generate,
            Some(Value::map(vec![(1, Value::Uint(7)), (2, Value::Uint(15))])),
            ErrorCode::InvalidInput,
        ),
        (
            Op::Generate,
            Some(Value::map(vec![(1, Value::Uint(16)), (2, Value::Uint(16))])),
            ErrorCode::InvalidInput,
        ),
        (
            Op::Generate,
            Some(Value::map(vec![(1, Value::Uint(16)), (2, Value::Uint(0))])),
            ErrorCode::InvalidInput,
        ),
    ];
    for (op, args, code) in cases {
        assert_eq!(refused(&request(op, args)), (3, code), "{op:?}");
    }
}

#[test]
fn frames_are_bounded() {
    let mut buf = Vec::new();
    write_frame(&mut buf, b"abc").unwrap();
    assert_eq!(&buf[..4], &[0, 0, 0, 3]);
    let mut r: &[u8] = &buf;
    assert_eq!(&read_frame(&mut r).unwrap()[..], b"abc");
    assert!(matches!(read_frame(&mut r), Err(FrameError::Closed)));

    let too_big = u32::try_from(MAX_FRAME + 1).unwrap().to_be_bytes();
    assert!(matches!(
        read_frame(&mut &too_big[..]),
        Err(FrameError::TooLarge)
    ));
    assert!(matches!(
        read_frame(&mut &[0u8, 0, 0, 0][..]),
        Err(FrameError::TooLarge)
    ));
    // Truncated length or body.
    assert!(matches!(
        read_frame(&mut &[0u8, 0][..]),
        Err(FrameError::Io(_))
    ));
    assert!(matches!(
        read_frame(&mut &[0u8, 0, 0, 5, 1][..]),
        Err(FrameError::Io(_))
    ));
    assert!(write_frame(&mut Vec::new(), b"").is_err());
}

#[test]
fn replies_that_break_the_protocol_are_refused() {
    // A successful reply without the body its operation requires.
    let b = Reply::encode(1, &Ok(Reply::Done)).unwrap();
    assert_eq!(
        Reply::decode(Op::Read, &b).unwrap_err(),
        ErrorCode::Malformed
    );
    // An unknown error code.
    let b = encode_map(vec![
        (1, Value::Uint(1)),
        (2, Value::Uint(1)),
        (3, Value::Uint(999)),
    ]);
    assert_eq!(
        Reply::decode(Op::Read, &b).unwrap_err(),
        ErrorCode::Malformed
    );
}

/// `Debug` never shows a password, a value or a title.
#[test]
fn debug_hides_content() {
    let r = Request::Unlock {
        password: z("hunter2-very-secret"),
    };
    assert!(!format!("{r:?}").contains("hunter2"));
    let v = ApiValue::Text(z("hunter2-very-secret"));
    assert!(!format!("{v:?}").contains("hunter2"));
    let s = Selector::Title(z("hunter2-very-secret"));
    assert!(!format!("{s:?}").contains("hunter2"));
    let g = Reply::Generated(z("hunter2-very-secret"));
    assert!(!format!("{g:?}").contains("hunter2"));
    let f = Reply::Filled {
        username: Some(z("hunter2-user")),
        password: z("hunter2-very-secret"),
    };
    assert!(!format!("{f:?}").contains("hunter2"));
}

/// `ShowApp` and `AppPoll` (version 8, ADR 0071): sent in version 8, unknown below, and
/// refused with arguments.
#[test]
fn window_call_is_version_8_and_carries_nothing() {
    for (r, op) in [
        (Request::ShowApp, Op::ShowApp),
        (Request::AppPoll, Op::AppPoll),
    ] {
        let b = r.encode(3).unwrap();
        assert!(Request::decode_versioned(&b).unwrap() == (3, 8, r));
        for v in [1, 2, 7] {
            let b = encode_map(vec![
                (1, Value::Uint(v)),
                (2, Value::Uint(3)),
                (3, Value::Uint(op as u64)),
            ]);
            assert_eq!(refused(&b), (3, ErrorCode::UnknownOperation));
        }
        let b = encode_map(vec![
            (1, Value::Uint(8)),
            (2, Value::Uint(3)),
            (3, Value::Uint(op as u64)),
            (4, Value::map(vec![(1, Value::Bool(true))])),
        ]);
        assert_eq!(refused(&b), (3, ErrorCode::Malformed));
        for flag in [false, true] {
            reply_round_trip(op, Ok(Reply::Flag(flag)));
        }
    }
}

/// `AutoTyped` (version 8, ADR 0072): a closed set of words, nothing free.
#[test]
fn auto_typed_carries_fixed_values_only() {
    let request = |args: Value| {
        encode_map(vec![
            (1, Value::Uint(8)),
            (2, Value::Uint(3)),
            (3, Value::Uint(Op::AutoTyped as u64)),
            (4, args),
        ])
    };
    let ok = request(Value::map(vec![
        (1, Value::Uint(2)),
        (2, Value::Bool(false)),
    ]));
    assert!(
        Request::decode_versioned(&ok).unwrap()
            == (
                3,
                8,
                Request::AutoTyped {
                    what: Typed::Password,
                    terminal: false
                }
            )
    );
    // Unknown value, text instead of a number, missing or unknown key.
    for (args, code) in [
        (
            Value::map(vec![(1, Value::Uint(9)), (2, Value::Bool(false))]),
            ErrorCode::InvalidInput,
        ),
        (
            Value::map(vec![
                (1, Value::text("notepad.exe")),
                (2, Value::Bool(false)),
            ]),
            ErrorCode::Malformed,
        ),
        (Value::map(vec![(1, Value::Uint(2))]), ErrorCode::Malformed),
        (
            Value::map(vec![
                (1, Value::Uint(2)),
                (2, Value::Bool(false)),
                (3, Value::text("x")),
            ]),
            ErrorCode::Malformed,
        ),
    ] {
        assert_eq!(refused(&request(args)), (3, code));
    }
    reply_round_trip(Op::AutoTyped, Ok(Reply::Done));
}

fn versioned(version: u64, op: Op, args: Value) -> Zeroizing<Vec<u8>> {
    encode_map(vec![
        (1, Value::Uint(version)),
        (2, Value::Uint(3)),
        (3, Value::Uint(op as u64)),
        (4, args),
    ])
}

fn texts(items: &[&str]) -> Value {
    Value::Array(items.iter().map(|t| Value::text(t)).collect())
}

/// `ReadSets` and the URL and tag keys of `Update` (version 15, ADR 0082).
#[test]
fn urls_and_tags_are_version_15() {
    let sel = Selector::Id {
        locker: [1; 16],
        id: [2; 16],
    };
    let sets = SetChanges {
        add_urls: vec![z("https://a.example/login")],
        remove_urls: vec![z("https://old.example")],
        add_tags: vec![z("perso"), z("banque")],
        remove_tags: vec![z("pro")],
        ..SetChanges::default()
    };
    let update = Request::Update {
        selector: sel.clone(),
        set: vec![(Field::Title, ApiValue::Text(z("t")))],
        clear: vec![],
        sets,
    };
    let b = update.encode(3).unwrap();
    assert!(Request::decode_versioned(&b).unwrap() == (3, 15, update));
    // Only sets: still an update.
    let only = Request::Update {
        selector: sel.clone(),
        set: vec![],
        clear: vec![],
        sets: SetChanges {
            remove_tags: vec![z("x")],
            ..SetChanges::default()
        },
    };
    round_trip(&only);
    // Without set changes, an update stays in version 1.
    let plain = Request::Update {
        selector: sel.clone(),
        set: vec![],
        clear: vec![Field::Notes],
        sets: SetChanges::default(),
    };
    assert_eq!(plain.min_version(), 1);
    let read = Request::ReadSets {
        selector: sel.clone(),
    };
    let b = read.encode(3).unwrap();
    assert!(Request::decode_versioned(&b).unwrap() == (3, 15, read));
    reply_round_trip(
        Op::ReadSets,
        Ok(Reply::Sets {
            urls: vec![z("https://a.example/"), z("https://b.example:8443/x")],
            tags: vec![],
        }),
    );
    // A reply of version 15 cannot be written for a request of version 8.
    let sets_reply = Reply::Sets {
        urls: vec![],
        tags: vec![],
    };
    assert!(Reply::encode_versioned(8, 3, &Ok(sets_reply)).is_err());

    // Earlier versions know neither `ReadSets` nor the new keys of `Update`.
    for v in [1, 2, 7, 8] {
        let b = versioned(v, Op::ReadSets, Value::map(vec![(1, sel.to_value())]));
        assert_eq!(refused(&b), (3, ErrorCode::UnknownOperation));
        let b = versioned(
            v,
            Op::Update,
            Value::map(vec![
                (1, sel.to_value()),
                (4, texts(&["https://a.example"])),
            ]),
        );
        assert_eq!(refused(&b), (3, ErrorCode::Malformed));
    }
    let bad = |args: Vec<(u64, Value)>| {
        let mut m = vec![(1, sel.to_value())];
        m.extend(args);
        refused(&versioned(15, Op::Update, Value::map(m))).1
    };
    // Empty list, repeated element, element both added and removed, nothing at all, too many.
    assert_eq!(bad(vec![(4, texts(&[]))]), ErrorCode::Malformed);
    assert_eq!(bad(vec![(6, texts(&["a", "a"]))]), ErrorCode::Malformed);
    assert_eq!(
        bad(vec![(4, texts(&["https://a"])), (5, texts(&["https://a"]))]),
        ErrorCode::InvalidInput
    );
    assert_eq!(
        bad(vec![(6, texts(&["t"])), (7, texts(&["t"]))]),
        ErrorCode::InvalidInput
    );
    assert_eq!(bad(vec![]), ErrorCode::InvalidInput);
    let many: Vec<String> = (0..=MAX_ITEMS).map(|i| format!("t{i}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    assert_eq!(bad(vec![(6, texts(&many))]), ErrorCode::Malformed);
    assert_eq!(bad(vec![(8, texts(&["x"]))]), ErrorCode::Malformed);
    // `ReadSets` takes a selector and nothing else.
    let b = versioned(
        15,
        Op::ReadSets,
        Value::map(vec![(1, sel.to_value()), (2, Value::Bool(true))]),
    );
    assert_eq!(refused(&b), (3, ErrorCode::Malformed));
}

#[test]
fn set_changes_are_the_difference() {
    let l = |items: &[&str]| items.iter().map(|s| z(s)).collect::<Vec<_>>();
    let s = |v: &[Zeroizing<String>]| v.iter().map(|x| x.as_str().to_owned()).collect::<Vec<_>>();
    let c = SetChanges::between(
        &l(&["https://a", "https://b"]),
        &l(&["https://b", "https://c", "https://c"]),
        &l(&["x"]),
        &l(&["x"]),
    );
    assert_eq!(s(&c.add_urls), ["https://c"]);
    assert_eq!(s(&c.remove_urls), ["https://a"]);
    assert!(c.add_tags.is_empty() && c.remove_tags.is_empty());
    assert!(SetChanges::between(&l(&["a"]), &l(&["a"]), &[], &[]).is_empty());
}

/// `VaultErase` (version 17, ADR 0091, `docs/api-locale.md` § 26.1).
#[test]
fn vault_erase_is_version_17() {
    assert!(SUPPORTED_VERSIONS.contains(&ERASE_VERSION));
    let erase = Request::VaultErase { vault: [0x5a; 16] };
    let b = erase.encode(3).unwrap();
    assert!(Request::decode_versioned(&b).unwrap() == (3, 17, erase.clone()));
    round_trip(&erase);
    // It names the vault: no argument, an empty map, a short identifier or an unknown key
    // are refused.
    let short = versioned(
        17,
        Op::VaultErase,
        Value::map(vec![(1, Value::bytes(&[1u8; 15]))]),
    );
    let extra = versioned(
        17,
        Op::VaultErase,
        Value::map(vec![(1, Value::bytes(&[1u8; 16])), (2, Value::Bool(true))]),
    );
    let empty = versioned(17, Op::VaultErase, Value::map(vec![]));
    for b in [short, extra, empty] {
        assert_ne!(refused(&b).1, ErrorCode::UnknownOperation);
    }
    let bare = encode_map(vec![
        (1, Value::Uint(17)),
        (2, Value::Uint(3)),
        (3, Value::Uint(Op::VaultErase as u64)),
    ]);
    assert_eq!(refused(&bare), (3, ErrorCode::Malformed));
    // Earlier versions do not know it.
    for v in [1, 2, 7, 8, 15, 16] {
        let b = encode_map(vec![
            (1, Value::Uint(v)),
            (2, Value::Uint(3)),
            (3, Value::Uint(Op::VaultErase as u64)),
            (4, Value::map(vec![(1, Value::bytes(&[1u8; 16]))])),
        ]);
        assert_eq!(refused(&b), (3, ErrorCode::UnknownOperation));
    }
    // The reply carries nothing.
    reply_round_trip(Op::VaultErase, Ok(Reply::Done));
}

/// `VaultInfo` (version 16, ADR 0085, `docs/api-locale.md` § 25.4).
#[test]
fn vault_info_is_version_16() {
    const { assert!(PROTOCOL_VERSION >= 16) };
    assert!(SUPPORTED_VERSIONS.contains(&VAULT_INFO_VERSION));
    let b = Request::VaultInfo.encode(3).unwrap();
    assert!(Request::decode_versioned(&b).unwrap() == (3, 16, Request::VaultInfo));
    round_trip(&Request::VaultInfo);
    // It takes no argument.
    let b = versioned(16, Op::VaultInfo, Value::map(vec![]));
    assert_eq!(refused(&b), (3, ErrorCode::Malformed));
    // Earlier versions do not know it.
    for v in [1, 2, 7, 8, 15] {
        let b = encode_map(vec![
            (1, Value::Uint(v)),
            (2, Value::Uint(3)),
            (3, Value::Uint(Op::VaultInfo as u64)),
        ]);
        assert_eq!(refused(&b), (3, ErrorCode::UnknownOperation));
    }

    // Locked: the identifier alone. Open: the mode, and the server in server mode.
    let id = [0x5a; 16];
    for (mode, server) in [
        (None, None),
        (Some(VaultMode::Standalone), None),
        (
            Some(VaultMode::Server),
            Some("hirzla://coffre.exemple:8443".to_owned()),
        ),
    ] {
        reply_round_trip(
            Op::VaultInfo,
            Ok(Reply::VaultInfo(VaultInfo {
                vault_id: id,
                mode,
                server,
            })),
        );
    }
    // A reply of version 16 cannot be written for a request of version 15.
    let info = Reply::VaultInfo(VaultInfo {
        vault_id: id,
        mode: None,
        server: None,
    });
    assert!(Reply::encode_versioned(15, 3, &Ok(info)).is_err());

    // Refused replies: no identifier, an identifier of the wrong size, an unknown mode, a
    // server without the server mode, the server mode without a server, an empty server,
    // an unknown key.
    let reply = |body: Vec<(u64, Value)>| {
        encode_map(vec![
            (1, Value::Uint(16)),
            (2, Value::Uint(9)),
            (3, Value::Uint(0)),
            (4, Value::map(body)),
        ])
    };
    let server = || Value::text("hirzla://coffre.exemple:8443");
    for body in [
        vec![],
        vec![(1, Value::bytes(&[1; 15]))],
        vec![(1, Value::bytes(&id)), (2, Value::Uint(2))],
        vec![(1, Value::bytes(&id)), (3, server())],
        vec![(1, Value::bytes(&id)), (2, Value::Uint(0)), (3, server())],
        vec![(1, Value::bytes(&id)), (2, Value::Uint(1))],
        vec![
            (1, Value::bytes(&id)),
            (2, Value::Uint(1)),
            (3, Value::text("")),
        ],
        vec![(1, Value::bytes(&id)), (4, Value::Uint(0))],
    ] {
        assert!(Reply::decode(Op::VaultInfo, &reply(body)).is_err());
    }
}

/// Version 18 (ADR 0086, `docs/api-locale.md` § 10, § 27): announced by `Status`, and its
/// refusals 200 to 202 are general codes.
#[test]
fn version_18_is_announced_with_its_codes() {
    assert_eq!(PROTOCOL_VERSION, 26);
    assert_eq!(
        SUPPORTED_VERSIONS,
        &[1, 2, 7, 8, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 26]
    );
    for (n, c) in [
        (200, ErrorCode::PolicyEnforced),
        (201, ErrorCode::AccountExpired),
        (202, ErrorCode::PolicyUnreadable),
    ] {
        assert_eq!(ErrorCode::from_u64(n), Some(c));
        assert_eq!(c as u64, n);
    }
    reply_round_trip(
        Op::Unlock,
        Err(ErrorReply::with_detail(ErrorCode::PolicyEnforced, 10)),
    );
}

/// Version 20 (ADR 0097, point 4): code 18, for a new master password under the floor.
#[test]
fn version_20_adds_the_refusal_of_a_short_master_password() {
    assert_eq!(ErrorCode::from_u64(18), Some(ErrorCode::PasswordTooShort));
    for op in [Op::Init, Op::Unlock] {
        reply_round_trip(op, Err(ErrorReply::new(ErrorCode::PasswordTooShort)));
    }
    assert!(!master_long_enough("onze-lettre"));
    assert!(master_long_enough("douze-lettre"));
    // Counted in characters, once composed: neither in bytes nor in code points.
    assert!(!master_long_enough(&"é".repeat(11)));
    assert!(!master_long_enough(&"e\u{301}".repeat(11)));
    assert!(master_long_enough(&"e\u{301}".repeat(12)));
}

/// `SaveTargets` and `CreateIn` (version 19, HIR-44, `docs/api-locale.md` § 28).
#[test]
fn save_targets_and_create_in_are_version_19() {
    assert!(SUPPORTED_VERSIONS.contains(&TARGETS_VERSION));
    let z = |t: &str| Zeroizing::new(t.to_owned());
    let create_in = |folder| Request::CreateIn {
        locker: [3; 16],
        folder,
        secret_type: SecretType::Password,
        fields: vec![
            (Field::Title, ApiValue::Text(z("Banque"))),
            (Field::Password, ApiValue::Text(z("s3cret"))),
        ],
        urls: vec![z("https://bank.example")],
        tags: vec![],
        logins: Vec::new(),
    };
    for r in [
        Request::SaveTargets,
        create_in(None),
        create_in(Some([4; 16])),
    ] {
        let b = r.encode(3).unwrap();
        let (_, v, back) = Request::decode_versioned(&b).unwrap();
        assert_eq!(v, 19);
        assert!(back == r, "{r:?}");
    }
    // Earlier versions do not know them.
    for v in [1, 2, 7, 8, 15, 16, 17, 18] {
        for op in [Op::SaveTargets, Op::CreateIn] {
            let b = encode_map(vec![
                (1, Value::Uint(v)),
                (2, Value::Uint(3)),
                (3, Value::Uint(op as u64)),
            ]);
            assert_eq!(refused(&b), (3, ErrorCode::UnknownOperation));
        }
    }
    // `CreateIn` names its locker; `SaveTargets` takes no argument.
    let no_locker = versioned(
        19,
        Op::CreateIn,
        Value::map(vec![
            (3, Value::Uint(SecretType::Password as u64)),
            (4, Value::map(vec![(1, Value::text("t"))])),
        ]),
    );
    assert_eq!(refused(&no_locker), (3, ErrorCode::Malformed));
    let with_args = versioned(19, Op::SaveTargets, Value::map(vec![]));
    assert_eq!(refused(&with_args), (3, ErrorCode::Malformed));
    // The reply: lockers with their folders, nested or not.
    reply_round_trip(
        Op::SaveTargets,
        Ok(Reply::SaveTargets(vec![
            SaveTarget {
                locker: [1; 16],
                name: z("Personnel"),
                personal: true,
                folders: vec![
                    WireFolder {
                        id: [5; 16],
                        name: z("Banques"),
                        parent: None,
                    },
                    WireFolder {
                        id: [6; 16],
                        name: z("Pro"),
                        parent: Some([5; 16]),
                    },
                ],
            },
            SaveTarget {
                locker: [2; 16],
                name: z("Équipe"),
                personal: false,
                folders: vec![],
            },
        ])),
    );
    reply_round_trip(Op::SaveTargets, Ok(Reply::SaveTargets(vec![])));
    reply_round_trip(
        Op::CreateIn,
        Ok(Reply::Created {
            locker: [3; 16],
            id: [7; 16],
        }),
    );
}

fn link(id: &str, byte: u8) -> AppLink {
    AppLink {
        platform: AppPlatform::Android,
        id: id.to_owned(),
        fingerprint: [byte; 32],
    }
}

/// `MatchApp`, `FillApp`, `ReadApps` and the link keys of `Update` (version 21, ADR 0092
/// § 3, `docs/api-locale.md` § 29).
#[test]
fn application_links_are_version_21() {
    assert!(SUPPORTED_VERSIONS.contains(&APPS_VERSION));
    let sel = Selector::Id {
        locker: [1; 16],
        id: [2; 16],
    };
    let app = link("com.instagram.android", 0xab);
    let other = link("com.example.app", 0x01);
    let requests = [
        Request::MatchApp {
            app: app.clone(),
            logins: false,
        },
        Request::FillApp {
            locker: [1; 16],
            id: [2; 16],
            app: app.clone(),
            login: None,
        },
        Request::ReadApps {
            selector: sel.clone(),
        },
        // Links only, and links with fields and URLs: one update.
        Request::Update {
            selector: sel.clone(),
            set: vec![],
            clear: vec![],
            sets: SetChanges {
                add_apps: vec![app.clone()],
                ..SetChanges::default()
            },
        },
        Request::Update {
            selector: sel.clone(),
            set: vec![(Field::Title, ApiValue::Text(z("t")))],
            clear: vec![],
            sets: SetChanges {
                add_urls: vec![z("https://a.example")],
                add_apps: vec![app.clone()],
                remove_apps: vec![other.clone()],
                ..SetChanges::default()
            },
        },
    ];
    for r in requests {
        assert_eq!(r.min_version(), 21);
        let b = r.encode(3).unwrap();
        assert!(Request::decode_versioned(&b).unwrap() == (3, 21, r));
    }
    // An update without links keeps its earlier version.
    let urls_only = Request::Update {
        selector: sel.clone(),
        set: vec![],
        clear: vec![],
        sets: SetChanges {
            add_urls: vec![z("https://a.example")],
            ..SetChanges::default()
        },
    };
    assert_eq!(urls_only.min_version(), 15);

    reply_round_trip(
        Op::ReadApps,
        Ok(Reply::Apps(vec![app.clone(), other.clone()])),
    );
    reply_round_trip(Op::ReadApps, Ok(Reply::Apps(vec![])));
    reply_round_trip(Op::MatchApp, Ok(Reply::Matches(vec![])));
    reply_round_trip(
        Op::FillApp,
        Ok(Reply::Filled {
            username: Some(z("camille")),
            password: z("app-password"),
        }),
    );
    // A reply of version 21 cannot be written for a request of version 20.
    assert!(Reply::encode_versioned(20, 3, &Ok(Reply::Apps(vec![]))).is_err());

    // Earlier versions know neither the operations nor the new keys of `Update`.
    for v in [1, 2, 7, 8, 15, 16, 17, 18, 19, 20] {
        for (op, args) in [
            (Op::MatchApp, Value::map(vec![(1, app.to_value())])),
            (
                Op::FillApp,
                Value::map(vec![
                    (1, Value::bytes(&[1; 16])),
                    (2, Value::bytes(&[2; 16])),
                    (3, app.to_value()),
                ]),
            ),
            (Op::ReadApps, Value::map(vec![(1, sel.to_value())])),
        ] {
            assert_eq!(
                refused(&versioned(v, op, args)),
                (3, ErrorCode::UnknownOperation)
            );
        }
        let b = versioned(
            v,
            Op::Update,
            Value::map(vec![
                (1, sel.to_value()),
                (8, Value::Array(vec![app.to_value()])),
            ]),
        );
        assert_eq!(refused(&b), (3, ErrorCode::Malformed));
    }

    let bad = |args: Vec<(u64, Value)>| {
        let mut m = vec![(1, sel.to_value())];
        m.extend(args);
        refused(&versioned(21, Op::Update, Value::map(m))).1
    };
    let list = |links: &[&AppLink]| Value::Array(links.iter().map(|l| l.to_value()).collect());
    // Empty list, repeated link, link both added and removed, too many, unknown key.
    assert_eq!(bad(vec![(8, list(&[]))]), ErrorCode::Malformed);
    assert_eq!(bad(vec![(9, list(&[&app, &app]))]), ErrorCode::Malformed);
    assert_eq!(
        bad(vec![(8, list(&[&app])), (9, list(&[&app]))]),
        ErrorCode::InvalidInput
    );
    // The same package under another signing key is another link: both may be named.
    let namesake = link("com.instagram.android", 0xcd);
    let b = versioned(
        21,
        Op::Update,
        Value::map(vec![
            (1, sel.to_value()),
            (8, list(&[&app])),
            (9, list(&[&namesake])),
        ]),
    );
    assert!(Request::decode_versioned(&b).is_ok());
    let many: Vec<AppLink> = (0..=MAX_APP_LINKS)
        .map(|i| link(&format!("com.example.app{i}"), 1))
        .collect();
    let many: Vec<&AppLink> = many.iter().collect();
    assert_eq!(bad(vec![(8, list(&many))]), ErrorCode::Malformed);
    assert_eq!(bad(vec![(10, list(&[&app]))]), ErrorCode::Malformed);
    assert_eq!(
        bad(vec![(8, Value::text("com.example.app"))]),
        ErrorCode::Malformed
    );

    // The link itself: its shape is `Malformed`, its rules `InvalidInput`.
    let fp = || Value::bytes(&[7; 32]);
    let id = || Value::text("com.example.app");
    let match_app =
        |link: Value| refused(&versioned(21, Op::MatchApp, Value::map(vec![(1, link)]))).1;
    for (what, value, code) in [
        (
            "unknown platform",
            Value::map(vec![(1, Value::Uint(2)), (2, id()), (3, fp())]),
            ErrorCode::InvalidInput,
        ),
        (
            "not a package name",
            Value::map(vec![
                (1, Value::Uint(1)),
                (2, Value::text("instagram")),
                (3, fp()),
            ]),
            ErrorCode::InvalidInput,
        ),
        (
            "a wildcard",
            Value::map(vec![
                (1, Value::Uint(1)),
                (2, Value::text("com.example.*")),
                (3, fp()),
            ]),
            ErrorCode::InvalidInput,
        ),
        (
            "empty identifier",
            Value::map(vec![(1, Value::Uint(1)), (2, Value::text("")), (3, fp())]),
            ErrorCode::Malformed,
        ),
        (
            "identifier too long",
            Value::map(vec![
                (1, Value::Uint(1)),
                (2, Value::text(&format!("a.{}", "b".repeat(254)))),
                (3, fp()),
            ]),
            ErrorCode::Malformed,
        ),
        (
            "short fingerprint",
            Value::map(vec![
                (1, Value::Uint(1)),
                (2, id()),
                (3, Value::bytes(&[7; 31])),
            ]),
            ErrorCode::Malformed,
        ),
        (
            "fingerprint in hexadecimal text",
            Value::map(vec![
                (1, Value::Uint(1)),
                (2, id()),
                (3, Value::text(&"07".repeat(32))),
            ]),
            ErrorCode::Malformed,
        ),
        (
            "no fingerprint",
            Value::map(vec![(1, Value::Uint(1)), (2, id())]),
            ErrorCode::Malformed,
        ),
        (
            "unknown key",
            Value::map(vec![
                (1, Value::Uint(1)),
                (2, id()),
                (3, fp()),
                (4, Value::Bool(true)),
            ]),
            ErrorCode::Malformed,
        ),
        (
            "a text",
            Value::text("com.example.app"),
            ErrorCode::Malformed,
        ),
    ] {
        assert_eq!(match_app(value), code, "{what}");
    }
    // `MatchApp` and `ReadApps` take one argument and nothing else.
    let b = versioned(
        21,
        Op::MatchApp,
        Value::map(vec![(1, app.to_value()), (2, Value::Bool(true))]),
    );
    assert_eq!(refused(&b), (3, ErrorCode::Malformed));
    let b = versioned(
        21,
        Op::ReadApps,
        Value::map(vec![(1, sel.to_value()), (2, Value::Bool(true))]),
    );
    assert_eq!(refused(&b), (3, ErrorCode::Malformed));

    // A reply that holds a bad link, or too many, is refused by the client.
    let reply = |links: Vec<Value>| {
        encode_map(vec![
            (1, Value::Uint(21)),
            (2, Value::Uint(3)),
            (3, Value::Uint(0)),
            (4, Value::map(vec![(1, Value::Array(links))])),
        ])
    };
    assert!(Reply::decode(Op::ReadApps, &reply(vec![app.to_value()])).is_ok());
    assert!(Reply::decode(Op::ReadApps, &reply(vec![Value::text("com.example.app")])).is_err());
    assert!(Reply::decode(
        Op::ReadApps,
        &reply(many.iter().map(|l| l.to_value()).collect())
    )
    .is_err());

    // Nothing of a link is printed.
    let shown = format!(
        "{:?} {:?}",
        app,
        Request::MatchApp {
            app: app.clone(),
            logins: false
        }
    );
    assert!(
        !shown.contains("instagram") && !shown.contains("171"),
        "{shown}"
    );
}

/// `Search` (version 26, HIR-90, `docs/api-locale.md` § 33).
#[test]
fn search_is_version_26() {
    assert!(SUPPORTED_VERSIONS.contains(&SEARCH_VERSION));
    let z = |t: &str| Zeroizing::new(t.to_owned());
    for include_trash in [false, true] {
        let r = Request::Search {
            query: z("impot"),
            include_trash,
        };
        let (_, v, back) = Request::decode_versioned(&r.encode(3).unwrap()).unwrap();
        assert_eq!(v, 26);
        assert!(back == r);
    }
    for suggested in [false, true] {
        reply_round_trip(
            Op::Search,
            Ok(Reply::Found {
                entries: vec![],
                lockers: vec![LockerEntry {
                    id: [1; 16],
                    name: z("Personnel"),
                    personal: true,
                }],
                suggested,
            }),
        );
    }
    let request =
        |version, args| wire::encode_request(version, 1, Op::Search as u64, args).unwrap();
    let code = |b: &[u8]| Request::decode(b).map(|_| ()).unwrap_err().1;
    let query = |q: &str| Value::map(vec![(1, Value::text(q))]);
    // Unknown before version 26.
    assert_eq!(
        code(&request(24, Some(query("a")))),
        ErrorCode::UnknownOperation
    );
    // The text is required and bounded; no other key.
    assert!(Request::decode(&request(26, None)).is_err());
    assert!(Request::decode(&request(26, Some(Value::map(vec![])))).is_err());
    assert!(Request::decode(&request(26, Some(query(&"a".repeat(MAX_QUERY + 1))))).is_err());
    let extra = Value::map(vec![(1, Value::text("a")), (3, Value::Bool(true))]);
    assert_eq!(code(&request(26, Some(extra))), ErrorCode::Malformed);
    // Whether these are suggestions is always said.
    let empty = || Value::Array(vec![]);
    let reply =
        wire::encode_reply(26, 1, 0, Some(Value::map(vec![(1, empty()), (2, empty())]))).unwrap();
    assert!(Reply::decode(Op::Search, &reply).is_err());
}

// -----------------------------------------------------------------------------------------
// Other logins (version 24, ADR 0107, docs/api-locale.md § 31)
// -----------------------------------------------------------------------------------------

/// Everything that names or asks for other logins goes in version 24; the same requests
/// without them keep their earlier version.
#[test]
fn other_logins_are_version_24() {
    const { assert!(PROTOCOL_VERSION >= LOGINS_VERSION) };
    assert!(SUPPORTED_VERSIONS.contains(&LOGINS_VERSION));
    let sel = Selector::Id {
        locker: [1; 16],
        id: [2; 16],
    };
    let phone = Login::new("06 12 34 56 78", Some("téléphone"));
    let mail = Login::new("camille@exemple.org", None);
    let list = |logins| Request::List {
        query: Some(z("camille")),
        include_trash: true,
        logins,
    };
    let web = |logins| Request::Match {
        origin: "https://a.example".into(),
        logins,
    };
    let in_app = |logins| Request::MatchApp {
        app: link("com.example.app", 1),
        logins,
    };
    let fill = |login| Request::Fill {
        locker: [1; 16],
        id: [2; 16],
        origin: "https://a.example".into(),
        login,
    };
    let fill_app = |login| Request::FillApp {
        locker: [1; 16],
        id: [2; 16],
        app: link("com.example.app", 1),
        login,
    };
    let create = |logins| Request::CreateIn {
        locker: [1; 16],
        folder: None,
        secret_type: SecretType::Password,
        fields: vec![(Field::Title, ApiValue::Text(z("t")))],
        urls: vec![],
        tags: vec![],
        logins,
    };
    let update = |add: Vec<Login>, remove: Vec<Login>| Request::Update {
        selector: sel.clone(),
        set: vec![(Field::Username, ApiValue::Text(z("camille")))],
        clear: vec![],
        sets: SetChanges {
            add_logins: add,
            remove_logins: remove,
            ..SetChanges::default()
        },
    };
    let value = || Some(z("06 12 34 56 78"));
    for (with, without, earlier) in [
        (list(true), list(false), 1),
        (web(true), web(false), 2),
        (in_app(true), in_app(false), 21),
        (fill(value()), fill(None), 2),
        (fill_app(value()), fill_app(None), 21),
        (
            create(vec![phone.clone(), mail.clone()]),
            create(vec![]),
            19,
        ),
        (
            update(vec![phone.clone()], vec![mail.clone()]),
            update(vec![], vec![]),
            1,
        ),
    ] {
        for (r, v) in [(with, 24), (without, earlier)] {
            assert_eq!(r.min_version(), v, "{r:?}");
            let b = r.encode(3).unwrap();
            assert!(Request::decode_versioned(&b).unwrap() == (3, v, r));
        }
    }
    let read = Request::ReadLogins {
        selector: sel.clone(),
    };
    assert_eq!(read.min_version(), 24);
    assert!(Request::decode_versioned(&read.encode(3).unwrap()).unwrap() == (3, 24, read));

    // The new keys in an earlier version, and values out of the rules.
    let origin = || (3, Value::text("https://a.example"));
    let ids = || {
        vec![
            (1, Value::bytes(&[1; 16])),
            (2, Value::bytes(&[2; 16])),
            origin(),
        ]
    };
    let selector = || (1, sel.to_value());
    let request = |v: u64, op: Op, args: Vec<(u64, Value)>| {
        let b = encode_map(vec![
            (1, Value::Uint(v)),
            (2, Value::Uint(3)),
            (3, Value::Uint(op as u64)),
            (4, Value::map(args)),
        ]);
        refused(&b).1
    };
    let with = |mut args: Vec<(u64, Value)>, key: u64, v: Value| {
        args.push((key, v));
        args
    };
    let logins = |l: &[&Login]| Value::Array(l.iter().map(|l| l.to_value()).collect());
    for (op, args) in [
        (Op::List, vec![(3, Value::Bool(true))]),
        (
            Op::Match,
            vec![
                (1, Value::text("https://a.example")),
                (2, Value::Bool(true)),
            ],
        ),
        (Op::Fill, with(ids(), 4, Value::text("x"))),
        (Op::Update, with(vec![selector()], 10, logins(&[&mail]))),
    ] {
        assert_eq!(request(23, op, args), ErrorCode::Malformed, "{op:?}");
    }
    assert_eq!(
        request(23, Op::ReadLogins, vec![selector()]),
        ErrorCode::UnknownOperation
    );
    let long = "a".repeat(MAX_LOGIN + 1);
    for bad in ["", long.as_str()] {
        let args = with(ids(), 4, Value::text(bad));
        assert_eq!(request(24, Op::Fill, args), ErrorCode::Malformed);
        let args = with(vec![selector()], 10, logins(&[&Login::new(bad, None)]));
        assert_eq!(request(24, Op::Update, args), ErrorCode::Malformed);
    }
    for bad in [Value::Array(Vec::new()), logins(&[&mail, &mail])] {
        let args = with(vec![selector()], 10, bad);
        assert_eq!(request(24, Op::Update, args), ErrorCode::Malformed);
    }
    let both = with(vec![selector()], 10, logins(&[&mail]));
    let both = with(both, 11, logins(&[&mail]));
    assert_eq!(request(24, Op::Update, both), ErrorCode::InvalidInput);
}

/// A client that did not ask for the other logins never receives the key it does not know.
#[test]
fn replies_with_other_logins_exist_in_version_24_only() {
    let entry = |logins| ListEntry {
        locker: [1; 16],
        id: [2; 16],
        secret_type: 1,
        title: z("Boutique"),
        username: Some(z("camille")),
        hosts: vec![],
        tags: vec![],
        favorite: false,
        state: 0,
        logins,
    };
    let phone = Login::new("06 12 34 56 78", Some("téléphone"));
    for (op, reply) in [
        (Op::Match, Reply::Matches(vec![entry(vec![phone.clone()])])),
        (
            Op::List,
            Reply::List {
                entries: vec![entry(vec![]), entry(vec![phone.clone()])],
                lockers: vec![],
            },
        ),
        (Op::ReadLogins, Reply::Logins(vec![phone])),
        (Op::ReadLogins, Reply::Logins(vec![])),
    ] {
        assert!(Reply::encode_versioned(23, 3, &Ok(reply.clone())).is_err());
        reply_round_trip(op, Ok(reply));
    }
    assert!(Reply::encode_versioned(1, 3, &Ok(Reply::Matches(vec![]))).is_err());
    let plain = Reply::List {
        entries: vec![entry(vec![])],
        lockers: vec![],
    };
    assert!(Reply::encode_versioned(1, 3, &Ok(plain)).is_ok());
}
