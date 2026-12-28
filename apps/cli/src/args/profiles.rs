//! `hirzla profil`.

use super::spec::{unknown_subcommand, Parsed};
use super::{Command, ProfileCommand, ProfileDetails};
use crate::profiles::DETAILS;

/// The details given, in the order of the card. A street address has one line per
/// `--adresse`.
fn details(p: &Parsed) -> Result<ProfileDetails, String> {
    let mut out = Vec::new();
    for (name, _) in DETAILS {
        let option = format!("--{name}");
        let value = if name == "adresse" {
            let lines = p.all(&option);
            (!lines.is_empty()).then(|| lines.join("\n"))
        } else {
            p.one(&option)?
        };
        if let Some(v) = value {
            out.push((name, v));
        }
    }
    Ok(out)
}

/// Refuses the options that `profil {sub}` does not take.
fn only(p: &Parsed, sub: &str, with_details: bool, others: &[&str]) -> Result<(), String> {
    let mut names: Vec<String> = others.iter().map(|o| (*o).to_owned()).collect();
    if with_details {
        names.extend(DETAILS.iter().map(|(n, _)| format!("--{n}")));
    }
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    p.only(&format!("profil {sub}"), &names)
}

/// `"profil"`.
pub(super) fn profile(p: &Parsed) -> Result<Command, String> {
    let sub = p.positional.first().map(String::as_str).unwrap_or_default();
    p.max_positional(2)?;
    let name = p.positional.get(1).cloned();
    let target = |command: &str| -> Result<(Option<String>, Option<String>), String> {
        let id = p.one("--id")?;
        if name.is_some() == id.is_some() {
            return Err(tr!("args.name_or_id", command = command));
        }
        Ok((name.clone(), id))
    };
    Ok(Command::Profile(match sub {
        "ajouter" => {
            only(p, sub, true, &["--casier", "--tag"])?;
            ProfileCommand::Create {
                name: name
                    .clone()
                    .ok_or_else(|| tr!("args.conn_name", command = "profil ajouter"))?,
                details: details(p)?,
                locker: p.one("--casier")?,
                tags: p.all("--tag"),
            }
        }
        "voir" => {
            only(p, sub, false, &["--id"])?;
            let (name, id) = target("profil voir")?;
            ProfileCommand::Show { name, id }
        }
        "modifier" => {
            only(p, sub, true, &["--id", "--titre", "--effacer"])?;
            let (name, id) = target("profil modifier")?;
            let details = details(p)?;
            let title = p.one("--titre")?;
            let clear = p.all("--effacer");
            if details.is_empty() && title.is_none() && clear.is_empty() {
                return Err(tr!("args.profile_nothing"));
            }
            ProfileCommand::Update {
                name,
                id,
                details,
                title,
                clear,
            }
        }
        _ => return Err(unknown_subcommand("profil")),
    }))
}
