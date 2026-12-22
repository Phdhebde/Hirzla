//! `hirzla` — command line client. Talks to the core; holds no key itself.
//!
//! Every command is one or a few requests of the local API (`docs/api-locale.md`). The
//! master password and the secrets only pass through erasing buffers, never through an
//! argument, an environment variable or a log.

#![forbid(unsafe_code)]

#[macro_use]
mod i18n;

mod args;
mod clipboard;
mod connections;
mod folders;
mod locker_export;
mod methods;
mod org;
mod policy_file;
mod selfmode;
mod server;
mod term;
mod totp;
mod update;
mod vault_new;
mod vaults;

use std::ffi::OsString;
use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use hirzla_core::auth::ServerRefusal;
use hirzla_core::client::router::{Route, RouteError, VaultRouter};
use hirzla_core::client::{sibling_core, Client, ClientError};
use hirzla_core::proto::{
    ApiValue, ErrorCode, ErrorReply, KdfParams, ListEntry, Reply, Request, Selector, SetChanges,
    StatusInfo, VaultState, MAX_PASSWORD,
};
use hirzla_core::registry::RegistryError;
use hirzla_core::transport::Endpoint;
use hirzla_keystore::platform::HardeningStatus;
use hirzla_vault::secret::{Field, SecretType};
use zeroize::Zeroizing;

use args::{Args, Command};

/// How long to wait for a core just started.
pub(crate) const START_TIMEOUT: Duration = Duration::from_secs(10);
/// Clipboard delay when the core gives none.
const DEFAULT_CLEAR_S: u64 = 30;

fn main() -> ExitCode {
    // Hardening waits for the core to have authorised this process (see `try_connect`):
    // on Linux a non-dumpable process hides its executable, which the core must read.
    hirzla_i18n::set_current(hirzla_i18n::Locale::for_command_line());
    let args = match args::parse(std::env::args_os().skip(1)) {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(2);
        }
    };
    if let Command::ClipboardHelper { seconds } = args.command {
        return clipboard::helper(seconds);
    }
    if args.command == Command::Version {
        say(&format!("hirzla {}", env!("CARGO_PKG_VERSION")));
        return ExitCode::SUCCESS;
    }
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("{}", tr!("main.error", msg = msg));
            ExitCode::FAILURE
        }
    }
}

// -----------------------------------------------------------------------------------------
// Messages
// -----------------------------------------------------------------------------------------

fn refusal_message(e: &ErrorReply) -> String {
    match e.code {
        ErrorCode::Malformed => tr!("refusal.malformed"),
        ErrorCode::UnsupportedVersion | ErrorCode::UnknownOperation => {
            tr!("refusal.unsupported_version")
        }
        ErrorCode::Unauthorized => tr!("refusal.unauthorized"),
        ErrorCode::NoVault => tr!("refusal.no_vault"),
        ErrorCode::VaultExists => tr!("refusal.vault_exists"),
        ErrorCode::Locked => tr!("refusal.locked"),
        ErrorCode::AlreadyUnlocked => tr!("refusal.already_unlocked"),
        ErrorCode::UnlockFailed => tr!("refusal.unlock_failed"),
        ErrorCode::Throttled => tr!("refusal.throttled", s = e.retry_after_s.unwrap_or(1)),
        ErrorCode::NotFound => tr!("refusal.not_found"),
        ErrorCode::Ambiguous => tr!("refusal.ambiguous"),
        ErrorCode::InvalidInput => tr!("refusal.invalid_input"),
        ErrorCode::Unsupported => tr!("refusal.unsupported"),
        ErrorCode::Busy => tr!("refusal.busy"),
        ErrorCode::Corrupt => tr!("refusal.corrupt"),
        ErrorCode::Internal => tr!("refusal.internal"),
        ErrorCode::PolicyEnforced => tr!("refusal.policy_enforced"),
        ErrorCode::AccountExpired => match e.detail {
            Some(t) => tr!("refusal.account_expired_on", date = selfmode::date(t)),
            None => tr!("refusal.account_expired"),
        },
        ErrorCode::PolicyUnreadable => tr!("refusal.policy_unreadable"),
    }
}

