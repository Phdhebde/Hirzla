#![allow(clippy::unwrap_used)]
use super::*;

fn args(a: &[&str]) -> Vec<OsString> {
    a.iter().map(OsString::from).collect()
}

#[cfg(unix)]
#[test]
fn parses_every_option() {
    let o = parse_args(args(&[
        "--socket",
        "/tmp/x/core.sock",
        "--vault",
        "/tmp/v.hirzla",
        "--log",
        "/tmp/core.log",
        "--allow-exe",
        "/a",
        "--allow-exe",
        "/b",
        "--allow-browser-exe",
        "/c",
        "--auto-lock",
        "5",
    ]))
    .unwrap();
    assert_eq!(o.endpoint.display(), "/tmp/x/core.sock");
    assert_eq!(o.vault, PathBuf::from("/tmp/v.hirzla"));
    assert_eq!(o.allow.unwrap().len(), 2);
    assert_eq!(o.allow_browser.unwrap(), vec![PathBuf::from("/c")]);
    assert_eq!(o.auto_lock, Some(Duration::from_secs(5)));
    assert!(o.hornn.is_none());
    assert_eq!(o.client_signatures, SignatureMode::default_for_build());
}

#[test]
fn parses_the_client_signature_options() {
    let o = parse_args(args(&[
        "--vault",
        "v",
        "--client-signatures",
        "required",
        "--client-manifest",
        "m",
    ]));
    if release::DELIVERY_BUILD {
        // Delivery build, every system: the manifest is read at its default path only.
        assert!(o.is_err());
    } else {
        let o = o.unwrap();
        assert_eq!(o.client_signatures, SignatureMode::Required);
        assert_eq!(o.client_manifest, Some(PathBuf::from("m")));
    }
    assert!(parse_args(args(&["--vault", "v", "--client-signatures", "maybe"])).is_err());
    let off = parse_args(args(&["--vault", "v", "--client-signatures", "off"]));
    let key = parse_args(args(&["--vault", "v", "--publisher-key", "k"]));
    if release::DELIVERY_BUILD {
        // Cannot be disabled, and only compiled keys count.
        assert!(off.is_err());
        assert!(key.is_err());
    } else {
        assert_eq!(off.unwrap().client_signatures, SignatureMode::Off);
        assert_eq!(key.unwrap().publisher_key, Some(PathBuf::from("k")));
    }
}

/// The decision behind `--client-manifest`, both ways, whatever this build is: refused
/// when overrides are not allowed (delivery builds), without reading the value.
#[test]
fn client_manifest_override_decision() {
    assert_eq!(
        client_manifest_option(true, || Ok(OsString::from("m"))),
        Ok(PathBuf::from("m"))
    );
    assert!(client_manifest_option(true, || Err("no value".to_owned())).is_err());
    let refused = client_manifest_option(false, || -> Result<OsString, String> {
        unreachable!("the value of a refused option is not read")
    });
    assert!(refused.unwrap_err().contains("livraison"));
}

/// A genuine manifest of another version than the core's: the core refuses to start, and
/// says why.
#[cfg(not(feature = "signature-systeme"))]
#[test]
fn manifest_of_another_version_stops_the_core() {
    use crate::release::update::entry_for;
    use crate::release::{current_platform, sign, Kind, Manifest, Version};
    use hirzla_crypto::sign::PublisherSigningKey;

    let dir = tempfile::tempdir().unwrap();
    let key = PublisherSigningKey::generate().unwrap();
    let name = format!("hirzla{}", std::env::consts::EXE_SUFFIX);
    let client = dir.path().join(&name);
    std::fs::write(&client, b"client").unwrap();
    let own = Version::current();
    let manifest = Manifest {
        version: Version {
            patch: own.patch + 1,
            ..own
        },
        platform: current_platform(),
        files: vec![entry_for(&name, &client, true).unwrap()],
    };
    let path = dir.path().join(release::CLIENT_MANIFEST_FILE);
    std::fs::write(&path, sign(Kind::ClientManifest, &manifest, &key).unwrap()).unwrap();
    let pub_key = dir.path().join("editeur.pub");
    std::fs::write(&pub_key, key.verifying_key().as_bytes()).unwrap();
    let mut o = parse_args(args(&["--vault", "v"])).unwrap();
    o.client_signatures = SignatureMode::Required;
    o.publisher_key = Some(pub_key);
    o.client_manifest = Some(path);
    let err = client_signatures(&o, &dir.path().join("hirzla-core")).unwrap_err();
    if !codesign::FIXED_MANIFEST_PATH {
        assert!(err.contains(&format!("version {own}")), "{err}");
    }
}

/// A core that must check signatures but cannot refuses to start: no manifest (kind
/// `manifeste`, every system), unsigned test binary (kind `systeme`).
#[test]
fn required_signatures_fail_closed() {
    let dir = tempfile::tempdir().unwrap();
    let mut o = parse_args(args(&["--vault", "v"])).unwrap();
    o.client_signatures = SignatureMode::Required;
    o.client_manifest = Some(dir.path().join("absent.manifest"));
    assert!(client_signatures(&o, &dir.path().join("hirzla-core")).is_err());
    o.client_signatures = SignatureMode::Off;
    assert_eq!(
        client_signatures(&o, &dir.path().join("hirzla-core"))
            .unwrap()
            .mode(),
        SignatureMode::Off
    );
}

