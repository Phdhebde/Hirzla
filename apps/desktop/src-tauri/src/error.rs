//! Errors shown to the interface. Each one carries a stable code and a message for the user,
//! in the language of the interface (ADR 0096): the text every client shares for a refusal
//! (`hirzla_core::messages`), or one of this application (`locales/`). None carries a secret,
//! a path or a cryptographic cause. The codes never depend on the language.

use crate::i18n;
use hirzla_core::client::ClientError;
use hirzla_core::locker_export::proto::ExportCode;
use hirzla_core::messages;
use hirzla_core::methods::proto::MethodCode;
use hirzla_core::proto::{ErrorCode, ErrorReply};
use hirzla_core::registry::RegistryError;
use hirzla_core::selfmode::proto::SelfCode;
use hirzla_core::server_mode::proto::ServerCode;
use hirzla_screens::org::Refusal;
use serde::ser::SerializeStruct;

/// An error of the desktop application, as the web view receives it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DesktopError {
    /// The core refused the request.
    #[error("the core refused the request: {}", .0.code.name())]
    Refused(ErrorReply),
    /// No core could be reached or started.
    #[error("the core is not running")]
    CoreNotRunning,
    /// The process behind the endpoint is not the expected core, or the endpoint is not
    /// private: nothing was sent.
    #[error("untrusted core")]
    UntrustedCore,
    /// The connection to the core was lost and this process cannot open a new one.
    #[error("connection to the core lost")]
    CoreLost,
    /// The connection to the core failed.
    #[error("connection error")]
    Connection,
    /// The file of a registered vault is not at its registered path.
    #[error("vault file missing")]
    VaultMissing,
    /// The file, or the core answering, is not the registered vault: nothing more was sent.
    #[error("not the registered vault")]
    WrongVault,
    /// The vault registry was refused, or no vault carries this identifier.
    #[error("vault registry refused")]
    Registry,
    /// The core answered outside the protocol.
    #[error("protocol error")]
    Protocol,
    /// A value given by the interface is refused before reaching the core. The payload is
    /// the catalog key of the message (`invalid.*`, `autotype.*`).
    #[error("invalid input: {0}")]
    Invalid(&'static str),
    /// The two master password entries differ.
    #[error("passwords differ")]
    Mismatch,
    /// The clipboard is not available.
    #[error("clipboard unavailable")]
    Clipboard,
    /// The import file could not be read or parsed. The payload is the catalog key of the
    /// message (`import.*`).
    #[error("import refused: {0}")]
    Import(&'static str),
    /// The user closed a dialog without choosing.
    #[error("cancelled")]
    Cancelled,
    /// The secret has no `http` or `https` address to open.
    #[error("no web address")]
    NoWebAddress,
    /// The core refused a server mode request (`docs/api-locale.md` § 15.5).
    #[error("the core refused the server mode request: {}", .0.name())]
    Server(ServerCode),
    /// The core refused a move to another locker (`docs/api-locale.md` § 30).
    #[error("the core refused the transfer: {}", .0.name())]
    Transfer(ServerCode),
    /// The core refused a hardware unlock method request (`docs/api-locale.md` § 21).
    #[error("the core refused the unlock method request: {}", .0.name())]
    Method(MethodCode),
    /// The core refused an export request (`docs/api-locale.md` § 19.3).
    #[error("the core refused the export request: {}", .0.name())]
    Export(ExportCode),
    /// The core refused the import of a KeePass database (`docs/api-locale.md` § 16.4).
    #[error("the core refused the import: {}", .0.name())]
    Kdbx(SelfCode),
    /// The core refused a request of the organisation policy, or the form was filled with a
    /// value it does not offer (`docs/api-locale.md` § 27.2).
    #[error("the organisation request was refused: {}", .0.code())]
    Org(Refusal),
    /// The TOTP secret given is not one (`docs/api-locale.md` § 22.4).
    #[error("invalid TOTP secret")]
    Totp,
}

impl DesktopError {
    /// Stable code, for the interface's logic.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            DesktopError::Refused(r) => r.code.name(),
            DesktopError::CoreNotRunning => "core_not_running",
            DesktopError::UntrustedCore => "untrusted_core",
            DesktopError::CoreLost => "core_lost",
            DesktopError::Connection => "connection",
            DesktopError::VaultMissing => "vault_missing",
            DesktopError::WrongVault => "wrong_vault",
            DesktopError::Registry => "registry",
            DesktopError::Protocol => "protocol",
            DesktopError::Invalid(_) => "invalid",
            DesktopError::Mismatch => "mismatch",
            DesktopError::Clipboard => "clipboard",
            DesktopError::Import(_) => "import",
            DesktopError::Cancelled => "cancelled",
            DesktopError::NoWebAddress => "no_web_address",
            // "access_lost" for the refusal of a locker: the interface shows it apart.
            DesktopError::Server(ServerCode::ServerRefused(4))
            | DesktopError::Transfer(ServerCode::ServerRefused(4)) => "access_lost",
            DesktopError::Server(c) | DesktopError::Transfer(c) => c.name(),
            DesktopError::Method(c) => c.name(),
            DesktopError::Export(c) => c.name(),
            DesktopError::Kdbx(_) => "import",
            DesktopError::Org(r) => r.code(),
            DesktopError::Totp => "invalid",
        }
    }

    /// Message for the user, in the current language of the interface (French: « vous »).
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            DesktopError::Refused(r) => messages::refusal(r),
            DesktopError::CoreNotRunning => messages::not_running(),
            DesktopError::UntrustedCore => messages::untrusted_core(),
            DesktopError::CoreLost => i18n::t("error.core_lost"),
            DesktopError::Connection => messages::connection_failed(),
            DesktopError::VaultMissing => messages::registry(RegistryError::NoVault),
            DesktopError::WrongVault => messages::wrong_vault(),
            DesktopError::Registry => i18n::t("error.registry"),
            DesktopError::Protocol => messages::protocol(),
            DesktopError::Invalid(key) => i18n::t(key),
            DesktopError::Mismatch => i18n::t("error.mismatch"),
            DesktopError::Clipboard => i18n::t("error.clipboard"),
            DesktopError::Import(key) => i18n::t(key),
            DesktopError::Cancelled => i18n::t("error.cancelled"),
            DesktopError::NoWebAddress => i18n::t("error.no_web_address"),
            DesktopError::Server(c) => messages::server(*c),
            DesktopError::Transfer(c) => messages::transfer(Some(*c)),
            DesktopError::Method(c) => messages::method(*c, None),
            DesktopError::Export(c) => messages::export(*c),
            DesktopError::Kdbx(c) => messages::self_mode(*c, None),
            DesktopError::Org(r) => r.message(),
            DesktopError::Totp => messages::totp(ErrorCode::InvalidInput),
        }
    }

    /// A refusal of a server mode request (`docs/api-locale.md` § 15.5). A general refusal
    /// that is not about the server (locked vault, connection) keeps its usual meaning.
    #[must_use]
    pub fn from_server(code: ServerCode) -> DesktopError {
        match code {
            ServerCode::General(c @ (ErrorCode::InvalidInput | ErrorCode::NotFound)) => {
                DesktopError::Server(ServerCode::General(c))
            }
            ServerCode::General(c) => DesktopError::Refused(ErrorReply::new(c)),
            other => DesktopError::Server(other),
        }
    }

    /// A refusal of a whole move to another locker (`docs/api-locale.md` § 30.2). The general
    /// refusals whose meaning differs here keep the transfer family.
    #[must_use]
    pub fn from_transfer(code: ServerCode) -> DesktopError {
        match code {
            ServerCode::General(
                ErrorCode::InvalidInput
                | ErrorCode::NotFound
                | ErrorCode::Unsupported
                | ErrorCode::PolicyEnforced,
            ) => DesktopError::Transfer(code),
            ServerCode::General(c) => DesktopError::Refused(ErrorReply::new(c)),
            other => DesktopError::Transfer(other),
        }
    }

    /// A refusal of a hardware unlock method request (`docs/api-locale.md` § 21). The general
    /// refusals whose meaning differs here keep the method family; the others keep their
    /// usual meaning.
    #[must_use]
    pub fn from_method(code: MethodCode, retry_after_s: Option<u64>) -> DesktopError {
        match code {
            MethodCode::General(
                ErrorCode::UnlockFailed
                | ErrorCode::InvalidInput
                | ErrorCode::NotFound
                | ErrorCode::Unsupported
                | ErrorCode::Busy,
            ) => DesktopError::Method(code),
            MethodCode::General(code) => DesktopError::Refused(ErrorReply {
                code,
                retry_after_s,
                versions: Vec::new(),
                detail: retry_after_s,
            }),
            other => DesktopError::Method(other),
        }
    }

    /// A refusal of a Self-mode request (`docs/api-locale.md` § 16).
    #[must_use]
    pub fn from_self(code: SelfCode, retry_after_s: Option<u64>) -> DesktopError {
        match code {
            SelfCode::General(code) => DesktopError::Refused(ErrorReply {
                code,
                retry_after_s,
                versions: Vec::new(),
                detail: retry_after_s,
            }),
            code => DesktopError::Kdbx(code),
        }
    }

    /// Seconds to wait, for a throttled unlock.
    #[must_use]
    pub fn retry_after_s(&self) -> Option<u64> {
        match self {
            DesktopError::Refused(r) if r.code == ErrorCode::Throttled => {
                Some(r.retry_after_s.unwrap_or(1))
            }
            _ => None,
        }
    }
}

