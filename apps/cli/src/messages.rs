//! What the command line says of a refusal: the text shared by every client
//! (`hirzla_core::messages`), then the command or the option that helps, when there is one.

use hirzla_core::client::router::RouteError;
use hirzla_core::client::ClientError;
use hirzla_core::locker_export::proto::ExportCode;
use hirzla_core::messages as shared;
use hirzla_core::methods::proto::MethodCode;
use hirzla_core::proto::{ErrorCode, ErrorReply};
use hirzla_core::registry::RegistryError;
use hirzla_core::selfmode::proto::SelfCode;
use hirzla_core::server_mode::proto::ServerCode;

use crate::methods::{ACCEPT_CLASSICAL_FLAG, WITHOUT_RECOVERY_FLAG};

fn with_command(msg: String, command: &str) -> String {
    tr!("hint.command", msg = msg, hint = command)
}

fn with_option(msg: String, option: &str) -> String {
    tr!("hint.option", msg = msg, hint = option)
}

/// Adds the hint of a general refusal to its text.
fn general(code: ErrorCode, msg: String) -> String {
    match code {
        ErrorCode::Locked => with_command(msg, "hirzla unlock"),
        ErrorCode::NoVault => with_command(msg, "hirzla init"),
        ErrorCode::Ambiguous => with_option(msg, "--id"),
        ErrorCode::PolicyEnforced => with_command(msg, "hirzla organisation politique"),
        _ => msg,
    }
}

pub(crate) fn refusal(e: &ErrorReply) -> String {
    general(e.code, shared::refusal(e))
}

/// A date of the vault or of the server.
pub(crate) fn date(wall_ms: u64) -> String {
    shared::date(wall_ms)
}

/// A general refusal without details.
pub(crate) fn refused(code: ErrorCode) -> String {
    refusal(&ErrorReply::new(code))
}

pub(crate) fn client(e: &ClientError) -> String {
    match e {
        ClientError::NotRunning => with_command(shared::client(e), "hirzla unlock"),
        ClientError::Refused(r) => refusal(r),
        _ => shared::client(e),
    }
}

/// The core answered something unexpected.
pub(crate) fn protocol() -> String {
    shared::protocol()
}

pub(crate) fn registry(e: RegistryError) -> String {
    match e {
        RegistryError::UnknownAlias => with_command(shared::registry(e), "hirzla coffres"),
        _ => shared::registry(e),
    }
}

pub(crate) fn route(e: &RouteError) -> String {
    match e {
        RouteError::Registry(e) => registry(*e),
        RouteError::UnknownAlias => registry(RegistryError::UnknownAlias),
        RouteError::NoDefault => tr!("route.no_default"),
        RouteError::NoEndpoint => tr!("route.no_endpoint"),
        RouteError::WrongVault => shared::wrong_vault(),
        RouteError::CoreNotStarted => tr!("route.core_not_started"),
        RouteError::Client(e) => client(e),
    }
}

fn server_hint(code: ServerCode, msg: String) -> String {
    match code {
        ServerCode::General(c) => general(c, msg),
        ServerCode::NotJoined => with_command(msg, "hirzla serveur rejoindre"),
        ServerCode::ServerUnverified => with_command(msg, "hirzla serveur confirmer EMPREINTE"),
        _ => msg,
    }
}

pub(crate) fn server(code: ServerCode) -> String {
    server_hint(code, shared::server(code))
}

/// A refusal of a move to another locker, or why the original stayed.
pub(crate) fn transfer(code: Option<ServerCode>) -> String {
    let msg = shared::transfer(code);
    match code {
        Some(code) => server_hint(code, msg),
        None => msg,
    }
}

pub(crate) fn enrolment(code: ServerCode) -> String {
    server_hint(code, shared::enrolment(code))
}

pub(crate) fn method(code: MethodCode, retry_after_s: Option<u64>) -> String {
    let msg = shared::method(code, retry_after_s);
    match code {
        MethodCode::General(c) => general(c, msg),
        MethodCode::RecoveryRequired => with_option(
            with_command(msg, "hirzla recovery create"),
            WITHOUT_RECOVERY_FLAG,
        ),
        MethodCode::ClassicalFactorNotAccepted => with_option(msg, ACCEPT_CLASSICAL_FLAG),
        _ => msg,
    }
}

pub(crate) fn self_mode(code: SelfCode, retry_after_s: Option<u64>) -> String {
    let msg = shared::self_mode(code, retry_after_s);
    match code {
        SelfCode::General(c) => general(c, msg),
        _ => msg,
    }
}

pub(crate) fn export(code: ExportCode) -> String {
    let msg = shared::export(code);
    match code {
        ExportCode::General(c) => general(c, msg),
        _ => msg,
    }
}

pub(crate) fn totp(code: ErrorCode) -> String {
    general(code, shared::totp(code))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hint_follows_the_shared_text() {
        for (text, shared, hint) in [
            (
                refused(ErrorCode::Locked),
                shared::refusal(&ErrorReply::new(ErrorCode::Locked)),
                "hirzla unlock",
            ),
            (
                client(&ClientError::NotRunning),
                shared::not_running(),
                "hirzla unlock",
            ),
            (
                server(ServerCode::NotJoined),
                shared::server(ServerCode::NotJoined),
                "hirzla serveur rejoindre",
            ),
            (
                method(MethodCode::RecoveryRequired, None),
                shared::method(MethodCode::RecoveryRequired, None),
                WITHOUT_RECOVERY_FLAG,
            ),
        ] {
            assert!(text.starts_with(&shared), "{text}");
            assert!(text.contains(hint), "{text}");
        }
        assert_eq!(
            refused(ErrorCode::Corrupt),
            shared::refusal(&ErrorReply::new(ErrorCode::Corrupt))
        );
    }
}
