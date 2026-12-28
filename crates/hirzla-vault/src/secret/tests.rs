//! Tests of the secret schema, strict decoding and merge rules.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;

const M: Id16 = [1; 16];
const D: Id16 = [2; 16];

fn stamp(l: u64) -> Stamp {
    Stamp {
        lamport: l,
        member: M,
        device: D,
    }
}

fn dot(seq: u64) -> impl Fn(u64) -> Dot {
    move |idx| Dot {
        member: M,
        device: D,
        seq,
        idx,
    }
}

fn note(title: &str, l: u64) -> SecretBody {
    apply_edit(
        None,
        [7; 16],
        SecretType::Note,
        Vec::new(),
        SecretEdit {
            set: vec![(Field::Title, FieldValue::text(title))],
            ..SecretEdit::default()
        },
        stamp(l),
        dot(l),
        || [9; 16],
    )
    .unwrap()
}

fn roundtrip(b: &SecretBody) -> SecretBody {
    let bytes = cbor::encode(&b.to_value().unwrap()).unwrap();
    SecretBody::from_value(&cbor::decode(&bytes).unwrap()).unwrap()
}

#[test]
fn encode_decode_round_trip() {
    let b = note("hello", 3);
    assert!(roundtrip(&b) == b);
}

#[test]
fn fields_foreign_to_the_type_are_refused_on_decode() {
    let b = note("x", 1);
    let mut v = b.to_value().unwrap();
    // Insert a `password` field (11) into the note's fields map.
    if let Value::Map(top) = &mut v {
        for (k, val) in top.iter_mut() {
            if *k == Value::Uint(4) {
                if let Value::Map(fields) = val {
                    fields.push((
                        Value::Uint(11),
                        Value::map(vec![(1, Value::text("p")), (2, stamp(1).to_value())]),
                    ));
                }
            }
        }
    }
    assert!(SecretBody::from_value(&v).is_err());
}

#[test]
fn missing_keys_or_required_fields_are_refused() {
    let b = note("x", 1);
    let whole = b.to_value().unwrap();
    let Value::Map(top) = &whole else { panic!() };
    for drop_key in 1..=8u64 {
        let partial = Value::Map(
            top.iter()
                .filter(|(k, _)| *k != Value::Uint(drop_key))
                .cloned()
                .collect(),
        );
        assert!(SecretBody::from_value(&partial).is_err(), "key {drop_key}");
    }
    let mut no_title = b.clone();
    no_title.fields.clear();
    assert!(SecretBody::from_value(&no_title.to_value().unwrap()).is_err());
}

#[test]
fn register_merge_keeps_the_largest_stamp_and_both_values_survive() {
    let a = note("first", 2);
    let mut b = a.clone();
    b.fields.insert(
        Field::Title,
        FieldEntry {
            value: FieldValue::text("second"),
            stamp: stamp(5),
        },
    );
    let merged = merge(&[a.clone(), b.clone()]).unwrap();
    let merged_rev = merge(&[b, a]).unwrap();
    assert!(merged == merged_rev);
    assert!(
        matches!(&merged.fields[&Field::Title].value, FieldValue::Text(t) if t.as_str() == "second")
    );
}

#[test]
fn counter_merge_keeps_the_largest_value() {
    let base = SecretBody {
        secret_id: [3; 16],
        secret_type: SecretType::Passkey,
        parents: Vec::new(),
        fields: BTreeMap::new(),
        sets: BTreeMap::new(),
        custom: BTreeMap::new(),
        state: (SecretState::Active, stamp(1)),
        reseal: false,
    };
    let mut a = base.clone();
    a.fields.insert(
        Field::SignCount,
        FieldEntry {
            value: FieldValue::Uint(9),
            stamp: stamp(2),
        },
    );
    let mut b = base;
    b.fields.insert(
        Field::SignCount,
        FieldEntry {
            value: FieldValue::Uint(4),
            stamp: stamp(8),
        },
    );
    let m = merge(&[a, b]).unwrap();
    assert!(matches!(
        m.fields[&Field::SignCount].value,
        FieldValue::Uint(9)
    ));
}

#[test]
fn set_add_wins_over_a_concurrent_remove_and_purge_is_absorbing() {
    let base = apply_edit(
        None,
        [4; 16],
        SecretType::Password,
        Vec::new(),
        SecretEdit {
            set: vec![(Field::Title, FieldValue::text("t"))],
            add: vec![(SetKind::Tags, SetValue::text("a"))],
            ..SecretEdit::default()
        },
        stamp(1),
        dot(1),
        || [0; 16],
    )
    .unwrap();
    // One side removes "a"; the other re-adds "a" concurrently.
    let removed = apply_edit(
        Some(&base),
        [4; 16],
        SecretType::Password,
        Vec::new(),
        SecretEdit {
            remove: vec![(SetKind::Tags, SetValue::text("a"))],
            ..SecretEdit::default()
        },
        stamp(2),
        dot(2),
        || [0; 16],
    )
    .unwrap();
    let readded = apply_edit(
        Some(&base),
        [4; 16],
        SecretType::Password,
        Vec::new(),
        SecretEdit {
            add: vec![(SetKind::Tags, SetValue::text("a"))],
            ..SecretEdit::default()
        },
        stamp(2),
        dot(3),
        || [0; 16],
    )
    .unwrap();
    let m = merge(&[removed.clone(), readded]).unwrap();
    assert_eq!(m.sets[&SetKind::Tags].visible().count(), 1);

    let purged = apply_edit(
        Some(&base),
        [4; 16],
        SecretType::Password,
        Vec::new(),
        SecretEdit {
            state: Some(SecretState::Purged),
            ..SecretEdit::default()
        },
        stamp(2),
        dot(4),
        || [0; 16],
    )
    .unwrap();
    let mut later = removed;
    later.state = (SecretState::Active, stamp(9));
    assert_eq!(
        merge(&[purged, later]).unwrap().state.0,
        SecretState::Purged
    );
}

#[test]
fn urls_hosts_follow_the_url_standard() {
    assert_eq!(
        url_host("https://Exämple.ORG/a").as_deref(),
        Some("xn--exmple-cua.org")
    );
    assert_eq!(
        url_host("http://10.0.0.1:8080/").as_deref(),
        Some("10.0.0.1")
    );
    assert_eq!(url_host("not a url"), None);
    assert_eq!(url_host("mailto:x@y"), None);
}

// -----------------------------------------------------------------------------------------
// SSH and RDP connections (§ 8.5, ADR 0067)
// -----------------------------------------------------------------------------------------

const HOST_KEY: &str = "SHA256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

fn connection(t: SecretType, set: Vec<(Field, FieldValue)>) -> Result<SecretBody, EditError> {
    apply_edit(
        None,
        [8; 16],
        t,
        Vec::new(),
        SecretEdit {
            set,
            ..SecretEdit::default()
        },
        stamp(1),
        dot(1),
        || [0; 16],
    )
}

fn link(n: u8) -> FieldValue {
    FieldValue::Link(SecretLink {
        locker: [n; 16],
        secret: [n + 1; 16],
    })
}

