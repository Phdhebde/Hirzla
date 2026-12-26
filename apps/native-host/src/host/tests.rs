//! The host's checks and translations, against a fake core that records what it receives.
#![allow(clippy::unwrap_used, clippy::panic)]

use hirzla_core::proto::{ErrorCode, ErrorReply, StatusInfo};
use hirzla_keystore::platform::{HardeningReport, HardeningStatus};
use hirzla_vault::secret::Login;

use super::*;

#[derive(Default)]
struct Fake {
    seen: Vec<Request>,
    reply: Option<Result<Reply, ErrorReply>>,
    passkeys: Vec<PasskeyRequest>,
    passkey_reply: Option<Result<PasskeyReply, PasskeyCode>>,
}

impl CoreLink for Fake {
    fn call(&mut self, request: &Request) -> Result<Reply, ClientError> {
        self.seen.push(request.clone());
        match self.reply.take() {
            Some(Ok(r)) => Ok(r),
            Some(Err(e)) => Err(ClientError::Refused(e)),
            None => Ok(Reply::Done),
        }
    }

    fn call_passkey(
        &mut self,
        request: &PasskeyRequest,
    ) -> Result<Result<PasskeyReply, PasskeyCode>, ClientError> {
        self.passkeys.push(request.clone());
        Ok(self
            .passkey_reply
            .take()
            .unwrap_or(Err(PasskeyCode::General(ErrorCode::NotFound))))
    }
}

fn z(s: &str) -> Zeroizing<String> {
    Zeroizing::new(s.to_owned())
}

fn run(fake: &mut Fake, input: &str) -> String {
    respond(fake, input.as_bytes()).to_string()
}

const LOCKER: &str = "01010101010101010101010101010101";
const ID: &str = "02020202020202020202020202020202";

