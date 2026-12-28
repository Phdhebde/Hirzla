//! A connection to one core (`docs/api-locale.md`), over a Unix socket of the application's
//! private directory (ADR 0080 § 2). The core checks that this process runs under the
//! application's UID; this process checks the same of the core. Which core, and how its slot
//! is started, is the business of [`crate::vaults`].

use hirzla_core::client::Client;
use hirzla_core::folders::proto::{FolderReply, FolderRequest};
use hirzla_core::methods::proto::{MethodReply, MethodRequest};
use hirzla_core::org::proto::{OrgReply, OrgRequest};
use hirzla_core::profiles::proto::{ProfileReply, ProfileRequest};
use hirzla_core::proto::{ErrorCode, ErrorReply};
use hirzla_core::proto::{Reply, Request, Selector};
use hirzla_core::server_mode::proto::{ServerCode, ServerReply, ServerRequest};
use hirzla_core::totp::proto::{TotpReply, TotpRequest};
use hirzla_core::transfer::proto::{TransferReply, TransferRequest};
use hirzla_screens::org::Caller;
use hirzla_screens::web::first_web_address;
use zeroize::Zeroizing;

use crate::error::MobileError;

/// A connection to one core: one vault (ADR 0085 § 3).
pub struct CoreLink {
    client: Client,
}

impl CoreLink {
    /// A link over a connection already checked.
    #[must_use]
    pub fn new(client: Client) -> CoreLink {
        CoreLink { client }
    }

    /// Sends a request of the general family.
    ///
    /// # Errors
    /// [`MobileError`].
    pub fn call(&mut self, request: &Request) -> Result<Reply, MobileError> {
        Ok(self.client.call(request)?)
    }

    /// The address to open for `host`, a site shown on the record of a secret: the first
    /// `http` or `https` address the secret has there, read in the vault (HIR-66).
    ///
    /// # Errors
    /// [`MobileError`]; [`MobileError::NoWebAddress`] when the secret has none on `host`.
    pub fn web_address(
        &mut self,
        selector: &Selector,
        host: &str,
    ) -> Result<Zeroizing<String>, MobileError> {
        match self.call(&Request::ReadSets {
            selector: selector.clone(),
        })? {
            Reply::Sets { urls, .. } => first_web_address(&urls, Some(host))
                .map(Zeroizing::new)
                .ok_or(MobileError::NoWebAddress),
            _ => Err(MobileError::Protocol),
        }
    }

    /// Sends a request of the server mode family.
    ///
    /// # Errors
    /// [`MobileError`].
    pub fn call_server(&mut self, request: &ServerRequest) -> Result<ServerReply, MobileError> {
        self.client
            .call_server(request)?
            .map_err(MobileError::Server)
    }

    /// Sends a request of the enrolment of this device, whose refusals have their own texts.
    ///
    /// # Errors
    /// [`MobileError`]; a refusal is [`MobileError::Enrolment`].
    pub fn call_enrolment(&mut self, request: &ServerRequest) -> Result<ServerReply, MobileError> {
        self.client
            .call_server(request)?
            .map_err(MobileError::Enrolment)
    }

    /// Sends a request of the hardware methods family.
    ///
    /// # Errors
    /// [`MobileError`].
    pub fn call_methods(&mut self, request: &MethodRequest) -> Result<MethodReply, MobileError> {
        self.client
            .call_methods(request)?
            .map_err(|(code, wait)| MobileError::Method(code, wait))
    }

    /// Sends a request of the folder family (`docs/api-locale.md` § 20, ADR 0076).
    ///
    /// # Errors
    /// [`MobileError`]; a folder the vault refuses is [`MobileError::Invalid`], in words that
    /// say why it may be.
    pub fn call_folder(&mut self, request: &FolderRequest) -> Result<FolderReply, MobileError> {
        self.client.call_folder(request)?.map_err(|code| {
            if code == ErrorCode::InvalidInput {
                MobileError::Invalid("invalid.folder")
            } else {
                MobileError::Refused(ErrorReply::new(code))
            }
        })
    }

    /// Sends a request of the transfer family (`docs/api-locale.md` § 30, ADR 0103).
    ///
    /// # Errors
    /// [`MobileError`]; a refusal of the whole request is [`MobileError::Transfer`], in words
    /// that fit a move.
    pub fn call_transfer(
        &mut self,
        request: &TransferRequest,
    ) -> Result<TransferReply, MobileError> {
        self.client
            .call_transfer(request)?
            .map_err(MobileError::Transfer)
    }

    /// Sends a request of the profile family (`docs/api-locale.md` § 32, ADR 0108).
    ///
    /// # Errors
    /// [`MobileError`]; a refusal is [`MobileError::Refused`].
    pub fn call_profile(&mut self, request: &ProfileRequest) -> Result<ProfileReply, MobileError> {
        self.client
            .call_profile(request)?
            .map_err(|code| MobileError::Refused(ErrorReply::new(code)))
    }

    /// Sends a request of the TOTP family (`docs/api-locale.md`, ADR 0078).
    ///
    /// # Errors
    /// [`MobileError`]; a refusal is [`MobileError::Refused`].
    pub fn call_totp(&mut self, request: &TotpRequest) -> Result<TotpReply, MobileError> {
        self.client
            .call_totp(request)?
            .map_err(|code| MobileError::Refused(ErrorReply::new(code)))
    }
}

/// The organisation screens (`docs/api-locale.md` § 27.5) read and write through this link.
impl Caller for CoreLink {
    type Error = MobileError;

    fn org(&mut self, request: &OrgRequest) -> Result<Result<OrgReply, ServerCode>, MobileError> {
        Ok(self.client.call_org(request)?)
    }

    fn server(&mut self, request: &ServerRequest) -> Result<ServerReply, MobileError> {
        self.call_server(request)
    }

    fn refused(code: ServerCode) -> MobileError {
        MobileError::Server(code)
    }

    fn protocol() -> MobileError {
        MobileError::Protocol
    }
}
