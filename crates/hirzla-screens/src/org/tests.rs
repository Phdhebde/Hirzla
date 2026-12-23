//! The words, the form and the screen, against a core that answers from a script.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use hirzla_core::org::proto::{
    AccountInfo, AccountKind, Designation, Forced, OrgReply, OrgRequest, OrgRules, PolicyView,
    Rules, SettingValue, UpdateSource, RULE_AUTO_LOCK_MAX,
};
use hirzla_core::proto::ErrorCode;
use hirzla_core::server_mode::proto::{
    FoundInfo, LockerStatus, MemberInfo, QuorumAction, QuorumState, Refusal as RoleRefusal, Role,
    ServerCode, ServerReply, ServerRequest,
};
use hirzla_vault::model::Id16;
use zeroize::Zeroizing;

use super::form::{form, rules_from, Input, KindValues};
use super::screen::{self, Step};
use super::text;
use super::{Caller, Refusal};

const ME: Id16 = [1; 16];
const BOB: Id16 = [2; 16];
const CAROL: Id16 = [3; 16];
const DAVE: Id16 = [4; 16];
const POLICY: Id16 = [0xa0; 16];
const TEAM: Id16 = [0xb0; 16];
const SHOP: Id16 = [0xc0; 16];

#[derive(Debug, PartialEq, Eq)]
enum Failure {
    Org(Refusal),
    Code(ServerCode),
    Protocol,
}

impl From<Refusal> for Failure {
    fn from(r: Refusal) -> Self {
        Failure::Org(r)
    }
}

/// A core with a policy locker (Alice, me, and Bob own it), and two shared lockers.
struct Fake {
    joined: bool,
    pinned: bool,
    role: Role,
    rules: Option<OrgRules>,
    refuse: Option<ServerCode>,
    offline: bool,
    sent: Vec<OrgRequest>,
    asked: Vec<ServerRequest>,
}

fn fake() -> Fake {
    Fake {
        joined: true,
        pinned: true,
        role: Role::Owner,
        rules: None,
        refuse: None,
        offline: false,
        sent: Vec::new(),
        asked: Vec::new(),
    }
}

fn member(id: Id16, role: Role, refusal: Option<RoleRefusal>) -> MemberInfo {
    MemberInfo {
        member: id,
        role,
        devices: 1,
        fingerprint: format!("FP{}", id[0]),
        proven: true,
        change_to: Vec::new(),
        change_refusal: None,
        remove_refusal: refusal,
        name: (id == DAVE).then(|| "Dave".to_owned()),
        verified: false,
    }
}

fn locker(id: Id16, role: Role) -> LockerStatus {
    LockerStatus {
        id,
        name: None,
        role: Some(role),
        cursor: 0,
        unsent: 0,
        pending: 0,
        quarantined: 0,
        access: true,
        frozen: false,
    }
}

fn state(offer: &str, sent_ms: Option<u64>) -> QuorumState {
    QuorumState {
        request: [9; 16],
        locker: POLICY,
        action: QuorumAction::OrgPolicy,
        target: None,
        detail: None,
        counted: vec![ME],
        required: 2,
        offer: offer.to_owned(),
        created_ms: 1,
        sent_ms,
        declined: Vec::new(),
        queued: 0,
    }
}

impl Caller for Fake {
    type Error = Failure;

    fn org(&mut self, r: &OrgRequest) -> Result<Result<OrgReply, ServerCode>, Failure> {
        self.sent.push(r.clone());
        if !self.joined {
            return Ok(Err(ServerCode::General(ErrorCode::Unsupported)));
        }
        if let Some(c) = self.refuse {
            return Ok(Err(c));
        }
        Ok(Ok(match r {
            OrgRequest::OrgPolicyRead => OrgReply::Policy(PolicyView {
                designation: self.pinned.then(|| Designation {
                    locker: POLICY,
                    fingerprint: "ABCDEFGHIJKLMNOPQRST".to_owned(),
                    verified: false,
                }),
                account_kind: 2,
                not_after_ms: Some(5),
                rules: Rules {
                    auto_lock_max_s: Some(300),
                    export: Some(false),
                    approval: Some(1),
                    ..Rules::default()
                },
                forced: vec![Forced {
                    key: RULE_AUTO_LOCK_MAX,
                    local: SettingValue::Uint(900),
                    applied: SettingValue::Uint(300),
                }],
                received: true,
                not_applied: vec![6],
                alerts: vec![4, 77],
            }),
            OrgRequest::AccountKindList => OrgReply::Accounts(vec![
                AccountInfo {
                    member: ME,
                    account_kind: 1,
                    not_after_ms: None,
                    name: None,
                    reader: true,
                    expired: false,
                },
                AccountInfo {
                    member: CAROL,
                    account_kind: 2,
                    not_after_ms: Some(5),
                    name: Some(Zeroizing::new("Carol".to_owned())),
                    reader: true,
                    expired: true,
                },
            ]),
            OrgRequest::OrgRulesRead => OrgReply::Rules(self.rules.clone()),
            OrgRequest::OrgPolicyPropose { .. } => OrgReply::Request(state("", None)),
            OrgRequest::PolicyLockerCreate => OrgReply::Created(Designation {
                locker: POLICY,
                fingerprint: "ABCDEFGHIJKLMNOPQRST".to_owned(),
                verified: true,
            }),
            _ => OrgReply::Done,
        }))
    }

