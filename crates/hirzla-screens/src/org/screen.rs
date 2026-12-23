//! The « Organisation » screen (`docs/api-locale.md` § 27.5): what each interface shows, read
//! from the core, and what it sends. Members are public identifiers, fingerprints and
//! verified display names; names stay out of `Debug`.

use std::collections::BTreeMap;

use hirzla_core::org::proto::{
    AccountKind, Designation, OrgReply, OrgRequest, OrgRules, PolicyView,
};
use hirzla_core::proto::ErrorCode;
use hirzla_core::registry::{id_hex, parse_id_hex};
use hirzla_core::server_mode::proto::{
    normalise_fingerprint, LockerStatus, MemberInfo, QuorumAction, QuorumState, ReceivedRequest,
    Role, ServerCode, ServerReply, ServerRequest, MAX_DISPLAY_NAME, MIN_SEARCH,
};
use hirzla_vault::model::Id16;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use super::form::{form, kind_arg, kind_tag, rules_from, KindForm, KindValues};
use super::text::{self, capital, kind_name, KindLines, RuleLine};
use super::{Caller, Refusal};

/// The policy locker.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PolicyLocker {
    /// Identifier, hexadecimal.
    pub id: String,
    /// Its fingerprint, 20 characters.
    pub fingerprint: String,
    /// Whether the user compared it out of band.
    pub verified: bool,
}

impl From<Designation> for PolicyLocker {
    fn from(d: Designation) -> Self {
        PolicyLocker {
            id: id_hex(&d.locker),
            fingerprint: d.fingerprint,
            verified: d.verified,
        }
    }
}

/// What the organisation imposes on the settings of this vault.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Limits {
    /// Longest automatic lock delay, seconds.
    pub auto_lock_max_s: Option<u64>,
    /// Longest clipboard delay, seconds.
    pub clipboard_clear_max_s: Option<u64>,
    /// The vault locks when the device sleeps.
    pub lock_on_sleep: bool,
    /// The vault locks with the session.
    pub lock_on_session_lock: bool,
    /// Whether a locker may be exported.
    pub export: bool,
    /// Unlock methods allowed, besides the master password and the recovery kit; `None`: all.
    pub methods: Option<Vec<u64>>,
    /// Keys of `Rules` whose local setting is brought down: shown greyed (§ 27.1).
    pub forced: Vec<u64>,
}

/// A rule applied here, with the local setting it replaces.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AppliedRule {
    /// The rule.
    #[serde(flatten)]
    pub line: RuleLine,
    /// The local setting kept, when the rule brings it down.
    pub local: Option<String>,
}

/// The first part of the screen: this account and what applies to it.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Overview {
    /// Stable name of the account kind.
    pub kind: &'static str,
    /// Its name.
    pub kind_name: String,
    /// Deadline of the account, milliseconds since 1970.
    pub not_after_ms: Option<u64>,
    /// The policy locker, once known.
    pub locker: Option<PolicyLocker>,
    /// Whether a policy was received.
    pub received: bool,
    /// The rules applied.
    pub rules: Vec<AppliedRule>,
    /// Rules received that this version does not apply yet, in a sentence.
    pub not_applied: Option<String>,
    /// Alerts, in sentences.
    pub alerts: Vec<String>,
    /// What it changes in the settings.
    pub limits: Limits,
    /// Whether the current member owns the policy locker: the second part is for them.
    pub owner: bool,
}

/// An account of the organisation, or a member whose kind was never published.
#[derive(Clone, Serialize)]
pub struct Account {
    /// Identifier, hexadecimal.
    pub member: String,
    /// Verified display name.
    pub name: Option<Zeroizing<String>>,
    /// Fingerprint of the member key, when known here.
    pub fingerprint: Option<String>,
    /// Whether it is the current member.
    pub me: bool,
    /// Stable name of the kind: `contractor` until one is published.
    pub kind: &'static str,
    /// Its name.
    pub kind_name: String,
    /// Deadline.
    pub not_after_ms: Option<u64>,
    /// Whether its kind was published, and it receives the policy.
    pub published: bool,
    /// Whether its deadline has passed.
    pub expired: bool,
    /// Shared lockers where an expired account still holds a role.
    pub lockers: u64,
}

