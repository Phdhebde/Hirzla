//! What the core does with the organisation policy (`docs/api-locale.md` § 27.4, ADR 0086):
//! the operations 200 to 206, and the policy applied to the open vault at each opening and
//! after each request to the server.
//!
//! - An expired account or a policy this version cannot read locks the vault at once and
//!   refuses to open it (`AccountExpired`, `PolicyUnreadable`), also to `Unlock` and
//!   `UnlockWithMethod`.
//! - Each setting is the stricter of the local one and the rule; the local setting is never
//!   rewritten (§ 3).

use hirzla_access::org_policy::{
    Rules, RULES_NOT_APPLIED, RULE_AUTO_LOCK_MAX, RULE_CLIPBOARD_CLEAR_MAX,
    RULE_LOCK_ON_SESSION_LOCK, RULE_LOCK_ON_SLEEP,
};
use hirzla_vault::model::Settings;

use super::proto::{Forced, OrgReply, OrgRequest, PolicyView, SettingValue};
use crate::events::{Event, LockReason};
use crate::proto::{ErrorCode, ErrorReply};
use crate::server_mode::proto::ServerCode;
use crate::server_mode::PolicyNote;
use crate::service::Core;

/// Keys of `Rules` that constrain, as a bit set (bit `k` for key `k`): those applied only.
pub(super) fn applied_keys(r: &Rules) -> u16 {
    let set = [
        (1, r.auto_lock_max_s.is_some()),
        (2, r.lock_on_sleep == Some(true)),
        (3, r.lock_on_session_lock == Some(true)),
        (4, r.unlock_methods.is_some()),
        (5, r.clipboard_clear_max_s.is_some()),
        (9, r.cross_vault_copy == Some(false)),
        (10, r.export == Some(false)),
    ];
    set.iter()
        .filter(|(_, on)| *on)
        .fold(0u16, |acc, (k, _)| acc | (1 << k))
}

/// The local settings the rules bring down (§ 27.1, « Réglage imposé »).
pub(super) fn forced(local: &Settings, r: &Rules) -> Vec<Forced> {
    let mut out = Vec::new();
    let auto = if local.auto_lock_s == 0 {
        Settings::default().auto_lock_s
    } else {
        local.auto_lock_s
    };
    if let Some(max) = r.auto_lock_max_s.filter(|m| auto > *m) {
        out.push(Forced {
            key: RULE_AUTO_LOCK_MAX,
            local: SettingValue::Uint(local.auto_lock_s),
            applied: SettingValue::Uint(max),
        });
    }
    if r.lock_on_sleep == Some(true) && !local.lock_on_sleep {
        out.push(Forced {
            key: RULE_LOCK_ON_SLEEP,
            local: SettingValue::Bool(false),
            applied: SettingValue::Bool(true),
        });
    }
    if r.lock_on_session_lock == Some(true) && !local.lock_on_session_lock {
        out.push(Forced {
            key: RULE_LOCK_ON_SESSION_LOCK,
            local: SettingValue::Bool(false),
            applied: SettingValue::Bool(true),
        });
    }
    if let Some(max) = r
        .clipboard_clear_max_s
        .filter(|m| local.clipboard_clear_s > *m)
    {
        out.push(Forced {
            key: RULE_CLIPBOARD_CLEAR_MAX,
            local: SettingValue::Uint(local.clipboard_clear_s),
            applied: SettingValue::Uint(max),
        });
    }
    out
}

impl Core {
    /// Computes the policy of the open vault and applies it: locks and refuses on an expired
    /// account or an unreadable policy, logs what changed. Without a vault, nothing.
    ///
    /// # Errors
    /// `AccountExpired` (with the deadline) or `PolicyUnreadable`; the vault is then locked.
    pub(crate) fn apply_policy(&mut self) -> Result<(), ErrorReply> {
        self.apply_policy_with(false)
    }

    /// [`Core::apply_policy`] at the opening of the vault, the factor verified: a deadline
    /// passed makes the core synchronise the policy locker alone, then judge again
    /// (`docs/api-locale.md` § 27.4, ADR 0086 decision 15). The core answers nothing else
    /// meanwhile: the caller holds it.
    pub(crate) fn apply_policy_at_opening(&mut self) -> Result<(), ErrorReply> {
        self.apply_policy_with(true)
    }

