//! Command-line arguments of `hirzla`. Hand-written so that every message comes from the
//! catalogs of the CLI (ADR 0096), in the language of the user; no secret is ever accepted
//! as an argument (it would show in the process list).

use std::ffi::OsString;
use std::path::PathBuf;

use hirzla_core::generator::Spec;

use crate::methods::MethodsCommand;
use crate::selfmode::{Recovery, SettingsChange};

mod connections;
mod entries;
mod gen;
mod profiles;
mod server;
mod session;
mod spec;

use spec::{Arity, Parsed};

/// The help of `hirzla`, in the language of the user. Command names, option names and
/// placeholders stay French in every language: they are what the user types.
pub fn usage() -> String {
    tr!("usage")
}

/// A command of the server mode (`docs/api-locale.md` § 15.6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerCommand {
    Identity {
        output: Option<PathBuf>,
    },
    Join {
        url: String,
        ca: PathBuf,
        fingerprint: Option<String>,
    },
    /// With an invitation link (ADR 0046): the text, or `@FILE`.
    JoinLink {
        link: String,
    },
    Confirm {
        fingerprint: String,
    },
    Status,
    Sync,
    /// The invitation link of the joined server, with its QR code (ADR 0081).
    Invitation,
    /// Set (or, empty, withdraw) the display name of the member (ADR 0069).
    Name {
        name: String,
    },
    /// Search members by display name.
    Search {
        text: String,
    },
    /// Record a fingerprint compared out of band.
    Verify {
        member: String,
        fingerprint: String,
    },
}

/// `hirzla organisation` (`docs/api-locale.md` § 27.5, ADR 0086).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrgCommand {
    /// 200: the policy applied to this vault.
    Policy,
    /// 201: creates the policy locker.
    CreatePolicyLocker,
    /// 202: confirms the fingerprint of the pinned policy locker.
    Confirm { fingerprint: String },
    /// 204: the accounts of the policy locker.
    Accounts,
    /// 203: sets the kind of an account, with its deadline.
    Kind {
        member: String,
        kind: String,
        deadline: Option<String>,
    },
    /// 205: proposes the rules of a file, for the quorum.
    Propose { file: PathBuf },
}

/// What a quorum request does (`docs/api-locale.md` § 15.8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuorumWhat {
    Removal { member: String },
    RoleChange { member: String, role: String },
    Policy { quorum: u64 },
}

/// A command on approvals (`docs/api-locale.md` § 15.6, ADR 0044). Texts may be `@FILE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuorumCommand {
    Prepare {
        locker: String,
        what: QuorumWhat,
    },
    Inspect {
        offer: String,
    },
    Approve {
        offer: String,
    },
    Collect {
        token: String,
    },
    List {
        locker: Option<String>,
    },
    Apply {
        request: String,
    },
    Cancel {
        request: String,
    },
    /// ADR 0070.
    Send {
        request: String,
    },
    Inbox,
    Respond {
        request: String,
        accept: bool,
    },
}

/// `quarantaine CASIER [accepter|rejeter OP…]` (ADR 0045).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuarantineCommand {
    pub locker: String,
    /// `Some((accept, ops))` to decide.
    pub decide: Option<(bool, Vec<String>)>,
}

/// `appareil revoquer APPAREIL [--oui]` (ADR 0059).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceRevokeCommand {
    pub device: String,
    /// Confirmed on the command line: no question asked.
    pub yes: bool,
}

/// `appareil ajouter CODE` (ADR 0081).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceEnrolCommand {
    pub code: String,
}

