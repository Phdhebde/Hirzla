//! The application's link to the core (`docs/api-locale.md`). The application is a client
//! like the command line: it holds no key and receives only what it asks for.
//!
//! One connection is kept open and polled with `Status` by the interface, so that it never
//! sits idle long enough for the core to close it. This process hardens itself (no core
//! dump, no tracing) only after the core has accepted it once: on Linux a non-dumpable
//! process hides its executable, which the core reads to authorise it. For the same reason,
//! once hardened on Linux this process cannot open a new connection; losing the connection
//! then asks the user to restart the application ([`DesktopError::CoreLost`]).
//!
//! With several vaults (`docs/api-locale.md` § 25.10) there is one link per registered vault,
//! each to the route of its registry entry, and the hardening is shared ([`Hardening`]): this
//! process hardens itself only after it has tried to join every core.

use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use hirzla_core::client::router::{Route, RouteError};
use hirzla_core::client::{sibling_core, Client, ClientError};
use hirzla_core::connections::proto::{ConnectionReply, ConnectionRequest};
use hirzla_core::folders::proto::{FolderReply, FolderRequest};
use hirzla_core::locker_export::proto::{ExportCode, ExportReply, ExportRequest};
use hirzla_core::methods::proto::{MethodCode, MethodOp, MethodReply, MethodRequest};
use hirzla_core::org::proto::{OrgReply, OrgRequest};
use hirzla_core::profiles::proto::{ProfileReply, ProfileRequest};
use hirzla_core::proto::{ErrorCode, ErrorReply, Op, Reply, Request, StatusInfo, VaultState};
use hirzla_core::registry::RegistryError;
use hirzla_core::selfmode::proto::{SelfCode, SelfOp, SelfReply, SelfRequest};
use hirzla_core::server_mode::proto::{ServerCode, ServerOp, ServerReply, ServerRequest};
use hirzla_core::ssh::proto::{SshReply, SshRequest};
use hirzla_core::totp::proto::{TotpReply, TotpRequest};
use hirzla_core::transfer::proto::{TransferReply, TransferRequest};
use hirzla_core::transport::Endpoint;
use hirzla_keystore::platform::HardeningReport;

use crate::error::DesktopError;

/// How long to wait for a core just started.
const START_TIMEOUT: Duration = Duration::from_secs(10);

/// The hardening of this process, shared by its links: applied once, after the cores it
/// talks to have accepted it.
#[derive(Debug, Clone, Default)]
pub struct Hardening(Arc<OnceLock<HardeningReport>>);

impl Hardening {
    /// What hardening this process obtained, once it is hardened.
    #[must_use]
    pub fn get(&self) -> Option<HardeningReport> {
        self.0.get().copied()
    }

    /// Hardens this process, once.
    pub fn apply(&self) -> HardeningReport {
        // Not `harden_process`: locking all memory of a process that hosts a web engine
        // would pin gigabytes of reserved address space and get it killed.
        *self
            .0
            .get_or_init(hirzla_keystore::platform::harden_process_without_memory_lock)
    }
}

/// The number of the current opening of a vault: what was granted while it was open is worth
/// nothing once the number changed ([`crate::ssh_agent`]). Read without waiting for the link.
/// No two openings share a number, not even those of two vaults.
#[derive(Debug, Clone)]
pub struct Opening(Arc<AtomicU64>);

static OPENINGS: AtomicU64 = AtomicU64::new(1);

impl Default for Opening {
    fn default() -> Opening {
        Opening(Arc::new(AtomicU64::new(
            OPENINGS.fetch_add(1, Ordering::Relaxed),
        )))
    }
}

impl Opening {
    /// The number.
    #[must_use]
    pub fn number(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }

    /// The vault was seen locked.
    pub fn end(&self) {
        self.0
            .store(OPENINGS.fetch_add(1, Ordering::Relaxed), Ordering::SeqCst);
    }
}