#[test]
fn connections_round_trip_with_every_field() {
    let ssh = connection(
        SecretType::SshConnection,
        vec![
            (Field::Title, FieldValue::text("Serveur de sauvegarde")),
            (Field::Host, FieldValue::text("10.20.4.12")),
            (Field::Port, FieldValue::Uint(2222)),
            (Field::Username, FieldValue::text("admin")),
            (Field::Password, FieldValue::text("pw")),
            (Field::SshKeyLink, link(1)),
            (Field::Jump, link(3)),
            (Field::HostKey, FieldValue::text(HOST_KEY)),
        ],
    )
    .unwrap();
    assert!(roundtrip(&ssh) == ssh);
    let rdp = connection(
        SecretType::RdpConnection,
        vec![
            (Field::Title, FieldValue::text("Poste comptabilité")),
            (Field::Host, FieldValue::text("dc01.atelier.lan")),
            (Field::Domain, FieldValue::text("ATELIER")),
            (Field::Username, FieldValue::text("m durand")),
            (Field::Password, FieldValue::text("pw")),
            (Field::Jump, link(3)),
            (Field::HostKey, FieldValue::text(HOST_KEY)),
        ],
    )
    .unwrap();
    assert!(roundtrip(&rdp) == rdp);

    // The password is the only sensitive field of a connection.
    for f in [
        Field::Host,
        Field::Port,
        Field::Username,
        Field::Jump,
        Field::HostKey,
    ] {
        assert!(!is_sensitive(SecretType::SshConnection, f));
    }
    assert!(is_sensitive(SecretType::SshConnection, Field::Password));
    assert!(is_sensitive(SecretType::RdpConnection, Field::Password));

    // The index finds a connection by its host, in lower case, and never holds the password.
    let upper = connection(
        SecretType::SshConnection,
        vec![
            (Field::Title, FieldValue::text("t")),
            (Field::Host, FieldValue::text("NAS.Atelier.LAN")),
            (Field::Username, FieldValue::text("admin")),
            (Field::Password, FieldValue::text("pw-marker")),
        ],
    )
    .unwrap();
    let entry = IndexEntry::of(&upper, Vec::new());
    assert_eq!(entry.hosts, ["nas.atelier.lan"]);
    assert_eq!(entry.username.as_deref().map(String::as_str), Some("admin"));
    let encoded = entry.to_value().unwrap();
    let bytes = cbor::encode(&encoded).unwrap();
    assert!(!bytes.windows(9).any(|w| w == b"pw-marker"));
}

#[test]
fn connection_schema_refusals() {
    let title = || (Field::Title, FieldValue::text("t"));
    let host = || (Field::Host, FieldValue::text("h.example"));
    let with = |t, extra: (Field, FieldValue)| connection(t, vec![title(), host(), extra]).err();
    use SecretType::{RdpConnection as Rdp, SshConnection as Ssh};

    // The host is required.
    assert_eq!(
        connection(Ssh, vec![title()]).err(),
        Some(EditError::Incomplete)
    );
    assert_eq!(
        connection(Rdp, vec![title()]).err(),
        Some(EditError::Incomplete)
    );
    // Hosts that are empty, too long, start an option, or carry a forbidden character.
    for bad in [
        "",
        "-oProxyCommand=x",
        "a b",
        "a/b",
        "user@host",
        "[::1]",
        "fe80::1%eth0",
        "h\n",
        "exämple.org",
        "a;b",
        "$(x)",
    ] {
        assert_eq!(
            connection(Ssh, vec![title(), (Field::Host, FieldValue::text(bad))]).err(),
            Some(EditError::NotAllowed),
            "{bad:?}"
        );
    }
    let long = "a".repeat(256);
    assert_eq!(
        connection(Ssh, vec![title(), (Field::Host, FieldValue::text(&long))]).err(),
        Some(EditError::NotAllowed)
    );
    for good in [
        "::1",
        "2001:db8::1",
        "srv_01.lan",
        "10.0.0.1",
        &"a".repeat(255),
    ] {
        assert!(
            connection(Ssh, vec![title(), (Field::Host, FieldValue::text(good))]).is_ok(),
            "{good:?}"
        );
    }
    // Ports.
    for bad in [0, 65_536, u64::MAX] {
        assert_eq!(
            with(Ssh, (Field::Port, FieldValue::Uint(bad))),
            Some(EditError::NotAllowed)
        );
    }
    assert!(with(Ssh, (Field::Port, FieldValue::Uint(65_535))).is_none());
    assert_eq!(
        with(Ssh, (Field::Port, FieldValue::text("22"))),
        Some(EditError::NotAllowed)
    );
    // User names and domains: no control character, no leading dash; a space is fine.
    for bad in ["-l root", "a\nb", "a\u{7f}", "a\0"] {
        assert_eq!(
            with(Ssh, (Field::Username, FieldValue::text(bad))),
            Some(EditError::NotAllowed)
        );
        assert_eq!(
            with(Rdp, (Field::Domain, FieldValue::text(bad))),
            Some(EditError::NotAllowed)
        );
    }
    assert!(with(Rdp, (Field::Username, FieldValue::text("Jean Dupont"))).is_none());
    // Fingerprints.
    for bad in [
        "",
        "SHA256:",
        "sha256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
        "MD5:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
        "SHA256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
        "SHA256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
        "SHA256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
        "SHA256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA ",
    ] {
        assert_eq!(
            with(Ssh, (Field::HostKey, FieldValue::text(bad))),
            Some(EditError::NotAllowed),
            "{bad:?}"
        );
    }
    // Fields of the other connection type, and connection fields outside connections.
    assert_eq!(
        with(Ssh, (Field::Domain, FieldValue::text("D"))),
        Some(EditError::NotAllowed)
    );
    assert_eq!(
        with(Rdp, (Field::SshKeyLink, link(1))),
        Some(EditError::NotAllowed)
    );
    assert_eq!(
        with(Ssh, (Field::SshPrivateKey, FieldValue::bytes(b"k"))),
        Some(EditError::NotAllowed)
    );
    for t in [SecretType::Password, SecretType::SshKey, SecretType::Note] {
        for extra in [
            (Field::Host, FieldValue::text("h")),
            (Field::Port, FieldValue::Uint(22)),
            (Field::Jump, link(1)),
            (Field::HostKey, FieldValue::text(HOST_KEY)),
        ] {
            assert_eq!(
                connection(t, vec![title(), extra]).err(),
                Some(EditError::NotAllowed)
            );
        }
    }
    // A link must be a link, and a text is not one.
    assert_eq!(
        with(Ssh, (Field::Jump, FieldValue::text("x"))),
        Some(EditError::NotAllowed)
    );
    // URLs and SSH key hosts are not sets of a connection.
    let urls = apply_edit(
        None,
        [8; 16],
        Ssh,
        Vec::new(),
        SecretEdit {
            set: vec![title(), host()],
            add: vec![(SetKind::Urls, SetValue::text("https://a.example"))],
            ..SecretEdit::default()
        },
        stamp(1),
        dot(1),
        || [0; 16],
    );
    assert_eq!(urls.err(), Some(EditError::NotAllowed));
    // Clearing the host leaves an incomplete connection.
    let base = connection(Ssh, vec![title(), host()]).unwrap();
    let cleared = apply_edit(
        Some(&base),
        [8; 16],
        Ssh,
        Vec::new(),
        SecretEdit {
            clear: vec![Field::Host],
            ..SecretEdit::default()
        },
        stamp(2),
        dot(2),
        || [0; 16],
    );
    assert_eq!(cleared.err(), Some(EditError::Incomplete));
}

/// Replaces the value of field `field` in an encoded secret.
fn with_field_value(body: &SecretBody, field: Field, value: Value) -> Value {
    let mut v = body.to_value().unwrap();
    if let Value::Map(top) = &mut v {
        for (k, val) in top.iter_mut() {
            if *k == Value::Uint(4) {
                if let Value::Map(fields) = val {
                    for (fk, entry) in fields.iter_mut() {
                        if *fk == Value::Uint(field as u64) {
                            if let Value::Map(e) = entry {
                                e[0].1 = value.clone();
                            }
                        }
                    }
                }
            }
        }
    }
    v
}

#[test]
fn malformed_connection_values_are_refused_on_decode() {
    let b = connection(
        SecretType::SshConnection,
        vec![
            (Field::Title, FieldValue::text("t")),
            (Field::Host, FieldValue::text("h.example")),
            (Field::Port, FieldValue::Uint(22)),
            (Field::Username, FieldValue::text("u")),
            (Field::Jump, link(1)),
            (Field::HostKey, FieldValue::text(HOST_KEY)),
        ],
    )
    .unwrap();
    assert!(SecretBody::from_value(&b.to_value().unwrap()).is_ok());
    let cases = [
        (Field::Host, Value::text("-oProxyCommand=x")),
        (Field::Host, Value::text("")),
        (Field::Host, Value::Uint(1)),
        (Field::Port, Value::Uint(0)),
        (Field::Port, Value::Uint(65_536)),
        (Field::Port, Value::text("22")),
        (Field::Username, Value::text("-x")),
        (Field::HostKey, Value::text("SHA256:short")),
        // A link with a short identifier, a missing key, an extra key.
        (
            Field::Jump,
            Value::map(vec![
                (1, Value::bytes(&[1; 15])),
                (2, Value::bytes(&[2; 16])),
            ]),
        ),
        (Field::Jump, Value::map(vec![(1, Value::bytes(&[1; 16]))])),
        (
            Field::Jump,
            Value::map(vec![
                (1, Value::bytes(&[1; 16])),
                (2, Value::bytes(&[2; 16])),
                (3, Value::Uint(0)),
            ]),
        ),
        (Field::Jump, Value::bytes(&[1; 32])),
    ];
    for (field, value) in cases {
        let v = with_field_value(&b, field, value);
        assert!(
            SecretBody::from_value(&v).is_err(),
            "field {} accepted",
            field as u64
        );
    }
    // Unknown types are still refused.
    let mut v = b.to_value().unwrap();
    if let Value::Map(top) = &mut v {
        for (k, val) in top.iter_mut() {
            if *k == Value::Uint(2) {
                *val = Value::Uint(9);
            }
        }
    }
    assert!(SecretBody::from_value(&v).is_err());
}

