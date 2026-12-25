//! What a client tells its user when the core refuses, or cannot be reached: one reference
//! text per refusal, in the five languages (ADR 0096), shared by the command line, the desktop
//! application and the Android and iOS applications.
//!
//! The texts are whole sentences that name neither a kind of client nor a kind of device. A
//! client adds what is its own (a command to type, a button), never another wording of the
//! refusal. The language is the one of the process (`hirzla_i18n::current`). As every error
//! message, none carries a secret, a path or a cryptographic cause.

use hirzla_vault::export::{MIN_PASSWORD_CHARS, MIN_PASSWORD_DISTINCT};

use crate::auth::ServerRefusal;
use crate::client::ClientError;
use crate::i18n::{tr, trf, CATALOG};
use crate::locker_export::proto::ExportCode;
use crate::methods::proto::MethodCode;
use crate::proto::{ErrorCode, ErrorReply, MIN_MASTER_CHARS};
use crate::registry::RegistryError;
use crate::selfmode::proto::SelfCode;
use crate::server_mode::proto::ServerCode;

/// A general refusal (`docs/api-locale.md` § 7).
#[must_use]
pub fn refusal(e: &ErrorReply) -> String {
    match e.code {
        ErrorCode::Malformed => tr("refusal.malformed"),
        ErrorCode::UnsupportedVersion | ErrorCode::UnknownOperation => {
            tr("refusal.unsupported_version")
        }
        ErrorCode::Unauthorized => tr("refusal.unauthorized"),
        ErrorCode::NoVault => tr("refusal.no_vault"),
        ErrorCode::VaultExists => tr("refusal.vault_exists"),
        ErrorCode::Locked => tr("refusal.locked"),
        ErrorCode::AlreadyUnlocked => tr("refusal.already_unlocked"),
        ErrorCode::UnlockFailed => tr("refusal.unlock_failed"),
        ErrorCode::Throttled => trf(
            "refusal.throttled",
            &[("seconds", &e.retry_after_s.unwrap_or(1))],
        ),
        ErrorCode::NotFound => tr("refusal.not_found"),
        ErrorCode::Ambiguous => tr("refusal.ambiguous"),
        ErrorCode::InvalidInput => tr("refusal.invalid_input"),
        ErrorCode::Unsupported => tr("refusal.unsupported"),
        ErrorCode::Busy => tr("refusal.busy"),
        ErrorCode::Corrupt => tr("refusal.corrupt"),
        ErrorCode::Internal => tr("refusal.internal"),
        ErrorCode::PasswordTooShort => {
            trf("refusal.password_too_short", &[("min", &MIN_MASTER_CHARS)])
        }
        ErrorCode::PolicyEnforced => tr("refusal.policy_enforced"),
        ErrorCode::AccountExpired => match e.detail {
            Some(t) => trf("refusal.account_expired_on", &[("date", &date(t))]),
            None => tr("refusal.account_expired"),
        },
        ErrorCode::PolicyUnreadable => tr("refusal.policy_unreadable"),
    }
}

fn general(code: ErrorCode, retry_after_s: Option<u64>) -> String {
    refusal(&ErrorReply {
        retry_after_s,
        detail: retry_after_s,
        ..ErrorReply::new(code)
    })
}

/// A client error: a core that cannot be reached or trusted, or its refusal.
#[must_use]
pub fn client(e: &ClientError) -> String {
    match e {
        ClientError::NotRunning => not_running(),
        ClientError::UntrustedCore(ServerRefusal::SignatureNotAccepted) => {
            tr("client.signature_not_accepted")
        }
        ClientError::UnsafeEndpoint | ClientError::UntrustedCore(_) => untrusted_core(),
        ClientError::Refused(r) => refusal(r),
        ClientError::Protocol => protocol(),
        ClientError::Io(_) => connection_failed(),
    }
}

/// No core answers.
#[must_use]
pub fn not_running() -> String {
    tr("client.not_running")
}

/// The process listening is not the expected core, or its endpoint is not private.
#[must_use]
pub fn untrusted_core() -> String {
    tr("client.untrusted_core")
}

