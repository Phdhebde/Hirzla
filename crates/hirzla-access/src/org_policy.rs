//! Account kinds and organisation policy (ADR 0086, lot A; `docs/sync-protocol.md` § 7.3).
//!
//! An `AccountPut` (35) fixes the kind of an account; an `OrgPolicy` (36) carries the rules
//! imposed on the vaults of each kind. Both live in the policy locker. This module holds their
//! data types and the codec of [`Rules`] and [`OrgRules`]; the control bodies themselves are in
//! [`crate::control`], their authorisation in [`crate::authz`].
//!
//! Decoding is strict for the keys this version knows (1 to 11 of `Rules`, with the types and
//! bounds of the ADR) but, by exception, an unknown account kind or an unknown key of `Rules`
//! leaves the operation **valid**: its status must be the same on every device, whatever
//! their version. Such entries are kept as they are, so that re-encoding gives the same bytes,
//! and [`OrgRules::is_readable`] tells the core to refuse to open (ADR 0086 § 3).

use std::collections::BTreeMap;

use hirzla_crypto::util::sha384;
use hirzla_vault::cbor::{self, array_max, boolean, text_max, uint, uint_in, CborError, Value};

use crate::AccessError;

/// Kind of an account (`AccountKind`, ADR 0086 § 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AccountKind {
    /// 1: member of the organisation that runs the server.
    Internal,
    /// 2: outside person, bounded mission.
    Contractor,
    /// 3: agent (Hornn, rotation), ADR 0031.
    Machine,
}

impl AccountKind {
    /// Code on the wire.
    #[must_use]
    pub const fn code(self) -> u64 {
        match self {
            AccountKind::Internal => 1,
            AccountKind::Contractor => 2,
            AccountKind::Machine => 3,
        }
    }

    /// Kind of a wire code; `None` for a code this version does not know.
    #[must_use]
    pub const fn from_code(code: u64) -> Option<AccountKind> {
        match code {
            1 => Some(AccountKind::Internal),
            2 => Some(AccountKind::Contractor),
            3 => Some(AccountKind::Machine),
            _ => None,
        }
    }
}

/// Key 1 of `Rules`: `auto_lock_max_s`.
pub const RULE_AUTO_LOCK_MAX: u64 = 1;
/// Key 2 of `Rules`: `lock_on_sleep`.
pub const RULE_LOCK_ON_SLEEP: u64 = 2;
/// Key 3 of `Rules`: `lock_on_session_lock`.
pub const RULE_LOCK_ON_SESSION_LOCK: u64 = 3;
/// Key 4 of `Rules`: `unlock_methods`.
pub const RULE_UNLOCK_METHODS: u64 = 4;
/// Key 5 of `Rules`: `clipboard_clear_max_s`.
pub const RULE_CLIPBOARD_CLEAR_MAX: u64 = 5;
/// Key 6 of `Rules`: `approval` (lot B).
pub const RULE_APPROVAL: u64 = 6;
/// Key 7 of `Rules`: `approver_distinct` (lot B).
pub const RULE_APPROVER_DISTINCT: u64 = 7;
/// Key 8 of `Rules`: `grace_max_s` (lot B).
pub const RULE_GRACE_MAX: u64 = 8;
/// Key 9 of `Rules`: `cross_vault_copy`.
pub const RULE_CROSS_VAULT_COPY: u64 = 9;
/// Key 10 of `Rules`: `export`.
pub const RULE_EXPORT: u64 = 10;
/// Key 11 of `Rules`: `update_source` (ADR 0094).
pub const RULE_UPDATE_SOURCE: u64 = 11;

/// Keys of `Rules` this version knows but does not apply yet (lot B, ADR 0086 § 3).
pub const RULES_NOT_APPLIED: [u64; 3] = [RULE_APPROVAL, RULE_APPROVER_DISTINCT, RULE_GRACE_MAX];

