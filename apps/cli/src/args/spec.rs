//! The options of every command, in one table: whether an option takes a value and
//! whether a command accepts it both derive from it.

use crate::methods::{ACCEPT_CLASSICAL_FLAG, WITHOUT_RECOVERY_FLAG};

use super::{connections, entries, gen, profiles, server, session};
use super::{gen::GEN_OPTIONS, number, usage, Command};

/// What follows an option on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Arity {
    /// Nothing: the option is a flag.
    Flag,
    /// One value, always.
    Value,
    /// A number, if the next argument is one (`--generer [TAILLE]`).
    OptionalNumber,
}

/// An option of a command.
#[derive(Debug, Clone, Copy)]
pub(super) struct Opt {
    pub(super) name: &'static str,
    pub(super) arity: Arity,
}

pub(super) const fn flag(name: &'static str) -> Opt {
    Opt {
        name,
        arity: Arity::Flag,
    }
}

pub(super) const fn value(name: &'static str) -> Opt {
    Opt {
        name,
        arity: Arity::Value,
    }
}

const KDF: [Opt; 3] = [
    value("--kdf-memory"),
    value("--kdf-passes"),
    value("--kdf-lanes"),
];

/// A builder of a command from its arguments.
type Builder = fn(&Parsed) -> Result<Command, String>;

/// Every command: its name, the options it accepts (its subcommands narrow them further)
/// and its builder.
const COMMANDS: &[(&str, &[Opt], Builder)] = &[
    ("init", &KDF, session::init),
    ("ls", &[flag("--corbeille"), value("--casier")], entries::ls),
    ("unlock", &[flag("--materiel")], session::unlock),
    (
        "methods",
        &[flag(ACCEPT_CLASSICAL_FLAG), flag(WITHOUT_RECOVERY_FLAG)],
        session::methods,
    ),
    (
        "get",
        &[value("--champ"), value("--id"), flag("--stdout")],
        entries::get_or_rm,
    ),
    (
        "set",
        &[
            value("--identifiant"),
            value("--url"),
            value("--tag"),
            value("--retirer-url"),
            value("--retirer-tag"),
            value("--autre-identifiant"),
            value("--retirer-identifiant"),
            value("--retirer-application"),
            flag("--note"),
            Opt {
                name: "--generer",
                arity: Arity::OptionalNumber,
            },
            value("--casier"),
        ],
        entries::set,
    ),
    (
        "connexion",
        &[
            value("--hote"),
            value("--port"),
            value("--identifiant"),
            value("--domaine"),
            value("--cle"),
            value("--rebond"),
            value("--empreinte"),
            flag("--mot-de-passe"),
            value("--casier"),
            value("--tag"),
            value("--id"),
            value("--titre"),
            value("--effacer"),
        ],
        connections::connection,
    ),
    (
        "profil",
        &[
            value("--civilite"),
            value("--prenom"),
            value("--autres-prenoms"),
            value("--nom"),
            value("--naissance"),
            value("--societe"),
            value("--mail"),
            value("--telephone"),
            value("--adresse"),
            value("--code-postal"),
            value("--ville"),
            value("--region"),
            value("--pays"),
            value("--casier"),
            value("--tag"),
            value("--id"),
            value("--titre"),
            value("--effacer"),
        ],
        profiles::profile,
    ),
    (
        "dossier",
        &[value("--casier"), flag("--oui")],
        connections::folder,
    ),
    (
        "mv",
        &[value("--id"), value("--casier"), flag("--oui")],
        entries::mv,
    ),
    (
        "cle-ssh",
        &[
            value("--publique"),
            value("--identifiant"),
            flag("--phrase"),
            value("--casier"),
            value("--tag"),
        ],
        entries::ssh_key,
    ),
    (
        "serveur",
        &[value("--sortie"), value("--ac"), value("--empreinte")],
        server::server,
    ),
    (
        "casier",
        &[value("--empreinte"), flag("--mot-de-passe"), value("--nom")],
        server::locker,
    ),
    ("appareil", &[flag("--oui")], server::device),
    ("organisation", &[value("--echeance")], server::organisation),
    (
        "coffres",
        &[flag("--defaut"), KDF[0], KDF[1], KDF[2]],
        session::vaults,
    ),
    (
        "mise-a-jour",
        &[value("--repertoire"), value("--cle-editeur")],
        session::update,
    ),
    ("rm", &[flag("--purger"), value("--id")], entries::get_or_rm),
    (
        "totp",
        &[
            value("--id"),
            flag("--stdout"),
            flag("--suivant"),
            flag("--definir"),
            flag("--retirer"),
            flag("--creer"),
            value("--identifiant"),
            value("--casier"),
            value("--tag"),
        ],
        entries::totp,
    ),
    (
        "history",
        &[
            value("--id"),
            value("--version"),
            value("--champ"),
            flag("--stdout"),
        ],
        entries::history_or_restore,
    ),
    (
        "restore",
        &[value("--id"), value("--version")],
        entries::history_or_restore,
    ),
    (
        "import-kdbx",
        &[value("--fichier-cle")],
        entries::import_kdbx,
    ),
    (
        "settings",
        &[
            value("--verrouillage"),
            value("--presse-papiers"),
            value("--veille"),
            value("--session"),
        ],
        session::settings,
    ),
    ("gen", GEN_OPTIONS, gen::gen),
    ("lock", &[], session::lock),
    ("status", &[], session::status),
    ("stop", &[], session::stop),
    ("passwd", &[], session::passwd),
    ("recovery", &[], session::recovery),
    ("__clipboard", &[], session::clipboard_helper),
    ("accord", &[], server::quorum),
    ("quarantaine", &[], server::quarantine),
];

