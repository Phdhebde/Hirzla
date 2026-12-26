//! What the core does with a transfer request (`docs/api-locale.md` § 30, ADR 0103): it
//! copies secrets into another locker, then puts the originals in the trash. The order makes
//! a failure leave a secret in both lockers, never in none.

use std::collections::{BTreeMap, BTreeSet};

use hirzla_vault::model::Id16;
use hirzla_vault::secret::{
    Field, FieldValue, IndexEntry, SecretBody, SecretEdit, SecretLink, SecretState, SecretType,
    SecretWrites,
};

use super::proto::{ApprovedReader, Outcome, Reader, Target, TransferReply, TransferRequest};
use crate::events::Event;
use crate::folders::service::wire_folders;
use crate::proto::{ErrorCode, ErrorReply};
use crate::server_mode::proto::ServerCode;
use crate::service::{by_name, vault_error, Core};

fn general(c: ErrorCode) -> ServerCode {
    ServerCode::General(c)
}

fn code(e: ErrorReply) -> ServerCode {
    ServerCode::General(e.code)
}

/// A copy written in a shared locker, whose original waits for the server.
struct Pending {
    /// Rank in the results.
    rank: usize,
    secret: Id16,
    secret_type: SecretType,
    copy: Id16,
    /// The writes the copy was made from.
    writes: SecretWrites,
}

impl Core {
    /// Answers one transfer request and logs its outcome (operation, result and counts only).
    ///
    /// # Errors
    /// The refusal of the whole request: nothing was written then.
    pub fn handle_transfer(
        &mut self,
        request: TransferRequest,
    ) -> Result<TransferReply, ServerCode> {
        let op = request.op();
        let result = match request {
            TransferRequest::Transfer {
                from,
                secrets,
                to,
                folder,
                approved,
            } => self.transfer(from, &secrets, to, folder, &approved),
            TransferRequest::Preview { from, secrets } => self.preview(from, &secrets),
        };
        // What a synchronisation brought may change the policy, the kind or the deadline.
        if self.is_unlocked() {
            let _ = self.apply_policy();
        }
        let (mut moved, mut kept, mut refused) = (0, 0, 0);
        if let Ok(TransferReply::Transferred { results, .. }) = &result {
            for (_, o) in results {
                match o {
                    Outcome::Moved { .. } => moved += 1,
                    Outcome::Kept { .. } => kept += 1,
                    Outcome::Refused(_) => refused += 1,
                }
            }
        }
        self.log.record(Event::TransferRequest {
            op,
            result: result.as_ref().map_or_else(|c| c.name(), |_| "ok"),
            moved,
            kept,
            refused,
        });
        result
    }

    /// The index entries of a locker this device holds, or `NotFound`.
    fn entries_of(&mut self, locker: &Id16) -> Result<Vec<IndexEntry>, ServerCode> {
        if self.is_shared(locker) {
            return Ok(self.server().map(|s| s.entries(locker)).unwrap_or_default());
        }
        self.vault()
            .map_err(code)?
            .list(*locker)
            .map_err(|e| code(vault_error(e)))
    }

    /// Whether the member may write `secret`, or create one, in `locker`.
    fn may_write(&mut self, locker: &Id16, secret: Option<Id16>) -> bool {
        !self.is_shared(locker)
            || self
                .server()
                .is_some_and(|s| s.may_write(locker, secret).unwrap_or(false))
    }

    /// Why nothing may go from `from` to `to`, if so (§ 30.2, point 1).
    fn target_refusal(&mut self, from: &Id16, to: &Id16) -> Option<ServerCode> {
        if !self.may_write(to, None) {
            return Some(ServerCode::Forbidden);
        }
        if self.is_shared(from) && !self.is_shared(to) && !self.export_allowed() {
            return Some(general(ErrorCode::PolicyEnforced));
        }
        None
    }

    /// An active secret this member may take out of `from`, or why not (§ 30.2, point 2).
    fn movable(&mut self, from: &Id16, secret: &Id16) -> Result<SecretBody, ServerCode> {
        let body = self
            .secret_body(from, secret)
            .map_err(code)?
            .filter(|b| b.state.0 != SecretState::Purged)
            .ok_or(general(ErrorCode::NotFound))?;
        if !self.may_write(from, Some(*secret)) {
            return Err(ServerCode::Forbidden);
        }
        if body.state.0 != SecretState::Active {
            return Err(general(ErrorCode::InvalidInput));
        }
        Ok(body)
    }