    fn server(&mut self, r: &ServerRequest) -> Result<ServerReply, Failure> {
        self.asked.push(r.clone());
        Ok(match r {
            ServerRequest::ServerStatus => ServerReply::Status {
                server: None,
                lockers: vec![
                    locker(POLICY, self.role),
                    locker(TEAM, Role::Owner),
                    locker(SHOP, Role::Reader),
                ],
                last_sync_ms: None,
                keylog: None,
            },
            ServerRequest::LockerMembers { locker } => ServerReply::Members {
                me: ME,
                members: if *locker == POLICY {
                    vec![
                        member(ME, Role::Owner, None),
                        member(BOB, Role::Owner, None),
                        member(CAROL, Role::Reader, None),
                    ]
                } else {
                    vec![
                        member(ME, Role::Owner, None),
                        member(
                            CAROL,
                            Role::Editor,
                            (*locker == SHOP).then_some(RoleRefusal::RoleTooLow),
                        ),
                        member(DAVE, Role::Reader, None),
                    ]
                },
                grantable: Vec::new(),
                grant_refusal: None,
                quorum: Some(2),
            },
            ServerRequest::QuorumList { .. } => ServerReply::Requests(vec![state("", Some(3))]),
            ServerRequest::QuorumInbox => ServerReply::Inbox(Vec::new()),
            ServerRequest::QuorumSend { .. } if self.offline => {
                return Err(Failure::Code(ServerCode::ServerUnreachable))
            }
            ServerRequest::QuorumSend { .. } => ServerReply::Request(state("", Some(3))),
            ServerRequest::MemberSearch { .. } => ServerReply::Found {
                members: vec![FoundInfo {
                    member: DAVE,
                    name: "Dave".to_owned(),
                    fingerprint: "FP4".to_owned(),
                    verified: false,
                }],
                more: false,
            },
            _ => ServerReply::Done,
        })
    }

    fn refused(code: ServerCode) -> Failure {
        Failure::Code(code)
    }

    fn protocol() -> Failure {
        Failure::Protocol
    }
}

fn values(kind: &str, v: &[(&str, &[&str])]) -> KindValues {
    KindValues {
        kind: kind.to_owned(),
        values: v
            .iter()
            .map(|(k, v)| ((*k).to_owned(), v.iter().map(|s| (*s).to_owned()).collect()))
            .collect(),
    }
}

/// What an interface that changes nothing sends back.
fn unchanged(policy: Option<&OrgRules>) -> Vec<KindValues> {
    form(policy)
        .into_iter()
        .map(|k| KindValues {
            kind: k.kind.to_owned(),
            values: k
                .fields
                .into_iter()
                .map(|f| (f.id.to_owned(), f.value))
                .collect(),
        })
        .collect()
}

fn policy() -> OrgRules {
    OrgRules {
        by_kind: BTreeMap::from([
            (
                1,
                Rules {
                    auto_lock_max_s: Some(1234),
                    cross_vault_copy: Some(true),
                    update_source: Some(UpdateSource::Imposed("https://maj.example/".to_owned())),
                    ..Rules::default()
                },
            ),
            (
                2,
                Rules {
                    auto_lock_max_s: Some(300),
                    lock_on_sleep: Some(true),
                    lock_on_session_lock: Some(true),
                    unlock_methods: Some(vec![1, 4, 6, 12]),
                    clipboard_clear_max_s: Some(20),
                    approval: Some(1),
                    approver_distinct: Some(true),
                    grace_max_s: Some(60),
                    cross_vault_copy: Some(false),
                    export: Some(false),
                    update_source: Some(UpdateSource::Forbidden),
                    ..Rules::default()
                },
            ),
        ]),
    }
}

