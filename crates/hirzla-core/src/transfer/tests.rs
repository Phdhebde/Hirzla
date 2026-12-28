//! The transfer operations, in process: wire round trips and strict decoding, moves between
//! lockers of the vault, links followed, refusals that write nothing, the preview; and a log
//! that never names a secret nor a locker. The shared lockers are in `tests/server_mode.rs`.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use hirzla_vault::cbor::{self, Value};
use hirzla_vault::model::Id16;
use hirzla_vault::secret::{
    Field, FieldValue, SecretBody, SecretEdit, SecretLink, SecretState, SecretType, SetKind,
    SetValue,
};

use super::proto::{
    ApprovedReader, Outcome, Reader, Target, TransferOp, TransferReply, TransferRequest,
    MAX_SECRETS, TRANSFER_VERSION,
};
use crate::folders::proto::{FolderReply, FolderRequest, WireFolder};
use crate::proto::ErrorCode;
use crate::server_mode::proto::ServerCode;
use crate::service::Core;
use crate::test_support::{new_core, open_core, tempdir, z};

fn general<T>(c: ErrorCode) -> Result<T, ServerCode> {
    Err(ServerCode::General(c))
}

fn locker(c: &mut Core, name: &str) -> Id16 {
    c.vault().unwrap().create_locker(name).unwrap()
}

fn create(c: &mut Core, l: Id16, t: SecretType, set: Vec<(Field, FieldValue)>) -> Id16 {
    let edit = SecretEdit {
        set,
        ..SecretEdit::default()
    };
    c.vault().unwrap().create_secret(l, t, edit).unwrap()
}

fn note(c: &mut Core, l: Id16, title: &str) -> Id16 {
    let set = vec![(Field::Title, FieldValue::text(title))];
    create(c, l, SecretType::Note, set)
}

fn body(c: &mut Core, l: Id16, id: Id16) -> SecretBody {
    c.vault().unwrap().read_secret(l, id).unwrap()
}

fn transfer(
    c: &mut Core,
    from: Id16,
    secrets: &[Id16],
    to: Id16,
    folder: Option<Id16>,
) -> Result<(Vec<(Id16, Outcome)>, u64), ServerCode> {
    match c.handle_transfer(TransferRequest::Transfer {
        from,
        secrets: secrets.to_vec(),
        to,
        folder,
        approved: Vec::new(),
    })? {
        TransferReply::Transferred {
            results,
            links_left,
        } => Ok((results, links_left)),
        other => panic!("unexpected {other:?}"),
    }
}

// -----------------------------------------------------------------------------------------
// Wire
// -----------------------------------------------------------------------------------------

#[test]
fn requests_and_replies_round_trip() {
    for r in [
        TransferRequest::Transfer {
            from: [1; 16],
            secrets: vec![[2; 16], [3; 16]],
            to: [4; 16],
            folder: Some([5; 16]),
            approved: vec![ApprovedReader {
                member: [6; 16],
                fingerprint: "ABCD-EFGH".into(),
            }],
        },
        TransferRequest::Transfer {
            from: [1; 16],
            secrets: vec![[2; 16]],
            to: [4; 16],
            folder: None,
            approved: Vec::new(),
        },
        TransferRequest::Preview {
            from: [1; 16],
            secrets: vec![[2; 16]],
        },
    ] {
        assert_eq!(
            TransferRequest::decode(&r.encode(7).unwrap()),
            Ok((7, r.clone()))
        );
    }
    let reader = |n: u8, name: Option<&str>| Reader {
        member: [n; 16],
        fingerprint: "ABCD-EFGH".into(),
        name: name.map(str::to_owned),
    };
    let replies: Vec<(TransferOp, Result<TransferReply, ServerCode>)> = vec![
        (
            TransferOp::SecretTransfer,
            Ok(TransferReply::Transferred {
                results: vec![
                    ([1; 16], Outcome::Moved { id: [2; 16] }),
                    (
                        [3; 16],
                        Outcome::Kept {
                            id: [4; 16],
                            code: Some(ServerCode::ServerRefused(12)),
                        },
                    ),
                    (
                        [5; 16],
                        Outcome::Kept {
                            id: [6; 16],
                            code: None,
                        },
                    ),
                    (
                        [7; 16],
                        Outcome::Refused(ServerCode::General(ErrorCode::Unsupported)),
                    ),
                ],
                links_left: 3,
            }),
        ),
        (
            TransferOp::TransferPreview,
            Ok(TransferReply::Preview {
                targets: vec![Target {
                    locker: [1; 16],
                    name: z("Équipe"),
                    personal: false,
                    shared: true,
                    folders: vec![WireFolder {
                        id: [2; 16],
                        name: z("Banque"),
                        parent: None,
                    }],
                    refusal: Some(ServerCode::Forbidden),
                    gains: vec![reader(3, Some("Léa")), reader(4, None)],
                    loses: vec![reader(5, None)],
                    stays: vec![[6; 16]],
                }],
                blocked: vec![([7; 16], ServerCode::General(ErrorCode::NotFound))],
            }),
        ),
        (TransferOp::SecretTransfer, Err(ServerCode::Forbidden)),
        (
            TransferOp::SecretTransfer,
            Err(ServerCode::ServerRefused(4)),
        ),
        (TransferOp::SecretTransfer, Err(ServerCode::DeviceRevoked)),
        (TransferOp::SecretTransfer, Err(ServerCode::ReadersChanged)),
        (
            TransferOp::TransferPreview,
            general(ErrorCode::UnsupportedVersion),
        ),
    ];
    for (op, r) in replies {
        let frame = TransferReply::encode(9, &r).unwrap();
        assert_eq!(TransferReply::decode(op, &frame), Ok((9, r)));
    }
}

