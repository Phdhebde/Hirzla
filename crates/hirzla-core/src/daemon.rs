//! The core process (`hirzla-core`): hardening, the listening loop, authorisation of each
//! client, one thread per connection, and automatic locking (`docs/api-locale.md`).

use std::ffi::OsString;
use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use hirzla_keystore::platform::{self, HardeningReport, HardeningStatus};
use zeroize::Zeroizing;

use hirzla_access::hornn::HornnTrust;
use hirzla_vault::export::ExportCost;
use hirzla_vault::model::Id16;

use crate::agent::proto::{AgentCode, AgentReply, AgentRequest, AGENT_OPS};
use crate::agent::service::{AgentConfig, AgentService};
#[cfg(any(target_os = "android", target_os = "ios"))]
use crate::auth::authorize_same_app;
use crate::auth::{authorize_client_profile, AllowList, ClientProfile};
use crate::codesign::{self, ClientSignatures, SignatureMode};
use crate::connections::proto::{ConnectionReply, ConnectionRequest, CONNECTION_OPS};
use crate::events::{Event, LockReason, Log, Refusal, VaultRefusal};
use crate::folders::proto::{FolderReply, FolderRequest, FOLDER_OPS};
use crate::i18n::{tr, trf};
use crate::locker_export::proto::{ExportCode, ExportReply, ExportRequest, EXPORT_OPS};
use crate::locker_export::service as export_service;
use crate::methods::proto::{MethodCode, MethodReply, MethodRequest, METHOD_OPS};
use crate::methods::service::{run_gesture, MethodRefusal, Prepared};
use crate::org::proto::{OrgReply, OrgRequest, ORG_OPS};
use crate::passkey::proto::{PasskeyCode, PasskeyReply, PasskeyRequest, PASSKEY_OPS};
use crate::profiles::proto::{ProfileReply, ProfileRequest, PROFILE_OPS};
use crate::proto::{
    peek_op, read_frame, write_frame, ErrorCode, ErrorReply, FrameError, Op, Reply, Request,
};
use crate::release::{self, PublisherKeys};
use crate::selfmode::import;
use crate::selfmode::proto::{SelfCode, SelfReply, SelfRequest, SystemEventKind, SELF_OPS};
use crate::selfmode::service::SelfRefusal;
use crate::server_mode::proto::{is_server_op, ServerCode, ServerReply, ServerRequest};
use crate::service::{vault_file_refusal, Config, Core};
use crate::ssh::proto::{SshReply, SshRequest, SSH_OPS};
use crate::ssh::service as ssh_service;
use crate::totp::proto::{TotpReply, TotpRequest, TOTP_OPS};
use crate::transfer::proto::{TransferReply, TransferRequest, TRANSFER_OPS};
use crate::transport::{Connection, Endpoint, Listener};

/// Most connections served at once.
const MAX_CONNECTIONS: usize = 16;
/// Most refusals being answered at once; beyond, a refused connection is closed at once.
const MAX_REFUSALS: usize = 16;
/// Most bytes read (and discarded) from a refused client before answering.
const MAX_REFUSAL_READ: usize = 4096;
/// An idle connection is closed after this delay (Unix; Windows pipes have no read timeout).
const IDLE_TIMEOUT: Duration = Duration::from_secs(15 * 60);
/// Time left to a refused client to send its first request before the refusal is sent.
const REFUSAL_TIMEOUT: Duration = Duration::from_secs(2);
/// Period of the automatic lock check.
const TICK: Duration = Duration::from_millis(250);
/// Time left to the client of a provisional core to connect before that core stops
/// (`docs/api-locale.md` § 25.9).
const PROVISIONAL_GRACE: Duration = Duration::from_secs(30);

/// Which clients the core admits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientPolicy {
    /// The executables of the allow lists, signed as the build requires (ADR 0015, 0042).
    Executables,
    /// Android (ADR 0080 § 2): the processes of this application's UID, whatever their
    /// executable. iOS (ADR 0090 § 2): the application's own process, the only one that can
    /// reach a socket in its sandboxed container. Only there: anywhere else it would admit
    /// every program of the user.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    SameApp,
}

/// Options of the core process.
#[derive(Debug, Clone)]
pub struct Options {
    /// Which clients are admitted.
    pub clients: ClientPolicy,
    /// Where to listen.
    pub endpoint: Endpoint,
    /// The vault file.
    pub vault: PathBuf,
    /// The registered vault this core is started for (`--vault-id`, `docs/api-locale.md`
    /// § 25.3): the file must carry this identifier, at start and at every opening.
    pub vault_id: Option<Id16>,
    /// Provisional core (`--provisional`, `docs/api-locale.md` § 25.9): started to create a
    /// vault at a path where nothing exists, and stopped with its last client.
    pub provisional: bool,
    /// Log file; standard error when absent.
    pub log: Option<PathBuf>,
    /// Allowed client executables; the default list when absent.
    pub allow: Option<Vec<PathBuf>>,
    /// Executables given the browser profile (`docs/api-locale.md` § 3.1); the native host
    /// next to the core when absent and `allow` is absent, none when only `allow` is given.
    pub allow_browser: Option<Vec<PathBuf>>,
    /// Automatic lock delay overriding the vault's setting.
    pub auto_lock: Option<Duration>,
    /// Agent profile (`docs/integration-hornn.md`): Hornn's issuer and the file of its
    /// hybrid verification key. Both or neither.
    pub hornn: Option<(Id16, PathBuf)>,
    /// Whether client signatures are checked (ADR 0042).
    pub client_signatures: SignatureMode,
    /// Publisher key file for the client manifest (development builds only); the keys
    /// compiled into the core when absent.
    pub publisher_key: Option<PathBuf>,
    /// Client manifest (development builds only); when absent, `hirzla-clients.manifest`
    /// next to the core, or the fixed path of a macOS delivery build (ADR 0065). A delivery
    /// build refuses this option on every system.
    pub client_manifest: Option<PathBuf>,
}

