//! The form that proposes an organisation policy: described once, drawn by each interface with
//! its own controls. An `OrgPolicy` replaces the whole policy, so the form always starts from
//! the rules in force for the three account kinds, and the proposal carries the three.

use std::collections::BTreeMap;

use hirzla_core::org::proto::{
    valid_update_source, AccountKind, OrgRules, Rules, UpdateSource, AUTO_LOCK_RANGE,
    CLIPBOARD_RANGE, MAX_UNLOCK_METHODS,
};
use serde::{Deserialize, Serialize};

use super::text::{capital, duration, kept, kind_name, method_name};
use super::Refusal;
use crate::i18n::tr;

/// The account kinds, by the stable name the interfaces exchange.
pub const KINDS: [(&str, AccountKind); 3] = [
    ("internal", AccountKind::Internal),
    ("contractor", AccountKind::Contractor),
    ("machine", AccountKind::Machine),
];

/// Delays offered for the automatic lock, seconds.
const AUTO_LOCK_CHOICES: [u64; 8] = [60, 120, 300, 600, 900, 1800, 3600, 14_400];
/// Delays offered for the clipboard, seconds.
const CLIPBOARD_CHOICES: [u64; 6] = [10, 20, 30, 60, 120, 300];
/// Unlock methods an organisation may leave out: all but the master password (1) and the
/// recovery kit (6), always allowed (ADR 0086 § 3).
const METHOD_CHOICES: [u64; 7] = [2, 3, 4, 5, 7, 8, 9];
/// The methods written in every list, for its reader's sake.
const ALWAYS: [u64; 2] = [1, 6];

/// How a field is filled.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Input {
    /// One of the options.
    Choice,
    /// Any number of the options.
    Set,
    /// A short text.
    Text,
}

/// A value offered.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Choice {
    /// What is sent back.
    pub value: String,
    /// What is shown.
    pub label: String,
}

/// Shows a field only while another one has a value.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct When {
    /// The other field.
    pub field: &'static str,
    /// Its value.
    pub value: &'static str,
}

/// A field of the form.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Entry {
    /// Stable identifier.
    pub id: &'static str,
    /// Label.
    pub label: String,
    /// One more line, under the field.
    pub help: Option<String>,
    /// How it is filled.
    pub input: Input,
    /// The values offered.
    pub options: Vec<Choice>,
    /// The value in force: one item, or any number for [`Input::Set`].
    pub value: Vec<String>,
    /// When it is shown; always if absent.
    pub when: Option<When>,
}

/// The rules of one account kind, to edit.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct KindForm {
    /// Stable name of the kind.
    pub kind: &'static str,
    /// Its name.
    pub name: String,
    /// Its fields.
    pub fields: Vec<Entry>,
    /// Rules in force that this version keeps without a field, in a sentence.
    pub kept: Option<String>,
}

/// The values of one account kind, as the interface sends them back, by field.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct KindValues {
    /// Stable name of the kind.
    pub kind: String,
    /// Values by field. A field left out keeps the rule in force.
    pub values: BTreeMap<String, Vec<String>>,
}

/// The account kind of a stable name.
///
/// # Errors
/// [`Refusal::AccountValue`].
pub fn kind_arg(name: &str) -> Result<AccountKind, Refusal> {
    KINDS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, k)| *k)
        .ok_or(Refusal::AccountValue)
}

/// The stable name of an account kind; `unknown` for one of a later version.
#[must_use]
pub fn kind_tag(code: u64) -> &'static str {
    KINDS
        .iter()
        .find(|(_, k)| k.code() == code)
        .map_or("unknown", |(n, _)| n)
}

/// The rules that apply to `kind` under `policy`: its own, or those in the absence of policy
/// (ADR 0086 § 3).
#[must_use]
pub fn rules_of(policy: Option<&OrgRules>, kind: AccountKind) -> Rules {
    policy
        .and_then(|p| p.rules_for(kind))
        .cloned()
        .unwrap_or_else(|| Rules {
            cross_vault_copy: Some(false),
            ..Rules::default()
        })
}

fn choice(value: impl Into<String>, label: String) -> Choice {
    Choice {
        value: value.into(),
        label,
    }
}

