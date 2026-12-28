//! The core's behaviour, in process: vault life cycle, refusals, throttling, automatic lock,
//! and a log that never contains what the requests carried.
#![allow(clippy::unwrap_used, clippy::panic)]

use hirzla_crypto::password::{MIN_M_KIB, MIN_T};
use hirzla_vault::secret::SecretType;

use super::*;
use crate::generator::{Profile, Spec};
use crate::proto::{classes, Op, SetChanges};
use crate::test_support::{hardening, tempdir, z, Sink, PASSWORD};

const SECRET: &str = "S3cr3t-Valeur-Unique-7f1c";
const TITLE: &str = "Titre-Confidentiel-GitHub";

fn core(dir: &Path, auto_lock: Option<Duration>) -> (Core, Sink) {
    let sink = Sink::default();
    let log = Arc::new(Log::new(Box::new(sink.clone())));
    let config = Config {
        vault_path: dir.join("sub").join("coffre.hirzla"),
        auto_lock,
        hardening: hardening(),
    };
    (Core::new(config, log), sink)
}

fn floor() -> Option<KdfParams> {
    Some(KdfParams {
        m_kib: MIN_M_KIB,
        t: MIN_T,
        p: 1,
    })
}

fn code(r: Result<Reply, ErrorReply>) -> ErrorCode {
    match r {
        Ok(_) => panic!("accepted"),
        Err(e) => e.code,
    }
}

fn status(c: &mut Core) -> StatusInfo {
    match c.handle(Request::Status).unwrap() {
        Reply::Status(s) => s,
        _ => panic!(),
    }
}

fn read(c: &mut Core, title: &str, field: Field) -> Result<Reply, ErrorReply> {
    c.handle(Request::Read {
        selector: Selector::Title(z(title)),
        field,
    })
}

fn text(r: Reply) -> String {
    match r {
        Reply::Value(ApiValue::Text(t)) => t.to_string(),
        _ => panic!(),
    }
}

fn create(c: &mut Core, title: &str, password: &str) -> (Id16, Id16) {
    match c
        .handle(Request::Create {
            locker: None,
            secret_type: SecretType::Password,
            fields: vec![
                (Field::Title, ApiValue::Text(z(title))),
                (Field::Username, ApiValue::Text(z("max"))),
                (Field::Password, ApiValue::Text(z(password))),
            ],
            urls: vec![z("https://github.com/login")],
            tags: vec![z("dev")],
        })
        .unwrap()
    {
        Reply::Created { locker, id } => (locker, id),
        _ => panic!(),
    }
}

#[test]
fn life_cycle_and_log_hygiene() {
    let dir = tempdir();
    let (mut c, sink) = core(dir.path(), None);

    assert_eq!(status(&mut c).state, VaultState::Absent);
    // Locking a locked core is harmless.
    c.handle(Request::Lock).unwrap();
    assert_eq!(
        code(c.handle(Request::Unlock {
            password: z(PASSWORD)
        })),
        ErrorCode::NoVault
    );
    assert_eq!(
        code(c.handle(Request::List {
            query: None,
            include_trash: false,
            logins: false
        })),
        ErrorCode::NoVault
    );

    // A master password under the floor creates nothing (ADR 0097, point 4), however its
    // accents are composed: « e » and U+0301 are one character.
    for short in [
        "",
        "onze-lettre",
        "e\u{301}e\u{301}e\u{301}e\u{301}e\u{301}e\u{301}",
    ] {
        assert_eq!(
            code(c.handle(Request::Init {
                password: z(short),
                kdf: floor()
            })),
            ErrorCode::PasswordTooShort,
            "{short}"
        );
    }
    assert_eq!(status(&mut c).state, VaultState::Absent);

    c.handle(Request::Init {
        password: z(PASSWORD),
        kdf: floor(),
    })
    .unwrap();
    assert_eq!(status(&mut c).state, VaultState::Unlocked);
    assert_eq!(
        code(c.handle(Request::Init {
            password: z(PASSWORD),
            kdf: floor()
        })),
        ErrorCode::VaultExists
    );

    let (locker, id) = create(&mut c, TITLE, SECRET);
    assert_eq!(text(read(&mut c, TITLE, Field::Password).unwrap()), SECRET);
    // Title match is exact but case-insensitive; a missing field or title is NotFound.
    assert_eq!(
        text(read(&mut c, &TITLE.to_uppercase(), Field::Username).unwrap()),
        "max"
    );
    assert_eq!(code(read(&mut c, TITLE, Field::Notes)), ErrorCode::NotFound);
    assert_eq!(
        code(read(&mut c, "absent", Field::Password)),
        ErrorCode::NotFound
    );

    // Listing returns index data only.
    match c
        .handle(Request::List {
            query: Some(z("github")),
            include_trash: false,
            logins: false,
        })
        .unwrap()
    {
        Reply::List { entries, lockers } => {
            assert_eq!(entries.len(), 1);
            assert_eq!(&*entries[0].title, TITLE);
            assert_eq!(entries[0].hosts, vec!["github.com".to_owned()]);
            assert_eq!(lockers.len(), 1);
            assert!(lockers[0].personal);
        }
        _ => panic!(),
    }

    // Two secrets with the same title: the title no longer designates one.
    create(&mut c, TITLE, "autre");
    assert_eq!(
        code(read(&mut c, TITLE, Field::Password)),
        ErrorCode::Ambiguous
    );
    let by_id = Selector::Id { locker, id };
    c.handle(Request::Update {
        selector: by_id.clone(),
        set: vec![(Field::Password, ApiValue::Text(z("nouveau")))],
        clear: vec![Field::Username],
        sets: Default::default(),
    })
    .unwrap();
    assert_eq!(
        text(
            c.handle(Request::Read {
                selector: by_id.clone(),
                field: Field::Password
            })
            .unwrap()
        ),
        "nouveau"
    );
    // A field the type does not allow is refused by the vault.
    assert_eq!(
        code(c.handle(Request::Update {
            selector: by_id.clone(),
            set: vec![(Field::SshPassphrase, ApiValue::Text(z("x")))],
            clear: vec![],
            sets: Default::default(),
        })),
        ErrorCode::InvalidInput
    );

    // Trash, then purge.
    c.handle(Request::Delete {
        selector: by_id.clone(),
        purge: false,
    })
    .unwrap();
    assert_eq!(text(read(&mut c, TITLE, Field::Password).unwrap()), "autre");
    match c
        .handle(Request::List {
            query: None,
            include_trash: true,
            logins: false,
        })
        .unwrap()
    {
        Reply::List { entries, .. } => assert_eq!(entries.len(), 2),
        _ => panic!(),
    }
    c.handle(Request::Delete {
        selector: by_id.clone(),
        purge: true,
    })
    .unwrap();
    assert_eq!(
        code(c.handle(Request::Read {
            selector: by_id,
            field: Field::Password
        })),
        ErrorCode::NotFound
    );

    // Locked: nothing but status, unlock and generate.
    c.handle(Request::Lock).unwrap();
    assert_eq!(status(&mut c).state, VaultState::Locked);
    assert_eq!(
        code(read(&mut c, TITLE, Field::Password)),
        ErrorCode::Locked
    );
    assert!(c
        .handle(Request::Generate {
            length: 20,
            classes: classes::ALL
        })
        .is_ok());
    // Full settings need no vault either, and report the entropy after filtering.
    match c.handle(Request::GenerateWith {
        spec: Profile::LongTerm.spec(),
    }) {
        Ok(Reply::GeneratedWith(g)) => {
            assert_eq!(g.value.len(), 40);
            assert!(g.estimate.entropy_millibits >= 256_000);
        }
        _ => panic!("refused"),
    }
    assert_eq!(
        code(c.handle(Request::GenerateWith {
            spec: Spec::Pin {
                length: 3,
                rules: 0
            }
        })),
        ErrorCode::InvalidInput
    );
    c.handle(Request::Unlock {
        password: z(PASSWORD),
    })
    .unwrap();
    assert_eq!(
        code(c.handle(Request::Unlock {
            password: z(PASSWORD)
        })),
        ErrorCode::AlreadyUnlocked
    );
    assert_eq!(text(read(&mut c, TITLE, Field::Password).unwrap()), "autre");

    let log = sink.text();
    assert!(log.contains("event=unlocked"));
    assert!(log.contains("event=request op=read result=ambiguous"));
    for needle in [PASSWORD, SECRET, TITLE, "nouveau", "autre", "max", "github"] {
        assert!(!log.contains(needle), "the log contains {needle:?}");
        assert!(!log.to_lowercase().contains(&needle.to_lowercase()));
    }
}

