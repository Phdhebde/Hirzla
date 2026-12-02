//! The application's link to the core (`docs/api-locale.md`). The application is a client
//! like the command line: it holds no key and receives only what it asks for.
//!
//! One connection is kept open and polled with `Status` by the interface, so that it never
//! sits idle long enough for the core to close it. This process hardens itself (no core
//! dump, no tracing) only after the core has accepted it once: on Linux a non-dumpable
//! process hides its executable, which the core reads to authorise it. For the same reason,
//! once hardened on Linux this process cannot open a new connection; losing the connection
//! then asks the user to restart the application ([`DesktopError::CoreLost`]).

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use hirzla_core::client::router::{spawn_core, Route, RouteError};
use hirzla_core::client::{sibling_core, Client, ClientError};
use hirzla_core::connections::proto::{ConnectionReply, ConnectionRequest};
use hirzla_core::folders::proto::{FolderReply, FolderRequest};
use hirzla_core::locker_export::proto::{ExportCode, ExportReply, ExportRequest};
use hirzla_core::methods::proto::{MethodCode, MethodOp, MethodReply, MethodRequest};
use hirzla_core::proto::{ErrorCode, Op, Reply, Request, StatusInfo};
use hirzla_core::selfmode::proto::{SelfCode, SelfOp, SelfReply, SelfRequest};
use hirzla_core::server_mode::proto::{ServerCode, ServerOp, ServerReply, ServerRequest};
use hirzla_core::totp::proto::{TotpReply, TotpRequest};
use hirzla_core::transport::Endpoint;
use hirzla_keystore::platform::HardeningReport;

use crate::error::DesktopError;

/// How long to wait for a core just started.
pub(crate) const START_TIMEOUT: Duration = Duration::from_secs(10);

/// Where the core is and how to treat this process.
#[derive(Debug, Clone)]
pub struct LinkConfig {
    /// Where the core listens, how it is started and, for a registered vault, the vault it
    /// must serve (`docs/api-locale.md` § 25.5).
    pub route: Route,
    /// Expected core executable (also the one started when none runs).
    pub core: PathBuf,
    /// Start the core when none runs.
    pub start_core: bool,
    /// Harden this process after the first accepted request.
    pub harden: bool,
}

impl LinkConfig {
    /// The configuration outside the vault registry, as before it existed: the user's
    /// endpoint (or `HIRZLA_SOCKET`), `hirzla-core` next to this executable, started on
    /// demand without argument, process hardened.
    ///
    /// # Errors
    /// [`DesktopError::CoreNotRunning`] when the endpoint or the executable cannot be found.
    pub fn for_this_process() -> Result<LinkConfig, DesktopError> {
        // Same environment as the command line and the core (which inherits it when this
        // process starts it): `HIRZLA_SOCKET`, `HIRZLA_VAULT`.
        let (endpoint, default) = match std::env::var_os("HIRZLA_SOCKET") {
            Some(s) => (
                Endpoint::parse(&s).map_err(|_| DesktopError::UntrustedCore)?,
                false,
            ),
            None => (
                Endpoint::default_for_user().map_err(|_| DesktopError::CoreNotRunning)?,
                true,
            ),
        };
        Ok(LinkConfig {
            route: Route::unregistered(endpoint, default, Vec::new()),
            core: this_core()?,
            start_core: true,
            harden: true,
        })
    }
}

/// `hirzla-core` next to this executable.
///
/// # Errors
/// [`DesktopError::CoreNotRunning`] when this executable cannot be found.
pub fn this_core() -> Result<PathBuf, DesktopError> {
    let exe = std::env::current_exe().map_err(|_| DesktopError::CoreNotRunning)?;
    Ok(sibling_core(&exe))
}

/// Asks a running core to bring the window of the application already started to the front
/// (`ShowApp`, ADR 0071): `true` if one is listening, and this process has nothing to do but
/// stop. It starts no core and does not harden this process: a second start must leave no
/// trace. One more try after a second if the core had just received the same call.
#[must_use]
pub fn another_instance_shown(config: &LinkConfig) -> bool {
    let Ok(mut client) = Client::connect(&config.route.endpoint, Some(&config.core)) else {
        return false;
    };
    for attempt in 0..2 {
        match client.call(&Request::ShowApp) {
            Ok(Reply::Flag(listening)) => return listening,
            Err(ClientError::Refused(r)) if r.code == ErrorCode::Throttled && attempt == 0 => {
                std::thread::sleep(Duration::from_millis(1100));
            }
            _ => return false,
        }
    }
    false
}

