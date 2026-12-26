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
use hirzla_vault::totp::export::parse_export;
use hirzla_vault::totp::{describe, Account};
use serde::Serialize;
use zeroize::Zeroizing;

use super::export::{ExportDto, Waiting};
use super::{code, refusal};
use crate::commands::{NativeState, SecretRef, State};
use crate::error::MobileError;

/// How long an address waits for a choice (ADR 0106 § 2).
const LIFETIME: Duration = Duration::from_secs(120);
/// What an export of Google Authenticator starts with.
const EXPORT: &str = "otpauth-migration:";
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

/// What is left of `lifetime`, counted from `since` on both clocks.
pub(super) fn left(
    lifetime: Duration,
    since: Instant,
    since_wall: SystemTime,
    now: Instant,
    wall: SystemTime,
) -> Option<Duration> {
    // A wall clock set back says nothing of the time spent: taken as too late.
    let slept = wall.duration_since(since_wall).ok()?;
    lifetime
        .checked_sub(now.saturating_duration_since(since).max(slept))
        .filter(|d| !d.is_zero())
}

impl Pending {
    fn left(&self, now: Instant, wall: SystemTime) -> Option<Duration> {
        left(LIFETIME, self.since, self.wall, now, wall)
    }
}

#[derive(Default)]
struct Slot {
    count: u64,
    pending: Option<Pending>,
    /// The accounts of an export of Google Authenticator (ADR 0106 § 4).
    export: Option<Waiting>,
}