#[test]
fn failed_unlocks_are_throttled() {
    let dir = tempdir();
    let (mut c, _) = core(dir.path(), None);
    c.handle(Request::Init {
        password: z(PASSWORD),
        kdf: floor(),
    })
    .unwrap();
    c.handle(Request::Lock).unwrap();
    for _ in 0..FREE_FAILURES {
        assert_eq!(
            code(c.handle(Request::Unlock {
                password: z("faux")
            })),
            ErrorCode::UnlockFailed
        );
    }
    // Even the right password must wait now.
    match c.handle(Request::Unlock {
        password: z(PASSWORD),
    }) {
        Err(e) => {
            assert_eq!(e.code, ErrorCode::Throttled);
            assert_eq!(e.retry_after_s, Some(1));
        }
        Ok(_) => panic!("not throttled"),
    }
    std::thread::sleep(Duration::from_millis(1100));
    c.handle(Request::Unlock {
        password: z(PASSWORD),
    })
    .unwrap();
}

#[test]
fn inactivity_locks_the_vault() {
    let dir = tempdir();
    let (mut c, sink) = core(dir.path(), Some(Duration::from_secs(5)));
    c.handle(Request::Init {
        password: z(PASSWORD),
        kdf: floor(),
    })
    .unwrap();
    assert_eq!(status(&mut c).auto_lock_s, 5);
    c.tick(Instant::now());
    assert!(c.is_unlocked());
    c.tick(Instant::now() + Duration::from_secs(6));
    assert!(!c.is_unlocked());
    let log = sink.text();
    assert!(log.contains("event=locked reason=inactivity"));
}

#[test]
fn vault_setting_gives_the_default_delay() {
    let dir = tempdir();
    let (mut c, _) = core(dir.path(), None);
    assert_eq!(c.auto_lock_delay(), Duration::from_secs(300));
    c.handle(Request::Init {
        password: z(PASSWORD),
        kdf: floor(),
    })
    .unwrap();
    assert_eq!(status(&mut c).clipboard_clear_s, 30);
}

#[test]
fn kdf_below_the_floor_is_refused() {
    let dir = tempdir();
    let (mut c, _) = core(dir.path(), None);
    assert_eq!(
        code(c.handle(Request::Init {
            password: z(PASSWORD),
            kdf: Some(KdfParams {
                m_kib: 1024,
                t: 1,
                p: 1
            }),
        })),
        ErrorCode::InvalidInput
    );
    assert_eq!(status(&mut c).state, VaultState::Absent);
}

fn create_for(c: &mut Core, title: &str, secret_type: SecretType, urls: &[&str]) -> (Id16, Id16) {
    let mut fields = vec![(Field::Title, ApiValue::Text(z(title)))];
    if secret_type == SecretType::Password {
        fields.push((Field::Username, ApiValue::Text(z("max"))));
        fields.push((Field::Password, ApiValue::Text(z(SECRET))));
    }
    match c
        .handle(Request::Create {
            locker: None,
            secret_type,
            fields,
            urls: urls.iter().map(|u| z(u)).collect(),
            tags: vec![],
        })
        .unwrap()
    {
        Reply::Created { locker, id } => (locker, id),
        _ => panic!(),
    }
}

fn matches(c: &mut Core, origin: &str) -> Vec<String> {
    match c
        .handle(Request::Match {
            origin: origin.into(),
            logins: false,
        })
        .unwrap()
    {
        Reply::Matches(e) => e.iter().map(|e| e.title.to_string()).collect(),
        _ => panic!(),
    }
}

fn fill(c: &mut Core, (locker, id): (Id16, Id16), origin: &str) -> Result<Reply, ErrorReply> {
    c.handle(Request::Fill {
        locker,
        id,
        origin: origin.into(),
        login: None,
    })
}