/// Bounds of `auto_lock_max_s`, in seconds.
pub const AUTO_LOCK_RANGE: core::ops::RangeInclusive<u64> = 30..=86_400;
/// Bounds of `clipboard_clear_max_s`, in seconds.
pub const CLIPBOARD_RANGE: core::ops::RangeInclusive<u64> = 5..=600;
/// Bounds of `grace_max_s`, in seconds.
pub const GRACE_RANGE: core::ops::RangeInclusive<u64> = 0..=3_600;
/// Bounds of `approval`.
pub const APPROVAL_RANGE: core::ops::RangeInclusive<u64> = 0..=1;
/// Longest update source address, in bytes (ADR 0094 point 11).
pub const MAX_UPDATE_SOURCE: usize = 512;
/// Shortest update source address: `https://` and a one-byte host, then `/`... rounded to the
/// ADR's bound.
pub const MIN_UPDATE_SOURCE: usize = 8;

/// Rule 11, `update_source` (ADR 0094 point 11): the organisation forbids the search for
/// updates, or imposes the source of its devices. It replaces the local setting of the
/// desktop application; it is not a « stricter » setting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateSource {
    /// The empty string: no search for updates.
    Forbidden,
    /// This source, active without a gesture of the user.
    Imposed(String),
}

/// Whether `s` is an acceptable update source address: 8 to 512 ASCII bytes, starting with
/// `https://`, ending with `/`, without space, control character, `"`, `?` or `#`, and with a
/// host. Shared by the policy and by the desktop application's own settings.
#[must_use]
pub fn valid_update_source(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("https://") else {
        return false;
    };
    (MIN_UPDATE_SOURCE..=MAX_UPDATE_SOURCE).contains(&s.len())
        && s.ends_with('/')
        && s.bytes()
            .all(|b| b.is_ascii_graphic() && !matches!(b, b'"' | b'?' | b'#'))
        && !rest.starts_with(['/', '@', ':'])
}

impl UpdateSource {
    /// The wire value: empty for [`UpdateSource::Forbidden`].
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            UpdateSource::Forbidden => "",
            UpdateSource::Imposed(s) => s,
        }
    }

    /// Strict reading of the wire value.
    ///
    /// # Errors
    /// [`CborError::Malformed`] for a source that [`valid_update_source`] refuses.
    pub fn parse(s: &str) -> Result<UpdateSource, CborError> {
        if s.is_empty() {
            Ok(UpdateSource::Forbidden)
        } else if valid_update_source(s) {
            Ok(UpdateSource::Imposed(s.to_owned()))
        } else {
            Err(CborError::Malformed)
        }
    }
}

/// Most entries of `unlock_methods`.
pub const MAX_UNLOCK_METHODS: usize = 16;

/// Unlock method kinds that a policy can never forbid: the master password (1) and the
/// recovery kit (6) (ADR 0086 § 3).
pub const ALWAYS_ALLOWED_METHODS: [u64; 2] = [1, 6];

/// The rules imposed on one account kind (ADR 0086 § 3). Every key is optional: absent means
/// no constraint.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rules {
    /// 1: longest auto-lock delay, 30 to 86 400 s.
    pub auto_lock_max_s: Option<u64>,
    /// 2: `true` imposes locking on sleep.
    pub lock_on_sleep: Option<bool>,
    /// 3: `true` imposes locking with the session.
    pub lock_on_session_lock: Option<bool>,
    /// 4: unlock methods allowed (`format.md` § 4.2), 1 to 16, sorted, without duplicates.
    pub unlock_methods: Option<Vec<u64>>,
    /// 5: longest delay before the clipboard is cleared, 5 to 600 s.
    pub clipboard_clear_max_s: Option<u64>,
    /// 6: approval required (lot B: kept, not applied).
    pub approval: Option<u64>,
    /// 7: approval from another device (lot B: kept, not applied).
    pub approver_distinct: Option<bool>,
    /// 8: longest grace window (lot B: kept, not applied).
    pub grace_max_s: Option<u64>,
    /// 9: `true` allows a copy to another vault.
    pub cross_vault_copy: Option<bool>,
    /// 10: `false` refuses the encrypted export of a locker.
    pub export: Option<bool>,
    /// 11: update source imposed or forbidden (ADR 0094); applied by the desktop
    /// application, not by the core.
    pub update_source: Option<UpdateSource>,
    /// Keys outside 1 to 11, kept as received: they make the policy unreadable by this
    /// version, not the operation invalid.
    pub unknown: Vec<(u64, Value)>,
}

