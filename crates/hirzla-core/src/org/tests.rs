//! Operations 200 to 206 (`docs/api-locale.md` § 27): round trips, the strict decoding and
//! its refusals, and how the rules bring the local settings down.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use hirzla_access::org_policy::{
    AccountKind, OrgRules, Rules, RULE_AUTO_LOCK_MAX, RULE_CLIPBOARD_CLEAR_MAX, RULE_LOCK_ON_SLEEP,
};
use hirzla_vault::cbor::{self, Value};
use hirzla_vault::model::Settings;
use zeroize::Zeroizing;

use super::proto::{
    is_org_request, AccountInfo, Designation, Forced, OrgOp, OrgReply, OrgRequest, PolicyView,
    SettingValue, ORG_RULES_VERSION, ORG_VERSION,
};
use super::service::{applied_keys, forced};
use crate::proto::ErrorCode;
use crate::server_mode::proto::{QuorumAction, QuorumState, ServerCode};

fn rules() -> OrgRules {
    OrgRules {
        by_kind: [
            (
                1,
                Rules {
                    auto_lock_max_s: Some(900),
                    ..Rules::default()
                },
            ),
            (
                2,
                Rules {
                    auto_lock_max_s: Some(300),
                    lock_on_sleep: Some(true),
                    unlock_methods: Some(vec![1, 6]),
                    clipboard_clear_max_s: Some(20),
                    export: Some(false),
                    ..Rules::default()
                },
            ),
        ]
        .into(),
    }
}

fn requests() -> Vec<OrgRequest> {
    vec![
        OrgRequest::OrgPolicyRead,
        OrgRequest::PolicyLockerCreate,
        OrgRequest::PolicyLockerConfirm {
            fingerprint: "ABCDE-FGHIJ-KLMNO-PQRST".to_owned(),
        },
        OrgRequest::AccountKindSet {
            member: [7; 16],
            account_kind: AccountKind::Contractor,
            not_after_ms: Some(1_800_000_000_000),
        },
        OrgRequest::AccountKindSet {
            member: [8; 16],
            account_kind: AccountKind::Internal,
            not_after_ms: None,
        },
        OrgRequest::AccountKindList,
        OrgRequest::OrgPolicyPropose { rules: rules() },
        OrgRequest::OrgRulesRead,
    ]
}

#[test]
fn every_request_round_trips_and_is_routed() {
    for (i, r) in requests().into_iter().enumerate() {
        let id = 40 + i as u64;
        let frame = r.encode(id).unwrap();
        assert!(is_org_request(&frame), "{:?}", r.op());
        assert_eq!(OrgRequest::decode(&frame), Ok((id, r)));
    }
    assert_eq!(OrgOp::ALL.len(), 7);
    for op in OrgOp::ALL {
        assert_eq!(OrgOp::from_u64(op as u64), Some(op));
        assert!((200..=206).contains(&(op as u64)));
    }
}

fn designation() -> Designation {
    Designation {
        locker: [3; 16],
        fingerprint: "ABCDEFGHIJKLMNOPQRST".to_owned(),
        verified: false,
    }
}

