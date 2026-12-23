//! The organisation policy in the server mode (ADR 0086, lot A): the pinned policy locker,
//! the account kind and the rules that apply to this vault, and the operations of
//! `docs/api-locale.md` § 27 that go through the policy locker.
//!
//! - The policy locker is designated by the server (`GetPolicyLocker`) or by an invitation link
//!   version 2, pinned at the first designation and never changed: a different designation is
//!   refused. Its replica is created with the pinned `LockerCreate`, so that no other creation
//!   is ever taken for it.
//! - What applies is computed from the replica of the pinned locker only: the greatest
//!   `AccountPut` of this member and the greatest `OrgPolicy` (`hirzla-access`). Anything else,
//!   no pin, no role there yet or no `OrgPolicy`, gives the rules of a contractor without
//!   policy (§ 1, § 3).
//! - The deadline is judged at the server's estimated time (§ 3.2).

use std::collections::{BTreeMap, BTreeSet};

use hirzla_access::authz::Action;
use hirzla_access::org_policy::{default_rules, AccountKind, OrgRules, Rules};
use hirzla_access::Role;
use hirzla_sync::text::PolicyLockerRef;
use hirzla_sync::wire::SyncState;
use hirzla_vault::model::{Id16, PolicyLockerPin};
use hirzla_vault::Vault;
use zeroize::Zeroizing;

use super::proto::{QuorumAction, QuorumState, ServerCode, ServerReply};
use super::{general, internal, ServerMode, Shared};
use crate::org::proto::{
    AccountInfo, Designation, ALERT_MACHINE_OWNER, ALERT_OTHER_DESIGNATION,
    ALERT_POLICY_OP_ELSEWHERE, ALERT_SECRET_IN_POLICY_LOCKER,
};
use crate::proto::ErrorCode;

/// Name of the policy locker created here (`LockerMetaPut`, changeable afterwards).
const POLICY_LOCKER_NAME: &str = "Politique de l'organisation";

/// What the organisation policy did, for the local log (`docs/api-locale.md` § 27.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Note {
    /// A policy locker was pinned.
    Pinned,
    /// Its fingerprint was confirmed.
    Confirmed,
}

/// What applies to the open vault (ADR 0086 § 1, § 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OrgState {
    /// The pinned policy locker.
    pub designation: Option<Designation>,
    /// The account kind, as published (2 without `AccountPut`, or without a role there).
    pub account_kind: u64,
    /// The deadline.
    pub not_after_ms: Option<u64>,
    /// The rules of the account kind; those of « no policy » when none applies.
    pub rules: Rules,
    /// Whether an `OrgPolicy` was read.
    pub received: bool,
    /// Whether this version reads the policy and the account kind: otherwise the vault is
    /// not opened (§ 3).
    pub readable: bool,
    /// Alerts in force (`docs/api-locale.md` § 27.1), sorted.
    pub alerts: Vec<u64>,
}

impl ServerMode {
    /// What the organisation policy did since the last call.
    pub(crate) fn take_notes(&mut self) -> Vec<Note> {
        std::mem::take(&mut self.notes)
    }

    /// The server's estimated time (ADR 0086 § 3.2): the last `server_time_ms` of `AuthOk`
    /// plus the monotonic time elapsed since; without one in this session of the core, the
    /// greatest of the server time kept in the annex and the wall clock.
    pub(crate) fn estimated_server_time(&self) -> u64 {
        let seen = self.time_seen.lock().ok().and_then(|g| *g);
        if let Some((t, at)) = seen {
            let elapsed = u64::try_from(at.elapsed().as_millis()).unwrap_or(u64::MAX);
            return t.saturating_add(elapsed);
        }
        let kept = self.joined.as_ref().and_then(|j| j.server_time_ms);
        kept.unwrap_or(0).max(self.now())
    }

    /// The pinned policy locker and its replica, if the replica is the one of the pinned
    /// `LockerCreate`.
    fn policy_shared(&self) -> Option<(&PolicyLockerPin, &Shared)> {
        let j = self.joined.as_ref()?;
        let pin = j.info.policy_locker.as_ref()?;
        let s = j
            .lockers
            .get(&pin.locker)
            .filter(|s| s.replica.genesis() == Some(pin.create_op))?;
        Some((pin, s))
    }

    fn designation(&self) -> Result<Option<Designation>, ServerCode> {
        let Some(j) = &self.joined else {
            return Ok(None);
        };
        j.info
            .policy_locker
            .as_ref()
            .map(|p| {
                Ok(Designation {
                    locker: p.locker,
                    fingerprint: p.fingerprint().map_err(internal)?,
                    verified: p.verified,
                })
            })
            .transpose()
    }

