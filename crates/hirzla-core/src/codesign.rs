//! Signature of the core's clients (ADR 0042, 0063; `docs/api-locale.md` § 3.1), checked on
//! top of the allow list of paths.
//!
//! How a required signature is checked is fixed when the build is compiled, never guessed at
//! run time ([`SIGNATURE_KIND`], ADR 0063 § 1):
//!
//! - **manifest** (default of every build): the client's executable must match the client
//!   manifest signed by the hybrid publisher key, on Linux, Windows and macOS alike. It is
//!   installed next to the core, except in a macOS delivery build, which reads it at the
//!   fixed path [`MACOS_MANIFEST_PATH`], outside `Hirzla.app` and writable by root only
//!   (ADR 0065). A core built this way ignores any system signature;
//! - **system** (Cargo feature `signature-systeme`, only for a publisher holding an
//!   Authenticode certificate or an Apple Developer ID): the client must be signed by the same
//!   publisher as the core, in the sense of the operating system (Windows and macOS only).
//!
//! The same check runs the other way ([`CoreSignature`], ADR 0055): before it sends a
//! request, a client checks the core with the same kind of signature.

use std::io::Read;
use std::path::{Path, PathBuf};

use hirzla_crypto::util::{constant_time_eq, Sha384};
use hirzla_keystore::platform;

use crate::auth::{ServerRefusal, CORE_EXECUTABLE};
use crate::events::Refusal;
use crate::release::{self, FileEntry, Manifest, PublisherKeys, ReleaseError, Version};
use crate::transport::PeerIdentity;

/// Whether client signatures are checked (`--client-signatures`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignatureMode {
    /// Paths only (development builds, by default).
    Off,
    /// Paths and signatures (delivery builds, always).
    Required,
}

impl SignatureMode {
    /// The default of this build: required in a delivery build, off otherwise.
    #[must_use]
    pub fn default_for_build() -> SignatureMode {
        if release::DELIVERY_BUILD {
            SignatureMode::Required
        } else {
            SignatureMode::Off
        }
    }
}

/// What a required signature is checked against (ADR 0063 § 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignatureKind {
    /// The client manifest signed by the hybrid publisher key (`manifeste`).
    Manifest,
    /// The publisher signature of the operating system: Authenticode, Apple code signing
    /// (`systeme`).
    System,
}

impl SignatureKind {
    /// Its name in the core's log and in the documentation.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            SignatureKind::Manifest => "manifeste",
            SignatureKind::System => "systeme",
        }
    }
}

/// The kind of signature of this build, fixed at compile time: [`SignatureKind::System`]
/// with the Cargo feature `signature-systeme`, [`SignatureKind::Manifest`] otherwise. The core
/// and its clients must be compiled with the same kind.
pub const SIGNATURE_KIND: SignatureKind = if cfg!(feature = "signature-systeme") {
    SignatureKind::System
} else {
    SignatureKind::Manifest
};

/// Whether this system can hash the executable of a running process for a manifest check:
/// `/proc/<pid>/exe` on Linux, the path named by `QueryFullProcessImageNameW` (Windows) or
/// `proc_pidpath` (macOS).
pub const MANIFEST_SUPPORTED: bool = cfg!(any(target_os = "linux", windows, target_os = "macos"));

/// Why the signature check could not be set up. The core then refuses to start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SetupError {
    /// The core's own system signature could not be established (kind `systeme`).
    #[error("the core is not signed")]
    CoreNotSigned,
    /// The client manifest is missing or refused (kind `manifeste`).
    #[error("client manifest refused: {0}")]
    Manifest(ReleaseError),
    /// The client manifest, or a directory above it, could be changed by another account
    /// than root (macOS delivery builds, ADR 0065).
    #[error("client manifest not protected")]
    ManifestNotProtected,
    /// The client manifest is genuine but made for another version than this build
    /// ([`Version::current`]): an older manifest would name older executables, a newer one
    /// executables this build does not know.
    #[error("client manifest of another version")]
    ManifestVersion,
    /// No publisher key to verify the manifest.
    #[error("no publisher key")]
    NoPublisherKey,
    /// This system cannot check the kind of signature of this build: kind `systeme` outside
    /// Windows and macOS, kind `manifeste` outside Linux, Windows and macOS.
    #[error("unsupported system")]
    Unsupported,
}

#[derive(Debug, Clone)]
enum Check {
    Off,
    /// Same publisher as the core, in the sense of the system (kind `systeme`).
    Publisher(platform::CodeSigner),
    /// Hash in the signed client manifest (kind `manifeste`).
    Manifest(Manifest),
}