/// The usage line, in the current language (ADR 0096); the options never change.
fn usage() -> String {
    tr("usage")
}

/// The default vault file: `$XDG_DATA_HOME/hirzla/coffre.hirzla` (or
/// `~/.local/share/hirzla/…`) on Linux, `~/Library/Application Support/Hirzla/coffre.hirzla`
/// on macOS, `%APPDATA%\Hirzla\coffre.hirzla` on Windows.
#[must_use]
pub fn default_vault_path() -> Option<PathBuf> {
    let var = |n: &str| {
        std::env::var_os(n)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    let dir = if cfg!(windows) {
        var("APPDATA").map(|d| d.join("Hirzla"))
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library").join("Application Support").join("Hirzla"))
    } else {
        var("XDG_DATA_HOME")
            .or_else(|| var("HOME").map(|h| h.join(".local").join("share")))
            .map(|d| d.join("hirzla"))
    };
    dir.map(|d| d.join("coffre.hirzla"))
}

/// Parses the arguments of `hirzla-core`. Environment fallbacks: `HIRZLA_SOCKET`,
/// `HIRZLA_VAULT`. With `--vault-id` and no endpoint given, the core listens on the endpoint
/// of that vault (`docs/api-locale.md` § 25.2).
///
/// # Errors
/// A message for the user, in the current language (French unless the entry point chose
/// another).
pub fn parse_args(args: impl IntoIterator<Item = OsString>) -> Result<Options, String> {
    let mut endpoint = std::env::var_os("HIRZLA_SOCKET");
    let mut vault = std::env::var_os("HIRZLA_VAULT").map(PathBuf::from);
    let mut vault_id: Option<Id16> = None;
    let mut provisional = false;
    let mut log = None;
    let mut allow: Option<Vec<PathBuf>> = None;
    let mut allow_browser: Option<Vec<PathBuf>> = None;
    let mut auto_lock = None;
    let mut hornn_issuer: Option<Id16> = None;
    let mut hornn_key: Option<PathBuf> = None;
    let mut client_signatures = SignatureMode::default_for_build();
    let mut publisher_key: Option<PathBuf> = None;
    let mut client_manifest: Option<PathBuf> = None;
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| {
            it.next()
                .ok_or_else(|| trf("arg.needs_value", &[("option", &name), ("usage", &usage())]))
        };
        match arg.to_str() {
            Some("--socket") => endpoint = Some(value("--socket")?),
            Some("--vault") => vault = Some(PathBuf::from(value("--vault")?)),
            Some("--vault-id") => {
                let v = value("--vault-id")?;
                vault_id = Some(
                    v.to_str()
                        .and_then(parse_id16)
                        .ok_or_else(|| tr("arg.vault_id"))?,
                );
            }
            Some("--provisional") => provisional = true,
            Some("--log") => log = Some(PathBuf::from(value("--log")?)),
            Some("--allow-exe") => allow
                .get_or_insert_with(Vec::new)
                .push(PathBuf::from(value("--allow-exe")?)),
            Some("--allow-browser-exe") => allow_browser
                .get_or_insert_with(Vec::new)
                .push(PathBuf::from(value("--allow-browser-exe")?)),
            Some("--auto-lock") => {
                let v = value("--auto-lock")?;
                let s: u64 = v
                    .to_str()
                    .and_then(|s| s.parse().ok())
                    .filter(|s| (1..=86_400).contains(s))
                    .ok_or_else(|| tr("arg.auto_lock"))?;
                auto_lock = Some(Duration::from_secs(s));
            }
            Some("--hornn-issuer") => {
                let v = value("--hornn-issuer")?;
                hornn_issuer = Some(
                    v.to_str()
                        .and_then(parse_id16)
                        .ok_or_else(|| tr("arg.hornn_issuer"))?,
                );
            }
            Some("--hornn-key") => hornn_key = Some(PathBuf::from(value("--hornn-key")?)),
            Some("--client-signatures") => {
                client_signatures = match value("--client-signatures")?.to_str() {
                    Some("required") => SignatureMode::Required,
                    Some("off") if release::DELIVERY_BUILD => {
                        return Err(tr("arg.signatures_off_delivery"))
                    }
                    Some("off") => SignatureMode::Off,
                    _ => return Err(tr("arg.signatures_value")),
                };
            }
            Some("--publisher-key") if release::DELIVERY_BUILD => {
                return Err(tr("arg.publisher_key_delivery"))
            }
            Some("--publisher-key") => {
                publisher_key = Some(PathBuf::from(value("--publisher-key")?));
            }
            Some("--client-manifest") => {
                client_manifest = Some(client_manifest_option(
                    codesign::MANIFEST_OVERRIDE_ALLOWED,
                    || value("--client-manifest"),
                )?);
            }
            Some("--help") | Some("-h") => return Err(usage()),
            _ => return Err(trf("arg.unknown", &[("usage", &usage())])),
        }
    }
    // A provisional core is told where to listen and where to create: it has no vault
    // identifier yet, and never the default vault location by omission (§ 25.9).
    if provisional && (vault_id.is_some() || endpoint.is_none() || vault.is_none()) {
        return Err(trf("arg.provisional", &[("usage", &usage())]));
    }
    let endpoint = match (endpoint, &vault_id) {
        (Some(e), _) => Endpoint::parse(&e).map_err(|_| tr("arg.bad_endpoint"))?,
        // The core of a registered vault listens on the endpoint of that vault.
        (None, Some(id)) => Endpoint::for_vault(id).map_err(|_| tr("arg.no_endpoint"))?,
        (None, None) => Endpoint::default_for_user().map_err(|_| tr("arg.no_endpoint"))?,
    };
    let vault = vault
        .or_else(default_vault_path)
        .ok_or_else(|| tr("arg.no_vault_path"))?;
    let hornn = match (hornn_issuer, hornn_key) {
        (Some(i), Some(k)) => Some((i, k)),
        (None, None) => None,
        _ => return Err(tr("arg.hornn_pair")),
    };
    Ok(Options {
        clients: ClientPolicy::Executables,
        endpoint,
        vault,
        vault_id,
        provisional,
        log,
        allow,
        allow_browser,
        auto_lock,
        hornn,
        client_signatures,
        publisher_key,
        client_manifest,
    })
}

