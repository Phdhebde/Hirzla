//! Errors shown to the user, in the language of the interface. They carry no secret and no
//! detail useful to an attacker (`CLAUDE.md`, conventions).

use hirzla_core::client::ClientError;
use hirzla_core::messages;
use hirzla_core::methods::proto::MethodCode;
use hirzla_core::proto::ErrorReply;
use hirzla_core::registry::RegistryError;
use hirzla_core::server_mode::proto::ServerCode;
use hirzla_screens::org::Refusal;
use serde::Serialize;

use crate::i18n;

/// An error of a command, as the web view receives it.
#[derive(Debug, thiserror::Error)]
pub enum MobileError {
    /// The core cannot be reached (yet).
    #[error("core not reachable")]
    CoreNotRunning,
    /// The core refused.
    #[error("refused by the core")]
    Refused(ErrorReply),
    /// A hardware method request was refused, with the wait of a throttled one.
    #[error("method refused")]
    Method(MethodCode, Option<u64>),
    /// A server mode request was refused.
    #[error("server mode refused")]
    Server(ServerCode),
    /// A move to another locker was refused (`docs/api-locale.md` § 30).
    #[error("transfer refused")]
    Transfer(ServerCode),
    /// The enrolment of this phone was refused (`docs/api-locale.md` § 15.11).
    #[error("enrolment refused")]
    Enrolment(ServerCode),
    /// A request of the organisation screens was refused (`docs/api-locale.md` § 27.2).
    #[error("organisation request refused")]
    Org(Refusal),
    /// The secret has no web address on the site chosen.
    #[error("no web address")]
    NoWebAddress,
    /// The fingerprint was not given (cancelled, too many tries, none enrolled).
    #[error("fingerprint not given")]
    NoFingerprint,
    /// An input refused before reaching the core. The payload is the catalog key of the
    /// message (`invalid.*`).
    #[error("invalid input")]
    Invalid(&'static str),
    /// The core's reply does not follow the protocol.
    #[error("protocol error")]
    Protocol,
    /// The Kotlin layer failed.
    #[error("native layer error")]
    Native,
    /// The vault registry was refused, or names a file that is no core slot.
    #[error("vault registry refused")]
    Registry(RegistryError),
    /// The file of a registered vault is missing.
    #[error("vault file missing")]
    VaultMissing,
    /// The file, or the core answering, is not the registered vault: nothing more was sent.
    #[error("not the registered vault")]
    WrongVault,
    /// No registered vault carries this identifier.
    #[error("unknown vault")]
    UnknownVault,
}

impl From<Refusal> for MobileError {
    fn from(r: Refusal) -> Self {
        MobileError::Org(r)
    }
}

impl From<RegistryError> for MobileError {
    fn from(e: RegistryError) -> Self {
        match e {
            RegistryError::NoVault => MobileError::VaultMissing,
            RegistryError::NotAVault | RegistryError::VaultMismatch => MobileError::WrongVault,
            e => MobileError::Registry(e),
        }
    }
}

impl From<hirzla_core::client::router::RouteError> for MobileError {
    fn from(e: hirzla_core::client::router::RouteError) -> Self {
        use hirzla_core::client::router::RouteError;
        match e {
            RouteError::Registry(e) => e.into(),
            RouteError::WrongVault => MobileError::WrongVault,
            RouteError::Client(e) => e.into(),
            RouteError::UnknownAlias | RouteError::NoDefault => MobileError::UnknownVault,
            RouteError::NoEndpoint | RouteError::CoreNotStarted => MobileError::CoreNotRunning,
        }
    }
}

impl From<ClientError> for MobileError {
    fn from(e: ClientError) -> Self {
        match e {
            ClientError::Refused(r) => MobileError::Refused(r),
            ClientError::Protocol => MobileError::Protocol,
            _ => MobileError::CoreNotRunning,
        }
    }
}

#[derive(Serialize)]
struct Wire {
    code: &'static str,
    message: String,
    retry_after_s: Option<u64>,
}

impl MobileError {
    /// Stable code, for the interface's logic.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            MobileError::CoreNotRunning => "core",
            MobileError::Refused(r) => r.code.name(),
            MobileError::Method(..) => "method",
            MobileError::Server(c) | MobileError::Transfer(c) | MobileError::Enrolment(c) => {
                c.name()
            }
            MobileError::Org(r) => r.code(),
            MobileError::NoWebAddress => "no_web_address",
            MobileError::NoFingerprint => "fingerprint",
            MobileError::Invalid(_)
            | MobileError::Registry(
                RegistryError::TooManyVaults
                | RegistryError::InvalidAlias
                | RegistryError::DuplicateAlias,
            ) => "invalid",
            MobileError::Protocol => "protocol",
            MobileError::Native => "native",
            MobileError::Registry(_) => "registry",
            MobileError::VaultMissing => "vault_missing",
            MobileError::WrongVault => "wrong_vault",
            MobileError::UnknownVault => "unknown_vault",
        }
    }

    /// Message for the user, in the language of the interface: the text every client shares
    /// for a refusal (`hirzla_core::messages`), or one of the mobile applications.
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            MobileError::CoreNotRunning => messages::not_running(),
            MobileError::Refused(r) => messages::refusal(r),
            MobileError::Method(c, wait) => messages::method(*c, *wait),
            MobileError::Server(c) => messages::server(*c),
            MobileError::Transfer(c) => messages::transfer(Some(*c)),
            MobileError::Enrolment(c) => messages::enrolment(*c),
            MobileError::Org(r) => r.message(),
            MobileError::NoWebAddress => i18n::t("error.no_web_address"),
            MobileError::NoFingerprint => i18n::t("error.fingerprint"),
            MobileError::Invalid(key) => i18n::t(key),
            MobileError::Protocol => messages::protocol(),
            MobileError::Native => i18n::t("error.native"),
            MobileError::Registry(e) => messages::registry(*e),
            MobileError::VaultMissing => messages::registry(RegistryError::NoVault),
            MobileError::WrongVault => messages::wrong_vault(),
            MobileError::UnknownVault => i18n::t("error.unknown_vault"),
        }
    }

    /// Seconds to wait, for a throttled request.
    #[must_use]
    pub fn retry_after_s(&self) -> Option<u64> {
        match self {
            MobileError::Refused(r) => r.retry_after_s,
            MobileError::Method(_, wait) => *wait,
            _ => None,
        }
    }
}

impl Serialize for MobileError {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        Wire {
            code: self.code(),
            message: self.message(),
            retry_after_s: self.retry_after_s(),
        }
        .serialize(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_enrolment_has_its_own_texts() {
        let code = ServerCode::ApprovalInvalid;
        let (e, s) = (MobileError::Enrolment(code), MobileError::Server(code));
        assert_eq!(e.code(), s.code());
        assert_ne!(e.message(), s.message());
    }

    #[test]
    fn a_throttled_method_says_how_long_to_wait() {
        let e = MobileError::Method(
            MethodCode::General(hirzla_core::proto::ErrorCode::Throttled),
            Some(7),
        );
        assert_eq!(e.retry_after_s(), Some(7));
        assert!(e.message().contains("7 s"));
    }
}
