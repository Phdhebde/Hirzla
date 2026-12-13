//! The organisation policy (local API version 18, `docs/api-locale.md` § 27, ADR 0086): the
//! policy applied to this vault, the policy locker, the kinds of the accounts.

use hirzla_core::client::Client;
use hirzla_core::org::proto::{
    AccountInfo, AccountKind, Designation, OrgReply, OrgRequest, PolicyView, Rules, SettingValue,
    UpdateSource, RULE_APPROVAL, RULE_APPROVER_DISTINCT, RULE_AUTO_LOCK_MAX,
    RULE_CLIPBOARD_CLEAR_MAX, RULE_CROSS_VAULT_COPY, RULE_EXPORT, RULE_GRACE_MAX,
    RULE_LOCK_ON_SESSION_LOCK, RULE_LOCK_ON_SLEEP, RULE_UNLOCK_METHODS, RULE_UPDATE_SOURCE,
};
use hirzla_core::proto::ErrorCode;
use hirzla_core::server_mode::proto::{QuorumAction, ServerCode};

use crate::args::OrgCommand;
use crate::server::{bad_reply, grouped, member_arg, note, server_message};
use crate::{client_message, hex, methods, say, selfmode, Session};

/// The name of a rule key (`Rules`, ADR 0086 § 3).
fn rule_label(key: u64) -> String {
    match key {
        RULE_AUTO_LOCK_MAX => tr!("rule.auto_lock"),
        RULE_LOCK_ON_SLEEP => tr!("rule.lock_on_sleep"),
        RULE_LOCK_ON_SESSION_LOCK => tr!("rule.lock_on_session"),
        RULE_UNLOCK_METHODS => tr!("rule.unlock_methods"),
        RULE_CLIPBOARD_CLEAR_MAX => tr!("rule.clipboard"),
        RULE_APPROVAL => tr!("rule.approval"),
        RULE_APPROVER_DISTINCT => tr!("rule.approver_distinct"),
        RULE_GRACE_MAX => tr!("rule.grace"),
        RULE_CROSS_VAULT_COPY => tr!("rule.cross_vault_copy"),
        RULE_EXPORT => tr!("rule.export"),
        RULE_UPDATE_SOURCE => tr!("rule.update_source"),
        _ => tr!("rule.unknown"),
    }
}

pub(crate) fn kind_name(code: u64) -> String {
    match AccountKind::from_code(code) {
        Some(AccountKind::Internal) => tr!("kind.internal"),
        Some(AccountKind::Contractor) => tr!("kind.contractor"),
        Some(AccountKind::Machine) => tr!("kind.machine"),
        None => tr!("kind.unknown", code = code),
    }
}

fn kind_arg(typed: &str) -> Result<AccountKind, String> {
    match typed {
        "interne" => Ok(AccountKind::Internal),
        "prestataire" => Ok(AccountKind::Contractor),
        "machine" => Ok(AccountKind::Machine),
        _ => Err(tr!("org.unknown_kind", kind = typed)),
    }
}

/// Days since 1970-01-01 of a civil date (proleptic Gregorian), the inverse of
/// [`selfmode::date`].
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `--echeance`: `AAAA-MM-JJ` (the end of that day, UTC) or `AAAA-MM-JJTHH:MMZ`.
pub(crate) fn deadline_arg(typed: &str) -> Result<u64, String> {
    let bad = || tr!("org.bad_deadline", deadline = typed);
    let (day, time) = match typed.split_once('T') {
        Some((d, t)) => (d, Some(t.strip_suffix('Z').ok_or_else(bad)?)),
        None => (typed, None),
    };
    let num = |s: &str, len: usize| -> Result<i64, String> {
        if s.len() != len || !s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(bad());
        }
        s.parse().map_err(|_| bad())
    };
    let mut parts = day.split('-');
    let (Some(y), Some(m), Some(d), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(bad());
    };
    let (y, m, d) = (num(y, 4)?, num(m, 2)?, num(d, 2)?);
    if !(1970..=9999).contains(&y) || !(1..=12).contains(&m) || d < 1 {
        return Err(bad());
    }
    let days = days_from_civil(y, m, d);
    // The day must exist: it comes back the same.
    if days_from_civil(y, m, 1) + d - 1 != days || d > 31 {
        return Err(bad());
    }
    let next_month = if m == 12 {
        days_from_civil(y + 1, 1, 1)
    } else {
        days_from_civil(y, m + 1, 1)
    };
    if days >= next_month {
        return Err(bad());
    }
    let ms = match time {
        None => (days + 1) * 86_400_000 - 1,
        Some(t) => {
            let (h, min) = t.split_once(':').ok_or_else(bad)?;
            let (h, min) = (num(h, 2)?, num(min, 2)?);
            if h > 23 || min > 59 {
                return Err(bad());
            }
            days * 86_400_000 + (h * 60 + min) * 60_000
        }
    };
    u64::try_from(ms).map_err(|_| bad())
}

