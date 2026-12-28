//! What the core does with a profile request (`docs/api-locale.md` § 32): it stores and reads
//! the contact details of a person, and checks the country code it writes.

use hirzla_vault::model::Id16;
use hirzla_vault::secret::{
    is_known_country, Field, FieldValue, SecretBody, SecretEdit, SecretState, SecretType, SetKind,
    SetValue,
};
use zeroize::Zeroizing;

use super::proto::{ProfileCard, ProfileFields, ProfileReply, ProfileRequest};
use crate::events::Event;
use crate::proto::ErrorCode;
use crate::service::{vault_error, Core};

/// The fields to set in the vault. The vault checks the form of each value; the list of
/// countries is a rule of the writer (`docs/format.md` § 8.6).
fn fields_to_set(fields: ProfileFields) -> Result<Vec<(Field, FieldValue)>, ErrorCode> {
    if fields
        .get(Field::Country)
        .is_some_and(|c| !is_known_country(c))
    {
        return Err(ErrorCode::InvalidInput);
    }
    let favorite = fields
        .favorite
        .map(|b| (Field::Favorite, FieldValue::Bool(b)));
    Ok(fields
        .into_texts()
        .into_iter()
        .map(|(f, t)| (f, FieldValue::Text(t)))
        .chain(favorite)
        .collect())
}

fn card(body: &SecretBody) -> ProfileCard {
    let mut fields = ProfileFields::default();
    fields.favorite = Some(matches!(
        body.fields.get(&Field::Favorite).map(|e| &e.value),
        Some(FieldValue::Bool(true))
    ));
    for (field, entry) in &body.fields {
        if let (FieldValue::Text(t), true) = (&entry.value, *field != Field::Notes) {
            // Every other text of a type 9 secret belongs to the card.
            let _ = fields.set(*field, t.clone());
        }
    }
    let mut tags: Vec<Zeroizing<String>> = body
        .sets
        .get(&SetKind::Tags)
        .into_iter()
        .flat_map(|s| s.visible())
        .filter_map(|v| match v {
            SetValue::Text(t) => Some(t.clone()),
            _ => None,
        })
        .collect();
    tags.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    tags.dedup_by(|a, b| a.as_str() == b.as_str());
    ProfileCard {
        trashed: body.state.0 == SecretState::Trash,
        fields,
        has_notes: body.fields.contains_key(&Field::Notes),
        tags,
    }
}

impl Core {
    /// Answers one profile request and logs its outcome (operation and result only).
    ///
    /// # Errors
    /// The general code of the refusal.
    pub fn handle_profile(&mut self, request: ProfileRequest) -> Result<ProfileReply, ErrorCode> {
        let op = request.op();
        let result = self.dispatch_profile(request);
        self.log.record(Event::ProfileRequest {
            op,
            result: result.as_ref().err().map_or("ok", |c| c.name()),
        });
        result
    }

    fn dispatch_profile(&mut self, request: ProfileRequest) -> Result<ProfileReply, ErrorCode> {
        match request {
            ProfileRequest::Create {
                locker,
                fields,
                tags,
            } => {
                let locker = self.target_locker(locker)?;
                let edit = SecretEdit {
                    set: fields_to_set(fields)?,
                    add: tags
                        .into_iter()
                        .map(|t| (SetKind::Tags, SetValue::Text(t)))
                        .collect(),
                    ..SecretEdit::default()
                };
                let id = self.create_in(locker, SecretType::Profile, edit)?;
                Ok(ProfileReply::Created { locker, id })
            }
            ProfileRequest::Read { locker, id } => {
                let body = self.profile(&locker, &id)?;
                Ok(ProfileReply::Card(Box::new(card(&body))))
            }
            ProfileRequest::Update {
                locker,
                id,
                set,
                clear,
            } => {
                self.profile(&locker, &id)?;
                let edit = SecretEdit {
                    set: fields_to_set(set)?,
                    clear,
                    ..SecretEdit::default()
                };
                if self.is_shared(&locker) {
                    self.write_shared(&locker, Some(id), SecretType::Profile, edit)
                        .map_err(|e| e.code)?;
                } else {
                    self.vault()
                        .map_err(|e| e.code)?
                        .update_secret(locker, id, edit)
                        .map_err(|e| vault_error(e).code)?;
                }
                Ok(ProfileReply::Done)
            }
        }
    }

    /// A profile that is not purged, or `NotFound`.
    fn profile(&mut self, locker: &Id16, id: &Id16) -> Result<SecretBody, ErrorCode> {
        self.secret_body(locker, id)
            .map_err(|e| e.code)?
            .filter(|b| b.secret_type == SecretType::Profile && b.state.0 != SecretState::Purged)
            .ok_or(ErrorCode::NotFound)
    }
}