/// `--client-manifest`: the path given when `allowed` (development builds,
/// [`codesign::MANIFEST_OVERRIDE_ALLOWED`]), refused otherwise, before its value is read:
/// a delivery build reads the manifest at its default path only, on every system.
fn client_manifest_option(
    allowed: bool,
    value: impl FnOnce() -> Result<OsString, String>,
) -> Result<PathBuf, String> {
    if !allowed {
        return Err(tr("arg.manifest_delivery"));
    }
    value().map(PathBuf::from)
}

fn parse_id16(s: &str) -> Option<Id16> {
    if s.len() != 32 || !s.is_ascii() {
        return None;
    }
    let mut out = [0u8; 16];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

/// Loads Hornn's pinned identity: the key file holds the encoded hybrid verification key
/// (2 691 bytes, `docs/format.md` § 3.1), raw. Public data.
/// Bound on the Hornn key file read (its exact size is checked by `HornnTrust::new`).
const HORNN_KEY_READ_LIMIT: u64 = 4096;

fn load_hornn(issuer: Id16, key: &PathBuf) -> Result<HornnTrust, String> {
    // The key is a fixed-size public key: read at most one byte more than that.
    let mut bytes = Vec::new();
    std::fs::File::open(key)
        .and_then(|f| f.take(HORNN_KEY_READ_LIMIT).read_to_end(&mut bytes))
        .map_err(|_| tr("start.hornn_unreadable"))?;
    HornnTrust::new(issuer, &bytes).map_err(|_| tr("start.hornn_invalid"))
}

fn open_log(path: Option<&PathBuf>) -> std::io::Result<Box<dyn std::io::Write + Send>> {
    match path {
        None => Ok(Box::new(std::io::stderr())),
        Some(p) => {
            let mut o = std::fs::OpenOptions::new();
            o.create(true).append(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                o.mode(0o600);
            }
            Ok(Box::new(o.open(p)?))
        }
    }
}

/// Entry point of `hirzla-core`. Hardens the process before anything else.
pub fn main() -> ExitCode {
    let hardening = platform::harden_process();
    // The language of the messages on standard error (ADR 0096), never of the core's log.
    hirzla_i18n::set_current(hirzla_i18n::Locale::for_command_line());
    let options = match parse_args(std::env::args_os().skip(1)) {
        Ok(o) => o,
        Err(msg) => {
            eprintln!("{}", trf("error", &[("message", &msg)]));
            return ExitCode::from(2);
        }
    };
    let log = match open_log(options.log.as_ref()) {
        Ok(l) => Arc::new(Log::new(l)),
        Err(_) => {
            eprintln!("{}", trf("error", &[("message", &tr("start.log"))]));
            return ExitCode::from(1);
        }
    };
    match run(&options, hardening, &log) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("{}", trf("error", &[("message", &msg)]));
            ExitCode::from(1)
        }
    }
}

/// The options of a core started for its slot on a mobile device ([`crate::slots`]): the
/// application's processes as clients, the endpoint, the vault and the log of the slot.
///
/// # Errors
/// A message in French.
#[cfg(any(target_os = "android", target_os = "ios"))]
fn slot_options(
    layout: &crate::slots::SlotLayout,
    slot: u8,
    start: &crate::slots::SlotStart,
) -> Result<Options, String> {
    use crate::slots::SlotStart;

    let no_slot = || "emplacement de noyau invalide.".to_owned();
    // The first vault lives in slot 0 only: anywhere else it would be a second default
    // endpoint on another file.
    if matches!(start, SlotStart::First) && slot != 0 {
        return Err(no_slot());
    }
    Ok(Options {
        clients: ClientPolicy::SameApp,
        endpoint: layout
            .endpoint(slot, start)
            .map_err(|_| "point de connexion invalide.".to_owned())?,
        vault: layout.vault(slot).ok_or_else(no_slot)?,
        vault_id: match start {
            SlotStart::Vault(id) => Some(*id),
            SlotStart::First | SlotStart::New => None,
        },
        provisional: matches!(start, SlotStart::New),
        log: Some(layout.log(slot).ok_or_else(no_slot)?),
        allow: None,
        allow_browser: None,
        auto_lock: None,
        hornn: None,
        client_signatures: SignatureMode::Off,
        publisher_key: None,
        client_manifest: None,
    })
}

/// Entry point of the core on Android (ADR 0080 § 2, `docs/api-locale.md` § 25.13), called
/// by the service of the process of `slot` with the application's private directory and how
/// to start. The core derives everything from its slot ([`crate::slots`]): the vault file,
/// the endpoint, the log `core/core-<slot>.log`. It admits the processes of the application.
/// Returns only if the core cannot start.
///
/// # Errors
/// A message in French. A delivery build refuses to start: the check of the APK's own signing
/// certificate (ADR 0080 § 2) is not written yet, and the core fails closed.
#[cfg(target_os = "android")]
pub fn run_android(
    files_dir: &std::path::Path,
    slot: u8,
    start: &crate::slots::SlotStart,
) -> Result<(), String> {
    use crate::slots::SlotLayout;

    if release::DELIVERY_BUILD {
        return Err(
            "la vérification du certificat de l'application n'est pas encore en place.".to_owned(),
        );
    }
    let hardening = platform::harden_process();
    // `getFilesDir()` is under `/data/user/0`, a symbolic link to `/data/data` set by the
    // system; the vault refuses a path through a link, so resolve it once here.
    let layout = SlotLayout::resolve(files_dir)
        .map_err(|_| "répertoire de l'application illisible.".to_owned())?;
    let options = slot_options(&layout, slot, start)?;
    // The listener creates the directory 0700; the log needs it first.
    std::fs::create_dir_all(layout.core_dir())
        .map_err(|_| "répertoire du noyau illisible.".to_owned())?;
    let log = open_log(options.log.as_ref())
        .map(|l| Arc::new(Log::new(l)))
        .map_err(|_| "impossible d'ouvrir le journal.".to_owned())?;
    run(&options, hardening, &log)
}

