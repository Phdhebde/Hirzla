//! Organisation policy operations of the local API (`docs/api-locale.md` § 27): version 18,
//! operation codes 200 to 205, and version 22 for the operation 206. Same frames, same CBOR profile and same strict decoding as the
//! rest of the API (`crate::proto`). Refusals are the general codes (§ 7), those of the server
//! mode (§ 15.5) for what goes through the server, and 200 to 202 (§ 27.3).

/// The account kinds and the rules, as clients name them (ADR 0086 § 1, § 3).
pub use hirzla_access::org_policy::{
    valid_update_source, AccountKind, OrgRules, Rules, UpdateSource, APPROVAL_RANGE,
    AUTO_LOCK_RANGE, CLIPBOARD_RANGE, GRACE_RANGE, MAX_UNLOCK_METHODS, RULE_APPROVAL,
    RULE_APPROVER_DISTINCT, RULE_AUTO_LOCK_MAX, RULE_CLIPBOARD_CLEAR_MAX, RULE_CROSS_VAULT_COPY,
    RULE_EXPORT, RULE_GRACE_MAX, RULE_LOCK_ON_SESSION_LOCK, RULE_LOCK_ON_SLEEP,
    RULE_UNLOCK_METHODS, RULE_UPDATE_SOURCE,
};
use hirzla_vault::cbor::{self, array_max, boolean, fixed, text_max, uint, Fields, Value};
use hirzla_vault::model::Id16;
use zeroize::Zeroizing;

use crate::proto::ErrorCode;
use crate::proto::{peek_op, wire};
use crate::server_mode::proto::{code_details, code_from, quorum_from, quorum_value};
use crate::server_mode::proto::{QuorumState, ServerCode};

/// Longest display name (ADR 0069).
const MAX_NAME: usize = hirzla_access::profile::MAX_DISPLAY_NAME;

/// Version of the protocol that carries the organisation policy operations.
pub const ORG_VERSION: u64 = 18;
/// Version of the protocol that carries [`OrgOp::OrgRulesRead`], and nothing else here.
pub const ORG_RULES_VERSION: u64 = 22;
/// Operation codes of the organisation policy (ADR 0086).
pub const ORG_OPS: std::ops::RangeInclusive<u64> = 200..=206;
/// Length of a policy locker fingerprint (`docs/format.md` § 5.5).
pub const FINGERPRINT_LEN: usize = hirzla_vault::model::POLICY_LOCKER_FINGERPRINT_LEN;
/// Most accounts listed (`AccountKindList`).
pub const MAX_ACCOUNTS: usize = 65_536;
/// Most settings brought down to a rule (keys 1 to 5).
const MAX_FORCED: usize = 5;
/// Most keys of `Rules` known and not applied yet.
const MAX_NOT_APPLIED: usize = 16;
/// Most alerts at once.
const MAX_ALERTS: usize = 16;

/// Alert 1: a designation other than the pinned one was received and refused (§ 27.1).
pub const ALERT_OTHER_DESIGNATION: u64 = 1;
/// Alert 2: an `AccountPut` or an `OrgPolicy` accepted in another locker than the pinned one.
pub const ALERT_POLICY_OP_ELSEWHERE: u64 = 2;
/// Alert 3: a secret in the policy locker.
pub const ALERT_SECRET_IN_POLICY_LOCKER: u64 = 3;
/// Alert 4: a machine account `Owner` or `Manager` of a locker held here.
pub const ALERT_MACHINE_OWNER: u64 = 4;

crate::proto::wire::wire_enum! {
    /// Organisation policy operation codes.
    pub enum OrgOp {
        /// The policy applied to this vault, its account kind and the policy locker.
        OrgPolicyRead = 200 => "org_policy_read",
        /// Create the policy locker.
        PolicyLockerCreate = 201 => "policy_locker_create",
        /// Confirm the fingerprint of the pinned policy locker.
        PolicyLockerConfirm = 202 => "policy_locker_confirm",
        /// Publish the kind of an account.
        AccountKindSet = 203 => "account_kind_set",
        /// The accounts known to the policy locker.
        AccountKindList = 204 => "account_kind_list",
        /// Prepare an organisation policy, to be approved by the quorum.
        OrgPolicyPropose = 205 => "org_policy_propose",
        /// The whole organisation policy in force, for every account kind (version 22).
        OrgRulesRead = 206 => "org_rules_read",
    }
}

impl OrgOp {
    /// The one version of the protocol that carries the operation.
    #[must_use]
    pub fn version(self) -> u64 {
        match self {
            OrgOp::OrgRulesRead => ORG_RULES_VERSION,
            _ => ORG_VERSION,
        }
    }