#[test]
fn malformed_requests_are_refused() {
    let id = |n: u8| Value::bytes(&[n; 16]);
    let frame = |version: u64, op: u64, args: Option<Vec<(u64, Value)>>| {
        let mut e = vec![
            (1, Value::Uint(version)),
            (2, Value::Uint(1)),
            (3, Value::Uint(op)),
        ];
        if let Some(a) = args {
            e.push((4, Value::map(a)));
        }
        cbor::encode(&Value::map(e)).unwrap()
    };
    let refused = |f: &[u8]| TransferRequest::decode(f).unwrap_err().1;
    let many = |n: usize| {
        Value::Array(
            (0..n)
                .map(|i| Value::bytes(&(i as u128).to_be_bytes()))
                .collect(),
        )
    };
    let nobody = || Value::Array(Vec::new());
    let args = |ids: Value| Some(vec![(1, id(1)), (2, ids), (3, id(4)), (5, nobody())]);
    let unnamed = Value::Array(vec![Value::map(vec![(1, id(6))])]);
    let v = TRANSFER_VERSION;
    assert!(TransferRequest::decode(&frame(v, 210, args(many(MAX_SECRETS)))).is_ok());
    for bad in [
        args(many(MAX_SECRETS + 1)),
        args(many(0)),
        args(Value::Array(vec![id(2), id(3), id(2)])),
        args(id(2)),
        None,
        Some(vec![(1, id(1)), (2, many(1))]),
        // The approved readers are always said, each with its fingerprint.
        Some(vec![(1, id(1)), (2, many(1)), (3, id(4))]),
        Some(vec![(1, id(1)), (2, many(1)), (3, id(4)), (5, id(4))]),
        Some(vec![(1, id(1)), (2, many(1)), (3, id(4)), (5, unnamed)]),
        Some(vec![
            (1, id(1)),
            (2, many(1)),
            (3, id(4)),
            (5, nobody()),
            (6, id(4)),
        ]),
        Some(vec![
            (1, Value::bytes(&[1; 15])),
            (2, many(1)),
            (3, id(4)),
            (5, nobody()),
        ]),
    ] {
        assert_eq!(
            refused(&frame(v, 210, bad)),
            ServerCode::General(ErrorCode::Malformed)
        );
    }
    // The target has no place in a preview.
    assert_eq!(
        refused(&frame(v, 211, args(many(1)))),
        ServerCode::General(ErrorCode::Malformed)
    );
    assert_eq!(
        refused(&frame(22, 210, args(many(1)))),
        ServerCode::General(ErrorCode::UnsupportedVersion)
    );
    assert_eq!(
        refused(&frame(v, 212, args(many(1)))),
        ServerCode::General(ErrorCode::UnknownOperation)
    );
}

#[test]
fn incoherent_results_are_refused() {
    let id = Value::bytes(&[2; 16]);
    let reason = Value::map(vec![(1, Value::Uint(46))]);
    for result in [
        vec![(2, Value::Uint(0))],
        vec![(2, Value::Uint(0)), (3, id.clone()), (4, reason.clone())],
        vec![(2, Value::Uint(1)), (4, reason.clone())],
        vec![(2, Value::Uint(2))],
        vec![(2, Value::Uint(2)), (3, id.clone()), (4, reason)],
        vec![(2, Value::Uint(3)), (3, id.clone())],
    ] {
        let mut e = vec![(1, id.clone())];
        e.extend(result);
        let frame = cbor::encode(&Value::map(vec![
            (1, Value::Uint(TRANSFER_VERSION)),
            (2, Value::Uint(1)),
            (3, Value::Uint(0)),
            (
                4,
                Value::map(vec![
                    (1, Value::Array(vec![Value::map(e)])),
                    (2, Value::Uint(0)),
                ]),
            ),
        ]))
        .unwrap();
        assert_eq!(
            TransferReply::decode(TransferOp::SecretTransfer, &frame),
            Err(ErrorCode::Malformed)
        );
    }
}

