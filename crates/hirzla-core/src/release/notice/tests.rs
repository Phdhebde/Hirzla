//! Tests of the release notice (ADR 0094). Keys are generated on the fly.

#![allow(clippy::unwrap_used)]

use hirzla_crypto::sign::PublisherSigningKey;
use proptest::prelude::*;

use super::*;
use crate::release::signed_part;

const DAY: u64 = 24 * 3600 * 1000;
const NOW: u64 = 1_800_000_000_000;

fn key() -> PublisherSigningKey {
    PublisherSigningKey::generate().unwrap()
}

fn keys_of(k: &PublisherSigningKey) -> PublisherKeys {
    PublisherKeys::new(vec![k.verifying_key().clone()])
}

fn installer(name: &str, content: &[u8]) -> Installer {
    Installer {
        name: name.to_owned(),
        size: content.len() as u64,
        sha384: hirzla_crypto::util::sha384(content),
        kind: InstallerKind::from_name(name).unwrap(),
    }
}

fn notice(version: &str) -> Notice {
    Notice {
        version: Version::parse(version).unwrap(),
        platform: "windows-x86_64".to_owned(),
        issued_ms: NOW,
        expires_ms: NOW + 180 * DAY,
        installers: vec![installer("Hirzla_2.3.0_x64_fr-FR.msi", b"msi")],
    }
}

/// Signs without the checks of [`sign_notice`], as a forger with the key would.
fn sign_unchecked(n: &Notice, k: &PublisherSigningKey) -> Vec<u8> {
    let mut out = signed_part(Kind::ReleaseNotice, &n.encode().unwrap()).unwrap();
    out.extend_from_slice(
        k.sign(Kind::ReleaseNotice.domain(), &out)
            .unwrap()
            .as_bytes(),
    );
    out
}

#[test]
fn a_signed_notice_verifies_and_round_trips() {
    let k = key();
    let n = notice("2.3.0");
    let bytes = sign_notice(&n, &k).unwrap();
    assert_eq!(&bytes[..8], b"HIRZLAV\x01");
    assert_eq!(verify_notice(&bytes, &keys_of(&k)).unwrap(), n);
}

#[test]
fn a_notice_of_another_publisher_is_refused() {
    let n = notice("2.3.0");
    let bytes = sign_notice(&n, &key()).unwrap();
    assert_eq!(
        verify_notice(&bytes, &keys_of(&key())),
        Err(ReleaseError::Signature)
    );
    assert_eq!(
        verify_notice(&bytes, &PublisherKeys::new(Vec::new())),
        Err(ReleaseError::NoPublisherKey)
    );
}

#[test]
fn a_package_or_manifest_signature_is_not_a_notice_signature() {
    let k = key();
    let n = notice("2.3.0");
    // Same bytes, signed in the update package domain, header relabelled `V`.
    let mut out = signed_part(Kind::ReleaseNotice, &n.encode().unwrap()).unwrap();
    out.extend_from_slice(
        k.sign(Kind::UpdatePackage.domain(), &out)
            .unwrap()
            .as_bytes(),
    );
    assert_eq!(
        verify_notice(&out, &keys_of(&k)),
        Err(ReleaseError::Signature)
    );
    // A notice is not read as a client manifest.
    let bytes = sign_notice(&n, &k).unwrap();
    assert_eq!(
        crate::release::verify_client_manifest(&bytes, &keys_of(&k)),
        Err(ReleaseError::Malformed)
    );
}

#[test]
fn an_altered_or_extended_notice_is_refused() {
    let k = key();
    let mut bytes = sign_notice(&notice("2.3.0"), &k).unwrap();
    let mut longer = bytes.clone();
    longer.push(0);
    assert_eq!(
        verify_notice(&longer, &keys_of(&k)),
        Err(ReleaseError::Malformed)
    );
    let i = 20;
    bytes[i] ^= 1;
    assert_eq!(
        verify_notice(&bytes, &keys_of(&k)),
        Err(ReleaseError::Signature)
    );
    assert_eq!(
        verify_notice(&vec![0; MAX_NOTICE_FILE + 1], &keys_of(&k)),
        Err(ReleaseError::TooLarge)
    );
}