impl Check {
    fn setup(
        kind: SignatureKind,
        mode: SignatureMode,
        manifest: &Path,
        keys: &PublisherKeys,
    ) -> Result<Check, SetupError> {
        if mode == SignatureMode::Off {
            return Ok(Check::Off);
        }
        match kind {
            SignatureKind::System => {
                if !platform::CODE_SIGNATURE_SUPPORTED {
                    return Err(SetupError::Unsupported);
                }
                platform::own_code_signer()
                    .map(Check::Publisher)
                    .map_err(|_| SetupError::CoreNotSigned)
            }
            SignatureKind::Manifest => {
                if !MANIFEST_SUPPORTED {
                    return Err(SetupError::Unsupported);
                }
                if keys.is_empty() {
                    return Err(SetupError::NoPublisherKey);
                }
                let m = load_manifest(manifest, keys)?;
                // A manifest of another platform describes other executables: refused whole.
                if m.platform != release::current_platform() {
                    return Err(SetupError::Manifest(ReleaseError::Platform));
                }
                // So does a manifest of another version, genuine as it may be: the core and its
                // clients only trust the manifest of their own version.
                if m.version != Version::current() {
                    return Err(SetupError::ManifestVersion);
                }
                Ok(Check::Manifest(m))
            }
        }
    }

    fn mode(&self) -> SignatureMode {
        match self {
            Check::Off => SignatureMode::Off,
            _ => SignatureMode::Required,
        }
    }
}

/// The file hashed for the running process `pid`, whose executable the system names
/// `executable`. On Linux, the inode the process runs (`/proc/<pid>/exe`), not the path,
/// which may have been replaced since. On Windows and macOS, the path the system reports
/// (`QueryFullProcessImageNameW`, `proc_pidpath`): a replacement of the file between the
/// launch and this read is a residual risk (`docs/cible-de-securite.md`), narrowed by the
/// installation directory being writable by an administrator only and, on Windows, by the
/// lock the system keeps on the image of a running process.
fn running_executable(pid: u32, executable: &Path) -> PathBuf {
    if cfg!(target_os = "linux") {
        PathBuf::from(format!("/proc/{pid}/exe"))
    } else {
        executable.to_path_buf()
    }
}

/// The client signature policy of a running core.
#[derive(Debug, Clone)]
pub struct ClientSignatures(Check);

/// Where a macOS delivery build reads the client manifest (ADR 0065): outside `Hirzla.app`,
/// whose seal would otherwise have to cover it, in a directory that only root can write,
/// installed there by the `.pkg` installer (`docs/livraison.md` § 3).
pub const MACOS_MANIFEST_PATH: &str = "/Library/Application Support/Hirzla/hirzla-clients.manifest";

/// Whether this build reads the client manifest at the fixed path [`MACOS_MANIFEST_PATH`],
/// and only once it is checked as protected by root ([`open_root_protected`]): macOS
/// delivery builds (ADR 0065). Every other build reads it next to the core.
pub const FIXED_MANIFEST_PATH: bool = cfg!(target_os = "macos") && release::DELIVERY_BUILD;

/// Whether the core accepts another client manifest than [`default_manifest_path`]
/// (`--client-manifest`): development builds only. A delivery build, on every system, reads
/// the manifest at its default path only, so that whoever starts the core cannot choose it
/// (an older genuine manifest, for example).
pub const MANIFEST_OVERRIDE_ALLOWED: bool = !release::DELIVERY_BUILD;

/// Where the client manifest of the core at `core_executable` is installed: next to it
/// (`docs/livraison.md` § 7), except in a macOS delivery build, at [`MACOS_MANIFEST_PATH`]
/// ([`FIXED_MANIFEST_PATH`], ADR 0065).
#[must_use]
pub fn default_manifest_path(core_executable: &Path) -> PathBuf {
    if FIXED_MANIFEST_PATH {
        return PathBuf::from(MACOS_MANIFEST_PATH);
    }
    core_executable
        .parent()
        .unwrap_or(Path::new("."))
        .join(release::CLIENT_MANIFEST_FILE)
}

/// Reads and verifies the client manifest at `path`: checked as protected by root first in
/// a macOS delivery build ([`FIXED_MANIFEST_PATH`]), read as it is elsewhere.
fn load_manifest(path: &Path, keys: &PublisherKeys) -> Result<Manifest, SetupError> {
    #[cfg(target_os = "macos")]
    if FIXED_MANIFEST_PATH {
        let file = open_root_protected(path)?;
        return release::read_client_manifest(file, keys).map_err(SetupError::Manifest);
    }
    release::load_client_manifest(path, keys).map_err(SetupError::Manifest)
}