/// The connection to the core failed.
#[must_use]
pub fn connection_failed() -> String {
    tr("client.io")
}

/// The core answered outside the protocol.
#[must_use]
pub fn protocol() -> String {
    tr("client.protocol")
}

/// The file, or the core answering, is not the registered vault (§ 25.4).
#[must_use]
pub fn wrong_vault() -> String {
    tr("client.wrong_vault")
}

/// A refusal of the vault registry (§ 25.1).
#[must_use]
pub fn registry(e: RegistryError) -> String {
    match e {
        RegistryError::Malformed => tr("registry.malformed"),
        RegistryError::SymlinkInPath => tr("registry.symlink"),
        RegistryError::NotPrivate => tr("registry.not_private"),
        RegistryError::TooManyVaults => tr("registry.too_many"),
        RegistryError::InvalidAlias => tr("registry.invalid_alias"),
        RegistryError::InvalidPath => tr("registry.invalid_path"),
        RegistryError::DuplicateAlias => tr("registry.duplicate_alias"),
        RegistryError::DuplicateVault => tr("registry.duplicate_vault"),
        RegistryError::UnknownAlias => tr("registry.unknown_alias"),
        RegistryError::NoVault => tr("registry.no_vault"),
        RegistryError::NotAVault => tr("registry.not_a_vault"),
        RegistryError::VaultMismatch => wrong_vault(),
        RegistryError::Io => tr("registry.io"),
    }
}

/// A refusal of the server mode (§ 15.5).
#[must_use]
pub fn server(code: ServerCode) -> String {
    match code {
        ServerCode::General(ErrorCode::InvalidInput) => tr("server.invalid_input"),
        ServerCode::General(ErrorCode::NotFound) => tr("server.not_found"),
        ServerCode::General(c) => general(c, None),
        ServerCode::NotJoined => tr("server.not_joined"),
        ServerCode::AlreadyJoined => tr("server.already_joined"),
        ServerCode::ServerUnverified => tr("server.unverified"),
        ServerCode::FingerprintMismatch => tr("server.fingerprint_mismatch"),
        ServerCode::ServerUnreachable => tr("server.unreachable"),
        // Code 3 says neither « revoked » nor « unknown » (`sync-protocol.md` § 11.7): both
        // causes are named.
        ServerCode::ServerRefused(3) => tr("server.refused_device"),
        ServerCode::ServerRefused(4) => tr("server.access_lost"),
        ServerCode::ServerRefused(8) => tr("server.quota"),
        ServerCode::ServerRefused(10) => tr("server.unavailable"),
        ServerCode::ServerRefused(c) => trf("server.refused_code", &[("code", &c)]),
        ServerCode::DeviceRevoked => tr("server.device_revoked"),
        ServerCode::ReadersChanged => tr("transfer.readers_changed"),
        ServerCode::Forbidden => tr("server.forbidden"),
        ServerCode::UnknownMember => tr("server.unknown_member"),
        ServerCode::KeyLogRejected => tr("server.keylog_rejected"),
        ServerCode::AlreadyRevoked => tr("server.already_revoked"),
        ServerCode::ApprovalInvalid => tr("server.approval_invalid"),
        ServerCode::QuorumNotMet(counted, required) => {
            CATALOG.plural("server.quorum_not_met", counted, &[("required", &required)])
        }
        ServerCode::LockerFrozen => tr("server.locker_frozen"),
        ServerCode::InvitationInvalid => tr("server.invitation_invalid"),
    }
}

/// A refusal of a move to another locker (`docs/api-locale.md` § 30), of the whole request or
/// of one secret. `None`: the original was kept because it changed meanwhile.
#[must_use]
pub fn transfer(code: Option<ServerCode>) -> String {
    match code {
        None => tr("transfer.changed"),
        Some(ServerCode::Forbidden) => tr("transfer.forbidden"),
        Some(ServerCode::General(ErrorCode::PolicyEnforced)) => tr("transfer.policy_enforced"),
        Some(ServerCode::General(ErrorCode::Unsupported)) => tr("transfer.unsupported"),
        Some(ServerCode::General(ErrorCode::InvalidInput)) => tr("transfer.invalid_input"),
        Some(ServerCode::General(ErrorCode::NotFound)) => tr("transfer.not_found"),
        Some(other) => server(other),
    }
}

