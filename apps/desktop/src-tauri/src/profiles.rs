//! Profiles: the contact details of a person (`docs/api-locale.md` § 32, local API version
//! 25, ADR 0108). The application stores, shows and copies them; it fills no web page.
//!
//! The notes are write-only here: they are read like any other secret field, through
//! `reveal_field` and `copy_field`.

use std::collections::BTreeMap;

use hirzla_core::profiles::display::{local_date, postal_address};
use hirzla_core::profiles::proto::{ProfileCard, ProfileFields, ProfileReply, ProfileRequest};
use hirzla_core::proto::{ErrorCode, ErrorReply, MAX_ITEMS, MAX_TEXT};
use hirzla_vault::secret::Field;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::commands::{hex, id16, AppState, SecretRef, State};
use crate::error::DesktopError;

/// A text of a profile, under the name the interface gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Detail {
    /// Title of the profile.
    Title,
    /// Notes.
    Notes,
    /// Form of address.
    Honorific,
    /// First name.
    GivenName,
    /// Other first names.
    AdditionalName,
    /// Family name.
    FamilyName,
    /// Birth date.
    BirthDate,
    /// Company.
    Organization,
    /// Mail address.
    Email,
    /// Phone number.
    Phone,
    /// Street address.
    StreetAddress,
    /// Postal code.
    PostalCode,
    /// City.
    Locality,
    /// Region or state.
    Region,
    /// Country code.
    Country,
}

impl Detail {
    fn field(self) -> Field {
        match self {
            Detail::Title => Field::Title,
            Detail::Notes => Field::Notes,
            Detail::Honorific => Field::Honorific,
            Detail::GivenName => Field::GivenName,
            Detail::AdditionalName => Field::AdditionalName,
            Detail::FamilyName => Field::FamilyName,
            Detail::BirthDate => Field::BirthDate,
            Detail::Organization => Field::Organization,
            Detail::Email => Field::Email,
            Detail::Phone => Field::Phone,
            Detail::StreetAddress => Field::StreetAddress,
            Detail::PostalCode => Field::PostalCode,
            Detail::Locality => Field::Locality,
            Detail::Region => Field::Region,
            Detail::Country => Field::Country,
        }
    }
}

/// The fields of a profile as the interface sends them. An absent field is left alone; an
/// empty text is refused (clearing is asked with `clear`).
#[derive(Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileDto {
    #[serde(default)]
    texts: BTreeMap<Detail, Zeroizing<String>>,
    #[serde(default)]
    favorite: Option<bool>,
}

impl std::fmt::Debug for ProfileDto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ProfileDto")
    }
}

fn text(value: Zeroizing<String>) -> Result<Zeroizing<String>, DesktopError> {
    if value.is_empty() || value.len() > MAX_TEXT {
        return Err(DesktopError::Invalid("invalid.empty_or_too_long"));
    }
    Ok(value)
}

impl ProfileDto {
    fn into_fields(self) -> Result<ProfileFields, DesktopError> {
        let mut out = ProfileFields::default();
        for (detail, value) in self.texts {
            if !out.set(detail.field(), text(value)?) {
                return Err(DesktopError::Invalid("invalid.profile"));
            }
        }
        out.favorite = self.favorite;
        Ok(out)
    }
}

/// A new profile.
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewProfile {
    /// Locker; `None` for the personal one.
    locker: Option<String>,
    fields: ProfileDto,
    #[serde(default)]
    tags: Vec<Zeroizing<String>>,
}

impl std::fmt::Debug for NewProfile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("NewProfile")
    }
}

/// A profile, for display: everything but the notes.
#[derive(Clone, Serialize)]
pub struct ProfileCardDto {
    trashed: bool,
    title: Option<Zeroizing<String>>,
    favorite: bool,
    has_notes: bool,
    tags: Vec<Zeroizing<String>>,
    honorific: Option<Zeroizing<String>>,
    given_name: Option<Zeroizing<String>>,
    additional_name: Option<Zeroizing<String>>,
    family_name: Option<Zeroizing<String>>,
    /// `YYYY-MM-DD`, for the form.
    birth_date: Option<Zeroizing<String>>,
    /// The same date as it is written in the language of the window: what is shown and copied.
    birth_date_local: Option<Zeroizing<String>>,
    organization: Option<Zeroizing<String>>,
    email: Option<Zeroizing<String>>,
    phone: Option<Zeroizing<String>>,
    street_address: Option<Zeroizing<String>>,
    postal_code: Option<Zeroizing<String>>,
    locality: Option<Zeroizing<String>>,
    region: Option<Zeroizing<String>>,
    country: Option<Zeroizing<String>>,
    /// The whole postal address, when it has more than one part.
    address: Option<Zeroizing<String>>,
}

impl From<ProfileCard> for ProfileCardDto {
    fn from(c: ProfileCard) -> Self {
        let get = |f: Field| c.fields.get(f).cloned();
        ProfileCardDto {
            trashed: c.trashed,
            title: get(Field::Title),
            favorite: c.fields.favorite.unwrap_or(false),
            has_notes: c.has_notes,
            honorific: get(Field::Honorific),
            given_name: get(Field::GivenName),
            additional_name: get(Field::AdditionalName),
            family_name: get(Field::FamilyName),
            birth_date_local: get(Field::BirthDate).map(|d| local_date(&d, hirzla_i18n::current())),
            birth_date: get(Field::BirthDate),
            organization: get(Field::Organization),
            email: get(Field::Email),
            phone: get(Field::Phone),
            street_address: get(Field::StreetAddress),
            postal_code: get(Field::PostalCode),
            locality: get(Field::Locality),
            region: get(Field::Region),
            country: get(Field::Country),
            address: postal_address(&c.fields),
            tags: c.tags,
        }
    }
}

