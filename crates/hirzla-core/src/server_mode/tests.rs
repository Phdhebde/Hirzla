#![allow(clippy::unwrap_used, clippy::panic)]
use super::*;

/// Pending requests in the annex (`format.md` § 15.2, key 6): action 5 carries its rules
/// (key 11) from version 6 only, and no other action carries any.
#[test]
fn pending_requests_of_action_5_need_version_6_and_their_rules() {
    use hirzla_access::org_policy::{OrgRules, Rules};
    let rules = OrgRules {
        by_kind: [(
            2,
            Rules {
                export: Some(false),
                ..Rules::default()
            },
        )]
        .into(),
    };
    let request = |action, detail, rules| PendingRequest {
        locker: [1; 16],
        action,
        target: None,
        detail,
        approvals: Vec::new(),
        created_ms: 5,
        sent_ms: None,
        recipients: Vec::new(),
        declined: Vec::new(),
        rules,
    };
    let one = |r: PendingRequest| governance::encode_requests(&[([2; 16], r)].into());
    let corrupt = Some(general(ErrorCode::Corrupt));

    let ok = one(request(QuorumAction::OrgPolicy, None, Some(rules.clone())));
    let back = governance::decode_requests(&ok, 6).unwrap();
    assert_eq!(back[&[2; 16]].rules.as_ref(), Some(&rules));
    // Before version 6, action 5 does not exist.
    assert_eq!(governance::decode_requests(&ok, 5).err(), corrupt);
    // Action 5 without its rules, rules on another action: refused.
    let bare = one(request(QuorumAction::OrgPolicy, None, None));
    assert_eq!(governance::decode_requests(&bare, 6).err(), corrupt);
    let stray = one(request(QuorumAction::Policy, Some(3), Some(rules)));
    assert_eq!(governance::decode_requests(&stray, 6).err(), corrupt);
    // A request of another action keeps its form in version 6.
    let policy = one(request(QuorumAction::Policy, Some(3), None));
    assert!(governance::decode_requests(&policy, 6).unwrap()[&[2; 16]]
        .rules
        .is_none());
}

#[test]
fn addresses_are_parsed_strictly() {
    assert_eq!(
        parse_address("hirzla://Coffre.Example.org"),
        Some(Address {
            host: "coffre.example.org".into(),
            port: DEFAULT_PORT
        })
    );
    assert_eq!(
        parse_address("hirzla://127.0.0.1:9000"),
        Some(Address {
            host: "127.0.0.1".into(),
            port: 9000
        })
    );
    assert_eq!(
        parse_address("hirzla://[::1]:8443"),
        Some(Address {
            host: "::1".into(),
            port: 8443
        })
    );
    for bad in [
        "https://h",
        "hirzla://",
        "hirzla://h/x",
        "hirzla://u@h",
        "hirzla://h:0",
        "hirzla://h:70000",
        "hirzla://h:",
        "hirzla://[zz]:1",
        "hirzla://h_x",
        "hirzla://.h",
        "hirzla://h?x",
    ] {
        assert!(parse_address(bad).is_none(), "{bad}");
    }
}

#[test]
fn invitation_server_names_the_server_of_a_valid_link_only() {
    let link = |address: &str| {
        hirzla_sync::text::Invitation {
            address: address.into(),
            roots: b"PEM".to_vec(),
            fingerprint: "ABCDEFGHIJKLMNOPQR23".into(),
            policy_locker: None,
        }
        .encode()
        .unwrap()
    };
    let good = link("hirzla://Coffre.Example.org");
    assert_eq!(
        invitation_server(&good),
        Some(format!("coffre.example.org:{DEFAULT_PORT}"))
    );
    assert_eq!(
        invitation_server(&link("hirzla://[::1]:9000")).as_deref(),
        Some("[::1]:9000")
    );
    // An address the enrolment refuses, a damaged link, another object, nothing.
    assert_eq!(invitation_server(&link("https://coffre.example.org")), None);
    assert_eq!(invitation_server(&good[..good.len() - 1]), None);
    assert_eq!(
        invitation_server(&good.replace("invitation", "demande")),
        None
    );
    assert_eq!(invitation_server(""), None);
}

#[test]
fn fingerprint_is_twenty_base32_characters() {
    let f = fingerprint(b"key");
    assert_eq!(f.len(), proto::FINGERPRINT_LEN);
    assert!(proto::normalise_fingerprint(&f).is_some());
    assert_ne!(f, fingerprint(b"other key"));
    // Same bits as the RFC 4648 base32 of the hash, cut to 20 characters.
    let h = hirzla_crypto::util::sha384(b"key");
    let mut bits = String::new();
    for b in &h[..13] {
        bits.push_str(&format!("{b:08b}"));
    }
    let expected: String = (0..20)
        .map(|i| {
            let v = u8::from_str_radix(&bits[i * 5..i * 5 + 5], 2).unwrap();
            char::from(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"[usize::from(v)])
        })
        .collect();
    assert_eq!(f, expected);
}

#[test]
fn annex_is_next_to_the_vault() {
    assert_eq!(
        annex_path(Path::new("/d/coffre.hirzla")),
        PathBuf::from("/d/coffre.hirzla.serveur")
    );
}
