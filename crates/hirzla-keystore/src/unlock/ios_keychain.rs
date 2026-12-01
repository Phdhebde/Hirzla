//! The iOS keychain as an unlock factor (ADR 0090 § 4): 32 random bytes, drawn by the core,
//! kept in a generic password item of this application whose access control asks for Face ID
//! or Touch ID with the biometrics enrolled at creation (`BiometryCurrentSet`), on this device
//! only, while a passcode is set (`WhenPasscodeSetThisDeviceOnly`). The item's value is the
//! material.
//!
//! The oracle is symmetric: the item is encrypted by the keychain with AES keys held by the
//! Secure Enclave. No public key exists, so no quantum attacker can recompute the material
//! from what the vault or the session holds (unlike `kind` 3, ADR 0075 § 4).
//!
//! The core runs in the application's process on iOS (ADR 0090 § 2): reading the item shows
//! the system's Face ID sheet over the application, from the core's own thread. Adding a
//! biometrics or removing the passcode makes the item unreadable for good
//! ([`FactorError::Invalidated`]); the password stays.
//!
//! Only the safe interface of `security-framework`: no `unsafe` here.

use security_framework::access_control::{ProtectionMode, SecAccessControl};
use security_framework::passwords::{
    delete_generic_password_options, generic_password, set_generic_password_options,
    AccessControlOptions, PasswordOptions,
};
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

use super::{
    ios_keychain_account, FactorError, FactorKind, Gesture, KeyRef, Material, UnlockFactor,
};

/// Service of the items, the same for every vault; the account names the vault.
const SERVICE: &str = "app.hirzla.unlock";
/// Length of the item's value, and of the material.
const VALUE_LEN: usize = 32;

/// `errSecUserCanceled`.
const USER_CANCELED: i32 = -128;
/// `errSecAuthFailed`.
const AUTH_FAILED: i32 = -25293;
/// `errSecItemNotFound`.
const ITEM_NOT_FOUND: i32 = -25300;
/// `errSecInteractionNotAllowed`: the device is locked.
const INTERACTION_NOT_ALLOWED: i32 = -25308;
/// `errSecNotAvailable`.
const NOT_AVAILABLE: i32 = -25291;
/// `errSecMissingEntitlement`.
const MISSING_ENTITLEMENT: i32 = -34018;

/// The iOS keychain behind Face ID or Touch ID.
pub struct IosKeychain;

fn options(account: &str) -> PasswordOptions {
    let mut o = PasswordOptions::new_generic_password(SERVICE, account);
    o.use_protected_keychain();
    o.set_access_synchronized(Some(false));
    o
}

/// The status of a keychain call, translated. Carries no system detail.
fn error(e: &security_framework::base::Error) -> FactorError {
    match e.code() {
        USER_CANCELED | INTERACTION_NOT_ALLOWED => FactorError::Cancelled,
        ITEM_NOT_FOUND => FactorError::Invalidated,
        AUTH_FAILED => FactorError::Rejected,
        NOT_AVAILABLE | MISSING_ENTITLEMENT => FactorError::Unavailable,
        _ => FactorError::Failed,
    }
}

fn account_of(key: &KeyRef) -> Result<&str, FactorError> {
    match key {
        KeyRef::IosKeychain { account } => Ok(account),
        _ => Err(FactorError::Invalidated),
    }
}

/// Reads the item `account`: the system asks for Face ID or Touch ID first.
fn read(account: &str) -> Result<Material, FactorError> {
    let value = Zeroizing::new(generic_password(options(account)).map_err(|e| error(&e))?);
    if value.len() != VALUE_LEN {
        return Err(FactorError::Invalidated);
    }
    Ok(Material::new(value))
}

impl UnlockFactor for IosKeychain {
    fn kind(&self) -> FactorKind {
        FactorKind::IosKeychain
    }

    /// Whether biometrics are enrolled is known to the system's prompt only: the interface asks
    /// `LAContext` before it offers the method, and an enrolment without biometrics fails at
    /// its read-back.
    fn available(&self) -> bool {
        true
    }

    fn enrol(&self, gesture: &Gesture<'_>) -> Result<(KeyRef, Material), FactorError> {
        let account = ios_keychain_account(&gesture.vault_id);
        let value = Zeroizing::new(gesture.call_random());
        let access = SecAccessControl::create_with_protection(
            Some(ProtectionMode::AccessibleWhenPasscodeSetThisDeviceOnly),
            AccessControlOptions::BIOMETRY_CURRENT_SET.bits(),
        )
        .map_err(|_| FactorError::Unavailable)?;
        // A new enrolment replaces the item of the vault (ADR 0075 § 1, point 4). Updating an
        // item behind biometrics would ask for the gesture: delete it instead.
        let _ = delete_generic_password_options(options(&account));
        let mut o = options(&account);
        o.set_access_control(access);
        set_generic_password_options(&value[..], o).map_err(|e| error(&e))?;
        // Read it back through the gesture: the access control holds and the value is the one
        // written, or nothing is enrolled.
        let material = match read(&account) {
            Ok(m) => m,
            Err(e) => {
                let _ = delete_generic_password_options(options(&account));
                return Err(e);
            }
        };
        if !bool::from(material.as_bytes().ct_eq(&value[..])) {
            let _ = delete_generic_password_options(options(&account));
            return Err(FactorError::Failed);
        }
        Ok((KeyRef::IosKeychain { account }, material))
    }

    fn release(&self, key: &KeyRef, _gesture: &Gesture<'_>) -> Result<Material, FactorError> {
        read(account_of(key)?)
    }

    fn forget(&self, key: &KeyRef) -> Result<(), FactorError> {
        match delete_generic_password_options(options(account_of(key)?)) {
            Ok(()) => Ok(()),
            Err(e) if e.code() == ITEM_NOT_FOUND => Ok(()),
            Err(e) => Err(error(&e)),
        }
    }
}
