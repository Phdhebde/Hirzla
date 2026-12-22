#![allow(clippy::unwrap_used)]
use super::*;
use crate::release::update::entry_for;
use crate::release::{sign, Kind, Version};
use hirzla_crypto::sign::PublisherSigningKey;

const EXE: &str = std::env::consts::EXE_SUFFIX;

fn peer(exe: PathBuf) -> PeerIdentity {
    PeerIdentity {
        same_user: true,
        pid: Some(std::process::id()),
        executable: Some(exe),
        executable_hidden: false,
    }
}

/// A signed client manifest for `platform` holding `entries` (sorted here: with `.exe`,
/// `hirzla-core.exe` comes before `hirzla.exe`).
fn manifest_file_for(
    dir: &Path,
    key: &PublisherSigningKey,
    platform: String,
    entries: Vec<FileEntry>,
) -> PathBuf {
    manifest_file_of(dir, key, Version::current(), platform, entries)
}

/// [`manifest_file_for`] for `version`.
fn manifest_file_of(
    dir: &Path,
    key: &PublisherSigningKey,
    version: Version,
    platform: String,
    mut entries: Vec<FileEntry>,
) -> PathBuf {
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    let m = Manifest {
        version,
        platform,
        files: entries,
    };
    let bytes = sign(Kind::ClientManifest, &m, key).unwrap();
    let p = dir.join(release::CLIENT_MANIFEST_FILE);
    std::fs::write(&p, bytes).unwrap();
    p
}

fn manifest_file(dir: &Path, key: &PublisherSigningKey, entries: Vec<FileEntry>) -> PathBuf {
    manifest_file_for(dir, key, release::current_platform(), entries)
}

/// The core as the client sees it: on Linux, hardened, its executable hidden by the
/// kernel; on Windows and macOS, its executable named by the system.
fn core_peer(core: &Path) -> PeerIdentity {
    if cfg!(target_os = "linux") {
        PeerIdentity {
            same_user: true,
            pid: Some(1),
            executable: None,
            executable_hidden: true,
        }
    } else {
        peer(core.to_path_buf())
    }
}

/// The manifest policy, whatever kind this build was compiled with.
fn client_setup(
    mode: SignatureMode,
    manifest: &Path,
    keys: &PublisherKeys,
) -> Result<ClientSignatures, SetupError> {
    Check::setup(SignatureKind::Manifest, mode, manifest, keys).map(ClientSignatures)
}

fn core_setup(
    mode: SignatureMode,
    manifest: &Path,
    keys: &PublisherKeys,
) -> Result<CoreSignature, SetupError> {
    Check::setup(SignatureKind::Manifest, mode, manifest, keys).map(CoreSignature)
}

#[test]
fn off_accepts_without_looking() {
    let s = ClientSignatures::setup(
        SignatureMode::Off,
        Path::new("/nonexistent"),
        &PublisherKeys::new(vec![]),
    )
    .unwrap();
    assert_eq!(s.mode(), SignatureMode::Off);
    assert_eq!(s.check(&peer(PathBuf::from("/nonexistent"))), Ok(()));
}

#[test]
fn core_signature_off_accepts_without_looking() {
    let s = CoreSignature::setup(
        SignatureMode::Off,
        Path::new("/nonexistent"),
        &PublisherKeys::new(vec![]),
    )
    .unwrap();
    assert_eq!(s.mode(), SignatureMode::Off);
    let p = PathBuf::from("/nonexistent");
    assert_eq!(s.check(&peer(p.clone()), &p), Ok(()));
    // A development build checks nothing.
    if !release::DELIVERY_BUILD {
        assert_eq!(
            CoreSignature::for_build(&p).unwrap().mode(),
            SignatureMode::Off
        );
    }
}

