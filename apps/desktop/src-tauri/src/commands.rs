//! Commands the web view may call (and nothing else: see `capabilities/main.json`).
//!
//! Every argument is deserialised into a strict type (unknown keys and values refused) and
//! checked before reaching the core. The web view receives index data (titles, user names,
//! hosts, tags), the one field it asked to reveal, or a generated password; never a key.
//! Copies go from the core to the clipboard without passing through the web view.

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use hirzla_core::proto::{
    classes, master_long_enough, ApiValue, ErrorCode, ErrorReply, ListEntry, LockerEntry, Reply,
    Request, Selector, SetChanges, StatusInfo, VaultState, GENERATE_LENGTH, MAX_FIELDS, MAX_ITEMS,
    MAX_PASSWORD, MAX_QUERY, MAX_TEXT,
};
use hirzla_keystore::platform::{HardeningReport, HardeningStatus};
use hirzla_vault::model::Id16;
use hirzla_vault::secret::{
    AppLink, AppPlatform, Field, Login, SecretType, MAX_LOGIN, MAX_LOGIN_LABEL, MAX_MERGED_LOGINS,
};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::clipboard::SecretClipboard;
use crate::error::DesktopError;
use crate::i18n;
use crate::import::{self, ImportReport};
use crate::link::CoreLink;
use crate::vaults::Vaults;

/// Longest URL and longest tag the vault keeps (`docs/format.md` § 8.2).
const MAX_URL: usize = 2048;
const MAX_TAG: usize = 128;

/// State shared by the commands.
pub struct AppState {
    /// The vaults of this workstation and the links to their cores ([`crate::vaults`]).
    pub(crate) vaults: Vaults,
    pub(crate) clipboard: SecretClipboard,
    generated: Mutex<Option<Zeroizing<String>>>,
    /// Values of the last batch of the generator screen ([`crate::generator`]).
    pub(crate) generated_batch: Mutex<Vec<Zeroizing<String>>>,
    /// KeePass database chosen with the file picker, waiting for its password.
    pub(crate) pending_kdbx: Mutex<Option<PathBuf>>,
    /// Locker export file chosen with the file picker, waiting for its password (ADR 0077).
    pub(crate) pending_export: Mutex<Option<PathBuf>>,
    /// Passphrase drawn by the core for the last export, for the copy button.
    pub(crate) export_password: Mutex<Option<Zeroizing<String>>>,
    /// Key file of that database, if it has one.
    pub(crate) pending_kdbx_key: Mutex<Option<PathBuf>>,
    /// SSH private key file chosen with the file picker, waiting for its title.
    pub(crate) pending_ssh_key: Mutex<Option<PathBuf>>,
    /// Recovery share files chosen with the file picker, waiting for the new password.
    pub(crate) pending_shares: Mutex<Vec<PathBuf>>,
    /// Site CA chosen with the file picker, waiting for the address of the server.
    pub(crate) pending_ca: Mutex<Option<crate::servermode::PendingCa>>,
    /// A typing into another application waiting for the user's agreement
    /// ([`crate::autotype`]).
    pub(crate) pending_auto_type: Mutex<Option<crate::autotype::Pending>>,
    /// Local preferences ([`crate::prefs`]), loaded at start.
    pub(crate) prefs: Mutex<crate::prefs::PrefsStore>,
}

pub(crate) fn guard<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    // A panic elsewhere cannot leave these values half-written in a way that matters.
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl AppState {
    /// State around one fixed `link`, outside the vault registry.
    #[must_use]
    pub fn new(link: Result<CoreLink, DesktopError>) -> AppState {
        AppState::with_vaults(Vaults::single(link))
    }

    /// State around `vaults`.
    #[must_use]
    pub fn with_vaults(vaults: Vaults) -> AppState {
        AppState {
            vaults,
            clipboard: SecretClipboard::default(),
            generated: Mutex::new(None),
            generated_batch: Mutex::new(Vec::new()),
            pending_kdbx: Mutex::new(None),
            pending_export: Mutex::new(None),
            export_password: Mutex::new(None),
            pending_kdbx_key: Mutex::new(None),
            pending_ssh_key: Mutex::new(None),
            pending_shares: Mutex::new(Vec::new()),
            pending_ca: Mutex::new(None),
            pending_auto_type: Mutex::new(None),
            prefs: Mutex::new(crate::prefs::PrefsStore::default()),
        }
    }

    /// Runs `f` with the link to the core of the active vault.
    pub(crate) fn with_link<T>(
        &self,
        f: impl FnOnce(&mut CoreLink) -> Result<T, DesktopError>,
    ) -> Result<T, DesktopError> {
        self.vaults.with_active(f)
    }

    fn call(&self, request: &Request) -> Result<Reply, DesktopError> {
        self.with_link(|l| l.call(request))
    }

    /// Forgets what this process holds for the interface: the clipboard copy and the last
    /// generated password.
    pub(crate) fn forget(&self) {
        self.clipboard.clear_now();
        self.forget_all_but_the_copy();
    }

    /// The same, but the clipboard keeps the copy until its delay, the next lock or the end
    /// of this process: the small window hides so that it can be pasted (ADR 0105 § 3).
    pub(crate) fn forget_all_but_the_copy(&self) {
        *guard(&self.pending_auto_type) = None;
        *guard(&self.generated) = None;
        *guard(&self.export_password) = None;
        guard(&self.generated_batch).clear();
    }

    /// Asks every core whether the window was called for (`AppPoll`, ADR 0071), and takes
    /// the calls.
    #[must_use]
    pub fn app_poll(&self) -> bool {
        self.vaults.app_poll()
    }

    /// The vaults of this workstation, each with its state ([`Vaults::list`]).
    #[must_use]
    pub fn list_vaults(&self) -> Vec<crate::vaults::VaultDto> {
        self.vaults.list()
    }

    /// Makes another vault the active one (`docs/api-locale.md` § 25.10). What this process
    /// held for the interface about the previous one is forgotten: the clipboard copy, the
    /// generated passwords, the files chosen and waiting. Nothing is locked or unlocked.
    ///
    /// # Errors
    /// [`DesktopError::Registry`] when no vault carries this identifier any more.
    pub fn select_vault(&self, vault: &str) -> Result<(), DesktopError> {
        self.vaults.select(vault)?;
        self.forget();
        *guard(&self.pending_kdbx) = None;
        *guard(&self.pending_kdbx_key) = None;
        *guard(&self.pending_export) = None;
        *guard(&self.pending_ssh_key) = None;
        guard(&self.pending_shares).clear();
        *guard(&self.pending_ca) = None;
        Ok(())
    }

    /// Searches the other open vaults ([`Vaults::search`]).
    ///
    /// # Errors
    /// [`DesktopError::Invalid`] for a query too long.
    pub fn search_vaults(
        &self,
        query: Zeroizing<String>,
    ) -> Result<Vec<crate::vaults::VaultMatchesDto>, DesktopError> {
        self.vaults.search(query)
    }

    /// Locks every vault and clears the clipboard: « Tout verrouiller » of the notification
    /// area.
    pub fn lock_all(&self) {
        self.forget();
        self.vaults.lock_all();
    }

    /// On exit: lock every vault and clear the clipboard. Errors are ignored: each core
    /// locks by itself after its delay.
    pub fn shutdown(&self) {
        self.lock_all();
    }
}