/// Entry point of a core on iOS (ADR 0090 § 2), called on a thread of the application's
/// process with its private directory (`Library/Application Support/Hirzla`, excluded from
/// backups by the application), the core slot and how to start it (`docs/api-locale.md`
/// § 25.13, as on Android: one core per vault). The core derives everything from its slot
/// ([`crate::slots`]) and admits the processes of the application's sandbox. Returns when the
/// core stops (`Shutdown`, a provisional core left by its client), or if it cannot start.
///
/// Unlike Android, a delivery build starts: iOS refuses to run code that is not signed for this
/// application, and the client is the core's own process (ADR 0090 § 2).
///
/// # Errors
/// A message in French.
#[cfg(target_os = "ios")]
pub fn run_ios(
    files_dir: &std::path::Path,
    slot: u8,
    start: &crate::slots::SlotStart,
) -> Result<(), String> {
    use crate::slots::SlotLayout;

    let hardening = platform::harden_process_without_memory_lock();
    let layout = SlotLayout::resolve(files_dir)
        .map_err(|_| "répertoire de l'application illisible.".to_owned())?;
    let options = slot_options(&layout, slot, start)?;
    // The listener refuses a directory open to others, and the umask of an iOS application
    // is 022: create it 0700 here, before the log needs it.
    {
        use std::os::unix::fs::DirBuilderExt;
        let dir = layout.core_dir();
        if !dir.is_dir() {
            std::fs::DirBuilder::new()
                .mode(0o700)
                .create(&dir)
                .map_err(|_| "répertoire du noyau illisible.".to_owned())?;
        }
    }
    let log = open_log(options.log.as_ref())
        .map(|l| Arc::new(Log::new(l)))
        .map_err(|_| "impossible d'ouvrir le journal.".to_owned())?;
    run(&options, hardening, &log)
}

/// How the listening loop admits a client: the allow lists and the signatures, or the
/// application's UID on Android.
enum Gate {
    Executables {
        allow: AllowList,
        browser: AllowList,
        signatures: ClientSignatures,
    },
    #[cfg(any(target_os = "android", target_os = "ios"))]
    SameApp,
}

impl Gate {
    fn admit(&self, peer: &crate::transport::PeerIdentity) -> Result<ClientProfile, Refusal> {
        match self {
            Gate::Executables {
                allow,
                browser,
                signatures,
            } => {
                let profile = authorize_client_profile(peer, allow, browser)?;
                // ADR 0042: the signature, on top of the path.
                signatures.check(peer)?;
                Ok(profile)
            }
            #[cfg(any(target_os = "android", target_os = "ios"))]
            Gate::SameApp => authorize_same_app(peer),
        }
    }

    fn signatures_required(&self) -> bool {
        match self {
            Gate::Executables { signatures, .. } => signatures.mode() == SignatureMode::Required,
            #[cfg(any(target_os = "android", target_os = "ios"))]
            Gate::SameApp => false,
        }
    }
}

/// Removes the socket of a stopping core (Unix); nothing to do on Windows.
fn cleanup(endpoint: &Endpoint) {
    #[cfg(all(unix, not(target_os = "ios")))]
    {
        let _ = std::fs::remove_file(endpoint.display());
    }
    // iOS: the endpoint is released; the listening loop then ends (ADR 0090 § 2).
    #[cfg(target_os = "ios")]
    crate::transport::release(endpoint);
    #[cfg(windows)]
    {
        let _ = endpoint;
    }
}

/// Stops the core without a `Shutdown` request, with the same effects: the vault locked, the
/// socket removed, the process ended. On iOS, where several cores share the application's
/// process (ADR 0090 § 2), the endpoint is released and the core's thread ends instead.
fn stop(core: &Mutex<Core>, log: &Log, endpoint: &Endpoint) {
    core.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .lock(LockReason::Shutdown);
    log.record(Event::Stopped);
    cleanup(endpoint);
    end_process();
}

/// Ends the process of a core that stopped; on iOS, the application lives on.
fn end_process() {
    #[cfg(not(target_os = "ios"))]
    std::process::exit(0);
}