    /// The operation of code `code` in `version`.
    fn in_version(code: u64, version: u64) -> Option<OrgOp> {
        OrgOp::from_u64(code).filter(|op| op.version() == version)
    }
}

/// The rules an approval request of action 5 carries (`sync-protocol.md` § 7.8, key 9): what
/// the approver must be shown before signing (ADR 0086 § 3). `None` for another action, or a
/// text that is not a request.
#[must_use]
pub fn offer_rules(offer: &str) -> Option<OrgRules> {
    hirzla_sync::text::ApprovalOffer::decode(offer).ok()?.rules
}

/// The policy locker as the device pinned it (§ 27.1, « Désignation »).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Designation {
    /// The policy locker.
    pub locker: Id16,
    /// Its fingerprint (`docs/format.md` § 5.5), 20 base32 characters.
    pub fingerprint: String,
    /// Whether the user compared it out of band.
    pub verified: bool,
}

/// A value of a setting: a delay or a switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingValue {
    /// A delay, seconds.
    Uint(u64),
    /// A switch.
    Bool(bool),
}

impl SettingValue {
    fn to_value(self) -> Value {
        match self {
            SettingValue::Uint(n) => Value::Uint(n),
            SettingValue::Bool(b) => Value::Bool(b),
        }
    }

    fn from_value(v: &Value) -> Result<Self, cbor::CborError> {
        match v {
            Value::Uint(n) => Ok(SettingValue::Uint(*n)),
            Value::Bool(b) => Ok(SettingValue::Bool(*b)),
            _ => Err(cbor::CborError::Malformed),
        }
    }
}

/// A local setting brought down to the rule (§ 27.1, « Réglage imposé »).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Forced {
    /// Key of `Rules` (1, 2, 3 or 5).
    pub key: u64,
    /// The local setting, kept as the user chose it.
    pub local: SettingValue,
    /// The value applied.
    pub applied: SettingValue,
}

/// What `OrgPolicyRead` answers (§ 27.2, operation 200).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyView {
    /// The pinned policy locker, if any.
    pub designation: Option<Designation>,
    /// The kind of the account (2, contractor, without `AccountPut`).
    pub account_kind: u64,
    /// Its deadline, milliseconds since 1970.
    pub not_after_ms: Option<u64>,
    /// The rules applied to this vault.
    pub rules: Rules,
    /// Local settings brought down to the rules.
    pub forced: Vec<Forced>,
    /// Whether an `OrgPolicy` was read.
    pub received: bool,
    /// Keys of `Rules` known and not applied yet (6 to 8 in lot A).
    pub not_applied: Vec<u64>,
    /// Alerts in force, sorted, without duplicates (§ 27.1).
    pub alerts: Vec<u64>,
}

/// An account of the policy locker (§ 27.2, operation 204).
#[derive(Clone, PartialEq, Eq)]
pub struct AccountInfo {
    /// The member.
    pub member: Id16,
    /// Its kind (2 without `AccountPut`).
    pub account_kind: u64,
    /// Its deadline.
    pub not_after_ms: Option<u64>,
    /// Its verified display name, if known here (ADR 0069).
    pub name: Option<Zeroizing<String>>,
    /// Whether it holds a role in the policy locker.
    pub reader: bool,
    /// Whether its deadline has passed, at the server's estimated time.
    pub expired: bool,
}

impl std::fmt::Debug for AccountInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never the name.
        f.debug_struct("AccountInfo")
            .field("account_kind", &self.account_kind)
            .field("reader", &self.reader)
            .field("expired", &self.expired)
            .finish_non_exhaustive()
    }
}

/// An organisation policy request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrgRequest {
    /// 200.
    OrgPolicyRead,
    /// 201.
    PolicyLockerCreate,
    /// 202.
    PolicyLockerConfirm {
        /// The fingerprint read out of band.
        fingerprint: String,
    },
    /// 203.
    AccountKindSet {
        /// The member.
        member: Id16,
        /// Its kind: 1, 2 or 3.
        account_kind: AccountKind,
        /// Its deadline, for a contractor or a machine.
        not_after_ms: Option<u64>,
    },
    /// 204.
    AccountKindList,
    /// 205.
    OrgPolicyPropose {
        /// The rules proposed, by account kind.
        rules: OrgRules,
    },
    /// 206.
    OrgRulesRead,
}

