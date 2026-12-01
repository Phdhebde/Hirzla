//! Errors shown to the user, in French. They carry no secret and no detail useful to an
//! attacker (`CLAUDE.md`, conventions).

use hirzla_core::client::ClientError;
use hirzla_core::methods::proto::MethodCode;
use hirzla_core::proto::{ErrorCode, ErrorReply};
use hirzla_mobile_vaults::error::MobileError;
use serde::Serialize;

/// Why a command of the interface failed.
#[derive(Debug)]
pub enum IosError {
    /// A refusal of the vaults layer shared with Android (registry, enrolment, server).
    Mobile(MobileError),
    /// The core does not answer.
    CoreNotRunning,
    /// The core could not start; its message, in French, carries no secret.
    CoreFailed(String),
    /// The core refused the request.
    Refused(ErrorReply),
    /// A request of the unlock methods family was refused.
    Method(MethodCode),
    /// A TOTP request was refused.
    Totp(ErrorCode),
    /// The interface sent something malformed or out of bounds.
    Invalid(&'static str),
    /// The core answered something unexpected.
    Protocol,
}

impl From<MobileError> for IosError {
    fn from(e: MobileError) -> Self {
        match e {
            MobileError::Refused(r) => IosError::Refused(r),
            MobileError::Method(c) => IosError::Method(c),
            MobileError::Invalid(m) => IosError::Invalid(m),
            MobileError::Protocol => IosError::Protocol,
            MobileError::CoreNotRunning => IosError::CoreNotRunning,
            other => IosError::Mobile(other),
        }
    }
}

impl From<ClientError> for IosError {
    fn from(e: ClientError) -> Self {
        match e {
            ClientError::Refused(r) => IosError::Refused(r),
            ClientError::Protocol => IosError::Protocol,
            _ => IosError::CoreNotRunning,
        }
    }
}

/// The error as the interface receives it: a stable code and a French message.
#[derive(Serialize)]
pub struct Wire {
    code: &'static str,
    message: String,
    retry_after_s: Option<u64>,
}

impl IosError {
    /// The stable code and the French message.
    #[must_use]
    pub fn wire(&self) -> Wire {
        let (code, message, retry_after_s) = match self {
            IosError::Mobile(e) => {
                // The French message of the shared layer, as Android shows it.
                let v = serde_json::to_value(e).unwrap_or_default();
                return Wire {
                    code: mobile_code(e),
                    message: v["message"]
                        .as_str()
                        .unwrap_or("Le noyau a refusé la demande.")
                        .to_owned(),
                    retry_after_s: v["retry_after_s"].as_u64(),
                };
            }
            IosError::CoreNotRunning => (
                "core",
                "Le noyau Hirzla ne répond pas. Fermez l'application puis rouvrez-la.".into(),
                None,
            ),
            IosError::CoreFailed(m) => ("core", format!("Le noyau n'a pas démarré : {m}"), None),
            IosError::Refused(r) => (r.code.name(), refusal_message(r), r.retry_after_s),
            IosError::Method(c) => ("method", method_message(*c), None),
            IosError::Totp(c) => (c.name(), totp_message(*c), None),
            IosError::Invalid(m) => ("invalid", (*m).into(), None),
            IosError::Protocol => ("protocol", "Réponse du noyau non conforme.".into(), None),
        };
        Wire {
            code,
            message,
            retry_after_s,
        }
    }
}

/// The stable code of a refusal of the shared layer.
fn mobile_code(e: &MobileError) -> &'static str {
    match e {
        MobileError::Server(c) => c.name(),
        MobileError::Registry => "registry",
        MobileError::VaultMissing => "vault_missing",
        MobileError::WrongVault => "wrong_vault",
        MobileError::UnknownVault => "unknown_vault",
        MobileError::NoFingerprint => "fingerprint",
        _ => "native",
    }
}

fn refusal_message(r: &ErrorReply) -> String {
    match r.code {
        ErrorCode::NoVault => "Aucun coffre. Créez-le pour commencer.".into(),
        ErrorCode::VaultExists => "Un coffre existe déjà.".into(),
        ErrorCode::Locked => "Le coffre est verrouillé.".into(),
        ErrorCode::AlreadyUnlocked => "Le coffre est déjà ouvert.".into(),
        ErrorCode::UnlockFailed => "Mot de passe maître incorrect.".into(),
        ErrorCode::Throttled => format!(
            "Trop d'essais. Réessayez dans {} s.",
            r.retry_after_s.unwrap_or(1)
        ),
        ErrorCode::NotFound => "Secret ou champ introuvable.".into(),
        ErrorCode::InvalidInput => "Valeur refusée par le noyau.".into(),
        ErrorCode::Busy => "Le noyau est occupé. Réessayez.".into(),
        ErrorCode::Corrupt => "Le coffre est corrompu ou a été modifié.".into(),
        ErrorCode::Unauthorized => "Le noyau a refusé cette application.".into(),
        _ => "Le noyau a refusé la demande.".into(),
    }
}

fn totp_message(code: ErrorCode) -> String {
    match code {
        ErrorCode::NotFound => "Ce secret n'a pas de code TOTP.".into(),
        ErrorCode::InvalidInput => {
            "Code TOTP refusé : collez l'adresse otpauth:// ou la clé en base32.".into()
        }
        c => refusal_message(&ErrorReply::new(c)),
    }
}

/// French message for a refusal of an unlock method request (`docs/api-locale.md` § 21).
fn method_message(code: MethodCode) -> String {
    match code {
        MethodCode::General(ErrorCode::UnlockFailed) => {
            "Refusé : mot de passe maître incorrect ou réponse refusée par le système.".into()
        }
        MethodCode::General(ErrorCode::InvalidInput) => {
            "Le coffre compte déjà huit méthodes de déverrouillage.".into()
        }
        MethodCode::General(c) => refusal_message(&ErrorReply::new(c)),
        MethodCode::Unavailable => "Face ID ou Touch ID n'est pas disponible : aucun code ou \
            aucune biométrie n'est configuré sur cet appareil."
            .into(),
        MethodCode::Cancelled => "Face ID ou Touch ID annulé.".into(),
        MethodCode::Invalidated => "La biométrie de l'appareil a changé : l'accès a été \
            invalidé. Ouvrez le coffre avec le mot de passe maître et activez de nouveau Face ID \
            ou Touch ID."
            .into(),
        _ => "Méthode de déverrouillage refusée.".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_has_a_french_message_and_a_code() {
        for e in [
            IosError::CoreNotRunning,
            IosError::CoreFailed("x".into()),
            IosError::Refused(ErrorReply::new(ErrorCode::UnlockFailed)),
            IosError::Method(MethodCode::Invalidated),
            IosError::Totp(ErrorCode::NotFound),
            IosError::Invalid("Valeur trop longue."),
            IosError::Protocol,
        ] {
            let w = e.wire();
            assert!(!w.code.is_empty());
            assert!(!w.message.is_empty());
        }
        assert_eq!(
            IosError::Refused(ErrorReply::new(ErrorCode::UnlockFailed))
                .wire()
                .code,
            ErrorCode::UnlockFailed.name()
        );
    }
}