#[test]
fn every_reply_round_trips() {
    let view = PolicyView {
        designation: Some(designation()),
        account_kind: 2,
        not_after_ms: Some(1_800_000_000_000),
        rules: rules().by_kind[&2].clone(),
        forced: vec![
            Forced {
                key: RULE_AUTO_LOCK_MAX,
                local: SettingValue::Uint(900),
                applied: SettingValue::Uint(300),
            },
            Forced {
                key: RULE_LOCK_ON_SLEEP,
                local: SettingValue::Bool(false),
                applied: SettingValue::Bool(true),
            },
        ],
        received: true,
        not_applied: vec![6],
        alerts: vec![1, 4],
    };
    let accounts = vec![
        AccountInfo {
            member: [1; 16],
            account_kind: 1,
            not_after_ms: None,
            name: Some(Zeroizing::new("Alice".to_owned())),
            reader: true,
            expired: false,
        },
        AccountInfo {
            member: [2; 16],
            account_kind: 9,
            not_after_ms: Some(5),
            name: None,
            reader: false,
            expired: true,
        },
    ];
    let quorum = QuorumState {
        request: [4; 16],
        locker: [3; 16],
        action: QuorumAction::OrgPolicy,
        target: None,
        detail: None,
        counted: vec![[1; 16]],
        required: 2,
        offer: "hirzla-demande:AAAA".to_owned(),
        created_ms: 1_000,
        sent_ms: None,
        declined: Vec::new(),
        queued: 0,
    };
    let cases = [
        (OrgOp::OrgPolicyRead, OrgReply::Policy(view)),
        (OrgOp::PolicyLockerCreate, OrgReply::Created(designation())),
        (OrgOp::PolicyLockerConfirm, OrgReply::Done),
        (OrgOp::AccountKindSet, OrgReply::Done),
        (OrgOp::AccountKindList, OrgReply::Accounts(accounts)),
        (OrgOp::OrgPolicyPropose, OrgReply::Request(quorum)),
        (OrgOp::OrgRulesRead, OrgReply::Rules(None)),
        (OrgOp::OrgRulesRead, OrgReply::Rules(Some(rules()))),
    ];
    for (op, reply) in cases {
        let frame = OrgReply::encode(9, &Ok(reply.clone())).unwrap();
        assert_eq!(OrgReply::decode(op, &frame), Ok((9, Ok(reply))));
    }
}

#[test]
fn refusals_round_trip_with_their_detail() {
    let codes = [
        ServerCode::General(ErrorCode::Unauthorized),
        ServerCode::General(ErrorCode::InvalidInput),
        ServerCode::General(ErrorCode::Unsupported),
        ServerCode::Forbidden,
        ServerCode::NotJoined,
        ServerCode::QuorumNotMet(1, 2),
    ];
    for c in codes {
        let frame = OrgReply::encode(5, &Err(c)).unwrap();
        assert_eq!(
            OrgReply::decode(OrgOp::OrgPolicyPropose, &frame),
            Ok((5, Err(c)))
        );
    }
}

fn frame(version: u64, op: u64, args: Option<Value>) -> Vec<u8> {
    let mut e = vec![
        (1, Value::Uint(version)),
        (2, Value::Uint(3)),
        (3, Value::Uint(op)),
    ];
    if let Some(a) = args {
        e.push((4, a));
    }
    cbor::encode(&Value::map(e)).unwrap().to_vec()
}

fn refused(f: &[u8]) -> ServerCode {
    OrgRequest::decode(f).unwrap_err().1
}