/// Runs the core until a `Shutdown` request.
///
/// # Errors
/// A message for the user, in the current language, if the endpoint cannot be opened.
pub fn run(options: &Options, hardening: HardeningReport, log: &Arc<Log>) -> Result<(), String> {
    let me = || std::env::current_exe().map_err(|_| tr("start.no_executable"));
    let gate = match options.clients {
        ClientPolicy::Executables => Gate::Executables {
            allow: match &options.allow {
                Some(list) => AllowList::new(list.iter().cloned()),
                None => AllowList::default_for(&me()?),
            },
            browser: match (&options.allow_browser, &options.allow) {
                (Some(list), _) => AllowList::new(list.iter().cloned()),
                (None, Some(_)) => AllowList::new([]),
                (None, None) => AllowList::browser_default_for(&me()?),
            },
            signatures: client_signatures(options, &me()?)?,
        },
        #[cfg(any(target_os = "android", target_os = "ios"))]
        ClientPolicy::SameApp => Gate::SameApp,
    };
    let agent = match &options.hornn {
        None => None,
        Some((issuer, key)) => {
            let started_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
            Some(Arc::new(Mutex::new(AgentService::new(
                AgentConfig {
                    trust: load_hornn(*issuer, key)?,
                    started_ms,
                    transport: None,
                },
                Arc::clone(log),
            ))))
        }
    };
    // The core of a registered vault checks, before it listens, that the file is that vault
    // (`docs/api-locale.md` § 25.3): the registry that named it is not authenticated.
    if let Some(expected) = &options.vault_id {
        if let Some(reason) = vault_file_refusal(&options.vault, expected) {
            log.record(Event::VaultRefused { reason });
            return Err(tr(match reason {
                VaultRefusal::Absent => "start.vault_absent",
                VaultRefusal::Unreadable => "start.vault_unreadable",
                VaultRefusal::IdMismatch | VaultRefusal::Exists => "start.vault_other",
            }));
        }
    }
    // A provisional core only creates (§ 25.9): with anything at the vault path it would
    // become a second core on an existing vault.
    if options.provisional
        && !matches!(
            std::fs::symlink_metadata(&options.vault),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound
        )
    {
        log.record(Event::VaultRefused {
            reason: VaultRefusal::Exists,
        });
        return Err(tr("start.vault_exists"));
    }
    let mut listener = Listener::bind(&options.endpoint).map_err(|e| {
        tr(match e {
            crate::transport::TransportError::InUse => "start.in_use",
            crate::transport::TransportError::Unsafe => "start.unsafe_dir",
            _ => "start.cannot_listen",
        })
    })?;
    log.record(Event::Started {
        pid: std::process::id(),
        hardening,
    });
    // Linux with a finite RLIMIT_MEMLOCK (ADR 0054): said once, with the limit, and shown by
    // `hirzla status`. The guide requires `LimitMEMLOCK=infinity` or an encrypted swap.
    if hardening.memory_locked == HardeningStatus::Failed {
        log.record(Event::MemoryNotLocked {
            limit_kib: platform::memory_lock_limit().map(|b| b / 1024),
        });
    }
    log.record(Event::ClientSignatures {
        required: gate.signatures_required(),
        kind: codesign::SIGNATURE_KIND,
    });
    let mut core = Core::new(
        Config {
            vault_path: options.vault.clone(),
            auto_lock: options.auto_lock,
            hardening,
        },
        Arc::clone(log),
    );
    if let Some(expected) = options.vault_id {
        core.expect_vault(expected);
    }
    let core = Arc::new(Mutex::new(core));

    {
        // Sleep and session lock, where the system tells (ADR 0033); elsewhere the tick
        // notices a sleep by its clocks, and the desktop application relays logind.
        let core = Arc::clone(&core);
        let watch = platform::watch_system_events(move |event| {
            let kind = match event {
                platform::SystemEvent::Sleep => SystemEventKind::Sleep,
                platform::SystemEvent::SessionLock => SystemEventKind::SessionLock,
            };
            core.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .system_event(kind);
        });
        log.record(Event::SystemWatch {
            sleep: watch.sleep,
            session_lock: watch.session_lock,
        });
    }

    {
        // Weak: on iOS a stopped core is dropped while the process lives on, and its tick
        // ends with it.
        let core = Arc::downgrade(&core);
        std::thread::spawn(move || loop {
            std::thread::sleep(TICK);
            let Some(core) = core.upgrade() else { return };
            core.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .tick(Instant::now());
        });
    }

    log.record(Event::Listening);
    let active = Arc::new(AtomicUsize::new(0));
    let refusing = Arc::new(AtomicUsize::new(0));
    let endpoint = Arc::new(options.endpoint.clone());
    let provisional = options.provisional;
    // A provisional core does not outlive its client (§ 25.9): it stops when its last
    // connection closes, or when no client was admitted soon after it started listening.
    let served = Arc::new(AtomicBool::new(false));
    if provisional {
        let (core, log, endpoint, served) = (
            Arc::clone(&core),
            Arc::clone(log),
            Arc::clone(&endpoint),
            Arc::clone(&served),
        );
        std::thread::spawn(move || {
            std::thread::sleep(PROVISIONAL_GRACE);
            if !served.load(Ordering::SeqCst) {
                stop(&core, &log, &endpoint);
            }
        });
    }
    loop {
        let (conn, peer) = match listener.accept() {
            Ok(x) => x,
            // iOS: the endpoint was released by `stop` or `Shutdown`; the core's thread ends.
            #[cfg(target_os = "ios")]
            Err(_) => return Ok(()),
            #[cfg(not(target_os = "ios"))]
            Err(_) => {
                std::thread::sleep(Duration::from_millis(50));
                continue;
            }
        };
        let profile = match gate.admit(&peer) {
            Ok(p) => p,
            Err(reason) => {
                log.record(Event::ConnectionRefused {
                    pid: peer.pid,
                    reason,
                });
                spawn_refusal(conn, ErrorCode::Unauthorized, &refusing);
                continue;
            }
        };
        if active.fetch_add(1, Ordering::SeqCst) >= MAX_CONNECTIONS {
            active.fetch_sub(1, Ordering::SeqCst);
            log.record(Event::ConnectionRefused {
                pid: peer.pid,
                reason: Refusal::Busy,
            });
            spawn_refusal(conn, ErrorCode::Busy, &refusing);
            continue;
        }
        log.record(Event::ConnectionAccepted { pid: peer.pid });
        served.store(true, Ordering::SeqCst);
        let core = Arc::clone(&core);
        let log = Arc::clone(log);
        let active = Arc::clone(&active);
        let endpoint = Arc::clone(&endpoint);
        let agent = agent.clone();
        std::thread::spawn(move || {
            serve(conn, &core, agent.as_deref(), &log, &endpoint, profile);
            if active.fetch_sub(1, Ordering::SeqCst) == 1 && provisional {
                stop(&core, &log, &endpoint);
            }
        });
    }
}