/// Where the core is and how to treat this process.
#[derive(Debug, Clone)]
pub struct LinkConfig {
    /// Where the core listens, the arguments it is started with, and the registered vault
    /// it must serve (none outside the registry).
    pub route: Route,
    /// Expected core executable (also the one started when none runs).
    pub core: PathBuf,
    /// Start the core when none runs.
    pub start_core: bool,
    /// Harden this process after the first accepted request.
    pub harden: bool,
}

impl LinkConfig {
    /// The configuration outside the registry: the endpoint of `HIRZLA_SOCKET`, or the
    /// user's default one; `hirzla-core` next to this executable, started on demand without
    /// argument (it inherits `HIRZLA_SOCKET` and `HIRZLA_VAULT` from this process), process
    /// hardened.
    ///
    /// # Errors
    /// [`DesktopError::CoreNotRunning`] when the endpoint or the executable cannot be found.
    pub fn for_this_process() -> Result<LinkConfig, DesktopError> {
        let (endpoint, default_endpoint) = match std::env::var_os("HIRZLA_SOCKET") {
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
            route: Route::unregistered(endpoint, default_endpoint, Vec::new()),
            core: core_for_this_process()?,
            start_core: true,
            harden: true,
        })
    }

    /// The configuration of a link to a route of the registry (`docs/api-locale.md`
    /// § 25.10): the core is started on demand; this process is hardened by its set of
    /// links, once all were tried.
    #[must_use]
    pub fn for_route(route: Route, core: PathBuf) -> LinkConfig {
        LinkConfig {
            route,
            core,
            start_core: true,
            harden: false,
        }
    }
}

/// `hirzla-core` next to this executable.
///
/// # Errors
/// [`DesktopError::CoreNotRunning`] when this executable cannot be found.
pub fn core_for_this_process() -> Result<PathBuf, DesktopError> {
    let exe = std::env::current_exe().map_err(|_| DesktopError::CoreNotRunning)?;
    Ok(sibling_core(&exe))
}

/// Asks a running core to bring the window of the application already started to the front
/// (`ShowApp`, ADR 0071): `true` if one is listening, and this process has nothing to do but
/// stop. It starts no core and does not harden this process: a second start must leave no
/// trace. One more try after a second if the core had just received the same call.
#[must_use]
pub fn another_instance_shown(config: &LinkConfig) -> bool {
    // The core of the vault, or the one still serving it at its former endpoint (§ 25.12).
    let endpoints = std::iter::once(&config.route.endpoint).chain(config.route.legacy.as_ref());
    for endpoint in endpoints {
        let Ok(mut client) = Client::connect(endpoint, Some(&config.core)) else {
            continue;
        };
        for attempt in 0..2 {
            match client.call(&Request::ShowApp) {
                Ok(Reply::Flag(true)) => return true,
                Err(ClientError::Refused(r)) if r.code == ErrorCode::Throttled && attempt == 0 => {
                    std::thread::sleep(Duration::from_millis(1100));
                }
                _ => break,
            }
        }
    }
    false
}

/// A link to the core, connected on demand.
pub struct CoreLink {
    config: LinkConfig,
    client: Option<Client>,
    hardening: Hardening,
    /// The core accepted this process at least once.
    joined: bool,
    opening: Opening,
}

