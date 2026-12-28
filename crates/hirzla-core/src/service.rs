//! What the core does with a request (`docs/api-locale.md` § 6), independently of the
//! transport: the vault, its lock state, automatic locking and unlock throttling.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use hirzla_keystore::platform::HardeningReport;
use hirzla_keystore::unlock::{system_factors, UnlockFactor};
use hirzla_vault::model::{Id16, Settings};
use hirzla_vault::search::{self, Shelf};
use hirzla_vault::secret::{
    AppLink, Field, FieldValue, IndexEntry, Login, SecretBody, SecretEdit, SecretState, SecretType,
    SetKind, SetValue,
};
use hirzla_vault::{CreateOptions, KdfCost, Vault, VaultError};
use zeroize::Zeroizing;

use crate::events::{Event, LockReason, Log, VaultRefusal};
use crate::generator;
use crate::origin::origin_host;
use crate::proto::{
    master_long_enough, ApiValue, ErrorCode, ErrorReply, KdfParams, ListEntry, LockerEntry, Reply,
    Request, SaveTarget, Selector, StatusInfo, VaultInfo, VaultMode, VaultState,
    SUPPORTED_VERSIONS,
};
use crate::selfmode::proto::SystemEventKind;
use crate::server_mode::proto::{ServerCode, ServerReply, ServerRequest};
use crate::server_mode::ServerMode;

/// Version of the core, reported by `Status`.
pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Consecutive failed unlocks allowed before the core starts making the caller wait.
const FREE_FAILURES: u32 = 3;
/// Longest wait imposed after failed unlocks.
const MAX_THROTTLE: Duration = Duration::from_secs(300);
/// How long after the vault was opened `VaultErase` is accepted (ADR 0091): the client locks
/// it and has the user open it again just before.
pub const ERASE_WINDOW: Duration = Duration::from_secs(60);
/// Wanted duration of one Argon2id derivation when the vault is created.
const CALIBRATION_TARGET: Duration = Duration::from_secs(1);
/// Most memory the calibration may choose, KiB (1 GiB).
const CALIBRATION_MAX_M_KIB: u32 = 1024 * 1024;
/// Name of the personal locker of a new vault.
const PERSONAL_LOCKER: &str = "Personnel";
/// How far the wall clock may run ahead of the monotonic clock between two ticks before the
/// core concludes that the system slept (ADR 0033).
pub const SLEEP_GAP: Duration = Duration::from_secs(30);

/// Settings of a core.
#[derive(Debug, Clone)]
pub struct Config {
    /// The vault file.
    pub vault_path: PathBuf,
    /// Overrides the automatic lock delay stored in the vault.
    pub auto_lock: Option<Duration>,
    /// Hardening obtained at start.
    pub hardening: HardeningReport,
}

/// The core's state: at most one open vault.
pub struct Core {
    pub(crate) config: Config,
    pub(crate) vault: Option<Vault>,
    /// Server mode of the open vault, loaded at its first use (ADR 0032); the error if the
    /// annex could not be loaded.
    server: Option<Result<ServerMode, ServerCode>>,
    pub(crate) last_activity: Instant,
    failures: u32,
    throttled_until: Option<Instant>,
    pub(crate) log: Arc<Log>,
    /// Clocks at the previous tick, to notice a sleep (ADR 0033).
    last_tick: Option<(Instant, SystemTime)>,
    /// Wall clock of the server mode, replaced by tests that need days to pass (ADR 0045).
    server_clock: Option<fn() -> u64>,
    /// The call for the desktop application's window (ADR 0071).
    app_window: AppWindow,
    /// Hardware unlock factors of this build (ADR 0075).
    pub(crate) factors: Vec<Arc<dyn UnlockFactor>>,
    /// Set while a hardware gesture runs: one at a time.
    pub(crate) gesture_busy: Arc<AtomicBool>,
    /// Clock of the TOTP codes, replaced by tests that need a fixed time (ADR 0078).
    pub(crate) totp_clock: Option<fn() -> Option<u64>>,
    /// When the vault was last opened (master password or hardware method): the user counts
    /// as verified for a passkey shortly after (ADR 0079 § 2). Erased when it locks.
    pub(crate) verified_at: Option<Instant>,
    /// An enrolment of this device in progress, while it has no vault (ADR 0081). Holds the
    /// device's private keys in memory only: lost if the core stops.
    enrolling: Option<crate::server_mode::enrol::Enrolling>,
    /// The registered vault this core was started for (`--vault-id`, `docs/api-locale.md`
    /// § 25.3): any other vault at the path is refused, and no vault is ever created.
    expected_vault: Option<Id16>,
    /// The organisation policy applied to the open vault (ADR 0086), computed at each opening
    /// and after each server mode request; `None` in mode Self or while locked.
    pub(crate) policy: Option<crate::server_mode::OrgState>,
    /// Keys of `Rules` applied, as last logged (`org_policy_applied`).
    pub(crate) policy_logged: Option<u16>,
    /// Organisation alerts in force, as last logged (`org_alert`).
    pub(crate) alerts_logged: Vec<u64>,
}

/// Deletes the file at `path`; nothing there is no error. `Internal` otherwise.
fn remove_if_present(path: &Path) -> Result<(), ErrorReply> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(ErrorReply::new(ErrorCode::Internal)),
    }
}

/// Why the file at `path` is not the vault `expected`, read from its clear header without
/// any key; `None` when it is.
#[must_use]
pub fn vault_file_refusal(path: &Path, expected: &Id16) -> Option<VaultRefusal> {
    match hirzla_vault::vault_id_of(path) {
        Ok(id) if id == *expected => None,
        Ok(_) => Some(VaultRefusal::IdMismatch),
        Err(VaultError::NotFound) => Some(VaultRefusal::Absent),
        Err(_) => Some(VaultRefusal::Unreadable),
    }
}

/// How long after its last `AppPoll` the desktop application counts as listening.
const APP_LISTENING: Duration = Duration::from_secs(10);
/// Shortest time between two accepted `ShowApp`.
const SHOW_APP_INTERVAL: Duration = Duration::from_secs(1);

/// The call for the desktop application's window (`docs/api-locale.md` § 18, ADR 0071): a
/// volatile flag, set by `ShowApp` and taken by `AppPoll`. It carries no data.
#[derive(Default)]
struct AppWindow {
    /// The window was called for and the application has not asked yet.
    wanted: bool,
    /// Last `AppPoll`.
    polled: Option<Instant>,
    /// Last accepted `ShowApp`.
    shown: Option<Instant>,
}

impl AppWindow {
    /// `ShowApp` at `now`: whether an application is listening. `Throttled` under one second
    /// after the previous call.
    fn show(&mut self, now: Instant) -> Result<bool, ErrorCode> {
        if self
            .shown
            .is_some_and(|t| now.saturating_duration_since(t) < SHOW_APP_INTERVAL)
        {
            return Err(ErrorCode::Throttled);
        }
        self.shown = Some(now);
        let listening = self
            .polled
            .is_some_and(|t| now.saturating_duration_since(t) < APP_LISTENING);
        // Without a listener the call is dropped: a window must not appear minutes later.
        self.wanted = listening;
        Ok(listening)
    }