/// A policy waiting for the approvals of the other owners, prepared here.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Proposal {
    /// Identifier, hexadecimal.
    pub request: String,
    /// Approvals counted, the initiator's included.
    pub counted: u64,
    /// Approvals needed.
    pub required: u64,
    /// Owners who declined.
    pub declined: u64,
    /// Whether it left for the server.
    pub sent: bool,
    /// What it proposes.
    pub rules: Vec<KindLines>,
}

/// A policy proposed by another owner, to approve or decline.
#[derive(Clone, Serialize)]
pub struct Received {
    /// Identifier, hexadecimal.
    pub request: String,
    /// Policy locker, hexadecimal.
    pub locker: String,
    /// Who proposes: verified display name.
    pub issuer_name: Option<String>,
    /// Identifier, hexadecimal.
    pub issuer: String,
    /// Fingerprint of its member key.
    pub issuer_fingerprint: Option<String>,
    /// Whether the user compared that fingerprint out of band.
    pub issuer_verified: bool,
    /// Whether the current member may sign.
    pub can_sign: bool,
    /// What it proposes.
    pub rules: Vec<KindLines>,
}

/// The second part of the screen, for an owner of the policy locker.
#[derive(Clone, Serialize)]
pub struct Management {
    /// The accounts, those without a published kind last.
    pub accounts: Vec<Account>,
    /// Owners of the policy locker: a policy takes the approval of two.
    pub owners: u64,
    /// The policy in force, to change.
    pub form: Vec<KindForm>,
    /// Policies proposed from this device.
    pub proposals: Vec<Proposal>,
    /// Policies proposed by the other owners.
    pub received: Vec<Received>,
}

/// What the removal of an expired account did.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct Removal {
    /// Lockers it was removed from.
    pub removed: u64,
    /// Lockers where it stays: the role of the current member does not allow the removal, or
    /// the approval of other owners is needed.
    pub left: u64,
}

fn org<C: Caller>(c: &mut C, r: &OrgRequest) -> Result<OrgReply, C::Error> {
    c.org(r)?.map_err(|code| match Refusal::of(r, code) {
        Some(refusal) => refusal.into(),
        None => C::refused(code),
    })
}

fn view<C: Caller>(c: &mut C) -> Result<PolicyView, C::Error> {
    match org(c, &OrgRequest::OrgPolicyRead)? {
        OrgReply::Policy(v) => Ok(v),
        _ => Err(C::protocol()),
    }
}

fn lockers<C: Caller>(c: &mut C) -> Result<Vec<LockerStatus>, C::Error> {
    match c.server(&ServerRequest::ServerStatus)? {
        ServerReply::Status { lockers, .. } => Ok(lockers),
        _ => Err(C::protocol()),
    }
}

/// The members of a locker, with the current one.
fn members<C: Caller>(c: &mut C, locker: Id16) -> Result<(Id16, Vec<MemberInfo>), C::Error> {
    match c.server(&ServerRequest::LockerMembers { locker })? {
        ServerReply::Members { me, members, .. } => Ok((me, members)),
        _ => Err(C::protocol()),
    }
}

fn rules_in_force<C: Caller>(c: &mut C) -> Result<Option<OrgRules>, C::Error> {
    match org(c, &OrgRequest::OrgRulesRead)? {
        OrgReply::Rules(r) => Ok(r),
        _ => Err(C::protocol()),
    }
}

