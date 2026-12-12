//! Hardware unlock methods (local API version 12, `docs/api-locale.md` § 21, ADR 0075):
//! Windows Hello, Touch ID and FIDO2 security keys, beside the master password that always
//! stays.

use hirzla_core::client::Client;
use hirzla_core::methods::proto::{
    is_classical_kind, MethodCode, MethodEntry, MethodReply, MethodRequest, MAX_PIN,
};
use hirzla_core::proto::{ErrorCode, ErrorReply, VaultState, MAX_PASSWORD};
use zeroize::Zeroizing;

use crate::{client_message, refusal_message, say, status, term, Session};

/// `methods …`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MethodsCommand {
    /// Lists the methods of the vault and what this device can add.
    List,
    /// Adds a method of kind 3, 4 or 5. Windows Hello and Touch ID need
    /// `--accepter-risque-classique` (ADR 0075 § 4).
    Add {
        /// Kind of method.
        kind: u8,
        /// The user accepted the residual post-quantum risk of a classical-only method.
        accept_classical_risk: bool,
    },
    /// Removes the method at a rank.
    Remove { rank: u8 },
    /// Binds the vault to this device (ADR 0087); `--sans-kit` accepts to lose the vault with
    /// the device when it has no recovery kit.
    Bind { without_recovery: bool },
    /// Unbinds the vault from this device.
    Unbind,
}

/// The option that accepts to lose the vault with the device (ADR 0087 § 6).
pub const WITHOUT_RECOVERY_FLAG: &str = "--sans-kit";

/// The kind of method named on the command line.
pub fn kind_from_name(name: &str) -> Option<u8> {
    match name {
        "touchid" => Some(3),
        "fido2" => Some(4),
        "hello" => Some(5),
        _ => None,
    }
}

pub(crate) fn kind_label(kind: u8) -> String {
    match kind {
        1 => tr!("method.master"),
        2 => "TPM".into(),
        3 => "Touch ID".into(),
        4 => tr!("method.fido2"),
        5 => "Windows Hello".into(),
        6 => tr!("method.recovery"),
        7 => tr!("method.android"),
        8 => tr!("method.bound"),
        _ => tr!("method.unknown"),
    }
}

/// The option that accepts the residual post-quantum risk of Windows Hello and Touch ID.
pub const ACCEPT_CLASSICAL_FLAG: &str = "--accepter-risque-classique";

/// Why Windows Hello and Touch ID are off unless the user accepts their risk (ADR 0075 § 4,
/// maintainer decision of 2026-11-18).
fn classical_warning(kind: u8) -> String {
    tr!(
        "method.classical_warning",
        method = kind_label(kind),
        kind = if kind == 3 { "touchid" } else { "hello" },
        flag = ACCEPT_CLASSICAL_FLAG,
    )
}

fn gesture_hint(kind: u8) -> String {
    match kind {
        3 => tr!("method.hint_touchid"),
        4 => tr!("method.hint_fido2"),
        5 => tr!("method.hint_hello"),
        _ => tr!("method.hint_other"),
    }
}

fn method_message(code: MethodCode, retry_after_s: Option<u64>) -> String {
    match code {
        MethodCode::General(ErrorCode::UnlockFailed) => tr!("method.unlock_failed"),
        MethodCode::General(ErrorCode::NotFound) => tr!("method.no_rank"),
        MethodCode::General(ErrorCode::InvalidInput) => tr!("method.invalid"),
        MethodCode::General(ErrorCode::Unsupported) => tr!("method.last_only"),
        MethodCode::General(ErrorCode::Busy) => tr!("method.busy"),
        MethodCode::General(code) => refusal_message(&ErrorReply {
            code,
            retry_after_s,
            versions: Vec::new(),
            detail: retry_after_s,
        }),
        MethodCode::Unavailable => tr!("method.unavailable"),
        MethodCode::Cancelled => tr!("method.cancelled"),
        MethodCode::Invalidated => tr!("method.invalidated"),
        MethodCode::PinRequired => tr!("method.pin_required"),
        MethodCode::PinBlocked => tr!("method.pin_blocked"),
        MethodCode::RecoveryRequired => {
            tr!("method.recovery_required", flag = WITHOUT_RECOVERY_FLAG)
        }
        MethodCode::ClassicalFactorNotAccepted => {
            tr!("method.classical_refused", flag = ACCEPT_CLASSICAL_FLAG)
        }
    }
}

/// Sends one request; an old core answers `UnsupportedVersion` or `UnknownOperation`.
fn call(
    client: &mut Client,
    request: &MethodRequest,
) -> Result<Result<MethodReply, (MethodCode, Option<u64>)>, String> {
    client.call_methods(request).map_err(|e| client_message(&e))
}

fn done(r: Result<MethodReply, (MethodCode, Option<u64>)>) -> Result<MethodReply, String> {
    r.map_err(|(c, w)| method_message(c, w))
}

fn unexpected() -> String {
    tr!("client.protocol")
}

fn list(client: &mut Client) -> Result<(Vec<MethodEntry>, Vec<u8>), String> {
    match done(call(client, &MethodRequest::UnlockMethods)?)? {
        MethodReply::Methods {
            methods,
            enrollable,
            ..
        } => Ok((methods, enrollable)),
        _ => Err(unexpected()),
    }
}