fn client_message(e: &ClientError) -> String {
    match e {
        ClientError::NotRunning => tr!("client.not_running"),
        ClientError::UnsafeEndpoint => tr!("client.unsafe_endpoint"),
        ClientError::UntrustedCore(ServerRefusal::SignatureNotAccepted) => {
            tr!("client.signature_not_accepted")
        }
        ClientError::UntrustedCore(_) => tr!("client.untrusted_core"),
        ClientError::Refused(r) => refusal_message(r),
        ClientError::Protocol => tr!("client.protocol"),
        ClientError::Io(_) => tr!("client.io"),
    }
}

/// The reply of a request of a family, or the text of its refusal (`refusal`) or of the
/// client error.
fn family<T, C>(
    result: Result<Result<T, C>, ClientError>,
    refusal: impl FnOnce(C) -> String,
) -> Result<T, String> {
    result.map_err(|e| client_message(&e))?.map_err(refusal)
}

fn registry_message(e: RegistryError) -> String {
    match e {
        RegistryError::Malformed => tr!("registry.malformed"),
        RegistryError::SymlinkInPath => tr!("registry.symlink"),
        RegistryError::NotPrivate => tr!("registry.not_private"),
        RegistryError::TooManyVaults => tr!("registry.too_many"),
        RegistryError::InvalidAlias => tr!("registry.invalid_alias"),
        RegistryError::InvalidPath => tr!("registry.invalid_path"),
        RegistryError::DuplicateAlias => tr!("registry.duplicate_alias"),
        RegistryError::DuplicateVault => tr!("registry.duplicate_vault"),
        RegistryError::UnknownAlias => tr!("registry.unknown_alias"),
        RegistryError::NoVault => tr!("registry.no_vault"),
        RegistryError::NotAVault => tr!("registry.not_a_vault"),
        RegistryError::VaultMismatch => tr!("registry.vault_mismatch"),
        RegistryError::Io => tr!("registry.io"),
    }
}

fn route_message(e: &RouteError) -> String {
    match e {
        RouteError::Registry(e) => registry_message(*e),
        RouteError::UnknownAlias => registry_message(RegistryError::UnknownAlias),
        RouteError::NoDefault => tr!("route.no_default"),
        RouteError::NoEndpoint => tr!("route.no_endpoint"),
        RouteError::WrongVault => tr!("route.wrong_vault"),
        RouteError::CoreNotStarted => tr!("route.core_not_started"),
        RouteError::Client(e) => client_message(e),
    }
}

fn type_name(t: u64) -> String {
    match t {
        1 => tr!("type.password"),
        2 => tr!("type.ssh_key"),
        3 => tr!("type.totp"),
        4 => tr!("type.passkey"),
        5 => tr!("type.note"),
        6 => tr!("type.file"),
        7 => tr!("type.ssh"),
        8 => tr!("type.rdp"),
        _ => "?".into(),
    }
}

fn hardening_name(s: HardeningStatus) -> String {
    match s {
        HardeningStatus::Applied => tr!("hardening.applied"),
        HardeningStatus::Partial => tr!("hardening.partial"),
        HardeningStatus::Unsupported => tr!("hardening.unsupported"),
        HardeningStatus::Failed => tr!("hardening.failed"),
    }
}

use hirzla_crypto::util::to_hex as hex;

fn field_by_name(name: &str) -> Result<Field, String> {
    match name {
        "titre" | "title" => Ok(Field::Title),
        "identifiant" | "username" => Ok(Field::Username),
        "mot-de-passe" | "password" => Ok(Field::Password),
        "notes" | "note" => Ok(Field::Notes),
        _ => Err(tr!("main.unknown_field", name = name)),
    }
}

fn say(text: &str) {
    let _ = writeln!(std::io::stdout(), "{text}");
}

// -----------------------------------------------------------------------------------------
// Connection
// -----------------------------------------------------------------------------------------

struct Session {
    /// Where the core of the vault this command is for listens, and how to start it.
    route: Route,
    core: PathBuf,
}

/// The core executable this client expects: `--core`, or `hirzla-core` next to `hirzla`.
fn expected_core(args: &Args) -> Result<PathBuf, String> {
    match &args.core {
        Some(c) => Ok(c.clone()),
        None => Ok(sibling_core(
            &std::env::current_exe().map_err(|_| tr!("main.no_exe"))?,
        )),
    }
}

