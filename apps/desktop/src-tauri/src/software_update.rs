//! Update from a configured source (ADR 0094, `docs/livraison.md` § 8.1).
//!
//! Off by default. When a source is active (set by the user, imposed by the organisation
//! policy or by the administration file of the workstation), the application fetches the
//! signed release notice of its platform, verifies it with the compiled publisher keys
//! ([`hirzla_core::release::notice`]), downloads the installer it names, checks its size and
//! SHA-384, then hands it to the system installer on a gesture of the user.
//!
//! This process holds no vault key; the core takes no part in the download (rule 4). Nothing
//! leaves the machine while no source is active (rule 7).

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hirzla_core::org::proto::UpdateSource;
use hirzla_core::release::notice::{
    assess, notice_file_name, verify_notice, Assessment, Installer, InstallerCheck, InstallerKind,
    Notice, MAX_NOTICE_FILE,
};
use hirzla_core::release::{current_platform, PublisherKeys, ReleaseError, Version};
use serde::{Deserialize, Serialize};

use crate::commands::{guard, AppState};
use crate::error::DesktopError;

/// The source proposed in the setting, inactive until the user turns it on (ADR 0094 point 1).
pub const DEFAULT_SOURCE: &str = "https://github.com/Phdhebde/Hirzla/releases/latest/download/";
/// State file, in the application's configuration directory.
pub const STATE_FILE: &str = "mise-a-jour.json";
/// Administration file (ADR 0094 point 12).
pub const ADMIN_FILE: &str = "mise-a-jour.conf";
/// Largest state or administration file read.
const MAX_SMALL_FILE: u64 = 64 * 1024;
/// Delay before the first automatic check after start.
pub const FIRST_CHECK_DELAY: Duration = Duration::from_secs(30);
/// Interval between automatic checks.
pub const CHECK_EVERY_MS: u64 = 24 * 3600 * 1000;
/// Without a valid answer for this long, the source is reported silent (ADR 0094 point 5).
pub const SILENT_AFTER_MS: u64 = 30 * 24 * 3600 * 1000;
/// Most vaults whose last policy rule is remembered.
const MAX_REMEMBERED: usize = 64;
/// Most redirections followed (all in `https`).
const MAX_REDIRECTS: u32 = 5;
/// Time allowed to connect, then for each read.
const NET_TIMEOUT: Duration = Duration::from_secs(30);
/// Directory of the downloads, in the application's cache directory.
const DOWNLOAD_DIR: &str = "mises-a-jour";

// -----------------------------------------------------------------------------------------
// Who decides, and what is in force
// -----------------------------------------------------------------------------------------

/// A rule fixed above the user: by the organisation or by the administration file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rule {
    /// No search for updates.
    Forbidden,
    /// This source, active without a gesture of the user.
    Imposed(String),
}

impl From<&UpdateSource> for Rule {
    fn from(u: &UpdateSource) -> Rule {
        match u {
            UpdateSource::Forbidden => Rule::Forbidden,
            UpdateSource::Imposed(s) => Rule::Imposed(s.clone()),
        }
    }
}

/// Who fixed the state in force.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DecidedBy {
    /// The organisation policy of a vault (rule 11).
    Organisation,
    /// The administration file of the workstation.
    Administrateur,
    /// The user, in the settings.
    Utilisateur,
}

/// The state in force.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effective {
    /// No source: nothing leaves the machine.
    Off(DecidedBy),
    /// Search forbidden; `conflict` when two vaults impose different sources.
    Forbidden {
        /// Who forbids.
        by: DecidedBy,
        /// Two imposed sources disagree.
        conflict: bool,
    },
    /// This source is active.
    Active {
        /// The source.
        source: String,
        /// Who chose it.
        by: DecidedBy,
    },
}