#[test]
fn a_form_sent_back_unchanged_changes_nothing() {
    let p = policy();
    let out = rules_from(Some(&p), &unchanged(Some(&p))).unwrap();
    assert_eq!(out.by_kind[&1], p.by_kind[&1]);
    assert_eq!(out.by_kind[&2], p.by_kind[&2]);
    // A kind the policy did not name keeps what applied to it.
    assert_eq!(out.by_kind[&3], hirzla_access_default());
    // Neither does a form sent back empty, nor the one of a first policy.
    assert_eq!(rules_from(Some(&p), &[]).unwrap(), out);
    let first = rules_from(None, &unchanged(None)).unwrap();
    assert!(first
        .by_kind
        .values()
        .all(|r| *r == hirzla_access_default()));
}

fn hirzla_access_default() -> Rules {
    Rules {
        cross_vault_copy: Some(false),
        ..Rules::default()
    }
}

#[test]
fn the_form_writes_the_rules_chosen() {
    let sent = [values(
        "contractor",
        &[
            ("auto_lock", &["60"]),
            ("lock_on_sleep", &["1"]),
            ("lock_on_session", &[""]),
            ("clipboard", &[""]),
            ("unlock_limit", &["1"]),
            ("unlock_methods", &["8", "2"]),
            ("cross_vault_copy", &[""]),
            ("export", &["1"]),
            ("update_source", &["imposed"]),
            ("update_url", &[" https://maj.example/h/ "]),
        ],
    )];
    let r = rules_from(Some(&policy()), &sent).unwrap().by_kind[&2].clone();
    assert_eq!(
        r,
        Rules {
            auto_lock_max_s: Some(60),
            lock_on_sleep: Some(true),
            // The master password and the recovery kit come back in every list.
            unlock_methods: Some(vec![1, 2, 6, 8]),
            // Without a field in this version: kept.
            approval: Some(1),
            approver_distinct: Some(true),
            grace_max_s: Some(60),
            cross_vault_copy: Some(true),
            export: Some(false),
            update_source: Some(UpdateSource::Imposed("https://maj.example/h/".to_owned())),
            ..Rules::default()
        }
    );
}

#[test]
fn a_value_the_form_does_not_offer_is_refused() {
    for (field, v) in [
        ("auto_lock", vec!["29"]),
        ("auto_lock", vec!["5m"]),
        ("auto_lock", vec![]),
        ("clipboard", vec!["601"]),
        ("lock_on_sleep", vec!["2"]),
        ("export", vec!["1", "1"]),
        ("unlock_methods", vec!["tpm"]),
        ("update_source", vec!["open"]),
        ("approval", vec!["1"]),
    ] {
        assert_eq!(
            rules_from(None, &[values("internal", &[(field, &v)])]),
            Err(Refusal::PolicyValue),
            "{field}: {v:?}"
        );
    }
    let url = |u: &str| {
        rules_from(
            None,
            &[values(
                "internal",
                &[("update_source", &["imposed"]), ("update_url", &[u])],
            )],
        )
    };
    for bad in ["", "http://maj.example/", "https://maj.example"] {
        assert_eq!(url(bad), Err(Refusal::UpdateUrl), "{bad}");
    }
    assert!(url("https://maj.example/").is_ok());
    assert_eq!(
        rules_from(None, &[values("admin", &[])]),
        Err(Refusal::PolicyValue)
    );
}

#[test]
fn every_field_can_show_its_value() {
    for k in form(Some(&policy())) {
        for f in &k.fields {
            if f.input != Input::Text {
                for v in &f.value {
                    assert!(f.options.iter().any(|o| o.value == *v), "{} {v}", f.id);
                }
            }
            if let Some(w) = f.when {
                let other = k.fields.iter().find(|o| o.id == w.field).unwrap();
                assert!(other.options.iter().any(|o| o.value == w.value));
            }
            assert!(!f.label.is_empty());
        }
        assert_eq!(k.kept.is_some(), k.kind == "contractor");
    }
}