/// Whether a file or directory owned by `uid`, with permission bits `mode`, can be changed
/// by root only: owned by root (uid 0) and writable neither by its group nor by others
/// (ADR 0065). The rule of OpenSSH's `StrictModes`, on the owner and the write bits.
#[must_use]
pub fn root_protected(uid: u32, mode: u32) -> bool {
    uid == 0 && mode & 0o022 == 0
}

/// Opens `path` if it is a regular file that only root can change, in directories that only
/// root can change, up to `/` ([`root_protected`] on each; ADR 0065). The file is checked
/// once opened, so the file read is the file checked; a symbolic link is refused. Every
/// refusal fails closed.
///
/// # Errors
/// [`SetupError::Manifest`] with [`ReleaseError::Io`] when the file or a directory cannot be
/// read; [`SetupError::ManifestNotProtected`] when one of them could be changed by another
/// account, or the path is relative, a link or not a regular file.
#[cfg(unix)]
pub fn open_root_protected(path: &Path) -> Result<std::fs::File, SetupError> {
    use std::os::unix::fs::MetadataExt;

    const IO: SetupError = SetupError::Manifest(ReleaseError::Io);
    if !path.is_absolute() {
        return Err(SetupError::ManifestNotProtected);
    }
    // Every directory above the file, up to `/`: once each of them is root's, no other
    // account can swap an entry below it.
    for dir in path.ancestors().skip(1) {
        let m = std::fs::metadata(dir).map_err(|_| IO)?;
        if !m.is_dir() || !root_protected(m.uid(), m.mode()) {
            return Err(SetupError::ManifestNotProtected);
        }
    }
    let link = std::fs::symlink_metadata(path).map_err(|_| IO)?;
    if !link.file_type().is_file() {
        return Err(SetupError::ManifestNotProtected);
    }
    let file = std::fs::File::open(path).map_err(|_| IO)?;
    let m = file.metadata().map_err(|_| IO)?;
    if !m.is_file()
        || m.dev() != link.dev()
        || m.ino() != link.ino()
        || !root_protected(m.uid(), m.mode())
    {
        return Err(SetupError::ManifestNotProtected);
    }
    Ok(file)
}

impl ClientSignatures {
    /// No signature check.
    #[must_use]
    pub fn off() -> ClientSignatures {
        ClientSignatures(Check::Off)
    }

    /// Sets up the policy of this build ([`SIGNATURE_KIND`]) for `mode`: verifies the client
    /// manifest at `manifest` with `keys` (kind `manifeste`), or establishes the core's own
    /// system publisher (kind `systeme`; `manifest` and `keys` are then unused).
    ///
    /// # Errors
    /// [`SetupError`]: the core must then refuse to start.
    pub fn setup(
        mode: SignatureMode,
        manifest: &Path,
        keys: &PublisherKeys,
    ) -> Result<ClientSignatures, SetupError> {
        Check::setup(SIGNATURE_KIND, mode, manifest, keys).map(ClientSignatures)
    }

    /// Whether signatures are checked.
    #[must_use]
    pub fn mode(&self) -> SignatureMode {
        self.0.mode()
    }

    /// The verdict on a client already accepted by its path.
    ///
    /// # Errors
    /// [`Refusal::SignatureNotAccepted`], or [`Refusal::UnknownPeer`] if the process or its
    /// executable is unknown.
    pub fn check(&self, peer: &PeerIdentity) -> Result<(), Refusal> {
        let check = match &self.0 {
            Check::Off => return Ok(()),
            other => other,
        };
        let exe = peer.executable.as_deref().ok_or(Refusal::UnknownPeer)?;
        let pid = peer.pid.ok_or(Refusal::UnknownPeer)?;
        match check {
            Check::Off => Ok(()),
            Check::Publisher(core) => match platform::process_code_signer(pid, exe) {
                Ok(client) if client == *core => Ok(()),
                _ => Err(Refusal::SignatureNotAccepted),
            },
            Check::Manifest(manifest) => {
                let name = exe
                    .file_name()
                    .and_then(|n| n.to_str())
                    .ok_or(Refusal::SignatureNotAccepted)?;
                let entry = manifest.file(name).ok_or(Refusal::SignatureNotAccepted)?;
                let file = std::fs::File::open(running_executable(pid, exe))
                    .map_err(|_| Refusal::UnknownPeer)?;
                if matches_entry(file, entry) {
                    Ok(())
                } else {
                    Err(Refusal::SignatureNotAccepted)
                }
            }
        }
    }
}

/// The signature policy of a client toward its core (ADR 0055): the mirror of
/// [`ClientSignatures`], set up the same way.
#[derive(Debug, Clone)]
pub struct CoreSignature(Check);