impl Effective {
    /// The active source, if any.
    #[must_use]
    pub fn source(&self) -> Option<&str> {
        match self {
            Effective::Active { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// ADR 0094 point 2: the organisation, then the administration file, then the user. Between
/// vaults, a prohibition wins, and two different imposed sources count as a prohibition.
#[must_use]
pub fn resolve<'a>(
    policies: impl IntoIterator<Item = &'a Rule>,
    admin: Option<&Rule>,
    user_enabled: bool,
    user_source: &str,
) -> Effective {
    let mut imposed: Option<&str> = None;
    let mut forbidden = false;
    let mut conflict = false;
    for rule in policies {
        match rule {
            Rule::Forbidden => forbidden = true,
            Rule::Imposed(s) => match imposed {
                None => imposed = Some(s),
                Some(seen) if seen != s => conflict = true,
                Some(_) => {}
            },
        }
    }
    if forbidden || conflict {
        return Effective::Forbidden {
            by: DecidedBy::Organisation,
            conflict: conflict && !forbidden,
        };
    }
    if let Some(s) = imposed {
        return Effective::Active {
            source: s.to_owned(),
            by: DecidedBy::Organisation,
        };
    }
    match admin {
        Some(Rule::Forbidden) => Effective::Forbidden {
            by: DecidedBy::Administrateur,
            conflict: false,
        },
        Some(Rule::Imposed(s)) => Effective::Active {
            source: s.clone(),
            by: DecidedBy::Administrateur,
        },
        None if user_enabled => Effective::Active {
            source: user_source.to_owned(),
            by: DecidedBy::Utilisateur,
        },
        None => Effective::Off(DecidedBy::Utilisateur),
    }
}

// -----------------------------------------------------------------------------------------
// Administration file
// -----------------------------------------------------------------------------------------

/// Reads the administration file: one line `source = <address>` or `source = aucune`, empty
/// lines and `#` comments. Anything else, or two `source` lines, gives
/// [`Rule::Forbidden`]: a damaged file never turns a source on (ADR 0094 point 12).
#[must_use]
pub fn parse_admin(text: &str) -> Rule {
    let mut found: Option<Rule> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Rule::Forbidden;
        };
        if key.trim() != "source" || found.is_some() {
            return Rule::Forbidden;
        }
        let value = value.trim();
        found = Some(if value == "aucune" {
            Rule::Forbidden
        } else if hirzla_core::org::proto::valid_update_source(value) {
            Rule::Imposed(value.to_owned())
        } else {
            return Rule::Forbidden;
        });
    }
    found.unwrap_or(Rule::Forbidden)
}

/// Where the administration file lives on this system.
#[must_use]
pub fn admin_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        // Next to the application, in Program Files: writable by an administrator only.
        std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|d| d.join(ADMIN_FILE)))
    }
    #[cfg(target_os = "macos")]
    {
        Some(PathBuf::from("/Library/Application Support/Hirzla").join(ADMIN_FILE))
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Some(PathBuf::from("/etc/hirzla").join(ADMIN_FILE))
    }
}

/// The rule of the administration file at `path`; `None` without a file. On Unix, a file
/// that root does not own, or that others can write, is ignored.
#[must_use]
pub fn read_admin(path: &Path) -> Option<Rule> {
    let meta = fs::symlink_metadata(path).ok()?;
    if !meta.is_file() {
        return Some(Rule::Forbidden);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.uid() != 0 || meta.mode() & 0o022 != 0 {
            return None;
        }
    }
    if meta.len() > MAX_SMALL_FILE {
        return Some(Rule::Forbidden);
    }
    match fs::read(path).ok().and_then(|b| String::from_utf8(b).ok()) {
        Some(text) => Some(parse_admin(&text)),
        None => Some(Rule::Forbidden),
    }
}

// -----------------------------------------------------------------------------------------
// State file
// -----------------------------------------------------------------------------------------

/// What the application keeps between runs. No secret; vault identifiers only to remember
/// the rule of each vault's policy while it is locked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stored {
    /// The user turned the search on.
    #[serde(default)]
    pub enabled: bool,
    /// The user's source.
    #[serde(default = "default_source")]
    pub source: String,
    /// Newest issue date of a notice accepted here (against replay).
    #[serde(default)]
    pub last_issued_ms: Option<u64>,
    /// Last valid answer of the source.
    #[serde(default)]
    pub last_ok_ms: Option<u64>,
    /// Last attempt.
    #[serde(default)]
    pub last_check_ms: Option<u64>,
    /// Last rule read in each vault's policy, by vault identifier.
    #[serde(default)]
    pub policies: BTreeMap<String, Rule>,
}