#[test]
fn a_whole_policy_is_told_kind_by_kind() {
    let lines = text::policy_lines(&policy());
    assert_eq!(
        lines.iter().map(|k| k.name.as_str()).collect::<Vec<_>>(),
        ["Interne", "Prestataire", "Machine"]
    );
    assert_eq!(lines[0].rules[0].value, "1234 s au plus");
    assert_eq!(lines[1].rules.len(), 11);
    assert_eq!(lines[1].rules[0].name, "Verrouillage automatique");
    assert_eq!(lines[1].rules[0].value, "5 min au plus");
    // No rule for machines: those in the absence of policy.
    assert_eq!(lines[2].rules.len(), 1);
    assert_eq!(text::offer_lines("hirzla-demande:AAAA"), None);
    // What a later version would add is never silent.
    let mut p = policy();
    p.by_kind.insert(9, Rules::default());
    p.by_kind
        .get_mut(&1)
        .unwrap()
        .unknown
        .push((40, hirzla_vault::cbor::Value::Uint(1)));
    let lines = text::policy_lines(&p);
    assert_eq!(lines.len(), 4);
    assert!(lines[0].rules.iter().any(|r| r.key == 40));
}

#[test]
fn durations_are_short() {
    let d: Vec<String> = [45, 60, 90, 300, 3600, 7200, 5400]
        .into_iter()
        .map(text::duration)
        .collect();
    assert_eq!(
        d,
        ["45 s", "1 min", "90 s", "5 min", "1 h", "2 h", "90 min"]
    );
}

#[test]
fn the_overview_says_what_applies() {
    let mut f = fake();
    let o = screen::overview(&mut f).unwrap().unwrap();
    assert_eq!(
        (o.kind, o.kind_name.as_str()),
        ("contractor", "Prestataire")
    );
    assert!(o.owner);
    assert_eq!(o.rules[0].local.as_deref(), Some("15 min"));
    assert_eq!(o.rules[1].local, None);
    assert_eq!(o.limits.forced, [RULE_AUTO_LOCK_MAX]);
    assert!(!o.limits.export);
    assert_eq!(o.alerts.len(), 2);
    assert!(o.not_applied.is_some());
    // A reader sees the same, without the management.
    f.role = Role::Reader;
    assert!(!screen::overview(&mut f).unwrap().unwrap().owner);
    f.pinned = false;
    let o = screen::overview(&mut f).unwrap().unwrap();
    assert!(o.locker.is_none() && !o.owner);
    // Self mode: no organisation at all. Any other refusal is one.
    f.joined = false;
    assert_eq!(screen::overview(&mut f), Ok(None));
    let mut f = fake();
    f.refuse = Some(ServerCode::General(ErrorCode::Locked));
    assert_eq!(
        screen::overview(&mut f),
        Err(Failure::Code(ServerCode::General(ErrorCode::Locked)))
    );
}

#[test]
fn an_owner_manages_the_accounts_and_the_policy() {
    let mut f = fake();
    let m = screen::management(&mut f).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(m.owners, 2);
    let ids: Vec<(u8, bool, bool, u64)> = m
        .accounts
        .iter()
        .map(|a| {
            (
                u8::from_str_radix(&a.member[..2], 16).unwrap(),
                a.published,
                a.expired,
                a.lockers,
            )
        })
        .collect();
    // Bob owns the policy locker without a kind, Dave is only met in the shared lockers.
    assert_eq!(
        ids,
        [
            (1, true, false, 0),
            (3, true, true, 2),
            (2, false, false, 0),
            (4, false, false, 0)
        ]
    );
    assert!(m.accounts[0].me);
    assert_eq!(m.accounts[3].fingerprint.as_deref(), Some("FP4"));
    assert_eq!(m.form.len(), 3);
    assert_eq!(m.proposals.len(), 1);
    assert!(m.proposals[0].sent);
    f.pinned = false;
    assert_eq!(
        screen::management(&mut f).err(),
        Some(Failure::Org(Refusal::NonePinned))
    );
}

#[test]
fn an_account_met_nowhere_is_found_by_name_or_identifier() {
    let mut f = fake();
    let found = screen::find(&mut f, " dave ").unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].fingerprint.as_deref(), Some("FP4"));
    // As any account without a kind: a contractor until an owner says otherwise.
    assert_eq!((found[0].kind, found[0].published), ("contractor", false));
    // An identifier is not looked up: the server knows accounts without a name too.
    let asked = f.asked.len();
    let typed = "05050505-05050505-05050505-05050505";
    assert_eq!(
        screen::find(&mut f, typed).unwrap()[0].member,
        "05".repeat(16)
    );
    assert_eq!(f.asked.len(), asked);
    assert_eq!(
        screen::find(&mut f, "d").err(),
        Some(Failure::Org(Refusal::Search))
    );
}

