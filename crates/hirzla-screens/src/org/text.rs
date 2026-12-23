//! The rules, the account kinds, the unlock methods and the alerts in plain words, in the
//! language of the process. The same words in every client, the command line included.

use hirzla_core::org::proto::{
    offer_rules, AccountKind, OrgRules, Rules, SettingValue, UpdateSource, RULE_APPROVAL,
    RULE_APPROVER_DISTINCT, RULE_AUTO_LOCK_MAX, RULE_CLIPBOARD_CLEAR_MAX, RULE_CROSS_VAULT_COPY,
    RULE_EXPORT, RULE_GRACE_MAX, RULE_LOCK_ON_SESSION_LOCK, RULE_LOCK_ON_SLEEP,
    RULE_UNLOCK_METHODS, RULE_UPDATE_SOURCE,
};
use serde::Serialize;

use crate::i18n::{tr, trf};

/// The name of a rule key (`Rules`, ADR 0086 § 3).
#[must_use]
pub fn rule_name(key: u64) -> String {
    tr(match key {
        RULE_AUTO_LOCK_MAX => "rule.auto_lock",
        RULE_LOCK_ON_SLEEP => "rule.lock_on_sleep",
        RULE_LOCK_ON_SESSION_LOCK => "rule.lock_on_session",
        RULE_UNLOCK_METHODS => "rule.unlock_methods",
        RULE_CLIPBOARD_CLEAR_MAX => "rule.clipboard",
        RULE_APPROVAL => "rule.approval",
        RULE_APPROVER_DISTINCT => "rule.approver_distinct",
        RULE_GRACE_MAX => "rule.grace",
        RULE_CROSS_VAULT_COPY => "rule.cross_vault_copy",
        RULE_EXPORT => "rule.export",
        RULE_UPDATE_SOURCE => "rule.update_source",
        _ => "rule.unknown",
    })
}

/// The name of an account kind.
#[must_use]
pub fn kind_name(code: u64) -> String {
    match AccountKind::from_code(code) {
        Some(AccountKind::Internal) => tr("kind.internal"),
        Some(AccountKind::Contractor) => tr("kind.contractor"),
        Some(AccountKind::Machine) => tr("kind.machine"),
        None => trf("kind.unknown", &[("code", &code)]),
    }
}

/// The name of an unlock method (`docs/format.md` § 4.2).
#[must_use]
pub fn method_name(kind: u64) -> String {
    match kind {
        1 => tr("method.master"),
        2 => "TPM".to_owned(),
        3 => "Touch ID".to_owned(),
        4 => tr("method.fido2"),
        5 => "Windows Hello".to_owned(),
        6 => tr("method.recovery"),
        7 => tr("method.android"),
        8 => tr("method.bound"),
        9 => tr("method.keychain"),
        _ => tr("method.unknown"),
    }
}

/// An alert of § 27.1.
#[must_use]
pub fn alert(code: u64) -> String {
    match code {
        1 => tr("alert.designation"),
        2 => tr("alert.elsewhere"),
        3 => tr("alert.secret"),
        4 => tr("alert.machine"),
        n => trf("alert.unknown", &[("n", &n)]),
    }
}

/// A duration with the symbols of the units, the same in every language: `45 s`, `5 min`,
/// `2 h`.
#[must_use]
pub fn duration(seconds: u64) -> String {
    match seconds {
        s if s >= 3600 && s % 3600 == 0 => format!("{} h", s / 3600),
        s if s >= 60 && s % 60 == 0 => format!("{} min", s / 60),
        s => format!("{s} s"),
    }
}

/// `text` with its first letter in upper case, to start a line.
#[must_use]
pub fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

fn at_most(seconds: u64) -> String {
    trf("value.at_most", &[("duration", &duration(seconds))])
}

fn pick(on: bool, yes: &'static str, no: &'static str) -> String {
    tr(if on { yes } else { no })
}

