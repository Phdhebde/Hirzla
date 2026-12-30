//! SSH user keys for the core (ADR 0109, ADR 0010): reading an OpenSSH private key file and
//! signing one SSH user authentication request with it.
//!
//! These are **interoperability mechanisms**, outside the post-quantum perimeter: the server
//! chooses the algorithm (`docs/crypto.md`, « Mécanismes d'interopérabilité »). Only Ed25519
//! (RFC 8709) and ECDSA P-256 and P-384 (RFC 5656) are used.
//!
//! Nothing cryptographic is written here: `ssh-key` reads and decrypts the file and encodes
//! the SSH wire types, `aws-lc-rs` signs. **There is no function that signs arbitrary bytes**:
//! [`SshKeyFile::sign_auth_request`] first checks that the data is a public key user
//! authentication request for this key, this session and this host.
//!
//! [`host`] checks the other side: the signature by which a host proves a session is its own.

use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{
    EcdsaKeyPair, EcdsaSigningAlgorithm, Ed25519KeyPair, ECDSA_P256_SHA256_FIXED_SIGNING,
    ECDSA_P384_SHA384_FIXED_SIGNING,
};
use ssh_encoding::{Decode, Encode, Reader};
use ssh_key::private::KeypairData;
use ssh_key::{Algorithm, EcdsaCurve, Kdf, Mpint, PrivateKey, PublicKey, Signature};

use crate::Error;

/// Largest private key file accepted, in bytes (the vault's field 20).
pub const MAX_KEY_FILE: usize = 64 * 1024;
/// Largest authentication request accepted, in bytes. It holds a session identifier, a user
/// name, two public keys and fixed names.
pub const MAX_AUTH_REQUEST: usize = 32 * 1024;
/// Shortest session identifier: the shortest exchange hash of SSH (SHA-1).
pub const MIN_SESSION_ID: usize = 20;
/// Longest session identifier: the longest exchange hash of SSH (SHA-512).
pub const MAX_SESSION_ID: usize = 64;
/// Most `bcrypt-pbkdf` rounds accepted. The file chooses the number (`ssh-keygen -a`): without
/// a bound, a crafted file would keep the core busy for hours.
pub const MAX_KDF_ROUNDS: u32 = 1024;

/// `SSH_MSG_USERAUTH_REQUEST` (RFC 4252 § 5).
const USERAUTH_REQUEST: u8 = 50;
/// The only service a signature opens.
const SERVICE: &[u8] = b"ssh-connection";
/// Public key authentication (RFC 4252 § 7).
const METHOD: &[u8] = b"publickey";
/// The same with the host key inside the signed data (OpenSSH `PROTOCOL` § 3.2): what OpenSSH
/// 8.9 and later send to each other.
const METHOD_HOSTBOUND: &[u8] = b"publickey-hostbound-v00@openssh.com";

/// A type of SSH key Hirzla signs with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SshKeyType {
    /// `ssh-ed25519`.
    Ed25519,
    /// `ecdsa-sha2-nistp256`.
    EcdsaP256,
    /// `ecdsa-sha2-nistp384`.
    EcdsaP384,
}

impl SshKeyType {
    /// The SSH algorithm name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            SshKeyType::Ed25519 => "ssh-ed25519",
            SshKeyType::EcdsaP256 => "ecdsa-sha2-nistp256",
            SshKeyType::EcdsaP384 => "ecdsa-sha2-nistp384",
        }
    }

    fn of(algorithm: &Algorithm) -> Option<SshKeyType> {
        match algorithm {
            Algorithm::Ed25519 => Some(SshKeyType::Ed25519),
            Algorithm::Ecdsa {
                curve: EcdsaCurve::NistP256,
            } => Some(SshKeyType::EcdsaP256),
            Algorithm::Ecdsa {
                curve: EcdsaCurve::NistP384,
            } => Some(SshKeyType::EcdsaP384),
            _ => None,
        }
    }

    /// Whether the key reaches the size the ANSSI recommends (notice of 18 December 2026,
    /// ADR 0109 § 9): curves of 384 bits at least.
    #[must_use]
    pub fn reaches_anssi_threshold(self) -> bool {
        self == SshKeyType::EcdsaP384
    }
}

