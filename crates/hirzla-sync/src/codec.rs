//! Small structures of `docs/sync-protocol.md` and the associated data and contexts.
//!
//! Every decoder is strict: unknown keys, wrong types and out-of-range values are refused.
//! Encodings and AAD follow `docs/format.md` § 2; no cryptographic mechanism is added here.
//!
//! The control bodies of § 7 and their shared structures (`EpochWrap`, `Approval`,
//! `DeviceRevocation`, role codes) are those of `hirzla_access::control` (ADR 0018, decision
//! of the maintainer): one definition, one codec.

use hirzla_access::control::EpochWrap;
use hirzla_crypto::sign::{DeviceDomain, Domain, Signature, VerifyingKey};
use hirzla_crypto::sym::{self, SealedBox, SymmetricKey};
use hirzla_vault::cbor::{self, uint_in, CborError, Value};
use hirzla_vault::context;
use hirzla_vault::model::{DeviceCert, MemberKeys, OpRef};
use hirzla_vault::pad;
use zeroize::Zeroizing;

use crate::device::LocalDevice;
use crate::SyncError;

pub(crate) use hirzla_vault::cbor::{bytes_exact, id, op_id};

/// Encodes a value canonically into a plain buffer (public data only).
pub(crate) fn encode_public(v: &Value) -> Result<Vec<u8>, SyncError> {
    Ok(cbor::encode_public(v)?)
}

/// Associated data or KEM context (format § 2.4), see [`context::encode`].
pub(crate) fn aad(entries: Vec<(u64, Value)>) -> Result<Zeroizing<Vec<u8>>, SyncError> {
    Ok(context::encode(entries)?)
}

pub(crate) use hirzla_vault::context::{
    locker_key as locker_key_context, op_payload as op_payload_aad,
};

/// Pads then seals (format § 3.2, § 11).
pub(crate) fn seal_padded(
    kek: &SymmetricKey,
    aad: &[u8],
    content: &[u8],
) -> Result<Vec<u8>, SyncError> {
    match pad::seal(kek, aad, content) {
        Ok(b) => Ok(b.as_bytes().to_vec()),
        Err(pad::SealError::TooLong) => Err(SyncError::InvalidInput),
        Err(pad::SealError::Crypto) => Err(SyncError::Crypto),
    }
}

/// Unseals then removes the padding strictly. Any failure is [`SyncError::Crypto`].
pub(crate) fn unseal_padded(
    kek: &SymmetricKey,
    aad: &[u8],
    sealed: &[u8],
) -> Result<Zeroizing<Vec<u8>>, SyncError> {
    let b = SealedBox::from_bytes(sealed).map_err(|_| SyncError::Crypto)?;
    pad::unseal(kek, aad, &b).ok_or(SyncError::Crypto)
}

/// Signs the canonical encoding of the map `entries` with the device key in `domain`, adds
/// the signature under `sig_key` and returns the canonical encoding of the whole map.
pub(crate) fn sign_entries(
    device: &LocalDevice,
    domain: DeviceDomain,
    mut entries: Vec<(u64, Value)>,
    sig_key: u64,
) -> Result<Vec<u8>, SyncError> {
    let signed = encode_public(&Value::map(entries.clone()))?;
    let sig = device.sign(domain, &signed)?;
    entries.push((sig_key, Value::bytes(&sig)));
    encode_public(&Value::map(entries))
}

/// Checks the hybrid signature `sig` of `message` in `domain` with the encoded verifying key
/// `key`. A bad signature is [`SyncError::Crypto`].
pub(crate) fn verify_sig(
    key: &[u8],
    domain: impl Into<Domain>,
    message: &[u8],
    sig: &[u8],
) -> Result<(), SyncError> {
    VerifyingKey::from_bytes(key)?
        .verify(domain, message, &Signature::from_bytes(sig)?)
        .map_err(|_| SyncError::Crypto)
}

/// Copies a symmetric key (the type is deliberately not `Clone`).
pub(crate) fn copy_key(k: &SymmetricKey) -> Result<SymmetricKey, SyncError> {
    Ok(SymmetricKey::from_bytes(k.as_bytes())?)
}

/// `key_id(k) = SHA-384(encoding of k)` (format § 3.1).
#[must_use]
pub fn key_id(encoded_public_key: &[u8]) -> [u8; 48] {
    hirzla_access::control::key_id(encoded_public_key)
}

/// Checks a device certificate against the member key (format § 3.6).
///
/// # Errors
/// [`SyncError::Crypto`] if the certificate does not verify or names another member.
pub fn verify_device_cert(member: &MemberKeys, cert: &DeviceCert) -> Result<(), SyncError> {
    hirzla_access::control::verify_device_cert(cert, member).map_err(|_| SyncError::Crypto)
}

// -----------------------------------------------------------------------------------------
// EpochWrap (§ 7.2): the key operations on the structure of `hirzla-access`
// -----------------------------------------------------------------------------------------

/// Wraps `old` (epoch `epoch`) under `new` (AES-256-KW-pad of `hirzla-crypto`).
///
/// # Errors
/// [`SyncError::Crypto`].
pub fn seal_epoch_wrap(
    epoch: OpRef,
    old: &SymmetricKey,
    new: &SymmetricKey,
) -> Result<EpochWrap, SyncError> {
    let w = sym::wrap_key(new, old)?;
    Ok(EpochWrap {
        epoch,
        wrap: *w.as_bytes(),
    })
}

/// Unwraps the older key of `wrap` with the new one.
///
/// # Errors
/// [`SyncError::Crypto`].
pub fn open_epoch_wrap(wrap: &EpochWrap, new: &SymmetricKey) -> Result<SymmetricKey, SyncError> {
    let w = sym::WrappedKey::from_bytes(&wrap.wrap)?;
    sym::unwrap_key(new, &w).map_err(|_| SyncError::Crypto)
}

/// Reads an unsigned integer in a range (re-export for the other modules).
pub(crate) fn uint_range(
    v: &Value,
    range: core::ops::RangeInclusive<u64>,
) -> Result<u64, CborError> {
    uint_in(v, range)
}
