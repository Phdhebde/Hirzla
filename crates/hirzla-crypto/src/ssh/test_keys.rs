//! OpenSSH key files and authentication requests generated for the tests: no private key is
//! ever written in the repository.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::missing_panics_doc)]

use aws_lc_rs::encoding::{AsBigEndian, EcPrivateKeyBin};
use aws_lc_rs::signature::{EcdsaKeyPair, Ed25519KeyPair, KeyPair};
use ssh_encoding::{Decode, Encode};
use ssh_key::private::{Ed25519Keypair, Ed25519PrivateKey, KeypairData};
use ssh_key::public::Ed25519PublicKey;
use ssh_key::{Cipher, Kdf, LineEnding, Mpint, PrivateKey};
use zeroize::Zeroizing;

use super::{
    SshKeyType, ECDSA_P256_SHA256_FIXED_SIGNING, ECDSA_P384_SHA384_FIXED_SIGNING, METHOD,
    METHOD_HOSTBOUND, USERAUTH_REQUEST,
};

/// Appends an SSH `string`.
pub fn string(out: &mut Vec<u8>, bytes: &[u8]) {
    bytes.encode(out).unwrap();
}

fn ecdsa(key_type: SshKeyType) -> KeypairData {
    let (algorithm, curve) = match key_type {
        SshKeyType::EcdsaP256 => (&ECDSA_P256_SHA256_FIXED_SIGNING, "nistp256"),
        _ => (&ECDSA_P384_SHA384_FIXED_SIGNING, "nistp384"),
    };
    let pair = EcdsaKeyPair::generate(algorithm).unwrap();
    let d: EcPrivateKeyBin<'_> = pair.private_key().as_be_bytes().unwrap();
    // `ssh-key` 0.6.7 does not read a scalar OpenSSH shortened: draw again (1 key in 256).
    if d.as_ref().first() == Some(&0) {
        return ecdsa(key_type);
    }
    let mut wire = Vec::new();
    string(&mut wire, key_type.name().as_bytes());
    string(&mut wire, curve.as_bytes());
    string(&mut wire, pair.public_key().as_ref());
    Mpint::from_positive_bytes(d.as_ref())
        .unwrap()
        .encode(&mut wire)
        .unwrap();
    KeypairData::decode(&mut wire.as_slice()).unwrap()
}

/// A new key file, encrypted when `passphrase` is given with its number of derivation rounds.
#[must_use]
pub fn key_file(key_type: SshKeyType, passphrase: Option<(&str, u32)>) -> Zeroizing<Vec<u8>> {
    let data = match key_type {
        SshKeyType::Ed25519 => {
            let pair = Ed25519KeyPair::generate().unwrap();
            let seed = pair.seed().unwrap().as_be_bytes().unwrap();
            KeypairData::Ed25519(Ed25519Keypair {
                public: Ed25519PublicKey(pair.public_key().as_ref().try_into().unwrap()),
                private: Ed25519PrivateKey::from_bytes(seed.as_ref().try_into().unwrap()),
            })
        }
        _ => ecdsa(key_type),
    };
    let mut key = PrivateKey::new(data, "essai").unwrap();
    if let Some((p, rounds)) = passphrase {
        let kdf = Kdf::Bcrypt {
            salt: vec![7; 16],
            rounds,
        };
        key = key.encrypt_with(Cipher::Aes256Ctr, kdf, 1, p).unwrap();
    }
    Zeroizing::new(key.to_openssh(LineEnding::LF).unwrap().as_bytes().to_vec())
}

/// The host whose private key is `file` signs `session`: its public key and the signature, in the
/// SSH wire format. What a server does during the key exchange, never what Hirzla does.
#[must_use]
pub fn host_signature(file: &[u8], session: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let key = super::SshKeyFile::parse(file).unwrap();
    let signature = super::sign(key.key_type, key.key.key_data(), session).unwrap();
    (key.public_blob, signature)
}

/// The parts of an authentication request, each of which a test can falsify.
#[derive(Clone)]
pub struct Request<'a> {
    /// Session identifier.
    pub session: &'a [u8],
    /// Message number.
    pub message: u8,
    /// Service.
    pub service: &'a [u8],
    /// Method.
    pub method: &'a [u8],
    /// Whether a signature follows.
    pub signed: u8,
    /// Algorithm name.
    pub algorithm: &'a [u8],
    /// Public key.
    pub key: &'a [u8],
    /// Host key, for the host-bound method.
    pub host_key: Option<&'a [u8]>,
}

impl<'a> Request<'a> {
    /// The request OpenSSH would sign, host-bound when `host_key` is given.
    #[must_use]
    pub fn new(
        key_type: SshKeyType,
        key: &'a [u8],
        session: &'a [u8],
        host_key: Option<&'a [u8]>,
    ) -> Request<'a> {
        Request {
            session,
            message: USERAUTH_REQUEST,
            service: b"ssh-connection",
            method: if host_key.is_some() {
                METHOD_HOSTBOUND
            } else {
                METHOD
            },
            signed: 1,
            algorithm: key_type.name().as_bytes(),
            key,
            host_key,
        }
    }

    /// Its bytes.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        string(&mut out, self.session);
        out.push(self.message);
        string(&mut out, b"admin");
        string(&mut out, self.service);
        string(&mut out, self.method);
        out.push(self.signed);
        string(&mut out, self.algorithm);
        string(&mut out, self.key);
        if let Some(h) = self.host_key {
            string(&mut out, h);
        }
        out
    }
}