// -----------------------------------------------------------------------------------------
// Between lockers of the vault
// -----------------------------------------------------------------------------------------

#[test]
fn secrets_move_between_lockers_of_the_vault() {
    let dir = tempdir();
    let (mut c, sink) = open_core(dir.path());
    let from = c.vault().unwrap().personal_locker();
    let to = locker(&mut c, "Client-Confidentiel-9d1f");
    let FolderReply::Created(folder) = c
        .handle_folder(FolderRequest::Create {
            locker: to,
            name: z("Accès"),
            parent: None,
        })
        .unwrap()
    else {
        panic!("folder expected")
    };
    let file = c
        .vault()
        .unwrap()
        .add_attachment(from, "plan.pdf", "application/pdf", b"contenu")
        .unwrap();
    let a = create(
        &mut c,
        from,
        SecretType::Password,
        vec![
            (Field::Title, FieldValue::text("Titre-Confidentiel-77aa")),
            (Field::Password, FieldValue::text("mot-de-passe")),
        ],
    );
    let edit = SecretEdit {
        add: vec![
            (SetKind::Tags, SetValue::text("client")),
            (SetKind::Attachments, SetValue::Attachment(file)),
        ],
        ..SecretEdit::default()
    };
    c.vault().unwrap().update_secret(from, a, edit).unwrap();
    let trashed = note(&mut c, from, "Jetée");
    c.vault().unwrap().trash_secret(from, trashed).unwrap();
    let b = note(&mut c, from, "Note");

    // One refusal stops none of the others, and the order is that of the request.
    let (results, left) =
        transfer(&mut c, from, &[a, trashed, [9; 16], b], to, Some(folder)).unwrap();
    assert_eq!(left, 0);
    let (Outcome::Moved { id: a2 }, Outcome::Moved { id: b2 }) = (results[0].1, results[3].1)
    else {
        panic!("two moves expected, got {results:?}")
    };
    assert_eq!(
        results,
        vec![
            (a, Outcome::Moved { id: a2 }),
            (
                trashed,
                Outcome::Refused(ServerCode::General(ErrorCode::InvalidInput))
            ),
            (
                [9; 16],
                Outcome::Refused(ServerCode::General(ErrorCode::NotFound))
            ),
            (b, Outcome::Moved { id: b2 }),
        ]
    );
    let moved = body(&mut c, to, a2);
    assert!(moved.fields[&Field::Password].value == FieldValue::text("mot-de-passe"));
    assert!(moved.sets[&SetKind::Tags]
        .visible()
        .any(|t| *t == SetValue::text("client")));
    assert_eq!(moved.folder(), Some(folder));
    let vault = c.vault().unwrap();
    assert_eq!(
        vault
            .read_attachment(to, moved.attachments()[0])
            .unwrap()
            .as_slice(),
        b"contenu"
    );
    assert_eq!(vault.list(to).unwrap().len(), 2);
    // The originals wait in the trash, and come back like any other.
    for id in [a, b] {
        assert!(body(&mut c, from, id).state.0 == SecretState::Trash);
    }
    c.vault().unwrap().restore_secret(from, a).unwrap();
    assert!(body(&mut c, from, a).state.0 == SecretState::Active);

    let log = sink.text();
    assert!(log
        .contains("event=transfer_request op=secret_transfer result=ok moved=2 kept=0 refused=2"));
    assert!(!log.contains("Confidentiel"));
}