/// `hirzla coffres` (`docs/api-locale.md` § 25.6, ADR 0085): the vault registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaultsCommand {
    /// The registered vaults and their state.
    List,
    /// Register an existing vault file.
    Add {
        alias: String,
        file: PathBuf,
        default: bool,
    },
    /// Create a Self vault through a provisional core and register it (§ 25.9).
    Create {
        alias: String,
        file: Option<PathBuf>,
        default: bool,
        kdf: Option<(u32, u32, u32)>,
    },
    /// Create a vault, join the server of an invitation link (a new account, ADR 0046)
    /// and register it.
    Join {
        alias: String,
        link: String,
        file: Option<PathBuf>,
        default: bool,
    },
    /// Enrol this device into the user's account on the server of the link (ADR 0081),
    /// which creates the vault, and register it.
    Enrol {
        alias: String,
        link: String,
        file: Option<PathBuf>,
        default: bool,
    },
    /// Change an alias.
    Rename { alias: String, new_alias: String },
    /// Choose the default vault.
    Default { alias: String },
    /// Stop the core of a vault and remove it from the registry; its file is kept.
    Remove { alias: String },
    /// Erase a vault from this device, after two confirmations (ADR 0091).
    Erase { alias: String },
}

/// A command on shared lockers (`docs/api-locale.md` § 15.6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockerCommand {
    Create {
        name: String,
    },
    Members {
        locker: String,
    },
    Add {
        locker: String,
        member: String,
        role: String,
        fingerprint: Option<String>,
    },
    Remove {
        locker: String,
        member: String,
    },
    /// Encrypted export of a locker of the vault (ADR 0077).
    Export {
        locker: String,
        file: PathBuf,
        /// The user chooses the password instead of a drawn passphrase.
        choose_password: bool,
    },
    /// Import of an export into a new locker (ADR 0077).
    Import {
        file: PathBuf,
        name: Option<String>,
    },
}

/// Fields of a connection given on the command line (`docs/api-locale.md` § 17.5). The
/// password is never an argument: `password` asks for it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConnectionOptions {
    pub host: Option<String>,
    pub port: Option<u16>,
    pub username: Option<String>,
    pub domain: Option<String>,
    /// Title of an SSH key of the vault.
    pub key: Option<String>,
    /// Title of an SSH connection of the vault.
    pub jump: Option<String>,
    pub host_key: Option<String>,
    pub password: bool,
}

/// `connexion ssh|rdp|voir|modifier` (ADR 0067).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionCommand {
    Create {
        rdp: bool,
        name: String,
        options: ConnectionOptions,
        locker: Option<String>,
        tags: Vec<String>,
    },
    Show {
        name: Option<String>,
        id: Option<String>,
    },
    Update {
        name: Option<String>,
        id: Option<String>,
        options: ConnectionOptions,
        title: Option<String>,
        clear: Vec<String>,
    },
}

/// Details of a profile given on the command line, each under its name (`mail`, `ville`…).
pub type ProfileDetails = Vec<(&'static str, String)>;

/// `profil ajouter|voir|modifier` (ADR 0108).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileCommand {
    Create {
        name: String,
        details: ProfileDetails,
        locker: Option<String>,
        tags: Vec<String>,
    },
    Show {
        name: Option<String>,
        id: Option<String>,
    },
    Update {
        name: Option<String>,
        id: Option<String>,
        details: ProfileDetails,
        title: Option<String>,
        clear: Vec<String>,
    },
}

/// `dossier liste|creer|renommer|deplacer|supprimer` (ADR 0076). A CHEMIN separates names
/// with `/`; a `#` followed by at least 4 hexadecimal digits designates a folder by id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderCommand {
    List {
        locker: Option<String>,
    },
    Create {
        path: String,
        locker: Option<String>,
    },
    Rename {
        path: String,
        name: String,
        locker: Option<String>,
    },
    Move {
        path: String,
        destination: String,
        locker: Option<String>,
    },
    Delete {
        path: String,
        locker: Option<String>,
        yes: bool,
    },
}

/// `cle-ssh ajouter NOM FICHIER` (ADR 0067).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SshKeyAdd {
    pub name: String,
    pub file: PathBuf,
    pub public: Option<PathBuf>,
    pub username: Option<String>,
    pub passphrase: bool,
    pub locker: Option<String>,
    pub tags: Vec<String>,
}

/// An offline update command (ADR 0043).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateCommand {
    Verify {
        file: PathBuf,
        key: Option<PathBuf>,
    },
    Apply {
        file: PathBuf,
        dir: Option<PathBuf>,
        key: Option<PathBuf>,
    },
}

