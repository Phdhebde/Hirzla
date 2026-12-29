#![allow(clippy::unwrap_used, clippy::panic)]
use super::*;

fn round(r: &ServerRequest) -> ServerRequest {
    let f = r.encode(7).unwrap();
    assert!(is_server_request(&f));
    let (id, back) = ServerRequest::decode(&f).unwrap();
    assert_eq!(id, 7);
    back
}

/// Every operation reaches this family through the router, and no number belongs to
/// another family (ADR 0081: 130 to 132 were taken by general operations).
#[test]
fn every_operation_is_routed_here_and_only_here() {
    for op in ServerOp::ALL {
        let n = op as u64;
        let frame = cbor::encode(&Value::map(vec![
            (1, Value::Uint(SERVER_VERSION)),
            (2, Value::Uint(1)),
            (3, Value::Uint(n)),
        ]))
        .unwrap();
        assert!(is_server_request(&frame), "{n} not routed");
        assert!(
            crate::proto::Op::from_u64(n).is_none(),
            "{n} is a general operation"
        );
        for other in [
            crate::methods::proto::METHOD_OPS,
            crate::passkey::proto::PASSKEY_OPS,
            crate::selfmode::proto::SELF_OPS,
            crate::agent::proto::AGENT_OPS,
            crate::connections::proto::CONNECTION_OPS,
            crate::locker_export::proto::EXPORT_OPS,
            crate::folders::proto::FOLDER_OPS,
            crate::totp::proto::TOTP_OPS,
            crate::transfer::proto::TRANSFER_OPS,
            crate::profiles::proto::PROFILE_OPS,
            crate::ssh::proto::SSH_OPS,
        ] {
            assert!(!other.contains(&n), "{n} belongs to another family");
        }
    }
}

#[test]
fn enrolment_requests_round_trip() {
    for r in [
        ServerRequest::DeviceEnrolStart {
            link: "hirzla-invitation:x".into(),
        },
        ServerRequest::DeviceEnrolWait,
        ServerRequest::DeviceEnrolFinish {
            password: Zeroizing::new("mot de passe".into()),
            kdf: Some(crate::proto::KdfParams {
                m_kib: 65536,
                t: 3,
                p: 1,
            }),
            fingerprint: "ABCDEFGHIJKLMNOPQRST".into(),
        },
        ServerRequest::DeviceEnrolCancel,
        ServerRequest::DeviceEnrolFetch {
            code: "ABCDE FGHIJ".into(),
        },
        ServerRequest::DeviceEnrolApprove { device: [3; 16] },
        ServerRequest::DeviceEnrolComplete { device: [3; 16] },
        ServerRequest::ServerInvitation,
        ServerRequest::MemberDevices,
    ] {
        assert!(round(&r) == r, "{r:?}");
    }
}

#[test]
fn requests_round_trip() {
    let all = [
        ServerRequest::ServerStatus,
        ServerRequest::ServerIdentity,
        ServerRequest::ServerJoin {
            url: "hirzla://h:7443".into(),
            roots: b"pem".to_vec(),
            fingerprint: Some("ABCDEFGHIJKLMNOPQRST".into()),
        },
        ServerRequest::ServerConfirm {
            fingerprint: "ABCDEFGHIJKLMNOPQRS2".into(),
        },
        ServerRequest::ServerSync,
        ServerRequest::SharedLockerCreate {
            name: Zeroizing::new("Équipe".into()),
        },
        ServerRequest::RoleGrant {
            locker: [1; 16],
            member: [2; 16],
            role: Role::Editor,
            fingerprint: None,
        },
        ServerRequest::RoleRevoke {
            locker: [1; 16],
            member: [2; 16],
        },
        ServerRequest::LockerMembers { locker: [3; 16] },
        ServerRequest::DeviceRevoke { device: [4; 16] },
        ServerRequest::ServerJoinLink {
            link: "hirzla-invitation:AAAA".into(),
        },
        ServerRequest::QuorumPrepare {
            locker: [1; 16],
            action: QuorumAction::OwnerRemoval,
            target: Some([2; 16]),
            detail: None,
        },
        ServerRequest::QuorumInspect {
            offer: "hirzla-demande:x".into(),
        },
        ServerRequest::QuorumApprove {
            offer: "hirzla-demande:x".into(),
        },
        ServerRequest::QuorumCollect {
            token: "hirzla-accord:x".into(),
        },
        ServerRequest::QuorumApply { request: [5; 16] },
        ServerRequest::QuorumList { locker: None },
        ServerRequest::QuorumList {
            locker: Some([1; 16]),
        },
        ServerRequest::QuorumCancel { request: [5; 16] },
        ServerRequest::QuarantineList { locker: [1; 16] },
        ServerRequest::QuarantineDecide {
            locker: [1; 16],
            ops: vec![[1; 48], [2; 48]],
            accept: true,
        },
        ServerRequest::ProfileSet {
            name: "Marie Durand".into(),
        },
        ServerRequest::ProfileSet {
            name: String::new(),
        },
        ServerRequest::MemberSearch { text: "dur".into() },
        ServerRequest::QuorumSend { request: [8; 16] },
        ServerRequest::QuorumInbox,
        ServerRequest::QuorumRespond {
            locker: [1; 16],
            request: [8; 16],
            accept: true,
        },
        ServerRequest::MemberVerify {
            member: [2; 16],
            fingerprint: "ABCDEFGHIJKLMNOPQRST".into(),
        },
    ];
    for r in &all {
        assert_eq!(&round(r), r);
    }
}