/// The value of each rule that is set, by key, in increasing order of keys.
#[must_use]
pub fn rule_values(r: &Rules) -> Vec<(u64, String)> {
    let lock = |b| pick(b, "value.lock_enforced", "value.left_local");
    let yes_no = |b| pick(b, "word.yes", "word.no");
    let methods = r.unlock_methods.as_ref().map(|m| {
        let names: Vec<String> = m.iter().map(|k| method_name(*k)).collect();
        trf("value.methods_allowed", &[("names", &names.join(", "))])
    });
    let source = r.update_source.as_ref().map(|u| match u {
        UpdateSource::Forbidden => tr("value.update_forbidden"),
        UpdateSource::Imposed(s) => trf("value.update_imposed", &[("source", s)]),
    });
    [
        (RULE_AUTO_LOCK_MAX, r.auto_lock_max_s.map(at_most)),
        (RULE_LOCK_ON_SLEEP, r.lock_on_sleep.map(lock)),
        (RULE_LOCK_ON_SESSION_LOCK, r.lock_on_session_lock.map(lock)),
        (RULE_UNLOCK_METHODS, methods),
        (
            RULE_CLIPBOARD_CLEAR_MAX,
            r.clipboard_clear_max_s.map(at_most),
        ),
        (RULE_APPROVAL, r.approval.map(|a| yes_no(a != 0))),
        (RULE_APPROVER_DISTINCT, r.approver_distinct.map(yes_no)),
        (RULE_GRACE_MAX, r.grace_max_s.map(at_most)),
        (
            RULE_CROSS_VAULT_COPY,
            r.cross_vault_copy
                .map(|b| pick(b, "value.copy_allowed", "value.copy_forbidden")),
        ),
        (
            RULE_EXPORT,
            r.export
                .map(|b| pick(b, "value.export_allowed", "value.export_forbidden")),
        ),
        (RULE_UPDATE_SOURCE, source),
    ]
    .into_iter()
    .filter_map(|(k, v)| v.map(|v| (k, v)))
    .collect()
}

/// A local setting, or the value applied in its place.
#[must_use]
pub fn setting(v: SettingValue) -> String {
    match v {
        SettingValue::Uint(0) => tr("value.default"),
        SettingValue::Uint(s) => duration(s),
        SettingValue::Bool(b) => pick(b, "word.yes", "word.no"),
    }
}

fn names(keys: &[u64]) -> String {
    let names: Vec<String> = keys.iter().map(|k| rule_name(*k)).collect();
    names.join(", ")
}

/// The rules received that this version does not apply yet, `None` without any.
#[must_use]
pub fn not_applied(keys: &[u64]) -> Option<String> {
    (!keys.is_empty()).then(|| trf("org.not_applied", &[("names", &names(keys))]))
}

/// The rules a proposal keeps without showing a field for them, `None` without any.
#[must_use]
pub fn kept(keys: &[u64]) -> Option<String> {
    (!keys.is_empty()).then(|| trf("org.kept", &[("names", &names(keys))]))
}

/// One rule, in words.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct RuleLine {
    /// Key of `Rules`.
    pub key: u64,
    /// Its name.
    pub name: String,
    /// What it asks.
    pub value: String,
}

/// The rules of one account kind, in words.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct KindLines {
    /// Name of the kind.
    pub name: String,
    /// Its rules; empty: no constraint.
    pub rules: Vec<RuleLine>,
}

/// The rules set in `r`, one line each.
#[must_use]
pub fn lines(r: &Rules) -> Vec<RuleLine> {
    rule_values(r)
        .into_iter()
        .map(|(key, value)| RuleLine {
            key,
            name: capital(&rule_name(key)),
            value,
        })
        .collect()
}

/// A whole policy, kind by kind. A kind it does not name follows the rules in the absence of
/// policy (ADR 0086 § 3), and is shown with them.
#[must_use]
pub fn policy_lines(rules: &OrgRules) -> Vec<KindLines> {
    let known = [
        AccountKind::Internal,
        AccountKind::Contractor,
        AccountKind::Machine,
    ];
    let mut out: Vec<KindLines> = known
        .into_iter()
        .map(|k| KindLines {
            name: capital(&kind_name(k.code())),
            rules: lines(&super::form::rules_of(Some(rules), k)),
        })
        .collect();
    // A kind of a later version: named, so that nothing proposed stays unseen.
    for (code, r) in &rules.by_kind {
        if AccountKind::from_code(*code).is_none() {
            out.push(KindLines {
                name: capital(&kind_name(*code)),
                rules: lines(r),
            });
        }
    }
    // Rules of a later version: their values cannot be told, their presence can.
    for (kind, r) in out
        .iter_mut()
        .zip(known.iter().map(|k| rules.rules_for(*k)))
    {
        for (key, _) in r.iter().flat_map(|r| &r.unknown) {
            kind.rules.push(RuleLine {
                key: *key,
                name: capital(&rule_name(*key)),
                value: format!("({key})"),
            });
        }
    }
    out
}

/// What an approval request of an organisation policy proposes, to show before signing.
/// `None` for another request.
#[must_use]
pub fn offer_lines(offer: &str) -> Option<Vec<KindLines>> {
    offer_rules(offer).map(|r| policy_lines(&r))
}