/// What to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Init {
        kdf: Option<(u32, u32, u32)>,
    },
    Unlock,
    /// `unlock --materiel [RANG]` (ADR 0075).
    UnlockHardware {
        rank: Option<u8>,
    },
    Methods(MethodsCommand),
    Lock,
    Ls {
        query: Option<String>,
        trash: bool,
        locker: Option<String>,
    },
    Get {
        name: Option<String>,
        id: Option<String>,
        field: Option<String>,
        stdout: bool,
    },
    Set {
        name: String,
        username: Option<String>,
        urls: Vec<String>,
        tags: Vec<String>,
        remove_urls: Vec<String>,
        remove_tags: Vec<String>,
        logins: Vec<String>,
        remove_logins: Vec<String>,
        remove_apps: Vec<String>,
        note: bool,
        generate: Option<u32>,
        locker: Option<String>,
    },
    Rm {
        name: Option<String>,
        id: Option<String>,
        purge: bool,
    },
    Gen {
        spec: Spec,
        stdout: bool,
    },
    History {
        name: Option<String>,
        id: Option<String>,
        version: Option<usize>,
        field: Option<String>,
        stdout: bool,
    },
    Restore {
        name: Option<String>,
        id: Option<String>,
        version: Option<usize>,
    },
    ImportKdbx {
        file: PathBuf,
        key_file: Option<PathBuf>,
    },
    Passwd,
    Settings(SettingsChange),
    Recovery(Recovery),
    Connection(ConnectionCommand),
    Profile(ProfileCommand),
    SshKeyAdd(SshKeyAdd),
    Folder(FolderCommand),
    /// `mv NOM|--id ID DESTINATION` (ADR 0076).
    Mv {
        name: Option<String>,
        id: Option<String>,
        destination: String,
    },
    /// `mv NOM|--id ID [DOSSIER] --casier CASIER [--oui]` (ADR 0103).
    MvLocker {
        name: Option<String>,
        id: Option<String>,
        locker: String,
        folder: Option<String>,
        yes: bool,
    },
    Totp(TotpCommand),
    Status,
    Stop,
    Server(ServerCommand),
    Locker(LockerCommand),
    Quorum(QuorumCommand),
    Quarantine(QuarantineCommand),
    /// `organisation …` (`docs/api-locale.md` § 27.5, ADR 0086).
    Org(OrgCommand),
    DeviceRevoke(DeviceRevokeCommand),
    /// `appareil liste`.
    DeviceList,
    DeviceEnrol(DeviceEnrolCommand),
    /// `coffres …` (ADR 0085).
    Vaults(VaultsCommand),
    Update(UpdateCommand),
    /// `--version`: prints the version of `hirzla`, without starting the core.
    Version,
    /// Internal: the clipboard helper process (`__clipboard SECONDS`).
    ClipboardHelper {
        seconds: u64,
    },
}