/// Sets up the client signature check (ADR 0042, 0063). In required mode, a core that cannot
/// verify the client manifest (kind `manifeste`, every system) or establish its own system
/// publisher (kind `systeme`, Windows and macOS) refuses to start.
fn client_signatures(
    options: &Options,
    core_executable: &std::path::Path,
) -> Result<ClientSignatures, String> {
    if options.client_signatures == SignatureMode::Off {
        return Ok(ClientSignatures::off());
    }
    let keys = match &options.publisher_key {
        Some(path) => PublisherKeys::from_file(path).map_err(|_| tr("sig.publisher_key_file"))?,
        None => PublisherKeys::compiled().map_err(|_| tr("sig.publisher_key_compiled"))?,
    };
    let manifest = options
        .client_manifest
        .clone()
        .unwrap_or_else(|| codesign::default_manifest_path(core_executable));
    ClientSignatures::setup(SignatureMode::Required, &manifest, &keys).map_err(|e| match e {
        codesign::SetupError::CoreNotSigned => tr("sig.core_not_signed"),
        codesign::SetupError::NoPublisherKey => tr("sig.no_publisher_key"),
        codesign::SetupError::Manifest(_) => tr("sig.manifest"),
        codesign::SetupError::ManifestNotProtected => tr("sig.manifest_not_protected"),
        codesign::SetupError::ManifestVersion => trf(
            "sig.manifest_version",
            &[("version", &release::Version::current())],
        ),
        codesign::SetupError::Unsupported => tr("sig.unsupported"),
    })
}

/// Answers a refused client on its own thread, within [`MAX_REFUSALS`]; beyond, the
/// connection is closed without an answer.
fn spawn_refusal(conn: Connection, code: ErrorCode, refusing: &Arc<AtomicUsize>) {
    if refusing.fetch_add(1, Ordering::SeqCst) >= MAX_REFUSALS {
        refusing.fetch_sub(1, Ordering::SeqCst);
        drop(conn);
        return;
    }
    let refusing = Arc::clone(refusing);
    std::thread::spawn(move || {
        refuse(conn, code);
        refusing.fetch_sub(1, Ordering::SeqCst);
    });
}

/// Answers a refused client: waits briefly for its first request, reads and discards at
/// most [`MAX_REFUSAL_READ`] bytes of it (never decoded, nothing allocated from its
/// length), sends the refusal with request identifier 0, and closes.
fn refuse(mut conn: Connection, code: ErrorCode) {
    let _ = conn.set_read_timeout(Some(REFUSAL_TIMEOUT));
    let mut header = [0u8; 4];
    if conn.read_exact(&mut header).is_ok() {
        let announced = usize::try_from(u32::from_be_bytes(header)).unwrap_or(usize::MAX);
        let mut discard = Zeroizing::new([0u8; MAX_REFUSAL_READ]);
        let _ = conn.read_exact(&mut discard[..announced.min(MAX_REFUSAL_READ)]);
    }
    if let Ok(body) = Reply::encode(0, &Err(ErrorReply::new(code))) {
        let _ = write_frame(&mut conn, &body);
    }
    conn.finish();
}

/// A family of operations served on a connection besides the general one: how its requests
/// are read, refused to a client whose profile does not permit them, and answered.
trait Family {
    type Request;
    type Reply;
    type Refusal;
    /// Strict decoding: `(id, version, request)`, or `(id, version, refusal)` to answer. The
    /// version is 0 for a family that speaks one version.
    fn decode(frame: &[u8]) -> Decoded<Self>;
    /// Records the refusal of `request` to a client whose profile does not permit it, and
    /// returns it.
    fn unauthorized(log: &Log, request: &Self::Request) -> Self::Refusal;
    /// Encodes the reply to request `id`.
    fn encode(
        version: u64,
        id: u64,
        result: &Result<Self::Reply, Self::Refusal>,
    ) -> Result<Zeroizing<Vec<u8>>, ErrorCode>;
}

type Decoded<F> = Result<(u64, u64, <F as Family>::Request), (u64, u64, <F as Family>::Refusal)>;

/// A family that speaks one version, whose refusals are its own code.
macro_rules! family {
    ($family:ident, $request:ty, $reply:ty, $refusal:ty, $event:ident, $unauthorized:expr) => {
        struct $family;

        impl Family for $family {
            type Request = $request;
            type Reply = $reply;
            type Refusal = $refusal;

            fn decode(frame: &[u8]) -> Decoded<Self> {
                <$request>::decode(frame)
                    .map(|(id, r)| (id, 0, r))
                    .map_err(|(id, c)| (id, 0, c))
            }

            fn unauthorized(log: &Log, request: &$request) -> $refusal {
                let code = $unauthorized;
                log.record(Event::$event {
                    op: request.op(),
                    result: code.name(),
                });
                code
            }

            fn encode(
                _: u64,
                id: u64,
                result: &Result<$reply, $refusal>,
            ) -> Result<Zeroizing<Vec<u8>>, ErrorCode> {
                <$reply>::encode(id, result)
            }
        }
    };
}

family!(
    Agent,
    AgentRequest,
    AgentReply,
    AgentCode,
    AgentRequest,
    AgentCode::General(ErrorCode::Unauthorized)
);
family!(
    Server,
    ServerRequest,
    ServerReply,
    ServerCode,
    ServerRequest,
    ServerCode::General(ErrorCode::Unauthorized)
);
family!(
    Connections,
    ConnectionRequest,
    ConnectionReply,
    ErrorCode,
    ConnectionRequest,
    ErrorCode::Unauthorized
);
family!(
    Profiles,
    ProfileRequest,
    ProfileReply,
    ErrorCode,
    ProfileRequest,
    ErrorCode::Unauthorized
);
family!(
    Totp,
    TotpRequest,
    TotpReply,
    ErrorCode,
    TotpRequest,
    ErrorCode::Unauthorized
);
family!(
    Ssh,
    SshRequest,
    SshReply,
    ErrorCode,
    SshRequest,
    ErrorCode::Unauthorized
);
family!(
    Export,
    ExportRequest,
    ExportReply,
    ExportCode,
    ExportRequest,
    ExportCode::General(ErrorCode::Unauthorized)
);
family!(
    Org,
    OrgRequest,
    OrgReply,
    ServerCode,
    OrgRequest,
    ServerCode::General(ErrorCode::Unauthorized)
);
/// Moves to another locker (`docs/api-locale.md` § 30).
struct Transfers;

impl Family for Transfers {
    type Request = TransferRequest;
    type Reply = TransferReply;
    type Refusal = ServerCode;

    fn decode(frame: &[u8]) -> Decoded<Self> {
        TransferRequest::decode(frame)
            .map(|(id, r)| (id, 0, r))
            .map_err(|(id, c)| (id, 0, c))
    }

