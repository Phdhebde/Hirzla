//! Profiles: the contact details of a person (local API version 25, `docs/api-locale.md`
//! § 32, ADR 0108). The command line stores and shows them; it fills no form.

use hirzla_core::client::Client;
use hirzla_core::profiles::proto::{ProfileCard, ProfileFields, ProfileReply, ProfileRequest};
use hirzla_core::proto::{ErrorCode, ListEntry};
use hirzla_vault::secret::{Field, SecretType};
use zeroize::Zeroizing;

use crate::args::{ProfileCommand, ProfileDetails};
use crate::family;
use crate::messages;
use crate::{hex, resolve, say, server, Session};

/// The details of a profile, in the order of the card: the name of the option without its
/// dashes, also taken by `--effacer` and by `get --champ`.
pub const DETAILS: [(&str, Field); Field::PROFILE.len()] = [
    ("civilite", Field::Honorific),
    ("prenom", Field::GivenName),
    ("autres-prenoms", Field::AdditionalName),
    ("nom", Field::FamilyName),
    ("naissance", Field::BirthDate),
    ("societe", Field::Organization),
    ("mail", Field::Email),
    ("telephone", Field::Phone),
    ("adresse", Field::StreetAddress),
    ("code-postal", Field::PostalCode),
    ("ville", Field::Locality),
    ("region", Field::Region),
    ("pays", Field::Country),
];

/// The detail of that name.
pub fn detail(name: &str) -> Option<Field> {
    DETAILS.iter().find(|(n, _)| *n == name).map(|(_, f)| *f)
}

fn z(s: &str) -> Zeroizing<String> {
    Zeroizing::new(s.to_owned())
}

fn label(field: Field) -> String {
    match field {
        Field::Honorific => tr!("profile.honorific"),
        Field::GivenName => tr!("profile.given_name"),
        Field::AdditionalName => tr!("profile.additional_name"),
        Field::FamilyName => tr!("profile.family_name"),
        Field::BirthDate => tr!("profile.birth_date"),
        Field::Organization => tr!("profile.organization"),
        Field::Email => tr!("profile.email"),
        Field::Phone => tr!("profile.phone"),
        Field::StreetAddress => tr!("profile.street_address"),
        Field::PostalCode => tr!("profile.postal_code"),
        Field::Locality => tr!("profile.locality"),
        Field::Region => tr!("profile.region"),
        Field::Country => tr!("profile.country"),
        _ => String::new(),
    }
}

fn profile_message(code: ErrorCode) -> String {
    match code {
        ErrorCode::InvalidInput => tr!("profile.invalid"),
        ErrorCode::NotFound => tr!("profile.not_found"),
        code => messages::refused(code),
    }
}

/// Sends one profile request; an old core answers `UnsupportedVersion`.
fn call(client: &mut Client, request: &ProfileRequest) -> Result<ProfileReply, String> {
    family(client.call_profile(request), profile_message)
}

fn fields_of(title: Option<&str>, details: &ProfileDetails) -> Result<ProfileFields, String> {
    let mut fields = ProfileFields::default();
    let texts = details
        .iter()
        .filter_map(|(name, v)| Some((detail(name)?, v.as_str())))
        .chain(title.map(|t| (Field::Title, t)));
    for (field, value) in texts {
        // Same country whatever the case it is typed in.
        let value = if field == Field::Country {
            z(&value.to_ascii_uppercase())
        } else {
            z(value)
        };
        if !fields.set(field, value) {
            return Err(messages::protocol());
        }
    }
    Ok(fields)
}

fn clear_field(name: &str) -> Result<Field, String> {
    match name {
        "notes" => Ok(Field::Notes),
        _ => detail(name).ok_or_else(|| tr!("profile.unknown_clear", name = name)),
    }
}

/// The profile meant by a name or an identifier prefix.
fn resolve_profile(
    c: &mut Client,
    name: Option<&str>,
    id: Option<&str>,
) -> Result<ListEntry, String> {
    let entry = resolve(c, name, id)?;
    if entry.secret_type != SecretType::Profile as u64 {
        return Err(tr!("profile.not_a_profile"));
    }
    Ok(entry)
}

fn read(c: &mut Client, entry: &ListEntry) -> Result<ProfileCard, String> {
    if entry.secret_type != SecretType::Profile as u64 {
        return Err(tr!("profile.not_a_profile"));
    }
    let request = ProfileRequest::Read {
        locker: entry.locker,
        id: entry.id,
    };
    match call(c, &request)? {
        ProfileReply::Card(card) => Ok(*card),
        _ => Err(messages::protocol()),
    }
}

