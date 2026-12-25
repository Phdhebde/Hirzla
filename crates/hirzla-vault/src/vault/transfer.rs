//! Copy of a secret into another locker of the same vault (ADR 0103): the first half of a
//! move, the second being the trash of the original.

use super::Vault;
use crate::error::VaultError;
use crate::model::Id16;
use crate::secret::{AttachmentRef, Field, FieldValue, SecretState, SetKind, SetValue};

impl Vault {
    /// Creates in `to` a copy of the current state of an active secret of `from`, in `folder`
    /// or at the root; returns its identifier. Attachments are read, checked, and sealed again
    /// under new keys. The original is not touched.
    ///
    /// # Errors
    /// [`VaultError::NotFound`] for an unknown locker or secret, [`VaultError::InvalidInput`]
    /// for the same locker, a secret that is not active or an unknown folder, or a failure.
    /// Nothing is left in `to` on an error.
    pub fn copy_secret(
        &mut self,
        from: Id16,
        secret_id: Id16,
        to: Id16,
        folder: Option<Id16>,
    ) -> Result<Id16, VaultError> {
        self.shard(&to)?;
        let body = self.read_secret(from, secret_id)?;
        if from == to || body.state.0 != SecretState::Active {
            return Err(VaultError::InvalidInput);
        }
        let mut edit = body.copy_edit();
        if folder.is_some() {
            edit.set.push((Field::Folder, FieldValue::Folder(folder)));
        }
        let mut stored: Vec<AttachmentRef> = Vec::new();
        let mut result = Ok(());
        for a in body.attachments() {
            let copy = self
                .read_attachment(from, a)
                .and_then(|data| self.add_attachment(to, &a.name, &a.media_type, &data));
            match copy {
                Ok(r) => stored.push(r),
                Err(e) => {
                    result = Err(e);
                    break;
                }
            }
        }
        let created = result.and_then(|()| {
            edit.add.extend(
                stored
                    .iter()
                    .map(|a| (SetKind::Attachments, SetValue::Attachment(a.clone()))),
            );
            self.create_secret(to, body.secret_type, edit)
        });
        if created.is_err() {
            for a in &stored {
                // Best effort: chunks no version references are unreadable leftovers.
                let _ = self.discard_attachment(to, a);
            }
        }
        created
    }
}