fn default_source() -> String {
    DEFAULT_SOURCE.to_owned()
}

impl Default for Stored {
    fn default() -> Stored {
        Stored {
            enabled: false,
            source: default_source(),
            last_issued_ms: None,
            last_ok_ms: None,
            last_check_ms: None,
            policies: BTreeMap::new(),
        }
    }
}

impl Stored {
    /// A file that does not hold gives the defaults, but keeps the replay bound and the
    /// rules of the organisation: a damaged file never relaxes them.
    fn checked(mut self) -> Stored {
        if !hirzla_core::org::proto::valid_update_source(&self.source) {
            self.source = default_source();
            self.enabled = false;
        }
        while self.policies.len() > MAX_REMEMBERED {
            let Some(k) = self.policies.keys().next_back().cloned() else {
                break;
            };
            self.policies.remove(&k);
        }
        self
    }
}

fn read_stored(path: &Path) -> Option<Stored> {
    let meta = fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_SMALL_FILE {
        return None;
    }
    serde_json::from_slice::<Stored>(&fs::read(path).ok()?)
        .ok()
        .map(Stored::checked)
}

fn write_stored(path: &Path, s: &Stored) -> std::io::Result<()> {
    let dir = path.parent().ok_or(std::io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(dir)?;
    let tmp = path.with_extension("json.tmp");
    let body = serde_json::to_vec_pretty(s).map_err(std::io::Error::other)?;
    let mut file = fs::File::create(&tmp)?;
    file.write_all(&body)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&tmp, path)
}

// -----------------------------------------------------------------------------------------
// Network
// -----------------------------------------------------------------------------------------

/// The HTTPS agent: certificates from the system's store, `aws-lc-rs`, `https` only, a fixed
/// `User-Agent`, no cookie (the feature is not compiled), at most five redirections.
fn agent() -> ureq::Agent {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let tls = TlsConfig::builder()
        .provider(TlsProvider::Rustls)
        .root_certs(RootCerts::PlatformVerifier)
        .unversioned_rustls_crypto_provider(provider)
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .https_only(true)
        .max_redirects(MAX_REDIRECTS)
        .user_agent("Hirzla")
        .timeout_connect(Some(NET_TIMEOUT))
        .timeout_recv_body(Some(Duration::from_secs(600)))
        .timeout_recv_response(Some(NET_TIMEOUT))
        .http_status_as_error(true)
        .build()
        .into()
}

/// Why a check or a download failed, for the user. Never more than the step that failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateError {
    /// The source did not answer, or answered an error.
    Unreachable,
    /// The notice was refused.
    Notice(ReleaseError),
    /// The installer does not match the notice.
    Installer,
    /// A local file could not be written.
    Io,
    /// No publisher key in this build.
    NoKey,
}

impl UpdateError {
    /// Message for the user, in French.
    #[must_use]
    pub fn message(self) -> &'static str {
        match self {
            UpdateError::Unreachable => "La source de mise à jour n'a pas répondu.",
            UpdateError::Notice(ReleaseError::Signature) => {
                "L'avis de version n'est pas signé par l'éditeur de Hirzla : il est ignoré."
            }
            UpdateError::Notice(ReleaseError::Platform) => {
                "L'avis de version est destiné à un autre système."
            }
            UpdateError::Notice(ReleaseError::Expired) => {
                "L'avis de version de la source a expiré : la source ne publie plus."
            }
            UpdateError::Notice(ReleaseError::Replayed) => {
                "La source a servi un avis plus ancien qu'un avis déjà reçu : il est ignoré."
            }
            UpdateError::Notice(_) => "L'avis de version n'est pas valide : il est ignoré.",
            UpdateError::Installer => {
                "L'installeur téléchargé ne correspond pas à l'avis signé : il a été effacé."
            }
            UpdateError::Io => "Le fichier de mise à jour n'a pas pu être enregistré.",
            UpdateError::NoKey => {
                "Cette version de Hirzla ne contient pas de clé d'éditeur : la mise à jour \
                 depuis l'application n'est pas possible."
            }
        }
    }
}