    fn transfer(
        &mut self,
        from: Id16,
        secrets: &[Id16],
        to: Id16,
        folder: Option<Id16>,
        approved: &[ApprovedReader],
    ) -> Result<TransferReply, ServerCode> {
        self.vault().map_err(code)?;
        self.check_transfer(&from, &to, folder)?;
        let to_shared = self.is_shared(&to);
        if to_shared {
            // Rights are judged on what the server says now (§ 30.2, point 5).
            self.with_server(|vault, server| server.sync_now(vault))?;
            self.apply_policy().map_err(code)?;
            self.check_transfer(&from, &to, folder)?;
            // So is who gains access: only those the user accepted (§ 30.2, point 1).
            let (gains, _) = self.reader_changes(&from, &to);
            if !gains.iter().all(|r| approved.iter().any(|a| a.covers(r))) {
                return Err(ServerCode::ReadersChanged);
            }
        }
        let results = if to_shared {
            self.transfer_to_shared(&from, secrets, &to, folder)
        } else {
            secrets
                .iter()
                .map(|s| (*s, self.transfer_to_vault(&from, *s, &to, folder)))
                .collect()
        };
        let moved: BTreeMap<Id16, Id16> = results
            .iter()
            .filter_map(|(s, o)| match o {
                Outcome::Moved { id } => Some((*s, *id)),
                _ => None,
            })
            .collect();
        let (links_left, relinked) = self.relink(&from, &to, &moved);
        if to_shared && (relinked || (!moved.is_empty() && self.is_shared(&from))) {
            // Best effort: what does not leave now leaves at the next synchronisation.
            let _ = self.with_server(|vault, server| server.sync_now(vault));
        }
        Ok(TransferReply::Transferred {
            results,
            links_left,
        })
    }

    /// The refusals of a whole request.
    fn check_transfer(
        &mut self,
        from: &Id16,
        to: &Id16,
        folder: Option<Id16>,
    ) -> Result<(), ServerCode> {
        if from == to {
            return Err(general(ErrorCode::InvalidInput));
        }
        self.entries_of(from)?;
        self.entries_of(to)?;
        if let Some(c) = self.target_refusal(from, to) {
            return Err(c);
        }
        self.put_in_folder(to, folder, &mut SecretEdit::default())
            .map_err(general)
    }

    /// Puts the original of a copied secret in the trash.
    fn trash_original(
        &mut self,
        from: &Id16,
        secret: Id16,
        secret_type: SecretType,
    ) -> Result<(), ServerCode> {
        if !self.is_shared(from) {
            return self
                .vault()
                .map_err(code)?
                .trash_secret(*from, secret)
                .map_err(|e| code(vault_error(e)));
        }
        let edit = SecretEdit {
            state: Some(SecretState::Trash),
            ..SecretEdit::default()
        };
        self.write_shared(from, Some(secret), secret_type, edit)
            .map(drop)
            .map_err(code)
    }

    /// Moves one secret to a locker of the vault (§ 30.2, point 4).
    fn transfer_to_vault(
        &mut self,
        from: &Id16,
        secret: Id16,
        to: &Id16,
        folder: Option<Id16>,
    ) -> Outcome {
        let copied = self
            .movable(from, &secret)
            .and_then(|body| self.copy_to_vault(from, &body, to, folder));
        match copied {
            Err(c) => Outcome::Refused(c),
            Ok((id, secret_type)) => match self.trash_original(from, secret, secret_type) {
                Ok(()) => Outcome::Moved { id },
                Err(c) => Outcome::Kept { id, code: Some(c) },
            },
        }
    }

    fn copy_to_vault(
        &mut self,
        from: &Id16,
        body: &SecretBody,
        to: &Id16,
        folder: Option<Id16>,
    ) -> Result<(Id16, SecretType), ServerCode> {
        let id = if self.is_shared(from) {
            self.copy_edited(body, to, folder)?
        } else {
            self.vault()
                .map_err(code)?
                .copy_secret(*from, body.secret_id, *to, folder)
                .map_err(|e| code(vault_error(e)))?
        };
        Ok((id, body.secret_type))
    }