    /// `AppPoll` at `now`: takes the call.
    fn poll(&mut self, now: Instant) -> bool {
        self.polled = Some(now);
        std::mem::take(&mut self.wanted)
    }
}

pub(crate) fn vault_error(e: VaultError) -> ErrorReply {
    ErrorReply::new(match e {
        VaultError::NotAVault | VaultError::UnsupportedVersion | VaultError::Corrupt => {
            ErrorCode::Corrupt
        }
        VaultError::Unlock => ErrorCode::UnlockFailed,
        VaultError::InvalidInput | VaultError::SymlinkInPath => ErrorCode::InvalidInput,
        VaultError::NotFound => ErrorCode::NotFound,
        VaultError::Unsupported => ErrorCode::Unsupported,
        VaultError::AlreadyExists => ErrorCode::VaultExists,
        _ => ErrorCode::Internal,
    })
}

fn device_label() -> String {
    let name = ["HOSTNAME", "COMPUTERNAME"]
        .iter()
        .find_map(|v| std::env::var(v).ok())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "poste".to_owned());
    // At most 128 bytes, cut on a character boundary.
    let mut end = name.len().min(128);
    while !name.is_char_boundary(end) {
        end -= 1;
    }
    name[..end].to_owned()
}

/// Refuses a new master password under the floor (ADR 0097, point 4).
pub(crate) fn check_master(password: &str) -> Result<(), ErrorReply> {
    if master_long_enough(password) {
        Ok(())
    } else {
        Err(ErrorReply::new(ErrorCode::PasswordTooShort))
    }
}

/// Creates the directories above the vault, private to the user on Unix.
fn create_parent(path: &Path) -> Result<(), ErrorReply> {
    let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) else {
        return Ok(());
    };
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder
        .create(dir)
        .map_err(|_| ErrorReply::new(ErrorCode::Internal))
}

fn login_elements(list: Vec<Login>) -> impl Iterator<Item = (SetKind, SetValue)> {
    list.into_iter()
        .map(|l| (SetKind::Logins, SetValue::Login(l)))
}

/// `logins`: give the other logins too, only when the request asked for them (§ 31).
fn list_entry(locker: Id16, e: &IndexEntry, logins: bool) -> ListEntry {
    ListEntry {
        locker,
        id: e.secret_id,
        secret_type: e.secret_type as u64,
        title: e.title.clone(),
        username: e.username.clone(),
        hosts: e.hosts.clone(),
        tags: e.tags.clone(),
        favorite: e.favorite,
        state: e.state as u64,
        logins: if logins { e.logins.clone() } else { Vec::new() },
    }
}

/// Case-insensitive equality, character by character, without a lowered copy.
fn same_title(a: &str, b: &str) -> bool {
    a.chars()
        .flat_map(char::to_lowercase)
        .eq(b.chars().flat_map(char::to_lowercase))
}

fn to_field_value(v: ApiValue) -> FieldValue {
    match v {
        ApiValue::Text(t) => FieldValue::Text(t),
        ApiValue::Bool(b) => FieldValue::Bool(b),
    }
}

/// Order of lockers in a list to choose from: by name without case, then identifier.
pub(crate) fn by_name(a: (&str, &Id16), b: (&str, &Id16)) -> std::cmp::Ordering {
    a.0.chars()
        .flat_map(char::to_lowercase)
        .cmp(b.0.chars().flat_map(char::to_lowercase))
        .then(a.1.cmp(b.1))
}

impl Core {
    /// A core for `config`, locked.
    #[must_use]
    pub fn new(config: Config, log: Arc<Log>) -> Core {
        Core {
            config,
            vault: None,
            server: None,
            last_activity: Instant::now(),
            failures: 0,
            throttled_until: None,
            log,
            last_tick: None,
            server_clock: None,
            app_window: AppWindow::default(),
            factors: system_factors(),
            gesture_busy: Arc::new(AtomicBool::new(false)),
            totp_clock: None,
            verified_at: None,
            enrolling: None,
            expected_vault: None,
            policy: None,
            policy_logged: None,
            alerts_logged: Vec::new(),
        }
    }

    /// Makes this core the core of the registered vault `vault_id` (`--vault-id`,
    /// `docs/api-locale.md` § 25.3): it opens no other vault and creates none.
    pub fn expect_vault(&mut self, vault_id: Id16) {
        self.expected_vault = Some(vault_id);
    }

    /// Refuses an opened vault that is not the one this core was started for. The
    /// identifier compared is the one the vault authenticated when it was opened.
    pub(crate) fn expected(&self, vault: &Vault) -> Result<(), ErrorReply> {
        if self.expected_vault.is_some_and(|id| id != vault.vault_id()) {
            self.log.record(Event::VaultRefused {
                reason: VaultRefusal::IdMismatch,
            });
            return Err(ErrorReply::new(ErrorCode::Corrupt));
        }
        Ok(())
    }

    /// Refuses to create a vault in a core started for a registered one: `VaultExists`
    /// while its file is there, `Unsupported` if it is gone.
    fn creates_no_vault(&self) -> Result<(), ErrorCode> {
        match self.expected_vault {
            None => Ok(()),
            Some(_) if self.config.vault_path.exists() => Err(ErrorCode::VaultExists),
            Some(_) => Err(ErrorCode::Unsupported),
        }
    }

    /// Whether a vault is open.
    #[must_use]
    pub fn is_unlocked(&self) -> bool {
        self.vault.is_some()
    }

    pub(crate) fn settings(&self) -> Settings {
        self.vault.as_ref().map(Vault::settings).unwrap_or_default()
    }

    /// The automatic lock delay in force: the override, or the vault's setting (`0` falls
    /// back to the default, `docs/api-locale.md` § 6.4).
    #[must_use]
    pub fn auto_lock_delay(&self) -> Duration {
        let local = if let Some(d) = self.config.auto_lock {
            d
        } else {
            let s = self.settings().auto_lock_s;
            let s = if s == 0 {
                Settings::default().auto_lock_s
            } else {
                s
            };
            Duration::from_secs(s)
        };
        // The stricter of the local setting and the organisation's rule (ADR 0086 § 3).
        match self.rules().and_then(|r| r.auto_lock_max_s) {
            Some(max) => local.min(Duration::from_secs(max)),
            None => local,
        }
    }

    /// The rules of the organisation policy applied to the open vault, if any.
    pub(crate) fn rules(&self) -> Option<&hirzla_access::org_policy::Rules> {
        self.policy.as_ref().map(|p| &p.rules)
    }

    /// The clipboard clearing delay in force: the stricter of the setting and the rule.
    #[must_use]
    pub fn clipboard_clear_s(&self) -> u64 {
        let local = self.settings().clipboard_clear_s;
        match self.rules().and_then(|r| r.clipboard_clear_max_s) {
            Some(max) => local.min(max),
            None => local,
        }
    }

    /// Locks the vault: every key and unsealed index fragment is erased as it is dropped.
    pub fn lock(&mut self, reason: LockReason) {
        self.server = None;
        self.verified_at = None;
        self.policy = None;
        self.policy_logged = None;
        self.alerts_logged.clear();
        if let Some(v) = self.vault.take() {
            v.close();
            self.log.record(Event::Locked { reason });
        }
    }