fn strictly_sorted_uints(v: &Value) -> Result<Vec<u64>, CborError> {
    let items = array_max(v, MAX_UNLOCK_METHODS)?;
    if items.is_empty() {
        return Err(CborError::Malformed);
    }
    let mut out: Vec<u64> = Vec::with_capacity(items.len());
    for item in items {
        let n = uint(item)?;
        if out.last().is_some_and(|last| *last >= n) {
            return Err(CborError::Malformed);
        }
        out.push(n);
    }
    Ok(out)
}

/// The entries of a map with unsigned integer keys, refusing other keys and duplicates.
fn uint_map(v: &Value) -> Result<Vec<(u64, &Value)>, CborError> {
    let Value::Map(entries) = v else {
        return Err(CborError::Malformed);
    };
    let mut out: Vec<(u64, &Value)> = Vec::with_capacity(entries.len());
    for (k, val) in entries {
        let Value::Uint(k) = k else {
            return Err(CborError::Malformed);
        };
        if out.iter().any(|(seen, _)| seen == k) {
            return Err(CborError::Malformed);
        }
        out.push((*k, val));
    }
    out.sort_by_key(|(k, _)| *k);
    Ok(out)
}

impl Rules {
    /// Canonical value.
    #[must_use]
    pub fn to_value(&self) -> Value {
        let mut e: Vec<(u64, Value)> = Vec::new();
        if let Some(s) = self.auto_lock_max_s {
            e.push((RULE_AUTO_LOCK_MAX, Value::Uint(s)));
        }
        if let Some(b) = self.lock_on_sleep {
            e.push((RULE_LOCK_ON_SLEEP, Value::Bool(b)));
        }
        if let Some(b) = self.lock_on_session_lock {
            e.push((RULE_LOCK_ON_SESSION_LOCK, Value::Bool(b)));
        }
        if let Some(m) = &self.unlock_methods {
            e.push((
                RULE_UNLOCK_METHODS,
                Value::Array(m.iter().map(|k| Value::Uint(*k)).collect()),
            ));
        }
        if let Some(s) = self.clipboard_clear_max_s {
            e.push((RULE_CLIPBOARD_CLEAR_MAX, Value::Uint(s)));
        }
        if let Some(a) = self.approval {
            e.push((RULE_APPROVAL, Value::Uint(a)));
        }
        if let Some(b) = self.approver_distinct {
            e.push((RULE_APPROVER_DISTINCT, Value::Bool(b)));
        }
        if let Some(s) = self.grace_max_s {
            e.push((RULE_GRACE_MAX, Value::Uint(s)));
        }
        if let Some(b) = self.cross_vault_copy {
            e.push((RULE_CROSS_VAULT_COPY, Value::Bool(b)));
        }
        if let Some(b) = self.export {
            e.push((RULE_EXPORT, Value::Bool(b)));
        }
        if let Some(u) = &self.update_source {
            e.push((RULE_UPDATE_SOURCE, Value::text(u.as_str())));
        }
        e.extend(self.unknown.iter().map(|(k, v)| (*k, v.clone())));
        Value::map(e)
    }