// -----------------------------------------------------------------------------------------
// Types exchanged with the web view
// -----------------------------------------------------------------------------------------

/// A secret, by identifiers (hexadecimal, 32 digits each).
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SecretRef {
    /// Locker.
    pub locker: String,
    /// Secret.
    pub id: String,
}

use hirzla_crypto::util::from_hex;
pub(crate) use hirzla_crypto::util::to_hex as hex;

pub(crate) fn id16(s: &str) -> Result<Id16, DesktopError> {
    from_hex(s).ok_or(DesktopError::Invalid("invalid.secret_id"))
}

impl SecretRef {
    /// Locker and secret identifiers.
    pub(crate) fn ids(&self) -> Result<(Id16, Id16), DesktopError> {
        Ok((id16(&self.locker)?, id16(&self.id)?))
    }

    fn selector(&self) -> Result<Selector, DesktopError> {
        Ok(Selector::Id {
            locker: id16(&self.locker)?,
            id: id16(&self.id)?,
        })
    }
}

/// Fields the interface may read, set or clear.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FieldName {
    /// Title.
    Title,
    /// User name.
    Username,
    /// Password.
    Password,
    /// Notes.
    Notes,
    /// SSH public key.
    SshPublicKey,
    /// SSH key passphrase.
    SshPassphrase,
    /// Relying party of a passkey (not secret).
    RpId,
    /// Display name of a passkey's account (not secret).
    DisplayName,
}

impl FieldName {
    pub(crate) fn field(self) -> Field {
        match self {
            FieldName::Title => Field::Title,
            FieldName::Username => Field::Username,
            FieldName::Password => Field::Password,
            FieldName::Notes => Field::Notes,
            FieldName::SshPublicKey => Field::SshPublicKey,
            FieldName::SshPassphrase => Field::SshPassphrase,
            FieldName::RpId => Field::RpId,
            FieldName::DisplayName => Field::DisplayName,
        }
    }
}

fn hardening_name(s: HardeningStatus) -> &'static str {
    match s {
        HardeningStatus::Applied => "applied",
        HardeningStatus::Partial => "partial",
        HardeningStatus::Unsupported => "unsupported",
        HardeningStatus::Failed => "failed",
    }
}

/// Hardening of a process, for the settings screen.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct HardeningDto {
    memory_locked: &'static str,
    dumps_disabled: &'static str,
    tracing_blocked: &'static str,
}

impl From<HardeningReport> for HardeningDto {
    fn from(r: HardeningReport) -> Self {
        HardeningDto {
            memory_locked: hardening_name(r.memory_locked),
            dumps_disabled: hardening_name(r.dumps_disabled),
            tracing_blocked: hardening_name(r.tracing_blocked),
        }
    }
}

/// State of the core and of this process.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct StatusDto {
    state: &'static str,
    auto_lock_s: u64,
    clipboard_clear_s: u64,
    core_version: String,
    core_hardening: HardeningDto,
    app_hardening: Option<HardeningDto>,
    app_version: &'static str,
}

impl StatusDto {
    /// `absent`, `locked` or `unlocked`.
    #[must_use]
    pub fn state(&self) -> &'static str {
        self.state
    }

    fn new(s: StatusInfo, app: Option<HardeningReport>) -> StatusDto {
        StatusDto {
            state: match s.state {
                VaultState::Absent => "absent",
                VaultState::Locked => "locked",
                VaultState::Unlocked => "unlocked",
            },
            auto_lock_s: s.auto_lock_s,
            clipboard_clear_s: s.clipboard_clear_s,
            core_version: s.core_version,
            core_hardening: s.hardening.into(),
            app_hardening: app.map(|r| HardeningDto {
                // Never attempted in this process (see `link`), whatever the system allows.
                memory_locked: "not_attempted",
                ..r.into()
            }),
            app_version: env!("CARGO_PKG_VERSION"),
        }
    }
}