    /// What applies to the vault; `None` without a joined server (mode Self: local settings
    /// only, § 3.1).
    pub(crate) fn org_state(&self) -> Result<Option<OrgState>, ServerCode> {
        if self.joined.is_none() {
            return Ok(None);
        }
        let designation = self.designation()?;
        let me = self.device.member_id();
        // The signed state alone decides. A server that refuses the pinned policy locker
        // (`access` false) removes nothing of what this device has verified: it cannot
        // loosen a policy (ADR 0086 § 5).
        let state = self
            .policy_shared()
            .and_then(|(_, s)| s.replica.authorization())
            .map(|a| a.access().state())
            .filter(|st| st.role(&me).is_some());
        let Some(state) = state else {
            // No pin, or no role in the policy locker yet: a contractor without policy.
            return Ok(Some(OrgState {
                designation,
                account_kind: AccountKind::Contractor.code(),
                not_after_ms: None,
                rules: default_rules(),
                received: false,
                readable: true,
                alerts: self.alerts(),
            }));
        };
        let account = state.accounts().get(&me);
        let account_kind = account.map_or(AccountKind::Contractor.code(), |a| a.account_kind);
        let not_after_ms = account.and_then(|a| a.not_after_ms);
        let kind = AccountKind::from_code(account_kind);
        let policy = state.org_policy();
        let readable = kind.is_some() && policy.is_none_or(|p| p.rules.is_readable());
        let rules = match (policy, kind) {
            (Some(p), Some(k)) if readable => {
                p.rules.rules_for(k).cloned().unwrap_or_else(default_rules)
            }
            _ => default_rules(),
        };
        Ok(Some(OrgState {
            designation,
            account_kind,
            not_after_ms,
            rules,
            received: policy.is_some(),
            readable,
            alerts: self.alerts(),
        }))
    }

    /// What this device signals (ADR 0086 § 1, § 2, § 2.1; `docs/api-locale.md` § 27.4): the
    /// operations in cause keep their status, nothing is rejected.
    fn alerts(&self) -> Vec<u64> {
        let mut out = BTreeSet::new();
        if self.other_designation {
            out.insert(ALERT_OTHER_DESIGNATION);
        }
        let Some(j) = &self.joined else {
            return Vec::new();
        };
        let pinned = j.info.policy_locker.as_ref().map(|p| p.locker);
        let machines: BTreeSet<Id16> = self
            .policy_shared()
            .and_then(|(_, s)| s.replica.authorization())
            .map(|a| {
                a.access()
                    .state()
                    .accounts()
                    .iter()
                    .filter(|(_, e)| e.account_kind == AccountKind::Machine.code())
                    .map(|(m, _)| *m)
                    .collect()
            })
            .unwrap_or_default();
        for (id, s) in &j.lockers {
            let Some(a) = s.replica.authorization() else {
                continue;
            };
            let state = a.access().state();
            if Some(*id) == pinned {
                if !s.replica.secrets().is_empty() {
                    out.insert(ALERT_SECRET_IN_POLICY_LOCKER);
                }
            } else if pinned.is_some()
                && (!state.accounts().is_empty() || state.org_policy().is_some())
            {
                out.insert(ALERT_POLICY_OP_ELSEWHERE);
            }
            if state
                .members_with_roles()
                .any(|(m, r)| matches!(r, Role::Owner | Role::Manager) && machines.contains(m))
            {
                out.insert(ALERT_MACHINE_OWNER);
            }
        }
        out.into_iter().collect()
    }

    /// A designation received from the server or an invitation link (ADR 0086 § 2.1, point
    /// 4): pinned if none is, and applied at once; a different one is refused, the pin never
    /// changes. Saves the annex when something changed.
    pub(super) fn note_designation(
        &mut self,
        vault: &Vault,
        designation: Option<PolicyLockerRef>,
    ) -> Result<(), ServerCode> {
        let Some(d) = designation else {
            return Ok(());
        };
        let j = self.joined.as_ref().ok_or(ServerCode::NotJoined)?;
        if let Some(p) = &j.info.policy_locker {
            // Pinned already: the same one changes nothing, another one is refused and
            // signalled (alert 1).
            if (p.locker, p.create_op) != (d.locker, d.create_op) {
                self.other_designation = true;
            }
            return Ok(());
        }
        // A replica already held for that locker must be of the designated creation.
        if let Some(s) = j.lockers.get(&d.locker) {
            if s.replica.genesis().is_some_and(|g| g != d.create_op) {
                self.other_designation = true;
                return Ok(());
            }
        }
        self.pin(vault, d.locker, d.create_op, false)
    }

