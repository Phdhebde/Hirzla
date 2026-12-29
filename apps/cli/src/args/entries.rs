//! Commands on entries: listing, reading, writing, history, TOTP, SSH keys.

use std::path::PathBuf;

use super::spec::Parsed;
use super::{number, Command, SshKeyAdd, TotpAction, TotpCommand};

/// `"ls"`.
pub(super) fn ls(p: &Parsed) -> Result<Command, String> {
    p.max_positional(1)?;
    Ok(Command::Ls {
        query: p.positional.first().cloned(),
        trash: p.has("--corbeille"),
        locker: p.one("--casier")?,
    })
}

/// `"history" | "restore"`.
pub(super) fn history_or_restore(p: &Parsed) -> Result<Command, String> {
    p.max_positional(1)?;
    let name = p.positional.first().cloned();
    let id = p.one("--id")?;
    if name.is_some() == id.is_some() {
        return Err(tr!("args.name_or_id", command = p.command));
    }
    let version = p
        .one("--version")?
        .map(|v| number::<usize>(&v, "--version"))
        .transpose()?;
    if version == Some(0) {
        return Err(tr!("args.version_from_one"));
    }
    Ok(if p.command == "history" {
        let field = p.one("--champ")?;
        if field.is_some() != version.is_some() {
            return Err(tr!("args.version_field"));
        }
        Command::History {
            name,
            id,
            version,
            field,
            stdout: p.has("--stdout"),
        }
    } else {
        Command::Restore { name, id, version }
    })
}

/// `"import-kdbx"`.
pub(super) fn import_kdbx(p: &Parsed) -> Result<Command, String> {
    p.max_positional(1)?;
    let file = p
        .positional
        .first()
        .cloned()
        .ok_or_else(|| tr!("args.import_kdbx"))?;
    Ok(Command::ImportKdbx {
        file: PathBuf::from(file),
        key_file: p.one("--fichier-cle")?.map(PathBuf::from),
    })
}

/// `"get" | "rm"`.
pub(super) fn get_or_rm(p: &Parsed) -> Result<Command, String> {
    p.max_positional(1)?;
    let name = p.positional.first().cloned();
    let id = p.one("--id")?;
    if name.is_some() == id.is_some() {
        return Err(tr!("args.name_or_id", command = p.command));
    }
    Ok(if p.command == "get" {
        Command::Get {
            name,
            id,
            field: p.one("--champ")?,
            stdout: p.has("--stdout"),
        }
    } else {
        Command::Rm {
            name,
            id,
            purge: p.has("--purger"),
        }
    })
}

/// `"totp"`.
pub(super) fn totp(p: &Parsed) -> Result<Command, String> {
    p.max_positional(1)?;
    let name = p.positional.first().cloned();
    let id = p.one("--id")?;
    let actions = ["--definir", "--retirer", "--creer"]
        .iter()
        .filter(|a| p.has(a))
        .count();
    if actions > 1 {
        return Err(tr!("args.totp_one_action"));
    }
    let creating = p.has("--creer");
    if creating && (name.is_none() || id.is_some()) {
        return Err(tr!("args.totp_create_name"));
    }
    if !creating && name.is_some() == id.is_some() {
        return Err(tr!("args.name_or_id", command = "totp"));
    }
    let code_only = ["--stdout", "--suivant"];
    let create_only = ["--identifiant", "--casier", "--tag"];
    if actions > 0 && code_only.iter().any(|f| p.has(f)) {
        return Err(tr!("args.totp_code_only"));
    }
    if !creating && create_only.iter().any(|f| p.has(f)) {
        return Err(tr!("args.totp_create_only"));
    }
    let action = if creating {
        TotpAction::Create {
            username: p.one("--identifiant")?,
            locker: p.one("--casier")?,
            tags: p.all("--tag"),
        }
    } else if p.has("--definir") {
        TotpAction::Set
    } else if p.has("--retirer") {
        TotpAction::Clear
    } else {
        TotpAction::Code {
            stdout: p.has("--stdout"),
            next: p.has("--suivant"),
        }
    };
    Ok(Command::Totp(TotpCommand { name, id, action }))
}

/// `"set"`.
pub(super) fn set(p: &Parsed) -> Result<Command, String> {
    p.max_positional(1)?;
    let name = p
        .positional
        .first()
        .cloned()
        .ok_or_else(|| tr!("args.set_name"))?;
    let generate = if p.has("--generer") {
        Some(
            p.one("--generer")?
                .map(|v| number(&v, "--generer"))
                .transpose()?
                .unwrap_or(24),
        )
    } else {
        None
    };
    Ok(Command::Set {
        name,
        username: p.one("--identifiant")?,
        urls: p.all("--url"),
        tags: p.all("--tag"),
        remove_urls: p.all("--retirer-url"),
        remove_tags: p.all("--retirer-tag"),
        logins: p.all("--autre-identifiant"),
        remove_logins: p.all("--retirer-identifiant"),
        remove_apps: p.all("--retirer-application"),
        note: p.has("--note"),
        generate,
        locker: p.one("--casier")?,
    })
}

/// `"mv"`.
pub(super) fn mv(p: &Parsed) -> Result<Command, String> {
    p.max_positional(2)?;
    let id = p.one("--id")?;
    let locker = p.one("--casier")?;
    let yes = p.has("--oui");
    let (name, destination) = match (p.positional.as_slice(), &id) {
        ([name, destination], None) => (Some(name.clone()), Some(destination.clone())),
        ([destination], Some(_)) => (None, Some(destination.clone())),
        // Another locker: its root by default.
        ([name], None) if locker.is_some() => (Some(name.clone()), None),
        ([], Some(_)) if locker.is_some() => (None, None),
        _ => return Err(tr!("args.mv_usage")),
    };
    match (locker, destination) {
        (Some(locker), folder) => Ok(Command::MvLocker {
            name,
            id,
            locker,
            folder,
            yes,
        }),
        (None, Some(destination)) if !yes => Ok(Command::Mv {
            name,
            id,
            destination,
        }),
        _ => Err(tr!("args.mv_usage")),
    }
}

/// `"cle-ssh"`.
pub(super) fn ssh_key(p: &Parsed) -> Result<Command, String> {
    p.max_positional(3)?;
    let usage = || tr!("args.ssh_key_usage");
    Ok(
        match (
            p.positional.first().map(String::as_str),
            p.positional.get(1),
            p.positional.get(2),
        ) {
            (Some("ajouter"), Some(name), Some(file)) => Command::SshKeyAdd(SshKeyAdd {
                name: name.clone(),
                file: PathBuf::from(file),
                public: p.one("--publique")?.map(PathBuf::from),
                username: p.one("--identifiant")?,
                passphrase: p.has("--phrase"),
                locker: p.one("--casier")?,
                tags: p.all("--tag"),
            }),
            _ => return Err(usage()),
        },
    )
}
