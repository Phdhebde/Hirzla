//! The organisation policy as the clients show it (ADR 0086, `docs/api-locale.md` § 27.5).
//!
//! - [`text`]: a rule, an account kind, an unlock method, an alert, in plain words;
//! - [`form`]: the form that proposes a policy, and the rules read back from it;
//! - [`screen`]: the « Organisation » screen: what is read from the core, and what is sent.
//!
//! The policy is applied by the core of each device. A modified client can ignore it: this is
//! a limit of the model (ADR 0086), which the screens say.

pub mod form;
pub mod screen;
pub mod text;

use hirzla_core::org::proto::{OrgReply, OrgRequest};
use hirzla_core::proto::ErrorCode;
use hirzla_core::server_mode::proto::{ServerCode, ServerReply, ServerRequest};

use crate::i18n::tr;

/// The connection to the core of the caller, and its way of telling a refusal.
pub trait Caller {
    /// The error of the application.
    type Error: From<Refusal>;

    /// Sends a request of the organisation policy (§ 27.2). The refusal of the core comes back
    /// as is: this crate says what it means here.
    ///
    /// # Errors
    /// The connection failed.
    fn org(&mut self, request: &OrgRequest) -> Result<Result<OrgReply, ServerCode>, Self::Error>;

    /// Sends a request of the server mode (§ 15).
    ///
    /// # Errors
    /// The connection failed, or the core refused.
    fn server(&mut self, request: &ServerRequest) -> Result<ServerReply, Self::Error>;

    /// A refusal that has no meaning of its own here.
    fn refused(code: ServerCode) -> Self::Error;

    /// The core answered outside the protocol.
    fn protocol() -> Self::Error;
}

/// A refusal of the organisation screens, with its own words: a stable code and a sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The current member is not an owner of the policy locker.
    OwnersOnly,
    /// A policy locker is already pinned on this vault.
    AlreadyPinned,
    /// No policy locker is pinned yet.
    NonePinned,
    /// The fingerprint typed is not the one of the pinned policy locker.
    FingerprintMismatch,
    /// A deadline on an internal account, or a kind that does not exist.
    AccountValue,
    /// The vault is in Self mode.
    NoServer,
    /// A value of the form is not one it offers.
    PolicyValue,
    /// The address of the update source is not valid (ADR 0094).
    UpdateUrl,
    /// The text to search is too short or too long.
    Search,
}

impl Refusal {
    /// Every refusal.
    pub const ALL: [Refusal; 9] = [
        Refusal::OwnersOnly,
        Refusal::AlreadyPinned,
        Refusal::NonePinned,
        Refusal::FingerprintMismatch,
        Refusal::AccountValue,
        Refusal::NoServer,
        Refusal::PolicyValue,
        Refusal::UpdateUrl,
        Refusal::Search,
    ];

    /// Stable code, for the logic of an interface.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Refusal::OwnersOnly => "org_owners_only",
            Refusal::AlreadyPinned => "org_already_pinned",
            Refusal::NonePinned => "org_none_pinned",
            Refusal::FingerprintMismatch => "org_fingerprint_mismatch",
            Refusal::AccountValue => "org_account_value",
            Refusal::NoServer => "org_no_server",
            Refusal::PolicyValue => "org_policy_value",
            Refusal::UpdateUrl => "org_update_url",
            Refusal::Search => "org_search",
        }
    }

    /// The sentence shown.
    #[must_use]
    pub fn message(self) -> String {
        tr(match self {
            Refusal::OwnersOnly => "refusal.owners_only",
            Refusal::AlreadyPinned => "refusal.already_pinned",
            Refusal::NonePinned => "refusal.none_pinned",
            Refusal::FingerprintMismatch => "refusal.fingerprint_mismatch",
            Refusal::AccountValue => "refusal.account_value",
            Refusal::NoServer => "refusal.no_server",
            Refusal::PolicyValue => "refusal.policy_value",
            Refusal::UpdateUrl => "refusal.update_url",
            Refusal::Search => "refusal.search",
        })
    }

    /// What `code` means as an answer to `request`, when it means something of its own.
    #[must_use]
    pub fn of(request: &OrgRequest, code: ServerCode) -> Option<Refusal> {
        let ServerCode::General(code) = code else {
            return None;
        };
        Some(match (request, code) {
            (_, ErrorCode::Unsupported) => Refusal::NoServer,
            (OrgRequest::PolicyLockerCreate, ErrorCode::Unauthorized) => Refusal::AlreadyPinned,
            (_, ErrorCode::Unauthorized) => Refusal::OwnersOnly,
            (OrgRequest::PolicyLockerConfirm { .. }, ErrorCode::InvalidInput) => {
                Refusal::FingerprintMismatch
            }
            (OrgRequest::PolicyLockerConfirm { .. }, ErrorCode::NotFound) => Refusal::NonePinned,
            (OrgRequest::AccountKindSet { .. }, ErrorCode::InvalidInput) => Refusal::AccountValue,
            (OrgRequest::OrgPolicyPropose { .. }, ErrorCode::InvalidInput) => Refusal::PolicyValue,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests;