/// `Match` and `Fill` (version 2): exact host, `https`, active password secrets only.
#[test]
fn origin_operations_are_exact() {
    let dir = tempdir();
    let (mut c, _sink) = core(dir.path(), None);
    let origin = "https://bank.example";
    assert_eq!(
        code(c.handle(Request::Match {
            origin: origin.into(),
            logins: false
        })),
        ErrorCode::NoVault
    );
    c.handle(Request::Init {
        password: z(PASSWORD),
        kdf: floor(),
    })
    .unwrap();
    let bank = create_for(
        &mut c,
        "Banque",
        SecretType::Password,
        &["https://bank.example/login"],
    );
    let both = create_for(
        &mut c,
        "Banque bis",
        SecretType::Password,
        &["https://other.example", "https://BANK.example:8443/x"],
    );
    let note = create_for(&mut c, "Note", SecretType::Note, &[]);
    let sub = create_for(
        &mut c,
        "Sous-domaine",
        SecretType::Password,
        &["https://login.bank.example"],
    );
    let trashed = create_for(
        &mut c,
        "Corbeille",
        SecretType::Password,
        &["https://bank.example"],
    );
    c.handle(Request::Delete {
        selector: Selector::Id {
            locker: trashed.0,
            id: trashed.1,
        },
        purge: false,
    })
    .unwrap();

    assert_eq!(matches(&mut c, origin), vec!["Banque", "Banque bis"]);
    // The other hosts of a secret are not revealed to whoever names one of them.
    match c
        .handle(Request::Match {
            origin: origin.into(),
            logins: false,
        })
        .unwrap()
    {
        Reply::Matches(e) => {
            assert!(e
                .iter()
                .all(|e| e.hosts == ["bank.example"] && e.tags.is_empty()));
        }
        _ => panic!(),
    }
    assert_eq!(
        matches(&mut c, "https://bank.example:8443"),
        vec!["Banque", "Banque bis"]
    );
    assert_eq!(
        matches(&mut c, "https://login.bank.example"),
        vec!["Sous-domaine"]
    );
    for o in [
        "https://www.bank.example",
        "https://bank.example.evil.example",
        "https://bank-example.example",
        "https://xn--bnk-sna.example",
        "https://example",
    ] {
        assert!(matches(&mut c, o).is_empty(), "{o}");
    }
    for o in [
        "http://bank.example",
        "https://bank.example/",
        "https://Bank.example",
    ] {
        assert_eq!(
            code(c.handle(Request::Match {
                origin: o.into(),
                logins: false
            })),
            ErrorCode::InvalidInput,
            "{o}"
        );
        assert_eq!(code(fill(&mut c, bank, o)), ErrorCode::InvalidInput, "{o}");
    }

    match fill(&mut c, bank, origin).unwrap() {
        Reply::Filled { username, password } => {
            assert_eq!(username.as_deref().map(String::as_str), Some("max"));
            assert_eq!(password.as_str(), SECRET);
        }
        _ => panic!(),
    }
    assert!(fill(&mut c, both, origin).is_ok());
    // Another host, a subdomain, a parent domain, a note, a secret in the trash, an
    // unknown secret: all `NotFound`, alike.
    for (s, o) in [
        (bank, "https://login.bank.example"),
        (bank, "https://other.example"),
        (sub, origin),
        (sub, "https://example"),
        (note, origin),
        (trashed, origin),
        (([9; 16], bank.1), origin),
        ((bank.0, [9; 16]), origin),
    ] {
        assert_eq!(code(fill(&mut c, s, o)), ErrorCode::NotFound, "{o}");
    }
    c.handle(Request::Lock).unwrap();
    assert_eq!(code(fill(&mut c, bank, origin)), ErrorCode::Locked);
}

/// ADR 0071: the call for the window reaches a listening application once, is dropped
/// without one, is bounded to one a second, and never counts as activity.
#[test]
fn window_call_reaches_a_listening_application_once() {
    let t0 = Instant::now();
    let s = Duration::from_secs;
    let mut w = AppWindow::default();
    // Nobody listens: dropped, and not delivered to an application that starts later.
    assert_eq!(w.show(t0), Ok(false));
    assert!(!w.poll(t0 + s(2)));
    // A listener takes the call exactly once.
    assert_eq!(w.show(t0 + s(3)), Ok(true));
    assert!(w.poll(t0 + s(4)));
    assert!(!w.poll(t0 + s(5)));
    // Bounded to one call a second.
    assert_eq!(w.show(t0 + s(6)), Ok(true));
    assert_eq!(
        w.show(t0 + s(6) + Duration::from_millis(500)),
        Err(ErrorCode::Throttled)
    );
    assert!(w.poll(t0 + s(7)));
    // The application stopped polling: it no longer counts as listening.
    assert_eq!(w.show(t0 + s(7) + APP_LISTENING), Ok(false));
    assert!(!w.poll(t0 + s(60)));
}

#[test]
fn window_call_works_locked_and_is_not_activity() {
    let dir = tempdir();
    let (mut c, sink) = core(dir.path(), None);
    // No vault at all: both operations answer.
    assert!(c.handle(Request::AppPoll) == Ok(Reply::Flag(false)));
    assert!(c.handle(Request::ShowApp) == Ok(Reply::Flag(true)));
    assert_eq!(code(c.handle(Request::ShowApp)), ErrorCode::Throttled);
    let before = c.last_activity;
    assert!(c.handle(Request::AppPoll) == Ok(Reply::Flag(true)));
    assert!(c.handle(Request::AppPoll) == Ok(Reply::Flag(false)));
    assert_eq!(c.last_activity, before);
    let log = sink.text();
    assert!(log.contains("op=show_app"), "{log}");
}

/// ADR 0072: the application reports a typing; the log names what and the kind of target.
#[test]
fn auto_typed_is_one_log_line_of_fixed_words() {
    let dir = tempdir();
    let (mut c, sink) = core(dir.path(), None);
    assert!(
        c.handle(Request::AutoTyped {
            what: crate::proto::Typed::Password,
            terminal: true
        }) == Ok(Reply::Done)
    );
    let log = sink.text();
    assert!(
        log.contains("event=auto_type what=password target=terminal"),
        "{log}"
    );
}

fn sets_of(c: &mut Core, selector: &Selector) -> (Vec<String>, Vec<String>) {
    match c
        .handle(Request::ReadSets {
            selector: selector.clone(),
        })
        .unwrap()
    {
        Reply::Sets { urls, tags } => (
            urls.iter().map(|u| u.to_string()).collect(),
            tags.iter().map(|t| t.to_string()).collect(),
        ),
        _ => panic!(),
    }
}

fn sets_update(selector: &Selector, sets: SetChanges) -> Request {
    Request::Update {
        selector: selector.clone(),
        set: vec![],
        clear: vec![],
        sets,
    }
}