/// Hardening of this process (no core dump, no tracing), shared by every link to a core.
///
/// A link asks for it once a core has accepted this process. While it is **held**, the
/// request is only remembered: the application holds it until it has tried the core of
/// every registered vault (`docs/api-locale.md` § 25.10), since on Linux a hardened process
/// hides its executable from the cores it connects to afterwards.
#[derive(Debug, Default)]
pub struct ProcessHardening {
    held: AtomicBool,
    wanted: AtomicBool,
    report: OnceLock<HardeningReport>,
}

impl ProcessHardening {
    /// Not hardened, not held.
    #[must_use]
    pub fn new() -> Arc<ProcessHardening> {
        Arc::new(ProcessHardening::default())
    }

    /// Defers hardening until [`ProcessHardening::release`].
    pub fn hold(&self) {
        self.held.store(true, Ordering::SeqCst);
    }

    /// Ends the deferral, and hardens now if a core accepted this process meanwhile.
    pub fn release(&self) {
        self.held.store(false, Ordering::SeqCst);
        if self.wanted.load(Ordering::SeqCst) {
            self.apply();
        }
    }

    /// A core accepted this process: hardens it, now or at the release.
    fn accepted(&self) {
        self.wanted.store(true, Ordering::SeqCst);
        if !self.held.load(Ordering::SeqCst) {
            self.apply();
        }
    }

    fn apply(&self) {
        // Not `harden_process`: locking all memory of a process that hosts a web engine
        // would pin gigabytes of reserved address space and get it killed.
        self.report
            .get_or_init(hirzla_keystore::platform::harden_process_without_memory_lock);
    }

    /// What hardening this process obtained, once it is hardened.
    #[must_use]
    pub fn report(&self) -> Option<HardeningReport> {
        self.report.get().copied()
    }

    /// Whether this process can no longer be recognised by a core it is not connected to
    /// yet: hardened, on Linux, where a non-dumpable process hides its executable.
    #[must_use]
    pub fn blocks_new_connections(&self) -> bool {
        cfg!(target_os = "linux") && self.report.get().is_some()
    }
}

/// A link to the core, connected on demand.
pub struct CoreLink {
    config: LinkConfig,
    client: Option<Client>,
    hardening: Arc<ProcessHardening>,
    /// This link reached its core once: a core that stopped since is not started again.
    connected_once: bool,
}

/// Requests that may be sent again on a new connection when the old one broke: they change
/// nothing, or nothing more the second time.
fn is_idempotent(op: Op) -> bool {
    matches!(
        op,
        Op::Status | Op::List | Op::Read | Op::Generate | Op::Lock | Op::AppPoll | Op::VaultInfo
    )
}

/// Self-mode requests that may be sent again on a new connection.
fn is_idempotent_self(op: SelfOp) -> bool {
    matches!(
        op,
        SelfOp::SystemEvent
            | SelfOp::GetSettings
            | SelfOp::History
            | SelfOp::ReadVersion
            | SelfOp::RecoveryStatus
    )
}

/// Server mode requests that may be sent again on a new connection: those that read only.
fn is_idempotent_server(op: ServerOp) -> bool {
    matches!(
        op,
        ServerOp::ServerStatus | ServerOp::ServerIdentity | ServerOp::LockerMembers
    )
}

impl CoreLink {
    /// A link not yet connected, which hardens this process by itself once accepted.
    #[must_use]
    pub fn new(config: LinkConfig) -> CoreLink {
        CoreLink::sharing(config, ProcessHardening::new())
    }

    /// A link not yet connected, one of several: they share the hardening of this process.
    #[must_use]
    pub fn sharing(config: LinkConfig, hardening: Arc<ProcessHardening>) -> CoreLink {
        CoreLink {
            config,
            client: None,
            hardening,
            connected_once: false,
        }
    }

    /// What hardening this process obtained, once it is hardened.
    #[must_use]
    pub fn hardening(&self) -> Option<HardeningReport> {
        self.hardening.report()
    }

