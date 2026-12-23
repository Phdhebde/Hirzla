//! Errors shown to the user, in the language of the process (French, as the Swift interface).
//! They carry no secret and no detail useful to an attacker (`CLAUDE.md`, conventions). Their
//! texts are the ones every client shares (`hirzla_core::messages`), then those of the mobile
//! applications.

use hirzla_core::client::ClientError;
use hirzla_core::messages;
use hirzla_core::proto::ErrorCode;
use hirzla_mobile_vaults::error::MobileError;
use hirzla_mobile_vaults::i18n;
use serde::Serialize;

/// Why a command of the interface failed.
#[derive(Debug)]
pub enum IosError {
    /// A refusal, or an error, of the layer shared with Android.
    Mobile(MobileError),
    /// The core could not start: the application's directory cannot be used.
    CoreDirectory,
    /// A TOTP request was refused.
    Totp(ErrorCode),
}

impl From<MobileError> for IosError {
    fn from(e: MobileError) -> Self {
        IosError::Mobile(e)
    }
}

impl From<ClientError> for IosError {
    fn from(e: ClientError) -> Self {
        IosError::Mobile(e.into())
    }
}

/// The error as the interface receives it: a stable code and a message.
#[derive(Serialize)]
pub struct Wire {
    code: &'static str,
    message: String,
    retry_after_s: Option<u64>,
}

impl IosError {
    /// The stable code and the message.
    #[must_use]
    pub fn wire(&self) -> Wire {
        let (code, message, retry_after_s) = match self {
            IosError::Mobile(e) => (e.code(), e.message(), e.retry_after_s()),
            IosError::CoreDirectory => ("core", i18n::t("error.core_directory"), None),
            IosError::Totp(c) => (c.name(), messages::totp(*c), None),
        };
        Wire {
            code,
            message,
            retry_after_s,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_has_a_message_and_a_code() {
        for (e, code) in [
            (IosError::Mobile(MobileError::CoreNotRunning), "core"),
            (IosError::CoreDirectory, "core"),
            (IosError::Totp(ErrorCode::NotFound), "not_found"),
            (
                IosError::Mobile(MobileError::Invalid("invalid.too_long")),
                "invalid",
            ),
        ] {
            let w = e.wire();
            assert_eq!(w.code, code);
            assert!(w.message.ends_with('.'), "{}", w.message);
        }
    }
}