/// A successful reply to an organisation policy request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrgReply {
    /// 200.
    Policy(PolicyView),
    /// 201.
    Created(Designation),
    /// 202, 203.
    Done,
    /// 204.
    Accounts(Vec<AccountInfo>),
    /// 205.
    Request(QuorumState),
    /// 206: `None` as long as no `OrgPolicy` was read.
    Rules(Option<OrgRules>),
}

/// Whether `frame` is an organisation policy request: its operation code (key 3) is in
/// [`ORG_OPS`].
#[must_use]
pub fn is_org_request(frame: &[u8]) -> bool {
    peek_op(frame).is_some_and(|op| ORG_OPS.contains(&op))
}

fn m<T>(r: Result<T, cbor::CborError>) -> Result<T, ServerCode> {
    r.map_err(|_| ServerCode::General(ErrorCode::Malformed))
}

fn designation_value(d: &Designation) -> Value {
    Value::map(vec![
        (1, Value::bytes(&d.locker)),
        (2, Value::text(&d.fingerprint)),
        (3, Value::Bool(d.verified)),
    ])
}

fn designation_from(v: &Value) -> Result<Designation, cbor::CborError> {
    let f = Fields::new(v, &[1, 2, 3])?;
    Ok(Designation {
        locker: fixed::<16>(f.req(1)?)?,
        fingerprint: text_max(f.req(2)?, FINGERPRINT_LEN)?.to_owned(),
        verified: boolean(f.req(3)?)?,
    })
}

impl OrgRequest {
    /// Its operation.
    #[must_use]
    pub fn op(&self) -> OrgOp {
        match self {
            OrgRequest::OrgPolicyRead => OrgOp::OrgPolicyRead,
            OrgRequest::PolicyLockerCreate => OrgOp::PolicyLockerCreate,
            OrgRequest::PolicyLockerConfirm { .. } => OrgOp::PolicyLockerConfirm,
            OrgRequest::AccountKindSet { .. } => OrgOp::AccountKindSet,
            OrgRequest::AccountKindList => OrgOp::AccountKindList,
            OrgRequest::OrgPolicyPropose { .. } => OrgOp::OrgPolicyPropose,
            OrgRequest::OrgRulesRead => OrgOp::OrgRulesRead,
        }
    }

    fn args(&self) -> Option<Value> {
        match self {
            OrgRequest::OrgPolicyRead
            | OrgRequest::PolicyLockerCreate
            | OrgRequest::AccountKindList
            | OrgRequest::OrgRulesRead => None,
            OrgRequest::PolicyLockerConfirm { fingerprint } => {
                Some(Value::map(vec![(1, Value::text(fingerprint))]))
            }
            OrgRequest::AccountKindSet {
                member,
                account_kind,
                not_after_ms,
            } => {
                let mut e = vec![
                    (1, Value::bytes(member)),
                    (2, Value::Uint(account_kind.code())),
                ];
                if let Some(t) = not_after_ms {
                    e.push((3, Value::Uint(*t)));
                }
                Some(Value::map(e))
            }
            OrgRequest::OrgPolicyPropose { rules } => Some(Value::map(vec![(1, rules.to_value())])),
        }
    }

    /// Encodes the request with identifier `id` (client side, tests).
    ///
    /// # Errors
    /// [`ErrorCode::Internal`].
    pub fn encode(&self, id: u64) -> Result<Zeroizing<Vec<u8>>, ErrorCode> {
        wire::encode_request(self.op().version(), id, self.op() as u64, self.args())
    }

    /// Strict decoding of an organisation policy request. Returns the identifier (0 if
    /// unreadable) with the code to answer on failure. An operation asked in the version of
    /// another one is unknown.
    ///
    /// # Errors
    /// `(id, code)`.
    pub fn decode(frame: &[u8]) -> Result<(u64, OrgRequest), (u64, ServerCode)> {
        wire::decode_request_versioned(
            frame,
            |v| [ORG_VERSION, ORG_RULES_VERSION].contains(&v),
            OrgOp::in_version,
            |op, _, args| Self::decode_args(op, args),
        )
        .map(|(id, _, r)| (id, r))
        .map_err(|(id, _, c)| (id, c))
    }