#[test]
fn wrong_version_unknown_op_and_bad_args_are_refused() {
    let enc = |v: u64, op: u64, args: Option<Value>| {
        let mut e = vec![
            (1, Value::Uint(v)),
            (2, Value::Uint(3)),
            (3, Value::Uint(op)),
        ];
        if let Some(a) = args {
            e.push((4, a));
        }
        cbor::encode(&Value::map(e)).unwrap()
    };
    assert_eq!(
        ServerRequest::decode(&enc(1, 40, None)).unwrap_err(),
        (3, ServerCode::General(ErrorCode::UnsupportedVersion))
    );
    // 49 is `DeviceRevoke` (ADR 0059): without its arguments, malformed.
    assert_eq!(
        ServerRequest::decode(&enc(4, 49, None)).unwrap_err(),
        (3, ServerCode::General(ErrorCode::Malformed))
    );
    // Arguments on an operation without any.
    assert_eq!(
        ServerRequest::decode(&enc(4, 44, Some(Value::map(vec![])))).unwrap_err(),
        (3, ServerCode::General(ErrorCode::Malformed))
    );
    // Unknown role, bad fingerprint, empty name.
    let grant = Value::map(vec![
        (1, Value::bytes(&[1; 16])),
        (2, Value::bytes(&[2; 16])),
        (3, Value::Uint(9)),
    ]);
    assert_eq!(
        ServerRequest::decode(&enc(4, 46, Some(grant)))
            .unwrap_err()
            .1,
        ServerCode::General(ErrorCode::InvalidInput)
    );
    let confirm = Value::map(vec![(1, Value::text("ABC1"))]);
    assert_eq!(
        ServerRequest::decode(&enc(4, 43, Some(confirm)))
            .unwrap_err()
            .1,
        ServerCode::General(ErrorCode::InvalidInput)
    );
    let create = Value::map(vec![(1, Value::text(""))]);
    assert_eq!(
        ServerRequest::decode(&enc(4, 45, Some(create)))
            .unwrap_err()
            .1,
        ServerCode::General(ErrorCode::InvalidInput)
    );
    assert_eq!(
        ServerRequest::decode(&enc(4, 99, None)).unwrap_err(),
        (3, ServerCode::General(ErrorCode::UnknownOperation))
    );
    // A device revocation names exactly one device of 16 bytes (ADR 0059).
    for bad in [
        None,
        Some(Value::map(vec![(1, Value::bytes(&[1; 15]))])),
        Some(Value::map(vec![
            (1, Value::bytes(&[1; 16])),
            (2, Value::bytes(&[1; 16])),
        ])),
    ] {
        assert_eq!(
            ServerRequest::decode(&enc(4, 49, bad)).unwrap_err().1,
            ServerCode::General(ErrorCode::Malformed)
        );
    }
    // A link together with the separate fields; an empty or duplicated decision list; an
    // unknown action.
    let both = Value::map(vec![
        (1, Value::text("hirzla://h")),
        (4, Value::text("hirzla-invitation:x")),
    ]);
    assert_eq!(
        ServerRequest::decode(&enc(4, 42, Some(both)))
            .unwrap_err()
            .1,
        ServerCode::General(ErrorCode::Malformed)
    );
    for ops in [vec![], vec![Value::bytes(&[1; 48]), Value::bytes(&[1; 48])]] {
        let decide = Value::map(vec![
            (1, Value::bytes(&[1; 16])),
            (2, Value::Array(ops)),
            (3, Value::Bool(false)),
        ]);
        assert_eq!(
            ServerRequest::decode(&enc(4, 98, Some(decide)))
                .unwrap_err()
                .1,
            ServerCode::General(ErrorCode::InvalidInput)
        );
    }
    let prepare = Value::map(vec![(1, Value::bytes(&[1; 16])), (2, Value::Uint(4))]);
    assert_eq!(
        ServerRequest::decode(&enc(4, 90, Some(prepare)))
            .unwrap_err()
            .1,
        ServerCode::General(ErrorCode::InvalidInput)
    );
    // Display names (ADR 0069): an invalid name, a search text too short, a fingerprint
    // that is not one; 123 to 129 are reserved, not known.
    for name in ["Marie ", "Marie\u{202E}", "a\u{200B}b"] {
        let set = Value::map(vec![(1, Value::text(name))]);
        assert_eq!(
            ServerRequest::decode(&enc(4, 120, Some(set)))
                .unwrap_err()
                .1,
            ServerCode::General(ErrorCode::InvalidInput)
        );
    }
    let long = Value::map(vec![(1, Value::text(&"a".repeat(MAX_DISPLAY_NAME + 1)))]);
    assert_eq!(
        ServerRequest::decode(&enc(4, 120, Some(long)))
            .unwrap_err()
            .1,
        ServerCode::General(ErrorCode::Malformed)
    );
    let short = Value::map(vec![(1, Value::text("a"))]);
    assert_eq!(
        ServerRequest::decode(&enc(4, 121, Some(short)))
            .unwrap_err()
            .1,
        ServerCode::General(ErrorCode::InvalidInput)
    );
    let verify = Value::map(vec![(1, Value::bytes(&[1; 16])), (2, Value::text("ABC"))]);
    assert_eq!(
        ServerRequest::decode(&enc(4, 122, Some(verify)))
            .unwrap_err()
            .1,
        ServerCode::General(ErrorCode::InvalidInput)
    );
    assert_eq!(
        ServerRequest::decode(&enc(4, 126, None)).unwrap_err(),
        (3, ServerCode::General(ErrorCode::UnknownOperation))
    );
    // ADR 0070: a request to send, no argument for the inbox, a choice to answer.
    let malformed = ServerCode::General(ErrorCode::Malformed);
    assert_eq!(
        ServerRequest::decode(&enc(4, 123, None)).unwrap_err().1,
        malformed
    );
    let id = Value::map(vec![(1, Value::bytes(&[1; 16]))]);
    assert_eq!(
        ServerRequest::decode(&enc(4, 124, Some(id.clone())))
            .unwrap_err()
            .1,
        malformed
    );
    assert_eq!(
        ServerRequest::decode(&enc(4, 125, Some(id))).unwrap_err().1,
        malformed
    );
    assert!(is_server_request(&enc(4, 129, None)));
    // Not a server request.
    assert!(!is_server_request(&enc(1, 5, None)));
    assert!(is_server_request(&enc(4, 95, None)));
}