fn fetch_notice(agent: &ureq::Agent, source: &str) -> Result<Vec<u8>, UpdateError> {
    let url = format!("{source}{}", notice_file_name(&current_platform()));
    let mut response = agent
        .get(&url)
        .call()
        .map_err(|_| UpdateError::Unreachable)?;
    let limit = MAX_NOTICE_FILE as u64 + 1;
    let mut bytes = Vec::new();
    response
        .body_mut()
        .with_config()
        .limit(limit)
        .reader()
        .take(limit)
        .read_to_end(&mut bytes)
        .map_err(|_| UpdateError::Unreachable)?;
    Ok(bytes)
}

/// Downloads `installer` from `source` into `dir`, checking it as it arrives. The file is
/// written under a temporary name and renamed only once checked; a mismatch removes it.
fn download(
    agent: &ureq::Agent,
    source: &str,
    installer: &Installer,
    dir: &Path,
) -> Result<PathBuf, UpdateError> {
    fs::create_dir_all(dir).map_err(|_| UpdateError::Io)?;
    let target = dir.join(&installer.name);
    let partial = dir.join(format!("{}.partiel", installer.name));
    let url = format!("{source}{}", installer.name);
    let mut response = agent
        .get(&url)
        .call()
        .map_err(|_| UpdateError::Unreachable)?;
    let mut reader = response
        .body_mut()
        .with_config()
        .limit(installer.size + 1)
        .reader();
    let result = (|| {
        let mut file = fs::File::create(&partial).map_err(|_| UpdateError::Io)?;
        let mut check = InstallerCheck::new(installer);
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let n = reader
                .read(&mut buf)
                .map_err(|_| UpdateError::Unreachable)?;
            if n == 0 {
                break;
            }
            check
                .update(&buf[..n])
                .map_err(|_| UpdateError::Installer)?;
            file.write_all(&buf[..n]).map_err(|_| UpdateError::Io)?;
        }
        check.finish().map_err(|_| UpdateError::Installer)?;
        file.sync_all().map_err(|_| UpdateError::Io)?;
        drop(file);
        fs::rename(&partial, &target).map_err(|_| UpdateError::Io)
    })();
    if let Err(e) = result {
        let _ = fs::remove_file(&partial);
        return Err(e);
    }
    Ok(target)
}

/// Hands a checked installer to the system (ADR 0094 point 7).
fn launch_installer(path: &Path) -> Result<(), UpdateError> {
    #[cfg(target_os = "windows")]
    let mut c = {
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        let mut c =
            std::process::Command::new(Path::new(&root).join("System32").join("msiexec.exe"));
        c.arg("/i").arg(path).arg("/passive");
        c
    };
    #[cfg(target_os = "macos")]
    let mut c = {
        let mut c = std::process::Command::new("/usr/bin/open");
        c.arg(path);
        c
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = path;
        return Err(UpdateError::Io);
    }
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    {
        c.stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map(drop)
            .map_err(|_| UpdateError::Io)
    }
}

// -----------------------------------------------------------------------------------------
// The manager
// -----------------------------------------------------------------------------------------

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| u64::try_from(d.as_millis()).ok())
        .unwrap_or(0)
}

/// Result of the last check, kept in memory.
#[derive(Debug, Clone)]
enum Last {
    None,
    UpToDate,
    Available(Notice),
    Failed(UpdateError),
}

struct Inner {
    stored: Stored,
    path: Option<PathBuf>,
    downloads: Option<PathBuf>,
    admin: Option<Rule>,
    last: Last,
    busy: bool,
}

/// Update state of the application, managed by Tauri.
pub struct UpdateManager(Mutex<Inner>);

impl Default for UpdateManager {
    fn default() -> UpdateManager {
        UpdateManager(Mutex::new(Inner {
            stored: Stored::default(),
            path: None,
            downloads: None,
            admin: None,
            last: Last::None,
            busy: false,
        }))
    }
}