fn type_name(t: u64) -> &'static str {
    match t {
        1 => "password",
        2 => "ssh_key",
        3 => "totp",
        4 => "passkey",
        5 => "note",
        6 => "file",
        7 => "ssh_connection",
        8 => "rdp_connection",
        9 => "profile",
        _ => "unknown",
    }
}

/// One of the other logins of a secret (ADR 0107): shown like the main one.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoginDto {
    value: Zeroizing<String>,
    #[serde(default)]
    label: Option<Zeroizing<String>>,
}

impl From<Login> for LoginDto {
    fn from(l: Login) -> Self {
        LoginDto {
            value: l.value,
            label: l.label,
        }
    }
}

/// Checks a list of logins to write or to remove.
fn checked_logins(items: Vec<LoginDto>) -> Result<Vec<Login>, DesktopError> {
    if items.len() > MAX_MERGED_LOGINS {
        return Err(DesktopError::Invalid("invalid.inconsistent_change"));
    }
    items
        .into_iter()
        .map(|l| {
            if l.value.len() > MAX_LOGIN
                || l.label.as_ref().is_some_and(|s| s.len() > MAX_LOGIN_LABEL)
            {
                return Err(DesktopError::Invalid("invalid.value_too_long"));
            }
            let label = l.label.as_ref().map(|s| s.as_str());
            let login = Login::new(&l.value, label.filter(|s| !s.is_empty()));
            if login.is_valid() {
                Ok(login)
            } else {
                Err(DesktopError::Invalid("invalid.inconsistent_change"))
            }
        })
        .collect()
}

/// A secret in the list (index data only).
#[derive(Clone, Serialize)]
pub struct EntryDto {
    locker: String,
    id: String,
    kind: &'static str,
    title: Zeroizing<String>,
    username: Option<Zeroizing<String>>,
    /// Other logins, when the core knows them (API version 24).
    logins: Vec<LoginDto>,
    hosts: Vec<String>,
    tags: Vec<Zeroizing<String>>,
    favorite: bool,
    trash: bool,
}

impl From<ListEntry> for EntryDto {
    fn from(e: ListEntry) -> Self {
        EntryDto {
            locker: hex(&e.locker),
            id: hex(&e.id),
            kind: type_name(e.secret_type),
            title: e.title,
            username: e.username,
            logins: e.logins.into_iter().map(Into::into).collect(),
            hosts: e.hosts,
            tags: e.tags,
            favorite: e.favorite,
            trash: e.state == 1,
        }
    }
}

/// A locker in the list.
#[derive(Clone, Serialize)]
pub struct LockerDto {
    id: String,
    name: Zeroizing<String>,
    personal: bool,
}

impl From<LockerEntry> for LockerDto {
    fn from(l: LockerEntry) -> Self {
        LockerDto {
            id: hex(&l.id),
            name: l.name,
            personal: l.personal,
        }
    }
}

/// The listing.
#[derive(Clone, Serialize)]
pub struct ListDto {
    entries: Vec<EntryDto>,
    lockers: Vec<LockerDto>,
}

impl std::fmt::Debug for ListDto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Counts only: titles and user names stay out of debug output.
        write!(
            f,
            "ListDto({} entries, {} lockers)",
            self.entries.len(),
            self.lockers.len()
        )
    }
}

/// Kind of a new secret.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NewKind {
    /// Password.
    Password,
    /// Note.
    Note,
}

/// A secret to create.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewSecret {
    kind: NewKind,
    locker: Option<String>,
    title: Zeroizing<String>,
    #[serde(default)]
    username: Option<Zeroizing<String>>,
    #[serde(default)]
    password: Option<Zeroizing<String>>,
    /// Other logins of a password; the locker is then named.
    #[serde(default)]
    logins: Vec<LoginDto>,
    #[serde(default)]
    notes: Option<Zeroizing<String>>,
    #[serde(default)]
    urls: Vec<Zeroizing<String>>,
    #[serde(default)]
    tags: Vec<Zeroizing<String>>,
    #[serde(default)]
    favorite: bool,
}

/// Changes to a secret: fields to set (absent: unchanged), fields to clear.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct SecretChanges {
    #[serde(default)]
    title: Option<Zeroizing<String>>,
    #[serde(default)]
    username: Option<Zeroizing<String>>,
    #[serde(default)]
    password: Option<Zeroizing<String>>,
    #[serde(default)]
    notes: Option<Zeroizing<String>>,
    #[serde(default)]
    favorite: Option<bool>,
    #[serde(default)]
    clear: Vec<FieldName>,
    /// URLs and tags to add or remove: the difference the form computed from what
    /// [`AppState::secret_sets`] gave it (API version 15, ADR 0082).
    #[serde(default)]
    add_urls: Vec<Zeroizing<String>>,
    #[serde(default)]
    remove_urls: Vec<Zeroizing<String>>,
    #[serde(default)]
    add_tags: Vec<Zeroizing<String>>,
    #[serde(default)]
    remove_tags: Vec<Zeroizing<String>>,
    /// Other logins to add or remove, value and label (API version 24, ADR 0107).
    #[serde(default)]
    add_logins: Vec<LoginDto>,
    #[serde(default)]
    remove_logins: Vec<LoginDto>,
}

/// URLs and tags of a secret.
#[derive(Serialize)]
pub struct SetsDto {
    urls: Vec<Zeroizing<String>>,
    tags: Vec<Zeroizing<String>>,
}

impl SetsDto {
    /// URLs of the secret, in the vault's order.
    #[must_use]
    pub fn urls(&self) -> &[Zeroizing<String>] {
        &self.urls
    }
}

