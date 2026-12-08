#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::control::{ControlBody, OrgPolicy, KIND_ACCOUNT_PUT, KIND_ORG_POLICY};
use proptest::prelude::*;

fn rules_value(entries: Vec<(u64, Value)>) -> Value {
    Value::map(entries)
}

fn org_policy_value(rules: Value) -> Value {
    Value::map(vec![
        (1, Value::Uint(KIND_ORG_POLICY)),
        (2, Value::bytes(&[7; 16])),
        (3, Value::Array(vec![])),
        (4, rules),
    ])
}

fn decode(v: &Value) -> Result<ControlBody, AccessError> {
    let bytes = cbor::encode(v).map_err(AccessError::from)?;
    ControlBody::decode(&bytes)
}

#[test]
fn account_kind_codes() {
    for k in [
        AccountKind::Internal,
        AccountKind::Contractor,
        AccountKind::Machine,
    ] {
        assert_eq!(AccountKind::from_code(k.code()), Some(k));
    }
    for bad in [0, 4, 99, u64::MAX] {
        assert_eq!(AccountKind::from_code(bad), None);
    }
}

#[test]
fn full_rules_round_trip() {
    let rules = Rules {
        auto_lock_max_s: Some(300),
        lock_on_sleep: Some(true),
        lock_on_session_lock: Some(false),
        unlock_methods: Some(vec![1, 2, 6]),
        clipboard_clear_max_s: Some(30),
        approval: Some(1),
        approver_distinct: Some(true),
        grace_max_s: Some(300),
        cross_vault_copy: Some(false),
        export: Some(false),
        update_source: Some(UpdateSource::Imposed(
            "https://maj.exemple.fr/hirzla/".to_owned(),
        )),
        unknown: vec![],
    };
    let mut by_kind = BTreeMap::new();
    by_kind.insert(2, rules.clone());
    by_kind.insert(1, Rules::default());
    let org = OrgRules { by_kind };
    let back = OrgRules::from_value(&org.to_value()).unwrap();
    assert_eq!(back, org);
    assert!(org.is_readable());
    assert_eq!(rules.not_applied_keys(), vec![6, 7, 8]);
}

#[test]
fn out_of_range_or_mistyped_known_keys_are_malformed() {
    let bad: Vec<(u64, Value)> = vec![
        (1, Value::Uint(29)),
        (1, Value::Uint(86_401)),
        (2, Value::Uint(1)),
        (3, Value::Null),
        (4, Value::Array(vec![])),
        (4, Value::Array(vec![Value::Uint(2), Value::Uint(1)])),
        (4, Value::Array(vec![Value::Uint(1), Value::Uint(1)])),
        (4, Value::Array((1..=17).map(Value::Uint).collect())),
        (4, Value::Array(vec![Value::Bool(true)])),
        (5, Value::Uint(4)),
        (5, Value::Uint(601)),
        (6, Value::Uint(2)),
        (7, Value::Uint(0)),
        (8, Value::Uint(3_601)),
        (9, Value::Uint(1)),
        (10, Value::text("non")),
    ];
    for (k, v) in bad {
        let rules = rules_value(vec![(k, v)]);
        let whole = Value::map(vec![(2, rules)]);
        assert!(
            decode(&org_policy_value(whole)).is_err(),
            "key {k} should be refused"
        );
    }
    // A key of `Rules` or of `rules` that is not an unsigned integer.
    let text_key = Value::Map(vec![(Value::text("1"), Value::Bool(true))]);
    assert!(decode(&org_policy_value(Value::map(vec![(2, text_key.clone())]))).is_err());
    assert!(decode(&org_policy_value(text_key)).is_err());
}

#[test]
fn unknown_kinds_and_keys_leave_the_operation_valid_but_unreadable() {
    let rules = Value::map(vec![
        (
            2,
            rules_value(vec![(12, Value::text("futur")), (0, Value::Null)]),
        ),
        (7, rules_value(vec![(1, Value::Uint(60))])),
    ]);
    let v = org_policy_value(rules);
    let body = decode(&v).unwrap();
    let ControlBody::OrgPolicy(p) = &body else {
        panic!("not an OrgPolicy")
    };
    assert!(!p.rules.is_readable());
    // Re-encoding gives the same bytes: unknown entries are kept as received.
    assert_eq!(body.encode().unwrap(), cbor::encode(&v).unwrap().to_vec());
    // Unknown kind alone is unreadable too.
    let only_kind = OrgRules::from_value(&Value::map(vec![(4, rules_value(vec![]))])).unwrap();
    assert!(!only_kind.is_readable());
}