/// ADR 0063 § 1: the manifest unless `signature-systeme` is compiled in; the manifest is
/// checkable on the three systems; the system kind fails closed where the system offers
/// no publisher signature, and on an executable not signed by a publisher.
#[test]
fn signature_kind_is_fixed_at_compile_time() {
    if cfg!(feature = "signature-systeme") {
        assert_eq!(SIGNATURE_KIND, SignatureKind::System);
    } else {
        assert_eq!(SIGNATURE_KIND, SignatureKind::Manifest);
    }
    assert_eq!(SignatureKind::Manifest.name(), "manifeste");
    assert_eq!(SignatureKind::System.name(), "systeme");
    const { assert!(MANIFEST_SUPPORTED) };
    let keys = PublisherKeys::new(vec![]);
    let system = Check::setup(
        SignatureKind::System,
        SignatureMode::Required,
        Path::new("/nonexistent"),
        &keys,
    )
    .err();
    if platform::CODE_SIGNATURE_SUPPORTED {
        // The test executable is at most ad hoc signed, never by a publisher.
        assert_eq!(system, Some(SetupError::CoreNotSigned));
    } else {
        assert_eq!(system, Some(SetupError::Unsupported));
    }
    // The manifest kind never looks at the system signature: without a key it refuses
    // to start, whatever signs this executable.
    assert_eq!(
        Check::setup(
            SignatureKind::Manifest,
            SignatureMode::Required,
            Path::new("/nonexistent"),
            &keys,
        )
        .err(),
        Some(SetupError::NoPublisherKey)
    );
}

/// All systems, the client's side (ADR 0055): the installed core is accepted; a core
/// absent from the manifest, modified, or unreadable is refused.
#[test]
fn client_checks_the_core_against_the_manifest() {
    let dir = tempfile::tempdir().unwrap();
    let core_name = format!("{CORE_EXECUTABLE}{EXE}");
    let core = dir.path().join(&core_name);
    std::fs::write(&core, b"the published core").unwrap();
    let key = PublisherSigningKey::generate().unwrap();
    let keys = PublisherKeys::new(vec![key.verifying_key().clone()]);
    let good = entry_for(&core_name, &core, true).unwrap();
    let path = manifest_file(dir.path(), &key, vec![good]);
    let s = core_setup(SignatureMode::Required, &path, &keys).unwrap();
    assert_eq!(s.mode(), SignatureMode::Required);
    let seen = core_peer(&core);
    assert_eq!(s.check(&seen, &core), Ok(()));
    // The installed core replaced by another program.
    std::fs::write(&core, b"a substituted core").unwrap();
    assert_eq!(
        s.check(&seen, &core),
        Err(ServerRefusal::SignatureNotAccepted)
    );
    // Removed.
    std::fs::remove_file(&core).unwrap();
    assert_eq!(s.check(&seen, &core), Err(ServerRefusal::UnknownPeer));
    std::fs::write(&core, b"the published core").unwrap();
    // Windows, macOS: a core whose executable the system does not name is refused.
    if !cfg!(target_os = "linux") {
        let mut unnamed = core_peer(&core);
        unnamed.executable = None;
        assert_eq!(s.check(&unnamed, &core), Err(ServerRefusal::UnknownPeer));
        let mut no_pid = core_peer(&core);
        no_pid.pid = None;
        assert_eq!(s.check(&no_pid, &core), Err(ServerRefusal::UnknownPeer));
    }
    // A manifest that names no core.
    let client_name = format!("hirzla{EXE}");
    let client = dir.path().join(&client_name);
    std::fs::write(&client, b"client").unwrap();
    let path = manifest_file(
        dir.path(),
        &key,
        vec![entry_for(&client_name, &client, true).unwrap()],
    );
    let s = core_setup(SignatureMode::Required, &path, &keys).unwrap();
    assert_eq!(
        s.check(&seen, &core),
        Err(ServerRefusal::SignatureNotAccepted)
    );
    // A visible running process is hashed (through /proc on Linux, by its path
    // elsewhere): this test binary is not the core of the manifest.
    let me = std::env::current_exe().unwrap();
    let visible = peer(me.clone());
    let path = manifest_file(
        dir.path(),
        &key,
        vec![
            entry_for(&core_name, &core, true).unwrap(),
            entry_for(&client_name, &client, true).unwrap(),
        ],
    );
    let s = core_setup(SignatureMode::Required, &path, &keys).unwrap();
    assert_eq!(s.check(&seen, &core), Ok(()));
    assert_eq!(
        s.check(&visible, &core),
        Err(ServerRefusal::SignatureNotAccepted)
    );
    // Another publisher's manifest is refused at setup: the client talks to no core.
    let other = PublisherSigningKey::generate().unwrap();
    let path = manifest_file(
        dir.path(),
        &other,
        vec![entry_for(&core_name, &core, true).unwrap()],
    );
    assert_eq!(
        core_setup(SignatureMode::Required, &path, &keys).err(),
        Some(SetupError::Manifest(ReleaseError::Signature))
    );
}