fn entry(id: &'static str, label: &str, options: Vec<Choice>, value: String) -> Entry {
    Entry {
        id,
        label: tr(label),
        help: None,
        input: Input::Choice,
        options,
        value: vec![value],
        when: None,
    }
}

/// A delay: no limit, the delays offered, and the one in force when it is another.
fn delay(id: &'static str, label: &str, offered: &[u64], now: Option<u64>) -> Entry {
    let mut all = offered.to_vec();
    if let Some(s) = now.filter(|s| !all.contains(s)) {
        all.push(s);
        all.sort_unstable();
    }
    let options = std::iter::once(choice("", tr("option.no_limit")))
        .chain(all.iter().map(|s| choice(s.to_string(), duration(*s))))
        .collect();
    entry(
        id,
        label,
        options,
        now.map_or_else(String::new, |s| s.to_string()),
    )
}

/// The value of a switch that is on.
const ON: &str = "1";

fn switch(id: &'static str, label: &str, off: &str, on: &str, now: bool) -> Entry {
    entry(
        id,
        label,
        vec![choice("", tr(off)), choice(ON, tr(on))],
        if now { ON } else { "" }.to_owned(),
    )
}

fn fields(r: &Rules) -> Vec<Entry> {
    let limited = r.unlock_methods.as_ref();
    let mut methods = METHOD_CHOICES.to_vec();
    methods.extend(
        limited
            .into_iter()
            .flatten()
            .filter(|m| !METHOD_CHOICES.contains(m) && !ALWAYS.contains(m)),
    );
    let (source, url) = match &r.update_source {
        None => ("", String::new()),
        Some(UpdateSource::Forbidden) => ("forbidden", String::new()),
        Some(UpdateSource::Imposed(s)) => ("imposed", s.clone()),
    };
    vec![
        delay(
            "auto_lock",
            "field.auto_lock",
            &AUTO_LOCK_CHOICES,
            r.auto_lock_max_s,
        ),
        switch(
            "lock_on_sleep",
            "field.lock_on_sleep",
            "option.local",
            "option.enforced",
            r.lock_on_sleep == Some(true),
        ),
        switch(
            "lock_on_session",
            "field.lock_on_session",
            "option.local",
            "option.enforced",
            r.lock_on_session_lock == Some(true),
        ),
        delay(
            "clipboard",
            "field.clipboard",
            &CLIPBOARD_CHOICES,
            r.clipboard_clear_max_s,
        ),
        switch(
            "unlock_limit",
            "field.unlock_limit",
            "option.all_methods",
            "option.listed_methods",
            limited.is_some(),
        ),
        Entry {
            help: Some(tr("help.unlock_methods")),
            input: Input::Set,
            options: methods
                .iter()
                .map(|m| choice(m.to_string(), capital(&method_name(*m))))
                .collect(),
            value: limited
                .into_iter()
                .flatten()
                .filter(|m| !ALWAYS.contains(m))
                .map(u64::to_string)
                .collect(),
            when: Some(When {
                field: "unlock_limit",
                value: ON,
            }),
            ..entry(
                "unlock_methods",
                "field.unlock_methods",
                Vec::new(),
                String::new(),
            )
        },
        switch(
            "cross_vault_copy",
            "field.cross_vault_copy",
            "option.allowed",
            "option.forbidden",
            r.cross_vault_copy == Some(false),
        ),
        switch(
            "export",
            "field.export",
            "option.allowed",
            "option.forbidden",
            r.export == Some(false),
        ),
        entry(
            "update_source",
            "field.update_source",
            vec![
                choice("", tr("option.local")),
                choice("forbidden", tr("option.forbidden")),
                choice("imposed", tr("option.update_imposed")),
            ],
            source.to_owned(),
        ),
        Entry {
            help: Some(tr("help.update_url")),
            input: Input::Text,
            when: Some(When {
                field: "update_source",
                value: "imposed",
            }),
            ..entry("update_url", "field.update_url", Vec::new(), url)
        },
    ]
}

/// The form filled with the policy in force; without one, with the rules in its absence.
#[must_use]
pub fn form(policy: Option<&OrgRules>) -> Vec<KindForm> {
    KINDS
        .iter()
        .map(|(tag, kind)| {
            let r = rules_of(policy, *kind);
            KindForm {
                kind: tag,
                name: capital(&kind_name(kind.code())),
                fields: fields(&r),
                kept: kept(&r.not_applied_keys()),
            }
        })
        .collect()
}

