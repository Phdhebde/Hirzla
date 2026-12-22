//! Commands on the core and the vault itself: creation, unlocking, methods, settings,
//! recovery, the registry of vaults, updates.

use std::path::PathBuf;

use crate::methods::{
    kind_from_name, MethodsCommand, ACCEPT_CLASSICAL_FLAG, WITHOUT_RECOVERY_FLAG,
};
use crate::selfmode::{Recovery, SettingsChange};

use super::spec::{unknown_subcommand, Parsed};
use super::{number, Command, UpdateCommand, VaultsCommand};

/// `"unlock"`, with the password or, with `--materiel`, a hardware method.
pub(super) fn unlock(p: &Parsed) -> Result<Command, String> {
    if !p.has("--materiel") {
        p.max_positional(0)?;
        return Ok(Command::Unlock);
    }
    p.max_positional(1)?;
    Ok(Command::UnlockHardware {
        rank: p
            .positional
            .first()
            .map(|r| number::<u8>(r, "RANG"))
            .transpose()?,
    })
}

/// A command without arguments.
fn bare(p: &Parsed, command: Command) -> Result<Command, String> {
    p.max_positional(0)?;
    Ok(command)
}

pub(super) fn lock(p: &Parsed) -> Result<Command, String> {
    bare(p, Command::Lock)
}

pub(super) fn status(p: &Parsed) -> Result<Command, String> {
    bare(p, Command::Status)
}

pub(super) fn stop(p: &Parsed) -> Result<Command, String> {
    bare(p, Command::Stop)
}

pub(super) fn passwd(p: &Parsed) -> Result<Command, String> {
    bare(p, Command::Passwd)
}

/// `"init"`.
pub(super) fn init(p: &Parsed) -> Result<Command, String> {
    p.max_positional(0)?;
    Ok(Command::Init { kdf: p.kdf_cost()? })
}

/// `"methods"`.
pub(super) fn methods(p: &Parsed) -> Result<Command, String> {
    let usage = || tr!("args.methods_usage");
    if p.has(WITHOUT_RECOVERY_FLAG) && p.positional.first().map(String::as_str) != Some("bind") {
        return Err(tr!(
            "args.flag_with",
            flag = WITHOUT_RECOVERY_FLAG,
            command = "methods bind"
        ));
    }
    Ok(Command::Methods(match p.positional.as_slice() {
        [a, k] if a == "add" => MethodsCommand::Add {
            kind: kind_from_name(k).ok_or_else(usage)?,
            accept_classical_risk: p.has(ACCEPT_CLASSICAL_FLAG),
        },
        _ if p.has(ACCEPT_CLASSICAL_FLAG) => {
            return Err(tr!(
                "args.flag_with",
                flag = ACCEPT_CLASSICAL_FLAG,
                command = "methods add"
            ))
        }
        [] => MethodsCommand::List,
        [a, r] if a == "remove" => MethodsCommand::Remove {
            rank: number(r, "RANG")?,
        },
        [a] if a == "bind" => MethodsCommand::Bind {
            without_recovery: p.has(WITHOUT_RECOVERY_FLAG),
        },
        [a] if a == "unbind" => MethodsCommand::Unbind,
        _ => return Err(usage()),
    }))
}

/// `"settings"`.
pub(super) fn settings(p: &Parsed) -> Result<Command, String> {
    p.max_positional(0)?;
    Ok(Command::Settings(SettingsChange {
        auto_lock_s: p
            .one("--verrouillage")?
            .map(|v| number(&v, "--verrouillage"))
            .transpose()?,
        clipboard_clear_s: p
            .one("--presse-papiers")?
            .map(|v| number(&v, "--presse-papiers"))
            .transpose()?,
        lock_on_sleep: p.one("--veille")?,
        lock_on_session_lock: p.one("--session")?,
    }))
}

/// `"recovery"`.
pub(super) fn recovery(p: &Parsed) -> Result<Command, String> {
    let usage = || tr!("args.recovery_usage");
    let (action, rest) = p.positional.split_first().ok_or_else(usage)?;
    Ok(Command::Recovery(match (action.as_str(), rest) {
        ("status", []) => Recovery::Status,
        ("remove", []) => Recovery::Remove,
        ("create", [t, n, dir]) => Recovery::Create {
            threshold: number(t, "T")?,
            count: number(n, "N")?,
            dir: PathBuf::from(dir),
        },
        ("unlock", files) if !files.is_empty() => Recovery::Unlock {
            files: files.iter().map(PathBuf::from).collect(),
        },
        _ => return Err(usage()),
    }))
}