#[test]
fn malformed_messages_never_reach_the_core() {
    for (input, error) in [
        ("", "bad_request"),
        ("{}", "bad_request"),
        ("[]", "bad_request"),
        (r#"{"type":"read"}"#, "bad_request"),
        (r#"{"type":"list"}"#, "bad_request"),
        (r#"{"type":"unlock","password":"x"}"#, "bad_request"),
        (r#"{"type":"status","extra":1}"#, "bad_request"),
        (r#"{"type":1}"#, "bad_request"),
        (r#"{"type":"match"}"#, "bad_request"),
        (r#"{"type":"match","origin":1}"#, "bad_request"),
        (
            r#"{"type":"match","origin":"http://bank.example"}"#,
            "invalid_origin",
        ),
        (
            r#"{"type":"match","origin":"https://bank.example/"}"#,
            "invalid_origin",
        ),
        (
            r#"{"type":"match","origin":"https://BANK.example"}"#,
            "invalid_origin",
        ),
        (
            r#"{"type":"match","origin":"chrome-extension://abc"}"#,
            "invalid_origin",
        ),
        (
            r#"{"type":"fill","origin":"https://bank.example","locker":"01","id":"02"}"#,
            "bad_request",
        ),
        (
            r#"{"type":"fill","origin":"https://bank.example","locker":"0101010101010101010101010101010G","id":"02020202020202020202020202020202"}"#,
            "bad_request",
        ),
        (
            r#"{"type":"fill","origin":"https://bank.example","locker":"01010101010101010101010101010101"}"#,
            "bad_request",
        ),
        (
            r#"{"type":"fill","origin":"https://bank.example","locker":"01010101010101010101010101010101","id":"02020202020202020202020202020202","login":""}"#,
            "invalid_input",
        ),
        (
            r#"{"type":"fill","origin":"https://bank.example","locker":"01010101010101010101010101010101","id":"02020202020202020202020202020202","login":1}"#,
            "bad_request",
        ),
        (
            r#"{"type":"save","origin":"https://bank.example"}"#,
            "bad_request",
        ),
        (
            r#"{"type":"save","origin":"https://bank.example","password":""}"#,
            "invalid_input",
        ),
        (
            r#"{"type":"save","origin":"https://bank.example","password":"p","username":"a\nb"}"#,
            "invalid_input",
        ),
        (r#"{"type":"generate","length":7}"#, "invalid_input"),
        (r#"{"type":"generate","length":129}"#, "invalid_input"),
        (r#"{"type":"generate","length":"20"}"#, "bad_request"),
        (r#"{"type":"generate","symbols":1}"#, "bad_request"),
    ] {
        let mut fake = Fake::default();
        let out = run(&mut fake, input);
        assert_eq!(
            out,
            format!("{{\"ok\":false,\"error\":\"{error}\"}}"),
            "{input}"
        );
        assert!(fake.seen.is_empty(), "{input}");
    }
    let long = format!(
        r#"{{"type":"save","origin":"https://bank.example","password":"{}"}}"#,
        "a".repeat(4097)
    );
    assert!(run(&mut Fake::default(), &long).contains("invalid_input"));
}

#[test]
fn status_and_lock() {
    let mut fake = Fake {
        reply: Some(Ok(Reply::Status(StatusInfo {
            state: VaultState::Locked,
            auto_lock_s: 300,
            clipboard_clear_s: 30,
            hardening: HardeningReport {
                memory_locked: HardeningStatus::Failed,
                dumps_disabled: HardeningStatus::Applied,
                tracing_blocked: HardeningStatus::Applied,
            },
            core_version: "0.0.0".into(),
            versions: vec![1, 2],
        }))),
        ..Fake::default()
    };
    assert_eq!(
        run(&mut fake, r#"{"type":"status"}"#),
        r#"{"ok":true,"state":"locked"}"#
    );
    assert_eq!(run(&mut fake, r#"{"type":"lock"}"#), r#"{"ok":true}"#);
    assert!(matches!(fake.seen[..], [Request::Status, Request::Lock]));
}

/// ADR 0071: the host passes the call on and starts nothing; without a listening
/// application it says so.
#[test]
fn show_asks_the_core_for_the_application_window() {
    for (flag, want) in [
        (true, r#"{"ok":true}"#),
        (false, r#"{"ok":false,"error":"no_app"}"#),
    ] {
        let mut fake = Fake {
            reply: Some(Ok(Reply::Flag(flag))),
            ..Fake::default()
        };
        assert_eq!(run(&mut fake, r#"{"type":"show"}"#), want);
        assert!(matches!(fake.seen[..], [Request::ShowApp]));
    }
    // It carries nothing.
    assert!(run(
        &mut Fake::default(),
        r#"{"type":"show","origin":"https://a.example"}"#
    )
    .contains("bad_request"));
}

#[test]
fn match_lists_index_data_only() {
    let mut fake = Fake {
        reply: Some(Ok(Reply::Matches(vec![ListEntry {
            locker: [1; 16],
            id: [2; 16],
            secret_type: 1,
            title: z("Banque <b>"),
            username: Some(z("max")),
            hosts: vec!["bank.example".into()],
            tags: vec![],
            favorite: false,
            state: 0,
            logins: Vec::new(),
        }]))),
        ..Fake::default()
    };
    let out = run(
        &mut fake,
        r#"{"type":"match","origin":"https://bank.example"}"#,
    );
    assert_eq!(
        out,
        format!(
            r#"{{"ok":true,"entries":[{{"locker":"{LOCKER}","id":"{ID}","title":"Banque \u003cb\u003e","username":"max"}}],"truncated":false}}"#
        )
    );
    match &fake.seen[..] {
        [Request::Match { origin, .. }] => assert_eq!(origin, "https://bank.example"),
        other => panic!("{other:?}"),
    }
}

fn entry(title: &str, logins: Vec<Login>) -> ListEntry {
    ListEntry {
        locker: [1; 16],
        id: [2; 16],
        secret_type: 1,
        title: z(title),
        username: Some(z("max")),
        hosts: vec!["bank.example".into()],
        tags: vec![],
        favorite: false,
        state: 0,
        logins,
    }
}

const MATCH: &str = r#"{"type":"match","origin":"https://bank.example"}"#;

/// ADR 0107 § 4: the other logins of a secret, with their label.
#[test]
fn match_gives_the_other_logins() {
    let logins = vec![
        Login {
            value: z("+33 6 12 34 56 78"),
            label: Some(z("téléphone")),
        },
        Login {
            value: z("max@bank.example"),
            label: None,
        },
    ];
    let mut fake = Fake {
        reply: Some(Ok(Reply::Matches(vec![entry("Banque", logins)]))),
        ..Fake::default()
    };
    assert_eq!(
        run(&mut fake, MATCH),
        format!(
            r#"{{"ok":true,"entries":[{{"locker":"{LOCKER}","id":"{ID}","title":"Banque","username":"max","logins":[{{"value":"+33 6 12 34 56 78","label":"téléphone"}},{{"value":"max@bank.example"}}]}}],"truncated":false}}"#
        )
    );
    assert!(matches!(
        fake.seen[..],
        [Request::Match { logins: true, .. }]
    ));
}

/// Too many logins to fit in one message: every entry is still listed.
#[test]
fn the_other_logins_never_hide_an_entry() {
    let many = || {
        (0..64)
            .map(|i| Login {
                value: z(&format!("{i:02}{}", "<".repeat(1022))),
                label: Some(z(&"<".repeat(128))),
            })
            .collect()
    };
    let entries = (0..8).map(|i| entry(&format!("E{i}"), many())).collect();
    let mut fake = Fake {
        reply: Some(Ok(Reply::Matches(entries))),
        ..Fake::default()
    };
    let out = run(&mut fake, MATCH);
    assert!(out.len() <= MAX_REPLY);
    assert!(out.contains(r#""title":"E7""#) && out.contains(r#""truncated":false"#));
    let listed = out.matches(r#""logins":["#).count();
    assert!((1..8).contains(&listed), "{listed}");
}

/// A core that does not know the other logins is asked again without them.
#[test]
fn an_older_core_still_answers_match() {
    struct Older(Vec<bool>);
    impl CoreLink for Older {
        fn call(&mut self, request: &Request) -> Result<Reply, ClientError> {
            let Request::Match { logins, .. } = request else {
                panic!("{request:?}")
            };
            self.0.push(*logins);
            if *logins {
                return Err(ClientError::Refused(ErrorReply::new(
                    ErrorCode::UnsupportedVersion,
                )));
            }
            Ok(Reply::Matches(vec![entry("Banque", Vec::new())]))
        }

        fn call_passkey(
            &mut self,
            _: &PasskeyRequest,
        ) -> Result<Result<PasskeyReply, PasskeyCode>, ClientError> {
            Err(ClientError::NotRunning)
        }
    }
    let mut core = Older(Vec::new());
    let out = respond(&mut core, MATCH.as_bytes());
    assert!(out.contains(r#""username":"max""#) && !out.contains("logins"));
    assert_eq!(core.0, [true, false]);
}

/// The login wanted goes to the core as is; the core decides whether the secret holds it.
#[test]
fn fill_names_the_login_wanted() {
    let mut fake = Fake {
        reply: Some(Err(ErrorReply::new(ErrorCode::NotFound))),
        ..Fake::default()
    };
    let out = run(
        &mut fake,
        &format!(
            r#"{{"type":"fill","origin":"https://bank.example","locker":"{LOCKER}","id":"{ID}","login":"max@bank.example"}}"#
        ),
    );
    assert_eq!(out, r#"{"ok":false,"error":"not_found"}"#);
    match &fake.seen[..] {
        [Request::Fill { login: Some(l), .. }] => assert_eq!(l.as_str(), "max@bank.example"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn fill_passes_the_origin_and_returns_the_login() {
    let mut fake = Fake {
        reply: Some(Ok(Reply::Filled {
            username: Some(z("max")),
            password: z("p\"w"),
        })),
        ..Fake::default()
    };
    let out = run(
        &mut fake,
        &format!(
            r#"{{"type":"fill","origin":"https://bank.example:8443","locker":"{LOCKER}","id":"{ID}"}}"#
        ),
    );
    assert_eq!(out, r#"{"ok":true,"username":"max","password":"p\"w"}"#);
    match &fake.seen[..] {
        [Request::Fill {
            locker,
            id,
            origin,
            login: None,
        }] => {
            assert_eq!((*locker, *id), ([1; 16], [2; 16]));
            assert_eq!(origin, "https://bank.example:8443");
        }
        other => panic!("{other:?}"),
    }
    // The core's refusal is passed on by name, without detail.
    let mut fake = Fake {
        reply: Some(Err(ErrorReply::new(ErrorCode::NotFound))),
        ..Fake::default()
    };
    let out = run(
        &mut fake,
        &format!(
            r#"{{"type":"fill","origin":"https://bank.example","locker":"{LOCKER}","id":"{ID}"}}"#
        ),
    );
    assert_eq!(out, r#"{"ok":false,"error":"not_found"}"#);
}

#[test]
fn save_creates_a_password_secret_bound_to_the_origin() {
    let mut fake = Fake {
        reply: Some(Ok(Reply::Created {
            locker: [1; 16],
            id: [2; 16],
        })),
        ..Fake::default()
    };
    let out = run(
        &mut fake,
        r#"{"type":"save","origin":"https://bank.example","username":"max","password":"pw"}"#,
    );
    assert_eq!(out, r#"{"ok":true}"#);
    match &fake.seen[..] {
        [Request::Create {
            locker: None,
            secret_type: SecretType::Password,
            fields,
            urls,
            tags,
        }] => {
            assert_eq!(urls.len(), 1);
            assert_eq!(urls[0].as_str(), "https://bank.example");
            assert!(tags.is_empty());
            let get = |f: Field| {
                fields.iter().find(|(k, _)| *k == f).map(|(_, v)| match v {
                    ApiValue::Text(t) => t.to_string(),
                    ApiValue::Bool(_) => panic!(),
                })
            };
            // No title given: the host of the origin.
            assert_eq!(get(Field::Title).as_deref(), Some("bank.example"));
            assert_eq!(get(Field::Username).as_deref(), Some("max"));
            assert_eq!(get(Field::Password).as_deref(), Some("pw"));
        }
        other => panic!("{other:?}"),
    }
}

/// Version 19 (`api-locale.md` § 28): the destinations, then a save into one of them.
#[test]
fn targets_then_save_into_a_locker_and_folder() {
    use hirzla_core::folders::proto::WireFolder;
    let mut fake = Fake {
        reply: Some(Ok(Reply::SaveTargets(vec![
            SaveTarget {
                locker: [1; 16],
                name: z("Personnel"),
                personal: true,
                folders: vec![
                    WireFolder {
                        id: [5; 16],
                        name: z("Banques \"pro\""),
                        parent: None,
                    },
                    WireFolder {
                        id: [6; 16],
                        name: z("Sous"),
                        parent: Some([5; 16]),
                    },
                ],
            },
            SaveTarget {
                locker: [3; 16],
                name: z("Équipe"),
                personal: false,
                folders: vec![],
            },
        ]))),
        ..Fake::default()
    };
    let out = run(&mut fake, r#"{"type":"targets"}"#);
    assert_eq!(
        out,
        concat!(
            r#"{"ok":true,"lockers":[{"locker":"01010101010101010101010101010101","name":"Personnel","personal":true,"folders":["#,
            r#"{"folder":"05050505050505050505050505050505","name":"Banques \"pro\""},"#,
            r#"{"folder":"06060606060606060606060606060606","name":"Sous","parent":"05050505050505050505050505050505"}]},"#,
            r#"{"locker":"03030303030303030303030303030303","name":"Équipe","personal":false,"folders":[]}]}"#
        )
    );
    assert!(matches!(fake.seen[..], [Request::SaveTargets]));

    let mut fake = Fake {
        reply: Some(Ok(Reply::Created {
            locker: [3; 16],
            id: [2; 16],
        })),
        ..Fake::default()
    };
    let out = run(
        &mut fake,
        r#"{"type":"save","origin":"https://bank.example","password":"pw","locker":"03030303030303030303030303030303","folder":"05050505050505050505050505050505"}"#,
    );
    assert_eq!(out, r#"{"ok":true}"#);
    match &fake.seen[..] {
        [Request::CreateIn {
            locker,
            folder,
            secret_type: SecretType::Password,
            urls,
            ..
        }] => {
            assert_eq!(*locker, [3; 16]);
            assert_eq!(*folder, Some([5; 16]));
            assert_eq!(urls[0].as_str(), "https://bank.example");
        }
        other => panic!("{other:?}"),
    }
    // A folder without its locker, or a malformed identifier: refused by the host.
    for bad in [
        r#"{"type":"save","origin":"https://bank.example","password":"pw","folder":"05050505050505050505050505050505"}"#,
        r#"{"type":"save","origin":"https://bank.example","password":"pw","locker":"0303"}"#,
        r#"{"type":"targets","extra":1}"#,
    ] {
        let mut fake = Fake::default();
        assert_eq!(run(&mut fake, bad), r#"{"ok":false,"error":"bad_request"}"#);
        assert!(fake.seen.is_empty());
    }
    // An older core: the refusal is named.
    let mut fake = Fake {
        reply: Some(Err(ErrorReply::new(ErrorCode::UnsupportedVersion))),
        ..Fake::default()
    };
    assert_eq!(
        run(&mut fake, r#"{"type":"targets"}"#),
        r#"{"ok":false,"error":"unsupported_version"}"#
    );
}

#[test]
fn generate_asks_the_core() {
    let mut fake = Fake {
        reply: Some(Ok(Reply::Generated(z("abcDEF123")))),
        ..Fake::default()
    };
    let out = run(
        &mut fake,
        r#"{"type":"generate","length":24,"symbols":false}"#,
    );
    assert_eq!(out, r#"{"ok":true,"password":"abcDEF123"}"#);
    match &fake.seen[..] {
        [Request::Generate { length, classes }] => {
            assert_eq!(*length, 24);
            assert_eq!(*classes, classes::LOWER | classes::UPPER | classes::DIGITS);
        }
        other => panic!("{other:?}"),
    }
    let mut fake = Fake::default();
    run(&mut fake, r#"{"type":"generate"}"#);
    assert!(matches!(
        fake.seen[..],
        [Request::Generate {
            length: 20,
            classes: classes::ALL
        }]
    ));
}

#[test]
fn a_large_listing_is_cut_to_fit_one_message() {
    let big = "t".repeat(100_000);
    let entries: Vec<ListEntry> = (0..20u8)
        .map(|i| ListEntry {
            locker: [i; 16],
            id: [i; 16],
            secret_type: 1,
            title: z(&big),
            username: None,
            hosts: vec![],
            tags: vec![],
            favorite: false,
            state: 0,
            logins: Vec::new(),
        })
        .collect();
    let tagged: Vec<(Option<&VaultTag>, ListEntry)> =
        entries.into_iter().map(|e| (None, e)).collect();
    let out = entries_json(&tagged);
    assert!(out.len() <= MAX_REPLY);
    assert!(out.ends_with("\"truncated\":true}"));
}

#[test]
fn debug_hides_what_the_extension_sent() {
    let r = parse_request(
        br#"{"type":"save","origin":"https://bank.example","username":"hunter2-user","password":"hunter2-pass"}"#,
    )
    .unwrap();
    assert!(!format!("{r:?}").contains("hunter2"));
}

// -----------------------------------------------------------------------------------------
// Passkeys (ADR 0079 § 5)
// -----------------------------------------------------------------------------------------

mod passkeys {
    use hirzla_core::passkey::proto::{
        Assertion, Candidate, CreateArgs, Created, PasskeyCode, PasskeyReply, PasskeyRequest,
        UserVerification,
    };

    use super::*;

    const ORIGIN: &str = "https://login.example.com";
    /// 32 bytes of 0x11, base64url.
    const CHALLENGE: &str = "ERERERERERERERERERERERERERERERERERERERERERE";

    #[test]
    fn create_is_translated() {
        let mut fake = Fake {
            passkey_reply: Some(Ok(PasskeyReply::Created(Box::new(Created {
                locker: [1; 16],
                id: [2; 16],
                credential_id: vec![0xfb; 3],
                client_data_json: b"{}".to_vec(),
                attestation_object: vec![0xa0],
                authenticator_data: vec![0; 3],
                public_key: vec![0x30],
                algorithm: -7,
            })))),
            ..Fake::default()
        };
        let out = run(
            &mut fake,
            &format!(
                r#"{{"type":"passkey_create","origin":"{ORIGIN}","rpId":"example.com","rpName":"Exemple","challenge":"{CHALLENGE}","userId":"AQID","userName":"alice","displayName":"Alice","algs":"-8,-7","exclude":"AQ,Ag","uv":"required"}}"#
            ),
        );
        assert_eq!(
            out,
            r#"{"ok":true,"credential":"-_v7","clientData":"e30","attestation":"oA","authData":"AAAA","publicKey":"MA","alg":-7}"#
        );
        let expected = PasskeyRequest::Create(Box::new(CreateArgs {
            origin: ORIGIN.to_owned(),
            rp_id: "example.com".to_owned(),
            challenge: vec![0x11; 32],
            user_id: vec![1, 2, 3],
            user_name: z("alice"),
            display_name: Some(z("Alice")),
            algorithms: vec![-8, -7],
            exclude: vec![vec![1], vec![2]],
            uv: UserVerification::Required,
            rp_name: Some(z("Exemple")),
            locker: None,
            folder: None,
        }));
        assert!(fake.passkeys == vec![expected]);
    }

    #[test]
    fn candidates_and_assert_are_translated() {
        let mut fake = Fake {
            passkey_reply: Some(Ok(PasskeyReply::Candidates(vec![Candidate {
                locker: [1; 16],
                id: [2; 16],
                credential_id: vec![7; 2],
                title: z("Exemple \"pro\""),
                user_name: Some(z("alice")),
                display_name: None,
            }]))),
            ..Fake::default()
        };
        let out = run(
            &mut fake,
            &format!(r#"{{"type":"passkey_candidates","origin":"{ORIGIN}","rpId":"example.com"}}"#),
        );
        assert_eq!(
            out,
            format!(
                r#"{{"ok":true,"candidates":[{{"locker":"{LOCKER}","id":"{ID}","credential":"Bwc","title":"Exemple \"pro\"","userName":"alice"}}]}}"#
            )
        );

        fake.passkey_reply = Some(Ok(PasskeyReply::Assertion(Box::new(Assertion {
            credential_id: vec![7; 2],
            client_data_json: b"{}".to_vec(),
            authenticator_data: vec![0; 3],
            signature: vec![9; 3],
            user_handle: Some(vec![1]),
        }))));
        let out = run(
            &mut fake,
            &format!(
                r#"{{"type":"passkey_assert","origin":"{ORIGIN}","rpId":"example.com","challenge":"{CHALLENGE}","locker":"{LOCKER}","id":"{ID}","uv":"preferred"}}"#
            ),
        );
        assert_eq!(
            out,
            r#"{"ok":true,"credential":"Bwc","clientData":"e30","authData":"AAAA","signature":"CQkJ","userHandle":"AQ"}"#
        );
        assert!(matches!(
            fake.passkeys.last(),
            Some(PasskeyRequest::Assert {
                uv: UserVerification::Preferred,
                ..
            })
        ));
    }

    #[test]
    fn refusals_of_the_core_are_named() {
        for (code, name) in [
            (PasskeyCode::VerificationRequired, "verification_required"),
            (PasskeyCode::CredentialExcluded, "credential_excluded"),
            (PasskeyCode::AlgorithmUnsupported, "algorithm_unsupported"),
            (PasskeyCode::General(ErrorCode::Locked), "locked"),
        ] {
            let mut fake = Fake {
                passkey_reply: Some(Err(code)),
                ..Fake::default()
            };
            let out = run(
                &mut fake,
                &format!(
                    r#"{{"type":"passkey_candidates","origin":"{ORIGIN}","rpId":"example.com"}}"#
                ),
            );
            assert_eq!(out, format!(r#"{{"ok":false,"error":"{name}"}}"#));
        }
    }

    #[test]
    fn malformed_passkey_messages_never_reach_the_core() {
        let mut fake = Fake::default();
        for (input, error) in [
            (r#"{"type":"passkey_sign"}"#.to_owned(), "bad_request"),
            (
                format!(r#"{{"type":"passkey_candidates","origin":"{ORIGIN}"}}"#),
                "bad_request",
            ),
            (
                r#"{"type":"passkey_candidates","origin":"http://example.com","rpId":"example.com"}"#
                    .to_owned(),
                "invalid_origin",
            ),
            (
                format!(r#"{{"type":"passkey_candidates","origin":"{ORIGIN}","rpId":"example.com","extra":"x"}}"#),
                "bad_request",
            ),
            (
                format!(r#"{{"type":"passkey_candidates","origin":"{ORIGIN}","rpId":"example.com","allow":"!!"}}"#),
                "invalid_input",
            ),
            // A challenge too short, padding, a bad uv.
            (
                format!(r#"{{"type":"passkey_assert","origin":"{ORIGIN}","rpId":"example.com","challenge":"AQID","locker":"{LOCKER}","id":"{ID}"}}"#),
                "invalid_input",
            ),
            (
                format!(r#"{{"type":"passkey_assert","origin":"{ORIGIN}","rpId":"example.com","challenge":"{CHALLENGE}=","locker":"{LOCKER}","id":"{ID}"}}"#),
                "invalid_input",
            ),
            (
                format!(r#"{{"type":"passkey_assert","origin":"{ORIGIN}","rpId":"example.com","challenge":"{CHALLENGE}","locker":"{LOCKER}","id":"{ID}","uv":"always"}}"#),
                "invalid_input",
            ),
            // No algorithm, a non-numeric one, an empty user handle.
            (
                format!(r#"{{"type":"passkey_create","origin":"{ORIGIN}","rpId":"example.com","challenge":"{CHALLENGE}","userId":"AQ","algs":""}}"#),
                "invalid_input",
            ),
            (
                format!(r#"{{"type":"passkey_create","origin":"{ORIGIN}","rpId":"example.com","challenge":"{CHALLENGE}","userId":"AQ","algs":"ES256"}}"#),
                "invalid_input",
            ),
            (
                format!(r#"{{"type":"passkey_create","origin":"{ORIGIN}","rpId":"example.com","challenge":"{CHALLENGE}","userId":"","algs":"-7"}}"#),
                "invalid_input",
            ),
        ] {
            assert_eq!(
                run(&mut fake, &input),
                format!(r#"{{"ok":false,"error":"{error}"}}"#),
                "{input}"
            );
        }
        assert!(fake.passkeys.is_empty());
    }
}

// --- Several vaults (`docs/api-locale.md` § 25.11) ------------------------------------------

/// A core of one vault: a fixed state, the logins it holds, and what it received.
struct Vaulted {
    /// `None`: the core cannot be reached.
    state: Option<VaultState>,
    titles: Vec<&'static str>,
    app: bool,
    seen: Vec<Request>,
    passkeys: Vec<PasskeyRequest>,
}

impl Vaulted {
    fn new(state: Option<VaultState>, titles: &[&'static str]) -> Vaulted {
        Vaulted {
            state,
            titles: titles.to_vec(),
            app: false,
            seen: Vec::new(),
            passkeys: Vec::new(),
        }
    }
}

impl CoreLink for Vaulted {
    fn call(&mut self, request: &Request) -> Result<Reply, ClientError> {
        let Some(state) = self.state else {
            return Err(ClientError::NotRunning);
        };
        self.seen.push(request.clone());
        let locked = || Err(ClientError::Refused(ErrorReply::new(ErrorCode::Locked)));
        match request {
            Request::Status => Ok(Reply::Status(StatusInfo {
                state,
                auto_lock_s: 300,
                clipboard_clear_s: 30,
                hardening: HardeningReport {
                    memory_locked: HardeningStatus::Applied,
                    dumps_disabled: HardeningStatus::Applied,
                    tracing_blocked: HardeningStatus::Applied,
                },
                core_version: "0.0.0".into(),
                versions: vec![16],
            })),
            Request::ShowApp => Ok(Reply::Flag(self.app)),
            Request::Lock => {
                self.state = Some(VaultState::Locked);
                Ok(Reply::Done)
            }
            _ if state != VaultState::Unlocked => locked(),
            Request::Match { .. } => Ok(Reply::Matches(
                self.titles
                    .iter()
                    .enumerate()
                    .map(|(i, t)| ListEntry {
                        locker: [1; 16],
                        id: [u8::try_from(i).unwrap() + 2; 16],
                        secret_type: 1,
                        title: z(t),
                        username: None,
                        hosts: vec![],
                        tags: vec![],
                        favorite: false,
                        state: 0,
                        logins: Vec::new(),
                    })
                    .collect(),
            )),
            Request::Fill { .. } => Ok(Reply::Filled {
                username: None,
                password: z(self.titles.first().copied().unwrap_or("")),
            }),
            Request::Create { .. } => Ok(Reply::Created {
                locker: [1; 16],
                id: [9; 16],
            }),
            _ => Ok(Reply::Done),
        }
    }

    fn call_passkey(
        &mut self,
        request: &PasskeyRequest,
    ) -> Result<Result<PasskeyReply, PasskeyCode>, ClientError> {
        match self.state {
            None => Err(ClientError::NotRunning),
            Some(VaultState::Unlocked) => {
                self.passkeys.push(request.clone());
                Ok(Ok(PasskeyReply::Candidates(Vec::new())))
            }
            Some(_) => Ok(Err(PasskeyCode::General(ErrorCode::Locked))),
        }
    }
}

const VAULT_A: &str = "a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1";
const VAULT_B: &str = "b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2";
const VAULT_C: &str = "c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3";

fn vault(byte: u8, alias: &str, default: bool, core: Vaulted) -> VaultCore<Vaulted> {
    VaultCore {
        tag: Some(VaultTag {
            id: [byte; 16],
            alias: alias.to_owned(),
            default,
        }),
        link: core,
    }
}

/// Personnel (default, open), Client X (open), Mairie (locked).
fn three() -> Vec<VaultCore<Vaulted>> {
    vec![
        vault(
            0xa1,
            "Personnel",
            true,
            Vaulted::new(Some(VaultState::Unlocked), &["Banque"]),
        ),
        vault(
            0xb2,
            "Client X",
            false,
            Vaulted::new(Some(VaultState::Unlocked), &["Console", "Portail"]),
        ),
        vault(
            0xc3,
            "Mairie",
            false,
            Vaulted::new(Some(VaultState::Locked), &["Jamais montré"]),
        ),
    ]
}

fn ask(vaults: &mut [VaultCore<Vaulted>], input: &str) -> String {
    respond_vaults(vaults, input.as_bytes()).to_string()
}

fn asked(v: &VaultCore<Vaulted>, what: fn(&Request) -> bool) -> usize {
    v.link.seen.iter().filter(|r| what(r)).count()
}

#[test]
fn status_names_every_vault_and_the_destination() {
    let mut v = three();
    assert_eq!(
        ask(&mut v, r#"{"type":"status"}"#),
        format!(
            concat!(
                r#"{{"ok":true,"state":"unlocked","vaults":["#,
                r#"{{"state":"unlocked","vault":"{a}","alias":"Personnel","default":true,"target":true}},"#,
                r#"{{"state":"unlocked","vault":"{b}","alias":"Client X"}},"#,
                r#"{{"state":"locked","vault":"{c}","alias":"Mairie"}}]}}"#
            ),
            a = VAULT_A,
            b = VAULT_B,
            c = VAULT_C
        )
    );
    // The default vault locked: the first open vault is the destination.
    v[0].link.state = Some(VaultState::Locked);
    let out = ask(&mut v, r#"{"type":"status"}"#);
    assert!(out.contains(r#""alias":"Client X","target":true"#), "{out}");
    // A core that does not run is unavailable; the whole says locked when nothing is open.
    v[1].link.state = None;
    let out = ask(&mut v, r#"{"type":"status"}"#);
    assert!(out.starts_with(r#"{"ok":true,"state":"locked""#), "{out}");
    assert!(
        out.contains(r#"{"state":"unavailable","vault":"b2"#),
        "{out}"
    );
    // The destination is then the default vault, which will answer that it is locked.
    assert!(out.contains(r#""default":true,"target":true"#), "{out}");
    // One vault named: its state alone, as before.
    assert_eq!(
        ask(
            &mut v,
            &format!(r#"{{"type":"status","vault":"{VAULT_C}"}}"#)
        ),
        r#"{"ok":true,"state":"locked"}"#
    );
    // No core at all: the error of before.
    for x in &mut v {
        x.link.state = None;
    }
    assert_eq!(
        ask(&mut v, r#"{"type":"status"}"#),
        r#"{"ok":false,"error":"core_not_running"}"#
    );
}

#[test]
fn match_asks_every_open_vault_and_marks_each_entry() {
    let mut v = three();
    let out = ask(
        &mut v,
        r#"{"type":"match","origin":"https://bank.example"}"#,
    );
    assert!(out.contains(&format!(
        r#""title":"Banque","vault":"{VAULT_A}","alias":"Personnel""#
    )));
    assert!(out.contains(&format!(
        r#""title":"Console","vault":"{VAULT_B}","alias":"Client X""#
    )));
    assert!(out.contains(r#""title":"Portail""#));
    // The locked vault is not asked, and nothing of it is shown.
    assert!(!out.contains("Jamais") && !out.contains("Mairie"), "{out}");
    let is_match = |r: &Request| matches!(r, Request::Match { .. });
    assert_eq!(
        (
            asked(&v[0], is_match),
            asked(&v[1], is_match),
            asked(&v[2], is_match)
        ),
        (1, 1, 0)
    );
    // One vault named: that vault only.
    let out = ask(
        &mut v,
        &format!(r#"{{"type":"match","origin":"https://bank.example","vault":"{VAULT_B}"}}"#),
    );
    assert!(out.contains("Console") && !out.contains("Banque"), "{out}");
    // Nothing open: locked, without asking any core for logins.
    for x in &mut v {
        x.link.state = Some(VaultState::Locked);
        x.link.seen.clear();
    }
    assert_eq!(
        ask(
            &mut v,
            r#"{"type":"match","origin":"https://bank.example"}"#
        ),
        r#"{"ok":false,"error":"locked"}"#
    );
    assert!(v.iter().all(|x| asked(x, is_match) == 0));
}

#[test]
fn a_login_is_asked_to_the_vault_that_proposed_it() {
    let mut v = three();
    let fill = |vault: &str| {
        format!(
            r#"{{"type":"fill","origin":"https://bank.example","locker":"{LOCKER}","id":"{ID}","vault":"{vault}"}}"#
        )
    };
    let is_fill = |r: &Request| matches!(r, Request::Fill { .. });
    assert!(ask(&mut v, &fill(VAULT_B)).contains(r#""password":"Console""#));
    assert_eq!(
        (
            asked(&v[0], is_fill),
            asked(&v[1], is_fill),
            asked(&v[2], is_fill)
        ),
        (0, 1, 0)
    );
    // A locked vault named answers that it is locked: no other vault is tried.
    assert_eq!(
        ask(&mut v, &fill(VAULT_C)),
        r#"{"ok":false,"error":"locked"}"#
    );
    assert_eq!((asked(&v[0], is_fill), asked(&v[1], is_fill)), (0, 1));
    // A vault that is not in the registry, or a malformed identifier.
    assert_eq!(
        ask(&mut v, &fill("00000000000000000000000000000000")),
        r#"{"ok":false,"error":"unknown_vault"}"#
    );
    assert_eq!(
        ask(&mut v, &fill("A1A1")),
        r#"{"ok":false,"error":"bad_request"}"#
    );
    assert_eq!(
        ask(&mut v, r#"{"type":"status","vault":7}"#),
        r#"{"ok":false,"error":"bad_request"}"#
    );
}

#[test]
fn a_save_goes_to_the_destination_vault_unless_one_is_named() {
    let save = r#"{"type":"save","origin":"https://bank.example","password":"p4ss"}"#;
    let is_create = |r: &Request| matches!(r, Request::Create { .. });
    let mut v = three();
    assert_eq!(ask(&mut v, save), r#"{"ok":true}"#);
    assert_eq!((asked(&v[0], is_create), asked(&v[1], is_create)), (1, 0));
    // The default vault locked: the first open one.
    v[0].link.state = Some(VaultState::Locked);
    assert_eq!(ask(&mut v, save), r#"{"ok":true}"#);
    assert_eq!((asked(&v[0], is_create), asked(&v[1], is_create)), (1, 1));
    // Named: that one, even when another is the destination.
    let named = format!(
        r#"{{"type":"save","origin":"https://bank.example","password":"p4ss","vault":"{VAULT_A}"}}"#
    );
    assert_eq!(ask(&mut v, &named), r#"{"ok":false,"error":"locked"}"#);
    assert_eq!(asked(&v[1], is_create), 1);
}

#[test]
fn lock_reaches_every_vault_and_show_stops_at_the_listening_core() {
    let mut v = three();
    v[1].link.app = true;
    assert_eq!(ask(&mut v, r#"{"type":"show"}"#), r#"{"ok":true}"#);
    let is_show = |r: &Request| matches!(r, Request::ShowApp);
    assert_eq!(
        (
            asked(&v[0], is_show),
            asked(&v[1], is_show),
            asked(&v[2], is_show)
        ),
        (1, 1, 0)
    );
    v[1].link.app = false;
    assert_eq!(
        ask(&mut v, r#"{"type":"show"}"#),
        r#"{"ok":false,"error":"no_app"}"#
    );
    // One core that does not run does not prevent the others from locking.
    v[0].link.state = None;
    assert_eq!(ask(&mut v, r#"{"type":"lock"}"#), r#"{"ok":true}"#);
    assert_eq!(v[1].link.state, Some(VaultState::Locked));
    assert_eq!(v[2].link.state, Some(VaultState::Locked));
}

#[test]
fn passkey_candidates_are_asked_to_every_open_vault() {
    let mut v = three();
    let out = ask(
        &mut v,
        r#"{"type":"passkey_candidates","origin":"https://bank.example","rpId":"bank.example"}"#,
    );
    assert_eq!(out, r#"{"ok":true,"candidates":[]}"#);
    assert_eq!(
        (
            v[0].link.passkeys.len(),
            v[1].link.passkeys.len(),
            v[2].link.passkeys.len()
        ),
        (1, 1, 0)
    );
}

#[test]
fn a_single_vault_outside_the_registry_answers_as_before() {
    let mut v = vec![VaultCore {
        tag: None,
        link: Vaulted::new(Some(VaultState::Unlocked), &["Banque"]),
    }];
    assert_eq!(
        ask(&mut v, r#"{"type":"status"}"#),
        r#"{"ok":true,"state":"unlocked"}"#
    );
    let out = ask(
        &mut v,
        r#"{"type":"match","origin":"https://bank.example"}"#,
    );
    assert!(out.contains("Banque") && !out.contains("vault") && !out.contains("alias"));
    // No vault can be named there.
    assert_eq!(
        ask(&mut v, &format!(r#"{{"type":"lock","vault":"{VAULT_A}"}}"#)),
        r#"{"ok":false,"error":"unknown_vault"}"#
    );
}