/// One detail of a profile (`get --champ mail`).
pub fn read_detail(
    c: &mut Client,
    entry: &ListEntry,
    field: Field,
) -> Result<Zeroizing<String>, String> {
    let card = read(c, entry)?;
    let value = card.fields.get(field).cloned();
    value.ok_or_else(|| messages::refused(ErrorCode::NotFound))
}

/// The lines of a card. No notes: they are not in it.
fn card_lines(card: &ProfileCard) -> Vec<String> {
    let mut rows = Vec::new();
    let title = card.fields.get(Field::Title).map_or("", |t| t.as_str());
    rows.push((
        tr!("card.title"),
        if card.trashed {
            format!("{title} ({})", tr!("main.in_trash"))
        } else {
            title.to_owned()
        },
    ));
    for (_, field) in DETAILS {
        let Some(text) = card.fields.get(field) else {
            continue;
        };
        // The other lines of an address go under its first one.
        for (i, part) in text.lines().enumerate() {
            let label = if i == 0 { label(field) } else { String::new() };
            rows.push((label, part.to_owned()));
        }
    }
    if card.has_notes {
        rows.push((tr!("card.notes"), tr!("card.notes_saved")));
    }
    if !card.tags.is_empty() {
        let tags: Vec<&str> = card.tags.iter().map(|t| t.as_str()).collect();
        rows.push((tr!("card.tags"), tags.join(", ")));
    }
    let width = rows
        .iter()
        .map(|(l, _)| l.chars().count() + 1)
        .fold(22, usize::max);
    rows.iter()
        .map(|(l, v)| format!("{}{v}", crate::i18n::pad(l, width)))
        .collect()
}

/// `profil ajouter|voir|modifier`.
pub fn run(session: &Session, command: &ProfileCommand) -> Result<(), String> {
    let mut c = session.connect(false)?;
    match command {
        ProfileCommand::Create {
            name,
            details,
            locker,
            tags,
        } => {
            let locker = locker
                .as_deref()
                .map(|l| server::resolve_locker(&mut c, l))
                .transpose()?;
            let ProfileReply::Created { id, .. } = call(
                &mut c,
                &ProfileRequest::Create {
                    locker,
                    fields: fields_of(Some(name), details)?,
                    tags: tags.iter().map(|t| z(t)).collect(),
                },
            )?
            else {
                return Err(messages::protocol());
            };
            say(&tr!("profile.created", id = hex(&id[..4])));
        }
        ProfileCommand::Show { name, id } => {
            let entry = resolve_profile(&mut c, name.as_deref(), id.as_deref())?;
            for l in card_lines(&read(&mut c, &entry)?) {
                say(&l);
            }
        }
        ProfileCommand::Update {
            name,
            id,
            details,
            title,
            clear,
        } => {
            let clear = clear
                .iter()
                .map(|k| clear_field(k))
                .collect::<Result<Vec<_>, _>>()?;
            let set = fields_of(title.as_deref(), details)?;
            let entry = resolve_profile(&mut c, name.as_deref(), id.as_deref())?;
            call(
                &mut c,
                &ProfileRequest::Update {
                    locker: entry.locker,
                    id: entry.id,
                    set,
                    clear,
                },
            )?;
            say(&tr!("profile.updated"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn every_detail_has_one_name_and_a_label() {
        let mut fields: Vec<Field> = DETAILS.iter().map(|(_, f)| *f).collect();
        fields.sort_unstable();
        let mut known = Field::PROFILE.to_vec();
        known.sort_unstable();
        assert_eq!(fields, known);
        for (name, field) in DETAILS {
            assert!(!label(field).is_empty());
            assert_eq!(clear_field(name).unwrap(), field);
        }
        assert_eq!(clear_field("notes").unwrap(), Field::Notes);
        assert!(clear_field("titre").is_err());
    }

    #[test]
    fn a_card_lists_what_is_known_and_never_the_notes() {
        let mut fields = fields_of(
            Some("Personnel"),
            &vec![("prenom", "Marie".into()), ("pays", "fr".into())],
        )
        .unwrap();
        assert!(fields.set(Field::StreetAddress, z("12 rue des Lilas\nBâtiment B")));
        let card = ProfileCard {
            trashed: true,
            fields,
            has_notes: true,
            tags: vec![z("maison")],
        };
        assert_eq!(
            card_lines(&card),
            [
                "Titre :               Personnel (corbeille)",
                "Prénom :              Marie",
                "Adresse :             12 rue des Lilas",
                "                      Bâtiment B",
                "Pays :                FR",
                "Notes :               enregistrées (« hirzla get --champ notes »)",
                "Étiquettes :          maison",
            ]
        );
    }
}