/// `"coffres"`.
pub(super) fn vaults(p: &Parsed) -> Result<Command, String> {
    p.max_positional(4)?;
    let sub = p.positional.first().map(String::as_str);
    let creates = matches!(sub, Some("creer" | "rejoindre" | "enroler"));
    if p.has("--defaut") && !(creates || sub == Some("ajouter")) {
        return Err(tr!("args.default_only"));
    }
    if sub != Some("creer")
        && ["--kdf-memory", "--kdf-passes", "--kdf-lanes"]
            .iter()
            .any(|f| p.has(f))
    {
        return Err(tr!("args.kdf_only"));
    }
    let arg = |n: usize, what: &str| {
        p.positional.get(n).cloned().ok_or_else(|| {
            tr!(
                "args.expects",
                command = format!("coffres {}", sub.unwrap_or("")),
                what = what
            )
        })
    };
    let at_most = |n: usize| {
        if p.positional.len() > n {
            Err(tr!(
                "args.too_many",
                command = format!("coffres {}", sub.unwrap_or(""))
            ))
        } else {
            Ok(())
        }
    };
    Ok(Command::Vaults(match sub {
        None => VaultsCommand::List,
        Some("liste") => {
            at_most(1)?;
            VaultsCommand::List
        }
        Some("ajouter") => {
            at_most(3)?;
            VaultsCommand::Add {
                alias: arg(1, &tr!("what.alias_file"))?,
                file: PathBuf::from(arg(2, &tr!("what.alias_file"))?),
                default: p.has("--defaut"),
            }
        }
        Some("creer") => {
            at_most(3)?;
            VaultsCommand::Create {
                alias: arg(1, &tr!("what.alias_opt_file"))?,
                file: p.positional.get(2).map(PathBuf::from),
                default: p.has("--defaut"),
                kdf: p.kdf_cost()?,
            }
        }
        Some("rejoindre") => VaultsCommand::Join {
            alias: arg(1, &tr!("what.alias_link"))?,
            link: arg(2, &tr!("what.alias_link"))?,
            file: p.positional.get(3).map(PathBuf::from),
            default: p.has("--defaut"),
        },
        Some("enroler") => VaultsCommand::Enrol {
            alias: arg(1, &tr!("what.alias_link"))?,
            link: arg(2, &tr!("what.alias_link"))?,
            file: p.positional.get(3).map(PathBuf::from),
            default: p.has("--defaut"),
        },
        Some("renommer") => {
            at_most(3)?;
            VaultsCommand::Rename {
                alias: arg(1, &tr!("what.alias_new"))?,
                new_alias: arg(2, &tr!("what.alias_new"))?,
            }
        }
        Some("defaut") => {
            at_most(2)?;
            VaultsCommand::Default {
                alias: arg(1, &tr!("what.vault_alias"))?,
            }
        }
        Some("retirer") => {
            at_most(2)?;
            VaultsCommand::Remove {
                alias: arg(1, &tr!("what.vault_alias"))?,
            }
        }
        Some("supprimer") => {
            at_most(2)?;
            VaultsCommand::Erase {
                alias: arg(1, &tr!("what.vault_alias"))?,
            }
        }
        Some(_) => return Err(unknown_subcommand("coffres")),
    }))
}

/// `"mise-a-jour"`.
pub(super) fn update(p: &Parsed) -> Result<Command, String> {
    p.max_positional(2)?;
    let usage = || tr!("args.update_usage");
    let file = p.positional.get(1).map(PathBuf::from).ok_or_else(usage)?;
    let key = p.one("--cle-editeur")?.map(PathBuf::from);
    Ok(match p.positional.first().map(String::as_str) {
        Some("verifier") => {
            if p.has("--repertoire") {
                return Err(tr!(
                    "args.unknown_option_for",
                    command = "mise-a-jour verifier",
                    option = "--repertoire"
                ));
            }
            Command::Update(UpdateCommand::Verify { file, key })
        }
        Some("appliquer") => Command::Update(UpdateCommand::Apply {
            file,
            dir: p.one("--repertoire")?.map(PathBuf::from),
            key,
        }),
        _ => return Err(usage()),
    })
}

/// `"__clipboard"`.
pub(super) fn clipboard_helper(p: &Parsed) -> Result<Command, String> {
    p.max_positional(1)?;
    let seconds = p
        .positional
        .first()
        .map(|s| number(s, &tr!("args.duration")))
        .transpose()?
        .ok_or_else(|| tr!("args.duration_needed"))?;
    Ok(Command::ClipboardHelper { seconds })
}