fn org_message(command: &OrgCommand, code: ServerCode) -> String {
    match (command, code) {
        (_, ServerCode::General(ErrorCode::UnsupportedVersion | ErrorCode::UnknownOperation)) => {
            tr!("org.old_core")
        }
        (_, ServerCode::General(ErrorCode::Unsupported)) => tr!("org.no_server"),
        (OrgCommand::CreatePolicyLocker, ServerCode::General(ErrorCode::Unauthorized)) => {
            tr!("org.already_pinned")
        }
        (_, ServerCode::General(ErrorCode::Unauthorized)) => tr!("org.owners_only"),
        (OrgCommand::Confirm { .. }, ServerCode::General(ErrorCode::InvalidInput)) => {
            tr!("org.fingerprint_mismatch")
        }
        (OrgCommand::Confirm { .. }, ServerCode::General(ErrorCode::NotFound)) => {
            tr!("org.none_pinned_sync")
        }
        (OrgCommand::Kind { .. }, ServerCode::General(ErrorCode::InvalidInput)) => {
            tr!("org.deadline_kind")
        }
        (_, code) => server_message(code),
    }
}

fn call(c: &mut Client, command: &OrgCommand, request: &OrgRequest) -> Result<OrgReply, String> {
    match c.call_org(request) {
        Ok(Ok(r)) => Ok(r),
        Ok(Err(code)) => Err(org_message(command, code)),
        Err(e) => Err(client_message(&e)),
    }
}

fn designation_line(d: &Designation) -> String {
    if d.verified {
        tr!(
            "org.designation_confirmed",
            id = hex(&d.locker[..4]),
            fingerprint = grouped(&d.fingerprint)
        )
    } else {
        tr!(
            "org.designation_unconfirmed",
            id = hex(&d.locker[..4]),
            fingerprint = grouped(&d.fingerprint)
        )
    }
}

fn seconds(s: u64) -> String {
    tr!("org.seconds_max", s = s)
}

fn switch(on: bool) -> String {
    if on {
        tr!("org.lock_enforced")
    } else {
        tr!("org.left_local")
    }
}

/// One line per rule that is set.
fn rule_lines(r: &Rules) -> Vec<String> {
    let mut out = Vec::new();
    let mut line = |key: u64, value: String| {
        out.push(format!(
            "  {}",
            tr!("org.rule_line", rule = rule_label(key), value = value)
        ));
    };
    if let Some(s) = r.auto_lock_max_s {
        line(RULE_AUTO_LOCK_MAX, seconds(s));
    }
    if let Some(b) = r.lock_on_sleep {
        line(RULE_LOCK_ON_SLEEP, switch(b));
    }
    if let Some(b) = r.lock_on_session_lock {
        line(RULE_LOCK_ON_SESSION_LOCK, switch(b));
    }
    if let Some(m) = &r.unlock_methods {
        let names: Vec<String> = m
            .iter()
            .map(|k| u8::try_from(*k).map_or_else(|_| tr!("method.unknown"), methods::kind_label))
            .collect();
        line(
            RULE_UNLOCK_METHODS,
            tr!("org.methods_allowed", names = names.join(", ")),
        );
    }
    if let Some(s) = r.clipboard_clear_max_s {
        line(RULE_CLIPBOARD_CLEAR_MAX, seconds(s));
    }
    if let Some(a) = r.approval {
        line(
            RULE_APPROVAL,
            if a == 0 {
                tr!("word.no")
            } else {
                tr!("word.yes")
            },
        );
    }
    if let Some(b) = r.approver_distinct {
        line(
            RULE_APPROVER_DISTINCT,
            if b { tr!("word.yes") } else { tr!("word.no") },
        );
    }
    if let Some(s) = r.grace_max_s {
        line(RULE_GRACE_MAX, seconds(s));
    }
    if let Some(b) = r.cross_vault_copy {
        line(
            RULE_CROSS_VAULT_COPY,
            if b {
                tr!("org.copy_allowed")
            } else {
                tr!("org.copy_forbidden")
            },
        );
    }
    if let Some(b) = r.export {
        line(
            RULE_EXPORT,
            if b {
                tr!("org.export_allowed")
            } else {
                tr!("org.export_forbidden")
            },
        );
    }
    match &r.update_source {
        Some(UpdateSource::Forbidden) => line(RULE_UPDATE_SOURCE, tr!("org.update_forbidden")),
        Some(UpdateSource::Imposed(s)) => {
            line(RULE_UPDATE_SOURCE, tr!("org.update_imposed", source = s))
        }
        None => {}
    }
    out
}