    /// Locks the vault if it has been idle for the automatic lock delay, or if the system
    /// slept since the previous tick.
    pub fn tick(&mut self, now: Instant) {
        self.tick_at(now, SystemTime::now());
    }

    /// [`Core::tick`] with the wall clock given. A sleep shows as the wall clock running
    /// ahead of the monotonic clock, which stops during sleep on Linux and macOS (ADR 0033);
    /// on Windows the core is also told by the system before it sleeps.
    pub fn tick_at(&mut self, now: Instant, wall: SystemTime) {
        if let Some((mono, before)) = self.last_tick.replace((now, wall)) {
            let elapsed = now.saturating_duration_since(mono);
            let wall_elapsed = wall.duration_since(before).unwrap_or(Duration::ZERO);
            if wall_elapsed > elapsed + SLEEP_GAP {
                self.system_event(SystemEventKind::Sleep);
            }
        }
        if self.vault.is_some()
            && now.saturating_duration_since(self.last_activity) >= self.auto_lock_delay()
        {
            self.lock(LockReason::Inactivity);
        }
        // The account's deadline, at the server's estimated time (ADR 0086 § 3.2).
        if self.vault.is_some() && self.deadline_passed().is_some() {
            let _ = self.apply_policy();
        }
    }

    /// The system sleeps or locks the session: locks the vault if its settings say so.
    /// Returns whether the vault was locked by this event.
    pub fn system_event(&mut self, kind: SystemEventKind) -> bool {
        let Some(vault) = self.vault.as_ref() else {
            return false;
        };
        let s = vault.settings();
        // A rule `true` imposes the lock whatever the local setting (ADR 0086 § 3).
        let rules = self.rules();
        let (wanted, reason) = match kind {
            SystemEventKind::Sleep => (
                s.lock_on_sleep || rules.and_then(|r| r.lock_on_sleep) == Some(true),
                LockReason::Sleep,
            ),
            SystemEventKind::SessionLock => (
                s.lock_on_session_lock || rules.and_then(|r| r.lock_on_session_lock) == Some(true),
                LockReason::SessionLock,
            ),
        };
        if wanted {
            self.lock(reason);
        }
        wanted
    }

    /// Refuses with `Throttled` while failed unlocks impose a wait.
    pub(crate) fn check_throttle(&self) -> Result<(), ErrorReply> {
        let now = Instant::now();
        if let Some(until) = self.throttled_until {
            if now < until {
                let wait = until.saturating_duration_since(now);
                return Err(ErrorReply {
                    code: ErrorCode::Throttled,
                    retry_after_s: Some(wait.as_secs() + u64::from(wait.subsec_nanos() > 0)),
                    versions: Vec::new(),
                    detail: None,
                });
            }
        }
        Ok(())
    }

    /// Counts a failed unlock (or a wrong current password) and sets the wait.
    pub(crate) fn record_failure(&mut self) {
        self.failures = self.failures.saturating_add(1);
        self.log.record(Event::UnlockFailed {
            failures: self.failures,
        });
        if self.failures >= FREE_FAILURES {
            let exp = (self.failures - FREE_FAILURES).min(16);
            let wait = Duration::from_secs(1u64 << exp).min(MAX_THROTTLE);
            self.throttled_until = Some(Instant::now() + wait);
        }
    }

    /// The master password was proven (a password change): the failures are forgotten.
    pub(crate) fn password_proven(&mut self) {
        self.failures = 0;
        self.throttled_until = None;
    }

    /// An opened vault: resets the failures, starts the inactivity delay, logs. A vault that
    /// is not the one this core was started for is closed at once and refused (§ 25.3).
    pub(crate) fn opened(&mut self, vault: Vault) -> Result<(), ErrorReply> {
        if let Err(refusal) = self.expected(&vault) {
            vault.close();
            return Err(refusal);
        }
        self.vault = Some(vault);
        self.password_proven();
        self.last_activity = Instant::now();
        self.verified_at = Some(self.last_activity);
        self.log.record(Event::Unlocked);
        // The organisation policy applies at once; an expired account or a policy this
        // version cannot read locks the vault again (ADR 0086, `docs/api-locale.md` § 27.3).
        // A deadline passed is checked once more against the policy locker alone (§ 27.4).
        self.apply_policy_at_opening()
    }

    /// Answers one request and logs its outcome (operation and result code only).
    pub fn handle(&mut self, request: Request) -> Result<Reply, ErrorReply> {
        let op = request.op();
        let result = self.dispatch(request);
        self.log.record(Event::Request {
            op,
            error: result.as_ref().err().map(|e| e.code),
        });
        result
    }

    /// Answers one server mode request (`docs/api-locale.md` § 15) and logs its outcome
    /// (operation and fixed result name only).
    pub fn handle_server(&mut self, request: ServerRequest) -> Result<ServerReply, ServerCode> {
        let op = request.op();
        let result = self.dispatch_server(request);
        // What the server brought may change the policy, the kind or the deadline.
        if self.vault.is_some() {
            let _ = self.apply_policy();
        }
        self.log.record(Event::ServerRequest {
            op,
            result: result.as_ref().map_or_else(|c| c.name(), |_| "ok"),
        });
        result
    }

    fn dispatch_server(&mut self, request: ServerRequest) -> Result<ServerReply, ServerCode> {
        match request {
            ServerRequest::DeviceEnrolStart { link } => return self.enrol_start(&link),
            ServerRequest::DeviceEnrolWait => {
                return match self.enrolling.as_mut() {
                    Some(e) => e.wait(),
                    None => Err(ServerCode::General(ErrorCode::NotFound)),
                }
            }
            ServerRequest::DeviceEnrolFinish {
                password,
                kdf,
                fingerprint,
            } => return self.enrol_finish(&password, kdf, &fingerprint),
            ServerRequest::DeviceEnrolCancel => {
                self.enrolling = None;
                return Ok(ServerReply::Done);
            }
            _ => {}
        }
        self.vault().map_err(|e| ServerCode::General(e.code))?;
        self.load_server();
        match (self.vault.as_ref(), self.server.as_mut()) {
            (Some(vault), Some(Ok(server))) => server.handle(vault, request),
            (_, Some(Err(code))) => Err(*code),
            _ => Err(ServerCode::General(ErrorCode::Internal)),
        }
    }

    /// `DeviceEnrolStart` (ADR 0081): only without a vault; a new start replaces the one in
    /// progress.
    fn enrol_start(&mut self, link: &str) -> Result<ServerReply, ServerCode> {
        self.creates_no_vault().map_err(ServerCode::General)?;
        if self.vault.is_some() || self.config.vault_path.exists() {
            return Err(ServerCode::General(ErrorCode::VaultExists));
        }
        self.enrolling = None;
        let (e, reply) = crate::server_mode::enrol::Enrolling::start(link)?;
        self.enrolling = Some(e);
        Ok(reply)
    }