/// An application registered in a secret (ADR 0092 § 3), as the web view shows and names
/// it. Android is the only platform. No secret: a package name and a public fingerprint.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppLinkDto {
    /// Package name.
    package: String,
    /// SHA-256 of the signing certificate, 64 lower-case hexadecimal digits.
    fingerprint: String,
}

impl AppLinkDto {
    fn link(&self) -> Result<AppLink, DesktopError> {
        let link = from_hex::<32>(&self.fingerprint).map(|fingerprint| AppLink {
            platform: AppPlatform::Android,
            id: self.package.clone(),
            fingerprint,
        });
        link.filter(AppLink::is_valid)
            .ok_or(DesktopError::Invalid("invalid.id"))
    }
}

impl From<AppLink> for AppLinkDto {
    fn from(a: AppLink) -> Self {
        AppLinkDto {
            fingerprint: hex(&a.fingerprint),
            package: a.id,
        }
    }
}

/// Checks a list of URLs or tags to add or remove, and drops repeated elements.
fn checked_changes(
    items: Vec<Zeroizing<String>>,
    max_len: usize,
) -> Result<Vec<Zeroizing<String>>, DesktopError> {
    let mut out: Vec<Zeroizing<String>> = Vec::with_capacity(items.len());
    for i in checked_items(items, max_len)? {
        if !out.iter().any(|o| o.as_str() == i.as_str()) {
            out.push(i);
        }
    }
    Ok(out)
}

fn checked_text(t: Zeroizing<String>, max: usize) -> Result<ApiValue, DesktopError> {
    if t.len() > max {
        return Err(DesktopError::Invalid("invalid.value_too_long"));
    }
    Ok(ApiValue::Text(t))
}

/// Checks a list of URLs or tags: at most [`MAX_ITEMS`], none empty or too long.
fn checked_items(
    items: Vec<Zeroizing<String>>,
    max_len: usize,
) -> Result<Vec<Zeroizing<String>>, DesktopError> {
    if items.len() > MAX_ITEMS {
        return Err(DesktopError::Invalid("invalid.too_many_urls_or_tags"));
    }
    if items
        .iter()
        .any(|i| i.trim().is_empty() || i.len() > max_len)
    {
        return Err(DesktopError::Invalid("invalid.url_or_tag"));
    }
    Ok(items)
}

impl NewSecret {
    fn into_request(self) -> Result<Request, DesktopError> {
        if self.title.trim().is_empty() {
            return Err(DesktopError::Invalid("invalid.title_required"));
        }
        let locker = self.locker.as_deref().map(id16).transpose()?;
        let mut fields = vec![(Field::Title, checked_text(self.title, MAX_QUERY)?)];
        let secret_type = match self.kind {
            NewKind::Password => SecretType::Password,
            NewKind::Note => SecretType::Note,
        };
        if self.kind == NewKind::Note && (self.username.is_some() || self.password.is_some()) {
            return Err(DesktopError::Invalid("invalid.note_fields"));
        }
        for (f, v) in [
            (Field::Username, self.username),
            (Field::Password, self.password),
            (Field::Notes, self.notes),
        ] {
            if let Some(v) = v.filter(|v| !v.is_empty()) {
                fields.push((f, checked_text(v, MAX_TEXT)?));
            }
        }
        if self.favorite {
            fields.push((Field::Favorite, ApiValue::Bool(true)));
        }
        let urls = checked_items(self.urls, MAX_URL)?;
        let tags = checked_items(self.tags, MAX_TAG)?;
        let logins = checked_logins(self.logins)?;
        if logins.is_empty() {
            return Ok(Request::Create {
                locker,
                secret_type,
                fields,
                urls,
                tags,
            });
        }
        let (NewKind::Password, Some(locker)) = (self.kind, locker) else {
            return Err(DesktopError::Invalid("invalid.inconsistent_change"));
        };
        Ok(Request::CreateIn {
            locker,
            folder: None,
            secret_type,
            fields,
            urls,
            tags,
            logins,
        })
    }
}

impl SecretChanges {
    fn into_request(self, selector: Selector) -> Result<Request, DesktopError> {
        let mut set = Vec::new();
        if let Some(t) = self.title {
            if t.trim().is_empty() {
                return Err(DesktopError::Invalid("invalid.title_required"));
            }
            set.push((Field::Title, checked_text(t, MAX_QUERY)?));
        }
        for (f, v) in [
            (Field::Username, self.username),
            (Field::Password, self.password),
            (Field::Notes, self.notes),
        ] {
            if let Some(v) = v {
                set.push((f, checked_text(v, MAX_TEXT)?));
            }
        }
        if let Some(b) = self.favorite {
            set.push((Field::Favorite, ApiValue::Bool(b)));
        }
        let clear: Vec<Field> = self.clear.iter().map(|f| f.field()).collect();
        if clear.contains(&Field::Title) {
            return Err(DesktopError::Invalid("invalid.title_required"));
        }
        let sets = SetChanges {
            add_urls: checked_changes(self.add_urls, MAX_URL)?,
            remove_urls: checked_changes(self.remove_urls, MAX_URL)?,
            add_tags: checked_changes(self.add_tags, MAX_TAG)?,
            remove_tags: checked_changes(self.remove_tags, MAX_TAG)?,
            add_logins: checked_logins(self.add_logins)?,
            remove_logins: checked_logins(self.remove_logins)?,
            ..SetChanges::default()
        };
        if set.is_empty() && clear.is_empty() && sets.is_empty() {
            return Err(DesktopError::Invalid("invalid.no_change"));
        }
        let both = |a: &[Zeroizing<String>], r: &[Zeroizing<String>]| {
            a.iter().any(|x| r.iter().any(|y| x.as_str() == y.as_str()))
        };
        if set.len() + clear.len() > MAX_FIELDS
            || set.iter().any(|(f, _)| clear.contains(f))
            || both(&sets.add_urls, &sets.remove_urls)
            || both(&sets.add_tags, &sets.remove_tags)
            || sets
                .add_logins
                .iter()
                .any(|l| sets.remove_logins.contains(l))
        {
            return Err(DesktopError::Invalid("invalid.inconsistent_change"));
        }
        Ok(Request::Update {
            selector,
            set,
            clear,
            sets,
        })
    }
}