#[test]
fn concurrent_link_writes_merge_as_registers() {
    let base = connection(
        SecretType::SshConnection,
        vec![
            (Field::Title, FieldValue::text("t")),
            (Field::Host, FieldValue::text("h")),
        ],
    )
    .unwrap();
    let edit = |l: u64, v: FieldValue| {
        apply_edit(
            Some(&base),
            [8; 16],
            SecretType::SshConnection,
            Vec::new(),
            SecretEdit {
                set: vec![(Field::Jump, v)],
                ..SecretEdit::default()
            },
            stamp(l),
            dot(l),
            || [0; 16],
        )
        .unwrap()
    };
    let a = edit(2, link(1));
    let b = edit(3, link(5));
    for heads in [[a.clone(), b.clone()], [b, a]] {
        let m = merge(&heads).unwrap();
        assert!(m.fields[&Field::Jump].value == link(5));
    }
}

#[test]
fn each_type_belongs_to_its_format_version() {
    for t in SecretType::ALL {
        let expected = match t {
            SecretType::Profile => 7,
            t if t.is_connection() => 2,
            _ => 1,
        };
        assert_eq!(t.min_format_version(), expected);
    }
    assert_eq!(SecretType::SshConnection.default_port(), Some(22));
    assert_eq!(SecretType::RdpConnection.default_port(), Some(3389));
    assert_eq!(SecretType::Password.default_port(), None);
}

proptest::proptest! {
    /// Whatever the text, an accepted host holds only the characters of § 8.5 and cannot be
    /// read as a command-line option; and what is accepted on write is accepted on read.
    #[test]
    fn accepted_hosts_are_safe_and_round_trip(s in "\\PC{0,40}|[A-Za-z0-9._:-]{0,40}") {
        let r = connection(
            SecretType::SshConnection,
            vec![
                (Field::Title, FieldValue::text("t")),
                (Field::Host, FieldValue::text(&s)),
            ],
        );
        proptest::prop_assert_eq!(r.is_ok(), is_valid_host(&s));
        if let Ok(b) = r {
            proptest::prop_assert!(!s.is_empty() && !s.starts_with('-'));
            proptest::prop_assert!(s.bytes().all(|c| c.is_ascii_alphanumeric() || b".-_:".contains(&c)));
            proptest::prop_assert!(roundtrip(&b) == b);
        }
    }
}

#[test]
fn the_folder_field_reads_back_and_a_move_to_the_root_wins_over_an_older_folder() {
    let base = note("x", 1);
    let edit = |b: &SecretBody, f: Option<Id16>, l: u64, dev: u8| {
        let mut s = stamp(l);
        s.device = [dev; 16];
        apply_edit(
            Some(b),
            b.secret_id,
            b.secret_type,
            Vec::new(),
            SecretEdit {
                set: vec![(Field::Folder, FieldValue::Folder(f))],
                ..SecretEdit::default()
            },
            s,
            dot(l),
            || [9; 16],
        )
        .unwrap()
    };
    let in_folder = edit(&base, Some([4; 16]), 2, 2);
    assert!(roundtrip(&in_folder) == in_folder);
    assert_eq!(in_folder.folder(), Some([4; 16]));
    assert_eq!(in_folder.min_format_version(), 3);
    assert_eq!(base.min_format_version(), 1);
    // Concurrently: one moves to the root (later stamp), the other edits the title.
    let to_root = edit(&in_folder, None, 3, 3);
    assert!(roundtrip(&to_root) == to_root);
    let mut renamed = in_folder.clone();
    renamed.fields.insert(
        Field::Title,
        FieldEntry {
            value: FieldValue::text("y"),
            stamp: stamp(3),
        },
    );
    let m = merge(&[renamed.clone(), to_root.clone()]).unwrap();
    assert_eq!(m.folder(), None);
    let m2 = merge(&[to_root, renamed]).unwrap();
    assert!(m == m2);
}

#[test]
fn locker_metadata_with_folders_reads_back_and_without_them_keeps_its_v2_form() {
    let meta = LockerBody::edit(
        None,
        Vec::new(),
        vec![(LockerField::Name, FieldValue::text("Casier"))],
        stamp(1),
    )
    .unwrap();
    let v2_bytes = cbor::encode(&meta.to_value().unwrap()).unwrap();
    assert_eq!(meta.min_format_version(), 1);
    let with = LockerBody::edit_folders(
        Some(&meta),
        Vec::new(),
        vec![crate::folder::FolderEdit::Create {
            id: [5; 16],
            name: Zeroizing::new("Dossier".to_owned()),
            parent: None,
        }],
        stamp(2),
    )
    .unwrap();
    assert_eq!(with.min_format_version(), 3);
    let bytes = cbor::encode(&with.to_value().unwrap()).unwrap();
    let back = LockerBody::from_value(&cbor::decode(&bytes).unwrap()).unwrap();
    assert!(back == with);
    // No folder: the encoding is the one of version 2 (no key 3).
    let back = LockerBody::from_value(&cbor::decode(&v2_bytes).unwrap()).unwrap();
    assert!(back.folders.is_empty());
    assert!(cbor::encode(&back.to_value().unwrap()).unwrap() == v2_bytes);
    // An empty folder map is not canonical: the key is omitted instead.
    let mut v = meta.to_value().unwrap();
    if let Value::Map(m) = &mut v {
        m.push((Value::Uint(3), Value::Map(Vec::new())));
    }
    assert!(LockerBody::from_value(&v).is_err());
    // Merging keeps folders from every head.
    let merged = merge_locker(&[meta, with.clone()]).unwrap();
    assert!(merged.folders == with.folders);
}

// -----------------------------------------------------------------------------------------
// Application links (§ 8.3, format version 5, ADR 0092)
// -----------------------------------------------------------------------------------------

fn app(id: &str, byte: u8) -> AppLink {
    AppLink {
        platform: AppPlatform::Android,
        id: id.to_owned(),
        fingerprint: [byte; 32],
    }
}

fn password_with(add: Vec<AppLink>) -> Result<SecretBody, EditError> {
    apply_edit(
        None,
        [7; 16],
        SecretType::Password,
        Vec::new(),
        SecretEdit {
            set: vec![(Field::Title, FieldValue::text("Instagram"))],
            add: add
                .into_iter()
                .map(|a| (SetKind::Apps, SetValue::App(a)))
                .collect(),
            ..SecretEdit::default()
        },
        stamp(1),
        dot(1),
        || [9; 16],
    )
}

fn edit_apps(base: &SecretBody, l: u64, add: Vec<AppLink>, remove: Vec<AppLink>) -> SecretBody {
    let set = |list: Vec<AppLink>| {
        list.into_iter()
            .map(|a| (SetKind::Apps, SetValue::App(a)))
            .collect()
    };
    apply_edit(
        Some(base),
        base.secret_id,
        base.secret_type,
        Vec::new(),
        SecretEdit {
            add: set(add),
            remove: set(remove),
            ..SecretEdit::default()
        },
        stamp(l),
        dot(l),
        || [9; 16],
    )
    .unwrap()
}

