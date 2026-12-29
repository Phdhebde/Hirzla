//! What the core does with an SSH key request (`docs/api-locale.md` § 33, ADR 0109): it lists
//! the SSH keys of the vault and signs one user authentication request.
//!
//! Decrypting a key file costs a `bcrypt-pbkdf` derivation, whose cost the file chooses: it
//! runs **outside the core's lock**, as the exports do.

use std::ops::DerefMut;

use hirzla_crypto::ssh::{AuthTarget, SshKeyFile};
use hirzla_crypto::Error as CryptoError;
use hirzla_vault::model::Id16;
use hirzla_vault::secret::{Field, FieldValue, SecretBody, SecretState, SecretType};
use zeroize::Zeroizing;

use super::proto::{IdentityState, SshIdentity, SshReply, SshRequest};
use crate::events::Event;
use crate::proto::ErrorCode;
use crate::service::{by_name, vault_error, Core};

/// What a signature needs from the vault, taken under the core's lock.
struct StoredKey {
    file: Zeroizing<Vec<u8>>,
    passphrase: Option<Zeroizing<String>>,
}

impl StoredKey {
    /// The key of a secret body; `None` if it holds none.
    fn of(body: &SecretBody) -> Option<StoredKey> {
        let value = |f: Field| body.fields.get(&f).map(|e| &e.value);
        let Some(FieldValue::Bytes(file)) = value(Field::SshPrivateKey) else {
            return None;
        };
        Some(StoredKey {
            file: file.clone(),
            passphrase: match value(Field::SshPassphrase) {
                Some(FieldValue::Text(t)) if !t.is_empty() => Some(t.clone()),
                _ => None,
            },
        })
    }

    fn state(&self) -> IdentityState {
        match SshKeyFile::parse(&self.file) {
            Ok(k) if k.is_encrypted() && self.passphrase.is_none() => {
                IdentityState::PassphraseMissing(k.key_type(), k.public_blob().to_vec())
            }
            Ok(k) => IdentityState::Usable(k.key_type(), k.public_blob().to_vec()),
            Err(CryptoError::UnsupportedSuite) => IdentityState::TypeRefused,
            Err(_) => IdentityState::Unreadable,
        }
    }

    fn sign(&self, target: &AuthTarget<'_>, request: &[u8]) -> Result<Vec<u8>, ErrorCode> {
        SshKeyFile::parse(&self.file)
            .and_then(|k| {
                k.sign_auth_request(
                    self.passphrase.as_ref().map(|p| p.as_str()),
                    target,
                    request,
                )
            })
            .map_err(|e| match e {
                CryptoError::InvalidParameters => ErrorCode::InvalidInput,
                CryptoError::Internal => ErrorCode::Internal,
                // A type, a file or a passphrase that does not allow a signature.
                _ => ErrorCode::Unsupported,
            })
    }
}

impl Core {
    /// The active SSH keys of every locker this device holds, in the order of their titles.
    fn ssh_identities(&mut self) -> Result<Vec<SshIdentity>, ErrorCode> {
        // Polled by any program that speaks to the agent: no activity, or the vault would
        // never lock (`docs/api-locale.md` § 33.3).
        let quiet = self.last_activity;
        let result = self.read_ssh_identities();
        self.last_activity = quiet;
        result
    }

    fn read_ssh_identities(&mut self) -> Result<Vec<SshIdentity>, ErrorCode> {
        let vault = self.vault().map_err(|e| e.code)?;
        let mut entries = Vec::new();
        for l in vault.lockers() {
            for e in vault.list(l.id).map_err(|e| vault_error(e).code)? {
                entries.push((l.id, e));
            }
        }
        if let Some(server) = self.server() {
            for (id, _) in server.lockers() {
                entries.extend(server.entries(&id).into_iter().map(|e| (id, e)));
            }
        }
        entries
            .retain(|(_, e)| e.secret_type == SecretType::SshKey && e.state == SecretState::Active);
        let mut identities = Vec::with_capacity(entries.len());
        for (locker, e) in entries {
            let Some(body) = self
                .secret_body(&locker, &e.secret_id)
                .map_err(|e| e.code)?
            else {
                continue;
            };
            identities.push(SshIdentity {
                locker,
                id: e.secret_id,
                title: e.title,
                state: StoredKey::of(&body).map_or(IdentityState::Unreadable, |k| k.state()),
            });
        }
        identities.sort_by(|a, b| by_name((&a.title, &a.id), (&b.title, &b.id)));
        Ok(identities)
    }

    /// The key of an active SSH key secret, or `NotFound`.
    fn ssh_key(&mut self, locker: &Id16, id: &Id16) -> Result<StoredKey, ErrorCode> {
        self.secret_body(locker, id)
            .map_err(|e| e.code)?
            .filter(|b| b.secret_type == SecretType::SshKey && b.state.0 == SecretState::Active)
            .ok_or(ErrorCode::NotFound)
            .and_then(|b| StoredKey::of(&b).ok_or(ErrorCode::Unsupported))
    }
}

/// Answers an SSH key request and logs its outcome (operation and result only). `lock` takes
/// the core's lock; it is never held during the key derivation nor the signature.
///
/// # Errors
/// The general code of the refusal.
pub fn serve<G: DerefMut<Target = Core>>(
    lock: impl Fn() -> G,
    request: SshRequest,
) -> Result<SshReply, ErrorCode> {
    let op = request.op();
    let result = match request {
        // One line, in any state of the vault: a refusal may come from its lock.
        SshRequest::Consent(outcome) => {
            lock().log.record(Event::SshConsent { outcome });
            return Ok(SshReply::Done);
        }
        SshRequest::Identities => lock().ssh_identities().map(SshReply::Identities),
        SshRequest::Sign {
            locker,
            id,
            session,
            host_key,
            request,
        } => {
            // The guard is dropped at the end of this statement, before the derivation.
            let key = lock().ssh_key(&locker, &id);
            key.and_then(|k| {
                k.sign(
                    &AuthTarget {
                        session_id: &session,
                        host_key: &host_key,
                    },
                    &request,
                )
            })
            .and_then(|s| {
                // Locked meanwhile: the signature is thrown away.
                if lock().is_unlocked() {
                    Ok(SshReply::Signature(s))
                } else {
                    Err(ErrorCode::Locked)
                }
            })
        }
    };
    lock().log.record(Event::SshRequest {
        op,
        result: result.as_ref().err().map_or("ok", |c| c.name()),
    });
    result
}
