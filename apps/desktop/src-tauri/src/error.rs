//! Errors shown to the interface. Each one carries a stable code and a message for the user,
//! in the language of the interface (ADR 0096, catalog in `locales/`); none carries a secret,
//! a path or a cryptographic cause. The codes never depend on the language.

use crate::i18n;
use hirzla_core::client::ClientError;
use hirzla_core::locker_export::proto::ExportCode;
use hirzla_core::methods::proto::MethodCode;
use hirzla_core::proto::{ErrorCode, ErrorReply};
use hirzla_core::selfmode::proto::SelfCode;
use hirzla_core::server_mode::proto::ServerCode;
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
    /// The core refused a hardware unlock method request (`docs/api-locale.md` § 21).
    #[error("the core refused the unlock method request: {}", .0.name())]
    Method(MethodCode),
    /// The core refused an export request (`docs/api-locale.md` § 19.3).
    #[error("the core refused the export request: {}", .0.name())]
    Export(ExportCode),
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
            DesktopError::Server(ServerCode::ServerRefused(4)) => "access_lost",
            DesktopError::Server(c) => c.name(),
            DesktopError::Method(c) => c.name(),
            DesktopError::Export(c) => c.name(),
        }
    }

    /// Message for the user, in the current language of the interface (French: « vous »).
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            DesktopError::Refused(r) => refusal_message(r),
            DesktopError::CoreNotRunning => i18n::t("error.core_not_running"),
            DesktopError::UntrustedCore => i18n::t("error.untrusted_core"),
            DesktopError::CoreLost => i18n::t("error.core_lost"),
            DesktopError::Connection => i18n::t("error.connection"),
            DesktopError::VaultMissing => i18n::t("error.vault_missing"),
            DesktopError::WrongVault => i18n::t("error.wrong_vault"),
            DesktopError::Registry => i18n::t("error.registry"),
            DesktopError::Protocol => i18n::t("error.protocol"),
            DesktopError::Invalid(key) => i18n::t(key),
            DesktopError::Mismatch => i18n::t("error.mismatch"),
            DesktopError::Clipboard => i18n::t("error.clipboard"),
            DesktopError::Import(key) => i18n::t(key),
            DesktopError::Cancelled => i18n::t("error.cancelled"),
            DesktopError::NoWebAddress => i18n::t("error.no_web_address"),
            DesktopError::Server(c) => server_message(*c),
            DesktopError::Method(c) => method_message(*c),
            DesktopError::Export(c) => crate::locker_export::message(*c),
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
            SelfCode::ImportUnsupported => DesktopError::Import("import.kdbx_unsupported"),
            SelfCode::ImportKeyRejected => DesktopError::Import("import.kdbx_key_rejected"),
            SelfCode::ImportMalformed => DesktopError::Import("import.kdbx_malformed"),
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

/// Message for a refusal of a server mode request (`docs/api-locale.md` § 15.5).
#[must_use]
pub fn server_message(code: ServerCode) -> String {
    match code {
        ServerCode::General(ErrorCode::InvalidInput) => i18n::t("server.invalid_input"),
        ServerCode::General(ErrorCode::NotFound) => i18n::t("server.not_found"),
        ServerCode::General(c) => refusal_message(&ErrorReply::new(c)),
        ServerCode::NotJoined => i18n::t("server.not_joined"),
        ServerCode::AlreadyJoined => i18n::t("server.already_joined"),
        ServerCode::ServerUnverified => i18n::t("server.unverified"),
        ServerCode::FingerprintMismatch => i18n::t("server.fingerprint_mismatch"),
        ServerCode::ServerUnreachable => i18n::t("server.unreachable"),
        // Code 3 says neither « revoked » nor « unknown » (`sync-protocol.md` § 11.7): both
        // causes are named.
        ServerCode::ServerRefused(3) => i18n::t("server.refused_device"),
        ServerCode::DeviceRevoked => i18n::t("server.device_revoked"),
        ServerCode::ServerRefused(4) => i18n::t("server.access_lost"),
        ServerCode::ServerRefused(8) => i18n::t("server.quota"),
        ServerCode::ServerRefused(10) => i18n::t("server.unavailable"),
        ServerCode::ServerRefused(c) => i18n::fmt("server.refused_code", &[("code", &c)]),
        ServerCode::Forbidden => i18n::t("server.forbidden"),
        ServerCode::UnknownMember => i18n::t("server.unknown_member"),
        ServerCode::KeyLogRejected => i18n::t("server.keylog_rejected"),
        ServerCode::AlreadyRevoked => i18n::t("server.already_revoked"),
        ServerCode::ApprovalInvalid => i18n::t("server.approval_invalid"),
        ServerCode::QuorumNotMet(counted, required) => i18n::fmt(
            "server.quorum_not_met",
            &[("counted", &counted), ("required", &required)],
        ),
        ServerCode::LockerFrozen => i18n::t("server.locker_frozen"),
        ServerCode::InvitationInvalid => i18n::t("server.invitation_invalid"),
    }
}

