//! Signatures checked by independent implementations, every refusal of an authentication
//! request, encrypted files, and files written by the `ssh-keygen` of the system.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use aws_lc_rs::signature::{UnparsedPublicKey, ED25519};
use ssh_key::public::KeyData;
use ssh_key::PublicKey;

use super::test_keys::{key_file, string, Request};
use super::*;

const TYPES: [SshKeyType; 3] = [
    SshKeyType::Ed25519,
    SshKeyType::EcdsaP256,
    SshKeyType::EcdsaP384,
];
const SESSION: [u8; 32] = [0x5a; 32];
const HOST: &[u8] = b"cle d'hote de test";
const TARGET: AuthTarget<'static> = AuthTarget {
    session_id: &SESSION,
    host_key: HOST,
};

/// Checks `signature` over `data`: ECDSA by RustCrypto, never by the library that signed.
fn verify(public_blob: &[u8], data: &[u8], signature: &[u8]) -> bool {
    let signature = Signature::try_from(signature).unwrap();
    let fixed = |size: usize| {
        let mut r = signature.as_bytes();
        let mut out = Vec::new();
        for _ in 0..2 {
            let n = Mpint::decode(&mut r).unwrap();
            let n = n.as_positive_bytes().unwrap();
            out.extend(std::iter::repeat_n(0, size - n.len()));
            out.extend_from_slice(n);
        }
        out
    };
    match PublicKey::from_bytes(public_blob).unwrap().key_data() {
        KeyData::Ed25519(k) => UnparsedPublicKey::new(&ED25519, k.0)
            .verify(data, signature.as_bytes())
            .is_ok(),
        KeyData::Ecdsa(k) if k.curve() == EcdsaCurve::NistP256 => {
            use p256::ecdsa::{signature::Verifier, Signature, VerifyingKey};
            VerifyingKey::from_sec1_bytes(k.as_sec1_bytes())
                .unwrap()
                .verify(data, &Signature::from_slice(&fixed(32)).unwrap())
                .is_ok()
        }
        KeyData::Ecdsa(k) => {
            use p384::ecdsa::{signature::Verifier, Signature, VerifyingKey};
            VerifyingKey::from_sec1_bytes(k.as_sec1_bytes())
                .unwrap()
                .verify(data, &Signature::from_slice(&fixed(48)).unwrap())
                .is_ok()
        }
        _ => panic!("unexpected key"),
    }
}

#[test]
fn every_type_signs_both_forms_of_request() {
    for t in TYPES {
        let key = SshKeyFile::parse(&key_file(t, None)).unwrap();
        assert_eq!(key.key_type(), t);
        assert!(!key.is_encrypted());
        for host in [None, Some(HOST)] {
            let data = Request::new(t, key.public_blob(), &SESSION, host).encode();
            let s = key.sign_auth_request(None, &TARGET, &data).unwrap();
            assert!(verify(key.public_blob(), &data, &s), "{t:?}");
            let mut other = data.clone();
            other[40] ^= 1;
            assert!(!verify(key.public_blob(), &other, &s), "{t:?}");
        }
    }
}