/// An OpenSSH private key file, read but not decrypted. No `Debug`; the private half is
/// erased when dropped.
pub struct SshKeyFile {
    key: PrivateKey,
    key_type: SshKeyType,
    public_blob: Vec<u8>,
}

impl SshKeyFile {
    /// Reads a file as OpenSSH writes it (`openssh-key-v1`), encrypted or not.
    ///
    /// # Errors
    /// [`Error::InvalidEncoding`] for a file that cannot be read; [`Error::UnsupportedSuite`]
    /// for a key of another type (RSA, P-521, DSA, security keys).
    pub fn parse(file: &[u8]) -> Result<SshKeyFile, Error> {
        if file.len() > MAX_KEY_FILE {
            return Err(Error::InvalidEncoding);
        }
        let key = PrivateKey::from_openssh(file).map_err(|_| Error::InvalidEncoding)?;
        let key_type = SshKeyType::of(&key.algorithm()).ok_or(Error::UnsupportedSuite)?;
        let public_blob = key
            .public_key()
            .to_bytes()
            .map_err(|_| Error::InvalidEncoding)?;
        Ok(SshKeyFile {
            key,
            key_type,
            public_blob,
        })
    }

    /// Its type.
    #[must_use]
    pub fn key_type(&self) -> SshKeyType {
        self.key_type
    }

    /// The public key in the SSH wire format (RFC 4253 § 6.6), as an agent announces it.
    #[must_use]
    pub fn public_blob(&self) -> &[u8] {
        &self.public_blob
    }

    /// Whether a passphrase protects the private key.
    #[must_use]
    pub fn is_encrypted(&self) -> bool {
        self.key.is_encrypted()
    }

    /// Checks `request`, then signs it. Returns the signature in the SSH wire format
    /// (algorithm name, then signature). `passphrase` is only used for an encrypted file.
    ///
    /// # Errors
    /// [`Error::InvalidParameters`] when `request` is not exactly what `expected` describes
    /// (the key is then not even decrypted); [`Error::Unseal`] for a missing or wrong
    /// passphrase; [`Error::InvalidKey`] for a key whose halves disagree or whose number of
    /// derivation rounds exceeds [`MAX_KDF_ROUNDS`]; [`Error::Internal`].
    pub fn sign_auth_request(
        &self,
        passphrase: Option<&str>,
        expected: &AuthTarget<'_>,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        check_auth_request(self.key_type, &self.public_blob, expected, request)?;
        if !self.is_encrypted() {
            return sign(self.key_type, self.key.key_data(), request);
        }
        match self.key.kdf() {
            Kdf::Bcrypt { rounds, .. } if *rounds <= MAX_KDF_ROUNDS => {}
            _ => return Err(Error::InvalidKey),
        }
        let opened = self
            .key
            .decrypt(passphrase.ok_or(Error::Unseal)?)
            .map_err(|_| Error::Unseal)?;
        sign(self.key_type, opened.key_data(), request)
    }
}

/// The session a signature is for, as `session-bind@openssh.com` gave it to the agent.
#[derive(Debug, Clone, Copy)]
pub struct AuthTarget<'a> {
    /// Session identifier (the first exchange hash).
    pub session_id: &'a [u8],
    /// Host key, in the SSH wire format.
    pub host_key: &'a [u8],
}

impl AuthTarget<'_> {
    /// Whether `request` is what [`SshKeyFile::sign_auth_request`] signs for this target with the
    /// key `public_blob`. The agent asks the user nothing about anything else.
    #[must_use]
    pub fn accepts(&self, public_blob: &[u8], request: &[u8]) -> bool {
        PublicKey::from_bytes(public_blob)
            .ok()
            .and_then(|k| SshKeyType::of(&k.algorithm()))
            .is_some_and(|t| check_auth_request(t, public_blob, self, request).is_ok())
    }
}

/// Reads one SSH `string` and compares it with `want` (public data).
fn expect_string(reader: &mut &[u8], want: &[u8]) -> Result<(), Error> {
    let got = Vec::<u8>::decode(reader).map_err(|_| Error::InvalidParameters)?;
    if got == want {
        Ok(())
    } else {
        Err(Error::InvalidParameters)
    }
}

fn expect_byte(reader: &mut &[u8], want: u8) -> Result<(), Error> {
    match u8::decode(reader) {
        Ok(b) if b == want => Ok(()),
        _ => Err(Error::InvalidParameters),
    }
}