    /// Pins `locker` as the policy locker, with a replica of that creation.
    fn pin(
        &mut self,
        vault: &Vault,
        locker: Id16,
        create_op: hirzla_vault::model::OpId,
        verified: bool,
    ) -> Result<(), ServerCode> {
        let j = self.joined.as_ref().ok_or(ServerCode::NotJoined)?;
        let trust = Self::trust(&j.info)?;
        let rebuild = match j.lockers.get(&locker) {
            None => Some(Vec::new()),
            Some(s) if s.replica.genesis().is_none() => Some(s.replica.all_ops()),
            Some(_) => None,
        };
        if let Some(ops) = rebuild {
            let mut replica = self.new_replica(locker, Some(create_op), &trust, &j.keylog);
            replica.ingest(ops).map_err(internal)?;
            let j = self.joined.as_mut().ok_or(ServerCode::NotJoined)?;
            if j.lockers.len() >= super::MAX_LOCKERS && !j.lockers.contains_key(&locker) {
                return Err(general(ErrorCode::InvalidInput));
            }
            let (sync, access, stable) = match j.lockers.remove(&locker) {
                Some(s) => (s.sync, s.access, s.stable),
                None => (SyncState::default(), true, BTreeSet::new()),
            };
            j.lockers.insert(
                locker,
                Shared {
                    replica,
                    sync,
                    access,
                    stable,
                },
            );
        }
        let j = self.joined.as_mut().ok_or(ServerCode::NotJoined)?;
        j.info.policy_locker = Some(PolicyLockerPin {
            locker,
            create_op,
            verified,
        });
        self.notes.push(Note::Pinned);
        self.save(vault)
    }

    /// The pinned policy locker, held with a role allowing `action` for this member;
    /// `Unauthorized` otherwise (`docs/api-locale.md` § 27.2).
    fn policy_locker_for(&mut self, action: &Action) -> Result<Id16, ServerCode> {
        let unauthorized = general(ErrorCode::Unauthorized);
        let (pin, _) = self.policy_shared().ok_or(unauthorized)?;
        let locker = pin.locker;
        match self.check(&locker, action) {
            Ok(()) | Err(ServerCode::General(ErrorCode::InvalidInput)) => Ok(locker),
            Err(_) => Err(unauthorized),
        }
    }

    /// `PolicyLockerCreate` (201): a new shared locker, pinned here as the policy locker
    /// (verified: this device made it).
    pub(crate) fn policy_locker_create(
        &mut self,
        vault: &Vault,
    ) -> Result<Designation, ServerCode> {
        if self.joined()?.info.policy_locker.is_some() {
            return Err(general(ErrorCode::Unauthorized));
        }
        let ServerReply::LockerCreated(locker) = self.create_locker(vault, POLICY_LOCKER_NAME)?
        else {
            return Err(general(ErrorCode::Internal));
        };
        let create_op = self
            .joined()?
            .lockers
            .get(&locker)
            .and_then(|s| s.replica.genesis())
            .ok_or(general(ErrorCode::Internal))?;
        self.pin(vault, locker, create_op, true)?;
        self.designation()?.ok_or(general(ErrorCode::Internal))
    }

    /// `PolicyLockerConfirm` (202): the fingerprint read out of band, compared in constant
    /// time.
    pub(crate) fn policy_locker_confirm(
        &mut self,
        vault: &Vault,
        typed: &str,
    ) -> Result<(), ServerCode> {
        let invalid = general(ErrorCode::InvalidInput);
        let typed = super::proto::normalise_fingerprint(typed).ok_or(invalid)?;
        let j = self.joined.as_mut().ok_or(ServerCode::NotJoined)?;
        let pin = j
            .info
            .policy_locker
            .as_mut()
            .ok_or(general(ErrorCode::NotFound))?;
        let expected = pin.fingerprint().map_err(internal)?;
        if !hirzla_crypto::util::constant_time_eq(expected.as_bytes(), typed.as_bytes()) {
            return Err(invalid);
        }
        if !pin.verified {
            pin.verified = true;
            self.notes.push(Note::Confirmed);
            self.save(vault)?;
        }
        Ok(())
    }

    /// The kind of `member` in the pinned policy locker, if it is known here.
    pub(crate) fn account_kind_of(&self, member: &Id16) -> Option<u64> {
        let (_, s) = self.policy_shared()?;
        let a = s.replica.authorization()?;
        a.access()
            .state()
            .accounts()
            .get(member)
            .map(|e| e.account_kind)
    }