pub(crate) fn check_master(password: &str) -> Result<(), DesktopError> {
    if password.is_empty() || password.len() > MAX_PASSWORD {
        return Err(DesktopError::Invalid("invalid.master_password_bytes"));
    }
    Ok(())
}

// -----------------------------------------------------------------------------------------
// Logic of the commands, testable without a web view
// -----------------------------------------------------------------------------------------

impl AppState {
    /// State of the core.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn status(&self) -> Result<StatusDto, DesktopError> {
        let (info, app) = self.with_link(|l| Ok((l.status()?, l.hardening())))?;
        if info.state != VaultState::Unlocked {
            self.forget();
        }
        Ok(StatusDto::new(info, app))
    }

    /// Creates the vault (it is then unlocked).
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn create_vault(
        &self,
        password: Zeroizing<String>,
        confirmation: Zeroizing<String>,
    ) -> Result<(), DesktopError> {
        check_master(&password)?;
        if !master_long_enough(&password) {
            return Err(DesktopError::Refused(ErrorReply::new(
                ErrorCode::PasswordTooShort,
            )));
        }
        if !hirzla_crypto::util::constant_time_eq(password.as_bytes(), confirmation.as_bytes()) {
            return Err(DesktopError::Mismatch);
        }
        drop(confirmation);
        self.call(&Request::Init {
            password,
            kdf: None,
        })
        .map(drop)
    }

    /// Unlocks the vault.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn unlock(&self, password: Zeroizing<String>) -> Result<(), DesktopError> {
        check_master(&password)?;
        self.call(&Request::Unlock { password }).map(drop)
    }

    /// Locks the vault.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn lock(&self) -> Result<(), DesktopError> {
        self.forget();
        self.call(&Request::Lock).map(drop)
    }

    /// Lists the secrets.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn list(
        &self,
        query: Option<Zeroizing<String>>,
        trash: bool,
    ) -> Result<ListDto, DesktopError> {
        let query = query.filter(|q| !q.trim().is_empty());
        if query.as_ref().is_some_and(|q| q.len() > MAX_QUERY) {
            return Err(DesktopError::Invalid("invalid.search_too_long"));
        }
        let request = |logins| Request::List {
            query: query.clone(),
            include_trash: trash,
            logins,
        };
        let reply = match self.call(&request(true)) {
            // An older core gives the main logins only.
            Err(DesktopError::Refused(e)) if e.code == ErrorCode::UnsupportedVersion => {
                self.call(&request(false))?
            }
            other => other?,
        };
        match reply {
            Reply::List { entries, lockers } => Ok(ListDto {
                entries: entries.into_iter().map(Into::into).collect(),
                lockers: lockers.into_iter().map(Into::into).collect(),
            }),
            _ => Err(DesktopError::Protocol),
        }
    }

    pub(crate) fn read_text(
        &self,
        target: &SecretRef,
        field: FieldName,
    ) -> Result<Zeroizing<String>, DesktopError> {
        match self.call(&Request::Read {
            selector: target.selector()?,
            field: field.field(),
        })? {
            Reply::Value(ApiValue::Text(t)) => Ok(t),
            Reply::Value(ApiValue::Bool(_)) => Err(DesktopError::Invalid("invalid.not_text_field")),
            _ => Err(DesktopError::Protocol),
        }
    }

    /// One field of one secret, for display.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn reveal(
        &self,
        target: &SecretRef,
        field: FieldName,
    ) -> Result<Zeroizing<String>, DesktopError> {
        self.read_text(target, field)
    }

    /// Copies one field of one secret to the clipboard; returns the clearing delay.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn copy_field(&self, target: &SecretRef, field: FieldName) -> Result<u64, DesktopError> {
        let value = self.read_text(target, field)?;
        let delay = self.with_link(|l| l.status())?.clipboard_clear_s;
        self.clipboard.copy(value, delay)
    }

    /// Copies one of the other logins of a secret; returns the clearing delay. The web view
    /// names it, and only a value the secret holds is copied.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn copy_login(
        &self,
        target: &SecretRef,
        login: &Zeroizing<String>,
    ) -> Result<u64, DesktopError> {
        let logins = match self.call(&Request::ReadLogins {
            selector: target.selector()?,
        })? {
            Reply::Logins(l) => l,
            _ => return Err(DesktopError::Protocol),
        };
        let held = logins
            .into_iter()
            .find(|l| l.value.as_str() == login.as_str())
            .ok_or_else(|| DesktopError::Refused(ErrorReply::new(ErrorCode::NotFound)))?;
        let delay = self.with_link(|l| l.status())?.clipboard_clear_s;
        self.clipboard.copy(held.value, delay)
    }

    /// Creates a secret.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn create_secret(&self, input: NewSecret) -> Result<SecretRef, DesktopError> {
        match self.call(&input.into_request()?)? {
            Reply::Created { locker, id } => Ok(SecretRef {
                locker: hex(&locker),
                id: hex(&id),
            }),
            _ => Err(DesktopError::Protocol),
        }
    }

    /// Changes a secret.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn update_secret(
        &self,
        target: &SecretRef,
        changes: SecretChanges,
    ) -> Result<(), DesktopError> {
        self.call(&changes.into_request(target.selector()?)?)
            .map(drop)
    }

    /// URLs and tags of a secret, for the form that changes them.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn secret_sets(&self, target: &SecretRef) -> Result<SetsDto, DesktopError> {
        match self.call(&Request::ReadSets {
            selector: target.selector()?,
        })? {
            Reply::Sets { urls, tags } => Ok(SetsDto { urls, tags }),
            _ => Err(DesktopError::Protocol),
        }
    }

    /// The applications registered in a secret (`ReadApps`, API version 21).
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn app_links(&self, target: &SecretRef) -> Result<Vec<AppLinkDto>, DesktopError> {
        match self.call(&Request::ReadApps {
            selector: target.selector()?,
        })? {
            Reply::Apps(apps) => Ok(apps.into_iter().map(Into::into).collect()),
            _ => Err(DesktopError::Protocol),
        }
    }

    /// Removes one application from a secret: its next fill there asks for the confirmation
    /// again. An application is only added on the device that read its certificate.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn remove_app_link(
        &self,
        target: &SecretRef,
        app: &AppLinkDto,
    ) -> Result<(), DesktopError> {
        self.call(&Request::Update {
            selector: target.selector()?,
            set: Vec::new(),
            clear: Vec::new(),
            sets: SetChanges {
                remove_apps: vec![app.link()?],
                ..SetChanges::default()
            },
        })
        .map(drop)
    }

    /// Moves a secret to the trash, or purges it.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn delete_secret(&self, target: &SecretRef, purge: bool) -> Result<(), DesktopError> {
        self.call(&Request::Delete {
            selector: target.selector()?,
            purge,
        })
        .map(drop)
    }

    /// Generates a password (kept for [`AppState::copy_generated`]).
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn generate(&self, options: GenerateOptions) -> Result<Zeroizing<String>, DesktopError> {
        if !GENERATE_LENGTH.contains(&u64::from(options.length)) {
            return Err(DesktopError::Invalid("invalid.length_range"));
        }
        let mut mask = 0;
        for (on, bit) in [
            (options.lower, classes::LOWER),
            (options.upper, classes::UPPER),
            (options.digits, classes::DIGITS),
            (options.symbols, classes::SYMBOLS),
        ] {
            if on {
                mask |= bit;
            }
        }
        if mask == 0 {
            return Err(DesktopError::Invalid("invalid.charset_required"));
        }
        match self.call(&Request::Generate {
            length: options.length,
            classes: mask,
        })? {
            Reply::Generated(p) => {
                *guard(&self.generated) = Some(p.clone());
                Ok(p)
            }
            _ => Err(DesktopError::Protocol),
        }
    }

    /// Copies the last generated password; returns the clearing delay.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn copy_generated(&self) -> Result<u64, DesktopError> {
        let value = guard(&self.generated)
            .clone()
            .ok_or(DesktopError::Invalid("invalid.nothing_generated"))?;
        let delay = self
            .with_link(|l| l.status())
            .map_or(0, |s| s.clipboard_clear_s);
        self.clipboard.copy(value, delay)
    }

    /// Imports the CSV file at `path`.
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn import_csv_file(&self, path: &std::path::Path) -> Result<ImportReport, DesktopError> {
        let text = import::read_file(path)?;
        self.with_link(|l| import::import_csv_text(&text, l))
    }
}