    /// `DeviceEnrolFinish` (ADR 0081 § 1, step 6): creates the vault with the identity
    /// received, opens it, joins the server of the invitation and synchronises once, which
    /// inscribes this device. A failure after the vault is created leaves it created and
    /// open: joining can be done again from the server screen.
    ///
    /// `fingerprint` is the member fingerprint the user confirmed (§ 14, step 6). One that is
    /// not the fingerprint of the package received is refused and the enrolment is kept: no
    /// vault is created for a member the user did not confirm.
    fn enrol_finish(
        &mut self,
        password: &str,
        kdf: Option<crate::proto::KdfParams>,
        fingerprint: &str,
    ) -> Result<ServerReply, ServerCode> {
        self.creates_no_vault().map_err(ServerCode::General)?;
        if self.vault.is_some() || self.config.vault_path.exists() {
            return Err(ServerCode::General(ErrorCode::VaultExists));
        }
        if !self.enrolling.as_ref().is_some_and(|e| e.received()) {
            return Err(ServerCode::General(ErrorCode::NotFound));
        }
        if !self
            .enrolling
            .as_ref()
            .is_some_and(|e| e.confirms(fingerprint))
        {
            return Err(ServerCode::FingerprintMismatch);
        }
        // Before the identity is taken: another password can still be given.
        check_master(password).map_err(|e| ServerCode::General(e.code))?;
        let enrolled = self
            .enrolling
            .take()
            .ok_or(ServerCode::General(ErrorCode::NotFound))?
            .finish()?;
        create_parent(&self.config.vault_path).map_err(|e| ServerCode::General(e.code))?;
        let options = CreateOptions {
            device_label: device_label(),
            personal_locker_name: PERSONAL_LOCKER.to_owned(),
            kdf: match kdf {
                Some(k) => KdfCost::Params {
                    m_kib: k.m_kib,
                    t: k.t,
                    p: k.p,
                },
                None => KdfCost::Calibrate {
                    target: CALIBRATION_TARGET,
                    max_m_kib: CALIBRATION_MAX_M_KIB,
                    p: std::thread::available_parallelism()
                        .map_or(1, |n| u32::try_from(n.get()).unwrap_or(1))
                        .clamp(1, 4),
                },
            },
        };
        let vault = Vault::create_enrolled(
            &self.config.vault_path,
            password,
            &options,
            enrolled.identity,
        )
        .map_err(|e| ServerCode::General(vault_error(e).code))?;
        self.log.record(Event::VaultCreated);
        self.opened(vault)
            .map_err(|e| ServerCode::General(e.code))?;
        self.server = None;
        self.load_server();
        match (self.vault.as_ref(), self.server.as_mut()) {
            (Some(vault), Some(Ok(server))) => {
                server.join_enrolled(
                    vault,
                    &enrolled.url,
                    enrolled.roots,
                    &enrolled.server_fingerprint,
                    &enrolled.issuer,
                    enrolled.policy_locker,
                )?;
                // Shared lockers arrive once the certification device added this one.
                let _ = server.handle(vault, ServerRequest::ServerSync);
                Ok(ServerReply::Done)
            }
            (_, Some(Err(code))) => Err(*code),
            _ => Err(ServerCode::General(ErrorCode::Internal)),
        }
    }

    /// Replaces the wall clock of the server mode (quarantine delay, one-hour delays of the
    /// key log watch), now and after every load. For tests only: the core binary never calls
    /// it.
    #[doc(hidden)]
    pub fn set_server_clock(&mut self, clock: fn() -> u64) {
        self.server_clock = Some(clock);
        if let Some(Ok(m)) = self.server.as_mut() {
            m.set_clock(clock);
        }
    }

    /// Loads the server mode of the open vault if it is not loaded yet.
    fn load_server(&mut self) {
        if self.server.is_none() {
            if let Some(v) = &self.vault {
                let mut loaded = ServerMode::load(v, &self.config.vault_path);
                if let (Ok(m), Some(c)) = (loaded.as_mut(), self.server_clock) {
                    m.set_clock(c);
                }
                self.server = Some(loaded);
            }
        }
    }

    /// Runs `f` with the open vault and its server mode (`Locked`, `NoVault`, or the error of
    /// the annex otherwise).
    pub(crate) fn with_server<R>(
        &mut self,
        f: impl FnOnce(&Vault, &mut ServerMode) -> Result<R, ServerCode>,
    ) -> Result<R, ServerCode> {
        self.vault().map_err(|e| ServerCode::General(e.code))?;
        self.load_server();
        match (self.vault.as_ref(), self.server.as_mut()) {
            (Some(vault), Some(Ok(server))) => f(vault, server),
            (_, Some(Err(code))) => Err(*code),
            _ => Err(ServerCode::General(ErrorCode::Internal)),
        }
    }

    /// The server mode, if a vault is open and its annex loaded.
    pub(crate) fn server(&mut self) -> Option<&mut ServerMode> {
        self.load_server();
        self.server.as_mut()?.as_mut().ok()
    }

    /// Whether `locker` is a shared locker of the server mode.
    pub(crate) fn is_shared(&mut self, locker: &Id16) -> bool {
        self.server().is_some_and(|s| s.holds(locker))
    }

    /// Writes a secret of a shared locker (`docs/api-locale.md` § 15.4).
    pub(crate) fn write_shared(
        &mut self,
        locker: &Id16,
        secret: Option<Id16>,
        secret_type: SecretType,
        edit: SecretEdit,
    ) -> Result<Id16, ErrorReply> {
        self.vault()?;
        match (self.vault.as_ref(), self.server.as_mut()) {
            (Some(vault), Some(Ok(server))) => server
                .write(vault, locker, secret, secret_type, edit)
                .map_err(|c| {
                    ErrorReply::new(match c {
                        ServerCode::General(c) => c,
                        _ => ErrorCode::InvalidInput,
                    })
                }),
            _ => Err(ErrorReply::new(ErrorCode::NotFound)),
        }
    }

    /// Changes the folders of a shared locker (`docs/api-locale.md` § 20, ADR 0076).
    pub(crate) fn edit_shared_folders(
        &mut self,
        locker: &Id16,
        edits: Vec<hirzla_vault::folder::FolderEdit>,
    ) -> Result<(), ServerCode> {
        self.vault().map_err(|e| ServerCode::General(e.code))?;
        match (self.vault.as_ref(), self.server.as_mut()) {
            (Some(vault), Some(Ok(server))) => server.edit_folders(vault, locker, edits),
            _ => Err(ServerCode::General(ErrorCode::NotFound)),
        }
    }

    pub(crate) fn vault(&mut self) -> Result<&mut Vault, ErrorReply> {
        if self.vault.is_none() {
            return Err(ErrorReply::new(if self.config.vault_path.exists() {
                ErrorCode::Locked
            } else {
                ErrorCode::NoVault
            }));
        }
        self.last_activity = Instant::now();
        self.vault
            .as_mut()
            .ok_or_else(|| ErrorReply::new(ErrorCode::Locked))
    }