/// What the interfaces receive, kept in a file: the screenshots and the tests of the desktop,
/// Android and iOS interfaces read it. `HIRZLA_WRITE_FIXTURE=1` writes it again.
#[test]
fn the_fixture_of_the_interfaces_is_current() {
    let mut f = fake();
    f.rules = Some(policy());
    let fixture = serde_json::json!({
        "overview": screen::overview(&mut f).unwrap(),
        "management": screen::management(&mut f).unwrap(),
        "rules": text::policy_lines(&policy()),
    });
    let now = format!("{}\n", serde_json::to_string_pretty(&fixture).unwrap());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/organisation.json");
    if std::env::var_os("HIRZLA_WRITE_FIXTURE").is_some() {
        std::fs::write(path, &now).unwrap();
    }
    let kept = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    assert_eq!(kept, now);
}

#[test]
fn an_expired_account_leaves_the_shared_lockers_never_the_policy_one() {
    let mut f = fake();
    let r = screen::remove_expired(&mut f, CAROL).unwrap();
    assert_eq!((r.removed, r.left), (1, 1));
    let revoked: Vec<&ServerRequest> = f
        .asked
        .iter()
        .filter(|r| matches!(r, ServerRequest::RoleRevoke { .. }))
        .collect();
    assert_eq!(
        revoked,
        [&ServerRequest::RoleRevoke {
            locker: TEAM,
            member: CAROL
        }]
    );
    // Only an account whose deadline has passed.
    assert_eq!(
        screen::remove_expired(&mut f, ME),
        Err(Failure::Org(Refusal::AccountValue))
    );
}

#[test]
fn a_proposal_starts_from_the_policy_in_force() {
    let mut f = fake();
    f.rules = Some(policy());
    let sent = [values("internal", &[("export", &["1"])])];
    assert!(screen::propose(&mut f, &sent).unwrap().sent);
    let Some(OrgRequest::OrgPolicyPropose { rules }) = f.sent.last() else {
        panic!("a proposal expected");
    };
    assert_eq!(rules.by_kind[&2], policy().by_kind[&2]);
    assert_eq!(rules.by_kind[&1].export, Some(false));
    // Without the server, it stays here, to be sent later.
    f.offline = true;
    assert!(!screen::propose(&mut f, &sent).unwrap().sent);
    screen::proceed(&mut f, [9; 16], Step::Apply).unwrap();
    assert_eq!(
        f.asked.last(),
        Some(&ServerRequest::QuorumApply { request: [9; 16] })
    );
}

#[test]
fn refusals_have_their_own_words() {
    let general = ServerCode::General;
    let confirm = OrgRequest::PolicyLockerConfirm {
        fingerprint: String::new(),
    };
    let set = OrgRequest::AccountKindSet {
        member: ME,
        account_kind: AccountKind::Internal,
        not_after_ms: None,
    };
    for (request, code, expected) in [
        (
            OrgRequest::PolicyLockerCreate,
            ErrorCode::Unauthorized,
            Refusal::AlreadyPinned,
        ),
        (
            OrgRequest::AccountKindList,
            ErrorCode::Unauthorized,
            Refusal::OwnersOnly,
        ),
        (
            confirm.clone(),
            ErrorCode::InvalidInput,
            Refusal::FingerprintMismatch,
        ),
        (confirm, ErrorCode::NotFound, Refusal::NonePinned),
        (set.clone(), ErrorCode::InvalidInput, Refusal::AccountValue),
        (set.clone(), ErrorCode::Unsupported, Refusal::NoServer),
    ] {
        assert_eq!(Refusal::of(&request, general(code)), Some(expected));
    }
    assert_eq!(Refusal::of(&set, general(ErrorCode::Locked)), None);
    assert_eq!(Refusal::of(&set, ServerCode::ServerUnreachable), None);
    for r in Refusal::ALL {
        assert!(r.message().ends_with('.'), "{r:?}");
        assert!(r.code().starts_with("org_"));
    }
    let mut f = fake();
    assert_eq!(
        screen::confirm(&mut f, "trop court"),
        Err(Failure::Org(Refusal::FingerprintMismatch))
    );
    assert!(f.sent.is_empty());
    assert_eq!(
        screen::set_kind(&mut f, ME, "admin", None),
        Err(Failure::Org(Refusal::AccountValue))
    );
}