/// A refusal of the enrolment of this device by the server (§ 15.11, operations 190 to 192),
/// where some codes of the server mode have a meaning of their own.
#[must_use]
pub fn enrolment(code: ServerCode) -> String {
    match code {
        ServerCode::FingerprintMismatch => tr("enrolment.fingerprint"),
        ServerCode::ApprovalInvalid => tr("enrolment.invalid"),
        ServerCode::General(ErrorCode::NotFound) => tr("enrolment.none"),
        // An unknown or revoked device, a full or unavailable server: the usual texts.
        ServerCode::ServerRefused(3 | 8 | 10) => server(code),
        // A server older than the enrolment refuses its messages.
        ServerCode::ServerRefused(_) => tr("enrolment.refused"),
        other => server(other),
    }
}

/// A refusal of a hardware unlock method request (§ 21.4), with the delay of `Throttled`.
#[must_use]
pub fn method(code: MethodCode, retry_after_s: Option<u64>) -> String {
    match code {
        MethodCode::General(ErrorCode::UnlockFailed) => tr("method.unlock_failed"),
        MethodCode::General(ErrorCode::InvalidInput) => tr("method.invalid_input"),
        MethodCode::General(ErrorCode::NotFound) => tr("method.not_found"),
        MethodCode::General(ErrorCode::Unsupported) => tr("method.only_last"),
        MethodCode::General(ErrorCode::Busy) => tr("method.busy"),
        MethodCode::General(c) => general(c, retry_after_s),
        MethodCode::Unavailable => tr("method.unavailable"),
        MethodCode::Cancelled => tr("method.cancelled"),
        MethodCode::Invalidated => tr("method.invalidated"),
        MethodCode::PinRequired => tr("method.pin_required"),
        MethodCode::PinBlocked => tr("method.pin_blocked"),
        MethodCode::RecoveryRequired => tr("method.recovery_required"),
        MethodCode::ClassicalFactorNotAccepted => tr("method.classical_not_accepted"),
    }
}

/// A refusal of a Self-mode request (§ 16.4), with the delay of `Throttled`.
#[must_use]
pub fn self_mode(code: SelfCode, retry_after_s: Option<u64>) -> String {
    match code {
        SelfCode::General(c) => general(c, retry_after_s),
        SelfCode::ImportUnsupported => tr("import.kdbx_unsupported"),
        SelfCode::ImportKeyRejected => tr("import.kdbx_key_rejected"),
        SelfCode::ImportMalformed => tr("import.kdbx_malformed"),
    }
}

/// A refusal of a locker export or import (§ 19.3).
#[must_use]
pub fn export(code: ExportCode) -> String {
    match code {
        ExportCode::PasswordWeak => trf(
            "export.password_weak",
            &[
                ("chars", &MIN_PASSWORD_CHARS),
                ("distinct", &MIN_PASSWORD_DISTINCT),
            ],
        ),
        ExportCode::KeyRejected => tr("export.key_rejected"),
        ExportCode::Malformed => tr("export.malformed"),
        ExportCode::TooLarge => tr("export.too_large"),
        ExportCode::FileExists => tr("export.file_exists"),
        ExportCode::Unsupported => tr("export.unsupported"),
        ExportCode::General(ErrorCode::NotFound) => tr("export.not_found"),
        ExportCode::General(ErrorCode::InvalidInput) => tr("export.invalid_input"),
        ExportCode::General(c) => general(c, None),
    }
}

/// A refusal of a TOTP request (§ 22.4).
#[must_use]
pub fn totp(code: ErrorCode) -> String {
    match code {
        ErrorCode::InvalidInput => tr("totp.invalid"),
        ErrorCode::NotFound => tr("totp.not_found"),
        ErrorCode::Internal => tr("totp.clock"),
        ErrorCode::UnsupportedVersion | ErrorCode::UnknownOperation => tr("totp.old_core"),
        c => general(c, None),
    }
}