/// The encoding of `body` with the value of its only application link replaced by `link`.
fn with_app_value(body: &SecretBody, link: Value) -> Value {
    let mut v = body.to_value().unwrap();
    let Value::Map(top) = &mut v else { panic!() };
    for (k, sets) in top.iter_mut() {
        if *k != Value::Uint(5) {
            continue;
        }
        let Value::Map(sets) = sets else { panic!() };
        for (kind, set) in sets.iter_mut() {
            if *kind != Value::Uint(SetKind::Apps as u64) {
                continue;
            }
            let Value::Map(set) = set else { panic!() };
            let Value::Array(elems) = &mut set[0].1 else {
                panic!()
            };
            let Value::Map(elem) = &mut elems[0] else {
                panic!()
            };
            elem[0].1 = link.clone();
        }
    }
    v
}

#[test]
fn an_application_link_reads_back_and_makes_a_version_5_object() {
    let plain = password_with(Vec::new()).unwrap();
    assert_eq!(plain.min_format_version(), 1);
    assert!(plain.app_links().is_empty());
    assert!(IndexEntry::of(&plain, Vec::new()).apps.is_empty());

    let link = app("com.instagram.android", 0xab);
    let b = password_with(vec![link.clone()]).unwrap();
    assert!(roundtrip(&b) == b);
    assert_eq!(b.min_format_version(), APPS_FORMAT_VERSION);
    assert!(b.app_links() == [link.clone()]);
    assert!(IndexEntry::of(&b, Vec::new()).apps == [link.clone()]);

    // A TOTP secret may carry one too; the other types may not.
    for (t, allowed) in [
        (SecretType::Totp, true),
        (SecretType::Note, false),
        (SecretType::SshKey, false),
        (SecretType::Passkey, false),
        (SecretType::File, false),
    ] {
        let r = apply_edit(
            None,
            [7; 16],
            t,
            Vec::new(),
            SecretEdit {
                set: vec![(Field::Title, FieldValue::text("t"))],
                add: vec![(SetKind::Apps, SetValue::App(link.clone()))],
                ..SecretEdit::default()
            },
            stamp(1),
            dot(1),
            || [9; 16],
        );
        match r {
            Ok(_) => assert!(allowed, "{t:?}"),
            Err(e) => assert!(!allowed && e == EditError::NotAllowed, "{t:?}"),
        }
    }
}

#[test]
fn application_identifiers_follow_the_package_name_rule() {
    for good in [
        "com.instagram.android",
        "a.b",
        "org.mozilla.firefox_beta",
        "Com.Example.APP2",
    ] {
        assert!(is_valid_app_id(good), "{good}");
        assert!(password_with(vec![app(good, 1)]).is_ok(), "{good}");
    }
    let long = format!("a.{}", "b".repeat(MAX_APP_ID - 1));
    for bad in [
        "",
        "instagram",
        ".com.example",
        "com.example.",
        "com.exa mple",
        "com.example/app",
        "com.exämple.app",
        "com.example-app",
        "*.example",
        long.as_str(),
    ] {
        assert!(!is_valid_app_id(bad), "{bad}");
        assert!(
            password_with(vec![app(bad, 1)]) == Err(EditError::NotAllowed),
            "{bad}"
        );
    }
    let longest = format!("a.{}", "b".repeat(MAX_APP_ID - 2));
    assert!(is_valid_app_id(&longest));
}

#[test]
fn malformed_application_links_are_refused_on_decode() {
    let b = password_with(vec![app("com.example.app", 3)]).unwrap();
    let fingerprint = || Value::bytes(&[3; 32]);
    let id = || Value::text("com.example.app");
    let good = Value::map(vec![(1, Value::Uint(1)), (2, id()), (3, fingerprint())]);
    assert!(SecretBody::from_value(&with_app_value(&b, good)).is_ok());
    for (what, bad) in [
        (
            "unknown platform",
            Value::map(vec![(1, Value::Uint(2)), (2, id()), (3, fingerprint())]),
        ),
        (
            "platform zero",
            Value::map(vec![(1, Value::Uint(0)), (2, id()), (3, fingerprint())]),
        ),
        (
            "not a package name",
            Value::map(vec![
                (1, Value::Uint(1)),
                (2, Value::text("instagram")),
                (3, fingerprint()),
            ]),
        ),
        (
            "short fingerprint",
            Value::map(vec![
                (1, Value::Uint(1)),
                (2, id()),
                (3, Value::bytes(&[3; 31])),
            ]),
        ),
        (
            "long fingerprint",
            Value::map(vec![
                (1, Value::Uint(1)),
                (2, id()),
                (3, Value::bytes(&[3; 33])),
            ]),
        ),
        (
            "fingerprint as text",
            Value::map(vec![(1, Value::Uint(1)), (2, id()), (3, Value::text("x"))]),
        ),
        (
            "missing fingerprint",
            Value::map(vec![(1, Value::Uint(1)), (2, id())]),
        ),
        (
            "unknown key",
            Value::map(vec![
                (1, Value::Uint(1)),
                (2, id()),
                (3, fingerprint()),
                (4, Value::Uint(0)),
            ]),
        ),
        ("a text, as a URL", Value::text("android://com.example.app")),
    ] {
        assert!(
            SecretBody::from_value(&with_app_value(&b, bad)).is_err(),
            "{what}"
        );
    }
}

#[test]
fn application_links_are_bounded_merged_and_removed_as_a_set() {
    // The same package signed by another key is another link.
    let official = app("com.example.app", 1);
    let namesake = app("com.example.app", 2);
    let b = password_with(vec![official.clone(), namesake.clone()]).unwrap();
    assert_eq!(b.app_links().len(), 2);

    // 32 links at most.
    let many: Vec<AppLink> = (0..MAX_APP_LINKS)
        .map(|i| app(&format!("com.example.app{i}"), 1))
        .collect();
    let full = password_with(many.clone()).unwrap();
    assert_eq!(full.app_links().len(), MAX_APP_LINKS);
    let mut over = many;
    over.push(app("com.example.one.more", 1));
    assert!(password_with(over) == Err(EditError::NotAllowed));

    // Added twice: shown once. Removing takes every adding point of the value.
    let base = password_with(vec![official.clone()]).unwrap();
    let again = edit_apps(&base, 2, vec![official.clone()], Vec::new());
    assert!(again.app_links() == [official.clone()]);
    let removed = edit_apps(&again, 3, Vec::new(), vec![official.clone()]);
    assert!(removed.app_links().is_empty());
    assert!(IndexEntry::of(&removed, Vec::new()).apps.is_empty());
    // The removal points stay: still an object of version 5, and it reads back.
    assert_eq!(removed.min_format_version(), APPS_FORMAT_VERSION);
    assert!(roundtrip(&removed) == removed);
    // Removing a link that is not there changes nothing.
    let same = edit_apps(&base, 4, Vec::new(), vec![namesake.clone()]);
    assert!(same.app_links() == [official.clone()]);

    // Add wins over a concurrent remove; two concurrent adds both stay.
    let left = edit_apps(&base, 5, Vec::new(), vec![official.clone()]);
    let right = edit_apps(
        &base,
        6,
        vec![official.clone(), namesake.clone()],
        Vec::new(),
    );
    let merged = merge(&[left.clone(), right.clone()]).unwrap();
    assert!(merged.app_links() == merge(&[right, left]).unwrap().app_links());
    assert_eq!(merged.app_links().len(), 2);
}