    fn apply_policy_with(&mut self, refresh: bool) -> Result<(), ErrorReply> {
        let Some(server) = self.server() else {
            // Mode Self, or an annex that does not load: local settings only (§ 3.1).
            self.policy = None;
            return Ok(());
        };
        let notes = server.take_notes();
        let state = server.org_state();
        let now = server.estimated_server_time();
        for n in notes {
            self.log.record(match n {
                PolicyNote::Pinned => Event::PolicyLockerPinned,
                PolicyNote::Confirmed => Event::PolicyLockerConfirmed,
            });
        }
        // A state that cannot be computed is not a policy that cannot be read: the server
        // mode is unusable, and the vault stays under its local settings.
        self.policy = state.ok().flatten();
        let Some(p) = &self.policy else {
            return Ok(());
        };
        if !p.readable {
            self.log.record(Event::PolicyUnreadable);
            self.lock(LockReason::Policy);
            return Err(ErrorReply::new(ErrorCode::PolicyUnreadable));
        }
        if let Some(t) = p.not_after_ms.filter(|t| now > *t) {
            if refresh {
                // Best effort: unreachable or refused (the server refuses an expired account),
                // the deadline stands.
                let _ = self.with_server(|vault, server| server.sync_policy_locker(vault));
                return self.apply_policy_with(false);
            }
            self.log.record(Event::AccountExpired);
            self.lock(LockReason::Policy);
            return Err(ErrorReply::with_detail(ErrorCode::AccountExpired, t));
        }
        let alerts = p.alerts.clone();
        for kind in alerts.iter().filter(|k| !self.alerts_logged.contains(k)) {
            self.log.record(Event::OrgAlert { kind: *kind });
        }
        self.alerts_logged = alerts;
        let Some(p) = &self.policy else {
            return Ok(());
        };
        let keys = applied_keys(&p.rules);
        if self.policy_logged != Some(keys) {
            self.policy_logged = Some(keys);
            self.log.record(Event::OrgPolicyApplied { keys });
        }
        Ok(())
    }

    /// The deadline of the account, if the server's estimated time is past it.
    pub(crate) fn deadline_passed(&mut self) -> Option<u64> {
        let t = self.policy.as_ref()?.not_after_ms?;
        let now = self.server()?.estimated_server_time();
        (now > t).then_some(t)
    }

    /// Whether the organisation policy allows the unlock method of `kind` (§ 27.4): the
    /// master password and the recovery kit always.
    pub(crate) fn method_allowed(&self, kind: u8) -> bool {
        self.rules()
            .is_none_or(|r| r.allows_method(u64::from(kind)))
    }

    /// Whether the organisation policy allows the encrypted export of a locker.
    pub(crate) fn export_allowed(&self) -> bool {
        self.rules().is_none_or(|r| r.export != Some(false))
    }

    /// Answers one organisation policy request (`docs/api-locale.md` § 27.2) and logs its
    /// outcome (operation and fixed result name only).
    pub fn handle_org(&mut self, request: OrgRequest) -> Result<OrgReply, ServerCode> {
        let op = request.op();
        let result = self.dispatch_org(request);
        if self.is_unlocked() {
            // A pin, a confirmation or an `AccountPut` of this account changes what applies.
            let _ = self.apply_policy();
        }
        self.log.record(Event::OrgRequest {
            op,
            result: result.as_ref().map_or_else(|c| c.name(), |_| "ok"),
        });
        result
    }

    fn dispatch_org(&mut self, request: OrgRequest) -> Result<OrgReply, ServerCode> {
        let local = self.settings();
        let joined = self.with_server(|_, server| Ok(server.is_joined()))?;
        if !joined {
            // Mode Self: no organisation, no policy (§ 3.1).
            return Err(ServerCode::General(ErrorCode::Unsupported));
        }
        match request {
            OrgRequest::OrgPolicyRead => {
                let view = self.with_server(|_, server| {
                    let state = server
                        .org_state()?
                        .ok_or(ServerCode::General(ErrorCode::Unsupported))?;
                    Ok(PolicyView {
                        forced: forced(&local, &state.rules),
                        not_applied: state
                            .rules
                            .not_applied_keys()
                            .into_iter()
                            .filter(|k| RULES_NOT_APPLIED.contains(k))
                            .collect(),
                        designation: state.designation,
                        account_kind: state.account_kind,
                        not_after_ms: state.not_after_ms,
                        rules: state.rules,
                        received: state.received,
                        alerts: state.alerts,
                    })
                })?;
                Ok(OrgReply::Policy(view))
            }
            OrgRequest::PolicyLockerCreate => self
                .with_server(|vault, server| server.policy_locker_create(vault))
                .map(OrgReply::Created),
            OrgRequest::PolicyLockerConfirm { fingerprint } => self
                .with_server(|vault, server| server.policy_locker_confirm(vault, &fingerprint))
                .map(|()| OrgReply::Done),
            OrgRequest::AccountKindSet {
                member,
                account_kind,
                not_after_ms,
            } => self
                .with_server(|vault, server| {
                    server.account_kind_set(vault, member, account_kind, not_after_ms)
                })
                .map(|()| OrgReply::Done),
            OrgRequest::AccountKindList => self
                .with_server(|_, server| server.account_kind_list())
                .map(OrgReply::Accounts),
            OrgRequest::OrgPolicyPropose { rules } => self
                .with_server(|vault, server| server.org_policy_propose(vault, rules))
                .map(OrgReply::Request),
            OrgRequest::OrgRulesRead => self
                .with_server(|_, server| server.org_rules())
                .map(OrgReply::Rules),
        }
    }
}