/// What the interface shows (§ « Mise à jour » of the settings).
#[derive(Debug, Clone, Serialize)]
pub struct UpdateStatus {
    /// `eteinte`, `active` or `interdite`.
    state: &'static str,
    /// Who fixed it.
    decided_by: DecidedBy,
    /// Two imposed sources disagree.
    conflict: bool,
    /// The source in force, if active.
    source: Option<String>,
    /// The user's switch and source, for the form.
    user_enabled: bool,
    user_source: String,
    /// The user may change the setting (nothing above fixes it).
    editable: bool,
    /// Version installed.
    installed: String,
    /// Last attempt and last valid answer, ms since 1970.
    last_check_ms: Option<u64>,
    last_ok_ms: Option<u64>,
    /// The source has given no valid answer for 30 days, or its notice expired.
    silent: bool,
    /// A newer version, if known.
    available: Option<String>,
    /// That version can be installed from here (`msi` on Windows, `pkg` on macOS).
    installable: bool,
    /// The last check is up to date.
    up_to_date: bool,
    /// A check or a download is running.
    busy: bool,
    /// The last failure, in French.
    error: Option<&'static str>,
}

impl UpdateManager {
    /// Loads the state file and the administration file.
    pub fn load(&self, config_dir: Option<&Path>, cache_dir: Option<&Path>) {
        let mut inner = guard(&self.0);
        if let Some(dir) = config_dir {
            let path = dir.join(STATE_FILE);
            inner.stored = read_stored(&path).unwrap_or_default();
            inner.path = Some(path);
        }
        inner.downloads = cache_dir.map(|d| d.join(DOWNLOAD_DIR));
        inner.admin = admin_path().and_then(|p| read_admin(&p));
    }

    fn save(inner: &Inner) {
        if let Some(path) = &inner.path {
            let _ = write_stored(path, &inner.stored);
        }
    }

    fn effective(inner: &Inner) -> Effective {
        resolve(
            inner.stored.policies.values(),
            inner.admin.as_ref(),
            inner.stored.enabled,
            &inner.stored.source,
        )
    }

    /// Takes in the rules read from the vaults that answered.
    pub fn record_policies(&self, rules: Vec<(String, Option<UpdateSource>)>) {
        if rules.is_empty() {
            return;
        }
        let mut inner = guard(&self.0);
        let before = inner.stored.policies.clone();
        for (vault, rule) in rules {
            match rule {
                Some(r) => {
                    inner.stored.policies.insert(vault, Rule::from(&r));
                }
                None => {
                    inner.stored.policies.remove(&vault);
                }
            }
        }
        inner.stored = inner.stored.clone().checked();
        if inner.stored.policies != before {
            Self::save(&inner);
        }
    }

    /// The status for the interface.
    #[must_use]
    pub fn status(&self) -> UpdateStatus {
        let inner = guard(&self.0);
        let effective = Self::effective(&inner);
        let now = now_ms();
        let (state, decided_by, conflict, source) = match &effective {
            Effective::Off(by) => ("eteinte", *by, false, None),
            Effective::Forbidden { by, conflict } => ("interdite", *by, *conflict, None),
            Effective::Active { source, by } => ("active", *by, false, Some(source.clone())),
        };
        let expired = matches!(
            inner.last,
            Last::Failed(UpdateError::Notice(ReleaseError::Expired))
        );
        let silent = source.is_some()
            && inner.stored.last_check_ms.is_some()
            && (expired
                || inner
                    .stored
                    .last_ok_ms
                    .is_none_or(|ok| now.saturating_sub(ok) > SILENT_AFTER_MS));
        let (available, installable) = match &inner.last {
            Last::Available(n) => (
                Some(n.version.to_string()),
                InstallerKind::launchable_on(std::env::consts::OS)
                    .is_some_and(|k| n.installer(k).is_some()),
            ),
            _ => (None, false),
        };
        UpdateStatus {
            state,
            decided_by,
            conflict,
            source,
            user_enabled: inner.stored.enabled,
            user_source: inner.stored.source.clone(),
            editable: decided_by == DecidedBy::Utilisateur,
            installed: Version::current().to_string(),
            last_check_ms: inner.stored.last_check_ms,
            last_ok_ms: inner.stored.last_ok_ms,
            silent,
            available,
            installable,
            up_to_date: matches!(inner.last, Last::UpToDate),
            busy: inner.busy,
            error: match inner.last {
                Last::Failed(e) => Some(e.message()),
                _ => None,
            },
        }
    }