    /// `AccountKindSet` (203): the `AccountPut`, then the `Grant` of `Reader` when the member
    /// has no role in the policy locker.
    pub(crate) fn account_kind_set(
        &mut self,
        vault: &Vault,
        member: Id16,
        kind: AccountKind,
        not_after_ms: Option<u64>,
    ) -> Result<(), ServerCode> {
        let locker = self.policy_locker_for(&Action::PutAccount)?;
        self.ensure_writable(&locker)?;
        let mut client = self.session()?;
        self.update_keylog(vault, &mut client)?;
        self.ensure_writable(&locker)?;
        let s = self.shared_mut(&locker)?;
        s.replica
            .account_put(member, kind.code(), not_after_ms)
            .map_err(super::emit_error)?;
        let has_role = s
            .replica
            .authorization()
            .is_some_and(|a| a.access().state().role(&member).is_some());
        self.publish(vault, &mut client, &locker)?;
        let _ = client.bye();
        if !has_role {
            self.grant(vault, locker, member, Role::Reader, None)?;
        }
        Ok(())
    }

    /// `AccountKindList` (204): the accounts with an `AccountPut` or a role in the policy
    /// locker.
    pub(crate) fn account_kind_list(&self) -> Result<Vec<AccountInfo>, ServerCode> {
        let unauthorized = general(ErrorCode::Unauthorized);
        let now = self.estimated_server_time();
        let (_, s) = self.policy_shared().ok_or(unauthorized)?;
        let state = s
            .replica
            .authorization()
            .ok_or(unauthorized)?
            .access()
            .state();
        let mut members: BTreeMap<Id16, AccountInfo> = BTreeMap::new();
        for (m, e) in state.accounts() {
            members.insert(
                *m,
                AccountInfo {
                    member: *m,
                    account_kind: e.account_kind,
                    not_after_ms: e.not_after_ms,
                    name: None,
                    reader: state.role(m).is_some(),
                    expired: e.not_after_ms.is_some_and(|t| now > t),
                },
            );
        }
        for (m, _) in state.members_with_roles() {
            members.entry(*m).or_insert(AccountInfo {
                member: *m,
                account_kind: AccountKind::Contractor.code(),
                not_after_ms: None,
                name: None,
                reader: true,
                expired: false,
            });
        }
        let mut out = Vec::with_capacity(members.len());
        for (m, mut a) in members {
            a.name = self.display_name(&m)?.map(Zeroizing::new);
            out.push(a);
        }
        Ok(out)
    }

    /// `OrgRulesRead` (206): the rules of every account kind, for whoever holds a role in the
    /// policy locker: it already holds the signed operation that carries them.
    pub(crate) fn org_rules(&self) -> Result<Option<OrgRules>, ServerCode> {
        let me = self.device.member_id();
        self.policy_shared()
            .and_then(|(_, s)| s.replica.authorization())
            .map(|a| a.access().state())
            .filter(|st| st.role(&me).is_some())
            .map(|st| st.org_policy().map(|p| p.rules.clone()))
            .ok_or(general(ErrorCode::Unauthorized))
    }

    /// `OrgPolicyPropose` (205): an approval request of action 5 carrying the rules.
    pub(crate) fn org_policy_propose(
        &mut self,
        vault: &Vault,
        rules: OrgRules,
    ) -> Result<QuorumState, ServerCode> {
        let locker = self.policy_locker_for(&Action::PutAccount)?;
        self.prepare_request(
            vault,
            locker,
            QuorumAction::OrgPolicy,
            None,
            None,
            Some(rules),
        )
    }

    /// Synchronises the pinned policy locker alone (`docs/api-locale.md` § 27.4): at the
    /// opening of a vault whose deadline has passed, to read a deadline extended since. No
    /// other locker is touched; the key log is brought up to date first, as at each session.
    pub(crate) fn sync_policy_locker(&mut self, vault: &Vault) -> Result<(), ServerCode> {
        let locker = self
            .policy_shared()
            .map(|(p, _)| p.locker)
            .ok_or(general(ErrorCode::Unauthorized))?;
        let mut client = self.session()?;
        self.update_keylog(vault, &mut client)?;
        let now = (self.clock)();
        let j = self.joined.as_mut().ok_or(ServerCode::NotJoined)?;
        let s = j
            .lockers
            .get_mut(&locker)
            .ok_or(general(ErrorCode::Unauthorized))?;
        let synced = super::sync_locker(&mut client, s, now);
        let _ = client.bye();
        self.save(vault)?;
        synced.map(drop)
    }

    /// Whether `locker` is the pinned policy locker.
    pub(crate) fn is_policy_locker(&self, locker: &Id16) -> bool {
        self.joined
            .as_ref()
            .and_then(|j| j.info.policy_locker.as_ref())
            .is_some_and(|p| p.locker == *locker)
    }
}