    /// Strict decoding of keys 1 to 11; other keys are kept in [`Rules::unknown`].
    ///
    /// # Errors
    /// [`CborError`] on a wrong type, an out-of-range value or a key that is not an unsigned
    /// integer.
    pub fn from_value(v: &Value) -> Result<Self, CborError> {
        let mut r = Rules::default();
        for (k, val) in uint_map(v)? {
            match k {
                RULE_AUTO_LOCK_MAX => r.auto_lock_max_s = Some(uint_in(val, AUTO_LOCK_RANGE)?),
                RULE_LOCK_ON_SLEEP => r.lock_on_sleep = Some(boolean(val)?),
                RULE_LOCK_ON_SESSION_LOCK => r.lock_on_session_lock = Some(boolean(val)?),
                RULE_UNLOCK_METHODS => r.unlock_methods = Some(strictly_sorted_uints(val)?),
                RULE_CLIPBOARD_CLEAR_MAX => {
                    r.clipboard_clear_max_s = Some(uint_in(val, CLIPBOARD_RANGE)?);
                }
                RULE_APPROVAL => r.approval = Some(uint_in(val, APPROVAL_RANGE)?),
                RULE_APPROVER_DISTINCT => r.approver_distinct = Some(boolean(val)?),
                RULE_GRACE_MAX => r.grace_max_s = Some(uint_in(val, GRACE_RANGE)?),
                RULE_CROSS_VAULT_COPY => r.cross_vault_copy = Some(boolean(val)?),
                RULE_EXPORT => r.export = Some(boolean(val)?),
                RULE_UPDATE_SOURCE => {
                    r.update_source = Some(UpdateSource::parse(text_max(val, MAX_UPDATE_SOURCE)?)?);
                }
                other => r.unknown.push((other, val.clone())),
            }
        }
        Ok(r)
    }

    /// Keys this version knows but does not apply yet (6 to 8, lot B) present in the rules.
    #[must_use]
    pub fn not_applied_keys(&self) -> Vec<u64> {
        let mut out = Vec::new();
        if self.approval.is_some() {
            out.push(RULE_APPROVAL);
        }
        if self.approver_distinct.is_some() {
            out.push(RULE_APPROVER_DISTINCT);
        }
        if self.grace_max_s.is_some() {
            out.push(RULE_GRACE_MAX);
        }
        out
    }

    /// Whether `method` (a `format.md` § 4.2 kind) is allowed by these rules. The password and
    /// the recovery kit are always allowed.
    #[must_use]
    pub fn allows_method(&self, method: u64) -> bool {
        ALWAYS_ALLOWED_METHODS.contains(&method)
            || self
                .unlock_methods
                .as_ref()
                .is_none_or(|allowed| allowed.contains(&method))
    }
}

/// The `rules` of an `OrgPolicy` (key 4): rules per account kind, by code.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OrgRules {
    /// Rules per account kind code (codes outside 1 to 3 are kept, see the module).
    pub by_kind: BTreeMap<u64, Rules>,
}

impl OrgRules {
    /// Canonical value.
    #[must_use]
    pub fn to_value(&self) -> Value {
        Value::map(
            self.by_kind
                .iter()
                .map(|(k, r)| (*k, r.to_value()))
                .collect(),
        )
    }

    /// Strict decoding (`sync-protocol.md` § 7.3).
    ///
    /// # Errors
    /// [`CborError`].
    pub fn from_value(v: &Value) -> Result<Self, CborError> {
        let mut by_kind = BTreeMap::new();
        for (k, val) in uint_map(v)? {
            by_kind.insert(k, Rules::from_value(val)?);
        }
        Ok(OrgRules { by_kind })
    }

    /// `rules_hash` = `SHA-384(CBOR(rules))` (`sync-protocol.md` § 7.7, action 5).
    ///
    /// # Errors
    /// [`AccessError::Malformed`] if the rules cannot be encoded.
    pub fn hash(&self) -> Result<[u8; 48], AccessError> {
        Ok(sha384(&cbor::encode(&self.to_value())?))
    }

    /// Whether this version can apply the policy: no unknown account kind, no unknown key
    /// (ADR 0086 § 3: refuse to open rather than apply part of a policy).
    #[must_use]
    pub fn is_readable(&self) -> bool {
        self.by_kind
            .iter()
            .all(|(k, r)| AccountKind::from_code(*k).is_some() && r.unknown.is_empty())
    }

    /// Rules of an account kind; `None` if the policy has none for it.
    #[must_use]
    pub fn rules_for(&self, kind: AccountKind) -> Option<&Rules> {
        self.by_kind.get(&kind.code())
    }
}

/// Rules in the absence of policy (ADR 0086 § 3): `cross_vault_copy = false`, nothing else.
#[must_use]
pub fn default_rules() -> Rules {
    Rules {
        cross_vault_copy: Some(false),
        ..Rules::default()
    }
}

#[cfg(test)]
mod tests;