#[test]
fn strict_decoding_refuses_each_case() {
    let malformed = ServerCode::General(ErrorCode::Malformed);
    let invalid = ServerCode::General(ErrorCode::InvalidInput);
    let set = |kind: u64, deadline: Option<u64>| {
        let mut e = vec![(1, Value::bytes(&[7; 16])), (2, Value::Uint(kind))];
        if let Some(d) = deadline {
            e.push((3, Value::Uint(d)));
        }
        Value::map(e)
    };
    // Another version, an unknown operation.
    assert_eq!(
        refused(&frame(17, 200, None)),
        ServerCode::General(ErrorCode::UnsupportedVersion)
    );
    assert!(!is_org_request(&frame(ORG_VERSION, 207, None)));
    // Each operation in its own version only.
    for (version, op) in [
        (ORG_VERSION, 206),
        (ORG_VERSION, 207),
        (ORG_RULES_VERSION, 200),
        (ORG_RULES_VERSION, 205),
    ] {
        assert_eq!(
            refused(&frame(version, op, None)),
            ServerCode::General(ErrorCode::UnknownOperation)
        );
    }
    assert_eq!(
        refused(&frame(ORG_RULES_VERSION, 206, Some(Value::map(vec![])))),
        malformed
    );
    // Arguments where none are expected, none where some are.
    for op in [200, 201, 204] {
        assert_eq!(
            refused(&frame(ORG_VERSION, op, Some(Value::map(vec![])))),
            malformed
        );
    }
    for op in [202, 203, 205] {
        assert_eq!(refused(&frame(ORG_VERSION, op, None)), malformed);
    }
    // An internal account has no deadline; a kind this core does not know is not set.
    assert_eq!(
        refused(&frame(ORG_VERSION, 203, Some(set(1, Some(5))))),
        invalid
    );
    assert_eq!(
        refused(&frame(ORG_VERSION, 203, Some(set(4, None)))),
        invalid
    );
    assert_eq!(
        refused(&frame(ORG_VERSION, 203, Some(set(0, None)))),
        invalid
    );
    assert!(OrgRequest::decode(&frame(ORG_VERSION, 203, Some(set(3, Some(5))))).is_ok());
    // An unknown key in the arguments.
    assert_eq!(
        refused(&frame(
            ORG_VERSION,
            202,
            Some(Value::map(vec![
                (1, Value::Text("ABCDE".into())),
                (2, Value::Uint(1))
            ]))
        )),
        malformed
    );
    // Rules this core could not read itself: an unknown key at any level.
    let mut unreadable = rules();
    unreadable
        .by_kind
        .get_mut(&2)
        .unwrap()
        .unknown
        .push((40, Value::Uint(1)));
    assert!(!unreadable.is_readable());
    assert_eq!(
        refused(&frame(
            ORG_VERSION,
            205,
            Some(Value::map(vec![(1, unreadable.to_value())]))
        )),
        invalid
    );
    // Not rules at all.
    assert_eq!(
        refused(&frame(
            ORG_VERSION,
            205,
            Some(Value::map(vec![(1, Value::Uint(1))]))
        )),
        invalid
    );
}

#[test]
fn applied_keys_count_only_constraints() {
    assert_eq!(applied_keys(&Rules::default()), 0);
    let r = Rules {
        lock_on_sleep: Some(false),
        cross_vault_copy: Some(true),
        export: Some(true),
        approval: Some(1),
        ..Rules::default()
    };
    // A switch left open constrains nothing; keys 6 to 8 are not applied in lot A.
    assert_eq!(applied_keys(&r), 0);
    let r = &rules().by_kind[&2];
    assert_eq!(
        applied_keys(r),
        (1 << 1) | (1 << 2) | (1 << 4) | (1 << 5) | (1 << 10)
    );
}

#[test]
fn forced_lists_only_the_settings_brought_down() {
    let r = &rules().by_kind[&2];
    let local = Settings {
        auto_lock_s: 600,
        clipboard_clear_s: 10,
        lock_on_sleep: false,
        lock_on_session_lock: false,
    };
    assert_eq!(
        forced(&local, r),
        vec![
            Forced {
                key: RULE_AUTO_LOCK_MAX,
                local: SettingValue::Uint(600),
                applied: SettingValue::Uint(300),
            },
            Forced {
                key: RULE_LOCK_ON_SLEEP,
                local: SettingValue::Bool(false),
                applied: SettingValue::Bool(true),
            },
        ]
    );
    // Stricter locally: nothing forced. `0` is the default delay (300 s), judged as such.
    let strict = Settings {
        auto_lock_s: 60,
        lock_on_sleep: true,
        ..local
    };
    assert!(forced(&strict, r).is_empty());
    let default = Settings {
        auto_lock_s: 0,
        clipboard_clear_s: 45,
        ..strict
    };
    assert_eq!(
        forced(&default, r),
        vec![Forced {
            key: RULE_CLIPBOARD_CLEAR_MAX,
            local: SettingValue::Uint(45),
            applied: SettingValue::Uint(20),
        }]
    );
    let tighter = Rules {
        auto_lock_max_s: Some(120),
        ..r.clone()
    };
    assert_eq!(
        forced(&default, &tighter)[0],
        Forced {
            key: RULE_AUTO_LOCK_MAX,
            local: SettingValue::Uint(0),
            applied: SettingValue::Uint(120),
        }
    );
}