    fn dispatch(&mut self, request: Request) -> Result<Reply, ErrorReply> {
        match request {
            Request::Status => Ok(Reply::Status(self.status())),
            Request::VaultInfo => self.vault_info(),
            Request::Generate { length, classes } => {
                Ok(Reply::Generated(generator::generate(length, classes)?))
            }
            Request::GenerateWith { spec } => {
                Ok(Reply::GeneratedWith(generator::generate_with(&spec)?))
            }
            // Neither touches the vault nor counts as activity (ADR 0071).
            Request::ShowApp => self
                .app_window
                .show(Instant::now())
                .map(Reply::Flag)
                .map_err(ErrorReply::new),
            Request::AppPoll => Ok(Reply::Flag(self.app_window.poll(Instant::now()))),
            // A line of the log, nothing else: the typing happened in the application.
            Request::AutoTyped { what, terminal } => {
                self.log.record(Event::AutoTyped { what, terminal });
                Ok(Reply::Done)
            }
            Request::Init { password, kdf } => self.init(&password, kdf),
            Request::Unlock { password } => self.unlock(&password),
            Request::Lock => {
                self.lock(LockReason::Request);
                Ok(Reply::Done)
            }
            Request::Shutdown => {
                self.lock(LockReason::Shutdown);
                Ok(Reply::Done)
            }
            Request::VaultErase { vault } => self.erase(&vault),
            Request::List {
                query,
                include_trash,
                logins,
            } => self.list(query.as_deref().map(String::as_str), include_trash, logins),
            Request::Search {
                query,
                include_trash,
            } => self.search(&query, include_trash),
            Request::Read { selector, field } => self.read(&selector, field),
            Request::ReadSets { selector } => self.read_sets(&selector),
            Request::Create {
                locker,
                secret_type,
                fields,
                urls,
                tags,
            } => {
                let vault = self.vault()?;
                let locker = locker.unwrap_or_else(|| vault.personal_locker());
                self.create(locker, None, secret_type, fields, (urls, tags, Vec::new()))
            }
            Request::CreateIn {
                locker,
                folder,
                secret_type,
                fields,
                urls,
                tags,
                logins,
            } => self.create(locker, folder, secret_type, fields, (urls, tags, logins)),
            Request::SaveTargets => self.save_targets(),
            Request::Update {
                selector,
                set,
                clear,
                sets,
            } => {
                let (locker, id) = self.resolve(&selector)?;
                let text = |k: SetKind, list: Vec<Zeroizing<String>>| {
                    list.into_iter().map(move |t| (k, SetValue::Text(t)))
                };
                let mut edit = SecretEdit {
                    set: set
                        .into_iter()
                        .map(|(f, v)| (f, to_field_value(v)))
                        .collect(),
                    clear,
                    ..SecretEdit::default()
                };
                edit.add.extend(text(SetKind::Urls, sets.add_urls));
                edit.add.extend(text(SetKind::Tags, sets.add_tags));
                edit.remove.extend(text(SetKind::Urls, sets.remove_urls));
                edit.remove.extend(text(SetKind::Tags, sets.remove_tags));
                let apps = |list: Vec<AppLink>| {
                    list.into_iter().map(|a| (SetKind::Apps, SetValue::App(a)))
                };
                edit.add.extend(apps(sets.add_apps));
                edit.remove.extend(apps(sets.remove_apps));
                edit.add.extend(login_elements(sets.add_logins));
                edit.remove.extend(login_elements(sets.remove_logins));
                if let Some(t) = self.shared_type(&locker, &id) {
                    self.write_shared(&locker, Some(id), t, edit)?;
                } else {
                    self.vault()?
                        .update_secret(locker, id, edit)
                        .map_err(vault_error)?;
                }
                Ok(Reply::Done)
            }
            Request::Delete { selector, purge } => {
                let (locker, id) = self.resolve(&selector)?;
                if let Some(t) = self.shared_type(&locker, &id) {
                    if purge {
                        return Err(ErrorReply::new(ErrorCode::Unsupported));
                    }
                    let edit = SecretEdit {
                        state: Some(SecretState::Trash),
                        ..SecretEdit::default()
                    };
                    self.write_shared(&locker, Some(id), t, edit)?;
                    return Ok(Reply::Done);
                }
                let vault = self.vault()?;
                if purge {
                    vault.purge_secret(locker, id)
                } else {
                    vault.trash_secret(locker, id)
                }
                .map_err(vault_error)?;
                Ok(Reply::Done)
            }
            Request::Match { origin, logins } => self.matches(&origin, logins),
            Request::Fill {
                locker,
                id,
                origin,
                login,
            } => self.fill(locker, id, &origin, login.as_ref()),
            Request::MatchApp { app, logins } => {
                self.matching(Vec::new(), logins, |e| fillable_in(e, &app))
            }
            Request::FillApp {
                locker,
                id,
                app,
                login,
            } => self.fill_if(locker, id, login.as_ref(), |e| fillable_in(e, &app)),
            Request::ReadLogins { selector } => self.read_logins(&selector),
            Request::ReadApps { selector } => self.read_apps(&selector),
        }
    }

    fn status(&self) -> StatusInfo {
        StatusInfo {
            state: if self.vault.is_some() {
                VaultState::Unlocked
            } else if self.config.vault_path.exists() {
                VaultState::Locked
            } else {
                VaultState::Absent
            },
            auto_lock_s: self.auto_lock_delay().as_secs(),
            clipboard_clear_s: self.clipboard_clear_s(),
            hardening: self.config.hardening,
            core_version: CORE_VERSION.to_owned(),
            versions: SUPPORTED_VERSIONS.to_vec(),
        }
    }

    /// `VaultInfo` (§ 25.4): the identifier of the vault, read from the open vault or from
    /// the clear header of its file, and the mode and server once it is open. Not an
    /// activity: it does not postpone the automatic lock.
    fn vault_info(&mut self) -> Result<Reply, ErrorReply> {
        let Some(vault_id) = self.vault.as_ref().map(Vault::vault_id) else {
            return match hirzla_vault::vault_id_of(&self.config.vault_path) {
                Ok(vault_id) => Ok(Reply::VaultInfo(VaultInfo {
                    vault_id,
                    mode: None,
                    server: None,
                })),
                Err(VaultError::NotFound) => Err(ErrorReply::new(ErrorCode::NoVault)),
                Err(_) => Err(ErrorReply::new(ErrorCode::Corrupt)),
            };
        };
        self.load_server();
        let server = match self.server.as_ref() {
            Some(Ok(mode)) => mode.server_url().map(str::to_owned),
            _ => return Err(ErrorReply::new(ErrorCode::Corrupt)),
        };
        Ok(Reply::VaultInfo(VaultInfo {
            vault_id,
            mode: Some(if server.is_some() {
                VaultMode::Server
            } else {
                VaultMode::Standalone
            }),
            server,
        }))
    }