/// `ReadSets` and the URL and tag changes of `Update` (version 15, ADR 0082).
#[test]
fn urls_and_tags_are_read_and_changed() {
    let dir = tempdir();
    let (mut c, sink) = core(dir.path(), None);
    let read_locked = Request::ReadSets {
        selector: Selector::Title(z(TITLE)),
    };
    assert_eq!(code(c.handle(read_locked)), ErrorCode::NoVault);
    c.handle(Request::Init {
        password: z(PASSWORD),
        kdf: floor(),
    })
    .unwrap();
    let (locker, id) = create(&mut c, TITLE, SECRET);
    let sel = Selector::Id { locker, id };
    assert_eq!(
        sets_of(&mut c, &sel),
        (
            vec!["https://github.com/login".to_owned()],
            vec!["dev".to_owned()]
        )
    );

    // Add a URL and a tag, remove the old URL, in one update with a field.
    c.handle(Request::Update {
        selector: sel.clone(),
        set: vec![(Field::Username, ApiValue::Text(z("maxime")))],
        clear: vec![],
        sets: SetChanges {
            add_urls: vec![z("https://gitlab.example:8443/users/sign_in")],
            remove_urls: vec![z("https://github.com/login")],
            add_tags: vec![z("code")],
            ..SetChanges::default()
        },
    })
    .unwrap();
    let (urls, tags) = sets_of(&mut c, &sel);
    assert_eq!(urls, ["https://gitlab.example:8443/users/sign_in"]);
    assert_eq!(tags, ["code", "dev"]);
    assert_eq!(
        text(read(&mut c, TITLE, Field::Username).unwrap()),
        "maxime"
    );
    // The index follows: the host of the new URL, the new tag.
    match c
        .handle(Request::List {
            query: None,
            include_trash: false,
            logins: false,
        })
        .unwrap()
    {
        Reply::List { entries, .. } => {
            assert_eq!(entries[0].hosts, ["gitlab.example".to_owned()]);
            assert_eq!(entries[0].tags.len(), 2);
        }
        _ => panic!(),
    }
    // Removing an absent element changes nothing and is not an error.
    c.handle(sets_update(
        &sel,
        SetChanges {
            remove_tags: vec![z("absente")],
            ..SetChanges::default()
        },
    ))
    .unwrap();
    assert_eq!(sets_of(&mut c, &sel).1, ["code", "dev"]);
    // Every URL removed.
    c.handle(sets_update(
        &sel,
        SetChanges {
            remove_urls: vec![z("https://gitlab.example:8443/users/sign_in")],
            remove_tags: vec![z("code"), z("dev")],
            ..SetChanges::default()
        },
    ))
    .unwrap();
    assert_eq!(sets_of(&mut c, &sel), (vec![], vec![]));

    // A note carries tags but no URL: the vault refuses one, and reads an empty list.
    let (nl, nid) = create_for(&mut c, "Une note", SecretType::Note, &[]);
    let note = Selector::Id {
        locker: nl,
        id: nid,
    };
    assert_eq!(
        code(c.handle(sets_update(
            &note,
            SetChanges {
                add_urls: vec![z("https://a.example")],
                ..SetChanges::default()
            },
        ))),
        ErrorCode::InvalidInput
    );
    c.handle(sets_update(
        &note,
        SetChanges {
            add_tags: vec![z("t")],
            ..SetChanges::default()
        },
    ))
    .unwrap();
    assert_eq!(sets_of(&mut c, &note), (vec![], vec!["t".to_owned()]));
    // Beyond the vault's bounds: a tag too long, more than 32 URLs.
    assert_eq!(
        code(c.handle(sets_update(
            &note,
            SetChanges {
                add_tags: vec![z(&"x".repeat(129))],
                ..SetChanges::default()
            },
        ))),
        ErrorCode::InvalidInput
    );
    assert_eq!(
        code(
            c.handle(sets_update(
                &sel,
                SetChanges {
                    add_urls: (0..33)
                        .map(|i| z(&format!("https://h{i}.example")))
                        .collect(),
                    ..SetChanges::default()
                },
            ))
        ),
        ErrorCode::InvalidInput
    );
    // Unknown secret.
    assert_eq!(
        code(c.handle(Request::ReadSets {
            selector: Selector::Id {
                locker,
                id: [9; 16]
            },
        })),
        ErrorCode::NotFound
    );

    // The log names the operation, never a URL or a tag.
    let log = sink.text();
    assert!(log.contains("read_sets"), "{log}");
    for leak in ["gitlab", "github", "code", "absente"] {
        assert!(!log.contains(leak), "{leak}: {log}");
    }
}

fn app(id: &str, byte: u8) -> AppLink {
    AppLink {
        platform: hirzla_vault::secret::AppPlatform::Android,
        id: id.to_owned(),
        fingerprint: [byte; 32],
    }
}

fn apps_of(c: &mut Core, selector: &Selector) -> Vec<AppLink> {
    match c
        .handle(Request::ReadApps {
            selector: selector.clone(),
        })
        .unwrap()
    {
        Reply::Apps(a) => a,
        _ => panic!(),
    }
}

fn matches_app(c: &mut Core, app: &AppLink) -> Vec<ListEntry> {
    match c
        .handle(Request::MatchApp {
            app: app.clone(),
            logins: false,
        })
        .unwrap()
    {
        Reply::Matches(e) => e,
        _ => panic!(),
    }
}

fn fill_app(c: &mut Core, (locker, id): (Id16, Id16), app: &AppLink) -> Result<Reply, ErrorReply> {
    c.handle(Request::FillApp {
        locker,
        id,
        app: app.clone(),
        login: None,
    })
}

fn link_update(selector: &Selector, add: &[&AppLink], remove: &[&AppLink]) -> Request {
    sets_update(
        selector,
        SetChanges {
            add_apps: add.iter().map(|a| (*a).clone()).collect(),
            remove_apps: remove.iter().map(|a| (*a).clone()).collect(),
            ..SetChanges::default()
        },
    )
}