fn limits(v: &PolicyView) -> Limits {
    Limits {
        auto_lock_max_s: v.rules.auto_lock_max_s,
        clipboard_clear_max_s: v.rules.clipboard_clear_max_s,
        lock_on_sleep: v.rules.lock_on_sleep == Some(true),
        lock_on_session_lock: v.rules.lock_on_session_lock == Some(true),
        export: v.rules.export != Some(false),
        methods: v.rules.unlock_methods.clone(),
        forced: v.forced.iter().map(|f| f.key).collect(),
    }
}

fn applied(v: &PolicyView) -> Vec<AppliedRule> {
    text::lines(&v.rules)
        .into_iter()
        .map(|line| AppliedRule {
            local: v
                .forced
                .iter()
                .find(|f| f.key == line.key)
                .map(|f| text::setting(f.local)),
            line,
        })
        .collect()
}

/// This account and what applies to it. `None` in Self mode: no organisation (§ 3.1).
///
/// # Errors
/// Those of the caller.
pub fn overview<C: Caller>(c: &mut C) -> Result<Option<Overview>, C::Error> {
    let v = match c.org(&OrgRequest::OrgPolicyRead)? {
        Ok(OrgReply::Policy(v)) => v,
        Ok(_) => return Err(C::protocol()),
        Err(ServerCode::NotJoined | ServerCode::General(ErrorCode::Unsupported)) => {
            return Ok(None)
        }
        Err(code) => return Err(C::refused(code)),
    };
    let owner = match &v.designation {
        Some(d) => lockers(c)?
            .iter()
            .any(|l| l.id == d.locker && l.role == Some(Role::Owner)),
        None => false,
    };
    Ok(Some(Overview {
        kind: kind_tag(v.account_kind),
        kind_name: capital(&kind_name(v.account_kind)),
        not_after_ms: v.not_after_ms,
        received: v.received,
        rules: applied(&v),
        not_applied: text::not_applied(&v.not_applied),
        alerts: v.alerts.iter().map(|a| capital(&text::alert(*a))).collect(),
        limits: limits(&v),
        locker: v.designation.map(Into::into),
        owner,
    }))
}

/// Creates the policy locker: its identifier and fingerprint go to the server administrator.
///
/// # Errors
/// Those of the caller, or a [`Refusal`].
pub fn create<C: Caller>(c: &mut C) -> Result<PolicyLocker, C::Error> {
    match org(c, &OrgRequest::PolicyLockerCreate)? {
        OrgReply::Created(d) => Ok(d.into()),
        _ => Err(C::protocol()),
    }
}

/// Confirms the fingerprint of the policy locker, typed as the administrator gave it.
///
/// # Errors
/// Those of the caller, or a [`Refusal`].
pub fn confirm<C: Caller>(c: &mut C, typed: &str) -> Result<(), C::Error> {
    // The core compares; what no fingerprint can be is refused with the same words.
    let fingerprint = normalise_fingerprint(typed).ok_or(Refusal::FingerprintMismatch)?;
    org(c, &OrgRequest::PolicyLockerConfirm { fingerprint }).map(drop)
}

/// Whether the current member may remove this member at once.
fn removable(m: &MemberInfo) -> bool {
    m.remove_refusal.is_none()
}