    /// Writes the copy of a secret without attachment, when one of the lockers is shared.
    fn copy_edited(
        &mut self,
        body: &SecretBody,
        to: &Id16,
        folder: Option<Id16>,
    ) -> Result<Id16, ServerCode> {
        if !body.attachments().is_empty() {
            return Err(general(ErrorCode::Unsupported));
        }
        let mut edit = body.copy_edit();
        self.put_in_folder(to, folder, &mut edit).map_err(general)?;
        self.create_in(*to, body.secret_type, edit).map_err(general)
    }

    /// Moves secrets to a shared locker (§ 30.2, point 5): every copy, one synchronisation,
    /// then the trash of the originals whose copy the server took.
    fn transfer_to_shared(
        &mut self,
        from: &Id16,
        secrets: &[Id16],
        to: &Id16,
        folder: Option<Id16>,
    ) -> Vec<(Id16, Outcome)> {
        let mut results = Vec::with_capacity(secrets.len());
        let mut pending = Vec::new();
        for secret in secrets {
            let copied = self
                .movable(from, secret)
                .and_then(|body| Ok((self.copy_edited(&body, to, folder)?, body)));
            let outcome = match copied {
                Err(c) => Outcome::Refused(c),
                Ok((copy, body)) => {
                    pending.push(Pending {
                        rank: results.len(),
                        secret: *secret,
                        secret_type: body.secret_type,
                        copy,
                        writes: body.writes(),
                    });
                    // Until the server confirms the copy.
                    Outcome::Kept {
                        id: copy,
                        code: None,
                    }
                }
            };
            results.push((*secret, outcome));
        }
        if pending.is_empty() {
            return results;
        }
        // A failure may concern another locker: each copy is judged on its own state.
        let synced = self.with_server(|vault, server| server.sync_now(vault));
        let unconfirmed = synced.err().unwrap_or(ServerCode::Forbidden);
        let copies: Vec<Id16> = pending.iter().map(|p| p.copy).collect();
        let confirmed: BTreeSet<Id16> = self
            .server()
            .map(|s| s.confirmed(to, &copies))
            .unwrap_or_default();
        for p in pending {
            let outcome = if confirmed.contains(&p.copy) {
                self.finish(from, &p)
            } else {
                Outcome::Kept {
                    id: p.copy,
                    code: Some(unconfirmed),
                }
            };
            if let Some(r) = results.get_mut(p.rank) {
                r.1 = outcome;
            }
        }
        results
    }

    /// The original of a confirmed copy: in the trash, unless it changed meanwhile.
    fn finish(&mut self, from: &Id16, p: &Pending) -> Outcome {
        let same = match self.secret_body(from, &p.secret) {
            Ok(body) => body.is_some_and(|b| b.writes() == p.writes),
            Err(e) => {
                return Outcome::Kept {
                    id: p.copy,
                    code: Some(code(e)),
                }
            }
        };
        if !same {
            return Outcome::Kept {
                id: p.copy,
                code: None,
            };
        }
        match self.trash_original(from, p.secret, p.secret_type) {
            Ok(()) => Outcome::Moved { id: p.copy },
            Err(c) => Outcome::Kept {
                id: p.copy,
                code: Some(c),
            },
        }
    }