impl serde::Serialize for DesktopError {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut st = s.serialize_struct("DesktopError", 3)?;
        st.serialize_field("code", self.code())?;
        st.serialize_field("message", &self.message())?;
        st.serialize_field("retry_after_s", &self.retry_after_s())?;
        st.end()
    }
}

impl From<ClientError> for DesktopError {
    fn from(e: ClientError) -> Self {
        match e {
            ClientError::NotRunning => DesktopError::CoreNotRunning,
            ClientError::UnsafeEndpoint | ClientError::UntrustedCore(_) => {
                DesktopError::UntrustedCore
            }
            ClientError::Refused(r) => DesktopError::Refused(r),
            ClientError::Protocol => DesktopError::Protocol,
            ClientError::Io(_) => DesktopError::Connection,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn serialised_error_has_code_message_and_delay() {
        let mut r = ErrorReply::new(ErrorCode::Throttled);
        r.retry_after_s = Some(8);
        let json = serde_json::to_value(DesktopError::Refused(r)).unwrap();
        assert_eq!(json["code"], "throttled");
        assert_eq!(json["retry_after_s"], 8);
        assert!(json["message"].as_str().unwrap().contains("8 s"));
        let json = serde_json::to_value(DesktopError::Mismatch).unwrap();
        assert_eq!(json["code"], "mismatch");
        assert!(json["retry_after_s"].is_null());
    }

    #[test]
    fn self_mode_refusals_keep_the_delay_and_name_the_import_cause() {
        let e = DesktopError::from_self(SelfCode::General(ErrorCode::Throttled), Some(4));
        assert_eq!(e.retry_after_s(), Some(4));
        for code in [
            SelfCode::ImportUnsupported,
            SelfCode::ImportKeyRejected,
            SelfCode::ImportMalformed,
        ] {
            let e = DesktopError::from_self(code, None);
            assert_eq!(e.code(), "import");
            assert!(e.message().contains("KeePass"));
            assert!(e.message().ends_with('.'));
        }
    }

    #[test]
    fn server_refusals_have_a_code_and_a_french_message() {
        for code in [
            ServerCode::NotJoined,
            ServerCode::AlreadyJoined,
            ServerCode::ServerUnverified,
            ServerCode::FingerprintMismatch,
            ServerCode::ServerUnreachable,
            ServerCode::ServerRefused(3),
            ServerCode::ServerRefused(4),
            ServerCode::ServerRefused(7),
            ServerCode::DeviceRevoked,
            ServerCode::ReadersChanged,
            ServerCode::Forbidden,
            ServerCode::UnknownMember,
            ServerCode::KeyLogRejected,
            ServerCode::General(ErrorCode::InvalidInput),
            ServerCode::General(ErrorCode::NotFound),
        ] {
            let e = DesktopError::from_server(code);
            assert!(e.message().ends_with('.'), "{}", e.message());
            assert!(!e.code().is_empty());
        }
        assert_eq!(
            DesktopError::from_server(ServerCode::ServerRefused(4)).code(),
            "access_lost"
        );
        assert_eq!(
            DesktopError::from_server(ServerCode::KeyLogRejected).code(),
            "keylog_rejected"
        );
        // A locked vault stays a locked vault, whatever the request.
        assert_eq!(
            DesktopError::from_server(ServerCode::General(ErrorCode::Locked)).code(),
            "locked"
        );
    }
}