/// Options of the generator.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerateOptions {
    length: u32,
    lower: bool,
    upper: bool,
    digits: bool,
    symbols: bool,
}

// -----------------------------------------------------------------------------------------
// Tauri commands
// -----------------------------------------------------------------------------------------

pub(crate) type State<'a> = tauri::State<'a, AppState>;

/// Runs `f` on the main thread (where the system's dialogs must open) and waits for its
/// answer; `None` is a dialog closed without a choice.
pub(crate) fn on_main_thread<T: Send + 'static>(
    window: &tauri::WebviewWindow,
    f: impl FnOnce(&tauri::WebviewWindow) -> Option<T> + Send + 'static,
) -> Result<T, DesktopError> {
    let (tx, rx) = std::sync::mpsc::channel();
    let parent = window.clone();
    window
        .run_on_main_thread(move || {
            let _ = tx.send(f(&parent));
        })
        .map_err(|_| DesktopError::Invalid("invalid.file_picker"))?;
    rx.recv()
        .map_err(|_| DesktopError::Cancelled)?
        .ok_or(DesktopError::Cancelled)
}

/// See [`AppState::status`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn app_status(state: State<'_>) -> Result<StatusDto, DesktopError> {
    state.status()
}

/// See [`AppState::create_vault`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn create_vault(
    state: State<'_>,
    password: Zeroizing<String>,
    confirmation: Zeroizing<String>,
) -> Result<(), DesktopError> {
    state.create_vault(password, confirmation)
}

/// See [`AppState::unlock`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn unlock(state: State<'_>, password: Zeroizing<String>) -> Result<(), DesktopError> {
    state.unlock(password)
}

/// See [`AppState::lock`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn lock(state: State<'_>) -> Result<(), DesktopError> {
    state.lock()
}

/// See [`AppState::list`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn list_secrets(
    state: State<'_>,
    query: Option<Zeroizing<String>>,
    trash: bool,
) -> Result<ListDto, DesktopError> {
    state.list(query, trash)
}

/// See [`AppState::reveal`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn reveal_field(
    state: State<'_>,
    target: SecretRef,
    field: FieldName,
) -> Result<Zeroizing<String>, DesktopError> {
    state.reveal(&target, field)
}