    fn unauthorized(log: &Log, request: &TransferRequest) -> ServerCode {
        let code = ServerCode::General(ErrorCode::Unauthorized);
        log.record(Event::TransferRequest {
            op: request.op(),
            result: code.name(),
            moved: 0,
            kept: 0,
            refused: 0,
        });
        code
    }

    fn encode(
        _: u64,
        id: u64,
        result: &Result<TransferReply, ServerCode>,
    ) -> Result<Zeroizing<Vec<u8>>, ErrorCode> {
        TransferReply::encode(id, result)
    }
}

family!(
    Folders,
    FolderRequest,
    FolderReply,
    ErrorCode,
    FolderRequest,
    ErrorCode::Unauthorized
);

/// The Self mode (`docs/api-locale.md` § 16): several versions, a wait with `Throttled`.
struct SelfMode;

impl Family for SelfMode {
    type Request = SelfRequest;
    type Reply = SelfReply;
    type Refusal = SelfRefusal;

    fn decode(frame: &[u8]) -> Decoded<Self> {
        SelfRequest::decode_versioned(frame).map_err(|(id, v, c)| (id, v, (c, None)))
    }

    fn unauthorized(log: &Log, request: &SelfRequest) -> SelfRefusal {
        let code = SelfCode::General(ErrorCode::Unauthorized);
        log.record(Event::SelfRequest {
            op: request.op(),
            result: code.name(),
        });
        (code, None)
    }

    fn encode(
        version: u64,
        id: u64,
        result: &Result<SelfReply, SelfRefusal>,
    ) -> Result<Zeroizing<Vec<u8>>, ErrorCode> {
        SelfReply::encode_versioned(version, id, result.as_ref().map_err(|e| *e))
    }
}

/// The hardware unlock methods (`docs/api-locale.md` § 21): a wait with `Throttled`.
struct Methods;

impl Family for Methods {
    type Request = MethodRequest;
    type Reply = MethodReply;
    type Refusal = MethodRefusal;

    fn decode(frame: &[u8]) -> Decoded<Self> {
        MethodRequest::decode(frame)
            .map(|(id, r)| (id, 0, r))
            .map_err(|(id, c)| (id, 0, (c, None)))
    }

    fn unauthorized(log: &Log, request: &MethodRequest) -> MethodRefusal {
        let code = MethodCode::General(ErrorCode::Unauthorized);
        log.record(Event::MethodRequest {
            op: request.op(),
            kind: "-",
            result: code.name(),
        });
        (code, None)
    }

    fn encode(
        _: u64,
        id: u64,
        result: &Result<MethodReply, MethodRefusal>,
    ) -> Result<Zeroizing<Vec<u8>>, ErrorCode> {
        MethodReply::encode(id, result.as_ref().map_err(|e| *e))
    }
}

/// The passkeys (`docs/api-locale.md` § 23): several versions.
struct Passkeys;

impl Family for Passkeys {
    type Request = PasskeyRequest;
    type Reply = PasskeyReply;
    type Refusal = PasskeyCode;

    fn decode(frame: &[u8]) -> Decoded<Self> {
        PasskeyRequest::decode_versioned(frame).map_err(|(id, v, c)| (id, v, c.into()))
    }

    fn unauthorized(log: &Log, request: &PasskeyRequest) -> PasskeyCode {
        let code = PasskeyCode::General(ErrorCode::Unauthorized);
        log.record(Event::PasskeyRequest {
            op: request.op(),
            result: code.name(),
        });
        code
    }

    fn encode(
        version: u64,
        id: u64,
        result: &Result<PasskeyReply, PasskeyCode>,
    ) -> Result<Zeroizing<Vec<u8>>, ErrorCode> {
        PasskeyReply::encode_versioned(version, id, result)
    }
}

/// Answers one request of family `F`: refused with `Unauthorized` when the client's profile
/// does not permit the family, otherwise handled by `handle`. A frame that cannot be decoded
/// is logged as `bad_message` and answered with its refusal. Returns `false` if the
/// connection must close.
fn serve_family<F: Family>(
    conn: &mut Connection,
    log: &Log,
    frame: &[u8],
    permitted: bool,
    handle: impl FnOnce(F::Request) -> Result<F::Reply, F::Refusal>,
) -> bool {
    let (id, version, result) = match F::decode(frame) {
        Ok((id, version, request)) if !permitted => {
            (id, version, Err(F::unauthorized(log, &request)))
        }
        Ok((id, version, request)) => (id, version, handle(request)),
        Err((id, version, refusal)) => {
            log.record(Event::BadMessage);
            (id, version, Err(refusal))
        }
    };
    let Ok(body) = F::encode(version, id, &result) else {
        return false;
    };
    drop(result);
    write_frame(conn, &body).is_ok()
}

/// A Self-mode request. A KDBX import derives the database key and decrypts it outside the
/// core's lock: a long Argon2 does not stop the other clients nor the automatic lock.
fn handle_self(core: &Mutex<Core>, request: SelfRequest) -> Result<SelfReply, SelfRefusal> {
    let lock = || core.lock().unwrap_or_else(PoisonError::into_inner);
    match request {
        SelfRequest::ImportKdbx {
            path,
            password,
            locker,
            key_file,
        } => {
            if lock().is_unlocked() {
                import::read_database(&path, &password, key_file.as_deref())
                    .map_err(|c| (c, None))
                    .and_then(|db| lock().import_database(db, locker))
            } else {
                lock().handle_self(SelfRequest::ImportKdbx {
                    path,
                    password,
                    locker,
                    key_file,
                })
            }
        }
        request => lock().handle_self(request),
    }
}

/// A hardware unlock method request. The user's gesture runs outside the core's lock: the
/// other clients and the automatic lock go on meanwhile.
fn handle_methods(
    core: &Mutex<Core>,
    request: MethodRequest,
) -> Result<MethodReply, MethodRefusal> {
    let lock = || core.lock().unwrap_or_else(PoisonError::into_inner);
    let prepared = lock().methods_prepare(request);
    match prepared {
        Prepared::Done(r) => r,
        Prepared::Gesture(pending) => {
            let outcome = run_gesture(&pending);
            lock().methods_finish(pending, outcome)
        }
    }
}