#[test]
fn the_index_carries_application_links_sorted_and_refuses_a_bad_key_12() {
    let a = app("com.example.zeta", 1);
    let b = app("com.example.alpha", 9);
    let c = app("a.b", 5);
    let body = password_with(vec![a.clone(), b.clone(), c.clone()]).unwrap();
    let entry = IndexEntry::of(&body, Vec::new());
    // Canonical order, that of the encodings: the shortest identifier first, not the
    // alphabetical order.
    assert!(entry.apps == [c.clone(), a.clone(), b.clone()]);

    let shard = |entry: IndexEntry| IndexShard {
        locker_id: [4; 16],
        built_from: Vec::new(),
        name: Zeroizing::new("Personnel".to_owned()),
        meta_heads: Vec::new(),
        entries: BTreeMap::from([(entry.secret_id, entry)]),
        folders: Folders::new(),
    };
    let with = shard(entry.clone());
    let bytes = with.encode().unwrap();
    assert!(IndexShard::decode(&bytes).unwrap() == with);

    // Without links, the entry keeps its earlier form: no key 12.
    let plain = IndexEntry::of(&password_with(Vec::new()).unwrap(), Vec::new());
    let plain = plain.to_value().unwrap();
    let Value::Map(m) = &plain else { panic!() };
    assert!(m.iter().all(|(k, _)| *k != Value::Uint(12)));

    // Key 12 present but empty, unsorted, or holding a bad link: refused.
    let entry_with = |apps: Value| {
        let mut v = entry.to_value().unwrap();
        let Value::Map(m) = &mut v else { panic!() };
        m.retain(|(k, _)| *k != Value::Uint(12));
        m.push((Value::Uint(12), apps));
        v
    };
    assert!(IndexEntry::from_value(&entry_with(Value::Array(Vec::new()))).is_err());
    assert!(
        IndexEntry::from_value(&entry_with(Value::Array(vec![a.to_value(), c.to_value()])))
            .is_err()
    );
    assert!(IndexEntry::from_value(&entry_with(Value::Array(vec![Value::text("a.b")]))).is_err());
    assert!(
        IndexEntry::from_value(&entry_with(Value::Array(vec![c.to_value(), a.to_value()]))).is_ok()
    );
}