/// `MatchApp`, `FillApp`, `ReadApps` and the link changes of `Update` (version 21, ADR 0092
/// § 3): the package name **and** the certificate, exactly, active password secrets only.
#[test]
fn application_links_are_exact() {
    let dir = tempdir();
    let (mut c, sink) = core(dir.path(), None);
    let instagram = app("com.instagram.android", 0xa1);
    assert_eq!(
        code(c.handle(Request::MatchApp {
            app: instagram.clone(),
            logins: false
        })),
        ErrorCode::NoVault
    );
    c.handle(Request::Init {
        password: z(PASSWORD),
        kdf: floor(),
    })
    .unwrap();
    let insta = create_for(
        &mut c,
        "Instagram",
        SecretType::Password,
        &["https://www.instagram.com"],
    );
    let other = create_for(&mut c, "Autre", SecretType::Password, &[]);
    let note = create_for(&mut c, "Note", SecretType::Note, &[]);
    let sel = |(locker, id): (Id16, Id16)| Selector::Id { locker, id };

    // Nothing is linked yet: no match, no fill, an empty list; the file is not raised.
    assert!(matches_app(&mut c, &instagram).is_empty());
    assert_eq!(
        code(fill_app(&mut c, insta, &instagram)),
        ErrorCode::NotFound
    );
    assert!(apps_of(&mut c, &sel(insta)).is_empty());
    assert!(apps_of(&mut c, &sel(note)).is_empty());
    assert_eq!(c.vault().unwrap().format_version(), 3);

    // The link is stored once, and the file becomes version 5.
    c.handle(link_update(&sel(insta), &[&instagram], &[]))
        .unwrap();
    c.handle(link_update(&sel(insta), &[&instagram], &[]))
        .unwrap();
    assert!(apps_of(&mut c, &sel(insta)) == [instagram.clone()]);
    assert_eq!(c.vault().unwrap().format_version(), 5);

    // Matched with index data only, reduced as `Match` reduces it: no host, no tag.
    let found = matches_app(&mut c, &instagram);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].locker, found[0].id), insta);
    assert_eq!(found[0].title.as_str(), "Instagram");
    assert!(found[0].hosts.is_empty() && found[0].tags.is_empty());
    match fill_app(&mut c, insta, &instagram).unwrap() {
        Reply::Filled { username, password } => {
            assert_eq!(username.as_deref().map(String::as_str), Some("max"));
            assert_eq!(password.as_str(), SECRET);
        }
        _ => panic!(),
    }

    // No approximation: another signing key, another package, a prefix, another case.
    for near in [
        app("com.instagram.android", 0xa2),
        app("com.instagram.android.beta", 0xa1),
        app("com.instagram", 0xa1),
        app("com.Instagram.android", 0xa1),
        app("com.facebook.katana", 0xa1),
    ] {
        assert!(matches_app(&mut c, &near).is_empty());
        assert_eq!(code(fill_app(&mut c, insta, &near)), ErrorCode::NotFound);
    }
    // Another secret, an unknown secret, a secret of another locker: `NotFound`, no reason.
    assert_eq!(
        code(fill_app(&mut c, other, &instagram)),
        ErrorCode::NotFound
    );
    assert_eq!(
        code(fill_app(&mut c, (insta.0, [9; 16]), &instagram)),
        ErrorCode::NotFound
    );
    assert_eq!(
        code(fill_app(&mut c, ([9; 16], insta.1), &instagram)),
        ErrorCode::NotFound
    );
    // The link says nothing to the web side: the host of the secret still decides there.
    assert_eq!(matches(&mut c, "https://www.instagram.com"), ["Instagram"]);
    assert!(matches(&mut c, "https://instagram.com").is_empty());

    // A namesake signed by another key is a second link of the same secret.
    let namesake = app("com.instagram.android", 0xa2);
    c.handle(link_update(&sel(insta), &[&namesake], &[]))
        .unwrap();
    assert_eq!(apps_of(&mut c, &sel(insta)).len(), 2);
    assert_eq!(matches_app(&mut c, &namesake).len(), 1);
    // Removed: it no longer matches; removing it again changes nothing.
    c.handle(link_update(&sel(insta), &[], &[&namesake]))
        .unwrap();
    c.handle(link_update(&sel(insta), &[], &[&namesake]))
        .unwrap();
    assert!(apps_of(&mut c, &sel(insta)) == [instagram.clone()]);
    assert!(matches_app(&mut c, &namesake).is_empty());
    assert_eq!(
        code(fill_app(&mut c, insta, &namesake)),
        ErrorCode::NotFound
    );

    // A type without links refuses one; a 33rd link is refused; nothing changed.
    assert_eq!(
        code(c.handle(link_update(&sel(note), &[&instagram], &[]))),
        ErrorCode::InvalidInput
    );
    let many: Vec<AppLink> = (0..32)
        .map(|i| app(&format!("com.example.app{i}"), 1))
        .collect();
    let many: Vec<&AppLink> = many.iter().collect();
    assert_eq!(
        code(c.handle(link_update(&sel(insta), &many, &[]))),
        ErrorCode::InvalidInput
    );
    assert!(apps_of(&mut c, &sel(insta)) == [instagram.clone()]);

    // In the trash: neither matched nor filled.
    c.handle(Request::Delete {
        selector: sel(insta),
        purge: false,
    })
    .unwrap();
    assert!(matches_app(&mut c, &instagram).is_empty());
    assert_eq!(
        code(fill_app(&mut c, insta, &instagram)),
        ErrorCode::NotFound
    );

    // Locked: nothing is answered.
    c.handle(Request::Lock).unwrap();
    assert_eq!(
        code(c.handle(Request::MatchApp {
            app: instagram.clone(),
            logins: false
        })),
        ErrorCode::Locked
    );
    assert_eq!(code(fill_app(&mut c, insta, &instagram)), ErrorCode::Locked);
    assert_eq!(
        code(c.handle(Request::ReadApps {
            selector: sel(insta)
        })),
        ErrorCode::Locked
    );

    // The vault opens again in version 5, and the link is still there.
    c.handle(Request::Unlock {
        password: z(PASSWORD),
    })
    .unwrap();
    assert!(apps_of(&mut c, &sel(insta)) == [instagram.clone()]);
    assert_eq!(c.vault().unwrap().format_version(), 5);

    // The log names the operations, never a package, a fingerprint or a title.
    let log = sink.text();
    for op in ["match_app", "fill_app", "read_apps"] {
        assert!(log.contains(op), "{op}: {log}");
    }
    for leak in ["instagram", "katana", "a1a1", "Instagram", SECRET] {
        assert!(!log.contains(leak), "{leak}: {log}");
    }
}

fn vault_info(c: &mut Core) -> Result<VaultInfo, ErrorCode> {
    match c.handle(Request::VaultInfo) {
        Ok(Reply::VaultInfo(info)) => Ok(info),
        Ok(_) => panic!("unexpected reply"),
        Err(e) => Err(e.code),
    }
}