/// Checks that `request` is the data to sign of a public key authentication (RFC 4252 § 7) by
/// the key `public_blob`, in the session and to the host of `expected`, and nothing more.
fn check_auth_request(
    key_type: SshKeyType,
    public_blob: &[u8],
    expected: &AuthTarget<'_>,
    request: &[u8],
) -> Result<(), Error> {
    if request.len() > MAX_AUTH_REQUEST
        || !(MIN_SESSION_ID..=MAX_SESSION_ID).contains(&expected.session_id.len())
        || expected.host_key.is_empty()
    {
        return Err(Error::InvalidParameters);
    }
    let mut r = request;
    expect_string(&mut r, expected.session_id)?;
    expect_byte(&mut r, USERAUTH_REQUEST)?;
    // The user name is the server's business: any text.
    let user = Vec::<u8>::decode(&mut r).map_err(|_| Error::InvalidParameters)?;
    if std::str::from_utf8(&user).is_err() {
        return Err(Error::InvalidParameters);
    }
    expect_string(&mut r, SERVICE)?;
    let method = Vec::<u8>::decode(&mut r).map_err(|_| Error::InvalidParameters)?;
    let hostbound = match method.as_slice() {
        METHOD => false,
        METHOD_HOSTBOUND => true,
        _ => return Err(Error::InvalidParameters),
    };
    expect_byte(&mut r, 1)?;
    expect_string(&mut r, key_type.name().as_bytes())?;
    expect_string(&mut r, public_blob)?;
    if hostbound {
        expect_string(&mut r, expected.host_key)?;
    }
    if r.is_finished() {
        Ok(())
    } else {
        Err(Error::InvalidParameters)
    }
}

/// Signs with AWS-LC, which also checks that the two halves of the key agree.
fn sign(key_type: SshKeyType, key: &KeypairData, data: &[u8]) -> Result<Vec<u8>, Error> {
    let (algorithm, raw) = match (key_type, key) {
        (SshKeyType::Ed25519, KeypairData::Ed25519(k)) => {
            let pair = Ed25519KeyPair::from_seed_and_public_key(k.private.as_ref(), &k.public.0)
                .map_err(|_| Error::InvalidKey)?;
            (Algorithm::Ed25519, pair.sign(data).as_ref().to_vec())
        }
        (SshKeyType::EcdsaP256, KeypairData::Ecdsa(k)) => (
            k.algorithm(),
            ecdsa(
                &ECDSA_P256_SHA256_FIXED_SIGNING,
                k.private_key_bytes(),
                k.public_key_bytes(),
                data,
            )?,
        ),
        (SshKeyType::EcdsaP384, KeypairData::Ecdsa(k)) => (
            k.algorithm(),
            ecdsa(
                &ECDSA_P384_SHA384_FIXED_SIGNING,
                k.private_key_bytes(),
                k.public_key_bytes(),
                data,
            )?,
        ),
        _ => return Err(Error::InvalidKey),
    };
    let signature = Signature::new(algorithm, raw).map_err(|_| Error::Internal)?;
    Vec::try_from(signature).map_err(|_| Error::Internal)
}

/// An ECDSA signature as SSH carries it: `r` then `s`, each an `mpint` (RFC 5656 § 3.1.2).
fn ecdsa(
    algorithm: &'static EcdsaSigningAlgorithm,
    private: &[u8],
    public: &[u8],
    data: &[u8],
) -> Result<Vec<u8>, Error> {
    let pair = EcdsaKeyPair::from_private_key_and_public_key(algorithm, private, public)
        .map_err(|_| Error::InvalidKey)?;
    let fixed = pair
        .sign(&SystemRandom::new(), data)
        .map_err(|_| Error::Internal)?;
    let (r, s) = fixed.as_ref().split_at(fixed.as_ref().len() / 2);
    let mut out = Vec::new();
    for n in [r, s] {
        Mpint::from_positive_bytes(n)
            .and_then(|n| Ok(n.encode(&mut out)?))
            .map_err(|_| Error::Internal)?;
    }
    Ok(out)
}

pub mod host;
#[cfg(any(test, feature = "test-support"))]
pub mod test_keys;
#[cfg(test)]
mod tests;