    /// Points the active connections linked to a moved secret to its new place (§ 30.2,
    /// point 7). Returns how many could not be written, and whether a shared locker changed.
    fn relink(&mut self, from: &Id16, to: &Id16, moved: &BTreeMap<Id16, Id16>) -> (u64, bool) {
        if moved.is_empty() {
            return (0, false);
        }
        let mut lockers: Vec<Id16> = self
            .vault()
            .map(|v| v.lockers().iter().map(|l| l.id).collect())
            .unwrap_or_default();
        if let Some(server) = self.server() {
            lockers.extend(server.lockers().into_iter().map(|(id, _)| id));
        }
        let (mut left, mut shared_changed) = (0, false);
        for locker in lockers {
            let connections: Vec<Id16> = self
                .entries_of(&locker)
                .unwrap_or_default()
                .iter()
                .filter(|e| e.state == SecretState::Active && e.secret_type.is_connection())
                .map(|e| e.secret_id)
                .collect();
            for id in connections {
                let Ok(Some(body)) = self.secret_body(&locker, &id) else {
                    continue;
                };
                let set: Vec<(Field, FieldValue)> = [Field::SshKeyLink, Field::Jump]
                    .into_iter()
                    .filter_map(|f| match body.fields.get(&f).map(|e| &e.value) {
                        Some(FieldValue::Link(l)) if l.locker == *from => {
                            let secret = *moved.get(&l.secret)?;
                            let link = SecretLink {
                                locker: *to,
                                secret,
                            };
                            Some((f, FieldValue::Link(link)))
                        }
                        _ => None,
                    })
                    .collect();
                if set.is_empty() {
                    continue;
                }
                let edit = SecretEdit {
                    set,
                    ..SecretEdit::default()
                };
                let shared = self.is_shared(&locker);
                let written = if shared {
                    self.write_shared(&locker, Some(id), body.secret_type, edit)
                        .is_ok()
                } else {
                    self.vault()
                        .is_ok_and(|v| v.update_secret(locker, id, edit).is_ok())
                };
                if written {
                    shared_changed |= shared;
                } else {
                    left += 1;
                }
            }
        }
        (left, shared_changed)
    }

    /// `TransferPreview` (§ 30.3): no network, nothing written.
    fn preview(&mut self, from: Id16, secrets: &[Id16]) -> Result<TransferReply, ServerCode> {
        self.vault().map_err(code)?;
        self.entries_of(&from)?;
        let from_shared = self.is_shared(&from);
        let mut blocked = Vec::new();
        let mut attached = Vec::new();
        for s in secrets {
            match self.movable(&from, s) {
                Err(c) => blocked.push((*s, c)),
                Ok(b) if !b.attachments().is_empty() => attached.push(*s),
                Ok(_) => {}
            }
        }
        let mut targets = self.target_lockers()?;
        targets.retain(|t| t.locker != from);
        for t in &mut targets {
            t.refusal = self.target_refusal(&from, &t.locker);
            (t.gains, t.loses) = self.reader_changes(&from, &t.locker);
            if from_shared || t.shared {
                t.stays.clone_from(&attached);
            }
        }
        Ok(TransferReply::Preview { targets, blocked })
    }

    /// Who gains access to a secret that goes from `from` to `to`, and the members of `from`
    /// who are not in `to`, as this device knows them now.
    fn reader_changes(&mut self, from: &Id16, to: &Id16) -> (Vec<Reader>, Vec<Reader>) {
        let (here, there) = (self.readers(from), self.readers(to));
        let missing = |a: &[Reader], b: &[Reader]| -> Vec<Reader> {
            a.iter()
                .filter(|r| !b.iter().any(|o| o.member == r.member))
                .cloned()
                .collect()
        };
        (missing(&there, &here), missing(&here, &there))
    }

    /// The other members of a shared locker; nobody for a locker of the vault.
    fn readers(&mut self, locker: &Id16) -> Vec<Reader> {
        self.server().map(|s| s.readers(locker)).unwrap_or_default()
    }

    /// Every readable locker, the policy locker excepted, in the order of `SaveTargets`.
    fn target_lockers(&mut self) -> Result<Vec<Target>, ServerCode> {
        let target = |locker, name, personal, shared, folders| Target {
            locker,
            name,
            personal,
            shared,
            folders,
            refusal: None,
            gains: Vec::new(),
            loses: Vec::new(),
            stays: Vec::new(),
        };
        let vault = self.vault().map_err(code)?;
        let mut out = Vec::new();
        for l in vault.lockers() {
            let tree = vault.folder_tree(l.id).map_err(|e| code(vault_error(e)))?;
            out.push(target(l.id, l.name, l.personal, false, wire_folders(&tree)));
        }
        if let Some(server) = self.server() {
            for (id, name) in server.lockers() {
                if server.is_policy_locker(&id) {
                    continue;
                }
                if let Some(tree) = server.folder_tree(&id) {
                    out.push(target(id, name, false, true, wire_folders(&tree)));
                }
            }
        }
        out.sort_by(|a, b| {
            b.personal
                .cmp(&a.personal)
                .then(a.shared.cmp(&b.shared))
                .then_with(|| by_name((&a.name, &a.locker), (&b.name, &b.locker)))
        });
        Ok(out)
    }
}