    fn init(&mut self, password: &str, kdf: Option<KdfParams>) -> Result<Reply, ErrorReply> {
        self.creates_no_vault()?;
        if self.vault.is_some() || self.config.vault_path.exists() {
            return Err(ErrorReply::new(ErrorCode::VaultExists));
        }
        check_master(password)?;
        create_parent(&self.config.vault_path)?;
        let kdf = match kdf {
            Some(k) => KdfCost::Params {
                m_kib: k.m_kib,
                t: k.t,
                p: k.p,
            },
            None => KdfCost::Calibrate {
                target: CALIBRATION_TARGET,
                max_m_kib: CALIBRATION_MAX_M_KIB,
                p: std::thread::available_parallelism()
                    .map_or(1, |n| u32::try_from(n.get()).unwrap_or(1))
                    .clamp(1, 4),
            },
        };
        let options = CreateOptions {
            device_label: device_label(),
            personal_locker_name: PERSONAL_LOCKER.to_owned(),
            kdf,
        };
        let vault =
            Vault::create(&self.config.vault_path, password, &options).map_err(vault_error)?;
        self.log.record(Event::VaultCreated);
        self.vault = Some(vault);
        self.last_activity = Instant::now();
        self.verified_at = Some(self.last_activity);
        self.log.record(Event::Unlocked);
        Ok(Reply::Done)
    }

    /// `VaultErase` (`docs/api-locale.md` § 26.1, ADR 0091): forgets the hardware keys of the
    /// vault's methods, locks it, then deletes its server annex and its file. The daemon
    /// stops the core after a success.
    fn erase(&mut self, id: &Id16) -> Result<Reply, ErrorReply> {
        let Some(vault) = self.vault.as_ref() else {
            return Err(ErrorReply::new(if self.config.vault_path.exists() {
                ErrorCode::Locked
            } else {
                ErrorCode::NoVault
            }));
        };
        if vault.vault_id() != *id {
            return Err(ErrorReply::new(ErrorCode::NotFound));
        }
        let fresh = self
            .verified_at
            .is_some_and(|t| Instant::now().saturating_duration_since(t) < ERASE_WINDOW);
        if !fresh {
            // The proof is stale: the client must have the user open the vault again.
            self.lock(LockReason::Request);
            return Err(ErrorReply::new(ErrorCode::Locked));
        }
        self.forget_hardware_keys();
        self.lock(LockReason::Erase);
        let annex = crate::server_mode::annex_path(&self.config.vault_path);
        let mut annex_tmp = annex.clone().into_os_string();
        annex_tmp.push(".tmp");
        for path in [annex.as_path(), Path::new(&annex_tmp)] {
            remove_if_present(path)?;
        }
        remove_if_present(&self.config.vault_path)?;
        self.log.record(Event::VaultErased);
        Ok(Reply::Done)
    }

    fn unlock(&mut self, password: &str) -> Result<Reply, ErrorReply> {
        if self.vault.is_some() {
            return Err(ErrorReply::new(ErrorCode::AlreadyUnlocked));
        }
        if !self.config.vault_path.exists() {
            return Err(ErrorReply::new(ErrorCode::NoVault));
        }
        self.check_throttle()?;
        match self.open_with_password(password) {
            Ok(v) => {
                self.opened(v)?;
                Ok(Reply::Done)
            }
            Err(VaultError::Unlock) => {
                self.record_failure();
                Err(ErrorReply::new(ErrorCode::UnlockFailed))
            }
            Err(e) => Err(vault_error(e)),
        }
    }

    /// Opens the vault with `password`, and with the hardware of this device when the vault
    /// is bound to it (ADR 0087): the material is released without any gesture, the password
    /// being the gesture. A bound vault whose hardware is not here answers `Unsupported`.
    fn open_with_password(&self, password: &str) -> Result<Vault, VaultError> {
        let path = &self.config.vault_path;
        let methods = hirzla_vault::unlock_methods(path)?;
        match methods.first() {
            Some(m) if m.kind == hirzla_vault::model::UNLOCK_BOUND => {
                let key = m.hardware.clone().ok_or(VaultError::Unsupported)?;
                let material = self
                    .bound_material(&key)
                    .map_err(|_| VaultError::Unsupported)?;
                Vault::open_bound(path, password, &key, material.as_bytes())
            }
            _ => Vault::open(path, password),
        }
    }

    /// `Create` and `CreateIn` (§ 6, § 28): a new secret in `locker`, in `folder` when given.
    fn create(
        &mut self,
        locker: Id16,
        folder: Option<Id16>,
        secret_type: SecretType,
        fields: Vec<(Field, ApiValue)>,
        (urls, tags, logins): (Vec<Zeroizing<String>>, Vec<Zeroizing<String>>, Vec<Login>),
    ) -> Result<Reply, ErrorReply> {
        self.vault()?;
        let shared = self.is_shared(&locker);
        let mut edit = SecretEdit {
            set: fields
                .into_iter()
                .map(|(f, v)| (f, to_field_value(v)))
                .collect(),
            ..SecretEdit::default()
        };
        edit.add
            .extend(urls.into_iter().map(|u| (SetKind::Urls, SetValue::Text(u))));
        edit.add
            .extend(tags.into_iter().map(|t| (SetKind::Tags, SetValue::Text(t))));
        edit.add.extend(login_elements(logins));
        self.put_in_folder(&locker, folder, &mut edit)
            .map_err(ErrorReply::new)?;
        let id = if shared {
            self.write_shared(&locker, None, secret_type, edit)?
        } else {
            self.vault()?
                .create_secret(locker, secret_type, edit)
                .map_err(vault_error)?
        };
        Ok(Reply::Created { locker, id })
    }

    /// Puts a new secret in `folder` of `locker` (§ 28): an active folder of that locker, or
    /// `InvalidInput`. The vault checks its own lockers again when it writes.
    pub(crate) fn put_in_folder(
        &mut self,
        locker: &Id16,
        folder: Option<Id16>,
        edit: &mut SecretEdit,
    ) -> Result<(), ErrorCode> {
        let Some(f) = folder else {
            return Ok(());
        };
        let known = if self.is_shared(locker) {
            self.server()
                .and_then(|s| s.folder_tree(locker))
                .is_some_and(|t| t.contains(&f))
        } else {
            self.vault()
                .map_err(|e| e.code)?
                .folder_tree(*locker)
                .is_ok_and(|t| t.contains(&f))
        };
        if !known {
            return Err(ErrorCode::InvalidInput);
        }
        edit.set.push((Field::Folder, FieldValue::Folder(Some(f))));
        Ok(())
    }

    /// `SaveTargets` (§ 28): the lockers this device may create a secret in, with their
    /// active folders. The personal locker first, then the vault's other lockers, then the
    /// shared lockers whose name is readable and where the member writes.
    fn save_targets(&mut self) -> Result<Reply, ErrorReply> {
        let by_name =
            |a: &SaveTarget, b: &SaveTarget| by_name((&a.name, &a.locker), (&b.name, &b.locker));
        let vault = self.vault()?;
        let mut own = Vec::new();
        for l in vault.lockers() {
            let tree = vault.folder_tree(l.id).map_err(vault_error)?;
            own.push(SaveTarget {
                locker: l.id,
                name: l.name,
                personal: l.personal,
                folders: crate::folders::service::wire_folders(&tree),
            });
        }
        own.sort_by(|a, b| b.personal.cmp(&a.personal).then_with(|| by_name(a, b)));
        let mut shared = Vec::new();
        if let Some(server) = self.server() {
            for (id, name) in server.lockers() {
                if !server.writable(&id) {
                    continue;
                }
                let Some(tree) = server.folder_tree(&id) else {
                    continue;
                };
                shared.push(SaveTarget {
                    locker: id,
                    name,
                    personal: false,
                    folders: crate::folders::service::wire_folders(&tree),
                });
            }
        }
        shared.sort_by(by_name);
        own.extend(shared);
        Ok(Reply::SaveTargets(own))
    }