#[test]
fn a_refused_request_writes_nothing() {
    let dir = tempdir();
    let (mut c, _sink) = new_core(dir.path());
    assert_eq!(
        transfer(&mut c, [1; 16], &[[2; 16]], [3; 16], None),
        general(ErrorCode::NoVault)
    );
    crate::test_support::init(&mut c);
    let from = c.vault().unwrap().personal_locker();
    let to = locker(&mut c, "Travail");
    let id = note(&mut c, from, "Note");
    let unknown = [8; 16];
    for (f, t, folder, code) in [
        (from, from, None, ErrorCode::InvalidInput),
        (from, to, Some(unknown), ErrorCode::InvalidInput),
        (from, unknown, None, ErrorCode::NotFound),
        (unknown, to, None, ErrorCode::NotFound),
    ] {
        assert_eq!(transfer(&mut c, f, &[id], t, folder), general(code));
    }
    assert!(c.vault().unwrap().list(to).unwrap().is_empty());
    assert!(body(&mut c, from, id).state.0 == SecretState::Active);
    assert_eq!(
        c.handle_transfer(TransferRequest::Preview {
            from: unknown,
            secrets: vec![id],
        }),
        general(ErrorCode::NotFound)
    );
    c.handle(crate::proto::Request::Lock).unwrap();
    assert_eq!(
        transfer(&mut c, from, &[id], to, None),
        general(ErrorCode::Locked)
    );
}

/// ADR 0103 § 3: the connections that name a moved secret follow it, one that moves with it
/// included; an outgoing link is copied as it is.
#[test]
fn connections_follow_a_moved_secret() {
    let dir = tempdir();
    let (mut c, _sink) = open_core(dir.path());
    let from = c.vault().unwrap().personal_locker();
    let to = locker(&mut c, "Travail");
    let link = |secret| {
        FieldValue::Link(SecretLink {
            locker: from,
            secret,
        })
    };
    let ssh = |c: &mut Core, l, title: &str, links: Vec<(Field, FieldValue)>| {
        let mut set = vec![
            (Field::Title, FieldValue::text(title)),
            (Field::Host, FieldValue::text("hote.exemple.test")),
        ];
        set.extend(links);
        create(c, l, SecretType::SshConnection, set)
    };
    let key = create(
        &mut c,
        from,
        SecretType::SshKey,
        vec![(Field::Title, FieldValue::text("Clé"))],
    );
    let bastion = ssh(
        &mut c,
        from,
        "Bastion",
        vec![(Field::SshKeyLink, link(key))],
    );
    let web = ssh(
        &mut c,
        from,
        "Web",
        vec![(Field::SshKeyLink, link(key)), (Field::Jump, link(bastion))],
    );
    let away = ssh(&mut c, to, "Ailleurs", vec![(Field::Jump, link(bastion))]);

    let (results, left) = transfer(&mut c, from, &[key, bastion], to, None).unwrap();
    let (Outcome::Moved { id: key2 }, Outcome::Moved { id: bastion2 }) =
        (results[0].1, results[1].1)
    else {
        panic!("two moves expected")
    };
    assert_eq!(left, 0);
    let target = |c: &mut Core, l, id, f| match body(c, l, id).fields[&f].value {
        FieldValue::Link(l) => (l.locker, l.secret),
        _ => panic!("a link expected"),
    };
    assert_eq!(target(&mut c, from, web, Field::SshKeyLink), (to, key2));
    assert_eq!(target(&mut c, from, web, Field::Jump), (to, bastion2));
    assert_eq!(target(&mut c, to, bastion2, Field::SshKeyLink), (to, key2));
    assert_eq!(target(&mut c, to, away, Field::Jump), (to, bastion2));
    // The original in the trash keeps what it said.
    assert_eq!(
        target(&mut c, from, bastion, Field::SshKeyLink),
        (from, key)
    );
}

#[test]
fn the_preview_lists_the_other_lockers_and_writes_nothing() {
    let dir = tempdir();
    let (mut c, sink) = open_core(dir.path());
    let personal = c.vault().unwrap().personal_locker();
    let work = locker(&mut c, "Travail-Confidentiel");
    let home = locker(&mut c, "association");
    let id = note(&mut c, work, "Note");
    let TransferReply::Preview { targets, blocked } = c
        .handle_transfer(TransferRequest::Preview {
            from: work,
            secrets: vec![id, [9; 16]],
        })
        .unwrap()
    else {
        panic!("preview expected")
    };
    assert_eq!(
        blocked,
        vec![([9; 16], ServerCode::General(ErrorCode::NotFound))]
    );
    assert_eq!(
        targets.iter().map(|t| t.locker).collect::<Vec<_>>(),
        vec![personal, home]
    );
    for t in &targets {
        assert!(!t.shared && t.refusal.is_none());
        assert!(t.gains.is_empty() && t.loses.is_empty() && t.stays.is_empty());
    }
    assert!(body(&mut c, work, id).state.0 == SecretState::Active);
    assert!(sink
        .text()
        .contains("event=transfer_request op=transfer_preview result=ok moved=0"));
    assert!(!sink.text().contains("Confidentiel"));
}
