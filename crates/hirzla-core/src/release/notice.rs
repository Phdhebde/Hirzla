//! Release notice (ADR 0094, `docs/livraison.md` § 8.1): what the desktop application reads
//! from a configured update source to learn that a version exists and which installer to
//! fetch.
//!
//! Same envelope as the other publisher documents, kind `V`, domain
//! `hirzla/v1/release-notice`, nothing after the signature. Manifest:
//!
//! ```text
//! {1: [major, minor, patch], 2: platform, 3: issued (ms), 4: expires (ms),
//!  5: [{1: name, 2: size, 3: SHA-384, 4: installer kind}…]}
//! ```
//!
//! This module parses and judges; it does not touch the network. The desktop application
//! fetches the bytes, then calls [`verify_notice`], [`assess`] and [`InstallerCheck`].

use hirzla_crypto::sign::PublisherSigningKey;
use hirzla_crypto::util::{constant_time_eq, Sha384, SHA384_LEN};
use hirzla_vault::cbor::{self, Fields, Value};

use super::{
    read_verified_body, sign_body, valid_platform, Kind, PublisherKeys, ReleaseError, Version,
    HEADER_LEN, MAX_MANIFEST,
};
use hirzla_crypto::sign::SIGNATURE_LEN;

/// Most installers in one notice.
pub const MAX_INSTALLERS: usize = 8;
/// Longest installer file name, in bytes.
pub const MAX_INSTALLER_NAME: usize = 128;
/// Largest installer.
pub const MAX_INSTALLER_SIZE: u64 = 1024 * 1024 * 1024;
/// Longest validity of a notice, `expires - issued`, in milliseconds (365 days).
pub const MAX_VALIDITY_MS: u64 = 365 * 24 * 3600 * 1000;
/// Largest notice file.
pub const MAX_NOTICE_FILE: usize = HEADER_LEN + 4 + MAX_MANIFEST + SIGNATURE_LEN;

/// File name of the notice of `platform` at the update source.
#[must_use]
pub fn notice_file_name(platform: &str) -> String {
    format!("hirzla-avis-{platform}.avis")
}

/// Kind of an installer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallerKind {
    /// 1: Windows Installer.
    Msi,
    /// 2: macOS installer package.
    Pkg,
    /// 3: Debian package.
    Deb,
    /// 4: RPM package.
    Rpm,
}

impl InstallerKind {
    /// Code on the wire.
    #[must_use]
    pub const fn code(self) -> u64 {
        match self {
            InstallerKind::Msi => 1,
            InstallerKind::Pkg => 2,
            InstallerKind::Deb => 3,
            InstallerKind::Rpm => 4,
        }
    }

    /// Kind of a wire code.
    #[must_use]
    pub const fn from_code(code: u64) -> Option<InstallerKind> {
        match code {
            1 => Some(InstallerKind::Msi),
            2 => Some(InstallerKind::Pkg),
            3 => Some(InstallerKind::Deb),
            4 => Some(InstallerKind::Rpm),
            _ => None,
        }
    }

    /// Kind given by a file name's extension.
    #[must_use]
    pub fn from_name(name: &str) -> Option<InstallerKind> {
        let (_, ext) = name.rsplit_once('.')?;
        match ext {
            "msi" => Some(InstallerKind::Msi),
            "pkg" => Some(InstallerKind::Pkg),
            "deb" => Some(InstallerKind::Deb),
            "rpm" => Some(InstallerKind::Rpm),
            _ => None,
        }
    }

    /// The installer the application may launch on `os` (`std::env::consts::OS`): `msi` on
    /// Windows, `pkg` on macOS, none elsewhere (ADR 0094 point 7).
    #[must_use]
    pub fn launchable_on(os: &str) -> Option<InstallerKind> {
        match os {
            "windows" => Some(InstallerKind::Msi),
            "macos" => Some(InstallerKind::Pkg),
            _ => None,
        }
    }
}

/// One installer of a notice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installer {
    /// File name at the update source, without directory.
    pub name: String,
    /// Size in bytes.
    pub size: u64,
    /// SHA-384 of the content.
    pub sha384: [u8; SHA384_LEN],
    /// Kind, matching the name's extension.
    pub kind: InstallerKind,
}

/// The signed content of a release notice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// Product version.
    pub version: Version,
    /// Target platform (`<os>-<arch>`).
    pub platform: String,
    /// Issue date, milliseconds since 1970.
    pub issued_ms: u64,
    /// Expiry date, milliseconds since 1970.
    pub expires_ms: u64,
    /// Installers, sorted by name, without repetition.
    pub installers: Vec<Installer>,
}