    /// Where the core of this link is, and how this process treats it.
    #[must_use]
    pub fn config(&self) -> &LinkConfig {
        &self.config
    }

    /// Whether this link holds a connection to its core.
    #[must_use]
    pub fn is_connected(&self) -> bool {
        self.client.is_some()
    }

    /// Connects (starting the core if allowed and needed), then waits for the core to accept
    /// this process with one `Status`, checks that it serves the vault of this link, then
    /// asks for the hardening of this process.
    fn connect(&mut self) -> Result<Client, DesktopError> {
        // Hardened on Linux, this process would only be refused: nothing is tried.
        if self.hardening.blocks_new_connections() {
            return Err(DesktopError::CoreLost);
        }
        let mut client = match self.try_connect() {
            Ok(c) => c,
            Err(ClientError::NotRunning) if self.config.start_core && !self.connected_once => {
                self.start_core()?;
                let deadline = Instant::now() + START_TIMEOUT;
                loop {
                    match self.try_connect() {
                        Ok(c) => break c,
                        Err(ClientError::NotRunning) if Instant::now() < deadline => {
                            std::thread::sleep(Duration::from_millis(50));
                        }
                        Err(e) => return Err(e.into()),
                    }
                }
            }
            Err(e) => return Err(self.connection_error(e)),
        };
        match client.call(&Request::Status) {
            Ok(_) => {}
            Err(e) => return Err(self.connection_error(e)),
        }
        // Nothing else is sent to a core that serves another vault (§ 25.5).
        self.config.route.verify(&mut client).map_err(|e| match e {
            RouteError::Client(e) => self.connection_error(e),
            other => DesktopError::from(other),
        })?;
        self.connected_once = true;
        if self.config.harden {
            self.hardening.accepted();
        }
        Ok(client)
    }

    fn try_connect(&self) -> Result<Client, ClientError> {
        Client::connect(&self.config.route.endpoint, Some(&self.config.core))
    }

    /// A core that stopped after this link reached it is not started again: the user is
    /// told ([`DesktopError::CoreLost`]).
    fn connection_error(&self, e: ClientError) -> DesktopError {
        match e {
            ClientError::NotRunning if self.connected_once => DesktopError::CoreLost,
            e => e.into(),
        }
    }

    fn start_core(&self) -> Result<(), DesktopError> {
        // A registered vault whose file is gone, or is another vault, is said as such: its
        // core would stop before listening (§ 25.3).
        if let Some(entry) = &self.config.route.entry {
            entry.check_file().map_err(DesktopError::Registry)?;
        }
        spawn_core(&self.config.core, &self.config.route.start_args)
            .map(drop)
            .map_err(|_| DesktopError::CoreNotRunning)
    }

