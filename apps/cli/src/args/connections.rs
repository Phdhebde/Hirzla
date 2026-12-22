//! `hirzla connexion` and `hirzla dossier`.

use super::spec::{unknown_subcommand, Parsed};
use super::{number, Command, ConnectionCommand, ConnectionOptions, FolderCommand};

/// `"connexion"`.
pub(super) fn connection(p: &Parsed) -> Result<Command, String> {
    let sub = p.positional.first().map(String::as_str).unwrap_or_default();
    p.max_positional(2)?;
    let label = format!("connexion {sub}");
    let only = |names: &[&str]| p.only(&label, names);
    let options = || -> Result<ConnectionOptions, String> {
        let port = p
            .one("--port")?
            .map(|p| number::<u16>(&p, "--port"))
            .transpose()?;
        if port == Some(0) {
            return Err(tr!("args.port_range"));
        }
        Ok(ConnectionOptions {
            host: p.one("--hote")?,
            port,
            username: p.one("--identifiant")?,
            domain: p.one("--domaine")?,
            key: p.one("--cle")?,
            jump: p.one("--rebond")?,
            host_key: p.one("--empreinte")?,
            password: p.has("--mot-de-passe"),
        })
    };
    let name = p.positional.get(1).cloned();
    let sub_command = match sub {
        "ssh" | "rdp" => {
            let rdp = sub == "rdp";
            if rdp {
                only(&[
                    "--hote",
                    "--port",
                    "--identifiant",
                    "--domaine",
                    "--rebond",
                    "--empreinte",
                    "--mot-de-passe",
                    "--casier",
                    "--tag",
                ])?;
            } else {
                only(&[
                    "--hote",
                    "--port",
                    "--identifiant",
                    "--cle",
                    "--rebond",
                    "--empreinte",
                    "--mot-de-passe",
                    "--casier",
                    "--tag",
                ])?;
            }
            let options = options()?;
            if options.host.is_none() {
                return Err(tr!("args.conn_host", command = format!("connexion {sub}")));
            }
            ConnectionCommand::Create {
                rdp,
                name: name
                    .ok_or_else(|| tr!("args.conn_name", command = format!("connexion {sub}")))?,
                options,
                locker: p.one("--casier")?,
                tags: p.all("--tag"),
            }
        }
        "voir" => {
            only(&["--id"])?;
            let id = p.one("--id")?;
            if name.is_some() == id.is_some() {
                return Err(tr!("args.name_or_id", command = "connexion voir"));
            }
            ConnectionCommand::Show { name, id }
        }
        "modifier" => {
            only(&[
                "--hote",
                "--port",
                "--identifiant",
                "--domaine",
                "--cle",
                "--rebond",
                "--empreinte",
                "--mot-de-passe",
                "--id",
                "--titre",
                "--effacer",
            ])?;
            let id = p.one("--id")?;
            if name.is_some() == id.is_some() {
                return Err(tr!("args.name_or_id", command = "connexion modifier"));
            }
            let options = options()?;
            let title = p.one("--titre")?;
            let clear = p.all("--effacer");
            if options == ConnectionOptions::default() && title.is_none() && clear.is_empty() {
                return Err(tr!("args.conn_nothing"));
            }
            ConnectionCommand::Update {
                name,
                id,
                options,
                title,
                clear,
            }
        }
        _ => return Err(unknown_subcommand("connexion")),
    };
    Ok(Command::Connection(sub_command))
}

/// `"dossier"`.
pub(super) fn folder(p: &Parsed) -> Result<Command, String> {
    p.max_positional(3)?;
    let sub = p.positional.first().map(String::as_str).unwrap_or_default();
    let label = format!("dossier {sub}");
    let arg = |i: usize, what: &str| p.arg(i, &label, what);
    let at_most = |n: usize| -> Result<(), String> {
        if p.positional.len() > n {
            Err(tr!("args.too_many", command = format!("dossier {sub}")))
        } else {
            Ok(())
        }
    };
    if p.has("--oui") && sub != "supprimer" {
        return Err(tr!(
            "args.unknown_option_for",
            command = format!("dossier {sub}"),
            option = "--oui"
        ));
    }
    let locker = p.one("--casier")?;
    Ok(Command::Folder(match sub {
        "liste" => {
            at_most(1)?;
            FolderCommand::List { locker }
        }
        "creer" => {
            at_most(2)?;
            FolderCommand::Create {
                path: arg(1, &tr!("what.path"))?,
                locker,
            }
        }
        "renommer" => FolderCommand::Rename {
            path: arg(1, &tr!("what.path_name"))?,
            name: arg(2, &tr!("what.path_name"))?,
            locker,
        },
        "deplacer" => FolderCommand::Move {
            path: arg(1, &tr!("what.path_destination"))?,
            destination: arg(2, &tr!("what.path_destination"))?,
            locker,
        },
        "supprimer" => {
            at_most(2)?;
            FolderCommand::Delete {
                path: arg(1, &tr!("what.path"))?,
                locker,
                yes: p.has("--oui"),
            }
        }
        _ => return Err(unknown_subcommand("dossier")),
    }))
}