#[test]
fn anything_but_the_expected_request_is_refused() {
    for t in TYPES {
        let key = SshKeyFile::parse(&key_file(t, None)).unwrap();
        let other = SshKeyFile::parse(&key_file(t, None)).unwrap();
        let blob = key.public_blob();
        let good = Request::new(t, blob, &SESSION, Some(HOST));
        let plain = Request::new(t, blob, &SESSION, None);
        let trailing = [good.encode(), vec![0]].concat();
        let truncated = good.encode()[..good.encode().len() - 1].to_vec();
        let mut sshsig = b"SSHSIG".to_vec();
        string(&mut sshsig, b"git");
        let mut not_text = Vec::new();
        string(&mut not_text, &SESSION);
        not_text.push(USERAUTH_REQUEST);
        string(&mut not_text, &[0xff, 0xfe]);
        let end = plain.encode();
        not_text.extend_from_slice(&end[4 + 32 + 1 + 4 + 5..]);
        let long = vec![0; MAX_AUTH_REQUEST + 1];
        let cases: Vec<(&str, Vec<u8>)> = vec![
            ("empty", Vec::new()),
            ("arbitrary bytes", b"tree 0123\nauthor x\n".to_vec()),
            ("SSHSIG", sshsig),
            ("too long", long),
            ("trailing byte", trailing),
            ("truncated", truncated),
            ("user name that is not text", not_text),
            (
                "other session",
                Request {
                    session: &[1; 32],
                    ..good.clone()
                }
                .encode(),
            ),
            (
                "other message",
                Request {
                    message: 51,
                    ..good.clone()
                }
                .encode(),
            ),
            (
                "other service",
                Request {
                    service: b"ssh-userauth",
                    ..good.clone()
                }
                .encode(),
            ),
            (
                "other method",
                Request {
                    method: b"hostbased",
                    ..good.clone()
                }
                .encode(),
            ),
            (
                "no signature",
                Request {
                    signed: 0,
                    ..good.clone()
                }
                .encode(),
            ),
            (
                "odd boolean",
                Request {
                    signed: 2,
                    ..good.clone()
                }
                .encode(),
            ),
            (
                "other algorithm",
                Request {
                    algorithm: b"ssh-rsa",
                    ..good.clone()
                }
                .encode(),
            ),
            (
                "certificate",
                Request {
                    algorithm: b"ssh-ed25519-cert-v01@openssh.com",
                    ..good.clone()
                }
                .encode(),
            ),
            (
                "other key",
                Request {
                    key: other.public_blob(),
                    ..good.clone()
                }
                .encode(),
            ),
            (
                "other host",
                Request {
                    host_key: Some(b"autre"),
                    ..good.clone()
                }
                .encode(),
            ),
            (
                "host-bound without host",
                Request {
                    host_key: None,
                    ..good.clone()
                }
                .encode(),
            ),
            (
                "host after plain",
                Request {
                    host_key: Some(HOST),
                    ..plain.clone()
                }
                .encode(),
            ),
        ];
        for (what, data) in cases {
            assert_eq!(
                key.sign_auth_request(None, &TARGET, &data).err(),
                Some(Error::InvalidParameters),
                "{what} {t:?}"
            );
        }
    }
}

#[test]
fn the_expected_session_and_host_are_bounded() {
    let t = SshKeyType::Ed25519;
    let key = SshKeyFile::parse(&key_file(t, None)).unwrap();
    for (len, ok) in [(0, false), (19, false), (20, true), (64, true), (65, false)] {
        let session = vec![3; len];
        let data = Request::new(t, key.public_blob(), &session, None).encode();
        let target = AuthTarget {
            session_id: &session,
            host_key: HOST,
        };
        assert_eq!(
            key.sign_auth_request(None, &target, &data).is_ok(),
            ok,
            "{len}"
        );
    }
    let data = Request::new(t, key.public_blob(), &SESSION, Some(b"")).encode();
    let target = AuthTarget {
        session_id: &SESSION,
        host_key: b"",
    };
    assert!(key.sign_auth_request(None, &target, &data).is_err());
}

#[test]
fn an_encrypted_file_needs_its_passphrase() {
    for t in TYPES {
        let key = SshKeyFile::parse(&key_file(t, Some(("phrase", 1)))).unwrap();
        assert!(key.is_encrypted());
        let data = Request::new(t, key.public_blob(), &SESSION, Some(HOST)).encode();
        let s = key
            .sign_auth_request(Some("phrase"), &TARGET, &data)
            .unwrap();
        assert!(verify(key.public_blob(), &data, &s));
        for wrong in [None, Some(""), Some("autre")] {
            assert_eq!(
                key.sign_auth_request(wrong, &TARGET, &data).err(),
                Some(Error::Unseal)
            );
        }
    }
}