    /// Every locker held here, own and shared, with the secrets `List` and `Search` may show.
    fn shelves(
        &mut self,
        include_trash: bool,
    ) -> Result<(Vec<Shelf>, Vec<LockerEntry>), ErrorReply> {
        let states: &[SecretState] = if include_trash {
            &[SecretState::Active, SecretState::Trash]
        } else {
            &[SecretState::Active]
        };
        let vault = self.vault()?;
        let mut shelves = vault.shelves(states).map_err(vault_error)?;
        let mut lockers: Vec<LockerEntry> = vault
            .lockers()
            .into_iter()
            .map(|l| LockerEntry {
                id: l.id,
                name: l.name,
                personal: l.personal,
            })
            .collect();
        if let Some(server) = self.server() {
            for (id, name) in server.lockers() {
                let mut entries = server.entries(&id);
                entries.retain(|e| states.contains(&e.state));
                shelves.push(Shelf {
                    locker: id,
                    name: name.clone(),
                    folders: server.folder_tree(&id).unwrap_or_default(),
                    entries,
                });
                lockers.push(LockerEntry {
                    id,
                    name,
                    personal: false,
                });
            }
        }
        Ok((shelves, lockers))
    }

    fn list(
        &mut self,
        query: Option<&str>,
        include_trash: bool,
        logins: bool,
    ) -> Result<Reply, ErrorReply> {
        let (shelves, lockers) = self.shelves(include_trash)?;
        let raw: Vec<(Id16, IndexEntry)> = match query {
            Some(q) => search::matching(shelves, q),
            None => shelves
                .into_iter()
                .flat_map(|s| s.entries.into_iter().map(move |e| (s.locker, e)))
                .collect(),
        };
        let mut entries: Vec<ListEntry> =
            raw.iter().map(|(l, e)| list_entry(*l, e, logins)).collect();
        // Case-insensitive order, compared character by character without a lowered copy.
        entries.sort_by(|a, b| {
            a.title
                .chars()
                .flat_map(char::to_lowercase)
                .cmp(b.title.chars().flat_map(char::to_lowercase))
                .then(a.id.cmp(&b.id))
        });
        Ok(Reply::List { entries, lockers })
    }

    /// `Search` (version 26, § 33): the order and the suggestions come from
    /// [`hirzla_vault::search`].
    fn search(&mut self, query: &str, include_trash: bool) -> Result<Reply, ErrorReply> {
        let (shelves, lockers) = self.shelves(include_trash)?;
        let found = search::search(shelves, query);
        Ok(Reply::Found {
            entries: found
                .entries
                .iter()
                .map(|(l, e)| list_entry(*l, e, true))
                .collect(),
            lockers,
            suggested: found.suggested,
        })
    }

    /// Finds the secret a selector designates: by identifiers (any state but purged), or by
    /// exact title, case-insensitive, among active secrets, which must be unique.
    fn resolve(&mut self, selector: &Selector) -> Result<(Id16, Id16), ErrorReply> {
        self.vault()?;
        let mut hits = Vec::new();
        if let Some(server) = self.server() {
            match selector {
                Selector::Id { locker, id } if server.holds(locker) => {
                    return if server.read(locker, id).is_some() {
                        Ok((*locker, *id))
                    } else {
                        Err(ErrorReply::new(ErrorCode::NotFound))
                    };
                }
                Selector::Id { .. } => {}
                Selector::Title(title) => {
                    for (l, _) in server.lockers() {
                        for e in server.entries(&l) {
                            if e.state == SecretState::Active && same_title(&e.title, title) {
                                hits.push((l, e.secret_id));
                            }
                        }
                    }
                }
            }
        }
        let vault = self.vault()?;
        match selector {
            Selector::Id { locker, id } => {
                let found = vault
                    .list(*locker)
                    .map_err(vault_error)?
                    .iter()
                    .any(|e| e.secret_id == *id && e.state != SecretState::Purged);
                if found {
                    Ok((*locker, *id))
                } else {
                    Err(ErrorReply::new(ErrorCode::NotFound))
                }
            }
            Selector::Title(title) => {
                for l in vault.lockers() {
                    for e in vault.list(l.id).map_err(vault_error)? {
                        if e.state == SecretState::Active && same_title(&e.title, title) {
                            hits.push((l.id, e.secret_id));
                        }
                    }
                }
                match hits.as_slice() {
                    [one] => Ok(*one),
                    [] => Err(ErrorReply::new(ErrorCode::NotFound)),
                    _ => Err(ErrorReply::new(ErrorCode::Ambiguous)),
                }
            }
        }
    }

    /// Active password secrets whose hosts contain exactly the host of `origin`, in the
    /// personal lockers and in the readable shared lockers (`docs/api-locale.md` § 6, `Match`;
    /// § 15.4; ADR 0092 § 5).
    fn matches(&mut self, origin: &str, logins: bool) -> Result<Reply, ErrorReply> {
        self.vault()?;
        let host = origin_host(origin).ok_or_else(|| ErrorReply::new(ErrorCode::InvalidInput))?;
        // Only what the browser needs: neither the secret's other hosts nor its tags.
        self.matching(vec![host.clone()], logins, |e| fillable(e, &host))
    }

    /// The `eligible` secrets of the personal lockers and of the readable shared lockers, as
    /// `Match` and `MatchApp` answer them: index data, sorted as `List`, with `hosts` in place
    /// of the hosts of each secret and no tag.
    fn matching(
        &mut self,
        hosts: Vec<String>,
        logins: bool,
        eligible: impl Fn(&IndexEntry) -> bool,
    ) -> Result<Reply, ErrorReply> {
        let vault = self.vault()?;
        let mut raw: Vec<(Id16, IndexEntry)> = Vec::new();
        for l in vault.lockers() {
            for e in vault.list(l.id).map_err(vault_error)? {
                raw.push((l.id, e));
            }
        }
        if let Some(server) = self.server() {
            for (l, _) in server.lockers() {
                for e in server.entries(&l) {
                    raw.push((l, e));
                }
            }
        }
        let mut entries: Vec<ListEntry> = raw
            .iter()
            .filter(|(_, e)| eligible(e))
            .map(|(l, e)| {
                let mut entry = list_entry(*l, e, logins);
                entry.hosts.clone_from(&hosts);
                entry.tags = Vec::new();
                entry
            })
            .collect();
        entries.sort_by(|a, b| {
            a.title
                .chars()
                .flat_map(char::to_lowercase)
                .cmp(b.title.chars().flat_map(char::to_lowercase))
                .then(a.id.cmp(&b.id))
        });
        Ok(Reply::Matches(entries))
    }

    /// User name and password of one secret, only if it is an active password secret whose
    /// hosts contain exactly the host of `origin` (`docs/api-locale.md` § 6, `Fill`). Every
    /// other case is `NotFound`, without saying which condition failed.
    fn fill(
        &mut self,
        locker: Id16,
        id: Id16,
        origin: &str,
        login: Option<&Zeroizing<String>>,
    ) -> Result<Reply, ErrorReply> {
        self.vault()?;
        let host = origin_host(origin).ok_or_else(|| ErrorReply::new(ErrorCode::InvalidInput))?;
        self.fill_if(locker, id, login, |e| fillable(e, &host))
    }