proptest::proptest! {
    /// Whatever the text, an accepted identifier holds only the characters of § 8.3, and
    /// what is accepted on write is accepted on read.
    #[test]
    fn accepted_application_identifiers_round_trip(s in "\\PC{0,40}|[A-Za-z0-9_.]{0,40}") {
        let ok = is_valid_app_id(&s);
        if ok {
            proptest::prop_assert!(s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.'));
            proptest::prop_assert!(s.contains('.') && !s.starts_with('.') && !s.ends_with('.'));
        }
        let link = AppLink { platform: AppPlatform::Android, id: s.clone(), fingerprint: [7; 32] };
        proptest::prop_assert_eq!(AppLink::from_value(&link.to_value()).is_ok(), ok);
        proptest::prop_assert_eq!(password_with(vec![link]).is_ok(), ok);
    }
}

/// The largest version the rules of § 7.3 and § 8 allow, whatever its size: every set of the
/// type with the most sets, full of removed elements, every custom field, the most parents.
/// It stays far below the item budget of a sealed content (ADR 0101).
#[test]
fn the_largest_secret_body_fits_the_item_budget_of_a_payload() {
    use crate::model::MAX_PAYLOAD_ITEMS;

    fn items(v: &Value) -> usize {
        1 + match v {
            Value::Array(a) => a.iter().map(items).sum(),
            Value::Map(m) => m.iter().map(|(k, v)| items(k) + items(v)).sum(),
            _ => 0,
        }
    }
    let stamp = Stamp {
        lamport: 1,
        member: [1; 16],
        device: [2; 16],
    };
    let dots: Vec<Dot> = (0..4096)
        .map(|idx| Dot {
            member: [1; 16],
            device: [2; 16],
            seq: 1,
            idx,
        })
        .collect();
    let full = |value: SetValue| OrSet {
        elems: dots
            .iter()
            .map(|d| OrElem {
                value: value.clone(),
                dot: *d,
            })
            .collect(),
        removed: dots.clone(),
    };
    let mut body = password_with(Vec::new()).unwrap();
    body.parents = (0..256u16)
        .map(|i| {
            let mut p = [0; 48];
            p[..2].copy_from_slice(&i.to_be_bytes());
            p
        })
        .collect();
    let attachment = SetValue::Attachment(AttachmentRef {
        id: [3; 16],
        key: Zeroizing::new([4; 32]),
        name: String::new(),
        media_type: String::new(),
        size: 0,
        chunks: 1,
        digest: Some([5; 48]),
    });
    for (kind, value) in [
        (SetKind::Tags, SetValue::Text(Zeroizing::new("t".into()))),
        (SetKind::Urls, SetValue::Text(Zeroizing::new("u".into()))),
        (SetKind::Apps, SetValue::App(app("a.b", 1))),
        (SetKind::Logins, SetValue::Login(Login::new("a", Some("b")))),
        (SetKind::Attachments, attachment),
    ] {
        body.sets.insert(kind, full(value));
    }
    for i in 0..64u8 {
        body.custom.insert(
            [i; 16],
            CustomEntry {
                value: Some(CustomField {
                    label: "l".into(),
                    value: Zeroizing::new("v".into()),
                    sensitive: true,
                }),
                stamp,
            },
        );
    }
    let v = body.to_value().unwrap();
    // A reader takes it: the bounds above are those of the decoder.
    assert!(SecretBody::from_value(&v).is_ok());
    let n = items(&v);
    assert_eq!(n, 550_341);
    assert!(n < MAX_PAYLOAD_ITEMS / 3 * 2);
}

/// A value of the right form for a field, different for each field.
fn sample(kind: Kind, f: Field) -> FieldValue {
    let n = f as u64;
    match kind {
        Kind::Text(_) | Kind::Host | Kind::Login(_) => FieldValue::text(&format!("valeur-{n}")),
        Kind::Bytes(_) => FieldValue::bytes(&[n.to_le_bytes()[0]; 16]),
        Kind::Bool => FieldValue::Bool(true),
        Kind::Uint | Kind::Port => FieldValue::Uint(n),
        Kind::Alg => FieldValue::Alg(-7),
        Kind::Totp => FieldValue::Totp(TotpConfig {
            secret: Zeroizing::new(vec![5; 20]),
            algorithm: 2,
            digits: 8,
            period: 60,
            issuer: Some("Exemple".into()),
        }),
        Kind::Link => FieldValue::Link(SecretLink {
            locker: [3; 16],
            secret: [n.to_le_bytes()[0]; 16],
        }),
        Kind::HostKey => FieldValue::text(&format!("SHA256:{}", "a".repeat(43))),
        Kind::Folder => FieldValue::Folder(Some([4; 16])),
        Kind::Line(_) => FieldValue::text(&format!("valeur-{n}")),
        Kind::Address(_) => FieldValue::text(&format!("ligne-{n}\nligne-2")),
        Kind::Date => FieldValue::text("1988-02-29"),
        Kind::Country => FieldValue::text("FR"),
    }
}

/// A secret of type `t` with every field and every set the format allows, one tag removed
/// and one custom field deleted.
fn full(t: SecretType) -> SecretBody {
    let set = Field::ALL
        .into_iter()
        .filter_map(|f| field_spec(t, f).map(|s| (f, sample(s.kind, f))))
        .collect();
    let mut add = Vec::new();
    for k in SetKind::ALL {
        match set_spec(t, k).map(|s| s.elem) {
            Some(ElemKind::Text(_)) => {
                for v in ["un", "deux", "un"] {
                    add.push((k, SetValue::text(v)));
                }
            }
            Some(ElemKind::Attachment) => add.push((
                k,
                SetValue::Attachment(AttachmentRef {
                    id: [6; 16],
                    key: Zeroizing::new([7; 32]),
                    name: "plan.pdf".into(),
                    media_type: "application/pdf".into(),
                    size: 3,
                    chunks: 1,
                    digest: Some([8; 48]),
                }),
            )),
            Some(ElemKind::App) => add.push((
                k,
                SetValue::App(AppLink {
                    platform: AppPlatform::Android,
                    id: "com.exemple.app".into(),
                    fingerprint: [9; 32],
                }),
            )),
            Some(ElemKind::Login) => {
                for l in [
                    Login::new("06 12 34 56 78", Some("téléphone")),
                    Login::new("camille@exemple.org", None),
                ] {
                    add.push((k, SetValue::Login(l)));
                }
            }
            None => {}
        }
    }
    let custom = |label: &str| CustomField {
        label: label.to_owned(),
        value: Zeroizing::new("valeur perso".to_owned()),
        sensitive: true,
    };
    let mut next = 0u8;
    let base = apply_edit(
        None,
        [7; 16],
        t,
        Vec::new(),
        SecretEdit {
            set,
            add,
            set_custom: vec![(None, custom("gardé")), (None, custom("supprimé"))],
            ..SecretEdit::default()
        },
        stamp(1),
        dot(1),
        || {
            next += 1;
            [next; 16]
        },
    )
    .unwrap();
    edited(
        &base,
        SecretEdit {
            add: vec![(SetKind::Tags, SetValue::text("retirée"))],
            remove_custom: vec![[2; 16]],
            ..SecretEdit::default()
        },
        2,
    )
}

fn edited(base: &SecretBody, edit: SecretEdit, l: u64) -> SecretBody {
    apply_edit(
        Some(base),
        base.secret_id,
        base.secret_type,
        vec![[1; 48]],
        edit,
        stamp(l),
        dot(l),
        || [l.to_le_bytes()[0]; 16],
    )
    .unwrap()
}

/// ADR 0103: every field and set the format knows, of every type, is found in the copy. The
/// lists walked are those of the format: a field added later without its copy fails here.
#[test]
fn a_copy_carries_every_field_and_set_but_the_folder() {
    let mut fields = BTreeSet::new();
    let mut kinds = BTreeSet::new();
    for t in SecretType::ALL {
        let removed = SecretEdit {
            remove: vec![(SetKind::Tags, SetValue::text("retirée"))],
            ..SecretEdit::default()
        };
        let source = edited(&full(t), removed, 3);
        let mut edit = source.copy_edit();
        for a in source.attachments() {
            edit.add
                .push((SetKind::Attachments, SetValue::Attachment(a.clone())));
        }
        assert!(edit.clear.is_empty() && edit.state.is_none());
        let copy = apply_edit(
            None,
            [70; 16],
            t,
            Vec::new(),
            edit,
            stamp(9),
            dot(9),
            || [71; 16],
        )
        .unwrap();
        assert!(roundtrip(&copy) == copy);
        for f in Field::ALL {
            let value = |b: &SecretBody| b.fields.get(&f).map(|e| e.value.clone());
            assert_eq!(value(&source).is_some(), field_spec(t, f).is_some());
            if f == Field::Folder {
                assert!(value(&copy).is_none());
                fields.insert(f);
            } else {
                assert!(value(&copy) == value(&source), "{t:?} {f:?}");
                if value(&copy).is_some() {
                    fields.insert(f);
                }
            }
        }
        for k in SetKind::ALL {
            let visible = |b: &SecretBody| -> Vec<SetValue> {
                b.sets
                    .get(&k)
                    .map(|s| s.visible().cloned().collect())
                    .unwrap_or_default()
            };
            let (had, has) = (visible(&source), visible(&copy));
            assert_eq!(has.is_empty(), set_spec(t, k).is_none(), "{t:?} {k:?}");
            assert!(had.iter().all(|v| has.contains(v)));
            assert!(has.iter().all(|v| had.contains(v)), "a removed element");
            for (i, v) in has.iter().enumerate() {
                assert!(!has[..i].contains(v), "twice the same element");
                kinds.insert(k);
            }
        }
        let custom: Vec<&CustomField> = copy
            .custom
            .values()
            .filter_map(|e| e.value.as_ref())
            .collect();
        assert_eq!(copy.custom.len(), 1, "a deleted custom field is not copied");
        assert!(custom[0].label.as_str() == "gardé" && custom[0].sensitive);
        assert!(!copy.custom.contains_key(&[1; 16]), "a new identifier");
    }
    assert_eq!(fields.len(), Field::ALL.len());
    assert_eq!(kinds.len(), SetKind::ALL.len());
}

/// The writes of a state change with any write but one of the folder, and not with a reseal.
#[test]
fn the_writes_of_a_state_tell_a_change() {
    let base = full(SecretType::Password);
    let mut resealed = base.clone();
    resealed.reseal = true;
    resealed.parents = vec![[5; 48]];
    assert_eq!(base.writes(), resealed.writes());
    let folder = SecretEdit {
        set: vec![(Field::Folder, FieldValue::Folder(None))],
        ..SecretEdit::default()
    };
    assert_eq!(base.writes(), edited(&base, folder, 5).writes());
    for edit in [
        SecretEdit {
            set: vec![(Field::Password, FieldValue::text("autre"))],
            ..SecretEdit::default()
        },
        SecretEdit {
            clear: vec![Field::Notes],
            ..SecretEdit::default()
        },
        SecretEdit {
            add: vec![(SetKind::Tags, SetValue::text("neuve"))],
            ..SecretEdit::default()
        },
        SecretEdit {
            remove: vec![(SetKind::Tags, SetValue::text("deux"))],
            ..SecretEdit::default()
        },
        SecretEdit {
            remove_custom: vec![[1; 16]],
            ..SecretEdit::default()
        },
        SecretEdit {
            state: Some(SecretState::Trash),
            ..SecretEdit::default()
        },
    ] {
        assert_ne!(base.writes(), edited(&base, edit, 5).writes());
    }
}

// -----------------------------------------------------------------------------------------
// Other logins (§ 8.3, format version 7, ADR 0107)
// -----------------------------------------------------------------------------------------

fn login_edit(main: Option<&str>, add: &[Login], remove: &[Login]) -> SecretEdit {
    let element = |l: &Login| (SetKind::Logins, SetValue::Login(l.clone()));
    SecretEdit {
        set: main
            .map(|m| (Field::Username, FieldValue::text(m)))
            .into_iter()
            .collect(),
        add: add.iter().map(element).collect(),
        remove: remove.iter().map(element).collect(),
        ..SecretEdit::default()
    }
}

fn try_edit(base: &SecretBody, edit: SecretEdit, l: u64) -> Result<SecretBody, EditError> {
    apply_edit(
        Some(base),
        base.secret_id,
        base.secret_type,
        Vec::new(),
        edit,
        stamp(l),
        dot(l),
        || [9; 16],
    )
}

/// A password of `camille` with these other logins.
fn account(logins: &[Login]) -> SecretBody {
    let base = password_with(Vec::new()).unwrap();
    try_edit(&base, login_edit(Some("camille"), logins, &[]), 2).unwrap()
}

fn phone() -> Login {
    Login::new("+33 6 12 34 56 78", Some("téléphone"))
}

fn mail() -> Login {
    Login::new("camille@exemple.org", None)
}

#[test]
fn a_second_login_reads_back_and_makes_a_version_7_object() {
    let plain = account(&[]);
    assert_eq!(plain.min_format_version(), 1);
    assert!(plain.logins().is_empty());

    let b = account(&[mail(), phone()]);
    assert!(roundtrip(&b) == b);
    assert_eq!(b.min_format_version(), LOGINS_FORMAT_VERSION);
    // Canonical order: without a label first.
    assert!(b.logins() == [mail(), phone()]);
    assert!(IndexEntry::of(&b, Vec::new()).logins == [mail(), phone()]);
    // The main one does not move.
    assert_eq!(b.main_login(), Some("camille"));

    // All removed: still an object of version 7, which reads back.
    let emptied = try_edit(&b, login_edit(None, &[], &[mail(), phone()]), 3).unwrap();
    assert!(emptied.logins().is_empty());
    assert_eq!(emptied.min_format_version(), LOGINS_FORMAT_VERSION);
    assert!(roundtrip(&emptied) == emptied);

    // Only a password carries some.
    for t in SecretType::ALL {
        assert_eq!(
            set_spec(t, SetKind::Logins).is_some(),
            t == SecretType::Password
        );
    }
    assert!(
        try_edit(&note("n", 1), login_edit(None, &[mail()], &[]), 2) == Err(EditError::NotAllowed)
    );
}

#[test]
fn logins_out_of_bounds_are_refused_on_write_and_on_read() {
    let base = account(&[]);
    let long = "a".repeat(MAX_LOGIN + 1);
    let label = "a".repeat(MAX_LOGIN_LABEL + 1);
    for bad in [
        Login::new("", None),
        Login::new(&long, None),
        Login::new("x", Some("")),
        Login::new("x", Some(&label)),
    ] {
        assert!(!bad.is_valid());
        assert!(Login::from_value(&bad.to_value()).is_err());
        assert!(try_edit(&base, login_edit(None, &[bad], &[]), 3) == Err(EditError::NotAllowed));
    }
    let longest = Login::new(&long[1..], Some(&label[1..]));
    assert!(try_edit(&base, login_edit(None, &[longest], &[]), 3).is_ok());
    for bad in [
        Value::text("camille"),
        Value::map(vec![(2, Value::text("téléphone"))]),
        Value::map(vec![(1, Value::text("a")), (3, Value::Uint(1))]),
        Value::map(vec![(1, Value::Uint(1))]),
        Value::map(vec![(1, Value::text("a")), (2, Value::Null)]),
    ] {
        assert!(Login::from_value(&bad).is_err());
    }
}

#[test]
fn a_ninth_login_is_refused() {
    let some = |n: usize| -> Vec<Login> {
        (0..n)
            .map(|i| Login::new(&format!("pseudo{i}"), None))
            .collect()
    };
    let full = account(&some(MAX_LOGINS));
    assert_eq!(full.logins().len(), MAX_LOGINS);
    assert!(try_edit(&full, login_edit(None, &[mail()], &[]), 3) == Err(EditError::NotAllowed));
    // Replacing one is fine.
    let one = some(1);
    assert!(try_edit(&full, login_edit(None, &[mail()], &one), 3).is_ok());
}

#[test]
fn a_login_is_never_written_twice() {
    let b = account(&[phone()]);
    let refused = |e: SecretEdit| try_edit(&b, e, 3) == Err(EditError::NotAllowed);
    // The same value, whatever its label; the main one; twice in one edit.
    assert!(refused(login_edit(None, &[phone()], &[])));
    assert!(refused(login_edit(
        None,
        &[Login::new(&phone().value, None)],
        &[]
    )));
    assert!(refused(login_edit(
        None,
        &[Login::new("camille", None)],
        &[]
    )));
    assert!(refused(login_edit(None, &[mail(), mail()], &[])));
    // The main one set to another login of the secret, which stays in the set.
    assert!(refused(login_edit(Some(&phone().value), &[], &[])));

    // Changing the label, or swapping with the main one, is one edit.
    let named = Login::new(&phone().value, Some("mobile"));
    let relabelled = try_edit(
        &b,
        login_edit(None, std::slice::from_ref(&named), &[phone()]),
        3,
    );
    assert!(relabelled.unwrap().logins() == [named]);
    let camille = Login::new("camille", None);
    let edit = login_edit(
        Some(&phone().value),
        std::slice::from_ref(&camille),
        &[phone()],
    );
    let swapped = try_edit(&b, edit, 3).unwrap();
    assert_eq!(swapped.main_login(), Some(phone().value.as_str()));
    assert!(swapped.logins() == [camille]);
}

#[test]
fn a_merge_may_repeat_a_login_which_is_shown_once_and_cleaned_by_the_next_edit() {
    let base = account(&[]);
    // Two devices add the same number, one with a label; one also makes it the main login.
    let bare = Login::new(&phone().value, None);
    let left = try_edit(&base, login_edit(None, std::slice::from_ref(&bare), &[]), 3).unwrap();
    let right = try_edit(&base, login_edit(None, &[phone(), mail()], &[]), 4).unwrap();
    let merged = merge(&[left.clone(), right.clone()]).unwrap();
    assert_eq!(merged.sets[&SetKind::Logins].visible().count(), 3);
    assert!(merged.logins() == [mail(), phone()]);
    assert!(merged.logins() == merge(&[right.clone(), left]).unwrap().logins());
    assert!(roundtrip(&merged).logins() == merged.logins());

    // An edit elsewhere is not refused and touches nothing of it.
    let other = SecretEdit {
        set: vec![(Field::Password, FieldValue::text("neuf"))],
        ..SecretEdit::default()
    };
    let other = try_edit(&merged, other, 5).unwrap();
    assert_eq!(other.sets[&SetKind::Logins].visible().count(), 3);
    // Removing what is shown removes the value: the hidden twin does not come back.
    let removed = try_edit(&merged, login_edit(None, &[], &[phone()]), 5).unwrap();
    assert!(removed.logins() == [mail()]);

    // The main one equal to a login: hidden, and it does not come back when the main changes.
    let main = try_edit(&base, login_edit(Some(&phone().value), &[], &[]), 5).unwrap();
    let merged = merge(&[main, right]).unwrap();
    assert!(merged.logins() == [mail()]);
    let changed = try_edit(&merged, login_edit(Some("autre"), &[], &[]), 6).unwrap();
    assert!(changed.logins() == [mail()]);
    // The copy to another locker writes what is shown, and is not refused.
    let copy = merged.copy_edit();
    let logins = copy.add.iter().filter(|(k, _)| *k == SetKind::Logins);
    assert_eq!(logins.count(), 1);
}

#[test]
fn a_merge_past_the_limit_loses_nothing() {
    let some = |p: &str| -> Vec<Login> {
        (0..MAX_LOGINS)
            .map(|i| Login::new(&format!("{p}{i}"), None))
            .collect()
    };
    let base = account(&[]);
    let left = try_edit(&base, login_edit(None, &some("a"), &[]), 3).unwrap();
    let right = try_edit(&base, login_edit(None, &some("b"), &[]), 4).unwrap();
    let merged = merge(&[left, right]).unwrap();
    assert_eq!(merged.logins().len(), 2 * MAX_LOGINS);
    // The reader takes it, a password change and a removal go through, an addition does not.
    assert!(roundtrip(&merged) == merged);
    let entry = IndexEntry::of(&merged, Vec::new());
    assert!(IndexEntry::from_value(&entry.to_value().unwrap()).unwrap() == entry);
    let password = SecretEdit {
        set: vec![(Field::Password, FieldValue::text("neuf"))],
        ..SecretEdit::default()
    };
    assert!(try_edit(&merged, password, 5).is_ok());
    let one = Login::new("a0", None);
    assert!(try_edit(&merged, login_edit(None, &[], &[one]), 5).is_ok());
    assert!(try_edit(&merged, login_edit(None, &[mail()], &[]), 5) == Err(EditError::NotAllowed));
    // Transferred whole.
    let copy = apply_edit(
        None,
        [70; 16],
        SecretType::Password,
        Vec::new(),
        merged.copy_edit(),
        stamp(9),
        dot(9),
        || [71; 16],
    )
    .unwrap();
    assert!(copy.logins() == merged.logins());

    // Past the bound of the reader, refused.
    let mut v = merged;
    let set = v.sets.get_mut(&SetKind::Logins).unwrap();
    for i in 0..=MAX_MERGED_LOGINS as u64 {
        set.elems.push(OrElem {
            value: SetValue::Login(Login::new(&format!("c{i}"), None)),
            dot: dot(20)(i),
        });
    }
    assert!(SecretBody::from_value(&v.to_value().unwrap()).is_err());
}

/// Members of a shared locker can write concurrent versions that are each readable and add up
/// to more than a reader takes: the merge must stay listed, readable and editable.
#[test]
fn concurrent_versions_past_the_bound_of_the_reader_block_nothing() {
    let base = account(&[]);
    let head = |device: u8| {
        let mut edit = login_edit(None, &[], &[]);
        edit.copied = true;
        for i in 0..MAX_MERGED_LOGINS {
            let l = Login::new(&format!("{device}-{i:03}"), None);
            edit.add.push((SetKind::Logins, SetValue::Login(l)));
        }
        let b = apply_edit(
            Some(&base),
            base.secret_id,
            base.secret_type,
            Vec::new(),
            edit,
            stamp(u64::from(device)),
            dot(u64::from(device)),
            || [9; 16],
        )
        .unwrap();
        assert!(roundtrip(&b).logins() == b.logins());
        b
    };
    let (a, b, c) = (head(3), head(4), head(5));
    let merged = merge(&[a.clone(), b.clone(), c.clone()]).unwrap();
    assert_eq!(merged.logins().len(), MAX_MERGED_LOGINS);
    assert!(merged.logins() == merge(&[c, b, a]).unwrap().logins());
    let entry = IndexEntry::of(&merged, Vec::new());
    assert!(IndexEntry::from_value(&entry.to_value().unwrap()).unwrap() == entry);

    // A password change goes through, and what it writes can be read by the others.
    let password = SecretEdit {
        set: vec![(Field::Password, FieldValue::text("neuf"))],
        ..SecretEdit::default()
    };
    let removal = login_edit(None, &[], &merged.logins()[..1]);
    for (edit, left) in [
        (password, MAX_MERGED_LOGINS),
        (removal, MAX_MERGED_LOGINS - 1),
    ] {
        let next = try_edit(&merged, edit, 9).unwrap();
        assert_eq!(roundtrip(&next).logins().len(), left);
    }
}

#[test]
fn the_index_refuses_a_bad_key_13() {
    let entry = IndexEntry::of(&account(&[phone(), mail()]), Vec::new());
    assert!(IndexEntry::from_value(&entry.to_value().unwrap()).unwrap() == entry);
    let plain = IndexEntry::of(&account(&[]), Vec::new())
        .to_value()
        .unwrap();
    let Value::Map(m) = &plain else { panic!() };
    assert!(m.iter().all(|(k, _)| *k != Value::Uint(13)));
    let with = |logins: Vec<Value>| {
        let mut v = plain.clone();
        let Value::Map(m) = &mut v else { panic!() };
        m.push((Value::Uint(13), Value::Array(logins)));
        IndexEntry::from_value(&v)
    };
    assert!(with(vec![mail().to_value(), phone().to_value()]).is_ok());
    assert!(with(vec![phone().to_value(), mail().to_value()]).is_err());
    assert!(with(vec![mail().to_value(), mail().to_value()]).is_err());
    assert!(with(Vec::new()).is_err());
    assert!(with(vec![Value::text("camille")]).is_err());
}

#[test]
fn a_login_is_never_in_a_debug_output() {
    assert_eq!(format!("{:?}", phone()), "Login");
}

proptest::proptest! {
    /// Whatever two devices add, remove or make the main login, the merge does not depend on
    /// the order, shows each value once and never the main one, and can still be edited.
    #[test]
    fn merged_logins_converge(
        left in login_edits(),
        right in login_edits(),
    ) {
        let base = account(&[Login::new("v0", None), Login::new("v1", Some("un"))]);
        let play = |edits: &[(u8, u8, bool)], device: u8| {
            let mut b = base.clone();
            for (i, (action, value, label)) in edits.iter().enumerate() {
                let l = 3 + i as u64;
                let value = format!("v{value}");
                let shown = b.logins();
                let edit = match action {
                    0 => login_edit(None, &[Login::new(&value, label.then_some("x"))], &[]),
                    1 => {
                        let gone: Vec<Login> =
                            shown.into_iter().filter(|s| s.value.as_str() == value).collect();
                        login_edit(None, &[], &gone)
                    }
                    _ => login_edit(Some(&value), &[], &[]),
                };
                let author = [device; 16];
                let r = apply_edit(
                    Some(&b), b.secret_id, b.secret_type, Vec::new(), edit,
                    Stamp { lamport: l, member: author, device: author },
                    |idx| Dot { member: author, device: author, seq: l, idx },
                    || [9; 16],
                );
                if let Ok(next) = r {
                    b = next;
                }
            }
            b
        };
        let (a, b) = (play(&left, 5), play(&right, 6));
        let m = merge(&[a.clone(), b.clone()]).unwrap();
        let n = merge(&[b, a]).unwrap();
        proptest::prop_assert!(m.logins() == n.logins());
        proptest::prop_assert!(roundtrip(&m).logins() == m.logins());
        let shown = m.logins();
        for (i, l) in shown.iter().enumerate() {
            proptest::prop_assert!(m.main_login() != Some(l.value.as_str()));
            proptest::prop_assert!(shown[..i].iter().all(|o| o.value != l.value));
        }
        // What is stored and not shown is only a repetition.
        for v in m.sets[&SetKind::Logins].visible() {
            let SetValue::Login(l) = v else { panic!() };
            proptest::prop_assert!(
                m.main_login() == Some(l.value.as_str())
                    || shown.iter().any(|s| s.value == l.value)
            );
        }
        let next = try_edit(&m, login_edit(Some("nouveau"), &[], &[]), 50).unwrap();
        proptest::prop_assert!(next.logins() == shown);
        proptest::prop_assert!(next.logins_are_distinct());
    }
}

fn login_edits() -> impl proptest::strategy::Strategy<Value = Vec<(u8, u8, bool)>> {
    proptest::collection::vec((0u8..3, 0u8..4, proptest::bool::ANY), 0..6)
}

/// A profile with these fields, besides its title.
fn profile(fields: &[(Field, &str)]) -> Result<SecretBody, EditError> {
    apply_edit(
        None,
        [7; 16],
        SecretType::Profile,
        Vec::new(),
        SecretEdit {
            set: [(Field::Title, "Personnel")]
                .iter()
                .chain(fields)
                .map(|(f, v)| (*f, FieldValue::text(v)))
                .collect(),
            ..SecretEdit::default()
        },
        stamp(1),
        dot(1),
        || [9; 16],
    )
}

/// § 8.6, ADR 0108: every detail reads back, and none enters the index.
#[test]
fn a_profile_reads_back_and_its_details_stay_out_of_the_index() {
    let details = [
        (Field::Honorific, "Mme"),
        (Field::GivenName, "Camille"),
        (Field::AdditionalName, "Andréa"),
        (Field::FamilyName, "Durand"),
        (Field::BirthDate, "2000-02-29"),
        (Field::Organization, "Atelier Durand"),
        (Field::Email, "camille@exemple.org"),
        (Field::Phone, "+33 6 12 34 56 78"),
        (Field::StreetAddress, "12 rue des Lilas\nBâtiment B"),
        (Field::PostalCode, "01000"),
        (Field::Locality, "Bourg-en-Bresse"),
        (Field::Region, "Ain"),
        (Field::Country, "FR"),
    ];
    assert_eq!(details.map(|(f, _)| f), Field::PROFILE);
    let b = profile(&details).unwrap();
    assert!(roundtrip(&b) == b);
    assert_eq!(b.min_format_version(), PROFILE_FORMAT_VERSION);
    for f in Field::PROFILE {
        assert!(is_sensitive(SecretType::Profile, f), "{f:?}");
        for t in SecretType::ALL {
            assert_eq!(field_spec(t, f).is_some(), t == SecretType::Profile);
        }
    }
    let entry = IndexEntry::of(&b, Vec::new());
    assert!(entry.username.is_none() && entry.hosts.is_empty());
}

/// § 8.6: what is refused on write is refused on read.
#[test]
fn a_profile_refuses_malformed_details() {
    let long = "a".repeat(257);
    for (f, v) in [
        (Field::GivenName, ""),
        (Field::GivenName, long.as_str()),
        (Field::GivenName, "Ca\nmille"),
        (Field::Phone, "06\u{7}"),
        (Field::StreetAddress, ""),
        (Field::StreetAddress, "12 rue des Lilas\n"),
        (Field::StreetAddress, "1\r\n2"),
        (Field::StreetAddress, "1\n2\n3\n4\n5"),
        (Field::BirthDate, "1900-02-29"),
        (Field::BirthDate, "2001-04-31"),
        (Field::BirthDate, "2001-13-01"),
        (Field::BirthDate, "2001-00-10"),
        (Field::BirthDate, "2001-01-00"),
        (Field::BirthDate, "0000-01-01"),
        (Field::BirthDate, "2001-1-1"),
        (Field::BirthDate, "+001-01-01"),
        (Field::BirthDate, "01/02/2001"),
        (Field::Country, "fr"),
        (Field::Country, "F"),
        (Field::Country, "FRA"),
        (Field::Country, "É"),
        // Fields of the other types.
        (Field::Username, "camille"),
        (Field::Password, "x"),
    ] {
        assert!(
            matches!(profile(&[(f, v)]), Err(EditError::NotAllowed)),
            "{f:?} {v:?}"
        );
        assert!(
            field_value_from_value(SecretType::Profile, f, &Value::text(v)).is_err(),
            "{f:?} {v:?}"
        );
    }
    // A country code of a later list is still read: only its form is checked.
    assert!(profile(&[(Field::Country, "ZZ")]).is_ok());
}

#[test]
fn the_list_of_countries_is_sorted_and_complete() {
    let all: Vec<&[u8]> = COUNTRIES.as_bytes().chunks(2).collect();
    assert_eq!(all.len(), 249);
    assert!(all.windows(2).all(|w| w[0] < w[1]));
    for c in ["FR", "BE", "CH", "DE", "ES", "IT", "GB", "US", "RE"] {
        assert!(is_known_country(c), "{c}");
    }
    for c in ["ZZ", "XK", "UK", "EU", "fr", "", "FRA"] {
        assert!(!is_known_country(c), "{c}");
    }
}
