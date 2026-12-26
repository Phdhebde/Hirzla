//! A TOTP read from a QR code by the camera of the phone (ADR 0106).
//!
//! The address holds the key of the code. It stays here, in one erased slot, from the Kotlin
//! layer to the core: the web view receives the issuer, the account and a number, and answers
//! with that number and the secret the user chose. It is forgotten once used, when it is
//! cancelled, when the vault is locked from Hirzla, and after two minutes.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use hirzla_core::totp::proto::{TotpReply, TotpRequest, MAX_TOTP_INPUT};
use hirzla_crypto::util::to_hex;
use hirzla_mobile_vaults::dto::id16;
use hirzla_vault::totp::{describe, Account};
use serde::Serialize;
use zeroize::Zeroizing;

use super::{code, refusal};
use crate::commands::{NativeState, SecretRef, State};
use crate::error::MobileError;

/// How long an address waits for a choice (ADR 0106 § 2).
const LIFETIME: Duration = Duration::from_secs(120);
/// Longest title of a secret created from a QR code, in bytes.
const MAX_TITLE: usize = 1024;

/// An address waiting for a choice. No `Debug`: it holds a key.
struct Pending {
    /// Names this address: a choice made for one never goes to the one that replaced it.
    request: u64,
    address: Zeroizing<String>,
    account: Account,
    since: Instant,
    /// The monotonic clock stops while the phone sleeps: the wall clock counts too.
    wall: SystemTime,
}

impl Pending {
    fn left(&self, now: Instant, wall: SystemTime) -> Option<Duration> {
        // A wall clock set back says nothing of the time spent: taken as too late.
        let slept = wall.duration_since(self.wall).ok()?;
        LIFETIME
            .checked_sub(now.saturating_duration_since(self.since).max(slept))
            .filter(|d| !d.is_zero())
    }
}

#[derive(Default)]
struct Slot {
    count: u64,
    pending: Option<Pending>,
}

/// The address received, one at most.
#[derive(Default, Clone)]
pub struct Received(Arc<Mutex<Slot>>);

impl Received {
    fn slot(&self) -> MutexGuard<'_, Slot> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps `address` in place of an earlier one, and gives its number; refused when it is
    /// not a TOTP the core reads. The earlier one is forgotten either way.
    fn keep(
        &self,
        address: Zeroizing<String>,
        now: Instant,
        wall: SystemTime,
    ) -> Result<u64, MobileError> {
        let mut slot = self.slot();
        slot.pending = None;
        let account = Some(&address)
            .filter(|a| a.len() <= MAX_TOTP_INPUT)
            .and_then(|a| describe(a))
            .ok_or(MobileError::Invalid("invalid.totp_qr"))?;
        slot.count += 1;
        let request = slot.count;
        slot.pending = Some(Pending {
            request,
            address,
            account,
            since: now,
            wall,
        });
        Ok(request)
    }

    /// What the screen may show of the address waiting, if any.
    fn shown(&self, now: Instant, wall: SystemTime) -> Option<TotpQrDto> {
        let mut slot = self.slot();
        let left = slot.pending.as_ref().and_then(|p| p.left(now, wall));
        let Some(left) = left else {
            slot.pending = None;
            return None;
        };
        slot.pending.as_ref().map(|p| TotpQrDto {
            request: p.request,
            issuer: p.account.issuer.clone(),
            account: p.account.account.clone(),
            seconds_left: left.as_secs() + 1,
        })
    }

    /// The address `request` names, with its account: refused once forgotten or replaced.
    fn get(
        &self,
        request: u64,
        now: Instant,
        wall: SystemTime,
    ) -> Result<(Zeroizing<String>, Account), MobileError> {
        self.slot()
            .pending
            .as_ref()
            .filter(|p| p.request == request && p.left(now, wall).is_some())
            .map(|p| (p.address.clone(), p.account.clone()))
            .ok_or(MobileError::Invalid("invalid.totp_expired"))
    }

    /// Forgets the address `request` names, if it is still the one waiting.
    fn done(&self, request: u64) {
        let mut slot = self.slot();
        if slot.pending.as_ref().is_some_and(|p| p.request == request) {
            slot.pending = None;
        }
    }

    /// Forgets the address waiting, if any.
    pub fn forget(&self) {
        self.slot().pending = None;
    }
}

/// What the web view knows of a QR code: never its key.
#[derive(Serialize)]
pub struct TotpQrDto {
    request: u64,
    issuer: Option<String>,
    account: Option<String>,
    /// Seconds before it is forgotten.
    seconds_left: u64,
}

/// A secret created from a QR code.
#[derive(Serialize)]
pub struct CreatedDto {
    locker: String,
    id: String,
}

/// The QR code waiting for a choice, if any. Works on a locked vault too: the user reads the
/// code, then unlocks.
#[tauri::command]
pub async fn totp_qr(
    native: NativeState<'_>,
    received: tauri::State<'_, Received>,
) -> Result<Option<TotpQrDto>, MobileError> {
    if let Some(address) = native.totp_take()? {
        let request = received.keep(address, Instant::now(), SystemTime::now())?;
        let slot = Received::clone(&received);
        // Without this the key would stay until the next question of the screen.
        std::thread::spawn(move || {
            std::thread::sleep(LIFETIME);
            slot.done(request);
        });
    }
    Ok(received.shown(Instant::now(), SystemTime::now()))
}