/// `VaultInfo` (version 16, ADR 0085): the identifier of the vault, readable while it is
/// locked; the mode once it is open. It is not an activity.
#[test]
fn vault_info_names_the_vault_served() {
    let dir = tempdir();
    let (mut c, sink) = core(dir.path(), Some(Duration::from_secs(60)));
    assert_eq!(vault_info(&mut c), Err(ErrorCode::NoVault));
    c.handle(Request::Init {
        password: z(PASSWORD),
        kdf: floor(),
    })
    .unwrap();
    let id = c.vault.as_ref().unwrap().vault_id();
    assert_eq!(hirzla_vault::vault_id_of(&c.config.vault_path).unwrap(), id);
    // Open, and attached to no server.
    assert_eq!(
        vault_info(&mut c),
        Ok(VaultInfo {
            vault_id: id,
            mode: Some(VaultMode::Standalone),
            server: None,
        })
    );
    // Asking does not postpone the automatic lock.
    let before = c.last_activity;
    vault_info(&mut c).unwrap();
    assert_eq!(c.last_activity, before);
    c.tick(Instant::now() + Duration::from_secs(61));
    assert!(!c.is_unlocked());
    // Locked: the identifier of the clear header, nothing else.
    assert_eq!(
        vault_info(&mut c),
        Ok(VaultInfo {
            vault_id: id,
            mode: None,
            server: None,
        })
    );
    // A file that is not a vault.
    std::fs::write(&c.config.vault_path, b"pas un coffre").unwrap();
    assert_eq!(vault_info(&mut c), Err(ErrorCode::Corrupt));
    let log = sink.text();
    assert!(log.contains("event=request op=vault_info result=ok"));
    assert!(log.contains("event=request op=vault_info result=no_vault"));
    assert!(log.contains("event=request op=vault_info result=corrupt"));
}

/// A core started for one registered vault (`--vault-id`, § 25.3) opens that vault only:
/// another vault put at its path is closed at once and refused, and the log says so
/// without naming anything.
#[test]
fn a_core_refuses_a_vault_that_is_not_the_one_expected() {
    let dir = tempdir();
    let other_dir = tempdir();
    // Two vaults with the same password: only the identifier tells them apart.
    let (mut a, _) = core(dir.path(), None);
    let (mut b, _) = core(other_dir.path(), None);
    for c in [&mut a, &mut b] {
        c.handle(Request::Init {
            password: z(PASSWORD),
            kdf: floor(),
        })
        .unwrap();
    }
    let id_a = a.vault.as_ref().unwrap().vault_id();
    let id_b = b.vault.as_ref().unwrap().vault_id();
    assert_ne!(id_a, id_b);
    let (path_a, path_b) = (a.config.vault_path.clone(), b.config.vault_path.clone());
    drop((a, b));
    assert_eq!(vault_file_refusal(&path_a, &id_a), None);
    assert_eq!(
        vault_file_refusal(&path_a, &id_b),
        Some(VaultRefusal::IdMismatch)
    );
    assert_eq!(
        vault_file_refusal(&dir.path().join("absent.hirzla"), &id_a),
        Some(VaultRefusal::Absent)
    );
    let junk = dir.path().join("faux.hirzla");
    std::fs::write(&junk, b"pas un coffre").unwrap();
    assert_eq!(
        vault_file_refusal(&junk, &id_a),
        Some(VaultRefusal::Unreadable)
    );

    // The core of vault A opens vault A.
    let (mut c, sink) = core(dir.path(), None);
    c.expect_vault(id_a);
    c.handle(Request::Unlock {
        password: z(PASSWORD),
    })
    .unwrap();
    assert!(c.is_unlocked());
    c.handle(Request::Lock).unwrap();
    // It never creates a vault, even on request.
    assert_eq!(
        code(c.handle(Request::Init {
            password: z(PASSWORD),
            kdf: floor(),
        })),
        ErrorCode::VaultExists
    );

    // The file of A is replaced by the vault B, which the same password opens.
    std::fs::copy(&path_b, &path_a).unwrap();
    assert_eq!(
        code(c.handle(Request::Unlock {
            password: z(PASSWORD),
        })),
        ErrorCode::Corrupt
    );
    assert!(!c.is_unlocked());
    assert_eq!(status(&mut c).state, VaultState::Locked);
    assert_eq!(
        code(c.handle(Request::List {
            query: None,
            include_trash: false,
            logins: false
        })),
        ErrorCode::Locked
    );
    // The refusal is not a failed unlock: the password was right, nothing is throttled.
    let log = sink.text();
    assert!(
        log.contains("event=vault_refused reason=id_mismatch"),
        "{log}"
    );
    assert!(!log.contains("event=unlock_failed"), "{log}");
    assert_eq!(log.matches("event=unlocked").count(), 1, "{log}");
    for id in [id_a, id_b] {
        assert!(!log.contains(&crate::registry::id_hex(&id)), "{log}");
    }

    // Its file gone, it still creates nothing.
    std::fs::remove_file(&path_a).unwrap();
    assert_eq!(
        code(c.handle(Request::Init {
            password: z(PASSWORD),
            kdf: floor(),
        })),
        ErrorCode::Unsupported
    );
    assert!(!path_a.exists());
    assert_eq!(vault_info(&mut c), Err(ErrorCode::NoVault));

    // A core without an expected vault opens whatever is at its path, as before.
    std::fs::copy(&path_b, &path_a).unwrap();
    let (mut plain, _) = core(dir.path(), None);
    plain
        .handle(Request::Unlock {
            password: z(PASSWORD),
        })
        .unwrap();
    assert_eq!(vault_info(&mut plain).unwrap().vault_id, id_b);
}

/// `VaultErase` (version 17, ADR 0091, `docs/api-locale.md` § 26.1): refused on a locked
/// vault, for another vault, and after the window of a fresh proof; otherwise the vault and
/// its server annex are deleted, and the log says so without naming them.
#[test]
fn erase_deletes_the_vault_on_a_fresh_proof_only() {
    let dir = tempdir();
    let (mut c, sink) = core(dir.path(), None);
    let erase = |c: &mut Core, vault| c.handle(Request::VaultErase { vault });
    assert_eq!(code(erase(&mut c, [1; 16])), ErrorCode::NoVault);
    c.handle(Request::Init {
        password: z(PASSWORD),
        kdf: floor(),
    })
    .unwrap();
    create(&mut c, TITLE, SECRET);
    let id = c.vault.as_ref().unwrap().vault_id();
    let path = c.config.vault_path.clone();
    let annex = crate::server_mode::annex_path(&path);
    std::fs::write(&annex, b"annexe").unwrap();

    // Another vault: refused, nothing changes.
    assert_eq!(code(erase(&mut c, [1; 16])), ErrorCode::NotFound);
    assert!(c.is_unlocked());

    // A stale proof: the vault is locked and must be opened again.
    c.verified_at = Some(Instant::now() - ERASE_WINDOW - Duration::from_secs(1));
    assert_eq!(code(erase(&mut c, id)), ErrorCode::Locked);
    assert!(!c.is_unlocked());
    assert!(path.exists());
    // Locked: refused.
    assert_eq!(code(erase(&mut c, id)), ErrorCode::Locked);

    // Opened again moments ago: erased, annex included.
    c.handle(Request::Unlock {
        password: z(PASSWORD),
    })
    .unwrap();
    assert!(matches!(erase(&mut c, id), Ok(Reply::Done)));
    assert!(!c.is_unlocked());
    assert!(!path.exists());
    assert!(!annex.exists());
    assert_eq!(status(&mut c).state, VaultState::Absent);
    assert_eq!(code(erase(&mut c, id)), ErrorCode::NoVault);

    let log = sink.text();
    assert!(log.contains("event=locked reason=erase"));
    assert!(log.contains("event=vault_erased"));
    assert!(log.contains("op=vault_erase"));
    for leak in [TITLE, SECRET, PASSWORD, &crate::registry::id_hex(&id)] {
        assert!(!log.contains(leak));
    }
    assert!(!log.contains(&*path.to_string_lossy()));
}

