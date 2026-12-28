//! Profiles on the phone (`docs/api-locale.md` § 32, ADR 0108): shown and copied. They are
//! written from a computer.

use hirzla_core::profiles::display::{local_date, postal_address};
use hirzla_core::profiles::proto::{ProfileCard, ProfileReply, ProfileRequest};
use hirzla_core::proto::{ErrorCode, ErrorReply};
use hirzla_mobile_vaults::dto::id16;
use hirzla_vault::secret::Field;
use serde::Serialize;
use zeroize::Zeroizing;

use crate::commands::{status_info, AppState, NativeState, SecretRef, State};
use crate::error::MobileError;

/// The details in the order of the sheet, under the names of the interface.
const DETAILS: [(&str, Field); Field::PROFILE.len()] = [
    ("honorific", Field::Honorific),
    ("given_name", Field::GivenName),
    ("additional_name", Field::AdditionalName),
    ("family_name", Field::FamilyName),
    ("birth_date", Field::BirthDate),
    ("organization", Field::Organization),
    ("email", Field::Email),
    ("phone", Field::Phone),
    ("street_address", Field::StreetAddress),
    ("postal_code", Field::PostalCode),
    ("locality", Field::Locality),
    ("region", Field::Region),
    ("country", Field::Country),
];

/// A detail as it is shown and copied. No `Debug`: it holds personal data.
#[derive(Serialize)]
pub struct RowDto {
    detail: &'static str,
    value: Zeroizing<String>,
}

/// A profile, for display: everything but the notes.
#[derive(Serialize)]
pub struct ProfileDto {
    rows: Vec<RowDto>,
    /// There is a whole postal address to copy.
    address: bool,
    has_notes: bool,
}

/// The value of a detail as a person writes it.
fn shown(card: &ProfileCard, field: Field) -> Option<Zeroizing<String>> {
    let text = card.fields.get(field)?;
    Some(if field == Field::BirthDate {
        local_date(text, hirzla_i18n::current())
    } else {
        text.clone()
    })
}

/// What the interface asked to copy: `address`, or the name of a detail.
fn part(card: &ProfileCard, name: &str) -> Option<Zeroizing<String>> {
    if name == "address" {
        return postal_address(&card.fields);
    }
    let (_, field) = DETAILS.iter().find(|(n, _)| *n == name)?;
    shown(card, *field)
}

fn read(
    state: &AppState,
    native: &NativeState<'_>,
    target: &SecretRef,
) -> Result<ProfileCard, MobileError> {
    let request = ProfileRequest::Read {
        locker: id16(&target.locker)?,
        id: id16(&target.id)?,
    };
    match state.with_link(native, |l| l.call_profile(&request))? {
        ProfileReply::Card(card) => Ok(*card),
        _ => Err(MobileError::Protocol),
    }
}

/// The details of a profile.
#[tauri::command]
pub async fn profile_card(
    state: State<'_>,
    native: NativeState<'_>,
    target: SecretRef,
) -> Result<ProfileDto, MobileError> {
    let card = read(&state, &native, &target)?;
    Ok(ProfileDto {
        rows: DETAILS
            .iter()
            .filter_map(|(detail, field)| {
                shown(&card, *field).map(|value| RowDto { detail, value })
            })
            .collect(),
        address: postal_address(&card.fields).is_some(),
        has_notes: card.has_notes,
    })
}

/// Copies a detail, or the postal address as a whole; returns the clearing delay. The value
/// comes from the core, not from the web view.
#[tauri::command]
pub async fn copy_profile(
    state: State<'_>,
    native: NativeState<'_>,
    target: SecretRef,
    part_name: String,
) -> Result<u64, MobileError> {
    let card = read(&state, &native, &target)?;
    let value = part(&card, &part_name)
        .ok_or_else(|| MobileError::Refused(ErrorReply::new(ErrorCode::NotFound)))?;
    let delay = status_info(&state, &native)?.clipboard_clear_s;
    native.copy(&value, delay)?;
    Ok(delay)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use hirzla_core::profiles::proto::ProfileFields;

    use super::*;

    #[test]
    fn every_detail_can_be_copied_and_nothing_else() {
        let mut names: Vec<Field> = DETAILS.iter().map(|(_, f)| *f).collect();
        names.sort_unstable();
        let mut known = Field::PROFILE.to_vec();
        known.sort_unstable();
        assert_eq!(names, known);

        let mut fields = ProfileFields::default();
        for (f, v) in [
            (Field::Title, "Personnel"),
            (Field::Email, "marie.durand@exemple.fr"),
            (Field::PostalCode, "01000"),
            (Field::Locality, "Bourg-en-Bresse"),
        ] {
            assert!(fields.set(f, Zeroizing::new(v.to_owned())));
        }
        let card = ProfileCard {
            trashed: false,
            fields,
            has_notes: false,
            tags: Vec::new(),
        };
        let copied = |name: &str| part(&card, name).map(|v| v.to_string());
        assert_eq!(copied("address").unwrap(), "01000 Bourg-en-Bresse");
        assert_eq!(copied("email").unwrap(), "marie.durand@exemple.fr");
        assert_eq!(copied("phone"), None);
        assert_eq!(copied("title"), None);
        assert_eq!(copied("notes"), None);
    }
}