/// See [`AppState::copy_field`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn copy_field(
    state: State<'_>,
    target: SecretRef,
    field: FieldName,
) -> Result<u64, DesktopError> {
    state.copy_field(&target, field)
}

/// See [`AppState::copy_login`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn copy_login(
    state: State<'_>,
    target: SecretRef,
    login: Zeroizing<String>,
) -> Result<u64, DesktopError> {
    state.copy_login(&target, &login)
}

/// See [`AppState::create_secret`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn create_secret(state: State<'_>, secret: NewSecret) -> Result<SecretRef, DesktopError> {
    state.create_secret(secret)
}

/// See [`AppState::update_secret`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn update_secret(
    state: State<'_>,
    target: SecretRef,
    changes: SecretChanges,
) -> Result<(), DesktopError> {
    state.update_secret(&target, changes)
}

/// See [`AppState::secret_sets`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn secret_sets(state: State<'_>, target: SecretRef) -> Result<SetsDto, DesktopError> {
    state.secret_sets(&target)
}

/// See [`AppState::app_links`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn app_links(state: State<'_>, target: SecretRef) -> Result<Vec<AppLinkDto>, DesktopError> {
    state.app_links(&target)
}

/// See [`AppState::remove_app_link`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn remove_app_link(
    state: State<'_>,
    target: SecretRef,
    app: AppLinkDto,
) -> Result<(), DesktopError> {
    state.remove_app_link(&target, &app)
}

/// See [`AppState::delete_secret`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn delete_secret(state: State<'_>, target: SecretRef, purge: bool) -> Result<(), DesktopError> {
    state.delete_secret(&target, purge)
}

/// See [`AppState::generate`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn generate_password(
    state: State<'_>,
    options: GenerateOptions,
) -> Result<Zeroizing<String>, DesktopError> {
    state.generate(options)
}

/// See [`AppState::copy_generated`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn copy_generated(state: State<'_>) -> Result<u64, DesktopError> {
    state.copy_generated()
}