#[test]
fn malformed_notices_are_refused_even_when_signed() {
    let k = key();
    let cases: Vec<(Notice, ReleaseError)> = vec![
        (
            Notice {
                expires_ms: NOW,
                ..notice("2.3.0")
            },
            ReleaseError::Malformed,
        ),
        (
            Notice {
                expires_ms: NOW + 366 * DAY,
                ..notice("2.3.0")
            },
            ReleaseError::Malformed,
        ),
        (
            Notice {
                installers: Vec::new(),
                ..notice("2.3.0")
            },
            ReleaseError::Malformed,
        ),
        (
            Notice {
                platform: "Windows x86".to_owned(),
                ..notice("2.3.0")
            },
            ReleaseError::Malformed,
        ),
        (
            Notice {
                installers: vec![Installer {
                    kind: InstallerKind::Pkg,
                    ..installer("a.msi", b"x")
                }],
                ..notice("2.3.0")
            },
            ReleaseError::FileName,
        ),
        (
            Notice {
                installers: vec![installer("b.msi", b"x"), installer("a.deb", b"x")],
                ..notice("2.3.0")
            },
            ReleaseError::FileName,
        ),
        (
            Notice {
                installers: vec![installer("a.msi", b"x"), installer("a.msi", b"x")],
                ..notice("2.3.0")
            },
            ReleaseError::FileName,
        ),
        (
            Notice {
                installers: vec![Installer {
                    name: "../a.msi".to_owned(),
                    ..installer("a.msi", b"x")
                }],
                ..notice("2.3.0")
            },
            ReleaseError::FileName,
        ),
        (
            Notice {
                installers: vec![installer("a.msi", b"")],
                ..notice("2.3.0")
            },
            ReleaseError::TooLarge,
        ),
    ];
    for (n, err) in cases {
        assert_eq!(sign_notice(&n, &k), Err(err), "{n:?}");
        let bytes = sign_unchecked(&n, &k);
        assert_eq!(verify_notice(&bytes, &keys_of(&k)), Err(err), "{n:?}");
    }
}

#[test]
fn installer_names_are_flat_and_typed() {
    for good in [
        "Hirzla_2.3.0_x64_fr-FR.msi",
        "Hirzla_2.3.0_aarch64.pkg",
        "a+b.rpm",
    ] {
        assert!(valid_installer_name(good), "{good}");
    }
    for bad in [
        "", ".msi", "-a.msi", "a/b.msi", "a\\b.msi", "a b.msi", "a?.msi", "é.msi",
    ] {
        assert!(!valid_installer_name(bad), "{bad}");
    }
    assert_eq!(InstallerKind::from_name("a.exe"), None);
    assert_eq!(
        InstallerKind::launchable_on("windows"),
        Some(InstallerKind::Msi)
    );
    assert_eq!(
        InstallerKind::launchable_on("macos"),
        Some(InstallerKind::Pkg)
    );
    assert_eq!(InstallerKind::launchable_on("linux"), None);
}

#[test]
fn assessment_refuses_other_platform_expiry_and_replay() {
    let n = notice("2.3.0");
    let v = |s| Version::parse(s).unwrap();
    let p = "windows-x86_64";
    assert_eq!(assess(&n, p, NOW, None, v("2.2.0")), Ok(Assessment::Newer));
    assert_eq!(
        assess(&n, p, NOW, Some(NOW), v("2.3.0")),
        Ok(Assessment::UpToDate)
    );
    assert_eq!(
        assess(&n, p, NOW, None, v("3.0.0")),
        Ok(Assessment::UpToDate)
    );
    assert_eq!(
        assess(&n, "macos-aarch64", NOW, None, v("2.2.0")),
        Err(ReleaseError::Platform)
    );
    assert_eq!(
        assess(&n, p, n.expires_ms, None, v("2.2.0")),
        Err(ReleaseError::Expired)
    );
    assert_eq!(
        assess(&n, p, NOW, Some(NOW + 1), v("2.2.0")),
        Err(ReleaseError::Replayed)
    );
}

#[test]
fn installer_check_needs_exact_size_and_hash() {
    let i = installer("a.msi", b"installer bytes");
    let mut c = InstallerCheck::new(&i);
    c.update(b"installer ").unwrap();
    c.update(b"bytes").unwrap();
    c.finish().unwrap();

    let mut short = InstallerCheck::new(&i);
    short.update(b"installer").unwrap();
    assert_eq!(short.finish(), Err(ReleaseError::Content));

    let mut long = InstallerCheck::new(&i);
    assert_eq!(long.update(b"installer bytes!"), Err(ReleaseError::Content));

    let mut changed = InstallerCheck::new(&i);
    changed.update(b"installer bytez").unwrap();
    assert_eq!(changed.finish(), Err(ReleaseError::Content));
}

proptest! {
    /// Encoding then decoding gives the same notice; any single-byte change of the signed
    /// file is refused.
    #[test]
    fn round_trip_and_tamper(
        major in 0u32..100, minor in 0u32..100, patch in 0u32..100,
        issued in 0u64..4_000_000_000_000, validity in 1u64..=MAX_VALIDITY_MS,
        size in 1u64..=MAX_INSTALLER_SIZE, flip in any::<prop::sample::Index>(),
    ) {
        let n = Notice {
            version: Version { major, minor, patch },
            platform: "linux-x86_64".to_owned(),
            issued_ms: issued,
            expires_ms: issued + validity,
            installers: vec![
                Installer { size, ..installer("Hirzla.deb", b"d") },
                Installer { size, ..installer("Hirzla.rpm", b"r") },
            ],
        };
        prop_assert_eq!(Notice::decode(&n.encode().unwrap()).unwrap(), n.clone());
        let k = key();
        let mut bytes = sign_notice(&n, &k).unwrap();
        prop_assert_eq!(verify_notice(&bytes, &keys_of(&k)).unwrap(), n);
        let i = flip.index(bytes.len());
        bytes[i] ^= 0x40;
        prop_assert!(verify_notice(&bytes, &keys_of(&k)).is_err());
    }
}
