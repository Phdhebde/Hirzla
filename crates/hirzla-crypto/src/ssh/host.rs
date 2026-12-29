//! SSH host keys, for the agent of the desktop application (ADR 0109 § 4): checking that a host
//! signed a session identifier, and naming that host by its fingerprint.
//!
//! Verification only, over public data. The host chooses its algorithm, so more types are read
//! here than [`super::SshKeyType`] signs with. `ssh-key` reads the key, `aws-lc-rs` verifies.

use aws_lc_rs::signature::{
    RsaParameters, RsaPublicKeyComponents, UnparsedPublicKey, VerificationAlgorithm,
    ECDSA_P256_SHA256_FIXED, ECDSA_P384_SHA384_FIXED, ECDSA_P521_SHA512_FIXED, ED25519,
    RSA_PKCS1_2048_8192_SHA256, RSA_PKCS1_2048_8192_SHA512,
};
use ssh_encoding::{Decode, Reader};
use ssh_key::public::{EcdsaPublicKey, KeyData};
use ssh_key::{HashAlg, Mpint, PublicKey};

use super::{MAX_SESSION_ID, MIN_SESSION_ID};
use crate::Error;

/// Largest host key or signature read, in bytes: an RSA key of 8192 bits fits easily.
const MAX_BLOB: usize = 16 * 1024;

/// The public key of an SSH host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostKey {
    key: PublicKey,
    blob: Vec<u8>,
}

impl HostKey {
    /// Reads a host key in the SSH wire format (RFC 4253 § 6.6).
    ///
    /// # Errors
    /// [`Error::InvalidEncoding`] for a blob that is not exactly one key; [`Error::UnsupportedSuite`]
    /// for a DSA key, a security key or a certificate.
    pub fn parse(blob: &[u8]) -> Result<HostKey, Error> {
        if blob.len() > MAX_BLOB {
            return Err(Error::InvalidEncoding);
        }
        let key = PublicKey::from_bytes(blob).map_err(|_| Error::InvalidEncoding)?;
        match key.key_data() {
            KeyData::Ed25519(_) | KeyData::Ecdsa(_) | KeyData::Rsa(_) => {}
            _ => return Err(Error::UnsupportedSuite),
        }
        // One key has one encoding, hence one fingerprint.
        if key.to_bytes().ok().as_deref() != Some(blob) {
            return Err(Error::InvalidEncoding);
        }
        Ok(HostKey {
            key,
            blob: blob.to_vec(),
        })
    }

    /// The key in the SSH wire format.
    #[must_use]
    pub fn blob(&self) -> &[u8] {
        &self.blob
    }

    /// `SHA256:` and 43 characters of base64, as `ssh-keygen -l` and the vault write it.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        self.key.fingerprint(HashAlg::Sha256).to_string()
    }

    /// Checks that this host signed `session_id`. `signature` has the SSH wire format.
    ///
    /// # Errors
    /// [`Error::InvalidParameters`] for a session identifier of an impossible length;
    /// [`Error::InvalidSignature`] for anything but a valid signature by an accepted algorithm
    /// (`ssh-rsa`, which uses SHA-1, is not one).
    pub fn verify_session(&self, session_id: &[u8], signature: &[u8]) -> Result<(), Error> {
        if !(MIN_SESSION_ID..=MAX_SESSION_ID).contains(&session_id.len()) {
            return Err(Error::InvalidParameters);
        }
        self.verify(session_id, signature)
            .ok_or(Error::InvalidSignature)
    }

    fn verify(&self, data: &[u8], signature: &[u8]) -> Option<()> {
        if signature.len() > MAX_BLOB {
            return None;
        }
        let mut r = signature;
        let algorithm = String::decode(&mut r).ok()?;
        let raw = Vec::<u8>::decode(&mut r).ok()?;
        if !r.is_finished() {
            return None;
        }
        let check = |a: &'static dyn VerificationAlgorithm, key: &[u8], raw: &[u8]| {
            UnparsedPublicKey::new(a, key).verify(data, raw).ok()
        };
        match (self.key.key_data(), algorithm.as_str()) {
            (KeyData::Ed25519(k), "ssh-ed25519") => check(&ED25519, &k.0, &raw),
            (KeyData::Ecdsa(k), name) => {
                let (a, wanted, size): (&'static dyn VerificationAlgorithm, _, _) = match k {
                    EcdsaPublicKey::NistP256(_) => {
                        (&ECDSA_P256_SHA256_FIXED, "ecdsa-sha2-nistp256", 32)
                    }
                    EcdsaPublicKey::NistP384(_) => {
                        (&ECDSA_P384_SHA384_FIXED, "ecdsa-sha2-nistp384", 48)
                    }
                    EcdsaPublicKey::NistP521(_) => {
                        (&ECDSA_P521_SHA512_FIXED, "ecdsa-sha2-nistp521", 66)
                    }
                };
                if name != wanted {
                    return None;
                }
                check(a, k.as_sec1_bytes(), &fixed(&raw, size)?)
            }
            (KeyData::Rsa(k), name) => {
                let a: &'static RsaParameters = match name {
                    "rsa-sha2-256" => &RSA_PKCS1_2048_8192_SHA256,
                    "rsa-sha2-512" => &RSA_PKCS1_2048_8192_SHA512,
                    _ => return None,
                };
                RsaPublicKeyComponents {
                    n: k.n.as_positive_bytes()?,
                    e: k.e.as_positive_bytes()?,
                }
                .verify(a, data, &raw)
                .ok()
            }
            _ => None,
        }
    }
}