#[test]
fn unlock_methods_unknown_codes_are_valid_and_password_recovery_always_allowed() {
    let r = Rules::from_value(&rules_value(vec![(
        4,
        Value::Array(vec![Value::Uint(2), Value::Uint(99)]),
    )]))
    .unwrap();
    assert!(r.allows_method(1));
    assert!(r.allows_method(6));
    assert!(r.allows_method(2));
    assert!(!r.allows_method(4));
    assert!(Rules::default().allows_method(4));
}

#[test]
fn account_put_decoding() {
    let put = |kind: u64, not_after: Option<u64>| {
        let mut e = vec![
            (1, Value::Uint(KIND_ACCOUNT_PUT)),
            (2, Value::bytes(&[3; 16])),
            (3, Value::Uint(kind)),
        ];
        if let Some(t) = not_after {
            e.push((4, Value::Uint(t)));
        }
        Value::map(e)
    };
    assert!(decode(&put(1, None)).is_ok());
    assert!(
        decode(&put(1, Some(5))).is_err(),
        "internal with a deadline"
    );
    assert!(decode(&put(2, Some(5))).is_ok());
    assert!(decode(&put(3, None)).is_ok());
    // Unknown kinds are valid, deadline included (`sync-protocol.md` § 7.3).
    let ControlBody::AccountPut(a) = decode(&put(9, Some(5))).unwrap() else {
        panic!("not an AccountPut")
    };
    assert_eq!(a.kind(), None);
    assert!(decode(&put(0, None)).is_ok());
    // Unknown field, wrong member length, wrong types.
    let mut extra = put(2, None);
    if let Value::Map(m) = &mut extra {
        m.push((Value::Uint(5), Value::Uint(1)));
    }
    assert!(decode(&extra).is_err());
    let short = Value::map(vec![
        (1, Value::Uint(KIND_ACCOUNT_PUT)),
        (2, Value::bytes(&[3; 15])),
        (3, Value::Uint(1)),
    ]);
    assert!(decode(&short).is_err());
    let text_kind = Value::map(vec![
        (1, Value::Uint(KIND_ACCOUNT_PUT)),
        (2, Value::bytes(&[3; 16])),
        (3, Value::text("1")),
    ]);
    assert!(decode(&text_kind).is_err());
}

#[test]
fn org_policy_required_fields() {
    let ok = org_policy_value(Value::map(vec![]));
    assert!(decode(&ok).is_ok());
    for missing in [2u64, 3, 4] {
        let Value::Map(m) = &ok else { unreachable!() };
        let without = Value::Map(
            m.iter()
                .filter(|(k, _)| *k != Value::Uint(missing))
                .cloned()
                .collect(),
        );
        assert!(decode(&without).is_err(), "missing {missing}");
    }
}

#[test]
fn rules_hash_binds_the_rules() {
    let mut a = OrgRules::default();
    a.by_kind.insert(2, default_rules());
    let mut b = a.clone();
    b.by_kind.insert(2, Rules::default());
    assert_ne!(a.hash().unwrap(), b.hash().unwrap());
    let p = OrgPolicy {
        request_id: [1; 16],
        approvals: vec![],
        rules: a.clone(),
    };
    let back = ControlBody::decode(&ControlBody::OrgPolicy(p).encode().unwrap()).unwrap();
    let ControlBody::OrgPolicy(p) = back else {
        panic!("not an OrgPolicy")
    };
    assert_eq!(p.rules.hash().unwrap(), a.hash().unwrap());
}

fn arb_value() -> impl Strategy<Value = Value> {
    prop_oneof![
        any::<u64>().prop_map(Value::Uint),
        any::<bool>().prop_map(Value::Bool),
        proptest::collection::vec(any::<u8>(), 0..8).prop_map(Value::Bytes),
        Just(Value::Null),
    ]
}