/// `Search` (version 26, § 33): order, suggestions, trash. The browser profile operations keep
/// the exact host, whatever the search forgives.
#[test]
fn search_is_tolerant_and_filling_is_not() {
    let dir = tempdir();
    let (mut c, _sink) = core(dir.path(), None);
    let search = |c: &mut Core, q: &str, include_trash| {
        c.handle(Request::Search {
            query: z(q),
            include_trash,
        })
    };
    assert_eq!(code(search(&mut c, "banque", false)), ErrorCode::NoVault);
    c.handle(Request::Init {
        password: z(PASSWORD),
        kdf: floor(),
    })
    .unwrap();
    let login = SecretType::Password;
    create_for(&mut c, "Ma banque", login, &["https://banque.example"]);
    create_for(&mut c, "Impôts", login, &["https://impots.example"]);
    let (locker, id) = create_for(&mut c, "Banque postale", login, &["https://poste.example"]);
    let found = |c: &mut Core, q: &str, trash| match search(c, q, trash).unwrap() {
        Reply::Found {
            entries,
            lockers,
            suggested,
        } => {
            assert_eq!(lockers.len(), 1);
            let titles: Vec<String> = entries.iter().map(|e| e.title.to_string()).collect();
            (titles, suggested)
        }
        _ => panic!(),
    };
    assert_eq!(
        found(&mut c, "banque", false),
        (vec!["Banque postale".into(), "Ma banque".into()], false)
    );
    assert_eq!(
        found(&mut c, "impot", false),
        (vec!["Impôts".into()], false)
    );
    assert_eq!(found(&mut c, "impto", false), (vec!["Impôts".into()], true));
    // The name of the locker counts.
    assert_eq!(
        found(&mut c, "personnel postale", false).0,
        ["Banque postale"]
    );

    // `List` follows the same rule, by title and without suggestions.
    let list = |c: &mut Core, q: &str| match c
        .handle(Request::List {
            query: Some(z(q)),
            include_trash: false,
            logins: false,
        })
        .unwrap()
    {
        Reply::List { entries, .. } => entries.len(),
        _ => panic!(),
    };
    assert_eq!(list(&mut c, "postale BANQUE"), 1);
    assert_eq!(list(&mut c, "impto"), 0);

    // Filling: neither a near host, nor a part of it, nor a title.
    for origin in [
        "https://banqeu.example",
        "https://banque.exampl",
        "https://www.banque.example",
    ] {
        assert!(matches(&mut c, origin).is_empty(), "{origin}");
        assert_eq!(
            code(fill(&mut c, (locker, id), origin)),
            ErrorCode::NotFound
        );
    }
    assert_eq!(matches(&mut c, "https://banque.example"), ["Ma banque"]);

    // An exact match in the trash hides no suggestion among the active secrets.
    c.handle(Request::Delete {
        selector: Selector::Id { locker, id },
        purge: false,
    })
    .unwrap();
    assert_eq!(found(&mut c, "postale", false), (vec![], false));
    assert_eq!(
        found(&mut c, "postale", true),
        (vec!["Banque postale".into()], false)
    );
}

// -----------------------------------------------------------------------------------------
// Other logins (version 24, ADR 0107)
// -----------------------------------------------------------------------------------------

fn logins_update(
    selector: &Selector,
    main: Option<&str>,
    add: &[Login],
    remove: &[Login],
) -> Request {
    Request::Update {
        selector: selector.clone(),
        set: main
            .map(|m| (Field::Username, ApiValue::Text(z(m))))
            .into_iter()
            .collect(),
        clear: vec![],
        sets: SetChanges {
            add_logins: add.to_vec(),
            remove_logins: remove.to_vec(),
            ..SetChanges::default()
        },
    }
}