/// What the interface can copy of a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfilePart {
    /// The whole postal address.
    Address,
    /// One detail.
    #[serde(untagged)]
    Detail(Detail),
}

impl AppState {
    fn profile(&self, request: &ProfileRequest) -> Result<ProfileReply, DesktopError> {
        self.with_link(|l| l.call_profile(request))
    }

    fn read_profile(&self, target: &SecretRef) -> Result<ProfileCard, DesktopError> {
        match self.profile(&ProfileRequest::Read {
            locker: id16(&target.locker)?,
            id: id16(&target.id)?,
        })? {
            ProfileReply::Card(card) => Ok(*card),
            _ => Err(DesktopError::Protocol),
        }
    }

    /// Creates a profile.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn create_profile(&self, new: NewProfile) -> Result<SecretRef, DesktopError> {
        if new.tags.len() > MAX_ITEMS {
            return Err(DesktopError::Invalid("invalid.too_many_tags"));
        }
        let request = ProfileRequest::Create {
            locker: new.locker.as_deref().map(id16).transpose()?,
            fields: new.fields.into_fields()?,
            tags: new.tags.into_iter().map(text).collect::<Result<_, _>>()?,
        };
        match self.profile(&request)? {
            ProfileReply::Created { locker, id } => Ok(SecretRef {
                locker: hex(&locker),
                id: hex(&id),
            }),
            _ => Err(DesktopError::Protocol),
        }
    }

    /// Reads a profile.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn profile_card(&self, target: &SecretRef) -> Result<ProfileCardDto, DesktopError> {
        self.read_profile(target).map(ProfileCardDto::from)
    }

    /// Copies a part of a profile; returns the clearing delay. The value comes from the core,
    /// not from the web view.
    ///
    /// # Errors
    /// [`DesktopError`]; `not_found` when the profile has no such part.
    pub fn copy_profile(&self, target: &SecretRef, part: ProfilePart) -> Result<u64, DesktopError> {
        let card = self.read_profile(target)?;
        let value = match part {
            ProfilePart::Address => postal_address(&card.fields),
            ProfilePart::Detail(Detail::BirthDate) => card
                .fields
                .get(Field::BirthDate)
                .map(|d| local_date(d, hirzla_i18n::current())),
            ProfilePart::Detail(d) => card.fields.get(d.field()).cloned(),
        }
        .ok_or_else(|| DesktopError::Refused(ErrorReply::new(ErrorCode::NotFound)))?;
        let delay = self.with_link(|l| l.status())?.clipboard_clear_s;
        self.clipboard.copy(value, delay)
    }

    /// Changes a profile: sets the fields of `set`, clears those of `clear`.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn update_profile(
        &self,
        target: &SecretRef,
        set: ProfileDto,
        clear: &[Detail],
    ) -> Result<(), DesktopError> {
        let set = set.into_fields()?;
        if set.is_empty() && clear.is_empty() {
            return Ok(());
        }
        self.profile(&ProfileRequest::Update {
            locker: id16(&target.locker)?,
            id: id16(&target.id)?,
            set,
            clear: clear.iter().map(|d| d.field()).collect(),
        })
        .map(drop)
    }
}

/// A refusal of a profile request: the general codes only (`docs/api-locale.md` § 32). A core
/// older than profiles does not know the operation.
#[must_use]
pub fn refusal(code: ErrorCode) -> DesktopError {
    if code == ErrorCode::InvalidInput {
        DesktopError::Invalid("invalid.profile")
    } else {
        DesktopError::Refused(ErrorReply::new(code))
    }
}

/// See [`AppState::create_profile`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn create_profile(state: State<'_>, profile: NewProfile) -> Result<SecretRef, DesktopError> {
    state.create_profile(profile)
}

/// See [`AppState::profile_card`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn profile_card(state: State<'_>, target: SecretRef) -> Result<ProfileCardDto, DesktopError> {
    state.profile_card(&target)
}

/// See [`AppState::copy_profile`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn copy_profile(
    state: State<'_>,
    target: SecretRef,
    part: ProfilePart,
) -> Result<u64, DesktopError> {
    state.copy_profile(&target, part)
}

/// See [`AppState::update_profile`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn update_profile(
    state: State<'_>,
    target: SecretRef,
    set: ProfileDto,
    clear: Vec<Detail>,
) -> Result<(), DesktopError> {
    state.update_profile(&target, set, &clear)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use hirzla_vault::secret::countries;

    #[test]
    fn only_known_and_filled_fields_are_accepted() {
        let read = |s: &str| serde_json::from_str::<ProfileDto>(s);
        assert!(read(r#"{"texts":{"password":"x"}}"#).is_err());
        let empty = read(r#"{"texts":{"email":""}}"#).unwrap();
        assert!(matches!(empty.into_fields(), Err(DesktopError::Invalid(_))));
        let part = |s: &str| serde_json::from_str::<ProfilePart>(s);
        assert_eq!(part(r#""address""#).unwrap(), ProfilePart::Address);
        assert_eq!(
            part(r#""email""#).unwrap(),
            ProfilePart::Detail(Detail::Email)
        );
        assert!(part(r#""password""#).is_err());
    }

    /// The form offers the countries that the core accepts, no more and no less.
    #[test]
    fn the_form_offers_the_countries_the_core_accepts() {
        let js = include_str!("../../ui/js/profile.js");
        let list = js
            .split_once("COUNTRIES = \"")
            .and_then(|(_, rest)| rest.split_once('"'))
            .unwrap()
            .0;
        assert!(list.split(' ').eq(countries()));
    }
}