/// A genuine manifest of an older or a newer version is refused, by the core and by the
/// clients alike: they only trust the manifest of their own version.
#[test]
fn manifest_of_another_version_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let key = PublisherSigningKey::generate().unwrap();
    let keys = PublisherKeys::new(vec![key.verifying_key().clone()]);
    let core_name = format!("{CORE_EXECUTABLE}{EXE}");
    let core = dir.path().join(&core_name);
    std::fs::write(&core, b"the published core").unwrap();
    let entries = || vec![entry_for(&core_name, &core, true).unwrap()];
    let own = Version::current();
    // The product is at 1.0.0 or later (release-version.py), so 0.9.9 is older.
    let older = Version {
        major: 0,
        minor: 9,
        patch: 9,
    };
    assert!(older < own);
    let newer = Version {
        patch: own.patch + 1,
        ..own
    };
    let platform = release::current_platform;
    for other in [older, newer] {
        let path = manifest_file_of(dir.path(), &key, other, platform(), entries());
        assert_eq!(
            client_setup(SignatureMode::Required, &path, &keys).err(),
            Some(SetupError::ManifestVersion)
        );
        assert_eq!(
            core_setup(SignatureMode::Required, &path, &keys).err(),
            Some(SetupError::ManifestVersion)
        );
    }
    // The manifest of this very version is accepted.
    let path = manifest_file_of(dir.path(), &key, own, platform(), entries());
    assert!(client_setup(SignatureMode::Required, &path, &keys).is_ok());
    assert!(core_setup(SignatureMode::Required, &path, &keys).is_ok());
    // Off checks nothing, the version neither.
    let path = manifest_file_of(dir.path(), &key, newer, platform(), entries());
    assert!(client_setup(SignatureMode::Off, &path, &keys).is_ok());
}

/// The client manifest cannot be chosen at run time in a delivery build, on any system.
#[test]
fn manifest_override_only_in_development_builds() {
    assert_eq!(MANIFEST_OVERRIDE_ALLOWED, !release::DELIVERY_BUILD);
    // Where the manifest location is fixed, no override is possible either.
    const { assert!(!(FIXED_MANIFEST_PATH && MANIFEST_OVERRIDE_ALLOWED)) };
}

/// ADR 0065: the manifest lives next to the core, except in a macOS delivery build.
#[test]
fn manifest_location_per_build() {
    let core = Path::new("/opt/hirzla/hirzla-core");
    let p = default_manifest_path(core);
    let fixed = cfg!(target_os = "macos") && release::DELIVERY_BUILD;
    assert_eq!(FIXED_MANIFEST_PATH, fixed);
    if fixed {
        assert_eq!(p, PathBuf::from(MACOS_MANIFEST_PATH));
    } else {
        assert_eq!(
            p,
            Path::new("/opt/hirzla").join(release::CLIENT_MANIFEST_FILE)
        );
    }
    assert!(MACOS_MANIFEST_PATH.starts_with('/'));
    assert!(MACOS_MANIFEST_PATH.ends_with(release::CLIENT_MANIFEST_FILE));
}