/// The single value of a choice or of a text.
fn one(values: &[String]) -> Result<&str, Refusal> {
    match values {
        [v] => Ok(v.as_str()),
        _ => Err(Refusal::PolicyValue),
    }
}

fn delay_value(
    values: &[String],
    range: &std::ops::RangeInclusive<u64>,
) -> Result<Option<u64>, Refusal> {
    match one(values)? {
        "" => Ok(None),
        v => v
            .parse()
            .ok()
            .filter(|s| range.contains(s))
            .map(Some)
            .ok_or(Refusal::PolicyValue),
    }
}

fn switch_value(values: &[String]) -> Result<bool, Refusal> {
    match one(values)? {
        "" => Ok(false),
        ON => Ok(true),
        _ => Err(Refusal::PolicyValue),
    }
}

fn methods_value(values: &[String]) -> Result<Vec<u64>, Refusal> {
    let mut out = ALWAYS.to_vec();
    for v in values {
        out.push(v.parse().map_err(|_| Refusal::PolicyValue)?);
    }
    out.sort_unstable();
    out.dedup();
    if out.len() > MAX_UNLOCK_METHODS {
        return Err(Refusal::PolicyValue);
    }
    Ok(out)
}

/// `r` changed by the values of the form. What the form has no field for stays as it is.
fn apply(r: &mut Rules, values: &BTreeMap<String, Vec<String>>) -> Result<(), Refusal> {
    let mut limit = r.unlock_methods.is_some();
    let mut methods = r.unlock_methods.clone();
    let mut source = match &r.update_source {
        None => String::new(),
        Some(UpdateSource::Forbidden) => "forbidden".to_owned(),
        Some(UpdateSource::Imposed(_)) => "imposed".to_owned(),
    };
    let mut url = match &r.update_source {
        Some(UpdateSource::Imposed(s)) => s.clone(),
        _ => String::new(),
    };
    for (field, v) in values {
        match field.as_str() {
            "auto_lock" => r.auto_lock_max_s = delay_value(v, &AUTO_LOCK_RANGE)?,
            "clipboard" => r.clipboard_clear_max_s = delay_value(v, &CLIPBOARD_RANGE)?,
            "lock_on_sleep" => r.lock_on_sleep = switch_value(v)?.then_some(true),
            "lock_on_session" => r.lock_on_session_lock = switch_value(v)?.then_some(true),
            "unlock_limit" => limit = switch_value(v)?,
            "unlock_methods" => methods = Some(methods_value(v)?),
            // Written out in both cases: the absence of the key means « allowed » once a
            // policy names the kind, and « forbidden » before.
            "cross_vault_copy" => r.cross_vault_copy = Some(!switch_value(v)?),
            "export" => r.export = switch_value(v)?.then_some(false),
            "update_source" => source = one(v)?.to_owned(),
            "update_url" => url = one(v)?.trim().to_owned(),
            _ => return Err(Refusal::PolicyValue),
        }
    }
    r.unlock_methods = if limit {
        Some(methods.unwrap_or_else(|| ALWAYS.to_vec()))
    } else {
        None
    };
    r.update_source = match source.as_str() {
        "" => None,
        "forbidden" => Some(UpdateSource::Forbidden),
        "imposed" if valid_update_source(&url) => Some(UpdateSource::Imposed(url)),
        "imposed" => return Err(Refusal::UpdateUrl),
        _ => return Err(Refusal::PolicyValue),
    };
    Ok(())
}

/// The policy to propose: the rules in force for the three kinds, changed by the form.
///
/// # Errors
/// [`Refusal`].
pub fn rules_from(policy: Option<&OrgRules>, sent: &[KindValues]) -> Result<OrgRules, Refusal> {
    let mut by_kind = BTreeMap::new();
    for (tag, kind) in KINDS {
        let mut r = rules_of(policy, kind);
        for v in sent.iter().filter(|v| v.kind == tag) {
            apply(&mut r, &v.values)?;
        }
        by_kind.insert(kind.code(), r);
    }
    if sent.iter().any(|v| kind_arg(&v.kind).is_err()) {
        return Err(Refusal::PolicyValue);
    }
    Ok(OrgRules { by_kind })
}