/// What a profile receives of a reply. The browser profile learns from `VaultInfo` only
/// which vault the core serves (`docs/api-locale.md` § 25.4): never its mode nor its server.
fn for_profile(
    profile: ClientProfile,
    result: Result<Reply, ErrorReply>,
) -> Result<Reply, ErrorReply> {
    match result {
        Ok(Reply::VaultInfo(info)) if profile != ClientProfile::Full => {
            Ok(Reply::VaultInfo(crate::proto::VaultInfo {
                vault_id: info.vault_id,
                mode: None,
                server: None,
            }))
        }
        other => other,
    }
}

/// Serves `frame` when its operation belongs to a family other than the general one (the
/// families' ranges are disjoint), and returns `false` if the connection must close; `None`
/// for a general operation. The agent operations belong to a family only when the agent is
/// enabled.
fn serve_families(
    c: &mut Connection,
    core: &Mutex<Core>,
    agent: Option<&Mutex<AgentService>>,
    log: &Log,
    frame: &[u8],
    profile: ClientProfile,
) -> Option<bool> {
    let op = peek_op(frame)?;
    let lock = || core.lock().unwrap_or_else(PoisonError::into_inner);
    // Every family but the passkeys is for the full clients only (desktop application,
    // command line, gateway), never for the browser profile.
    let full = profile == ClientProfile::Full;
    Some(match op {
        o if SELF_OPS.contains(&o) => {
            serve_family::<SelfMode>(c, log, frame, full, |r| handle_self(core, r))
        }
        o if METHOD_OPS.contains(&o) => {
            serve_family::<Methods>(c, log, frame, full, |r| handle_methods(core, r))
        }
        o if CONNECTION_OPS.contains(&o) => {
            serve_family::<Connections>(c, log, frame, full, |r| lock().handle_connection(r))
        }
        o if PROFILE_OPS.contains(&o) => {
            serve_family::<Profiles>(c, log, frame, full, |r| lock().handle_profile(r))
        }
        o if TOTP_OPS.contains(&o) => {
            serve_family::<Totp>(c, log, frame, full, |r| lock().handle_totp(r))
        }
        // The key derivation and the signature run outside the core's lock.
        o if SSH_OPS.contains(&o) => {
            serve_family::<Ssh>(c, log, frame, full, |r| ssh_service::serve(lock, r))
        }
        // Both profiles: the core checks the relying party against the origin itself.
        o if PASSKEY_OPS.contains(&o) => {
            serve_family::<Passkeys>(c, log, frame, true, |r| lock().handle_passkey(r))
        }
        // Argon2id, the sealing and the file run outside the core's lock.
        o if EXPORT_OPS.contains(&o) => serve_family::<Export>(c, log, frame, full, |r| {
            export_service::serve(lock, r, ExportCost::DEFAULT)
        }),
        o if ORG_OPS.contains(&o) => {
            serve_family::<Org>(c, log, frame, full, |r| lock().handle_org(r))
        }
        o if FOLDER_OPS.contains(&o) => {
            serve_family::<Folders>(c, log, frame, full, |r| lock().handle_folder(r))
        }
        o if TRANSFER_OPS.contains(&o) => {
            serve_family::<Transfers>(c, log, frame, full, |r| lock().handle_transfer(r))
        }
        o if is_server_op(o) => {
            serve_family::<Server>(c, log, frame, full, |r| lock().handle_server(r))
        }
        o if AGENT_OPS.contains(&o) => {
            let agent = agent?;
            serve_family::<Agent>(c, log, frame, full, |r| {
                agent
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .handle(r)
            })
        }
        _ => return None,
    })
}

fn serve(
    mut conn: Connection,
    core: &Mutex<Core>,
    agent: Option<&Mutex<AgentService>>,
    log: &Log,
    endpoint: &Endpoint,
    profile: ClientProfile,
) {
    let _ = conn.set_read_timeout(Some(IDLE_TIMEOUT));
    loop {
        let frame = match read_frame(&mut conn) {
            Ok(f) => f,
            Err(FrameError::TooLarge) => {
                log.record(Event::BadMessage);
                if let Ok(body) = Reply::encode(0, &Err(ErrorReply::new(ErrorCode::Malformed))) {
                    let _ = write_frame(&mut conn, &body);
                }
                break;
            }
            Err(FrameError::Closed | FrameError::Io(_)) => break,
        };
        match serve_families(&mut conn, core, agent, log, &frame, profile) {
            Some(true) => continue,
            Some(false) => break,
            None => {}
        }
        let (id, version, result, shutdown) = match Request::decode_versioned(&frame) {
            Ok((id, version, request)) if !profile.permits(&request) => {
                let code = ErrorCode::Unauthorized;
                log.record(Event::Request {
                    op: request.op(),
                    error: Some(code),
                });
                (id, version, Err(ErrorReply::new(code)), false)
            }
            Ok((id, version, request)) => {
                // An erased vault leaves nothing for its core to serve (ADR 0091).
                let shutdown = matches!(request.op(), Op::Shutdown | Op::VaultErase);
                let result = core
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .handle(request);
                let ok = result.is_ok();
                (id, version, for_profile(profile, result), shutdown && ok)
            }
            Err((id, version, code)) => {
                log.record(Event::BadMessage);
                (id, version, Err(ErrorReply::new(code)), false)
            }
        };
        let Ok(body) = Reply::encode_versioned(version, id, &result) else {
            break;
        };
        drop(result);
        if write_frame(&mut conn, &body).is_err() {
            break;
        }
        if shutdown {
            conn.finish();
            log.record(Event::Stopped);
            cleanup(endpoint);
            end_process();
            return;
        }
    }
    conn.finish();
}

#[cfg(test)]
mod tests;