fn arb_rules_value() -> impl Strategy<Value = Value> {
    proptest::collection::btree_map(0u64..14, arb_value(), 0..6)
        .prop_map(|m| Value::Map(m.into_iter().map(|(k, v)| (Value::Uint(k), v)).collect()))
}

proptest! {
    /// Any decodable `OrgPolicy` re-encodes to the same bytes, and decoding never panics.
    #[test]
    fn org_policy_decoding_is_canonical(
        rules in proptest::collection::btree_map(0u64..6, arb_rules_value(), 0..4)
    ) {
        let rules = Value::Map(rules.into_iter().map(|(k, v)| (Value::Uint(k), v)).collect());
        let v = org_policy_value(rules);
        let bytes = cbor::encode(&v).unwrap().to_vec();
        if let Ok(body) = ControlBody::decode(&bytes) {
            prop_assert_eq!(body.encode().unwrap(), bytes);
        }
    }

    /// Typed rules survive the round trip.
    #[test]
    fn typed_rules_round_trip(
        auto in proptest::option::of(30u64..=86_400),
        sleep in proptest::option::of(any::<bool>()),
        methods in proptest::option::of(proptest::collection::btree_set(0u64..20, 1..=16)),
        clip in proptest::option::of(5u64..=600),
        export in proptest::option::of(any::<bool>()),
        kind in 0u64..6,
    ) {
        let r = Rules {
            auto_lock_max_s: auto,
            lock_on_sleep: sleep,
            unlock_methods: methods.map(|s| s.into_iter().collect()),
            clipboard_clear_max_s: clip,
            export,
            ..Rules::default()
        };
        let mut org = OrgRules::default();
        org.by_kind.insert(kind, r);
        let body = ControlBody::OrgPolicy(OrgPolicy { request_id: [2; 16], approvals: vec![], rules: org.clone() });
        let back = ControlBody::decode(&body.encode().unwrap()).unwrap();
        prop_assert_eq!(back, body);
    }

    /// `AccountPut`: any kind decodes, a deadline is refused only for an internal account.
    #[test]
    fn account_put_property(kind in any::<u64>(), deadline in proptest::option::of(any::<u64>())) {
        let mut e = vec![
            (1, Value::Uint(KIND_ACCOUNT_PUT)),
            (2, Value::bytes(&[3; 16])),
            (3, Value::Uint(kind)),
        ];
        if let Some(t) = deadline {
            e.push((4, Value::Uint(t)));
        }
        let bytes = cbor::encode(&Value::map(e)).unwrap().to_vec();
        let r = ControlBody::decode(&bytes);
        prop_assert_eq!(r.is_ok(), !(kind == 1 && deadline.is_some()));
        if let Ok(body) = r {
            prop_assert_eq!(body.encode().unwrap(), bytes);
        }
    }
}

#[test]
fn update_source_rule_is_strict() {
    let decode_rule = |v: Value| Rules::from_value(&rules_value(vec![(RULE_UPDATE_SOURCE, v)]));
    assert_eq!(
        decode_rule(Value::text("")).unwrap().update_source,
        Some(UpdateSource::Forbidden)
    );
    assert_eq!(
        decode_rule(Value::text(
            "https://github.com/Phdhebde/Hirzla/releases/latest/download/"
        ))
        .unwrap()
        .update_source,
        Some(UpdateSource::Imposed(
            "https://github.com/Phdhebde/Hirzla/releases/latest/download/".to_owned()
        ))
    );
    for bad in [
        "http://exemple.fr/",
        "https://exemple.fr",
        "https:///",
        "https://exemple.fr/a b/",
        "https://exemple.fr/?x/",
        "https://exemple.fr/#/",
        "https://exemple.fr/\"/",
        "https://exemple.fr/é/",
        "ftp://exemple.fr/",
    ] {
        assert!(decode_rule(Value::text(bad)).is_err(), "{bad}");
    }
    let long = format!("https://exemple.fr/{}/", "a".repeat(MAX_UPDATE_SOURCE));
    assert!(decode_rule(Value::text(&long)).is_err());
    assert!(decode_rule(Value::Bool(false)).is_err());
    // Known key: the policy stays readable.
    let mut by_kind = BTreeMap::new();
    by_kind.insert(1, decode_rule(Value::text("")).unwrap());
    assert!(OrgRules { by_kind }.is_readable());
}