/// `hirzla totp` (`docs/api-locale.md` § 22.5): one secret, by name or `--id`, and what to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TotpCommand {
    pub name: Option<String>,
    pub id: Option<String>,
    pub action: TotpAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TotpAction {
    /// The current code, or with `next` the code of the next time step.
    Code { stdout: bool, next: bool },
    /// Add or replace the TOTP of the secret.
    Set,
    /// Remove the TOTP of the secret.
    Clear,
    /// Create a TOTP secret named `name`.
    Create {
        username: Option<String>,
        locker: Option<String>,
        tags: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub socket: Option<OsString>,
    pub core: Option<PathBuf>,
    pub vault: Option<PathBuf>,
    /// `--coffre ALIAS` or `HIRZLA_COFFRE`: the registered vault the command is for.
    pub vault_alias: Option<String>,
    pub command: Command,
}

fn text(v: OsString, what: &str) -> Result<String, String> {
    v.into_string()
        .map_err(|_| tr!("args.not_utf8", what = what))
}

fn number<T: std::str::FromStr>(v: &str, what: &str) -> Result<T, String> {
    v.parse().map_err(|_| tr!("args.number", what = what))
}

pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Args, String> {
    parse_with(args, &|name| std::env::var_os(name))
}

/// [`parse`] with the environment given: `HIRZLA_SOCKET`, `HIRZLA_VAULT` and `HIRZLA_COFFRE`
/// are read through `env`.
fn parse_with(
    args: impl IntoIterator<Item = OsString>,
    env: &dyn Fn(&str) -> Option<OsString>,
) -> Result<Args, String> {
    let mut it = args.into_iter().peekable();
    let mut socket = env("HIRZLA_SOCKET");
    let mut core = None;
    let mut vault = env("HIRZLA_VAULT").map(PathBuf::from);
    // An empty variable is no choice; an alias that is not UTF-8 names no vault.
    let env_alias = match env("HIRZLA_COFFRE").filter(|v| !v.is_empty()) {
        Some(v) => Some(text(v, "HIRZLA_COFFRE")?),
        None => None,
    };
    let mut vault_alias: Option<String> = None;
    let command = loop {
        let Some(arg) = it.next() else {
            return Err(usage());
        };
        let arg = text(arg, "argument")?;
        let mut value = |name: &str| {
            it.next()
                .ok_or_else(|| tr!("args.needs_value", option = name))
        };
        match arg.as_str() {
            "--socket" => socket = Some(value("--socket")?),
            "--core" => core = Some(PathBuf::from(value("--core")?)),
            "--vault" => vault = Some(PathBuf::from(value("--vault")?)),
            "--coffre" => vault_alias = Some(text(value("--coffre")?, "--coffre")?),
            "-h" | "--help" | "help" => return Err(usage()),
            "-V" | "--version" => {
                return Ok(Args {
                    socket,
                    core,
                    vault,
                    vault_alias: None,
                    command: Command::Version,
                })
            }
            _ if arg.starts_with('-') => {
                return Err(format!(
                    "{}\n\n{}",
                    tr!("args.unknown_option", option = arg),
                    usage()
                ))
            }
            _ => break arg,
        }
    };

    let mut positional: Vec<String> = Vec::new();
    let mut flags: Vec<(String, Option<String>)> = Vec::new();
    while let Some(arg) = it.next() {
        let arg = text(arg, "argument")?;
        match spec::arity(&arg) {
            Arity::OptionalNumber => {
                let next_is_number = it
                    .peek()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
                let v = if next_is_number {
                    it.next().map(|v| text(v, &arg)).transpose()?
                } else {
                    None
                };
                flags.push((arg, v));
            }
            Arity::Value => {
                let v = it
                    .next()
                    .ok_or_else(|| tr!("args.needs_value", option = arg))?;
                flags.push((arg.clone(), Some(text(v, &arg)?)));
            }
            Arity::Flag if arg.starts_with("--") => flags.push((arg, None)),
            Arity::Flag => positional.push(arg),
        }
    }

    let (allowed, build) = spec::command(&command);
    if let Some((f, _)) = flags
        .iter()
        .find(|(f, _)| !allowed.iter().any(|o| o.name == f))
    {
        return Err(tr!(
            "args.unknown_option_for",
            command = command,
            option = f
        ));
    }
    let Some(build) = build else {
        return Err(format!(
            "{}\n\n{}",
            tr!("args.unknown_command", command = command),
            usage()
        ));
    };
    let command = build(&Parsed {
        command,
        positional,
        flags,
    })?;

    // `--socket` and `--vault` name a core outside the registry (§ 25.5): with them, an
    // alias on the command line would be silently ignored, so it is refused; the alias of
    // the environment only gives way.
    let outside_registry = socket.is_some() || vault.is_some();
    if vault_alias.is_some() && outside_registry {
        return Err(tr!("args.vault_alias_combine"));
    }
    let vault_alias = vault_alias.or(env_alias.filter(|_| !outside_registry));
    Ok(Args {
        socket,
        core,
        vault,
        vault_alias,
        command,
    })
}

#[cfg(test)]
mod tests;