impl Session {
    fn new(args: &Args) -> Result<Session, String> {
        let default_endpoint =
            || Endpoint::default_for_user().map_err(|_| tr!("route.no_endpoint"));
        let route = if args.socket.is_some() || args.vault.is_some() {
            // Outside the vault registry, as before it existed (`docs/api-locale.md`
            // § 25.5): the endpoint given, and the vault passed to a core started here.
            let endpoint = match &args.socket {
                Some(s) => Endpoint::parse(s).map_err(|_| tr!("main.bad_endpoint"))?,
                None => default_endpoint()?,
            };
            let mut start_args = Vec::new();
            if let Some(s) = &args.socket {
                start_args.extend([OsString::from("--socket"), s.clone()]);
            }
            if let Some(v) = &args.vault {
                start_args.extend([OsString::from("--vault"), v.clone().into_os_string()]);
            }
            Route::unregistered(endpoint, args.socket.is_none(), start_args)
        } else {
            match (VaultRouter::for_user(), &args.vault_alias) {
                (Some(router), alias) => match router.route(alias.as_deref()) {
                    Ok(route) => route,
                    Err(RouteError::NoDefault) => return Err(vaults::no_default_message(&router)),
                    Err(e) => return Err(route_message(&e)),
                },
                // No configuration directory, hence no registry: the single vault, as before.
                (None, None) => Route::unregistered(default_endpoint()?, true, Vec::new()),
                (None, Some(_)) => return Err(registry_message(RegistryError::Io)),
            }
        };
        Ok(Session {
            route,
            core: expected_core(args)?,
        })
    }

    /// Connects, waits for the core to accept this process (one `Status` round trip, since
    /// the core reads this executable when it accepts), checks that it serves the vault of
    /// the route, then hardens this process. Nothing secret is read or held before that
    /// point.
    fn try_connect(&self) -> Result<Client, RouteError> {
        let client = self.route.connect(Some(&self.core))?;
        let _ = hirzla_keystore::platform::harden_process();
        Ok(client)
    }

    /// Connects; when `start` is set and no core runs, starts one, detached.
    fn connect(&self, start: bool) -> Result<Client, String> {
        let client = if start {
            self.route.connect_or_start(&self.core, START_TIMEOUT)
        } else {
            self.route.connect(Some(&self.core))
        }
        .map_err(|e| route_message(&e))?;
        let _ = hirzla_keystore::platform::harden_process();
        Ok(client)
    }

    /// The line that names the vault a command talked to, when it comes from the registry.
    fn vault_line(&self) -> Option<String> {
        self.route.entry.as_ref().map(|e| {
            tr!(
                "main.vault_line",
                alias = e.alias.as_str(),
                path = e.path.display()
            )
        })
    }
}

fn call(client: &mut Client, request: &Request) -> Result<Reply, String> {
    client.call(request).map_err(|e| client_message(&e))
}

fn status(client: &mut Client) -> Result<StatusInfo, String> {
    match call(client, &Request::Status)? {
        Reply::Status(s) => Ok(s),
        _ => Err(tr!("client.protocol")),
    }
}

fn list(client: &mut Client, query: Option<&str>, trash: bool) -> Result<Vec<ListEntry>, String> {
    match call(
        client,
        &Request::List {
            query: query.map(|q| Zeroizing::new(q.to_owned())),
            include_trash: trash,
        },
    )? {
        Reply::List { entries, .. } => Ok(entries),
        _ => Err(tr!("client.protocol")),
    }
}

fn print_entries(entries: &[ListEntry]) {
    let mut out = std::io::stdout();
    let width = (1..=8)
        .map(|t| type_name(t).chars().count())
        .max()
        .unwrap_or(0);
    for e in entries {
        let user = e.username.as_ref().map_or("", |u| u.as_str());
        let trash = if e.state == 1 {
            format!("  ({})", tr!("main.in_trash"))
        } else {
            String::new()
        };
        let _ = writeln!(
            out,
            "{}  {}  {}  {}{}",
            hex(&e.id[..4]),
            i18n::pad(&type_name(e.secret_type), width),
            e.title.as_str(),
            user,
            trash
        );
    }
}

/// Finds the secret meant by a name (exact title, case-insensitive, active secrets) or by
/// an identifier prefix (as shown by `ls`, trash included).
fn resolve(client: &mut Client, name: Option<&str>, id: Option<&str>) -> Result<ListEntry, String> {
    resolve_in(client, name, id, false)
}