/// Whether `name` is an acceptable installer file name: 1 to 128 bytes of `A-Z a-z 0-9 . _
/// + -`, not starting with `.` or `-`. A name can therefore never hold a path or a query.
#[must_use]
pub fn valid_installer_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_INSTALLER_NAME
        && !name.starts_with(['.', '-'])
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'+' | b'-'))
}

impl Notice {
    /// Checks platform, dates, names, kinds, order and sizes.
    ///
    /// # Errors
    /// [`ReleaseError::Malformed`], [`ReleaseError::FileName`] or [`ReleaseError::TooLarge`].
    pub fn check(&self) -> Result<(), ReleaseError> {
        if !valid_platform(&self.platform) {
            return Err(ReleaseError::Malformed);
        }
        if self.expires_ms <= self.issued_ms || self.expires_ms - self.issued_ms > MAX_VALIDITY_MS {
            return Err(ReleaseError::Malformed);
        }
        if self.installers.is_empty() {
            return Err(ReleaseError::Malformed);
        }
        if self.installers.len() > MAX_INSTALLERS {
            return Err(ReleaseError::TooLarge);
        }
        let mut previous: Option<&str> = None;
        for i in &self.installers {
            if !valid_installer_name(&i.name)
                || InstallerKind::from_name(&i.name) != Some(i.kind)
                || previous.is_some_and(|p| p >= i.name.as_str())
            {
                return Err(ReleaseError::FileName);
            }
            previous = Some(&i.name);
            if i.size == 0 || i.size > MAX_INSTALLER_SIZE {
                return Err(ReleaseError::TooLarge);
            }
        }
        Ok(())
    }

    /// The deterministic CBOR encoding (`docs/livraison.md` § 8.1).
    ///
    /// # Errors
    /// [`ReleaseError::Malformed`].
    pub fn encode(&self) -> Result<Vec<u8>, ReleaseError> {
        let installers = self
            .installers
            .iter()
            .map(|i| {
                Value::map(vec![
                    (1, Value::text(&i.name)),
                    (2, Value::Uint(i.size)),
                    (3, Value::bytes(&i.sha384)),
                    (4, Value::Uint(i.kind.code())),
                ])
            })
            .collect();
        let v = Value::map(vec![
            (
                1,
                Value::Array(vec![
                    Value::Uint(self.version.major.into()),
                    Value::Uint(self.version.minor.into()),
                    Value::Uint(self.version.patch.into()),
                ]),
            ),
            (2, Value::text(&self.platform)),
            (3, Value::Uint(self.issued_ms)),
            (4, Value::Uint(self.expires_ms)),
            (5, Value::Array(installers)),
        ]);
        cbor::encode(&v)
            .map(|b| b.to_vec())
            .map_err(|_| ReleaseError::Malformed)
    }

    /// Decodes and checks a notice manifest.
    ///
    /// # Errors
    /// [`ReleaseError`].
    pub fn decode(bytes: &[u8]) -> Result<Notice, ReleaseError> {
        let bad = |_| ReleaseError::Malformed;
        let v = cbor::decode(bytes).map_err(bad)?;
        let top = Fields::new(&v, &[1, 2, 3, 4, 5]).map_err(bad)?;
        let version = cbor::array_max(top.req(1).map_err(bad)?, 3).map_err(bad)?;
        if version.len() != 3 {
            return Err(ReleaseError::Malformed);
        }
        let part = |i: usize| -> Result<u32, ReleaseError> {
            let n = cbor::uint_in(
                version.get(i).ok_or(ReleaseError::Malformed)?,
                0..=u32::MAX.into(),
            )
            .map_err(bad)?;
            u32::try_from(n).map_err(|_| ReleaseError::Malformed)
        };
        let version = Version {
            major: part(0)?,
            minor: part(1)?,
            patch: part(2)?,
        };
        let platform = cbor::text_max(top.req(2).map_err(bad)?, 64)
            .map_err(bad)?
            .to_owned();
        let issued_ms = cbor::uint(top.req(3).map_err(bad)?).map_err(bad)?;
        let expires_ms = cbor::uint(top.req(4).map_err(bad)?).map_err(bad)?;
        let items = cbor::array_max(top.req(5).map_err(bad)?, MAX_INSTALLERS)
            .map_err(|_| ReleaseError::TooLarge)?;
        let mut installers = Vec::with_capacity(items.len());
        for item in items {
            let f = Fields::new(item, &[1, 2, 3, 4]).map_err(bad)?;
            let kind = cbor::uint(f.req(4).map_err(bad)?).map_err(bad)?;
            installers.push(Installer {
                name: cbor::text_max(f.req(1).map_err(bad)?, MAX_INSTALLER_NAME)
                    .map_err(bad)?
                    .to_owned(),
                size: cbor::uint(f.req(2).map_err(bad)?).map_err(bad)?,
                sha384: cbor::fixed::<SHA384_LEN>(f.req(3).map_err(bad)?).map_err(bad)?,
                kind: InstallerKind::from_code(kind).ok_or(ReleaseError::Malformed)?,
            });
        }
        let n = Notice {
            version,
            platform,
            issued_ms,
            expires_ms,
            installers,
        };
        n.check()?;
        Ok(n)
    }