/// One account with a user name, a mail address and a phone number: found by each, given to
/// its site only, filled with the one that was asked for.
#[test]
fn a_secret_answers_to_each_of_its_logins() {
    let dir = tempdir();
    let (mut c, sink) = core(dir.path(), None);
    c.handle(Request::Init {
        password: z(PASSWORD),
        kdf: floor(),
    })
    .unwrap();
    let origin = "https://bank.example";
    let bank = create_for(&mut c, "Banque", SecretType::Password, &[origin]);
    let note = create_for(&mut c, "Note", SecretType::Note, &[]);
    let sel = |(locker, id): (Id16, Id16)| Selector::Id { locker, id };
    let phone = Login::new("+33 6 12 34 56 78", Some("téléphone"));
    let mail = Login::new("max@bank.example", None);
    assert_eq!(c.vault().unwrap().format_version(), 3);
    let both = [phone.clone(), mail.clone()];
    c.handle(logins_update(&sel(bank), None, &both, &[]))
        .unwrap();
    assert_eq!(c.vault().unwrap().format_version(), 7);

    let read = |c: &mut Core, s: Selector| match c.handle(Request::ReadLogins { selector: s }) {
        Ok(Reply::Logins(l)) => l,
        other => panic!("unexpected {other:?}"),
    };
    assert!(read(&mut c, sel(bank)) == [mail.clone(), phone.clone()]);
    assert!(read(&mut c, sel(note)).is_empty());

    // Found by its phone number, not by its label. Given only to who asks.
    let list = |c: &mut Core, q: &str, logins| match c.handle(Request::List {
        query: Some(z(q)),
        include_trash: false,
        logins,
    }) {
        Ok(Reply::List { entries, .. }) => entries,
        other => panic!("unexpected {other:?}"),
    };
    assert!(list(&mut c, "téléphone", true).is_empty());
    let found = list(&mut c, "12 34", true);
    assert_eq!(found.len(), 1);
    assert!(found[0].logins == [mail.clone(), phone.clone()]);
    assert!(list(&mut c, "12 34", false)[0].logins.is_empty());
    let search = Request::Search {
        query: z("12 34 banque"),
        include_trash: false,
    };
    match c.handle(search) {
        Ok(Reply::Found { entries, .. }) => {
            assert!(entries.len() == 1 && entries[0].logins == [mail.clone(), phone.clone()]);
        }
        other => panic!("unexpected {other:?}"),
    }
    let at = |c: &mut Core, origin: &str, logins| match c.handle(Request::Match {
        origin: origin.into(),
        logins,
    }) {
        Ok(Reply::Matches(e)) => e,
        other => panic!("unexpected {other:?}"),
    };
    assert!(at(&mut c, origin, true)[0].logins == [mail.clone(), phone.clone()]);
    assert!(at(&mut c, origin, false)[0].logins.is_empty());
    assert!(at(&mut c, "https://other.example", true).is_empty());

    // Filled with the login asked for, the main one by default.
    let fill_as = |c: &mut Core, origin: &str, login: Option<&str>| {
        let r = c.handle(Request::Fill {
            locker: bank.0,
            id: bank.1,
            origin: origin.into(),
            login: login.map(z),
        });
        match r {
            Ok(Reply::Filled { username, .. }) => Ok(username.unwrap().to_string()),
            Ok(other) => panic!("unexpected {other:?}"),
            Err(e) => Err(e.code),
        }
    };
    assert_eq!(fill_as(&mut c, origin, None).unwrap(), "max");
    for l in ["max", phone.value.as_str(), mail.value.as_str()] {
        assert_eq!(fill_as(&mut c, origin, Some(l)).unwrap(), l);
    }
    // Not a login of the secret, its label, almost one of them, or another origin.
    for l in ["eve", "téléphone", "MAX", "+33 6 12 34 56 7"] {
        assert_eq!(fill_as(&mut c, origin, Some(l)), Err(ErrorCode::NotFound));
    }
    let other = "https://other.example";
    assert_eq!(
        fill_as(&mut c, other, Some(&phone.value)),
        Err(ErrorCode::NotFound)
    );

    // Another main login, in one version; then one is removed.
    let max = Login::new("max", None);
    let swap = logins_update(
        &sel(bank),
        Some(&mail.value),
        std::slice::from_ref(&max),
        std::slice::from_ref(&mail),
    );
    c.handle(swap).unwrap();
    assert_eq!(fill_as(&mut c, origin, None).unwrap(), mail.value.as_str());
    assert!(read(&mut c, sel(bank)) == [max.clone(), phone.clone()]);
    c.handle(logins_update(
        &sel(bank),
        None,
        &[],
        std::slice::from_ref(&phone),
    ))
    .unwrap();
    assert!(read(&mut c, sel(bank)) == [max.clone()]);
    assert_eq!(
        fill_as(&mut c, origin, Some(&phone.value)),
        Err(ErrorCode::NotFound)
    );

    // Refused: a login already there, the main one, another type, a ninth.
    let nine: Vec<Login> = (0..9).map(|i| Login::new(&format!("p{i}"), None)).collect();
    for (target, add) in [
        (bank, vec![max]),
        (bank, vec![mail]),
        (note, vec![phone.clone()]),
        (bank, nine),
    ] {
        assert_eq!(
            code(c.handle(logins_update(&sel(target), None, &add, &[]))),
            ErrorCode::InvalidInput
        );
    }
    let log = sink.text();
    assert!(!log.contains("34 56") && !log.contains("max@"));
}

#[test]
fn a_secret_is_created_with_several_logins() {
    let dir = tempdir();
    let (mut c, _sink) = core(dir.path(), None);
    c.handle(Request::Init {
        password: z(PASSWORD),
        kdf: floor(),
    })
    .unwrap();
    let locker = c.vault().unwrap().personal_locker();
    let mut create = |secret_type, logins: Vec<Login>| {
        c.handle(Request::CreateIn {
            locker,
            folder: None,
            secret_type,
            fields: vec![
                (Field::Title, ApiValue::Text(z("Boutique"))),
                (Field::Username, ApiValue::Text(z("max"))),
            ],
            urls: vec![],
            tags: vec![],
            logins,
        })
    };
    let mail = Login::new("max@shop.example", None);
    let main = Login::new("max", Some("pseudo"));
    assert_eq!(
        code(create(SecretType::Password, vec![mail.clone(), main])),
        ErrorCode::InvalidInput
    );
    let Ok(Reply::Created { id, .. }) = create(SecretType::Password, vec![mail.clone()]) else {
        panic!("created expected");
    };
    assert!(c.vault().unwrap().read_secret(locker, id).unwrap().logins() == [mail]);
}

/// Two readable versions of a shared secret whose merge passes what a reader takes: every
/// reply that carries the logins can still be decoded.
#[test]
fn replies_built_from_an_overfull_merge_are_readable() {
    let locker = [4; 16];
    let at = |n: u8| hirzla_vault::model::Stamp {
        lamport: u64::from(n),
        member: [n; 16],
        device: [n; 16],
    };
    let head = |n: u8| {
        let edit = SecretEdit {
            set: vec![(Field::Title, FieldValue::text("Boutique"))],
            add: (0..64)
                .map(|i| {
                    let l = Login::new(&format!("{n}-{i:03}"), None);
                    (SetKind::Logins, SetValue::Login(l))
                })
                .collect(),
            copied: true,
            ..SecretEdit::default()
        };
        let dot = |idx| hirzla_vault::model::Dot {
            member: [n; 16],
            device: [n; 16],
            seq: 1,
            idx,
        };
        let id = [7; 16];
        let t = SecretType::Password;
        hirzla_vault::secret::apply_edit(None, id, t, vec![], edit, at(n), dot, || [9; 16]).unwrap()
    };
    let merged = hirzla_vault::secret::merge(&[head(1), head(2)]).unwrap();
    let entry = list_entry(locker, &IndexEntry::of(&merged, Vec::new()), true);
    for (op, reply) in [
        (Op::Match, Reply::Matches(vec![entry.clone()])),
        (
            Op::List,
            Reply::List {
                entries: vec![entry.clone()],
                lockers: vec![],
            },
        ),
        (
            Op::Search,
            Reply::Found {
                entries: vec![entry],
                lockers: vec![],
                suggested: false,
            },
        ),
        (Op::ReadLogins, Reply::Logins(merged.logins())),
    ] {
        let sent = Reply::encode_versioned(26, 3, &Ok(reply.clone())).unwrap();
        assert!(Reply::decode(op, &sent).unwrap() == (3, Ok(reply)));
    }
}
