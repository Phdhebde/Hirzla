//! The profile operations, in process: wire round trips and strict decoding, creation, card,
//! update, refusals; an index and a log that never contain what a profile holds.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use hirzla_vault::cbor::{self, Value};
use hirzla_vault::model::Id16;
use hirzla_vault::secret::{Field, SecretType};
use zeroize::Zeroizing;

use super::proto::{
    ProfileCard, ProfileFields, ProfileOp, ProfileReply, ProfileRequest, PROFILE_VERSION,
};
use crate::proto::{ErrorCode, ListEntry, Reply, Request};
use crate::service::Core;
use crate::test_support::{new_core, open_core, tempdir, z};

const DETAILS: [(Field, &str); 13] = [
    (Field::Honorific, "Mme"),
    (Field::GivenName, "Camille-9f1c"),
    (Field::AdditionalName, "Andrea-51d0"),
    (Field::FamilyName, "Durand-77ab"),
    (Field::BirthDate, "1988-02-29"),
    (Field::Organization, "Atelier-3e8d"),
    (Field::Email, "camille@profil-c04d.example"),
    (Field::Phone, "+33 6 12 34 56 78"),
    (Field::StreetAddress, "12 rue des Lilas-a2b6\nBâtiment B"),
    (Field::PostalCode, "01000"),
    (Field::Locality, "Bourg-6612"),
    (Field::Region, "Ain-0b71"),
    (Field::Country, "FR"),
];

fn fields(entries: &[(Field, &str)]) -> ProfileFields {
    let mut f = ProfileFields::default();
    for (k, v) in entries {
        assert!(f.set(*k, z(v)));
    }
    f
}

fn full() -> ProfileFields {
    let mut f = fields(&DETAILS);
    assert!(f.set(Field::Title, z("Personnel")));
    f
}

fn create(c: &mut Core, fields: ProfileFields) -> Result<(Id16, Id16), ErrorCode> {
    match c.handle_profile(ProfileRequest::Create {
        locker: None,
        fields,
        tags: vec![z("maison")],
    })? {
        ProfileReply::Created { locker, id } => Ok((locker, id)),
        other => panic!("unexpected {other:?}"),
    }
}

fn card(c: &mut Core, (locker, id): (Id16, Id16)) -> ProfileCard {
    match c
        .handle_profile(ProfileRequest::Read { locker, id })
        .unwrap()
    {
        ProfileReply::Card(card) => *card,
        other => panic!("unexpected {other:?}"),
    }
}

fn update(
    c: &mut Core,
    (locker, id): (Id16, Id16),
    set: ProfileFields,
    clear: Vec<Field>,
) -> Result<(), ErrorCode> {
    c.handle_profile(ProfileRequest::Update {
        locker,
        id,
        set,
        clear,
    })
    .map(drop)
}

fn list(c: &mut Core, query: Option<&str>) -> Vec<ListEntry> {
    match c.handle(Request::List {
        query: query.map(z),
        include_trash: true,
        logins: false,
    }) {
        Ok(Reply::List { entries, .. }) => entries,
        _ => panic!("unexpected reply"),
    }
}

#[test]
fn a_profile_is_stored_read_and_changed() {
    let dir = tempdir();
    let (mut c, _) = open_core(dir.path());
    let id = create(&mut c, full()).unwrap();
    let got = card(&mut c, id);
    assert!(!got.trashed && !got.has_notes);
    assert!(got.tags == [z("maison")]);
    for (k, v) in DETAILS {
        assert_eq!(got.fields.get(k).map(|t| t.as_str()), Some(v), "{k:?}");
    }

    let mut set = fields(&[(Field::Locality, "Lyon"), (Field::Notes, "une note")]);
    set.favorite = Some(true);
    update(&mut c, id, set, vec![Field::Region, Field::BirthDate]).unwrap();
    let got = card(&mut c, id);
    assert_eq!(got.fields.get(Field::Locality).unwrap().as_str(), "Lyon");
    assert!(got.fields.get(Field::Region).is_none());
    assert!(got.fields.get(Field::BirthDate).is_none());
    // The card says there are notes and never gives them.
    assert!(got.has_notes && got.fields.get(Field::Notes).is_none());
    assert_eq!(got.fields.favorite, Some(true));
}