/// Message for a refusal of a hardware unlock method request
/// (`docs/api-locale.md` § 21).
#[must_use]
pub fn method_message(code: MethodCode) -> String {
    match code {
        MethodCode::General(ErrorCode::UnlockFailed) => i18n::t("method.unlock_failed"),
        MethodCode::General(ErrorCode::InvalidInput) => i18n::t("method.invalid_input"),
        MethodCode::General(ErrorCode::NotFound) => i18n::t("method.not_found"),
        MethodCode::General(ErrorCode::Unsupported) => i18n::t("method.only_last"),
        MethodCode::General(ErrorCode::Busy) => i18n::t("method.busy"),
        MethodCode::General(c) => refusal_message(&ErrorReply::new(c)),
        MethodCode::Unavailable => i18n::t("method.unavailable"),
        MethodCode::Cancelled => i18n::t("error.cancelled"),
        MethodCode::Invalidated => i18n::t("method.invalidated"),
        MethodCode::PinRequired => i18n::t("method.pin_required"),
        MethodCode::PinBlocked => i18n::t("method.pin_blocked"),
        MethodCode::RecoveryRequired => i18n::t("method.recovery_required"),
        MethodCode::ClassicalFactorNotAccepted => i18n::t("method.classical_not_accepted"),
    }
}

/// Message for a refusal of the core (`docs/api-locale.md` § 7).
#[must_use]
pub fn refusal_message(e: &ErrorReply) -> String {
    match e.code {
        ErrorCode::Malformed => i18n::t("core.malformed"),
        ErrorCode::UnsupportedVersion | ErrorCode::UnknownOperation => {
            i18n::t("core.unsupported_version")
        }
        ErrorCode::Unauthorized => i18n::t("core.unauthorized"),
        ErrorCode::NoVault => i18n::t("core.no_vault"),
        ErrorCode::VaultExists => i18n::t("core.vault_exists"),
        ErrorCode::Locked => i18n::t("core.locked"),
        ErrorCode::AlreadyUnlocked => i18n::t("core.already_unlocked"),
        ErrorCode::UnlockFailed => i18n::t("core.unlock_failed"),
        ErrorCode::Throttled => i18n::fmt(
            "core.throttled",
            &[("seconds", &e.retry_after_s.unwrap_or(1))],
        ),
        ErrorCode::NotFound => i18n::t("core.not_found"),
        ErrorCode::Ambiguous => i18n::t("core.ambiguous"),
        ErrorCode::InvalidInput => i18n::t("core.invalid_input"),
        ErrorCode::Unsupported => i18n::t("core.unsupported"),
        ErrorCode::Busy => i18n::t("core.busy"),
        ErrorCode::Corrupt => i18n::t("core.corrupt"),
        ErrorCode::Internal => i18n::t("core.internal"),
        ErrorCode::PolicyEnforced => i18n::t("core.policy_enforced"),
        ErrorCode::AccountExpired => i18n::t("core.account_expired"),
        ErrorCode::PolicyUnreadable => i18n::t("core.policy_unreadable"),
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

    #[test]
    fn every_refusal_has_a_french_message() {
        for n in 1..=17 {
            let code = ErrorCode::from_u64(n).unwrap();
            let m = refusal_message(&ErrorReply::new(code));
            assert!(!m.is_empty());
            assert!(m.ends_with('.'), "{m}");
        }
    }
}