    fn decode_args(op: OrgOp, args: Option<&Value>) -> Result<OrgRequest, ServerCode> {
        let malformed = ServerCode::General(ErrorCode::Malformed);
        let invalid = ServerCode::General(ErrorCode::InvalidInput);
        match op {
            OrgOp::OrgPolicyRead
            | OrgOp::PolicyLockerCreate
            | OrgOp::AccountKindList
            | OrgOp::OrgRulesRead => {
                if args.is_some() {
                    return Err(malformed);
                }
                Ok(match op {
                    OrgOp::OrgPolicyRead => OrgRequest::OrgPolicyRead,
                    OrgOp::PolicyLockerCreate => OrgRequest::PolicyLockerCreate,
                    OrgOp::OrgRulesRead => OrgRequest::OrgRulesRead,
                    _ => OrgRequest::AccountKindList,
                })
            }
            OrgOp::PolicyLockerConfirm => {
                let f = m(Fields::new(args.ok_or(malformed)?, &[1]))?;
                // The comparison itself is the core's: a text of another length is refused
                // the same way as a wrong one.
                let typed = m(f.req(1).and_then(|v| text_max(v, 64)))?;
                Ok(OrgRequest::PolicyLockerConfirm {
                    fingerprint: typed.to_owned(),
                })
            }
            OrgOp::AccountKindSet => {
                let f = m(Fields::new(args.ok_or(malformed)?, &[1, 2, 3]))?;
                let member = m(f.req(1).and_then(fixed::<16>))?;
                let account_kind =
                    AccountKind::from_code(m(f.req(2).and_then(uint))?).ok_or(invalid)?;
                let not_after_ms = m(f.opt(3).map(uint).transpose())?;
                // A deadline only for a contractor or a machine (§ 27.2).
                if account_kind == AccountKind::Internal && not_after_ms.is_some() {
                    return Err(invalid);
                }
                Ok(OrgRequest::AccountKindSet {
                    member,
                    account_kind,
                    not_after_ms,
                })
            }
            OrgOp::OrgPolicyPropose => {
                let f = m(Fields::new(args.ok_or(malformed)?, &[1]))?;
                let rules = OrgRules::from_value(m(f.req(1))?).map_err(|_| invalid)?;
                // A policy this core could not read itself is never proposed (ADR 0086 § 3).
                if !rules.is_readable() {
                    return Err(invalid);
                }
                Ok(OrgRequest::OrgPolicyPropose { rules })
            }
        }
    }
}

fn forced_value(f: &Forced) -> Value {
    Value::map(vec![
        (1, Value::Uint(f.key)),
        (2, f.local.to_value()),
        (3, f.applied.to_value()),
    ])
}

fn forced_from(v: &Value) -> Result<Forced, cbor::CborError> {
    let f = Fields::new(v, &[1, 2, 3])?;
    Ok(Forced {
        key: uint(f.req(1)?)?,
        local: SettingValue::from_value(f.req(2)?)?,
        applied: SettingValue::from_value(f.req(3)?)?,
    })
}

fn account_value(a: &AccountInfo) -> Value {
    let mut e = vec![
        (1, Value::bytes(&a.member)),
        (2, Value::Uint(a.account_kind)),
    ];
    if let Some(t) = a.not_after_ms {
        e.push((3, Value::Uint(t)));
    }
    if let Some(n) = &a.name {
        e.push((4, Value::text(n)));
    }
    e.push((5, Value::Bool(a.reader)));
    e.push((6, Value::Bool(a.expired)));
    Value::map(e)
}

fn account_from(v: &Value) -> Result<AccountInfo, cbor::CborError> {
    let f = Fields::new(v, &[1, 2, 3, 4, 5, 6])?;
    Ok(AccountInfo {
        member: fixed::<16>(f.req(1)?)?,
        account_kind: uint(f.req(2)?)?,
        not_after_ms: f.opt(3).map(uint).transpose()?,
        name: f
            .opt(4)
            .map(|n| text_max(n, MAX_NAME).map(|s| Zeroizing::new(s.to_owned())))
            .transpose()?,
        reader: boolean(f.req(5)?)?,
        expired: boolean(f.req(6)?)?,
    })
}

impl OrgReply {
    fn body(&self) -> Option<Value> {
        match self {
            OrgReply::Policy(p) => {
                let mut e = Vec::new();
                if let Some(d) = &p.designation {
                    e.push((1, designation_value(d)));
                }
                e.push((2, Value::Uint(p.account_kind)));
                if let Some(t) = p.not_after_ms {
                    e.push((3, Value::Uint(t)));
                }
                e.push((4, p.rules.to_value()));
                e.push((5, Value::Array(p.forced.iter().map(forced_value).collect())));
                e.push((6, Value::Bool(p.received)));
                e.push((
                    7,
                    Value::Array(p.not_applied.iter().map(|k| Value::Uint(*k)).collect()),
                ));
                e.push((
                    8,
                    Value::Array(p.alerts.iter().map(|k| Value::Uint(*k)).collect()),
                ));
                Some(Value::map(e))
            }
            OrgReply::Created(d) => Some(Value::map(vec![(1, designation_value(d))])),
            OrgReply::Done => None,
            OrgReply::Accounts(list) => Some(Value::map(vec![(
                1,
                Value::Array(list.iter().map(account_value).collect()),
            )])),
            OrgReply::Request(q) => Some(quorum_value(q)),
            OrgReply::Rules(r) => Some(Value::map(r.iter().map(|r| (1, r.to_value())).collect())),
        }
    }