/// Puts the code read on a secret the user chose. A code already there is replaced only when
/// the user said so: the old one stops working.
#[tauri::command]
pub async fn totp_qr_set(
    state: State<'_>,
    native: NativeState<'_>,
    received: tauri::State<'_, Received>,
    request: u64,
    target: SecretRef,
    replace: bool,
) -> Result<(), MobileError> {
    let (input, _) = received.get(request, Instant::now(), SystemTime::now())?;
    if !replace {
        super::absent(code(&state, &native, &target))?;
    }
    let set = TotpRequest::Set {
        locker: id16(&target.locker)?,
        id: id16(&target.id)?,
        input,
    };
    state
        .with_link(&native, |l| l.call_totp(&set))
        .map_err(refusal)?;
    received.done(request);
    Ok(())
}

/// Creates a secret that is only the code read, in a locker the user chose.
#[tauri::command]
pub async fn totp_qr_create(
    state: State<'_>,
    native: NativeState<'_>,
    received: tauri::State<'_, Received>,
    request: u64,
    title: Zeroizing<String>,
    locker: String,
) -> Result<CreatedDto, MobileError> {
    if title.trim().is_empty() {
        return Err(MobileError::Invalid("invalid.title_required"));
    }
    if title.len() > MAX_TITLE {
        return Err(MobileError::Invalid("invalid.too_long"));
    }
    let (input, account) = received.get(request, Instant::now(), SystemTime::now())?;
    let create = TotpRequest::Create {
        locker: Some(id16(&locker)?),
        title,
        input,
        username: account.account.map(Zeroizing::new),
        tags: Vec::new(),
    };
    match state
        .with_link(&native, |l| l.call_totp(&create))
        .map_err(refusal)?
    {
        TotpReply::Created { locker, id } => {
            received.done(request);
            Ok(CreatedDto {
                locker: to_hex(&locker),
                id: to_hex(&id),
            })
        }
        _ => Err(MobileError::Protocol),
    }
}

/// Forgets the QR code waiting.
#[tauri::command]
pub async fn totp_qr_cancel(received: tauri::State<'_, Received>) -> Result<(), MobileError> {
    received.forget();
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    const ADDRESS: &str =
        "otpauth://totp/Exemple:ada?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Exemple";

    fn address() -> Zeroizing<String> {
        Zeroizing::new(ADDRESS.to_owned())
    }

    fn code_of(e: Result<(Zeroizing<String>, Account), MobileError>) -> &'static str {
        match e {
            Err(MobileError::Invalid(key)) => key,
            _ => "",
        }
    }

    #[test]
    fn the_screen_learns_the_account_and_never_the_key() {
        let (r, now, wall) = (Received::default(), Instant::now(), SystemTime::now());
        r.keep(address(), now, wall).unwrap();
        let json = serde_json::to_string(&r.shown(now, wall)).unwrap();
        assert!(json.contains("Exemple") && json.contains("ada"), "{json}");
        assert!(
            !json.contains("GEZD") && !json.contains("otpauth"),
            "{json}"
        );
    }

    #[test]
    fn what_is_not_a_totp_is_refused_and_forgets_the_earlier_one() {
        let (now, wall) = (Instant::now(), SystemTime::now());
        for bad in [
            "otpauth://hotp/x?secret=GEZDGNBVGY3TQOJQ&counter=1".to_owned(),
            "otpauth://totp/x".to_owned(),
            "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ".to_owned(),
            format!("{ADDRESS}&x={}", "a".repeat(MAX_TOTP_INPUT)),
        ] {
            let r = Received::default();
            r.keep(address(), now, wall).unwrap();
            assert!(matches!(
                r.keep(Zeroizing::new(bad), now, wall),
                Err(MobileError::Invalid("invalid.totp_qr"))
            ));
            assert!(r.shown(now, wall).is_none());
        }
    }

    #[test]
    fn an_address_is_forgotten_after_two_minutes_awake_or_asleep() {
        let (now, wall) = (Instant::now(), SystemTime::now());
        let second = Duration::from_secs(1);
        for (n, w, kept) in [
            (now + LIFETIME - second, wall + LIFETIME - second, true),
            (now + LIFETIME, wall, false),
            (now, wall + LIFETIME, false),
            (now, wall - second, false),
        ] {
            let r = Received::default();
            let request = r.keep(address(), now, wall).unwrap();
            assert_eq!(r.get(request, n, w).is_ok(), kept);
            assert_eq!(r.shown(n, w).is_some(), kept);
            assert_eq!(r.slot().pending.is_some(), kept);
        }
    }

    #[test]
    fn a_choice_never_goes_to_the_address_that_replaced_it() {
        let (r, now, wall) = (Received::default(), Instant::now(), SystemTime::now());
        let first = r.keep(address(), now, wall).unwrap();
        let second = r.keep(address(), now, wall).unwrap();
        assert_eq!(code_of(r.get(first, now, wall)), "invalid.totp_expired");
        r.done(first);
        assert!(r.get(second, now, wall).is_ok());
        r.done(second);
        assert_eq!(code_of(r.get(second, now, wall)), "invalid.totp_expired");
    }

    #[test]
    fn locking_forgets_the_address() {
        let (r, now, wall) = (Received::default(), Instant::now(), SystemTime::now());
        let request = r.keep(address(), now, wall).unwrap();
        r.forget();
        assert!(r.shown(now, wall).is_none());
        assert_eq!(code_of(r.get(request, now, wall)), "invalid.totp_expired");
    }
}
