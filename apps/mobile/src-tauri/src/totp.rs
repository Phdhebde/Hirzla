//! TOTP codes (`docs/api-locale.md` § 22, local API version 13, ADR 0078).
//!
//! The core computes the code; the web view receives it to show it, and a copy goes from the
//! core to the clipboard without passing through it. The key the user pastes goes to the core,
//! is checked there and never comes back.

mod export;
pub mod qr;

use hirzla_core::proto::ErrorCode;
use hirzla_core::totp::proto::{TotpCodeInfo, TotpReply, TotpRequest, MAX_TOTP_INPUT};
use hirzla_mobile_vaults::dto::id16;
use serde::Serialize;
use zeroize::Zeroizing;

use crate::commands::{status_info, NativeState, SecretRef, State};
use crate::error::MobileError;

/// A code, ready to show: never the key. No `Debug`.
#[derive(Serialize)]
pub struct TotpCodeDto {
    /// The code of the current period.
    code: Zeroizing<String>,
    /// Seconds before it changes.
    seconds_left: u32,
    /// Length of a period, in seconds.
    period: u16,
}

/// The words of a refusal: a key the core does not read is said as such.
fn refusal(e: MobileError) -> MobileError {
    match e {
        MobileError::Refused(r) if r.code == ErrorCode::InvalidInput => {
            MobileError::Invalid("invalid.totp")
        }
        e => e,
    }
}

/// A key, or its address: refused here when it is empty or too long for the core.
fn key(input: Zeroizing<String>) -> Result<Zeroizing<String>, MobileError> {
    if input.trim().is_empty() || input.len() > MAX_TOTP_INPUT {
        return Err(MobileError::Invalid("invalid.totp"));
    }
    Ok(input)
}

/// Whether a secret has no code yet, from the core's answer for it.
fn absent(answer: Result<TotpCodeInfo, MobileError>) -> Result<(), MobileError> {
    match answer {
        Ok(_) => Err(MobileError::Invalid("invalid.totp_present")),
        Err(MobileError::Refused(r)) if r.code == ErrorCode::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

fn code(
    state: &State<'_>,
    native: &NativeState<'_>,
    target: &SecretRef,
) -> Result<TotpCodeInfo, MobileError> {
    let request = TotpRequest::Code {
        locker: id16(&target.locker)?,
        id: id16(&target.id)?,
        next: false,
    };
    match state.with_link(native, |l| l.call_totp(&request))? {
        TotpReply::Code(info) => Ok(*info),
        _ => Err(MobileError::Protocol),
    }
}

/// The current code of a secret; refused with `not_found` when it has none.
#[tauri::command]
pub async fn totp_code(
    state: State<'_>,
    native: NativeState<'_>,
    target: SecretRef,
) -> Result<TotpCodeDto, MobileError> {
    let info = code(&state, &native, &target)?;
    Ok(TotpCodeDto {
        code: info.code,
        seconds_left: info.seconds_left,
        period: info.period,
    })
}

/// Copies the current code to the clipboard, marked sensitive; returns the clearing delay.
#[tauri::command]
pub async fn totp_copy(
    state: State<'_>,
    native: NativeState<'_>,
    target: SecretRef,
) -> Result<u64, MobileError> {
    let info = code(&state, &native, &target)?;
    let delay = status_info(&state, &native)?.clipboard_clear_s;
    native.copy(&info.code, delay)?;
    Ok(delay)
}

/// Adds a code to a secret that has none, from the key or the `otpauth://` address of the
/// site. A code already there is kept: replacing it would make it useless without a word.
#[tauri::command]
pub async fn totp_add(
    state: State<'_>,
    native: NativeState<'_>,
    target: SecretRef,
    input: Zeroizing<String>,
) -> Result<(), MobileError> {
    let input = key(input)?;
    absent(code(&state, &native, &target))?;
    let request = TotpRequest::Set {
        locker: id16(&target.locker)?,
        id: id16(&target.id)?,
        input,
    };
    state
        .with_link(&native, |l| l.call_totp(&request))
        .map(drop)
        .map_err(refusal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hirzla_core::proto::ErrorReply;

    #[test]
    fn an_empty_or_long_key_never_reaches_the_core() {
        for bad in [String::new(), " \n".into(), "a".repeat(MAX_TOTP_INPUT + 1)] {
            assert!(matches!(
                key(Zeroizing::new(bad)),
                Err(MobileError::Invalid("invalid.totp"))
            ));
        }
        assert!(key(Zeroizing::new("JBSWY3DPEHPK3PXP".into())).is_ok());
    }

    #[test]
    fn a_code_is_added_only_where_the_core_says_there_is_none() {
        let refused = |c| Err(MobileError::Refused(ErrorReply::new(c)));
        assert!(absent(refused(ErrorCode::NotFound)).is_ok());
        assert!(matches!(
            absent(refused(ErrorCode::Locked)),
            Err(MobileError::Refused(_))
        ));
        let present = Ok(TotpCodeInfo {
            code: Zeroizing::new("000000".into()),
            seconds_left: 1,
            period: 30,
            digits: 6,
            algorithm: 1,
            issuer: None,
            next: None,
        });
        assert!(matches!(
            absent(present),
            Err(MobileError::Invalid("invalid.totp_present"))
        ));
    }

    #[test]
    fn only_a_key_the_core_does_not_read_is_said_to_be_one() {
        let refused = |c| refusal(MobileError::Refused(ErrorReply::new(c)));
        assert_eq!(refused(ErrorCode::InvalidInput).code(), "invalid");
        assert_eq!(refused(ErrorCode::Locked).code(), "locked");
        assert_eq!(refused(ErrorCode::NotFound).code(), "not_found");
    }
}