    /// The installer of `kind`, if the notice names one.
    #[must_use]
    pub fn installer(&self, kind: InstallerKind) -> Option<&Installer> {
        self.installers.iter().find(|i| i.kind == kind)
    }
}

/// Encodes and signs a notice.
///
/// # Errors
/// [`ReleaseError`].
pub fn sign_notice(notice: &Notice, key: &PublisherSigningKey) -> Result<Vec<u8>, ReleaseError> {
    notice.check()?;
    sign_body(Kind::ReleaseNotice, &notice.encode()?, key)
}

/// Verifies a complete notice file: signature first (both components, a key of `keys`), then
/// the manifest; nothing may follow the signature.
///
/// # Errors
/// [`ReleaseError`].
pub fn verify_notice(bytes: &[u8], keys: &PublisherKeys) -> Result<Notice, ReleaseError> {
    if bytes.len() > MAX_NOTICE_FILE {
        return Err(ReleaseError::TooLarge);
    }
    let mut r = bytes;
    let body = read_verified_body(&mut r, Kind::ReleaseNotice, keys)?;
    if !r.is_empty() {
        return Err(ReleaseError::Malformed);
    }
    Notice::decode(&body)
}

/// What a verified notice means for this device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Assessment {
    /// The installed version is the notice's or newer.
    UpToDate,
    /// The notice names a newer version.
    Newer,
}

/// Judges a verified notice (ADR 0094 point 5): same platform, not expired at `now_ms`, not
/// older than the newest notice already accepted here (`last_issued_ms`), then newer or not
/// than `installed`.
///
/// # Errors
/// [`ReleaseError::Platform`], [`ReleaseError::Expired`] or [`ReleaseError::Replayed`].
pub fn assess(
    notice: &Notice,
    platform: &str,
    now_ms: u64,
    last_issued_ms: Option<u64>,
    installed: Version,
) -> Result<Assessment, ReleaseError> {
    if notice.platform != platform {
        return Err(ReleaseError::Platform);
    }
    if now_ms >= notice.expires_ms {
        return Err(ReleaseError::Expired);
    }
    if last_issued_ms.is_some_and(|last| notice.issued_ms < last) {
        return Err(ReleaseError::Replayed);
    }
    Ok(if notice.version > installed {
        Assessment::Newer
    } else {
        Assessment::UpToDate
    })
}

/// Streaming check of a downloaded installer against its notice entry: feed the bytes as
/// they arrive, then [`InstallerCheck::finish`].
pub struct InstallerCheck {
    hash: Sha384,
    expected: Installer,
    seen: u64,
}

impl InstallerCheck {
    /// Starts the check of `expected`.
    #[must_use]
    pub fn new(expected: &Installer) -> InstallerCheck {
        InstallerCheck {
            hash: Sha384::new(),
            expected: expected.clone(),
            seen: 0,
        }
    }

    /// Feeds the next bytes.
    ///
    /// # Errors
    /// [`ReleaseError::Content`] as soon as more bytes than announced arrive.
    pub fn update(&mut self, bytes: &[u8]) -> Result<(), ReleaseError> {
        self.seen = self
            .seen
            .checked_add(bytes.len() as u64)
            .ok_or(ReleaseError::Content)?;
        if self.seen > self.expected.size {
            return Err(ReleaseError::Content);
        }
        self.hash.update(bytes);
        Ok(())
    }

    /// Exact size and SHA-384, compared in constant time.
    ///
    /// # Errors
    /// [`ReleaseError::Content`].
    pub fn finish(self) -> Result<(), ReleaseError> {
        if self.seen != self.expected.size
            || !constant_time_eq(&self.hash.finish(), &self.expected.sha384)
        {
            return Err(ReleaseError::Content);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