/// Asks for a CSV file with the system's file picker, opened by this process (the web view
/// gets no file system access), then imports it.
#[tauri::command(async, rename_all = "snake_case")]
pub fn import_csv(
    state: State<'_>,
    window: tauri::WebviewWindow,
) -> Result<ImportReport, DesktopError> {
    let path = on_main_thread(&window, |parent| {
        rfd::FileDialog::new()
            .set_title(i18n::t("dialog.import_csv"))
            .add_filter("CSV", &["csv", "txt"])
            .set_parent(parent)
            .pick_file()
    })?;
    state.import_csv_file(&path)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]
    use super::*;

    fn z(s: &str) -> Zeroizing<String> {
        Zeroizing::new(s.to_owned())
    }

    const L: &str = "00112233445566778899aabbccddeeff";

    /// ADR 0105 § 3: the small window hides so that the copy can be pasted; it stays until
    /// its delay, while closing the usual window, a change of vault and a lock clear it.
    #[test]
    fn the_copy_outlives_the_small_window_only() {
        let app = AppState::new(Err(DesktopError::Clipboard));
        app.clipboard
            .pretend_copied(Zeroizing::new("scellé".to_owned()));
        app.forget_all_but_the_copy();
        assert!(app.clipboard.holds_a_copy());
        app.forget();
        assert!(!app.clipboard.holds_a_copy());
        app.clipboard
            .pretend_copied(Zeroizing::new("scellé".to_owned()));
        app.lock_all();
        assert!(!app.clipboard.holds_a_copy());
    }

    #[test]
    fn identifiers_round_trip_and_bad_ones_are_refused() {
        let id = id16(L).unwrap();
        assert_eq!(hex(&id), L);
        for bad in [
            "",
            "0011",
            "00112233445566778899AABBCCDDEEFF",
            "00112233445566778899aabbccddeefg",
            "00112233445566778899aabbccddeeff00",
            "é0112233445566778899aabbccddeef",
        ] {
            assert!(id16(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn unknown_keys_and_fields_from_the_web_view_are_refused() {
        assert!(serde_json::from_str::<SecretRef>(&format!(
            r#"{{"locker":"{L}","id":"{L}","x":1}}"#
        ))
        .is_err());
        assert!(serde_json::from_str::<FieldName>(r#""master_key""#).is_err());
        assert!(serde_json::from_str::<FieldName>(r#""favorite""#).is_err());
        assert!(serde_json::from_str::<NewSecret>(
            r#"{"kind":"password","locker":null,"title":"t","admin":true}"#
        )
        .is_err());
        assert!(serde_json::from_str::<NewSecret>(
            r#"{"kind":"ssh_key","locker":null,"title":"t"}"#
        )
        .is_err());
        assert!(serde_json::from_str::<GenerateOptions>(
            r#"{"length":20,"lower":true,"upper":true,"digits":true,"symbols":true,"seed":1}"#
        )
        .is_err());
    }

    #[test]
    fn other_logins_are_checked_before_the_core() {
        let new = |json: &str| {
            serde_json::from_str::<NewSecret>(json)
                .unwrap()
                .into_request()
        };
        let r = new(&format!(
            r#"{{"kind":"password","locker":"{L}","title":"t","logins":[{{"value":"06 12","label":"téléphone"}}]}}"#
        ))
        .unwrap();
        assert!(matches!(r, Request::CreateIn { logins, .. }
            if logins == vec![Login::new("06 12", Some("téléphone"))]));
        // No locker named, a note, an empty login, an unknown key.
        assert!(
            new(r#"{"kind":"password","locker":null,"title":"t","logins":[{"value":"a"}]}"#)
                .is_err()
        );
        assert!(new(&format!(
            r#"{{"kind":"note","locker":"{L}","title":"t","logins":[{{"value":"a"}}]}}"#
        ))
        .is_err());
        assert!(new(&format!(
            r#"{{"kind":"password","locker":"{L}","title":"t","logins":[{{"value":""}}]}}"#
        ))
        .is_err());
        assert!(serde_json::from_str::<LoginDto>(r#"{"value":"a","main":true}"#).is_err());

        let change = |json: &str| {
            serde_json::from_str::<SecretChanges>(json)
                .unwrap()
                .into_request(Selector::Id {
                    locker: [1; 16],
                    id: [2; 16],
                })
        };
        assert!(change(
            r#"{"add_logins":[{"value":"a","label":"b"}],"remove_logins":[{"value":"a"}]}"#
        )
        .is_ok());
        assert!(
            change(r#"{"add_logins":[{"value":"a"}],"remove_logins":[{"value":"a"}]}"#).is_err()
        );
        let long = "x".repeat(MAX_LOGIN + 1);
        assert!(change(&format!(r#"{{"add_logins":[{{"value":"{long}"}}]}}"#)).is_err());
    }

    #[test]
    fn new_secret_becomes_a_create_request() {
        let s: NewSecret = serde_json::from_str(
            r#"{"kind":"password","locker":null,"title":"Banque","username":"bob","password":"pw","notes":"","urls":["https://b.example"],"tags":["perso"],"favorite":true}"#,
        )
        .unwrap();
        match s.into_request().unwrap() {
            Request::Create {
                locker,
                secret_type,
                fields,
                urls,
                tags,
            } => {
                assert!(locker.is_none());
                assert_eq!(secret_type, SecretType::Password);
                let keys: Vec<Field> = fields.iter().map(|(f, _)| *f).collect();
                // The empty note is not sent.
                assert_eq!(
                    keys,
                    [
                        Field::Title,
                        Field::Username,
                        Field::Password,
                        Field::Favorite
                    ]
                );
                assert_eq!(urls.len(), 1);
                assert_eq!(tags.len(), 1);
            }
            _ => panic!(),
        }
    }

    #[test]
    fn invalid_new_secrets_are_refused() {
        let base = || NewSecret {
            kind: NewKind::Password,
            locker: None,
            title: z("t"),
            username: None,
            password: None,
            logins: Vec::new(),
            notes: None,
            urls: Vec::new(),
            tags: Vec::new(),
            favorite: false,
        };
        let mut s = base();
        s.title = z("  ");
        assert!(s.into_request().is_err());
        let mut s = base();
        s.kind = NewKind::Note;
        s.password = Some(z("pw"));
        assert!(s.into_request().is_err());
        let mut s = base();
        s.urls = vec![z("")];
        assert!(s.into_request().is_err());
        let mut s = base();
        s.tags = vec![z("t"); MAX_ITEMS + 1];
        assert!(s.into_request().is_err());
        let mut s = base();
        s.password = Some(Zeroizing::new("x".repeat(MAX_TEXT + 1)));
        assert!(s.into_request().is_err());
        let mut s = base();
        s.locker = Some("pas-un-identifiant".into());
        assert!(s.into_request().is_err());
    }

    #[test]
    fn changes_are_checked() {
        let sel = || Selector::Id {
            locker: [0; 16],
            id: [1; 16],
        };
        assert!(SecretChanges::default().into_request(sel()).is_err());
        let c = SecretChanges {
            password: Some(z("n")),
            clear: vec![FieldName::Password],
            ..SecretChanges::default()
        };
        assert!(c.into_request(sel()).is_err());
        let c = SecretChanges {
            clear: vec![FieldName::Title],
            ..SecretChanges::default()
        };
        assert!(c.into_request(sel()).is_err());
        let c = SecretChanges {
            title: Some(z("")),
            ..SecretChanges::default()
        };
        assert!(c.into_request(sel()).is_err());
        let c = SecretChanges {
            favorite: Some(false),
            clear: vec![FieldName::Notes],
            ..SecretChanges::default()
        };
        match c.into_request(sel()).unwrap() {
            Request::Update { set, clear, .. } => {
                assert_eq!(set.len(), 1);
                assert_eq!(clear, [Field::Notes]);
            }
            _ => panic!(),
        }
        // URLs and tags alone are a change; repeated elements are sent once.
        let c = SecretChanges {
            add_urls: vec![z("https://a.example"), z("https://a.example")],
            remove_tags: vec![z("vieux")],
            ..SecretChanges::default()
        };
        match c.into_request(sel()).unwrap() {
            Request::Update { set, sets, .. } => {
                assert!(set.is_empty());
                assert_eq!(sets.add_urls.len(), 1);
                assert_eq!(sets.remove_tags.len(), 1);
            }
            _ => panic!(),
        }
        // Added and removed at once, empty, or longer than the vault keeps: refused.
        for c in [
            SecretChanges {
                add_tags: vec![z("t")],
                remove_tags: vec![z("t")],
                ..SecretChanges::default()
            },
            SecretChanges {
                add_urls: vec![z(" ")],
                ..SecretChanges::default()
            },
            SecretChanges {
                add_tags: vec![z(&"x".repeat(MAX_TAG + 1))],
                ..SecretChanges::default()
            },
        ] {
            assert!(c.into_request(sel()).is_err());
        }
    }

    #[test]
    fn master_password_bounds() {
        assert!(check_master("").is_err());
        assert!(check_master(&"x".repeat(MAX_PASSWORD + 1)).is_err());
        assert!(check_master("x").is_ok());
    }
}