fn setting(v: SettingValue) -> String {
    match v {
        SettingValue::Uint(s) => format!("{s} s"),
        SettingValue::Bool(true) => tr!("word.yes"),
        SettingValue::Bool(false) => tr!("word.no"),
    }
}

fn policy_lines(v: &PolicyView) -> Vec<String> {
    let mut out = vec![tr!("org.account_kind", kind = kind_name(v.account_kind))];
    if let Some(t) = v.not_after_ms {
        out.push(tr!("org.deadline", date = selfmode::date(t)));
    }
    out.push(
        v.designation
            .as_ref()
            .map_or_else(|| tr!("org.no_designation"), designation_line),
    );
    if !v.received {
        out.push(tr!("org.no_policy"));
    }
    let rules = rule_lines(&v.rules);
    if rules.is_empty() {
        out.push(tr!("org.rules_none"));
    } else {
        out.push(tr!("org.rules"));
        out.extend(rules);
    }
    if !v.forced.is_empty() {
        out.push(tr!("org.forced"));
        for f in &v.forced {
            out.push(format!(
                "  {}",
                tr!(
                    "org.forced_line",
                    rule = rule_label(f.key),
                    local = setting(f.local),
                    applied = setting(f.applied)
                )
            ));
        }
    }
    if !v.not_applied.is_empty() {
        let names: Vec<String> = v.not_applied.iter().map(|k| rule_label(*k)).collect();
        out.push(tr!("org.not_applied", names = names.join(", ")));
    }
    if !v.alerts.is_empty() {
        out.push(tr!("org.alerts"));
        out.extend(v.alerts.iter().map(|a| format!("  {}", alert_text(*a))));
    }
    out
}

/// An alert of § 27.1, in the language of the interface.
fn alert_text(code: u64) -> String {
    match code {
        1 => tr!("org.alert_designation"),
        2 => tr!("org.alert_elsewhere"),
        3 => tr!("org.alert_secret"),
        4 => tr!("org.alert_machine"),
        n => tr!("org.alert_unknown", n = n),
    }
}

fn account_line(a: &AccountInfo) -> String {
    let mut line = format!("{}  {}", hex(&a.member), kind_name(a.account_kind));
    if let Some(t) = a.not_after_ms {
        line.push_str(&format!("  {}", tr!("org.until", date = selfmode::date(t))));
    }
    if let Some(n) = &a.name {
        line.push_str(&format!("  {}", tr!("org.quoted_name", name = n.as_str())));
    }
    if !a.reader {
        line.push_str(&format!("  ({})", tr!("org.not_reader")));
    }
    if a.expired {
        line.push_str(&format!("  ({})", tr!("org.expired")));
    }
    line
}