#[test]
fn fingerprints_are_normalised() {
    assert_eq!(
        normalise_fingerprint("abcd-efgh ijkl-mnop qrst").as_deref(),
        Some("ABCDEFGHIJKLMNOPQRST")
    );
    assert!(normalise_fingerprint("ABCDEFGHIJKLMNOPQRS1").is_none());
    assert!(normalise_fingerprint("ABCDEFGHIJKLMNOPQRS").is_none());
}

#[test]
fn replies_round_trip() {
    let replies = [
        (ServerOp::RoleRevoke, ServerReply::Done),
        (
            ServerOp::MemberDevices,
            ServerReply::Devices(vec![
                MemberDevice {
                    device: [1; 16],
                    this_device: true,
                    revoked: false,
                    logged_ms: Some(1_700_000_000_000),
                    issued_ms: Some(1_699_999_999_000),
                    enrol_code: Some("ABCDEFGHIJKLMNOPQRST".into()),
                    lockers: vec![[5; 16], [6; 16]],
                },
                MemberDevice {
                    device: [2; 16],
                    this_device: false,
                    revoked: true,
                    logged_ms: None,
                    issued_ms: None,
                    enrol_code: None,
                    lockers: vec![],
                },
            ]),
        ),
        (ServerOp::MemberDevices, ServerReply::Devices(vec![])),
        (
            ServerOp::DeviceRevoke,
            ServerReply::DeviceRevoked { lockers: 2 },
        ),
        (
            ServerOp::ServerStatus,
            ServerReply::Status {
                server: None,
                lockers: Vec::new(),
                last_sync_ms: None,
                keylog: None,
            },
        ),
        (
            ServerOp::ServerStatus,
            ServerReply::Status {
                last_sync_ms: Some(1_763_200_000_000),
                keylog: Some(KeyLogStatus {
                    suspect: Some(SuspectReason::SizeDecrease),
                    entries: 12,
                    alerts: vec![
                        KeyLogAlert {
                            kind: AlertKind::UnknownOwnDevice,
                            index: Some(7),
                            device: Some([9; 16]),
                            locker: None,
                        },
                        KeyLogAlert {
                            kind: AlertKind::ForeignMemberKey,
                            index: Some(2),
                            device: None,
                            locker: None,
                        },
                        KeyLogAlert {
                            kind: AlertKind::WithheldRemoval,
                            index: Some(4),
                            device: None,
                            locker: Some([1; 16]),
                        },
                        KeyLogAlert {
                            kind: AlertKind::WithheldInscription,
                            index: None,
                            device: Some([9; 16]),
                            locker: None,
                        },
                        KeyLogAlert {
                            kind: AlertKind::UninscribedRemoval,
                            index: None,
                            device: None,
                            locker: Some([1; 16]),
                        },
                    ],
                }),
                server: Some(("hirzla://h".into(), [4; 16], "A".repeat(20), false)),
                lockers: vec![LockerStatus {
                    id: [1; 16],
                    name: Some(Zeroizing::new("n".into())),
                    role: Some(Role::Reader),
                    cursor: 3,
                    unsent: 1,
                    pending: 0,
                    quarantined: 0,
                    access: true,
                    frozen: true,
                }],
            },
        ),
        (
            ServerOp::ServerSync,
            ServerReply::Synced(vec![SyncReport {
                locker: [1; 16],
                received: 2,
                sent: 1,
                refused: 0,
                access: false,
            }]),
        ),
        (
            ServerOp::LockerMembers,
            ServerReply::Members {
                me: [5; 16],
                members: vec![MemberInfo {
                    member: [5; 16],
                    role: Role::Owner,
                    devices: 1,
                    fingerprint: "B".repeat(20),
                    proven: true,
                    change_to: vec![Role::Manager, Role::Editor],
                    change_refusal: None,
                    remove_refusal: Some(Refusal::LastOwner),
                    name: Some("Marie Durand".into()),
                    verified: true,
                }],
                grantable: Vec::new(),
                grant_refusal: Some(Refusal::AccessLost),
                quorum: Some(2),
            },
        ),
        (
            ServerOp::QuorumPrepare,
            ServerReply::Request(QuorumState {
                request: [1; 16],
                locker: [2; 16],
                action: QuorumAction::OwnerRoleChange,
                target: Some([3; 16]),
                detail: Some(2),
                counted: vec![[4; 16], [5; 16]],
                required: 3,
                offer: "hirzla-demande:AAAA".into(),
                created_ms: 12,
                sent_ms: Some(13),
                declined: vec![[6; 16]],
                queued: 1,
            }),
        ),
        (ServerOp::QuorumList, ServerReply::Requests(Vec::new())),
        (ServerOp::QuorumRespond, ServerReply::Done),
        (
            ServerOp::QuorumRespond,
            ServerReply::Approved("hirzla-accord:AAAA".into()),
        ),
        (
            ServerOp::QuorumInbox,
            ServerReply::Inbox(vec![ReceivedRequest {
                request: [1; 16],
                locker: [2; 16],
                name: Some(Zeroizing::new("Équipe".into())),
                action: QuorumAction::OwnerRemoval,
                target: Some([3; 16]),
                target_fingerprint: Some("C".repeat(20)),
                target_name: Some("Paul".into()),
                target_verified: false,
                detail: None,
                issuer: [4; 16],
                issuer_fingerprint: Some("D".repeat(20)),
                issuer_name: None,
                issuer_verified: true,
                can_sign: true,
                required: 2,
                received_ms: 7,
                offer: "hirzla-demande:AAAA".into(),
            }]),
        ),
        (ServerOp::QuorumInbox, ServerReply::Inbox(Vec::new())),
        (
            ServerOp::QuorumInspect,
            ServerReply::Inspected {
                locker: [2; 16],
                name: Some(Zeroizing::new("Équipe".into())),
                action: QuorumAction::Policy,
                target: None,
                target_fingerprint: None,
                detail: Some(3),
                issuer: [4; 16],
                issuer_fingerprint: Some("C".repeat(20)),
                can_sign: true,
                target_name: None,
                issuer_name: Some("Zoé".into()),
            },
        ),
        (
            ServerOp::ServerIdentity,
            ServerReply::Identity {
                member_keys: vec![1, 2, 3],
                fingerprint: "D".repeat(20),
                device: [6; 16],
                control_code: "AB-CD".into(),
                name: Some("Marie Durand".into()),
            },
        ),
        (
            ServerOp::RoleGrant,
            ServerReply::Granted {
                fingerprint: "D".repeat(20),
                devices: 2,
                name: None,
            },
        ),
        (
            ServerOp::MemberSearch,
            ServerReply::Found {
                members: vec![FoundInfo {
                    member: [7; 16],
                    name: "Paul Renaud".into(),
                    fingerprint: "E".repeat(20),
                    verified: false,
                }],
                more: true,
            },
        ),
        (ServerOp::ProfileSet, ServerReply::Done),
        (ServerOp::MemberVerify, ServerReply::Done),
        (
            ServerOp::QuorumApprove,
            ServerReply::Approved("hirzla-accord:AAAA".into()),
        ),
        (ServerOp::QuorumApply, ServerReply::Done),
        (ServerOp::QuarantineDecide, ServerReply::Done),
        (
            ServerOp::QuarantineList,
            ServerReply::Quarantine {
                ops: vec![QuarantinedOp {
                    op_id: [7; 48],
                    member: [1; 16],
                    device: [2; 16],
                    cause: 1,
                    class: 1,
                    wall_ms: Some(5),
                    title: Some(Zeroizing::new("Routeur".into())),
                    secret: Some([3; 16]),
                    received_ms: 10,
                    due_ms: 20,
                }],
                can_decide: false,
            },
        ),
    ];
    for (op, r) in replies {
        let f = ServerReply::encode(9, &Ok(r.clone())).unwrap();
        assert_eq!(ServerReply::decode(op, &f).unwrap(), (9, Ok(r)));
    }
    // A joined status without its log, a suspect log without its reason, a device alert
    // without its device: refused.
    let status = |keylog: Option<Value>| {
        let mut b = vec![
            (1, Value::Bool(true)),
            (2, Value::text("hirzla://h:7443")),
            (3, Value::bytes(&[1; 16])),
            (4, Value::text(&"A".repeat(20))),
            (5, Value::Bool(true)),
            (6, Value::Array(Vec::new())),
        ];
        if let Some(k) = keylog {
            b.push((8, k));
        }
        cbor::encode(&Value::map(vec![
            (1, Value::Uint(SERVER_VERSION)),
            (2, Value::Uint(1)),
            (3, Value::Uint(0)),
            (4, Value::map(b)),
        ]))
        .unwrap()
    };
    assert!(ServerReply::decode(ServerOp::ServerStatus, &status(None)).is_err());
    let suspect_without_reason = Value::map(vec![
        (1, Value::Bool(true)),
        (2, Value::Uint(3)),
        (4, Value::Array(Vec::new())),
    ]);
    assert!(ServerReply::decode(
        ServerOp::ServerStatus,
        &status(Some(suspect_without_reason))
    )
    .is_err());
    let device_alert_without_device = Value::map(vec![
        (1, Value::Bool(false)),
        (2, Value::Uint(3)),
        (
            4,
            Value::Array(vec![Value::map(vec![
                (1, Value::Uint(2)),
                (2, Value::Uint(1)),
            ])]),
        ),
    ]);
    assert!(ServerReply::decode(
        ServerOp::ServerStatus,
        &status(Some(device_alert_without_device))
    )
    .is_err());
    let healthy = Value::map(vec![
        (1, Value::Bool(false)),
        (2, Value::Uint(3)),
        (4, Value::Array(Vec::new())),
    ]);
    assert!(ServerReply::decode(ServerOp::ServerStatus, &status(Some(healthy))).is_ok());
    for code in [
        ServerCode::ApprovalInvalid,
        ServerCode::QuorumNotMet(1, 3),
        ServerCode::LockerFrozen,
        ServerCode::InvitationInvalid,
        ServerCode::AlreadyRevoked,
    ] {
        let f = ServerReply::encode(2, &Err(code)).unwrap();
        assert_eq!(
            ServerReply::decode(ServerOp::QuorumApply, &f).unwrap(),
            (2, Err(code))
        );
    }
    let f = ServerReply::encode(2, &Err(ServerCode::ServerRefused(4))).unwrap();
    assert_eq!(
        ServerReply::decode(ServerOp::ServerSync, &f).unwrap(),
        (2, Err(ServerCode::ServerRefused(4)))
    );
}

#[test]
fn debug_never_shows_locker_names() {
    let locker = LockerStatus {
        id: [1; 16],
        name: Some(Zeroizing::new("secret-casier".to_owned())),
        role: None,
        cursor: 0,
        unsent: 0,
        pending: 0,
        quarantined: 0,
        access: true,
        frozen: false,
    };
    let d = format!("{locker:?}");
    assert!(!d.contains("secret"), "{d}");
}