/// The options `command` accepts, and its builder; an unknown command accepts none.
pub(super) fn command(name: &str) -> (&'static [Opt], Option<Builder>) {
    COMMANDS
        .iter()
        .find(|(c, _, _)| *c == name)
        .map_or((&[], None), |(_, options, build)| (*options, Some(*build)))
}

/// What follows `option`, whatever the command: an option has the same arity in every
/// command (checked by a test), so a value is taken even when the command refuses the
/// option, and the refusal names the option rather than its value.
pub(super) fn arity(option: &str) -> Arity {
    COMMANDS
        .iter()
        .flat_map(|(_, options, _)| options.iter())
        .find(|o| o.name == option)
        .map_or(Arity::Flag, |o| o.arity)
}

/// The arguments of a command, read once its name is known.
pub(super) struct Parsed {
    pub(super) command: String,
    pub(super) positional: Vec<String>,
    pub(super) flags: Vec<(String, Option<String>)>,
}

impl Parsed {
    pub(super) fn has(&self, name: &str) -> bool {
        self.flags.iter().any(|(f, _)| f == name)
    }

    /// The value of an option given at most once.
    pub(super) fn one(&self, name: &str) -> Result<Option<String>, String> {
        let mut values = self
            .flags
            .iter()
            .filter(|(f, _)| f == name)
            .filter_map(|(_, v)| v.clone());
        let first = values.next();
        if values.next().is_some() {
            return Err(tr!("args.once", option = name));
        }
        Ok(first)
    }

    /// Every value of a repeatable option.
    pub(super) fn all(&self, name: &str) -> Vec<String> {
        self.flags
            .iter()
            .filter(|(f, _)| f == name)
            .filter_map(|(_, v)| v.clone())
            .collect()
    }

    pub(super) fn max_positional(&self, n: usize) -> Result<(), String> {
        if self.positional.len() > n {
            Err(format!(
                "{}\n\n{}",
                tr!("args.too_many", command = self.command),
                usage()
            ))
        } else {
            Ok(())
        }
    }

    /// The positional argument `i` of the subcommand `label` (`"casier creer"`), which
    /// expects `what`.
    pub(super) fn arg(&self, i: usize, label: &str, what: &str) -> Result<String, String> {
        self.positional
            .get(i)
            .cloned()
            .ok_or_else(|| tr!("args.expects", command = label, what = what))
    }

    /// Refuses every option of the subcommand `label` but `names`.
    pub(super) fn only(&self, label: &str, names: &[&str]) -> Result<(), String> {
        match self
            .flags
            .iter()
            .find(|(f, _)| !names.contains(&f.as_str()))
        {
            Some((f, _)) => Err(tr!("args.unknown_option_for", command = label, option = f)),
            None => Ok(()),
        }
    }

    /// The explicit derivation cost of a vault to create (`init`, `coffres creer`).
    pub(super) fn kdf_cost(&self) -> Result<Option<(u32, u32, u32)>, String> {
        let m = self.one("--kdf-memory")?;
        let t = self.one("--kdf-passes")?;
        let p = self.one("--kdf-lanes")?;
        match (m, t, p) {
            (None, None, None) => Ok(None),
            (Some(m), Some(t), p) => Ok(Some((
                number(&m, "--kdf-memory")?,
                number(&t, "--kdf-passes")?,
                p.map(|p| number(&p, "--kdf-lanes"))
                    .transpose()?
                    .unwrap_or(1),
            ))),
            _ => Err(tr!("args.kdf_together")),
        }
    }
}

/// The refusal of an unknown subcommand of `command`, followed by the help.
pub(super) fn unknown_subcommand(command: &str) -> String {
    format!(
        "{}\n\n{}",
        tr!("args.unknown_subcommand", command = command),
        usage()
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::panic)]
    use super::*;

    /// Whether an option takes a value is read across commands: it must agree everywhere.
    #[test]
    fn an_option_has_one_arity() {
        for (_, options, _) in COMMANDS {
            for o in options.iter() {
                assert_eq!(arity(o.name), o.arity, "{}", o.name);
            }
        }
    }

    #[test]
    fn a_command_is_listed_once() {
        for (i, (c, _, _)) in COMMANDS.iter().enumerate() {
            assert!(
                COMMANDS[i + 1..].iter().all(|(d, _, _)| d != c),
                "{c} listed twice"
            );
        }
    }
}