/// Requests that may be sent again on a new connection when the old one broke: they change
/// nothing, or nothing more the second time.
fn is_idempotent(op: Op) -> bool {
    matches!(
        op,
        Op::Status | Op::List | Op::Read | Op::Generate | Op::Lock | Op::AppPoll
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

/// Hardware unlock method requests that may be sent again: only the list, a gesture is
/// never asked for twice.
fn is_idempotent_method(op: MethodOp) -> bool {
    op == MethodOp::UnlockMethods
}

/// Organisation policy requests that may be sent again: those that read only.
fn is_idempotent_org(request: &OrgRequest) -> bool {
    matches!(
        request,
        OrgRequest::OrgPolicyRead | OrgRequest::AccountKindList | OrgRequest::OrgRulesRead
    )
}

/// Connection requests that may be sent again: only the read.
fn is_idempotent_connection(request: &ConnectionRequest) -> bool {
    matches!(request, ConnectionRequest::Read { .. })
}

/// Folder requests that may be sent again: only the tree, which changes nothing.
fn is_idempotent_folder(request: &FolderRequest) -> bool {
    matches!(request, FolderRequest::Tree { .. })
}

/// Transfer requests that may be sent again: only the preview. A move sent twice could copy
/// a secret twice.
fn is_idempotent_transfer(request: &TransferRequest) -> bool {
    matches!(request, TransferRequest::Preview { .. })
}

/// SSH key requests that may be sent again: only the list.
fn is_idempotent_ssh(request: &SshRequest) -> bool {
    matches!(request, SshRequest::Identities)
}

/// TOTP requests that may be sent again: only a code, which changes nothing.
fn is_idempotent_totp(request: &TotpRequest) -> bool {
    matches!(request, TotpRequest::Code { .. })
}

impl CoreLink {
    /// A link not yet connected, with its own hardening.
    #[must_use]
    pub fn new(config: LinkConfig) -> CoreLink {
        CoreLink::sharing(config, Hardening::default())
    }

    /// A link not yet connected, which shares `hardening` with the other links of this
    /// process.
    #[must_use]
    pub fn sharing(config: LinkConfig, hardening: Hardening) -> CoreLink {
        CoreLink {
            config,
            client: None,
            hardening,
            joined: false,
            opening: Opening::default(),
        }
    }

    /// The opening of the vault, renewed each time this link sees it locked.
    #[must_use]
    pub fn opening(&self) -> &Opening {
        &self.opening
    }

    /// The configuration of this link.
    #[must_use]
    pub fn config(&self) -> &LinkConfig {
        &self.config
    }

    /// Gives this link the route its vault has now: another alias or rank in the registry,
    /// or the route of the entry a vault just created was adopted under. The connection
    /// already open, if any, is kept: it is to that same vault.
    pub fn set_route(&mut self, route: Route) {
        self.config.route = route;
    }

    /// What hardening this process obtained, once it is hardened.
    #[must_use]
    pub fn hardening(&self) -> Option<HardeningReport> {
        self.hardening.get()
    }

    /// Connects (starting the core if allowed and needed), waits for the core to accept this
    /// process with one `Status`, checks that it serves the vault of the route
    /// (`docs/api-locale.md` § 25.5), then hardens this process once if this link is the one
    /// that decides it.
    fn connect(&mut self) -> Result<Client, DesktopError> {
        let route = &self.config.route;
        let core = &self.config.core;
        // A core is started by a link that was never accepted, or by a process not hardened
        // yet; afterwards a core that went away is said lost.
        let may_start = self.config.start_core && (!self.joined || self.hardening.get().is_none());
        let connected = if may_start {
            route.connect_or_start(core, START_TIMEOUT)
        } else {
            route.connect(Some(core))
        };
        let client = connected.map_err(|e| self.route_error(e))?;
        self.joined = true;
        if self.config.harden {
            self.hardening.apply();
        }
        Ok(client)
    }

    /// Opens the connection if it is not open: used to join every core before this process
    /// hardens itself.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn join(&mut self) -> Result<(), DesktopError> {
        if self.client.is_none() {
            self.client = Some(self.connect()?);
        }
        Ok(())
    }

    /// A connection error after this process was hardened on Linux cannot be repaired from
    /// here: the core can no longer read this executable.
    fn connection_error(&self, e: ClientError) -> DesktopError {
        let hardened = self.hardening.get().is_some();
        let hidden = cfg!(target_os = "linux") && hardened;
        match e {
            ClientError::Refused(r) if hidden && r.code == ErrorCode::Unauthorized => {
                DesktopError::CoreLost
            }
            ClientError::NotRunning if hardened && self.joined => DesktopError::CoreLost,
            e => e.into(),
        }
    }

    fn route_error(&self, e: RouteError) -> DesktopError {
        match e {
            RouteError::Client(e) => self.connection_error(e),
            RouteError::Registry(RegistryError::NoVault) => DesktopError::VaultMissing,
            RouteError::WrongVault | RouteError::Registry(_) => DesktopError::WrongVault,
            RouteError::CoreNotStarted
            | RouteError::NoEndpoint
            | RouteError::UnknownAlias
            | RouteError::NoDefault => DesktopError::CoreNotRunning,
        }
    }

    /// Sends one request of any family: takes the open connection or opens one, keeps it
    /// after a reply or a refusal (except a refusal of the connection itself, identifier 0,
    /// after which the core closes it), and opens a new one once if the connection broke and
    /// `idempotent` says the request is safe to send again. Any other client error drops the
    /// connection.
    fn exchange<T, C>(
        &mut self,
        idempotent: bool,
        mut send: impl FnMut(&mut Client) -> Result<Result<T, C>, ClientError>,
        unauthorized: impl Fn(&C) -> bool,
        refusal: impl FnOnce(C) -> DesktopError,
    ) -> Result<T, DesktopError> {
        let mut retried = false;
        loop {
            let mut client = match self.client.take() {
                Some(c) => c,
                None => self.connect()?,
            };
            match send(&mut client) {
                Ok(Ok(reply)) => {
                    self.client = Some(client);
                    return Ok(reply);
                }
                Ok(Err(code)) => {
                    if !unauthorized(&code) {
                        self.client = Some(client);
                    }
                    let refused = refusal(code);
                    if refused.code() == ErrorCode::Locked.name() {
                        self.opening.end();
                    }
                    return Err(refused);
                }
                Err(ClientError::Io(_)) if !retried && idempotent => retried = true,
                Err(e) => {
                    // A core that went away took the opening with it.
                    self.opening.end();
                    return Err(e.into());
                }
            }
        }
    }

    /// Sends one request; reconnects once if the connection broke and the request is safe
    /// to send again.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn call(&mut self, request: &Request) -> Result<Reply, DesktopError> {
        let reply = self.exchange(
            is_idempotent(request.op()),
            |c| match c.call(request) {
                Ok(reply) => Ok(Ok(reply)),
                Err(ClientError::Refused(r)) => Ok(Err(r)),
                Err(e) => Err(e),
            },
            |r| r.code == ErrorCode::Unauthorized,
            DesktopError::Refused,
        );
        if reply.is_ok() && matches!(request, Request::Lock) {
            self.opening.end();
        }
        reply
    }

    /// Sends one Self-mode request (`docs/api-locale.md` § 16, version 5), with the same
    /// reconnection rule as [`CoreLink::call`].
    ///
    /// # Errors
    /// [`DesktopError`]; a refusal of the core through [`DesktopError::from_self`].
    pub fn call_self(&mut self, request: &SelfRequest) -> Result<SelfReply, DesktopError> {
        self.exchange(
            is_idempotent_self(request.op()),
            |c| c.call_self(request),
            |(code, _)| *code == SelfCode::General(ErrorCode::Unauthorized),
            |(code, retry_after_s)| DesktopError::from_self(code, retry_after_s),
        )
    }

    /// Sends one hardware unlock method request (`docs/api-locale.md` § 21, version 12). Only
    /// the list is sent again on a new connection: a gesture is never asked for twice.
    ///
    /// # Errors
    /// [`DesktopError`]; a refusal of the core through [`DesktopError::from_method`].
    pub fn call_methods(&mut self, request: &MethodRequest) -> Result<MethodReply, DesktopError> {
        self.exchange(
            is_idempotent_method(request.op()),
            |c| c.call_methods(request),
            |(code, _)| *code == MethodCode::General(ErrorCode::Unauthorized),
            |(code, retry_after_s)| DesktopError::from_method(code, retry_after_s),
        )
    }

    /// Sends one profile request (`docs/api-locale.md` § 32, version 25). Only the read is sent
    /// again on a new connection.
    ///
    /// # Errors
    /// [`DesktopError`]; a refusal of the core through [`crate::profiles::refusal`].
    pub fn call_profile(&mut self, request: &ProfileRequest) -> Result<ProfileReply, DesktopError> {
        self.exchange(
            matches!(request, ProfileRequest::Read { .. }),
            |c| c.call_profile(request),
            |code| *code == ErrorCode::Unauthorized,
            crate::profiles::refusal,
        )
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
        self.exchange(
            is_idempotent_connection(request),
            |c| c.call_connection(request),
            |code| *code == ErrorCode::Unauthorized,
            crate::connections::refusal,
        )
    }

    /// Sends one folder request (`docs/api-locale.md` § 20, version 11). Only the tree, which
    /// changes nothing, is sent again on a new connection.
    ///
    /// # Errors
    /// [`DesktopError`]; a refusal of the core through [`crate::folders::refusal`].
    pub fn call_folder(&mut self, request: &FolderRequest) -> Result<FolderReply, DesktopError> {
        self.exchange(
            is_idempotent_folder(request),
            |c| c.call_folder(request),
            |code| *code == ErrorCode::Unauthorized,
            crate::folders::refusal,
        )
    }

    /// Sends one transfer request (`docs/api-locale.md` § 30, version 23). Only the preview,
    /// which changes nothing, is sent again on a new connection.
    ///
    /// # Errors
    /// [`DesktopError`]; a refusal of the core through [`DesktopError::from_transfer`].
    pub fn call_transfer(
        &mut self,
        request: &TransferRequest,
    ) -> Result<TransferReply, DesktopError> {
        self.exchange(
            is_idempotent_transfer(request),
            |c| c.call_transfer(request),
            |code| *code == ServerCode::General(ErrorCode::Unauthorized),
            DesktopError::from_transfer,
        )
    }

    /// Sends one TOTP request (`docs/api-locale.md` § 22, version 13), with the same
    /// reconnection rule as [`CoreLink::call`]: only a code, which changes nothing, is asked
    /// again.
    ///
    /// # Errors
    /// [`DesktopError`]; a refusal of the core through [`crate::totp::refusal`].
    pub fn call_totp(&mut self, request: &TotpRequest) -> Result<TotpReply, DesktopError> {
        self.exchange(
            is_idempotent_totp(request),
            |c| c.call_totp(request),
            |code| *code == ErrorCode::Unauthorized,
            crate::totp::refusal,
        )
    }

    /// Sends one SSH key request (`docs/api-locale.md` § 33, version 26). Only the list is sent
    /// again.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn call_ssh(&mut self, request: &SshRequest) -> Result<SshReply, DesktopError> {
        self.exchange(
            is_idempotent_ssh(request),
            |c| c.call_ssh(request),
            |code| *code == ErrorCode::Unauthorized,
            |code| DesktopError::Refused(ErrorReply::new(code)),
        )
    }

    /// Sends one server mode request (`docs/api-locale.md` § 15, version 4), with the same
    /// reconnection rule as [`CoreLink::call`]: only the requests that change nothing are sent
    /// again.
    ///
    /// # Errors
    /// [`DesktopError`]; a refusal of the core through [`DesktopError::from_server`].
    pub fn call_server(&mut self, request: &ServerRequest) -> Result<ServerReply, DesktopError> {
        self.exchange(
            is_idempotent_server(request.op()),
            |c| c.call_server(request),
            |code| *code == ServerCode::General(ErrorCode::Unauthorized),
            DesktopError::from_server,
        )
    }

    /// Sends one organisation policy request (`docs/api-locale.md` § 27, versions 18 and 22).
    /// Only the reads are sent again after a lost connection. The core's refusal comes back as
    /// is (`Locked`, `Unsupported` in mode Self…): what it means depends on the request
    /// (`hirzla_screens::org::Refusal`). The connection is kept whatever it is.
    ///
    /// # Errors
    /// [`DesktopError`] for the transport; the inner result carries the core's refusal.
    pub fn call_org(
        &mut self,
        request: &OrgRequest,
    ) -> Result<Result<OrgReply, ServerCode>, DesktopError> {
        self.exchange(
            is_idempotent_org(request),
            |c| c.call_org(request).map(Ok::<_, Infallible>),
            |never: &Infallible| match *never {},
            |never| match never {},
        )
    }

    /// Sends one export request (`docs/api-locale.md` § 19, version 10). Never sent again:
    /// an export writes a file, an import creates a locker.
    ///
    /// # Errors
    /// [`DesktopError`]; a refusal of the core through [`crate::locker_export::refusal`].
    pub fn call_export(&mut self, request: &ExportRequest) -> Result<ExportReply, DesktopError> {
        self.exchange(
            false,
            |c| c.call_export(request),
            |code| *code == ExportCode::General(ErrorCode::Unauthorized),
            crate::locker_export::refusal,
        )
    }

    /// The state of the core.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn status(&mut self) -> Result<StatusInfo, DesktopError> {
        match self.call(&Request::Status)? {
            Reply::Status(s) => {
                if s.state != VaultState::Unlocked {
                    self.opening.end();
                }
                Ok(s)
            }
            _ => Err(DesktopError::Protocol),
        }
    }

    /// Drops the connection (the next call opens a new one, if this process still can).
    pub fn disconnect(&mut self) {
        self.client = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hirzla_core::connections::proto::ConnectionFields;
    use hirzla_core::org::proto::OrgRules;
    use zeroize::Zeroizing;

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

    #[test]
    fn only_the_reads_of_the_policy_are_sent_again() {
        for r in [
            OrgRequest::OrgPolicyRead,
            OrgRequest::AccountKindList,
            OrgRequest::OrgRulesRead,
        ] {
            assert!(is_idempotent_org(&r), "{r:?}");
        }
        for r in [
            OrgRequest::PolicyLockerCreate,
            OrgRequest::PolicyLockerConfirm {
                fingerprint: String::new(),
            },
            OrgRequest::OrgPolicyPropose {
                rules: OrgRules::default(),
            },
        ] {
            assert!(!is_idempotent_org(&r), "{r:?}");
        }
    }

    #[test]
    fn only_the_method_list_is_sent_again() {
        for op in MethodOp::ALL {
            assert_eq!(
                is_idempotent_method(op),
                op == MethodOp::UnlockMethods,
                "{op:?}"
            );
        }
    }

    #[test]
    fn only_the_reads_of_connections_folders_and_codes_are_sent_again() {
        let (locker, id) = ([1u8; 16], [2u8; 16]);
        let name = || Zeroizing::new("x".to_owned());
        assert!(is_idempotent_connection(&ConnectionRequest::Read {
            locker,
            id
        }));
        assert!(!is_idempotent_connection(&ConnectionRequest::Update {
            locker,
            id,
            set: ConnectionFields::default(),
            clear: Vec::new(),
        }));
        assert!(is_idempotent_folder(&FolderRequest::Tree { locker: None }));
        assert!(!is_idempotent_folder(&FolderRequest::Create {
            locker,
            name: name(),
            parent: None,
        }));
        assert!(!is_idempotent_folder(&FolderRequest::Delete {
            locker,
            folder: id
        }));
        assert!(is_idempotent_transfer(&TransferRequest::Preview {
            from: locker,
            secrets: vec![id],
        }));
        assert!(!is_idempotent_transfer(&TransferRequest::Transfer {
            from: locker,
            secrets: vec![id],
            to: id,
            folder: None,
            approved: Vec::new(),
        }));
        assert!(is_idempotent_ssh(&SshRequest::Identities));
        assert!(!is_idempotent_ssh(&SshRequest::Sign {
            locker,
            id,
            session: vec![0; 32],
            host_key: vec![0],
            request: vec![0],
        }));
        assert!(is_idempotent_totp(&TotpRequest::Code {
            locker,
            id,
            next: false
        }));
        assert!(!is_idempotent_totp(&TotpRequest::Set {
            locker,
            id,
            input: name(),
        }));
        assert!(!is_idempotent_totp(&TotpRequest::Clear { locker, id }));
    }
}