    /// Sends one request; reconnects once if the connection broke and the request is safe
    /// to send again.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn call(&mut self, request: &Request) -> Result<Reply, DesktopError> {
        let mut retried = false;
        loop {
            let mut client = match self.client.take() {
                Some(c) => c,
                None => self.connect()?,
            };
            match client.call(request) {
                Ok(reply) => {
                    self.client = Some(client);
                    return Ok(reply);
                }
                Err(ClientError::Refused(r)) => {
                    // A refusal of the request leaves the connection usable, except a refusal
                    // of the connection itself (identifier 0), after which the core closes it.
                    if r.code != ErrorCode::Unauthorized {
                        self.client = Some(client);
                    }
                    return Err(DesktopError::Refused(r));
                }
                Err(ClientError::Io(_)) if !retried && is_idempotent(request.op()) => {
                    retried = true;
                }
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// Sends one Self-mode request (`docs/api-locale.md` § 16, version 5), with the same
    /// reconnection rule as [`CoreLink::call`].
    ///
    /// # Errors
    /// [`DesktopError`]; a refusal of the core through [`DesktopError::from_self`].
    pub fn call_self(&mut self, request: &SelfRequest) -> Result<SelfReply, DesktopError> {
        let mut retried = false;
        loop {
            let mut client = match self.client.take() {
                Some(c) => c,
                None => self.connect()?,
            };
            match client.call_self(request) {
                Ok(Ok(reply)) => {
                    self.client = Some(client);
                    return Ok(reply);
                }
                Ok(Err((code, retry_after_s))) => {
                    if code != SelfCode::General(ErrorCode::Unauthorized) {
                        self.client = Some(client);
                    }
                    return Err(DesktopError::from_self(code, retry_after_s));
                }
                Err(ClientError::Io(_)) if !retried && is_idempotent_self(request.op()) => {
                    retried = true;
                }
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// Sends one hardware unlock method request (`docs/api-locale.md` § 21, version 12). Only
    /// the list is sent again on a new connection: a gesture is never asked for twice.
    ///
    /// # Errors
    /// [`DesktopError`]; a refusal of the core through [`DesktopError::from_method`].
    pub fn call_methods(&mut self, request: &MethodRequest) -> Result<MethodReply, DesktopError> {
        let mut retried = false;
        loop {
            let mut client = match self.client.take() {
                Some(c) => c,
                None => self.connect()?,
            };
            match client.call_methods(request) {
                Ok(Ok(reply)) => {
                    self.client = Some(client);
                    return Ok(reply);
                }
                Ok(Err((code, retry_after_s))) => {
                    if code != MethodCode::General(ErrorCode::Unauthorized) {
                        self.client = Some(client);
                    }
                    return Err(DesktopError::from_method(code, retry_after_s));
                }
                Err(ClientError::Io(_)) if !retried && request.op() == MethodOp::UnlockMethods => {
                    retried = true;
                }
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// Sends one connection request (`docs/api-locale.md` § 17, version 6). Only the read is
    /// sent again on a new connection.
    ///
    /// # Errors
    /// [`DesktopError`]; a refusal of the core through [`crate::connections::refusal`].
    pub fn call_connection(
        &mut self,
        request: &ConnectionRequest,
    ) -> Result<ConnectionReply, DesktopError> {
        let mut retried = false;
        loop {
            let mut client = match self.client.take() {
                Some(c) => c,
                None => self.connect()?,
            };
            match client.call_connection(request) {
                Ok(Ok(reply)) => {
                    self.client = Some(client);
                    return Ok(reply);
                }
                Ok(Err(code)) => {
                    if code != ErrorCode::Unauthorized {
                        self.client = Some(client);
                    }
                    return Err(crate::connections::refusal(code));
                }
                Err(ClientError::Io(_))
                    if !retried && matches!(request, ConnectionRequest::Read { .. }) =>
                {
                    retried = true;
                }
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// Sends one folder request (`docs/api-locale.md` § 20, version 11). Only the tree, which
    /// changes nothing, is sent again on a new connection.
    ///
    /// # Errors
    /// [`DesktopError`]; a refusal of the core through [`crate::folders::refusal`].
    pub fn call_folder(&mut self, request: &FolderRequest) -> Result<FolderReply, DesktopError> {
        let mut retried = false;
        loop {
            let mut client = match self.client.take() {
                Some(c) => c,
                None => self.connect()?,
            };
            match client.call_folder(request) {
                Ok(Ok(reply)) => {
                    self.client = Some(client);
                    return Ok(reply);
                }
                Ok(Err(code)) => {
                    if code != ErrorCode::Unauthorized {
                        self.client = Some(client);
                    }
                    return Err(crate::folders::refusal(code));
                }
                Err(ClientError::Io(_))
                    if !retried && matches!(request, FolderRequest::Tree { .. }) =>
                {
                    retried = true;
                }
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// Sends one TOTP request (`docs/api-locale.md` § 22, version 13), with the same
    /// reconnection rule as [`CoreLink::call`]: only a code, which changes nothing, is asked
    /// again.
    ///
    /// # Errors
    /// [`DesktopError`]; a refusal of the core through [`crate::totp::refusal`].
    pub fn call_totp(&mut self, request: &TotpRequest) -> Result<TotpReply, DesktopError> {
        let mut retried = false;
        loop {
            let mut client = match self.client.take() {
                Some(c) => c,
                None => self.connect()?,
            };
            match client.call_totp(request) {
                Ok(Ok(reply)) => {
                    self.client = Some(client);
                    return Ok(reply);
                }
                Ok(Err(code)) => {
                    if code != ErrorCode::Unauthorized {
                        self.client = Some(client);
                    }
                    return Err(crate::totp::refusal(code));
                }
                Err(ClientError::Io(_))
                    if !retried && matches!(request, TotpRequest::Code { .. }) =>
                {
                    retried = true;
                }
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// Sends one server mode request (`docs/api-locale.md` § 15, version 4), with the same
    /// reconnection rule as [`CoreLink::call`]: only the requests that change nothing are sent
    /// again.
    ///
    /// # Errors
    /// [`DesktopError`]; a refusal of the core through [`DesktopError::from_server`].
    pub fn call_server(&mut self, request: &ServerRequest) -> Result<ServerReply, DesktopError> {
        let mut retried = false;
        loop {
            let mut client = match self.client.take() {
                Some(c) => c,
                None => self.connect()?,
            };
            match client.call_server(request) {
                Ok(Ok(reply)) => {
                    self.client = Some(client);
                    return Ok(reply);
                }
                Ok(Err(code)) => {
                    if code != ServerCode::General(ErrorCode::Unauthorized) {
                        self.client = Some(client);
                    }
                    return Err(DesktopError::from_server(code));
                }
                Err(ClientError::Io(_)) if !retried && is_idempotent_server(request.op()) => {
                    retried = true;
                }
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// Sends one export request (`docs/api-locale.md` § 19, version 10). Never sent again:
    /// an export writes a file, an import creates a locker.
    ///
    /// # Errors
    /// [`DesktopError`]; a refusal of the core through [`crate::locker_export::refusal`].
    pub fn call_export(&mut self, request: &ExportRequest) -> Result<ExportReply, DesktopError> {
        let mut client = match self.client.take() {
            Some(c) => c,
            None => self.connect()?,
        };
        match client.call_export(request) {
            Ok(Ok(reply)) => {
                self.client = Some(client);
                Ok(reply)
            }
            Ok(Err(code)) => {
                if code != ExportCode::General(ErrorCode::Unauthorized) {
                    self.client = Some(client);
                }
                Err(crate::locker_export::refusal(code))
            }
            Err(e) => Err(e.into()),
        }
    }

    /// The state of the core.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn status(&mut self) -> Result<StatusInfo, DesktopError> {
        match self.call(&Request::Status)? {
            Reply::Status(s) => Ok(s),
            _ => Err(DesktopError::Protocol),
        }
    }

    /// Drops the connection (the next call opens a new one, if this process still can).
    pub fn disconnect(&mut self) {
        self.client = None;
    }

    /// Stops the core of this link if one runs (`Shutdown`); none is started for it.
    ///
    /// # Errors
    /// [`DesktopError`] when a core runs there and cannot be asked: it is left alone.
    pub fn stop_core(&mut self) -> Result<(), DesktopError> {
        let start = std::mem::replace(&mut self.config.start_core, false);
        let result = self.call(&Request::Shutdown);
        self.config.start_core = start;
        self.client = None;
        match result {
            Ok(_) | Err(DesktopError::CoreNotRunning | DesktopError::CoreLost) => Ok(()),
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_harmless_requests_are_sent_again() {
        assert!(is_idempotent(Op::Status));
        assert!(is_idempotent(Op::List));
        assert!(is_idempotent(Op::Read));
        assert!(!is_idempotent(Op::Create));
        assert!(!is_idempotent(Op::Update));
        assert!(!is_idempotent(Op::Delete));
        assert!(!is_idempotent(Op::Init));
        assert!(!is_idempotent(Op::Unlock));
        assert!(!is_idempotent(Op::Shutdown));
        assert!(is_idempotent_self(SelfOp::GetSettings));
        assert!(is_idempotent_self(SelfOp::History));
        assert!(!is_idempotent_self(SelfOp::ChangePassword));
        assert!(!is_idempotent_self(SelfOp::RecoveryCreate));
        assert!(!is_idempotent_self(SelfOp::RecoveryUnlock));
        assert!(!is_idempotent_self(SelfOp::ImportKdbx));
        assert!(!is_idempotent_self(SelfOp::RestoreVersion));
        assert!(is_idempotent_server(ServerOp::ServerStatus));
        assert!(is_idempotent_server(ServerOp::LockerMembers));
        assert!(!is_idempotent_server(ServerOp::ServerJoin));
        assert!(!is_idempotent_server(ServerOp::ServerSync));
        assert!(!is_idempotent_server(ServerOp::RoleGrant));
        assert!(!is_idempotent_server(ServerOp::RoleRevoke));
        assert!(!is_idempotent_server(ServerOp::SharedLockerCreate));
    }
}
