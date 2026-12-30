//! Hybrid post-quantum cryptography for Hirzla.
//!
//! This crate assembles audited primitives; it never implements one.
//! It performs no I/O and depends on no other Hirzla crate.
//! See `docs/crypto.md` and ADRs 0002, 0009, 0011 and 0012; ADR 0078 for TOTP codes; ADR 0079 for passkeys;
//! ADR 0109 for SSH keys.

#![forbid(unsafe_code)]

pub mod envelope;
mod error;
pub mod kdbx;
pub mod kdf;
pub mod kem;
pub mod password;
pub mod shamir;
pub mod sign;
pub mod ssh;
pub mod sym;
#[cfg(test)]
mod test_support;
pub mod totp;
pub mod util;
pub mod webauthn;

pub use error::Error;

/// Identifier of a cryptographic suite, stored with every encrypted or signed object
/// so that suites can be added and retired without breaking old data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SuiteId(pub u16);

impl SuiteId {
    /// ECDH P-384 + ML-KEM-1024, ECDSA P-384 + ML-DSA-87, AES-256-GCM, HKDF-SHA-512.
    pub const V1: SuiteId = SuiteId(0x0001);

    /// Length of the encoded identifier that prefixes every encoded object.
    pub const LEN: usize = 2;

    /// Big-endian encoding, as it prefixes every encoded object.
    #[must_use]
    pub const fn to_be_bytes(self) -> [u8; 2] {
        self.0.to_be_bytes()
    }

    /// Decodes a big-endian suite identifier.
    #[must_use]
    pub const fn from_be_bytes(bytes: [u8; 2]) -> Self {
        SuiteId(u16::from_be_bytes(bytes))
    }

    /// The suite that prefixes `bytes`, or `None` when `bytes` is too short to hold one.
    /// Each caller maps the result to its own error.
    pub(crate) fn prefix_of(bytes: &[u8]) -> Option<SuiteId> {
        match bytes.get(..SuiteId::LEN) {
            Some(&[a, b]) => Some(SuiteId::from_be_bytes([a, b])),
            _ => None,
        }
    }
}

/// Checks that `bytes` starts with [`SuiteId::V1`]: [`Error::UnsupportedSuite`] for another
/// suite, [`Error::InvalidEncoding`] when too short to hold one.
pub(crate) fn check_suite(bytes: &[u8]) -> Result<(), Error> {
    match SuiteId::prefix_of(bytes) {
        Some(SuiteId::V1) => Ok(()),
        Some(_) => Err(Error::UnsupportedSuite),
        None => Err(Error::InvalidEncoding),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_suite_is_v1() {
        assert_eq!(SuiteId::V1, SuiteId(1));
    }

    #[test]
    fn suite_encoding_is_big_endian() {
        assert_eq!(SuiteId::V1.to_be_bytes(), [0x00, 0x01]);
        assert_eq!(SuiteId::from_be_bytes([0x01, 0x02]), SuiteId(0x0102));
    }

    #[test]
    fn suite_prefix_check() {
        assert_eq!(SuiteId::prefix_of(&[0x00, 0x01, 0xff]), Some(SuiteId::V1));
        assert_eq!(SuiteId::prefix_of(&[0x00]), None);
        assert!(check_suite(&[0x00, 0x01]).is_ok());
        assert_eq!(check_suite(&[0x00, 0x02]), Err(Error::UnsupportedSuite));
        assert_eq!(check_suite(&[0x00]), Err(Error::InvalidEncoding));
    }
}