/// Everything an owner manages.
///
/// # Errors
/// Those of the caller, or a [`Refusal`].
pub fn management<C: Caller>(c: &mut C) -> Result<Management, C::Error> {
    let policy = view(c)?.designation.ok_or(Refusal::NonePinned)?.locker;
    let OrgReply::Accounts(known) = org(c, &OrgRequest::AccountKindList)? else {
        return Err(C::protocol());
    };
    let (me, readers) = members(c, policy)?;
    let owners = readers.iter().filter(|m| m.role == Role::Owner).count() as u64;
    // Everyone met in the shared lockers: fingerprints, and the accounts still without a kind.
    let mut met: BTreeMap<Id16, (MemberInfo, u64)> =
        readers.into_iter().map(|m| (m.member, (m, 0))).collect();
    for l in lockers(c)?.iter().filter(|l| l.access && l.id != policy) {
        for m in members(c, l.id)?.1 {
            met.entry(m.member).or_insert((m, 0)).1 += 1;
        }
    }
    let mut accounts: Vec<Account> = Vec::with_capacity(met.len());
    for a in known {
        let seen = met.remove(&a.member);
        let shared = seen.as_ref().map_or(0, |(_, n)| *n);
        accounts.push(Account {
            member: id_hex(&a.member),
            name: a.name,
            fingerprint: seen.map(|(m, _)| m.fingerprint),
            me: a.member == me,
            kind: kind_tag(a.account_kind),
            kind_name: capital(&kind_name(a.account_kind)),
            not_after_ms: a.not_after_ms,
            published: a.reader,
            expired: a.expired,
            lockers: if a.expired { shared } else { 0 },
        });
    }
    accounts.extend(
        met.into_values()
            .map(|(m, _)| unpublished(m.member, m.name, Some(m.fingerprint), m.member == me)),
    );
    let form = form(rules_in_force(c)?.as_ref());
    let proposals = match c.server(&ServerRequest::QuorumList {
        locker: Some(policy),
    })? {
        ServerReply::Requests(r) => r.iter().filter_map(proposal).collect(),
        _ => return Err(C::protocol()),
    };
    let received = match c.server(&ServerRequest::QuorumInbox)? {
        ServerReply::Inbox(r) => r.into_iter().filter_map(received).collect(),
        _ => return Err(C::protocol()),
    };
    Ok(Management {
        accounts,
        owners,
        form,
        proposals,
        received,
    })
}

/// Accounts of the directory that no shared locker shows yet: by display name, or by
/// identifier for an account without one.
///
/// # Errors
/// Those of the caller, or a [`Refusal`].
pub fn find<C: Caller>(c: &mut C, typed: &str) -> Result<Vec<Account>, C::Error> {
    let typed = typed.trim();
    let id: String = typed
        .chars()
        .filter(|c| !matches!(c, ' ' | '-'))
        .collect::<String>()
        .to_ascii_lowercase();
    if let Some(member) = parse_id_hex(&id) {
        return Ok(vec![unpublished(member, None, None, false)]);
    }
    if typed.len() < MIN_SEARCH || typed.len() > MAX_DISPLAY_NAME {
        return Err(Refusal::Search.into());
    }
    match c.server(&ServerRequest::MemberSearch {
        text: typed.to_owned(),
    })? {
        ServerReply::Found { members, .. } => Ok(members
            .into_iter()
            .map(|m| unpublished(m.member, Some(m.name), Some(m.fingerprint), false))
            .collect()),
        _ => Err(C::protocol()),
    }
}

/// An account without a published kind: treated as a contractor (ADR 0086 § 1).
fn unpublished(
    member: Id16,
    name: Option<String>,
    fingerprint: Option<String>,
    me: bool,
) -> Account {
    let kind = AccountKind::Contractor.code();
    Account {
        member: id_hex(&member),
        name: name.map(Zeroizing::new),
        fingerprint,
        me,
        kind: kind_tag(kind),
        kind_name: capital(&kind_name(kind)),
        not_after_ms: None,
        published: false,
        expired: false,
        lockers: 0,
    }
}

fn proposal(q: &QuorumState) -> Option<Proposal> {
    if q.action != QuorumAction::OrgPolicy {
        return None;
    }
    Some(Proposal {
        request: id_hex(&q.request),
        counted: q.counted.len() as u64,
        required: q.required,
        declined: q.declined.len() as u64,
        sent: q.sent_ms.is_some() && q.queued == 0,
        rules: text::offer_lines(&q.offer).unwrap_or_default(),
    })
}