/// ADR 0108 § 1: found by its title and its tags, never by what it holds.
#[test]
fn the_index_holds_the_title_only() {
    let dir = tempdir();
    let (mut c, _) = open_core(dir.path());
    create(&mut c, full()).unwrap();
    let found = list(&mut c, Some("personnel"));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].secret_type, SecretType::Profile as u64);
    for (k, v) in DETAILS {
        // Two letters are also in the title: nothing to learn from them.
        if v.len() > 3 {
            assert!(list(&mut c, Some(v)).is_empty(), "{k:?}");
        }
    }
}

#[test]
fn what_a_profile_does_not_accept_is_refused() {
    let dir = tempdir();
    let (mut c, _) = open_core(dir.path());
    let with = |k: Field, v: &str| {
        let mut f = full();
        assert!(f.set(k, z(v)));
        f
    };
    for (k, v) in [
        (Field::BirthDate, "1987-02-29"),
        (Field::Country, "ZZ"),
        (Field::Country, "fr"),
        (Field::GivenName, ""),
        (Field::FamilyName, "Du\nrand"),
        (Field::StreetAddress, "1\n2\n3\n4\n5"),
        (
            Field::Phone,
            "+33 6 12 34 56 78 et encore bien d'autres chiffres pour dépasser la limite",
        ),
    ] {
        assert_eq!(
            create(&mut c, with(k, v)),
            Err(ErrorCode::InvalidInput),
            "{k:?}"
        );
    }
    assert!(list(&mut c, None).is_empty());

    let id = create(&mut c, full()).unwrap();
    let set = fields(&[(Field::Country, "ZZ")]);
    assert_eq!(
        update(&mut c, id, set, Vec::new()),
        Err(ErrorCode::InvalidInput)
    );
    // A field of another type is not even a field of the map.
    assert!(!ProfileFields::default().set(Field::Password, z("x")));
    assert!(!ProfileFields::default().set(Field::Username, z("x")));
}

#[test]
fn another_secret_is_not_a_profile() {
    let dir = tempdir();
    let (mut c, _) = open_core(dir.path());
    let (locker, _) = create(&mut c, full()).unwrap();
    let note = c
        .create_in(
            locker,
            SecretType::Note,
            hirzla_vault::secret::SecretEdit {
                set: vec![(Field::Title, hirzla_vault::secret::FieldValue::text("Note"))],
                ..Default::default()
            },
        )
        .unwrap();
    for id in [note, [7; 16]] {
        assert!(matches!(
            c.handle_profile(ProfileRequest::Read { locker, id }),
            Err(ErrorCode::NotFound)
        ));
        let set = fields(&[(Field::Title, "Autre")]);
        assert_eq!(
            update(&mut c, (locker, id), set, Vec::new()),
            Err(ErrorCode::NotFound)
        );
    }
}

#[test]
fn a_locked_vault_gives_no_profile() {
    let dir = tempdir();
    let mut c = new_core(dir.path()).0;
    assert!(create(&mut c, full()).is_err());
}

fn round(r: &ProfileRequest) {
    let (id, back) = ProfileRequest::decode(&r.encode(9).unwrap()).unwrap();
    assert_eq!(id, 9);
    assert!(back == *r, "{r:?}");
}