/// Like [`resolve`]; a title is also looked for in the trash when `trash` is set.
fn resolve_in(
    client: &mut Client,
    name: Option<&str>,
    id: Option<&str>,
    trash: bool,
) -> Result<ListEntry, String> {
    let hits: Vec<ListEntry> = match (name, id) {
        (Some(name), _) => list(client, Some(name), trash)?
            .into_iter()
            .filter(|e| {
                e.title
                    .chars()
                    .flat_map(char::to_lowercase)
                    .eq(name.chars().flat_map(char::to_lowercase))
            })
            .collect(),
        (None, Some(prefix)) => {
            let prefix = prefix.to_ascii_lowercase();
            if prefix.len() < 4 || !prefix.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(tr!("main.bad_id"));
            }
            list(client, None, true)?
                .into_iter()
                .filter(|e| hex(&e.id).starts_with(&prefix))
                .collect()
        }
        (None, None) => return Err(tr!("main.no_secret_named")),
    };
    match hits.len() {
        1 => hits
            .into_iter()
            .next()
            .ok_or_else(|| tr!("main.secret_not_found")),
        0 => Err(tr!("main.secret_not_found")),
        _ => {
            eprintln!("{}", tr!("main.several_match"));
            let mut err = std::io::stderr();
            for e in &hits {
                let _ = writeln!(err, "  {}  {}", hex(&e.id[..4]), e.title.as_str());
            }
            Err(tr!("main.use_id"))
        }
    }
}

/// Gives a secret to the user: on the standard output if asked or if it is not a terminal,
/// otherwise on the clipboard with delayed clearing.
fn deliver(secret: &str, stdout: bool, clear_s: u64) -> Result<(), String> {
    let out = std::io::stdout();
    if stdout || !out.is_terminal() {
        let mut out = out.lock();
        out.write_all(secret.as_bytes())
            .and_then(|()| out.write_all(b"\n"))
            .and_then(|()| out.flush())
            .map_err(|_| tr!("main.stdout_failed"))
    } else {
        let clear_s = if clear_s == 0 {
            DEFAULT_CLEAR_S
        } else {
            clear_s
        };
        clipboard::copy_with_delayed_clear(secret, clear_s)?;
        eprintln!("{}", tr!("main.copied", s = clear_s));
        Ok(())
    }
}

// -----------------------------------------------------------------------------------------
// Commands
// -----------------------------------------------------------------------------------------