/// A date of the vault or of the server, milliseconds since 1970, as `YYYY-MM-DD hh:mm UTC`.
#[must_use]
pub fn date(wall_ms: u64) -> String {
    // Days since 1970-01-01 to a civil date (proleptic Gregorian), UTC.
    let secs = wall_ms / 1000;
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let (h, m) = ((secs % 86_400) / 3600, (secs % 3600) / 60);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(mo <= 2);
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{m:02} UTC")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shared text is a sentence of its own, and its key was found.
    fn sentence(text: &str) {
        assert!(text.ends_with('.'), "{text}");
        assert!(text.contains(' '), "{text}");
        assert!(
            text.chars().next().is_some_and(char::is_uppercase),
            "{text}"
        );
    }

    #[test]
    fn dates_are_civil_utc() {
        assert_eq!(date(0), "1970-01-01 00:00 UTC");
        assert_eq!(date(951_782_400_000), "2000-02-29 00:00 UTC");
        assert_eq!(date(1_763_208_000_000 + 3_660_000), "2025-11-15 13:01 UTC");
    }

    #[test]
    fn every_general_code_is_a_sentence_in_every_family() {
        for code in ErrorCode::ALL {
            sentence(&refusal(&ErrorReply::new(code)));
            sentence(&server(ServerCode::General(code)));
            sentence(&enrolment(ServerCode::General(code)));
            sentence(&transfer(Some(ServerCode::General(code))));
            sentence(&method(MethodCode::General(code), None));
            sentence(&self_mode(SelfCode::General(code), None));
            sentence(&export(ExportCode::General(code)));
            sentence(&totp(code));
        }
    }

    #[test]
    fn every_family_code_is_a_sentence() {
        for code in [
            ServerCode::NotJoined,
            ServerCode::AlreadyJoined,
            ServerCode::ServerUnverified,
            ServerCode::FingerprintMismatch,
            ServerCode::ServerUnreachable,
            ServerCode::ServerRefused(3),
            ServerCode::ServerRefused(4),
            ServerCode::ServerRefused(7),
            ServerCode::ServerRefused(8),
            ServerCode::ServerRefused(10),
            ServerCode::DeviceRevoked,
            ServerCode::ReadersChanged,
            ServerCode::Forbidden,
            ServerCode::UnknownMember,
            ServerCode::KeyLogRejected,
            ServerCode::AlreadyRevoked,
            ServerCode::ApprovalInvalid,
            ServerCode::QuorumNotMet(1, 2),
            ServerCode::LockerFrozen,
            ServerCode::InvitationInvalid,
        ] {
            sentence(&server(code));
            sentence(&enrolment(code));
            sentence(&transfer(Some(code)));
        }
        sentence(&transfer(None));
        for code in [
            MethodCode::Unavailable,
            MethodCode::Cancelled,
            MethodCode::Invalidated,
            MethodCode::PinRequired,
            MethodCode::PinBlocked,
            MethodCode::RecoveryRequired,
            MethodCode::ClassicalFactorNotAccepted,
        ] {
            sentence(&method(code, None));
        }
        for code in [
            SelfCode::ImportUnsupported,
            SelfCode::ImportKeyRejected,
            SelfCode::ImportMalformed,
        ] {
            sentence(&self_mode(code, None));
        }
        for code in [
            ExportCode::PasswordWeak,
            ExportCode::KeyRejected,
            ExportCode::Malformed,
            ExportCode::TooLarge,
            ExportCode::FileExists,
            ExportCode::Unsupported,
        ] {
            sentence(&export(code));
        }
    }

    #[test]
    fn details_are_shown() {
        assert!(self_mode(SelfCode::General(ErrorCode::Throttled), Some(4)).contains("4 s"));
        assert!(method(MethodCode::General(ErrorCode::Throttled), Some(6)).contains("6 s"));
        let expired = ErrorReply::with_detail(ErrorCode::AccountExpired, 951_782_400_000);
        assert!(refusal(&expired).contains("2000-02-29"));
        assert!(refusal(&ErrorReply::new(ErrorCode::PasswordTooShort)).contains("12"));
        assert!(server(ServerCode::QuorumNotMet(1, 3)).contains("1 propriétaire sur 3"));
    }
}