    /// The version of a successful reply: that of the request it answers.
    fn version(&self) -> u64 {
        match self {
            OrgReply::Rules(_) => ORG_RULES_VERSION,
            _ => ORG_VERSION,
        }
    }

    /// Encodes a reply (success or refusal) to request `id`.
    ///
    /// # Errors
    /// [`ErrorCode::Internal`].
    pub fn encode(
        id: u64,
        result: &Result<OrgReply, ServerCode>,
    ) -> Result<Zeroizing<Vec<u8>>, ErrorCode> {
        match result {
            Ok(r) => wire::encode_reply(r.version(), id, 0, r.body()),
            Err(c) => {
                wire::encode_reply(ORG_VERSION, id, c.status(), code_details(*c, ORG_VERSION))
            }
        }
    }

    /// Decodes the reply to a request of operation `op` (client side, tests).
    ///
    /// # Errors
    /// [`ErrorCode::Malformed`].
    pub fn decode(
        op: OrgOp,
        frame: &[u8],
    ) -> Result<(u64, Result<OrgReply, ServerCode>), ErrorCode> {
        wire::decode_reply(frame, |r| {
            let bad = |_| ErrorCode::Malformed;
            let version = r.version;
            let id = r.id;
            let status = r.status;
            if status != 0 {
                // A core that does not speak version 18 answers `UnsupportedVersion` in its own.
                return Ok((id, Err(code_from(status, r.body)?)));
            }
            if version != op.version() {
                return Err(ErrorCode::Malformed);
            }
            let reply = match op {
                OrgOp::PolicyLockerConfirm | OrgOp::AccountKindSet => {
                    r.empty()?;
                    OrgReply::Done
                }
                OrgOp::OrgPolicyRead => {
                    let b = Fields::new(r.body()?, &[1, 2, 3, 4, 5, 6, 7, 8]).map_err(bad)?;
                    OrgReply::Policy(PolicyView {
                        designation: b.opt(1).map(designation_from).transpose().map_err(bad)?,
                        account_kind: b.req(2).and_then(uint).map_err(bad)?,
                        not_after_ms: b.opt(3).map(uint).transpose().map_err(bad)?,
                        rules: b.req(4).and_then(Rules::from_value).map_err(bad)?,
                        forced: array_max(b.req(5).map_err(bad)?, MAX_FORCED)
                            .map_err(bad)?
                            .iter()
                            .map(forced_from)
                            .collect::<Result<_, _>>()
                            .map_err(bad)?,
                        received: b.req(6).and_then(boolean).map_err(bad)?,
                        not_applied: array_max(b.req(7).map_err(bad)?, MAX_NOT_APPLIED)
                            .map_err(bad)?
                            .iter()
                            .map(uint)
                            .collect::<Result<_, _>>()
                            .map_err(bad)?,
                        alerts: array_max(b.req(8).map_err(bad)?, MAX_ALERTS)
                            .map_err(bad)?
                            .iter()
                            .map(uint)
                            .collect::<Result<_, _>>()
                            .map_err(bad)?,
                    })
                }
                OrgOp::PolicyLockerCreate => {
                    let b = Fields::new(r.body()?, &[1]).map_err(bad)?;
                    OrgReply::Created(b.req(1).and_then(designation_from).map_err(bad)?)
                }
                OrgOp::AccountKindList => {
                    let b = Fields::new(r.body()?, &[1]).map_err(bad)?;
                    OrgReply::Accounts(
                        array_max(b.req(1).map_err(bad)?, MAX_ACCOUNTS)
                            .map_err(bad)?
                            .iter()
                            .map(account_from)
                            .collect::<Result<_, _>>()
                            .map_err(bad)?,
                    )
                }
                OrgOp::OrgPolicyPropose => OrgReply::Request(quorum_from(r.body()?).map_err(bad)?),
                OrgOp::OrgRulesRead => {
                    let b = Fields::new(r.body()?, &[1]).map_err(bad)?;
                    OrgReply::Rules(
                        b.opt(1)
                            .map(OrgRules::from_value)
                            .transpose()
                            .map_err(bad)?,
                    )
                }
            };
            Ok((id, Ok(reply)))
        })
    }
}