fn run(args: &Args) -> Result<(), String> {
    // Offline updates touch neither the core nor the network (ADR 0043).
    if let Command::Update(command) = &args.command {
        return update::run(command);
    }
    // The vault registry itself: no vault is chosen yet (ADR 0085).
    if let Command::Vaults(command) = &args.command {
        return vaults::run(args, command);
    }
    let session = Session::new(args)?;
    match &args.command {
        Command::Init { kdf } => {
            let mut c = session.connect(true)?;
            if status(&mut c)?.state != VaultState::Absent {
                // The core of a registered vault creates none (§ 25.3): a vault of more is
                // created through a provisional core (§ 25.9).
                return Err(if session.route.entry.is_some() {
                    tr!("main.init_exists")
                } else {
                    refusal_message(&ErrorReply::new(ErrorCode::VaultExists))
                });
            }
            let password = term::read_secret(&tr!("prompt.new_master"), true, MAX_PASSWORD)?;
            call(
                &mut c,
                &Request::Init {
                    password,
                    kdf: kdf.map(|(m_kib, t, p)| KdfParams { m_kib, t, p }),
                },
            )?;
            say(&tr!("main.created"));
            Ok(())
        }
        Command::Unlock => {
            let mut c = session.connect(true)?;
            match status(&mut c)?.state {
                VaultState::Unlocked => {
                    say(&tr!("main.already_unlocked"));
                    return Ok(());
                }
                VaultState::Absent => {
                    return Err(refusal_message(&ErrorReply::new(ErrorCode::NoVault)))
                }
                VaultState::Locked => {}
            }
            let password = term::read_secret(&tr!("prompt.master"), false, MAX_PASSWORD)?;
            match c.call(&Request::Unlock { password }) {
                Ok(_) => {}
                // A vault bound to a device whose hardware is not here (ADR 0087).
                Err(ClientError::Refused(e)) if e.code == ErrorCode::Unsupported => {
                    return Err(tr!("main.bound_elsewhere"));
                }
                Err(e) => return Err(client_message(&e)),
            }
            let s = status(&mut c)?;
            say(&tr!("main.unlocked", s = s.auto_lock_s));
            Ok(())
        }
        Command::UnlockHardware { rank } => methods::unlock(&session, *rank),
        Command::Methods(command) => methods::run(&session, command),
        Command::Lock => match session.try_connect() {
            Err(RouteError::Client(ClientError::NotRunning)) => {
                say(&tr!("main.locked_stopped"));
                Ok(())
            }
            Err(e) => Err(route_message(&e)),
            Ok(mut c) => {
                call(&mut c, &Request::Lock)?;
                say(&tr!("main.locked"));
                Ok(())
            }
        },
        Command::Status => match session.try_connect() {
            Err(RouteError::Client(ClientError::NotRunning)) => {
                if let Some(line) = session.vault_line() {
                    say(&line);
                }
                say(&tr!("main.status_stopped"));
                Ok(())
            }
            Err(e) => Err(route_message(&e)),
            Ok(mut c) => {
                let s = status(&mut c)?;
                if let Some(line) = session.vault_line() {
                    say(&line);
                }
                let state = match s.state {
                    VaultState::Absent => tr!("state.absent"),
                    VaultState::Locked => tr!("state.locked"),
                    VaultState::Unlocked => tr!("state.unlocked"),
                };
                say(&tr!(
                    "main.status",
                    version = s.core_version,
                    state = state,
                    lock = s.auto_lock_s,
                    clear = s.clipboard_clear_s,
                    memory = hardening_name(s.hardening.memory_locked),
                    dumps = hardening_name(s.hardening.dumps_disabled),
                    tracing = hardening_name(s.hardening.tracing_blocked),
                ));
                // ADR 0054: a Linux core whose memory is not locked says so, with the remedy.
                if cfg!(target_os = "linux") && s.hardening.memory_locked == HardeningStatus::Failed
                {
                    say(&tr!("main.memlock_warning"));
                }
                Ok(())
            }
        },
        Command::Stop => match session.try_connect() {
            Err(RouteError::Client(ClientError::NotRunning)) => {
                say(&tr!("main.core_not_running"));
                Ok(())
            }
            Err(e) => Err(route_message(&e)),
            Ok(mut c) => {
                call(&mut c, &Request::Shutdown)?;
                say(&tr!("main.stopped"));
                Ok(())
            }
        },
        Command::Ls { query, trash } => {
            let mut c = session.connect(false)?;
            let entries = list(&mut c, query.as_deref(), *trash)?;
            if entries.is_empty() {
                say(&tr!("main.no_secret"));
            } else {
                print_entries(&entries);
            }
            Ok(())
        }
        Command::Get {
            name,
            id,
            field,
            stdout,
        } => {
            let mut c = session.connect(false)?;
            let entry = resolve(&mut c, name.as_deref(), id.as_deref())?;
            let field = match field {
                Some(f) => field_by_name(f)?,
                None if entry.secret_type == SecretType::Note as u64 => Field::Notes,
                None => Field::Password,
            };
            let value = match call(
                &mut c,
                &Request::Read {
                    selector: Selector::Id {
                        locker: entry.locker,
                        id: entry.id,
                    },
                    field,
                },
            )? {
                Reply::Value(ApiValue::Text(t)) => t,
                Reply::Value(ApiValue::Bool(b)) => {
                    Zeroizing::new(if b { "oui" } else { "non" }.to_owned())
                }
                _ => return Err(tr!("client.protocol")),
            };
            let clear_s = status(&mut c)?.clipboard_clear_s;
            deliver(&value, *stdout, clear_s)
        }
        Command::Gen { spec, stdout } => {
            let mut c = session.connect(true)?;
            let generated = match c.call(&Request::GenerateWith { spec: spec.clone() }) {
                Ok(Reply::GeneratedWith(g)) => g,
                Ok(_) => return Err(tr!("client.protocol")),
                Err(ClientError::Refused(e)) if e.code == ErrorCode::InvalidInput => {
                    return Err(tr!("main.gen_refused"))
                }
                Err(e) => return Err(client_message(&e)),
            };
            let clear_s = status(&mut c)?.clipboard_clear_s;
            deliver(&generated.value, *stdout, clear_s)?;
            // On the error stream: the standard output may carry the value alone.
            let bits = generated.estimate.entropy_millibits / 100;
            let _ = writeln!(
                std::io::stderr(),
                "{}",
                tr!(
                    "main.entropy",
                    bits = bits / 10,
                    tenths = bits % 10,
                    qbits = bits / 20,
                    qtenths = bits / 2 % 10
                )
            );
            Ok(())
        }
        Command::Rm { name, id, purge } => {
            let mut c = session.connect(false)?;
            let entry = resolve(&mut c, name.as_deref(), id.as_deref())?;
            call(
                &mut c,
                &Request::Delete {
                    selector: Selector::Id {
                        locker: entry.locker,
                        id: entry.id,
                    },
                    purge: *purge,
                },
            )?;
            say(&if *purge {
                tr!("main.purged")
            } else {
                tr!("main.trashed")
            });
            Ok(())
        }
        command @ Command::Set { .. } => set(&session, command),
        Command::Server(command) => server::run_server(&session, command),
        Command::Locker(
            command @ (args::LockerCommand::Export { .. } | args::LockerCommand::Import { .. }),
        ) => locker_export::run(&session, command),
        Command::Locker(command) => server::run_locker(&session, command),
        Command::Quorum(command) => server::run_quorum(&session, command),
        Command::Quarantine(command) => server::run_quarantine(&session, command),
        Command::Org(command) => org::run(&session, command),
        Command::DeviceRevoke(command) => server::run_device_revoke(&session, command),
        Command::DeviceList => server::run_device_list(&session),
        Command::DeviceEnrol(command) => server::run_device_enrol(&session, command),
        Command::History {
            name,
            id,
            version,
            field,
            stdout,
        } => match (version, field) {
            (Some(v), Some(f)) => {
                selfmode::read_version(&session, name.as_deref(), id.as_deref(), *v, f, *stdout)
            }
            _ => selfmode::history(&session, name.as_deref(), id.as_deref()),
        },
        Command::Restore { name, id, version } => {
            selfmode::restore(&session, name.as_deref(), id.as_deref(), *version)
        }
        Command::ImportKdbx { file, key_file } => {
            selfmode::import_kdbx(&session, file, key_file.as_deref())
        }
        Command::Passwd => selfmode::change_password(&session),
        Command::Settings(change) => selfmode::settings(&session, change),
        Command::Recovery(what) => selfmode::recovery(&session, what),
        Command::Connection(command) => connections::run(&session, command),
        Command::SshKeyAdd(command) => connections::add_ssh_key(&session, command),
        Command::Folder(command) => folders::run(&session, command),
        Command::Mv {
            name,
            id,
            destination,
        } => folders::move_secret(&session, name.as_deref(), id.as_deref(), destination),
        Command::Totp(command) => totp::run(&session, command),
        Command::ClipboardHelper { .. }
        | Command::Update(_)
        | Command::Vaults(_)
        | Command::Version => Ok(()),
    }
}