/// The address received, one at most, and the export being read, one at most.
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

    /// Keeps the accounts of one code of an export: with those of its other codes, or in
    /// place of another export. Refused, what waits stays.
    fn keep_export(
        &self,
        address: &str,
        now: Instant,
        wall: SystemTime,
    ) -> Result<(), MobileError> {
        let read = parse_export(address).ok_or(MobileError::Invalid("invalid.totp_export"))?;
        let mut slot = self.slot();
        let Slot { count, export, .. } = &mut *slot;
        let waiting = match export.take() {
            Some(w) if w.is_of(&read) && w.left(now, wall).is_some() => w,
            _ => Waiting::new(read.batch, read.count, now, wall),
        };
        let waiting = export.insert(waiting);
        waiting.touch(now, wall);
        waiting.add(read, || {
            *count += 1;
            *count
        });
        Ok(())
    }

    /// What the screen may show of the export being read, if any.
    fn exported(&self, now: Instant, wall: SystemTime) -> Option<ExportDto> {
        let mut slot = self.slot();
        let shown = slot
            .export
            .as_ref()
            .and_then(|e| e.left(now, wall).map(|left| e.dto(left)));
        if shown.is_none() {
            slot.export = None;
        }
        shown
    }

    /// The address `request` names, with its account: refused once forgotten or replaced.
    fn get(
        &self,
        request: u64,
        now: Instant,
        wall: SystemTime,
    ) -> Result<(Zeroizing<String>, Account), MobileError> {
        let mut slot = self.slot();
        if let Some(p) = &slot.pending {
            if p.request == request && p.left(now, wall).is_some() {
                return Ok((p.address.clone(), p.account.clone()));
            }
        }
        slot.export
            .as_mut()
            .filter(|e| e.left(now, wall).is_some())
            .and_then(|e| {
                let found = e.get(request)?;
                e.touch(now, wall);
                Some(found)
            })
            .ok_or(MobileError::Invalid("invalid.totp_expired"))
    }

    /// Forgets the address `request` names: it is on a secret, or too old.
    fn done(&self, request: u64) {
        let mut slot = self.slot();
        if slot.pending.as_ref().is_some_and(|p| p.request == request) {
            slot.pending = None;
        } else if let Some(e) = &mut slot.export {
            e.placed(request);
        }
    }

    /// Forgets everything that waits.
    pub fn forget(&self) {
        let mut slot = self.slot();
        slot.pending = None;
        slot.export = None;
    }

    /// Forgets the export once its time is over, without waiting for a question of the
    /// screen. One such guard runs for each code read.
    fn guard_export(self) {
        std::thread::spawn(move || loop {
            let left = {
                let mut slot = self.slot();
                let left = slot
                    .export
                    .as_ref()
                    .and_then(|e| e.left(Instant::now(), SystemTime::now()));
                if left.is_none() {
                    slot.export = None;
                }
                left
            };
            match left {
                Some(left) => std::thread::sleep(left),
                None => return,
            }
        });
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
    let address = native.totp_take()?;
    if let Some(export) = address.as_ref().filter(|a| a.starts_with(EXPORT)) {
        received.keep_export(export, Instant::now(), SystemTime::now())?;
        Received::clone(&received).guard_export();
    } else if let Some(address) = address {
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

/// The export of Google Authenticator being read, if any; `totp_qr` receives its codes.
#[tauri::command]
pub async fn totp_export(
    received: tauri::State<'_, Received>,
) -> Result<Option<ExportDto>, MobileError> {
    Ok(received.exported(Instant::now(), SystemTime::now()))
}

/// Forgets the QR code waiting, and the export being read.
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

    /// A code of an export with two accounts, « ada » and a counter: rank `index` of `count`.
    fn export(batch: u8, index: u8, count: u8) -> String {
        let account = |kind: u8| {
            let mut a = vec![0x0a, 20];
            a.extend(b"12345678901234567890");
            a.extend([0x12, 3]);
            a.extend(b"ada");
            a.extend([0x30, kind]);
            let mut m = vec![0x0a, u8::try_from(a.len()).unwrap()];
            m.extend(a);
            m
        };
        let mut m = [account(2), account(1)].concat();
        m.extend([0x10, 1, 0x18, count, 0x20, index, 0x28, batch]);
        format!(
            "otpauth-migration://offline?data={}",
            data_encoding::BASE64.encode(&m).replace('+', "%2B")
        )
    }

    fn places(r: &Received, now: Instant, wall: SystemTime) -> Vec<(u64, String)> {
        let json = serde_json::to_value(r.exported(now, wall)).unwrap();
        json["accounts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| {
                let place = a["place"].as_str().unwrap().to_owned();
                (a["request"].as_u64().unwrap(), place)
            })
            .collect()
    }

    #[test]
    fn the_codes_of_an_export_add_up_and_a_code_read_twice_does_not() {
        let (r, now, wall) = (Received::default(), Instant::now(), SystemTime::now());
        for (index, accounts) in [(1, 2), (1, 2), (0, 4)] {
            r.keep_export(&export(7, index, 2), now, wall).unwrap();
            assert_eq!(places(&r, now, wall).len(), accounts);
        }
        let json = serde_json::to_string(&r.exported(now, wall)).unwrap();
        assert!(json.contains("\"read\":2,\"count\":2"), "{json}");
        assert!(
            !json.contains("GEZD") && !json.contains("otpauth"),
            "{json}"
        );
        // Another export takes its place.
        r.keep_export(&export(8, 0, 1), now, wall).unwrap();
        assert_eq!(places(&r, now, wall).len(), 2);
        // A code that is not one changes nothing.
        assert!(matches!(
            r.keep_export("otpauth-migration://offline?data=AAAA", now, wall),
            Err(MobileError::Invalid("invalid.totp_export"))
        ));
        assert_eq!(places(&r, now, wall).len(), 2);
    }

    #[test]
    fn an_account_placed_loses_its_key_and_a_refused_one_has_none() {
        let (r, now, wall) = (Received::default(), Instant::now(), SystemTime::now());
        r.keep_export(&export(7, 0, 1), now, wall).unwrap();
        let at = places(&r, now, wall);
        assert_eq!((at[0].1.as_str(), at[1].1.as_str()), ("waiting", "refused"));
        assert!(r.get(at[0].0, now, wall).is_ok());
        assert_eq!(code_of(r.get(at[1].0, now, wall)), "invalid.totp_expired");
        r.done(at[0].0);
        assert_eq!(places(&r, now, wall)[0].1, "placed");
        assert_eq!(code_of(r.get(at[0].0, now, wall)), "invalid.totp_expired");
    }

    #[test]
    fn an_export_is_forgotten_ten_minutes_after_the_last_action() {
        let (r, now, wall) = (Received::default(), Instant::now(), SystemTime::now());
        let later = |s| (now + Duration::from_secs(s), wall + Duration::from_secs(s));
        r.keep_export(&export(7, 0, 1), now, wall).unwrap();
        let request = places(&r, now, wall)[0].0;
        let (n, w) = later(599);
        assert!(r.get(request, n, w).is_ok());
        let (n, w) = later(1198);
        assert!(r.exported(n, w).is_some());
        let (n, w) = later(1199);
        assert_eq!(code_of(r.get(request, n, w)), "invalid.totp_expired");
        assert!(r.exported(n, w).is_none());
        assert!(r.slot().export.is_none());
    }

    #[test]
    fn one_code_read_during_an_export_leaves_it() {
        let (r, now, wall) = (Received::default(), Instant::now(), SystemTime::now());
        r.keep_export(&export(7, 0, 1), now, wall).unwrap();
        let request = r.keep(address(), now, wall).unwrap();
        assert!(places(&r, now, wall).iter().all(|(n, _)| *n != request));
        r.done(request);
        assert!(r.shown(now, wall).is_none());
        assert_eq!(places(&r, now, wall)[0].1, "waiting");
        r.forget();
        assert!(r.exported(now, wall).is_none());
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