pub fn run(session: &Session, command: &OrgCommand) -> Result<(), String> {
    let mut c = session.connect(false)?;
    match command {
        OrgCommand::Policy => {
            let OrgReply::Policy(v) = call(&mut c, command, &OrgRequest::OrgPolicyRead)? else {
                return bad_reply();
            };
            for l in policy_lines(&v) {
                say(&l);
            }
        }
        OrgCommand::CreatePolicyLocker => {
            let OrgReply::Created(d) = call(&mut c, command, &OrgRequest::PolicyLockerCreate)?
            else {
                return bad_reply();
            };
            note(&tr!("org.created", id = hex(&d.locker[..4])));
            say(&format!("{} {}", hex(&d.locker), grouped(&d.fingerprint)));
        }
        OrgCommand::Confirm { fingerprint } => {
            call(
                &mut c,
                command,
                &OrgRequest::PolicyLockerConfirm {
                    fingerprint: fingerprint.clone(),
                },
            )?;
            say(&tr!("org.confirmed"));
        }
        OrgCommand::Accounts => {
            let OrgReply::Accounts(list) = call(&mut c, command, &OrgRequest::AccountKindList)?
            else {
                return bad_reply();
            };
            if list.is_empty() {
                say(&tr!("org.no_accounts"));
            }
            for a in &list {
                say(&account_line(a));
            }
        }
        OrgCommand::Propose { file } => {
            let rules = read_rules(file)?;
            let OrgReply::Request(q) =
                call(&mut c, command, &OrgRequest::OrgPolicyPropose { rules })?
            else {
                return bad_reply();
            };
            if q.action != QuorumAction::OrgPolicy {
                return bad_reply();
            }
            note(&trn!(
                "org.proposed",
                q.required.saturating_sub(1),
                id = hex(&q.request[..4])
            ));
            say(&q.offer);
        }
        OrgCommand::Kind {
            member,
            kind,
            deadline,
        } => {
            let member = member_arg(member)?;
            let account_kind = kind_arg(kind)?;
            let not_after_ms = deadline.as_deref().map(deadline_arg).transpose()?;
            if account_kind == AccountKind::Internal && not_after_ms.is_some() {
                return Err(tr!("org.internal_no_deadline"));
            }
            call(
                &mut c,
                command,
                &OrgRequest::AccountKindSet {
                    member,
                    account_kind,
                    not_after_ms,
                },
            )?;
            say(&match not_after_ms {
                Some(t) => tr!(
                    "org.kind_set_until",
                    id = hex(&member[..4]),
                    kind = kind_name(account_kind.code()),
                    date = selfmode::date(t)
                ),
                None => tr!(
                    "org.kind_set",
                    id = hex(&member[..4]),
                    kind = kind_name(account_kind.code())
                ),
            });
        }
    }
    Ok(())
}

/// Reads the rules of `hirzla organisation proposer FICHIER`.
fn read_rules(path: &std::path::Path) -> Result<hirzla_core::org::proto::OrgRules, String> {
    use std::io::Read;
    let shown = path.display();
    let mut text = String::new();
    std::fs::File::open(path)
        .map_err(|_| tr!("self.cannot_read", path = shown))?
        .take(crate::policy_file::MAX_FILE + 1)
        .read_to_string(&mut text)
        .map_err(|_| tr!("org.not_utf8", path = shown))?;
    if text.len() as u64 > crate::policy_file::MAX_FILE {
        return Err(tr!("org.file_too_large", path = shown));
    }
    crate::policy_file::parse(&text).map_err(|e| format!("{shown}, {e}"))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn deadlines_are_read_in_utc() {
        // 2027-06-30: the end of that day.
        let end = deadline_arg("2027-06-30").unwrap();
        assert_eq!(selfmode::date(end), "2027-06-30 23:59 UTC");
        assert_eq!(end % 86_400_000, 86_399_999);
        let t = deadline_arg("2027-06-30T08:15Z").unwrap();
        assert_eq!(selfmode::date(t), "2027-06-30 08:15 UTC");
        assert_eq!(deadline_arg("1970-01-01T00:00Z"), Ok(0));
        assert_eq!(
            selfmode::date(deadline_arg("2028-02-29").unwrap()),
            "2028-02-29 23:59 UTC"
        );
        for bad in [
            "",
            "2027-6-30",
            "2027-02-29",
            "2027-04-31",
            "2027-13-01",
            "2027-00-10",
            "2027-06-00",
            "1969-12-31",
            "2027-06-30T08:15",
            "2027-06-30T24:00Z",
            "2027-06-30T08:60Z",
            "2027-06-30 08:15",
            "2027-06-30-01",
            "+027-06-30",
        ] {
            assert!(deadline_arg(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn kinds_by_name() {
        assert_eq!(kind_arg("interne"), Ok(AccountKind::Internal));
        assert_eq!(kind_arg("prestataire"), Ok(AccountKind::Contractor));
        assert_eq!(kind_arg("machine"), Ok(AccountKind::Machine));
        assert!(kind_arg("admin").is_err());
        assert_eq!(kind_name(9), "type inconnu (9)");
    }
}