/// `set`: creates the secret, or updates the active one with that exact title.
/// The URLs and tags to add to and remove from a secret, from what it holds now
/// (`ReadSets`, version 15): elements already there are not added again, absent ones not
/// removed.
fn set_changes(
    c: &mut Client,
    selector: &Selector,
    add_urls: &[String],
    add_tags: &[String],
    remove_urls: &[String],
    remove_tags: &[String],
) -> Result<SetChanges, String> {
    let Reply::Sets { urls, tags } = call(
        c,
        &Request::ReadSets {
            selector: selector.clone(),
        },
    )?
    else {
        return Err(tr!("client.protocol"));
    };
    let next = |old: &[Zeroizing<String>], add: &[String], remove: &[String]| {
        let mut out: Vec<Zeroizing<String>> = old.to_vec();
        out.extend(add.iter().map(|a| Zeroizing::new(a.clone())));
        out.retain(|x| !remove.iter().any(|r| r == x.as_str()));
        out
    };
    let new_urls = next(&urls, add_urls, remove_urls);
    let new_tags = next(&tags, add_tags, remove_tags);
    Ok(SetChanges::between(&urls, &new_urls, &tags, &new_tags))
}

fn set(session: &Session, command: &Command) -> Result<(), String> {
    let Command::Set {
        name,
        username,
        urls,
        tags,
        remove_urls,
        remove_tags,
        note,
        generate,
        locker,
    } = command
    else {
        return Ok(());
    };
    let touches_sets =
        !(urls.is_empty() && tags.is_empty() && remove_urls.is_empty() && remove_tags.is_empty());
    let (name, username, note, generate) = (name.as_str(), username.as_deref(), *note, *generate);
    let z = |s: &str| Zeroizing::new(s.to_owned());
    let mut c = session.connect(false)?;
    let locker = locker
        .as_deref()
        .map(|l| server::resolve_locker(&mut c, l))
        .transpose()?;
    // An existing active secret with that exact title is updated; none, it is created.
    let existing: Vec<ListEntry> = list(&mut c, Some(name), false)?
        .into_iter()
        .filter(|e| {
            e.title
                .chars()
                .flat_map(char::to_lowercase)
                .eq(name.chars().flat_map(char::to_lowercase))
                && locker.is_none_or(|l| l == e.locker)
        })
        .collect();
    if existing.len() > 1 {
        return Err(refusal_message(&ErrorReply::new(ErrorCode::Ambiguous)));
    }
    let existing = existing.into_iter().next();
    let is_note = match &existing {
        Some(e) => e.secret_type == SecretType::Note as u64,
        None => note,
    };
    let value_field = if is_note {
        Field::Notes
    } else {
        Field::Password
    };
    if is_note && generate.is_some() {
        return Err(tr!("main.generate_note"));
    }
    if existing.is_none() && !(remove_urls.is_empty() && remove_tags.is_empty()) {
        return Err(tr!("main.remove_new"));
    }
    // Only URLs or tags to change on an existing secret: its value is not asked again.
    if let Some(e) = existing
        .as_ref()
        .filter(|_| touches_sets && username.is_none() && generate.is_none() && !note)
    {
        let selector = Selector::Id {
            locker: e.locker,
            id: e.id,
        };
        let sets = set_changes(&mut c, &selector, urls, tags, remove_urls, remove_tags)?;
        if sets.is_empty() {
            say(&tr!("main.nothing_to_change"));
            return Ok(());
        }
        call(
            &mut c,
            &Request::Update {
                selector,
                set: Vec::new(),
                clear: Vec::new(),
                sets,
            },
        )?;
        say(&tr!("main.updated"));
        return Ok(());
    }

    let value = match generate {
        Some(length) => match call(
            &mut c,
            &Request::Generate {
                length,
                classes: hirzla_core::proto::classes::ALL,
            },
        )? {
            Reply::Generated(p) => p,
            _ => return Err(tr!("client.protocol")),
        },
        None if is_note && !term::interactive() => term::read_all_stdin(term::MAX_SECRET)?,
        None => term::read_secret(&tr!("prompt.value", name = name), true, term::MAX_SECRET)?,
    };

    let mut fields = vec![(value_field, ApiValue::Text(value))];
    if let Some(u) = username {
        if is_note {
            return Err(tr!("main.username_note"));
        }
        fields.push((Field::Username, ApiValue::Text(z(u))));
    }
    match existing {
        Some(e) => {
            let selector = Selector::Id {
                locker: e.locker,
                id: e.id,
            };
            let sets = if touches_sets {
                set_changes(&mut c, &selector, urls, tags, remove_urls, remove_tags)?
            } else {
                SetChanges::default()
            };
            call(
                &mut c,
                &Request::Update {
                    selector,
                    set: fields,
                    clear: Vec::new(),
                    sets,
                },
            )?;
            say(&tr!("main.updated"));
        }
        None => {
            fields.insert(0, (Field::Title, ApiValue::Text(z(name))));
            call(
                &mut c,
                &Request::Create {
                    locker,
                    secret_type: if is_note {
                        SecretType::Note
                    } else {
                        SecretType::Password
                    },
                    fields,
                    urls: urls.iter().map(|u| z(u)).collect(),
                    tags: tags.iter().map(|t| z(t)).collect(),
                },
            )?;
            say(&tr!("main.created_secret"));
        }
    }
    Ok(())
}