/// The bound is checked before the derivation, on a count patched into a real file.
#[test]
fn a_file_with_too_many_rounds_is_refused_at_once() {
    use ssh_key::LineEnding;
    let file = key_file(SshKeyType::Ed25519, Some(("phrase", 1)));
    let mut raw = PrivateKey::from_openssh(&*file)
        .unwrap()
        .to_bytes()
        .unwrap();
    // The options of the KDF: a 16-byte salt of 7, then the number of rounds.
    let at = raw.windows(16).position(|w| w == [7; 16]).unwrap() + 16;
    raw[at..at + 4].copy_from_slice(&u32::MAX.to_be_bytes());
    let patched = PrivateKey::from_bytes(&raw)
        .unwrap()
        .to_openssh(LineEnding::LF)
        .unwrap();
    let key = SshKeyFile::parse(patched.as_bytes()).unwrap();
    let data = Request::new(SshKeyType::Ed25519, key.public_blob(), &SESSION, None).encode();
    assert_eq!(
        key.sign_auth_request(Some("phrase"), &TARGET, &data).err(),
        Some(Error::InvalidKey)
    );
}

#[test]
fn a_file_that_is_not_a_key_is_refused() {
    let good = key_file(SshKeyType::Ed25519, None);
    let cut = &good[..good.len() / 2];
    let long = vec![b'a'; MAX_KEY_FILE + 1];
    for bad in [&b""[..], b"-----BEGIN OPENSSH PRIVATE KEY-----", cut, &long] {
        assert_eq!(SshKeyFile::parse(bad).err(), Some(Error::InvalidEncoding));
    }
}

/// Files written by OpenSSH itself: types accepted, encrypted or not, and types refused.
/// Without `ssh-keygen`, skipped on a developer machine and failed in CI.
#[test]
fn files_of_the_system_ssh_keygen() {
    use std::process::{Command, Stdio};
    let dir = std::env::temp_dir().join(format!("hirzla-ssh-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let generate = |name: &str, args: &[&str], passphrase: &str| {
        let path = dir.join(name);
        let status = Command::new("ssh-keygen")
            .args(["-q", "-a", "2", "-C", "essai", "-N", passphrase])
            .args(args)
            .arg("-f")
            .arg(&path)
            .stdin(Stdio::null())
            .status()
            .ok()?;
        assert!(status.success(), "{name}");
        Some(std::fs::read(path).unwrap())
    };
    let mut found = true;
    for (t, args) in [
        (SshKeyType::Ed25519, &["-t", "ed25519"][..]),
        (SshKeyType::EcdsaP256, &["-t", "ecdsa", "-b", "256"]),
        (SshKeyType::EcdsaP384, &["-t", "ecdsa", "-b", "384"]),
    ] {
        for passphrase in ["", "phrase"] {
            let Some(file) = generate(&format!("{}{passphrase}", t.name()), args, passphrase)
            else {
                found = false;
                continue;
            };
            let key = match SshKeyFile::parse(&file) {
                Ok(k) => k,
                // One unencrypted ECDSA key in 256 has a scalar `ssh-key` does not read.
                Err(_) if t != SshKeyType::Ed25519 => continue,
                Err(e) => panic!("{t:?}: {e}"),
            };
            assert_eq!(
                (key.key_type(), key.is_encrypted()),
                (t, !passphrase.is_empty())
            );
            let data = Request::new(t, key.public_blob(), &SESSION, Some(HOST)).encode();
            match key.sign_auth_request(Some(passphrase), &TARGET, &data) {
                Ok(s) => assert!(verify(key.public_blob(), &data, &s)),
                Err(Error::Unseal) if t != SshKeyType::Ed25519 => {}
                Err(e) => panic!("{t:?}: {e}"),
            }
        }
    }
    for (name, args) in [
        ("rsa", &["-t", "rsa", "-b", "2048"][..]),
        ("p521", &["-t", "ecdsa", "-b", "521"]),
    ] {
        if let Some(file) = generate(name, args, "") {
            let refused = SshKeyFile::parse(&file).err();
            // `ssh-key` does not read a P-521 scalar shorter than the curve, and says so first.
            assert!(
                refused == Some(Error::UnsupportedSuite)
                    || (name == "p521" && refused == Some(Error::InvalidEncoding)),
                "{name}: {refused:?}"
            );
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(found || std::env::var_os("CI").is_none(), "no ssh-keygen");
}