fn read_pin() -> Result<Zeroizing<String>, String> {
    term::read_secret(&tr!("prompt.pin"), false, MAX_PIN)
}

/// `methods`, `methods add KIND`, `methods remove RANG`.
pub fn run(session: &Session, command: &MethodsCommand) -> Result<(), String> {
    // Checked before anything else: no password asked, no core started.
    if let MethodsCommand::Add {
        kind,
        accept_classical_risk: false,
    } = command
    {
        if is_classical_kind(*kind) {
            return Err(classical_warning(*kind));
        }
    }
    let mut c = session.connect(false)?;
    match command {
        MethodsCommand::List => {
            let (methods, enrollable) = list(&mut c)?;
            for m in &methods {
                let mut notes = Vec::new();
                if m.kind != 1 && m.kind != 6 && !m.usable {
                    notes.push(tr!("method.not_here"));
                }
                if m.needs_pin {
                    notes.push(tr!("method.pin"));
                }
                let notes = if notes.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", notes.join(", "))
                };
                say(&format!("{}  {}{notes}", m.rank, kind_label(m.kind)));
            }
            if enrollable.is_empty() {
                say(&tr!("method.none_enrollable"));
            } else {
                let names: Vec<&str> = enrollable
                    .iter()
                    .map(|k| match k {
                        3 => "touchid",
                        4 => "fido2",
                        5 => "hello",
                        _ => "?",
                    })
                    .collect();
                say(&tr!("method.enrollable", names = names.join(", ")));
            }
            Ok(())
        }
        MethodsCommand::Add {
            kind,
            accept_classical_risk,
        } => {
            let password = term::read_secret(&tr!("prompt.master_confirm"), false, MAX_PASSWORD)?;
            let mut pin = None;
            loop {
                eprintln!("{}", gesture_hint(*kind));
                let request = MethodRequest::EnrollMethod {
                    kind: *kind,
                    password: password.clone(),
                    pin: pin.take(),
                    accept_classical_risk: *accept_classical_risk && is_classical_kind(*kind),
                };
                match call(&mut c, &request)? {
                    Ok(MethodReply::Enrolled { rank }) => {
                        say(&tr!(
                            "method.added",
                            method = kind_label(*kind),
                            rank = rank
                        ));
                        return Ok(());
                    }
                    Ok(_) => return Err(unexpected()),
                    Err((MethodCode::PinRequired, _)) if term::interactive() => {
                        pin = Some(read_pin()?);
                    }
                    Err((code, wait)) => return Err(method_message(code, wait)),
                }
            }
        }
        MethodsCommand::Remove { rank } => {
            done(call(&mut c, &MethodRequest::RemoveMethod { rank: *rank })?)?;
            say(&tr!("method.removed", rank = rank));
            Ok(())
        }
        MethodsCommand::Bind { without_recovery } => {
            let password = term::read_secret(&tr!("prompt.master_confirm"), false, MAX_PASSWORD)?;
            done(call(
                &mut c,
                &MethodRequest::BindToDevice {
                    password,
                    without_recovery: *without_recovery,
                },
            )?)?;
            say(&tr!("method.bound_done"));
            Ok(())
        }
        MethodsCommand::Unbind => {
            let password = term::read_secret(&tr!("prompt.master_confirm"), false, MAX_PASSWORD)?;
            done(call(&mut c, &MethodRequest::Unbind { password })?)?;
            say(&tr!("method.unbound_done"));
            Ok(())
        }
    }
}

/// `unlock --materiel [RANG]`: the given method, or the first usable hardware method.
pub fn unlock(session: &Session, rank: Option<u8>) -> Result<(), String> {
    let mut c = session.connect(true)?;
    match status(&mut c)?.state {
        VaultState::Unlocked => {
            say(&tr!("main.already_unlocked"));
            return Ok(());
        }
        VaultState::Absent => return Err(refusal_message(&ErrorReply::new(ErrorCode::NoVault))),
        VaultState::Locked => {}
    }
    let (methods, _) = list(&mut c)?;
    let hardware = |m: &&MethodEntry| matches!(m.kind, 3..=5);
    let method = match rank {
        Some(r) => methods
            .iter()
            .filter(hardware)
            .find(|m| m.rank == r)
            .ok_or_else(|| tr!("method.no_hardware_rank"))?,
        None => methods
            .iter()
            .filter(hardware)
            .find(|m| m.usable)
            .ok_or_else(|| tr!("method.no_usable"))?,
    };
    let mut pin = if method.needs_pin {
        Some(read_pin()?)
    } else {
        None
    };
    loop {
        eprintln!("{}", gesture_hint(method.kind));
        let request = MethodRequest::UnlockWithMethod {
            rank: method.rank,
            pin: pin.take(),
        };
        match call(&mut c, &request)? {
            Ok(_) => break,
            Err((MethodCode::PinRequired, _)) if term::interactive() => {
                pin = Some(read_pin()?);
            }
            Err((code, wait)) => {
                return Err(tr!(
                    "method.unlock_hardware_failed",
                    reason = method_message(code, wait)
                ))
            }
        }
    }
    let s = status(&mut c)?;
    say(&tr!("main.unlocked", s = s.auto_lock_s));
    Ok(())
}