    /// User name and password of the secret `id`, only if its index entry is `eligible`
    /// (`Fill`, `FillApp`). A secret of a shared locker is read in the server's copy, as
    /// `Read` does (§ 15.4, ADR 0092 § 5). Every other case is `NotFound`, a `login` that is
    /// not one of the secret included (§ 31).
    fn fill_if(
        &mut self,
        locker: Id16,
        id: Id16,
        login: Option<&Zeroizing<String>>,
        eligible: impl Fn(&IndexEntry) -> bool,
    ) -> Result<Reply, ErrorReply> {
        self.vault()?;
        let not_found = || ErrorReply::new(ErrorCode::NotFound);
        let eligible = |e: &IndexEntry| e.secret_id == id && eligible(e);
        if self.is_shared(&locker) {
            let server = self.server().ok_or_else(not_found)?;
            if !server.entries(&locker).iter().any(eligible) {
                return Err(not_found());
            }
            return filled(server.read(&locker, &id).ok_or_else(not_found)?, login);
        }
        let vault = self.vault()?;
        if !vault
            .list(locker)
            .map_err(|_| not_found())?
            .iter()
            .any(eligible)
        {
            return Err(not_found());
        }
        let body = vault.read_secret(locker, id).map_err(vault_error)?;
        filled(&body, login)
    }

    fn read(&mut self, selector: &Selector, field: Field) -> Result<Reply, ErrorReply> {
        let (locker, id) = self.resolve(selector)?;
        if self.is_shared(&locker) {
            let body = self
                .server()
                .and_then(|s| s.read(&locker, &id))
                .ok_or_else(|| ErrorReply::new(ErrorCode::NotFound))?;
            return field_reply(body, field);
        }
        let body = self.vault()?.read_secret(locker, id).map_err(vault_error)?;
        field_reply(&body, field)
    }

    /// URLs and tags of a secret (`ReadSets`, version 15).
    fn read_sets(&mut self, selector: &Selector) -> Result<Reply, ErrorReply> {
        let (locker, id) = self.resolve(selector)?;
        if self.is_shared(&locker) {
            let body = self
                .server()
                .and_then(|s| s.read(&locker, &id))
                .ok_or_else(|| ErrorReply::new(ErrorCode::NotFound))?;
            return Ok(sets_reply(body));
        }
        let body = self.vault()?.read_secret(locker, id).map_err(vault_error)?;
        Ok(sets_reply(&body))
    }

    /// Other logins of a secret (`ReadLogins`, version 24).
    fn read_logins(&mut self, selector: &Selector) -> Result<Reply, ErrorReply> {
        let (locker, id) = self.resolve(selector)?;
        if self.is_shared(&locker) {
            let body = self
                .server()
                .and_then(|s| s.read(&locker, &id))
                .ok_or_else(|| ErrorReply::new(ErrorCode::NotFound))?;
            return Ok(Reply::Logins(body.logins()));
        }
        let body = self.vault()?.read_secret(locker, id).map_err(vault_error)?;
        Ok(Reply::Logins(body.logins()))
    }

    /// Application links of a secret (`ReadApps`, version 21).
    fn read_apps(&mut self, selector: &Selector) -> Result<Reply, ErrorReply> {
        let (locker, id) = self.resolve(selector)?;
        if self.is_shared(&locker) {
            let body = self
                .server()
                .and_then(|s| s.read(&locker, &id))
                .ok_or_else(|| ErrorReply::new(ErrorCode::NotFound))?;
            return Ok(Reply::Apps(body.app_links()));
        }
        let body = self.vault()?.read_secret(locker, id).map_err(vault_error)?;
        Ok(Reply::Apps(body.app_links()))
    }

    /// The type of a secret of a shared locker, `None` if `locker` is not shared.
    fn shared_type(&mut self, locker: &Id16, id: &Id16) -> Option<SecretType> {
        let server = self.server()?;
        if !server.holds(locker) {
            return None;
        }
        server.read(locker, id).map(|b| b.secret_type)
    }
}

/// The value of one field of a secret (`Read`).
/// Whether a secret can be filled on `host`: active, of type password, registered for exactly
/// that host (`docs/api-locale.md` § 6, `Match` and `Fill`).
fn fillable(e: &IndexEntry, host: &String) -> bool {
    e.state == SecretState::Active
        && e.secret_type == SecretType::Password
        && e.hosts.contains(host)
}

/// Whether a secret can be filled in the application `app`: active, of type password, linked
/// to exactly that application (`docs/api-locale.md` § 29, `MatchApp` and `FillApp`).
fn fillable_in(e: &IndexEntry, app: &AppLink) -> bool {
    e.state == SecretState::Active && e.secret_type == SecretType::Password && e.apps.contains(app)
}

/// The answer of `Fill`: the user name if any, and the password, which must exist. With
/// `login`, that login, which must be one of the secret.
fn filled(body: &SecretBody, login: Option<&Zeroizing<String>>) -> Result<Reply, ErrorReply> {
    let text = |f: Field| match body.fields.get(&f).map(|e| &e.value) {
        Some(FieldValue::Text(t)) => Some(t.clone()),
        _ => None,
    };
    let password = text(Field::Password).ok_or_else(|| ErrorReply::new(ErrorCode::NotFound))?;
    let main = text(Field::Username);
    let username = match login {
        None => main,
        Some(l) if main.as_ref() == Some(l) || body.logins().iter().any(|o| &o.value == l) => {
            Some(l.clone())
        }
        Some(_) => return Err(ErrorReply::new(ErrorCode::NotFound)),
    };
    Ok(Reply::Filled { username, password })
}

fn field_reply(body: &SecretBody, field: Field) -> Result<Reply, ErrorReply> {
    let entry = body
        .fields
        .get(&field)
        .ok_or_else(|| ErrorReply::new(ErrorCode::NotFound))?;
    match &entry.value {
        FieldValue::Text(t) => Ok(Reply::Value(ApiValue::Text(t.clone()))),
        FieldValue::Bool(b) => Ok(Reply::Value(ApiValue::Bool(*b))),
        _ => Err(ErrorReply::new(ErrorCode::Unsupported)),
    }
}

/// The visible URLs and tags of a secret, each once; tags sorted as in `List`.
fn sets_reply(body: &SecretBody) -> Reply {
    let texts = |k: SetKind| {
        let mut out: Vec<Zeroizing<String>> = Vec::new();
        if let Some(s) = body.sets.get(&k) {
            for v in s.visible() {
                if let SetValue::Text(t) = v {
                    if !out.iter().any(|x| x.as_str() == t.as_str()) {
                        out.push(t.clone());
                    }
                }
            }
        }
        out
    };
    let mut tags = texts(SetKind::Tags);
    tags.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    Reply::Sets {
        urls: texts(SetKind::Urls),
        tags,
    }
}

#[cfg(test)]
mod tests;