#[test]
fn parses_the_agent_profile() {
    let o = parse_args(args(&[
        "--vault",
        "v",
        "--hornn-issuer",
        "000102030405060708090a0b0c0d0e0f",
        "--hornn-key",
        "hornn.key",
    ]))
    .unwrap();
    let (issuer, key) = o.hornn.unwrap();
    assert_eq!(issuer[15], 15);
    assert_eq!(key, PathBuf::from("hornn.key"));
    assert!(parse_args(args(&["--vault", "v", "--hornn-issuer", "00"])).is_err());
    assert!(parse_args(args(&["--vault", "v", "--hornn-key", "k"])).is_err());
    assert!(parse_args(args(&[
        "--vault",
        "v",
        "--hornn-key",
        "k",
        "--hornn-issuer",
        "zz0102030405060708090a0b0c0d0e0f"
    ]))
    .is_err());
    assert!(load_hornn([0; 16], &PathBuf::from("/nonexistent/hornn.key")).is_err());
}

/// `--vault-id` (`docs/api-locale.md` § 25.3): the core of one registered vault. Without
/// an endpoint it listens on the endpoint of that vault; an endpoint given wins.
#[test]
fn parses_the_vault_identifier() {
    let hex = "000102030405060708090a0b0c0d0e0f";
    let mut id = [0u8; 16];
    for (i, b) in id.iter_mut().enumerate() {
        *b = u8::try_from(i).unwrap();
    }
    let plain = parse_args(args(&["--vault", "v"])).unwrap();
    assert_eq!(plain.vault_id, None);
    let o = parse_args(args(&["--vault", "v", "--vault-id", hex])).unwrap();
    assert_eq!(o.vault_id, Some(id));
    // The environment may name an endpoint (`HIRZLA_SOCKET`), as for any core.
    if std::env::var_os("HIRZLA_SOCKET").is_none() {
        assert_eq!(o.endpoint, Endpoint::for_vault(&id).unwrap());
        assert_ne!(o.endpoint, plain.endpoint);
        assert_eq!(plain.endpoint, Endpoint::default_for_user().unwrap());
    }
    let given = Endpoint::for_vault(&[0xee; 16]).unwrap();
    let o = parse_args(args(&[
        "--vault-id",
        hex,
        "--socket",
        &given.display(),
        "--vault",
        "v",
    ]))
    .unwrap();
    assert_eq!((o.endpoint, o.vault_id), (given, Some(id)));
    for bad in ["", "00", "zz0102030405060708090a0b0c0d0e0f", &hex[..31]] {
        assert!(parse_args(args(&["--vault", "v", "--vault-id", bad])).is_err());
    }
    assert!(parse_args(args(&["--vault", "v", "--vault-id"])).is_err());
}
/// `--provisional` (`docs/api-locale.md` § 25.9): told where to listen and where to
/// create, never for a vault that already has an identifier.
#[test]
fn parses_the_provisional_option() {
    let ep = Endpoint::provisional().unwrap().display();
    assert!(!parse_args(args(&["--vault", "v"])).unwrap().provisional);
    let o = parse_args(args(&["--socket", &ep, "--vault", "v", "--provisional"])).unwrap();
    assert!(o.provisional);
    assert_eq!(o.vault_id, None);
    assert_eq!(o.endpoint.display(), ep);
    let hex = "000102030405060708090a0b0c0d0e0f";
    assert!(parse_args(args(&[
        "--socket",
        &ep,
        "--vault",
        "v",
        "--provisional",
        "--vault-id",
        hex
    ]))
    .is_err());
    // The environment may name an endpoint or a vault, as for any core.
    if std::env::var_os("HIRZLA_SOCKET").is_none() {
        assert!(parse_args(args(&["--vault", "v", "--provisional"])).is_err());
    }
    if std::env::var_os("HIRZLA_VAULT").is_none() {
        assert!(parse_args(args(&["--socket", &ep, "--provisional"])).is_err());
    }
}

/// `VaultInfo` for the browser profile (§ 25.4): the vault identifier only.
#[test]
fn the_browser_profile_learns_the_vault_identifier_only() {
    let info = crate::proto::VaultInfo {
        vault_id: [7; 16],
        mode: Some(crate::proto::VaultMode::Server),
        server: Some("hirzla://serveur.example:8443".to_owned()),
    };
    let full = for_profile(ClientProfile::Full, Ok(Reply::VaultInfo(info.clone())));
    assert!(matches!(full, Ok(Reply::VaultInfo(i)) if i == info));
    let reduced = crate::proto::VaultInfo {
        vault_id: [7; 16],
        mode: None,
        server: None,
    };
    let seen = for_profile(ClientProfile::Browser, Ok(Reply::VaultInfo(info)));
    assert!(matches!(seen, Ok(Reply::VaultInfo(i)) if i == reduced));
    // Other replies and refusals pass unchanged.
    assert!(matches!(
        for_profile(ClientProfile::Browser, Ok(Reply::Done)),
        Ok(Reply::Done)
    ));
}

#[test]
fn refuses_bad_arguments() {
    assert!(parse_args(args(&["--nope"])).is_err());
    assert!(parse_args(args(&["--auto-lock", "0", "--vault", "v"])).is_err());
    assert!(parse_args(args(&["--auto-lock", "x", "--vault", "v"])).is_err());
    assert!(parse_args(args(&["--vault"])).is_err());
    assert!(parse_args(args(&["--socket", "relative", "--vault", "v"])).is_err());
}