impl CoreSignature {
    /// No signature check (development builds).
    #[must_use]
    pub fn off() -> CoreSignature {
        CoreSignature(Check::Off)
    }

    /// Sets up the policy of this build ([`SIGNATURE_KIND`]) for `mode`: the client manifest
    /// at `manifest`, verified with `keys` (kind `manifeste`), or the client's own system
    /// publisher, which the core must share (kind `systeme`).
    ///
    /// # Errors
    /// [`SetupError`]: the client must then refuse to talk to any core.
    pub fn setup(
        mode: SignatureMode,
        manifest: &Path,
        keys: &PublisherKeys,
    ) -> Result<CoreSignature, SetupError> {
        Check::setup(SIGNATURE_KIND, mode, manifest, keys).map(CoreSignature)
    }

    /// The policy of this build for the core at `expected_core`: required in a delivery build
    /// (compiled publisher keys, manifest at [`default_manifest_path`]), off otherwise.
    ///
    /// # Errors
    /// [`SetupError`].
    pub fn for_build(expected_core: &Path) -> Result<CoreSignature, SetupError> {
        let mode = SignatureMode::default_for_build();
        if mode == SignatureMode::Off {
            return Ok(CoreSignature::off());
        }
        let keys = PublisherKeys::compiled().map_err(|_| SetupError::NoPublisherKey)?;
        CoreSignature::setup(mode, &default_manifest_path(expected_core), &keys)
    }

    /// Whether signatures are checked.
    #[must_use]
    pub fn mode(&self) -> SignatureMode {
        self.0.mode()
    }

    /// The verdict on the core behind the endpoint, already accepted by its user and path.
    ///
    /// Kind `manifeste`: on Linux, a hardened core is not dumpable and the kernel hides its
    /// executable from the client: the file hashed is then `expected_core`, the installed
    /// core whose path [`crate::auth::check_server`] could not compare either; a core that
    /// shows its executable is hashed through `/proc/<pid>/exe`, the inode it runs. On
    /// Windows and macOS, the file hashed is the executable the system names for the core's
    /// process, which [`crate::auth::check_server`] has already compared with
    /// `expected_core`.
    ///
    /// # Errors
    /// [`ServerRefusal::SignatureNotAccepted`], or [`ServerRefusal::UnknownPeer`] when the
    /// core's process or executable cannot be read.
    pub fn check(&self, peer: &PeerIdentity, expected_core: &Path) -> Result<(), ServerRefusal> {
        match &self.0 {
            Check::Off => Ok(()),
            Check::Publisher(own) => {
                let exe = peer
                    .executable
                    .as_deref()
                    .ok_or(ServerRefusal::UnknownPeer)?;
                let pid = peer.pid.ok_or(ServerRefusal::UnknownPeer)?;
                match platform::process_code_signer(pid, exe) {
                    Ok(core) if core == *own => Ok(()),
                    _ => Err(ServerRefusal::SignatureNotAccepted),
                }
            }
            Check::Manifest(manifest) => {
                let name = format!("{CORE_EXECUTABLE}{}", std::env::consts::EXE_SUFFIX);
                let entry = manifest
                    .file(&name)
                    .ok_or(ServerRefusal::SignatureNotAccepted)?;
                let running = if cfg!(target_os = "linux") {
                    match (peer.pid, peer.executable_hidden) {
                        (Some(pid), false) => PathBuf::from(format!("/proc/{pid}/exe")),
                        _ => expected_core.to_path_buf(),
                    }
                } else {
                    let exe = peer
                        .executable
                        .as_deref()
                        .ok_or(ServerRefusal::UnknownPeer)?;
                    let pid = peer.pid.ok_or(ServerRefusal::UnknownPeer)?;
                    running_executable(pid, exe)
                };
                let file = std::fs::File::open(&running).map_err(|_| ServerRefusal::UnknownPeer)?;
                if matches_entry(file, entry) {
                    Ok(())
                } else {
                    Err(ServerRefusal::SignatureNotAccepted)
                }
            }
        }
    }
}

/// Whether `content` has exactly the size and SHA-384 of `entry` (compared in constant
/// time).
#[must_use]
pub fn matches_entry(mut content: impl Read, entry: &FileEntry) -> bool {
    let mut h = Sha384::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut size: u64 = 0;
    loop {
        match content.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                size = size.saturating_add(n as u64);
                if size > entry.size {
                    return false;
                }
                h.update(&buf[..n]);
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return false,
        }
    }
    size == entry.size && constant_time_eq(&h.finish(), &entry.sha384)
}

#[cfg(test)]
mod tests;