fn received(r: ReceivedRequest) -> Option<Received> {
    if r.action != QuorumAction::OrgPolicy {
        return None;
    }
    // Without its rules on the screen, nothing is offered to sign.
    let rules = text::offer_lines(&r.offer);
    Some(Received {
        request: id_hex(&r.request),
        locker: id_hex(&r.locker),
        issuer_name: r.issuer_name,
        issuer: id_hex(&r.issuer),
        issuer_fingerprint: r.issuer_fingerprint,
        issuer_verified: r.issuer_verified,
        can_sign: r.can_sign && rules.is_some(),
        rules: rules.unwrap_or_default(),
    })
}

/// Publishes the kind of an account, and its deadline.
///
/// # Errors
/// Those of the caller, or a [`Refusal`].
pub fn set_kind<C: Caller>(
    c: &mut C,
    member: Id16,
    kind: &str,
    not_after_ms: Option<u64>,
) -> Result<(), C::Error> {
    let request = OrgRequest::AccountKindSet {
        member,
        account_kind: kind_arg(kind)?,
        not_after_ms,
    };
    org(c, &request).map(drop)
}

/// Removes an expired account from the shared lockers where the current member may do so
/// (ADR 0086 § 1). Never from the policy locker: without a role there, the account would
/// lose the deadline that keeps its vault closed.
///
/// # Errors
/// Those of the caller, or a [`Refusal`]. The lockers already done stay done.
pub fn remove_expired<C: Caller>(c: &mut C, member: Id16) -> Result<Removal, C::Error> {
    let policy = view(c)?.designation.ok_or(Refusal::NonePinned)?.locker;
    let OrgReply::Accounts(known) = org(c, &OrgRequest::AccountKindList)? else {
        return Err(C::protocol());
    };
    if !known.iter().any(|a| a.member == member && a.expired) {
        return Err(Refusal::AccountValue.into());
    }
    let mut out = Removal {
        removed: 0,
        left: 0,
    };
    for l in lockers(c)?.iter().filter(|l| l.access && l.id != policy) {
        let found = members(c, l.id)?.1.into_iter().find(|m| m.member == member);
        match found {
            Some(m) if removable(&m) => {
                c.server(&ServerRequest::RoleRevoke {
                    locker: l.id,
                    member,
                })?;
                out.removed += 1;
            }
            Some(_) => out.left += 1,
            None => {}
        }
    }
    Ok(out)
}

/// Proposes the policy of the form, then sends it to the other owners through the server. A
/// server that cannot be reached leaves the proposal here, not sent.
///
/// # Errors
/// Those of the caller, or a [`Refusal`].
pub fn propose<C: Caller>(c: &mut C, sent: &[KindValues]) -> Result<Proposal, C::Error> {
    let rules = rules_from(rules_in_force(c)?.as_ref(), sent)?;
    let OrgReply::Request(q) = org(c, &OrgRequest::OrgPolicyPropose { rules })? else {
        return Err(C::protocol());
    };
    let state = match c.server(&ServerRequest::QuorumSend { request: q.request }) {
        Ok(ServerReply::Request(s)) => s,
        _ => q,
    };
    proposal(&state).ok_or_else(C::protocol)
}

/// Approves or declines a policy received.
///
/// # Errors
/// Those of the caller.
pub fn respond<C: Caller>(
    c: &mut C,
    locker: Id16,
    request: Id16,
    accept: bool,
) -> Result<(), C::Error> {
    c.server(&ServerRequest::QuorumRespond {
        locker,
        request,
        accept,
    })
    .map(drop)
}

/// What is done with a proposal made from this device.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    /// Send it again to the other owners.
    Send,
    /// Publish it: the quorum is met.
    Apply,
    /// Abandon it.
    Cancel,
}

/// Sends, publishes or abandons a proposal.
///
/// # Errors
/// Those of the caller.
pub fn proceed<C: Caller>(c: &mut C, request: Id16, step: Step) -> Result<(), C::Error> {
    c.server(&match step {
        Step::Send => ServerRequest::QuorumSend { request },
        Step::Apply => ServerRequest::QuorumApply { request },
        Step::Cancel => ServerRequest::QuorumCancel { request },
    })
    .map(drop)
}