/// An ECDSA signature of SSH (`r` then `s`, each an `mpint`, RFC 5656 § 3.1.2) as two numbers of
/// `size` bytes, which is how `aws-lc-rs` reads it.
fn fixed(raw: &[u8], size: usize) -> Option<Vec<u8>> {
    let mut r = raw;
    let mut out = Vec::with_capacity(2 * size);
    for _ in 0..2 {
        let n = Mpint::decode(&mut r).ok()?;
        let n = n.as_positive_bytes()?;
        out.extend(std::iter::repeat_n(0, size.checked_sub(n.len())?));
        out.extend_from_slice(n);
    }
    r.is_finished().then_some(out)
}

/// The line of a public key file (`ssh-ed25519 AAAA…`), without a comment, for the wire format
/// `blob`.
///
/// # Errors
/// [`Error::InvalidEncoding`].
pub fn public_key_line(blob: &[u8]) -> Result<String, Error> {
    PublicKey::from_bytes(blob)
        .and_then(|k| k.to_openssh())
        .map_err(|_| Error::InvalidEncoding)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use aws_lc_rs::rand::SystemRandom;
    use aws_lc_rs::rsa::{KeyPair as RsaKeyPair, KeySize};
    use aws_lc_rs::signature::{
        EcdsaKeyPair, KeyPair, ECDSA_P521_SHA512_FIXED_SIGNING, RSA_PKCS1_SHA256, RSA_PKCS1_SHA512,
    };
    use ssh_encoding::Encode;

    use super::super::test_keys::{host_signature, key_file, string};
    use super::super::{SshKeyFile, SshKeyType};
    use super::*;

    const SESSION: [u8; 32] = [0x5a; 32];

    fn mpint(out: &mut Vec<u8>, n: &[u8]) {
        Mpint::from_positive_bytes(n).unwrap().encode(out).unwrap();
    }

    fn signature(name: &str, raw: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        string(&mut out, name.as_bytes());
        string(&mut out, raw);
        out
    }

    /// Every host key type, with a signature of [`SESSION`].
    fn hosts() -> Vec<(Vec<u8>, Vec<u8>)> {
        let mut out: Vec<_> = [
            SshKeyType::Ed25519,
            SshKeyType::EcdsaP256,
            SshKeyType::EcdsaP384,
        ]
        .into_iter()
        .map(|t| host_signature(&key_file(t, None), &SESSION))
        .collect();

        let p521 = EcdsaKeyPair::generate(&ECDSA_P521_SHA512_FIXED_SIGNING).unwrap();
        let mut blob = Vec::new();
        string(&mut blob, b"ecdsa-sha2-nistp521");
        string(&mut blob, b"nistp521");
        string(&mut blob, p521.public_key().as_ref());
        let s = p521.sign(&SystemRandom::new(), &SESSION).unwrap();
        let mut raw = Vec::new();
        mpint(&mut raw, &s.as_ref()[..66]);
        mpint(&mut raw, &s.as_ref()[66..]);
        out.push((blob, signature("ecdsa-sha2-nistp521", &raw)));

        let (blob, pair) = rsa();
        for (name, a) in [
            ("rsa-sha2-256", &RSA_PKCS1_SHA256),
            ("rsa-sha2-512", &RSA_PKCS1_SHA512),
        ] {
            let mut raw = vec![0; pair.public_modulus_len()];
            pair.sign(a, &SystemRandom::new(), &SESSION, &mut raw)
                .unwrap();
            out.push((blob.clone(), signature(name, &raw)));
        }
        out
    }

    /// A 2048-bit key. `aws-lc-rs` gives its public half as DER: a header of 8 bytes, a null byte,
    /// the modulus, then the exponent 65537.
    fn rsa() -> (Vec<u8>, RsaKeyPair) {
        let pair = RsaKeyPair::generate(KeySize::Rsa2048).unwrap();
        let der = pair.public_key().as_ref();
        assert_eq!(der[der.len() - 5..], [2, 3, 1, 0, 1]);
        let mut blob = Vec::new();
        string(&mut blob, b"ssh-rsa");
        mpint(&mut blob, &[1, 0, 1]);
        mpint(&mut blob, &der[der.len() - 5 - 256..der.len() - 5]);
        (blob, pair)
    }

    #[test]
    fn every_type_of_host_is_verified_and_nothing_else_is() {
        let hosts = hosts();
        for (i, (blob, good)) in hosts.iter().enumerate() {
            let host = HostKey::parse(blob).unwrap();
            assert_eq!(host.blob(), blob);
            assert_eq!(host.verify_session(&SESSION, good), Ok(()), "{i}");
            let refused = Err(Error::InvalidSignature);
            assert_eq!(host.verify_session(&[0x5b; 32], good), refused, "{i}");
            let mut bad = good.clone();
            *bad.last_mut().unwrap() ^= 1;
            assert_eq!(host.verify_session(&SESSION, &bad), refused, "{i}");
            let mut longer = good.clone();
            longer.push(0);
            assert_eq!(host.verify_session(&SESSION, &longer), refused, "{i}");
            assert_eq!(host.verify_session(&SESSION, &[]), refused, "{i}");
            // The signature of another host.
            for (j, (other, s)) in hosts.iter().enumerate() {
                if other != blob {
                    assert_eq!(host.verify_session(&SESSION, s), refused, "{i} {j}");
                }
            }
            for length in [0, MIN_SESSION_ID - 1, MAX_SESSION_ID + 1] {
                assert_eq!(
                    host.verify_session(&vec![0; length], good),
                    Err(Error::InvalidParameters)
                );
            }
        }
    }

    #[test]
    fn sha1_and_the_name_of_another_algorithm_are_refused() {
        let (blob, pair) = rsa();
        let mut raw = vec![0; pair.public_modulus_len()];
        pair.sign(&RSA_PKCS1_SHA256, &SystemRandom::new(), &SESSION, &mut raw)
            .unwrap();
        let host = HostKey::parse(&blob).unwrap();
        for name in ["ssh-rsa", "rsa-sha2-512", "ssh-ed25519", ""] {
            assert_eq!(
                host.verify_session(&SESSION, &signature(name, &raw)),
                Err(Error::InvalidSignature),
                "{name}"
            );
        }
    }

    #[test]
    fn a_blob_that_is_not_exactly_one_key_is_refused() {
        let (blob, _) = hosts().swap_remove(0);
        let mut longer = blob.clone();
        longer.push(0);
        for bad in [&[][..], &blob[..blob.len() - 1], &longer, &[0xff; 64]] {
            assert!(HostKey::parse(bad).is_err());
        }
        // A certificate is not a key: its authority is not what the vault keeps.
        let mut certificate = Vec::new();
        string(&mut certificate, b"ssh-ed25519-cert-v01@openssh.com");
        string(&mut certificate, &[7; 32]);
        string(&mut certificate, &[8; 32]);
        assert!(HostKey::parse(&certificate).is_err());
        assert!(HostKey::parse(&vec![0; MAX_BLOB + 1]).is_err());
    }

    #[test]
    fn the_fingerprint_and_the_line_are_those_of_openssh() {
        // `ssh-keygen -lf` on this public key.
        const LINE: &str =
            "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIEv+MDS2eFhTkuoRSmHFOh+ZMmTUc3+ziStBQLUrtjgB";
        const PRINT: &str = "SHA256:hSFsPsubHyOzRDdfnPoaHgF5HWoyei1kkYl0ijKNEQU";
        let key = PublicKey::from_openssh(LINE).unwrap();
        let blob = key.to_bytes().unwrap();
        assert_eq!(HostKey::parse(&blob).unwrap().fingerprint(), PRINT);
        assert_eq!(public_key_line(&blob).unwrap(), LINE);
        assert!(public_key_line(b"x").is_err());
        let file = key_file(SshKeyType::EcdsaP384, None);
        let user = SshKeyFile::parse(&file).unwrap();
        assert!(public_key_line(user.public_blob())
            .unwrap()
            .starts_with("ecdsa-sha2-nistp384 AAAA"));
    }
}