#[test]
fn requests_and_replies_round_trip() {
    let mut set = fields(&[(Field::Email, "a@b.example")]);
    set.favorite = Some(false);
    round(&ProfileRequest::Create {
        locker: Some([1; 16]),
        fields: full(),
        tags: vec![z("a"), z("b")],
    });
    round(&ProfileRequest::Read {
        locker: [1; 16],
        id: [2; 16],
    });
    round(&ProfileRequest::Update {
        locker: [1; 16],
        id: [2; 16],
        set,
        clear: vec![Field::Phone, Field::Notes],
    });

    let card = ProfileCard {
        trashed: true,
        fields: full(),
        has_notes: true,
        tags: vec![z("a")],
    };
    for (op, reply) in [
        (ProfileOp::ProfileUpdate, Ok(ProfileReply::Done)),
        (
            ProfileOp::ProfileCreate,
            Ok(ProfileReply::Created {
                locker: [1; 16],
                id: [2; 16],
            }),
        ),
        (
            ProfileOp::ProfileRead,
            Ok(ProfileReply::Card(Box::new(card))),
        ),
        (ProfileOp::ProfileRead, Err(ErrorCode::NotFound)),
    ] {
        let frame = ProfileReply::encode(4, &reply).unwrap();
        assert!(ProfileReply::decode(op, &frame).unwrap() == (4, reply));
    }
}

fn raw(op: u64, version: u64, args: Vec<(u64, Value)>) -> Zeroizing<Vec<u8>> {
    cbor::encode(&Value::map(vec![
        (1, Value::Uint(version)),
        (2, Value::Uint(3)),
        (3, Value::Uint(op)),
        (4, Value::map(args)),
    ]))
    .unwrap()
}

fn refused(op: u64, args: Vec<(u64, Value)>) -> ErrorCode {
    ProfileRequest::decode(&raw(op, PROFILE_VERSION, args))
        .unwrap_err()
        .1
}

#[test]
fn malformed_requests_are_refused() {
    let id = || Value::bytes(&[1; 16]);
    let title = || Value::map(vec![(1, Value::text("t"))]);
    // No title; a field of another type; an unknown key; a value of another kind.
    assert_eq!(
        refused(220, vec![(2, Value::map(vec![(61, Value::text("a"))]))]),
        ErrorCode::InvalidInput
    );
    for f in [
        vec![(1, Value::text("t")), (11, Value::text("p"))],
        vec![(1, Value::text("t")), (99, Value::text("p"))],
        vec![(1, Value::text("t")), (61, Value::Uint(1))],
    ] {
        assert_eq!(refused(220, vec![(2, Value::map(f))]), ErrorCode::Malformed);
    }
    // Nothing to change; the title or an unknown field cleared; the same field set and cleared.
    assert_eq!(
        refused(222, vec![(1, id()), (2, id())]),
        ErrorCode::InvalidInput
    );
    for clear in [vec![1], vec![3], vec![11], vec![99], vec![61, 61]] {
        let list = Value::Array(clear.into_iter().map(Value::Uint).collect());
        assert_eq!(
            refused(222, vec![(1, id()), (2, id()), (4, list)]),
            ErrorCode::InvalidInput
        );
    }
    let both = vec![
        (1, id()),
        (2, id()),
        (3, Value::map(vec![(61, Value::text("a"))])),
        (4, Value::Array(vec![Value::Uint(61)])),
    ];
    assert_eq!(refused(222, both), ErrorCode::InvalidInput);
    // Another version, another operation of the range.
    let old = raw(220, 24, vec![(2, title())]);
    assert_eq!(
        ProfileRequest::decode(&old).unwrap_err().1,
        ErrorCode::UnsupportedVersion
    );
    assert_eq!(refused(229, Vec::new()), ErrorCode::UnknownOperation);
}

#[test]
fn neither_the_log_nor_debug_shows_a_profile() {
    let dir = tempdir();
    let (mut c, log) = open_core(dir.path());
    let id = create(&mut c, full()).unwrap();
    let read = card(&mut c, id);
    let request = ProfileRequest::Create {
        locker: None,
        fields: full(),
        tags: Vec::new(),
    };
    let shown = format!(
        "{request:?} {:?} {}",
        ProfileReply::Card(Box::new(read)),
        log.text()
    );
    assert!(shown.contains("profile_create"));
    for (k, v) in DETAILS {
        if v.len() > 3 {
            assert!(!shown.contains(v), "{k:?}");
        }
    }
    assert!(!shown.contains("Personnel"));
}