    /// The user's setting. Refused when the organisation or the administrator fixes it.
    ///
    /// # Errors
    /// [`DesktopError::Invalid`].
    pub fn set_user(&self, enabled: bool, source: &str) -> Result<(), DesktopError> {
        let mut inner = guard(&self.0);
        if !matches!(
            Self::effective(&inner),
            Effective::Off(DecidedBy::Utilisateur)
                | Effective::Active {
                    by: DecidedBy::Utilisateur,
                    ..
                }
        ) {
            return Err(DesktopError::Invalid(
                "La source de mise à jour est fixée par votre organisation ou votre administrateur.",
            ));
        }
        let source = source.trim();
        if !hirzla_core::org::proto::valid_update_source(source) {
            return Err(DesktopError::Invalid(
                "Adresse de source refusée : elle doit commencer par https:// et finir par /, \
                 sans espace, ? ni #.",
            ));
        }
        if source != inner.stored.source {
            // Another source: its notices start a new history.
            inner.stored.last_issued_ms = None;
            inner.stored.last_ok_ms = None;
            inner.stored.last_check_ms = None;
            inner.last = Last::None;
        }
        inner.stored.enabled = enabled;
        source.clone_into(&mut inner.stored.source);
        Self::save(&inner);
        Ok(())
    }

    /// Whether an automatic check is due now.
    #[must_use]
    pub fn due(&self) -> bool {
        let inner = guard(&self.0);
        !inner.busy
            && Self::effective(&inner).source().is_some()
            && inner
                .stored
                .last_check_ms
                .is_none_or(|t| now_ms().saturating_sub(t) >= CHECK_EVERY_MS)
    }

    /// Fetches and judges the notice of the active source. Without an active source,
    /// nothing leaves the machine.
    pub fn check(&self) {
        let source = {
            let mut inner = guard(&self.0);
            let Some(source) = Self::effective(&inner).source().map(str::to_owned) else {
                return;
            };
            if inner.busy {
                return;
            }
            inner.busy = true;
            source
        };
        let outcome = Self::fetch_and_judge(&source, guard(&self.0).stored.last_issued_ms);
        let mut inner = guard(&self.0);
        inner.busy = false;
        let now = now_ms();
        inner.stored.last_check_ms = Some(now);
        inner.last = match outcome {
            Ok((notice, assessment)) => {
                inner.stored.last_ok_ms = Some(now);
                inner.stored.last_issued_ms = Some(
                    inner
                        .stored
                        .last_issued_ms
                        .map_or(notice.issued_ms, |l| l.max(notice.issued_ms)),
                );
                match assessment {
                    Assessment::Newer => Last::Available(notice),
                    Assessment::UpToDate => Last::UpToDate,
                }
            }
            Err(e) => Last::Failed(e),
        };
        Self::save(&inner);
    }

    fn fetch_and_judge(
        source: &str,
        last_issued_ms: Option<u64>,
    ) -> Result<(Notice, Assessment), UpdateError> {
        let keys = PublisherKeys::compiled().map_err(|_| UpdateError::NoKey)?;
        if keys.is_empty() {
            return Err(UpdateError::NoKey);
        }
        let bytes = fetch_notice(&agent(), source)?;
        let notice = verify_notice(&bytes, &keys).map_err(UpdateError::Notice)?;
        let a = assess(
            &notice,
            &current_platform(),
            now_ms(),
            last_issued_ms,
            Version::current(),
        )
        .map_err(UpdateError::Notice)?;
        Ok((notice, a))
    }