/// ADR 0065: only an entry owned by root and writable by root alone is protected.
#[test]
fn root_protection_rule() {
    // Accepted: root's, written by root only, whatever the read and execute bits.
    assert!(root_protected(0, 0o100_644));
    assert!(root_protected(0, 0o040_755));
    assert!(root_protected(0, 0o600));
    assert!(root_protected(0, 0o444));
    // Writable by the group (admin, staff…) or by everyone.
    assert!(!root_protected(0, 0o664));
    assert!(!root_protected(0, 0o646));
    assert!(!root_protected(0, 0o666));
    assert!(!root_protected(0, 0o041_777));
    assert!(!root_protected(0, 0o040_775));
    // Owned by another account, even read only.
    assert!(!root_protected(501, 0o644));
    assert!(!root_protected(501, 0o444));
    assert!(!root_protected(1, 0o600));
    assert!(!root_protected(u32::MAX, 0o644));
}

/// ADR 0065, on a real file system: the files this test can make are refused (not root's,
/// or below the temporary directory, which others may write); a relative path, a link, a
/// missing file and a directory are refused; a system file installed by root is accepted
/// where the system has one.
#[cfg(unix)]
#[test]
fn open_root_protected_fails_closed() {
    use std::os::unix::fs::{symlink, MetadataExt, PermissionsExt};

    assert_eq!(
        open_root_protected(Path::new("relative/hirzla-clients.manifest")).err(),
        Some(SetupError::ManifestNotProtected)
    );
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(release::CLIENT_MANIFEST_FILE);
    std::fs::write(&file, b"manifest").unwrap();
    let chmod = |p: &Path, mode| {
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    // A sound file in a directory that everyone may write, as root too.
    chmod(dir.path(), 0o777);
    chmod(&file, 0o644);
    assert_eq!(
        open_root_protected(&file).err(),
        Some(SetupError::ManifestNotProtected)
    );
    // A file that everyone may write, in a private directory.
    chmod(dir.path(), 0o700);
    chmod(&file, 0o666);
    assert_eq!(
        open_root_protected(&file).err(),
        Some(SetupError::ManifestNotProtected)
    );
    let link = dir.path().join("link");
    symlink(&file, &link).unwrap();
    assert_eq!(
        open_root_protected(&link).err(),
        Some(SetupError::ManifestNotProtected)
    );
    assert!(open_root_protected(Path::new("/")).is_err());
    assert_eq!(
        open_root_protected(Path::new("/hirzla-absent-manifest")).err(),
        Some(SetupError::Manifest(ReleaseError::Io))
    );
    // A file root installed, in directories only root can write, is accepted. Skipped
    // where the system has none (container, unusual layout).
    let installed = Path::new("/etc/passwd");
    let protected = installed
        .ancestors()
        .skip(1)
        .all(|p| std::fs::metadata(p).is_ok_and(|m| root_protected(m.uid(), m.mode())))
        && std::fs::symlink_metadata(installed)
            .is_ok_and(|m| m.file_type().is_file() && root_protected(m.uid(), m.mode()));
    if protected {
        assert!(open_root_protected(installed).is_ok());
    }
}

#[test]
fn matches_entry_refuses_a_modified_file() {
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("hirzla");
    std::fs::write(&exe, b"original executable").unwrap();
    let entry = entry_for("hirzla", &exe, true).unwrap();
    assert!(matches_entry(std::fs::File::open(&exe).unwrap(), &entry));
    // Same size, one byte changed.
    std::fs::write(&exe, b"original executablf").unwrap();
    assert!(!matches_entry(std::fs::File::open(&exe).unwrap(), &entry));
    // Appended bytes.
    std::fs::write(&exe, b"original executable!").unwrap();
    assert!(!matches_entry(std::fs::File::open(&exe).unwrap(), &entry));
    // Truncated.
    std::fs::write(&exe, b"original").unwrap();
    assert!(!matches_entry(std::fs::File::open(&exe).unwrap(), &entry));
}

/// All systems: the running test process, presented as `hirzla` (a copy of the test
/// executable under that name), is accepted; a manifest with another hash for it (a
/// modified executable), a tampered manifest, a manifest for another platform and a
/// manifest signed by another publisher are refused.
#[test]
fn manifest_check_end_to_end() {
    let me = std::env::current_exe().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let key = PublisherSigningKey::generate().unwrap();
    let keys = PublisherKeys::new(vec![key.verifying_key().clone()]);

    // The test binary's name is not an allowed client name: copy it as `hirzla` and
    // present the process under that name.
    let name = format!("hirzla{EXE}");
    let copy = dir.path().join(&name);
    std::fs::copy(&me, &copy).unwrap();
    let good = entry_for(&name, &copy, true).unwrap();
    let path = manifest_file(dir.path(), &key, vec![good.clone()]);
    let s = client_setup(SignatureMode::Required, &path, &keys).unwrap();
    assert_eq!(s.mode(), SignatureMode::Required);
    assert_eq!(s.check(&peer(copy.clone())), Ok(()));
    // An executable whose name is not in the manifest.
    assert_eq!(
        s.check(&peer(me.clone())),
        Err(Refusal::SignatureNotAccepted)
    );
    // Unknown process, unknown executable.
    let mut unknown = peer(copy.clone());
    unknown.pid = None;
    assert_eq!(s.check(&unknown), Err(Refusal::UnknownPeer));
    let mut unnamed = peer(copy.clone());
    unnamed.executable = None;
    assert_eq!(s.check(&unnamed), Err(Refusal::UnknownPeer));

    // Modified executable: the manifest holds another hash.
    let mut modified = good.clone();
    modified.sha384[0] ^= 1;
    let path = manifest_file(dir.path(), &key, vec![modified]);
    let s = client_setup(SignatureMode::Required, &path, &keys).unwrap();
    assert_eq!(
        s.check(&peer(copy.clone())),
        Err(Refusal::SignatureNotAccepted)
    );

    // Tampered manifest: one byte of the signed manifest changed.
    let path = manifest_file(dir.path(), &key, vec![good.clone()]);
    let mut bytes = std::fs::read(&path).unwrap();
    bytes[20] ^= 1;
    std::fs::write(&path, &bytes).unwrap();
    assert!(matches!(
        client_setup(SignatureMode::Required, &path, &keys),
        Err(SetupError::Manifest(_))
    ));

    // A genuine manifest of another platform.
    let elsewhere = if cfg!(windows) {
        "linux-x86_64"
    } else {
        "freebsd-x86_64"
    };
    let path = manifest_file_for(
        dir.path(),
        &key,
        elsewhere.to_owned(),
        vec![entry_for("hirzla", &copy, true).unwrap()],
    );
    assert_eq!(
        client_setup(SignatureMode::Required, &path, &keys).err(),
        Some(SetupError::Manifest(ReleaseError::Platform))
    );

    // Signed by another publisher.
    let other = PublisherSigningKey::generate().unwrap();
    let path = manifest_file(dir.path(), &other, vec![good.clone()]);
    assert_eq!(
        client_setup(SignatureMode::Required, &path, &keys).err(),
        Some(SetupError::Manifest(ReleaseError::Signature))
    );

    // No key, no manifest: the core refuses to start.
    assert_eq!(
        client_setup(SignatureMode::Required, &path, &PublisherKeys::new(vec![])).err(),
        Some(SetupError::NoPublisherKey)
    );
    assert_eq!(
        client_setup(SignatureMode::Required, &dir.path().join("absent"), &keys).err(),
        Some(SetupError::Manifest(ReleaseError::Io))
    );

    // What is hashed. Linux: the inode the process runs, so rewriting the file at the
    // path it was launched from changes nothing. Windows and macOS: the file at the path
    // the system names, so a replaced file is refused, and a removed one unknown.
    let path = manifest_file(dir.path(), &key, vec![good]);
    let s = client_setup(SignatureMode::Required, &path, &keys).unwrap();
    std::fs::write(&copy, b"replaced after launch").unwrap();
    let replaced = s.check(&peer(copy.clone()));
    std::fs::remove_file(&copy).unwrap();
    let removed = s.check(&peer(copy.clone()));
    if cfg!(target_os = "linux") {
        assert_eq!(replaced, Ok(()));
        assert_eq!(removed, Ok(()));
    } else {
        assert_eq!(replaced, Err(Refusal::SignatureNotAccepted));
        assert_eq!(removed, Err(Refusal::UnknownPeer));
    }
}