    /// Downloads and checks the installer of the version found, then hands it to the system
    /// installer. Returns once the installer is launched: the caller locks and stops the
    /// cores, then quits.
    ///
    /// # Errors
    /// [`DesktopError::Invalid`] with the reason, in French.
    pub fn download_and_launch(&self) -> Result<(), DesktopError> {
        let (source, installer, dir) = {
            let mut inner = guard(&self.0);
            let Some(source) = Self::effective(&inner).source().map(str::to_owned) else {
                return Err(DesktopError::Invalid(
                    "Aucune source de mise à jour active.",
                ));
            };
            let Last::Available(notice) = &inner.last else {
                return Err(DesktopError::Invalid("Aucune nouvelle version connue."));
            };
            let installer = InstallerKind::launchable_on(std::env::consts::OS)
                .and_then(|k| notice.installer(k))
                .cloned()
                .ok_or(DesktopError::Invalid(
                    "Sur ce système, installez la nouvelle version par le gestionnaire de \
                     paquets.",
                ))?;
            let dir = inner
                .downloads
                .clone()
                .ok_or(DesktopError::Invalid(UpdateError::Io.message()))?;
            if inner.busy {
                return Err(DesktopError::Invalid("Une mise à jour est déjà en cours."));
            }
            inner.busy = true;
            (source, installer, dir)
        };
        let result =
            download(&agent(), &source, &installer, &dir).and_then(|path| launch_installer(&path));
        let mut inner = guard(&self.0);
        inner.busy = false;
        if let Err(e) = result {
            inner.last = Last::Failed(e);
            return Err(DesktopError::Invalid(e.message()));
        }
        Ok(())
    }
}

/// Reads the rules of the vaults that answer into `manager`.
fn refresh_policies(app: &AppState, manager: &UpdateManager) {
    manager.record_policies(app.vaults.update_rules());
}

/// At start: loads the files, then checks after [`FIRST_CHECK_DELAY`] and every hour
/// whether a check is due.
pub fn start<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    use tauri::Manager;
    let config = app.path().app_config_dir().ok();
    let cache = app.path().app_cache_dir().ok();
    app.state::<UpdateManager>()
        .load(config.as_deref(), cache.as_deref());
    let app = app.clone();
    let _ = std::thread::Builder::new()
        .name("update-check".into())
        .spawn(move || {
            std::thread::sleep(FIRST_CHECK_DELAY);
            loop {
                let manager = app.state::<UpdateManager>();
                refresh_policies(&app.state::<AppState>(), &manager);
                if manager.due() {
                    manager.check();
                }
                std::thread::sleep(Duration::from_secs(3600));
            }
        });
}

// -----------------------------------------------------------------------------------------
// Commands
// -----------------------------------------------------------------------------------------

type Manager<'a> = tauri::State<'a, UpdateManager>;

/// The update status, after reading the policies of the vaults that answer.
#[tauri::command(async, rename_all = "snake_case")]
pub fn update_status(state: crate::commands::State<'_>, manager: Manager<'_>) -> UpdateStatus {
    refresh_policies(&state, &manager);
    manager.status()
}

/// Changes the user's setting.
///
/// # Errors
/// [`DesktopError`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn update_settings(
    manager: Manager<'_>,
    enabled: bool,
    source: String,
) -> Result<UpdateStatus, DesktopError> {
    manager.set_user(enabled, &source)?;
    Ok(manager.status())
}

/// Checks now (button « Rechercher une mise à jour »).
#[tauri::command(async, rename_all = "snake_case")]
pub fn update_check(state: crate::commands::State<'_>, manager: Manager<'_>) -> UpdateStatus {
    refresh_policies(&state, &manager);
    manager.check();
    manager.status()
}

/// Downloads, checks and launches the installer, then locks and stops the cores and quits.
///
/// # Errors
/// [`DesktopError`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn update_install<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    state: crate::commands::State<'_>,
    manager: Manager<'_>,
) -> Result<(), DesktopError> {
    refresh_policies(&state, &manager);
    manager.download_and_launch()?;
    state.forget();
    state.vaults.stop_all();
    app.exit(0);
    Ok(())
}

#[cfg(test)]
mod tests;
