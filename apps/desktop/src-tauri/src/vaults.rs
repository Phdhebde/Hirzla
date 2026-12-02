//! The vaults of this device (ADR 0085, `docs/api-locale.md` § 25.10).
//!
//! The application keeps one link per registered vault, each to the core of that vault, and
//! one **active vault**: every command of the web view talks to the core of the active
//! vault, since one connection talks to one vault and no message names a vault.
//!
//! - What spans several vaults (their states, the common search, the call for the window,
//!   locking everything) asks every core at once, each on its own thread, and waits a
//!   bounded time: a core that does not answer never delays the others.
//! - This process hardens itself only after it has tried the core of every registered
//!   vault: on Linux a hardened process cannot be recognised by a core it joins afterwards.
//! - A vault of more is created by a provisional core (§ 25.9); it ends locked at its own
//!   core. No password is kept, and nothing read from one core is ever sent to another.

use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{Arc, Mutex, TryLockError};
use std::time::{Duration, Instant};

use hirzla_core::client::creation::VaultCreation;
use hirzla_core::client::router::VaultRouter;
use hirzla_core::proto::{
    ErrorCode, ErrorReply, ListEntry, Reply, Request, StatusInfo, VaultState, MAX_QUERY,
};
use hirzla_core::registry::{self, RegistryError, VaultEntry, MAX_VAULTS};
use hirzla_core::selfmode::proto::{SelfRequest, SystemEventKind};
use hirzla_core::server_mode::proto::{ServerReply, ServerRequest};
use hirzla_vault::model::Id16;
use serde::Serialize;
use zeroize::Zeroizing;

use crate::commands::{check_new_master, guard, hex, id16, AppState, EntryDto, State};
use crate::error::DesktopError;
use crate::link::{another_instance_shown, CoreLink, LinkConfig, ProcessHardening, START_TIMEOUT};
use crate::servermode::{text_arg, JoinedDto};

/// Time given to the cores of the registered vaults to accept this process at start.
const CONNECT_PHASE: Duration = Duration::from_secs(12);
/// Time given to each core to say its state.
const STATE_TIMEOUT: Duration = Duration::from_secs(2);
/// Time given to each open vault to answer the common search.
const SEARCH_TIMEOUT: Duration = Duration::from_secs(3);
/// Most results of the common search taken from one vault.
const SEARCH_PER_VAULT: usize = 50;

/// A link shared between the commands and the threads that ask every core at once.
pub(crate) type SharedLink = Arc<Mutex<CoreLink>>;

/// One vault the application holds: its registry entry (none outside the registry) and the
/// link to its core.
#[derive(Clone)]
struct Slot {
    entry: Option<VaultEntry>,
    link: SharedLink,
}

/// The vaults of this device as the application holds them.
pub struct VaultSet {
    /// The registry and the routes; `None` outside the registry (`HIRZLA_SOCKET`,
    /// `HIRZLA_VAULT`, tests): a single core, as before the registry existed.
    router: Option<VaultRouter>,
    core: PathBuf,
    start_cores: bool,
    harden: bool,
    hardening: Arc<ProcessHardening>,
    slots: Vec<Slot>,
    active: Option<Id16>,
    /// The cores were tried once, and this process may harden itself.
    started: bool,
    /// Why no vault can be reached at all (a refused registry, no core executable).
    failure: Option<DesktopError>,
}

impl VaultSet {
    /// A single link outside the vault registry.
    #[must_use]
    pub fn single(link: Result<CoreLink, DesktopError>) -> VaultSet {
        let (slots, failure) = match link {
            Ok(link) => (
                vec![Slot {
                    entry: None,
                    link: Arc::new(Mutex::new(link)),
                }],
                None,
            ),
            Err(e) => (Vec::new(), Some(e)),
        };
        VaultSet {
            router: None,
            core: PathBuf::new(),
            start_cores: false,
            harden: false,
            hardening: ProcessHardening::new(),
            slots,
            active: None,
            started: true,
            failure,
        }
    }

    /// The vaults of the registry of `router`, each with a link to its core `core`.
    /// `start_cores`: start a core that does not run; `harden`: harden this process once
    /// the cores were tried.
    #[must_use]
    pub fn for_device(
        router: VaultRouter,
        core: PathBuf,
        start_cores: bool,
        harden: bool,
    ) -> VaultSet {
        let mut set = VaultSet {
            router: Some(router),
            core,
            start_cores,
            harden,
            hardening: ProcessHardening::new(),
            slots: Vec::new(),
            active: None,
            started: false,
            failure: None,
        };
        if let Err(e) = set.reload() {
            set.failure = Some(e);
        }
        set
    }

    /// Reads the registry again and rebuilds the slots: a vault still registered at the
    /// same file keeps its link, hence its connection.
    fn reload(&mut self) -> Result<(), DesktopError> {
        let Some(router) = &self.router else {
            return Ok(());
        };
        let registry = router.registry().map_err(DesktopError::Registry)?;
        let mut slots = Vec::with_capacity(registry.vaults().len());
        for entry in registry.vaults() {
            let kept = self.slots.iter().find(|s| {
                s.entry
                    .as_ref()
                    .is_some_and(|e| e.vault_id == entry.vault_id && e.path == entry.path)
            });
            let link = match kept {
                Some(slot) => Arc::clone(&slot.link),
                None => Arc::new(Mutex::new(CoreLink::sharing(
                    LinkConfig {
                        route: router.route_of(entry)?,
                        core: self.core.clone(),
                        start_core: self.start_cores,
                        harden: self.harden,
                    },
                    Arc::clone(&self.hardening),
                ))),
            };
            slots.push(Slot {
                entry: Some(entry.clone()),
                link,
            });
        }
        self.slots = slots;
        let known = |id: Id16| registry.vaults().iter().any(|e| e.vault_id == id);
        if !self.active.is_some_and(known) {
            self.active = registry
                .default_entry()
                .or(registry.vaults().first())
                .map(|e| e.vault_id);
        }
        self.failure = None;
        Ok(())
    }

    /// Whether another instance of the application listens behind the core of one of these
    /// vaults, and was asked to show its window (`ShowApp`, ADR 0071). No core is started.
    #[must_use]
    pub fn another_instance_shown(&self) -> bool {
        self.slots
            .iter()
            .any(|s| another_instance_shown(guard(&s.link).config()))
    }

    fn active_index(&self) -> Option<usize> {
        match self.active {
            Some(id) => self
                .slots
                .iter()
                .position(|s| s.entry.as_ref().is_some_and(|e| e.vault_id == id)),
            None if self.slots.is_empty() => None,
            None => Some(0),
        }
    }

    fn slot_of(&self, id: Id16) -> Result<&Slot, DesktopError> {
        self.slots
            .iter()
            .find(|s| s.entry.as_ref().is_some_and(|e| e.vault_id == id))
            .ok_or(DesktopError::Registry(RegistryError::UnknownAlias))
    }

    /// Why a vault cannot be added from the application now, if it cannot.
    fn add_refusal(&self) -> Option<DesktopError> {
        if self.router.is_none() {
            Some(DesktopError::Invalid(
                "Cette instance parle à un seul noyau (HIRZLA_SOCKET ou HIRZLA_VAULT) : la \
                 liste des coffres n'est pas utilisée.",
            ))
        } else if self.slots.len() >= MAX_VAULTS {
            Some(DesktopError::Registry(RegistryError::TooManyVaults))
        } else if self.hardening.blocks_new_connections() {
            Some(DesktopError::RestartNeeded)
        } else {
            None
        }
    }
}

/// What one thread of [`fan_out`] obtained from one core.
enum Outcome<T> {
    /// The answer.
    Done(T),
    /// The link is held by another request, or the core did not answer in time.
    Busy,
}

/// Runs `f` on every link at once, each on its own thread, and waits for them at most
/// `timeout`. With `wait_for_link`, a thread waits for a link another request holds;
/// otherwise such a link is reported busy at once. A thread still waiting for its core at
/// the deadline is left to finish alone: it holds no other link.
fn fan_out<T: Send + 'static>(
    links: Vec<SharedLink>,
    timeout: Duration,
    wait_for_link: bool,
    f: impl Fn(&mut CoreLink) -> T + Send + Sync + 'static,
) -> Vec<Outcome<T>> {
    let f = Arc::new(f);
    let (tx, rx) = mpsc::channel();
    let mut out: Vec<Outcome<T>> = links.iter().map(|_| Outcome::Busy).collect();
    let mut pending = 0usize;
    for (i, link) in links.into_iter().enumerate() {
        let (f, tx) = (Arc::clone(&f), tx.clone());
        let spawned = std::thread::Builder::new()
            .name("vault-link".into())
            .spawn(move || {
                let result = if wait_for_link {
                    Some(f(&mut guard(&link)))
                } else {
                    match link.try_lock() {
                        Ok(mut l) => Some(f(&mut l)),
                        Err(TryLockError::Poisoned(p)) => Some(f(&mut p.into_inner())),
                        Err(TryLockError::WouldBlock) => None,
                    }
                };
                let _ = tx.send((i, result));
            });
        if spawned.is_ok() {
            pending += 1;
        }
    }
    drop(tx);
    let deadline = Instant::now() + timeout;
    while pending > 0 {
        let left = deadline.saturating_duration_since(Instant::now());
        let Ok((i, result)) = rx.recv_timeout(left) else {
            break;
        };
        pending -= 1;
        if let (Some(slot), Some(result)) = (out.get_mut(i), result) {
            *slot = Outcome::Done(result);
        }
    }
    out
}

/// A vault in the selector.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct VaultDto {
    /// Vault identifier, hexadecimal; empty outside the registry.
    id: String,
    /// Alias: readable without unlocking, by definition.
    alias: String,
    /// File of the vault.
    path: String,
    /// `unlocked`, `locked`, `absent` (no file), `stopped` (core not running), `unreachable`
    /// (core refused or not trusted) or `busy` (no answer in time).
    state: &'static str,
    /// Default vault of the registry.
    default: bool,
    /// Vault the commands talk to.
    active: bool,
}

impl VaultDto {
    /// State of the vault.
    #[must_use]
    pub fn state(&self) -> &'static str {
        self.state
    }

    /// Alias of the vault.
    #[must_use]
    pub fn alias(&self) -> &str {
        &self.alias
    }

    /// Identifier of the vault, hexadecimal.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Whether the commands talk to this vault.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.active
    }
}

/// The vaults of this device and their states.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct VaultsDto {
    /// The vault registry is used; `false` for a single core outside it.
    registry: bool,
    /// The vaults, by rank.
    vaults: Vec<VaultDto>,
    /// A vault may be added from the application now.
    can_add: bool,
    /// Why not, when it may not: a message for the user.
    add_refusal: Option<String>,
}

impl VaultsDto {
    /// The vaults, by rank.
    #[must_use]
    pub fn vaults(&self) -> &[VaultDto] {
        &self.vaults
    }

    /// Whether a vault may be added from the application now.
    #[must_use]
    pub fn can_add(&self) -> bool {
        self.can_add
    }
}

/// One result of the common search: index data of one secret, and the vault it is in.
#[derive(Clone, Serialize)]
pub struct HitDto {
    /// Vault identifier, hexadecimal.
    vault: String,
    /// Alias of that vault.
    alias: String,
    /// The secret, as in the list of its vault.
    entry: EntryDto,
}

impl HitDto {
    /// Alias of the vault of this result.
    #[must_use]
    pub fn alias(&self) -> &str {
        &self.alias
    }

    /// Title of the secret.
    #[must_use]
    pub fn title(&self) -> &str {
        self.entry.title()
    }
}

/// Results of the common search.
#[derive(Clone, Serialize)]
pub struct SearchDto {
    /// The results, vault by vault in the order of the registry.
    hits: Vec<HitDto>,
    /// Aliases of the vaults that did not answer in time.
    unanswered: Vec<String>,
}

impl SearchDto {
    /// The results.
    #[must_use]
    pub fn hits(&self) -> &[HitDto] {
        &self.hits
    }

    /// Aliases of the vaults that did not answer in time.
    #[must_use]
    pub fn unanswered(&self) -> &[String] {
        &self.unanswered
    }
}

impl std::fmt::Debug for SearchDto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Counts only: titles and user names stay out of debug output.
        write!(f, "SearchDto({} hits)", self.hits.len())
    }
}

/// A vault added from the application.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AddedDto {
    /// Its identifier, hexadecimal: it is now the active vault, locked.
    id: String,
    /// Its alias.
    alias: String,
    /// The server it joined, when it was created to join one and the server accepted.
    joined: Option<JoinedDto>,
    /// The vault exists and is registered, but what followed its creation failed: a
    /// message for the user.
    warning: Option<String>,
}

impl AddedDto {
    /// Identifier of the new vault, hexadecimal.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// What failed after the creation, if anything.
    #[must_use]
    pub fn warning(&self) -> Option<&str> {
        self.warning.as_deref()
    }
}

fn state_name(outcome: &Outcome<Result<StatusInfo, DesktopError>>) -> &'static str {
    match outcome {
        Outcome::Done(Ok(s)) => match s.state {
            VaultState::Absent => "absent",
            VaultState::Locked => "locked",
            VaultState::Unlocked => "unlocked",
        },
        Outcome::Done(Err(DesktopError::CoreNotRunning | DesktopError::CoreLost)) => "stopped",
        Outcome::Done(Err(DesktopError::Registry(
            RegistryError::NoVault | RegistryError::NotAVault | RegistryError::VaultMismatch,
        ))) => "absent",
        Outcome::Done(Err(_)) => "unreachable",
        Outcome::Busy => "busy",
    }
}

fn no_vault() -> DesktopError {
    DesktopError::Refused(ErrorReply::new(ErrorCode::NoVault))
}

impl AppState {
    /// State over the vaults of the registry of `router` (see [`VaultSet::for_device`]).
    #[must_use]
    pub fn for_device(
        router: VaultRouter,
        core: PathBuf,
        start_cores: bool,
        harden: bool,
    ) -> AppState {
        AppState::over(VaultSet::for_device(router, core, start_cores, harden))
    }

    /// At the first command: joins the core of every registered vault, starting it if
    /// needed, and only then lets this process harden itself (§ 25.10).
    fn ensure_started(&self) {
        let (links, hardening) = {
            let mut set = guard(&self.vaults);
            if set.started {
                return;
            }
            set.started = true;
            let links: Vec<SharedLink> = set.slots.iter().map(|s| Arc::clone(&s.link)).collect();
            (links, Arc::clone(&set.hardening))
        };
        hardening.hold();
        // A link another command already holds is waited for: it is being connected.
        let _ = fan_out(links, CONNECT_PHASE, true, |l| l.status().is_ok());
        hardening.release();
    }

    /// The link of the active vault.
    pub(crate) fn active_link(&self) -> Result<SharedLink, DesktopError> {
        self.ensure_started();
        let set = guard(&self.vaults);
        if let Some(e) = &set.failure {
            return Err(e.clone());
        }
        set.active_index()
            .and_then(|i| set.slots.get(i))
            .map(|s| Arc::clone(&s.link))
            .ok_or_else(no_vault)
    }

    fn slots(&self) -> Vec<Slot> {
        self.ensure_started();
        guard(&self.vaults).slots.clone()
    }

    /// The vaults of this device and their states, asked from every core at once. A core
    /// that does not answer within two seconds is marked busy; it delays nothing else.
    ///
    /// # Errors
    /// [`DesktopError`] when the registry itself is refused.
    pub fn vaults(&self) -> Result<VaultsDto, DesktopError> {
        let slots = self.slots();
        let (registry, default, active, refusal) = {
            let set = guard(&self.vaults);
            if let Some(e) = &set.failure {
                return Err(e.clone());
            }
            let default = set
                .router
                .as_ref()
                .and_then(|r| r.registry().ok())
                .and_then(|r| r.default_entry().map(|e| e.vault_id));
            (
                set.router.is_some(),
                default,
                set.active_index(),
                set.add_refusal(),
            )
        };
        let links = slots.iter().map(|s| Arc::clone(&s.link)).collect();
        let states = fan_out(links, STATE_TIMEOUT, false, CoreLink::status);
        let vaults = slots
            .iter()
            .zip(&states)
            .enumerate()
            .map(|(i, (slot, outcome))| VaultDto {
                id: slot
                    .entry
                    .as_ref()
                    .map(|e| hex(&e.vault_id))
                    .unwrap_or_default(),
                alias: slot
                    .entry
                    .as_ref()
                    .map(|e| e.alias.as_str().to_owned())
                    .unwrap_or_default(),
                path: slot
                    .entry
                    .as_ref()
                    .map(|e| e.path.display().to_string())
                    .unwrap_or_default(),
                state: state_name(outcome),
                default: slot
                    .entry
                    .as_ref()
                    .is_some_and(|e| default == Some(e.vault_id)),
                active: active == Some(i),
            })
            .collect();
        Ok(VaultsDto {
            registry,
            vaults,
            can_add: refusal.is_none(),
            add_refusal: refusal.map(|e| e.message()),
        })
    }

    /// Makes the vault `id` the active one. What this process holds for the interface
    /// (clipboard copy, generated values) is forgotten; no vault is locked.
    ///
    /// # Errors
    /// [`DesktopError`] when the vault is not registered.
    pub fn select_vault(&self, id: &str) -> Result<(), DesktopError> {
        let id = id16(id)?;
        self.ensure_started();
        {
            let mut set = guard(&self.vaults);
            set.slot_of(id)?;
            set.active = Some(id);
        }
        self.forget();
        Ok(())
    }

    /// Locks the vault `id`, whichever vault is active. The others are not touched.
    ///
    /// # Errors
    /// [`DesktopError`]; [`DesktopError::VaultBusy`] when its core is held by another
    /// request.
    pub fn lock_vault(&self, id: &str) -> Result<(), DesktopError> {
        let id = id16(id)?;
        self.ensure_started();
        let (link, active) = {
            let set = guard(&self.vaults);
            (Arc::clone(&set.slot_of(id)?.link), set.active == Some(id))
        };
        if active {
            self.forget();
        }
        let mut link = link.try_lock().map_err(|_| DesktopError::VaultBusy)?;
        // Nothing to lock behind a core that does not run.
        if !link.is_connected() {
            return Ok(());
        }
        link.call(&Request::Lock).map(drop)
    }

    /// Locks every vault whose core this process has joined. Errors are ignored: each core
    /// locks by itself after its delay.
    pub fn lock_all(&self) {
        self.forget();
        let links = self.slots().into_iter().map(|s| s.link).collect();
        let _ = fan_out(links, STATE_TIMEOUT, false, |l| {
            if l.is_connected() {
                let _ = l.call(&Request::Lock);
            }
        });
    }

    /// Asks every core this process has joined whether the window was called for
    /// (`AppPoll`, ADR 0071), and takes the calls.
    pub(crate) fn poll_all(&self) -> bool {
        let links = self.slots().into_iter().map(|s| s.link).collect();
        fan_out(links, STATE_TIMEOUT, false, |l| {
            l.is_connected() && matches!(l.call(&Request::AppPoll), Ok(Reply::Flag(true)))
        })
        .iter()
        .any(|o| matches!(o, Outcome::Done(true)))
    }

    /// Runs `f` on the link of every vault whose core this process has joined, and waits
    /// for them at most two seconds: a system event relayed to every core (ADR 0033).
    pub(crate) fn for_each_joined(&self, f: impl Fn(&mut CoreLink) + Send + Sync + 'static) {
        let links = self.slots().into_iter().map(|s| s.link).collect();
        let _ = fan_out(links, STATE_TIMEOUT, false, move |l| {
            if l.is_connected() {
                f(l);
            }
        });
    }

    /// Relays a system event (sleep, session lock; ADR 0033) to every core this process has
    /// joined: each one locks its vault when the settings of that vault say so.
    pub fn system_event_all(&self, kind: SystemEventKind) {
        self.for_each_joined(move |l| {
            let _ = l.call_self(&SelfRequest::SystemEvent(kind));
        });
        // What this process holds for the interface goes with the active vault.
        let _ = self.status();
    }

    /// The common search (§ 25.10): `List` with `query` asked from every **open** vault at
    /// once, none unlocked for it. Each result names its vault. Nothing read from one core
    /// is sent to another: the results are only shown side by side.
    ///
    /// # Errors
    /// [`DesktopError::Invalid`] for a query too long.
    pub fn search_all(&self, query: Option<Zeroizing<String>>) -> Result<SearchDto, DesktopError> {
        let query = query.filter(|q| !q.trim().is_empty());
        if query.as_ref().is_some_and(|q| q.len() > MAX_QUERY) {
            return Err(DesktopError::Invalid("Recherche trop longue."));
        }
        let slots = self.slots();
        let links = slots.iter().map(|s| Arc::clone(&s.link)).collect();
        let answers = fan_out(links, SEARCH_TIMEOUT, false, move |l| {
            if l.status()?.state != VaultState::Unlocked {
                return Ok(None);
            }
            match l.call(&Request::List {
                query: query.clone(),
                include_trash: false,
            })? {
                Reply::List { entries, .. } => Ok(Some(entries)),
                _ => Err(DesktopError::Protocol),
            }
        });
        let mut hits = Vec::new();
        let mut unanswered = Vec::new();
        for (slot, answer) in slots.iter().zip(answers) {
            let alias = slot
                .entry
                .as_ref()
                .map(|e| e.alias.as_str().to_owned())
                .unwrap_or_default();
            let entries: Vec<ListEntry> = match answer {
                Outcome::Done(Ok(Some(entries))) => entries,
                // Locked, or locked meanwhile: it is simply not searched.
                Outcome::Done(Ok(None)) => continue,
                Outcome::Done(Err(DesktopError::Refused(r))) if r.code == ErrorCode::Locked => {
                    continue
                }
                // A core that does not run holds no open vault.
                Outcome::Done(Err(DesktopError::CoreNotRunning | DesktopError::CoreLost)) => {
                    continue
                }
                Outcome::Done(Err(_)) | Outcome::Busy => {
                    unanswered.push(alias);
                    continue;
                }
            };
            let vault = slot
                .entry
                .as_ref()
                .map(|e| hex(&e.vault_id))
                .unwrap_or_default();
            hits.extend(
                entries
                    .into_iter()
                    .take(SEARCH_PER_VAULT)
                    .map(|entry| HitDto {
                        vault: vault.clone(),
                        alias: alias.clone(),
                        entry: entry.into(),
                    }),
            );
        }
        Ok(SearchDto { hits, unanswered })
    }

    /// Runs `f` on the registry, saves it, and rebuilds the slots.
    fn change_registry(
        &self,
        f: impl FnOnce(&mut registry::VaultRegistry, &str) -> Result<(), RegistryError>,
        id: Id16,
    ) -> Result<(), DesktopError> {
        let mut set = guard(&self.vaults);
        let alias = set
            .slot_of(id)?
            .entry
            .as_ref()
            .map(|e| e.alias.as_str().to_owned())
            .unwrap_or_default();
        let router = set
            .router
            .clone()
            .ok_or(DesktopError::Registry(RegistryError::Io))?;
        let mut registry = router.registry().map_err(DesktopError::Registry)?;
        f(&mut registry, &alias).map_err(DesktopError::Registry)?;
        router.save(&registry).map_err(DesktopError::Registry)?;
        set.reload()
    }

    /// Changes the alias of the vault `id`.
    ///
    /// # Errors
    /// [`DesktopError::Registry`].
    pub fn rename_vault(&self, id: &str, alias: &str) -> Result<(), DesktopError> {
        let id = id16(id)?;
        self.ensure_started();
        let new_alias = alias.trim().to_owned();
        self.change_registry(move |r, old| r.rename(old, &new_alias), id)
    }

    /// Makes the vault `id` the default one of the registry.
    ///
    /// # Errors
    /// [`DesktopError::Registry`].
    pub fn set_default_vault(&self, id: &str) -> Result<(), DesktopError> {
        let id = id16(id)?;
        self.ensure_started();
        self.change_registry(|r, alias| r.set_default(alias), id)
    }

    /// Removes the vault `id` from the registry, after stopping its core. **Its file is
    /// not erased**: its path is returned, for the interface to say so.
    ///
    /// # Errors
    /// [`DesktopError`]; [`DesktopError::VaultBusy`] when its core is held by another
    /// request, in which case nothing is removed.
    pub fn remove_vault(&self, id: &str) -> Result<String, DesktopError> {
        let id = id16(id)?;
        self.ensure_started();
        let (link, path, active) = {
            let set = guard(&self.vaults);
            let slot = set.slot_of(id)?;
            (
                Arc::clone(&slot.link),
                slot.entry
                    .as_ref()
                    .map(|e| e.path.display().to_string())
                    .unwrap_or_default(),
                set.active == Some(id),
            )
        };
        if active {
            self.forget();
        }
        {
            // The core first: a vault removed from the registry leaves no core behind.
            let mut link = link.try_lock().map_err(|_| DesktopError::VaultBusy)?;
            match link.stop_core() {
                // Stopped, or not running. A core that serves another vault is left alone.
                Ok(()) | Err(DesktopError::WrongVault) => {}
                Err(e) => return Err(e),
            }
        }
        self.change_registry(|r, alias| r.remove(alias).map(drop), id)?;
        Ok(path)
    }

    fn check_can_add(&self) -> Result<(VaultRouter, PathBuf), DesktopError> {
        self.ensure_started();
        let set = guard(&self.vaults);
        if let Some(e) = set.add_refusal() {
            return Err(e);
        }
        match &set.router {
            Some(router) => Ok((router.clone(), set.core.clone())),
            None => Err(DesktopError::Registry(RegistryError::Io)),
        }
    }

    /// Steps 4 to 6 of § 25.9, then the new vault becomes the active one.
    fn finish_creation(
        &self,
        creation: VaultCreation,
        joined: Option<JoinedDto>,
        warning: Option<String>,
    ) -> Result<AddedDto, DesktopError> {
        let created = creation.finish(false)?;
        let mut set = guard(&self.vaults);
        set.reload()?;
        set.active = Some(created.entry.vault_id);
        drop(set);
        self.forget();
        Ok(AddedDto {
            id: hex(&created.entry.vault_id),
            alias: created.entry.alias.as_str().to_owned(),
            joined,
            warning,
        })
    }

    /// Creates a vault of more (§ 25.9) under `alias`, next to the default vault location.
    /// It ends locked at its own core and becomes the active vault.
    ///
    /// # Errors
    /// [`DesktopError`]; nothing is created when the registry would refuse the vault.
    pub fn add_vault_create(
        &self,
        alias: &str,
        password: Zeroizing<String>,
        confirmation: Zeroizing<String>,
    ) -> Result<AddedDto, DesktopError> {
        check_new_master(&password, &confirmation)?;
        drop(confirmation);
        let (router, core) = self.check_can_add()?;
        let mut creation = VaultCreation::begin(&router, alias.trim(), None, &core, START_TIMEOUT)?;
        creation.client().call(&Request::Init {
            password,
            kdf: None,
        })?;
        self.finish_creation(creation, None, None)
    }

    /// Creates a vault of more and joins the server of the invitation `link` with it (a new
    /// account, ADR 0046). A join refused after the creation leaves the vault created and
    /// registered, and is reported in [`AddedDto::warning`].
    ///
    /// # Errors
    /// [`DesktopError`].
    pub fn add_vault_join(
        &self,
        alias: &str,
        link: &str,
        password: Zeroizing<String>,
        confirmation: Zeroizing<String>,
    ) -> Result<AddedDto, DesktopError> {
        check_new_master(&password, &confirmation)?;
        drop(confirmation);
        let link = text_arg(link, "hirzla-invitation:")?;
        let (router, core) = self.check_can_add()?;
        let mut creation = VaultCreation::begin(&router, alias.trim(), None, &core, START_TIMEOUT)?;
        creation.client().call(&Request::Init {
            password,
            kdf: None,
        })?;
        let (joined, warning) = match creation
            .client()
            .call_server(&ServerRequest::ServerJoinLink { link })
        {
            Ok(Ok(ServerReply::Joined {
                fingerprint,
                verified,
                account,
                ..
            })) => (Some(JoinedDto::new(fingerprint, verified, account)), None),
            Ok(Ok(_)) => (None, Some(DesktopError::Protocol.message())),
            Ok(Err(code)) => (None, Some(DesktopError::from_server(code).message())),
            Err(e) => (None, Some(DesktopError::from(e).message())),
        };
        self.finish_creation(creation, joined, warning)
    }

    /// Starts the enrolment of this device into the user's account on the server of the
    /// invitation `link` (ADR 0081, § 15.11, device N), for a vault of more named `alias`.
    /// Returns the control code to type on a certifying device.
    ///
    /// # Errors
    /// [`DesktopError`]; nothing is started when the registry would refuse the vault.
    pub fn add_vault_enrol_start(&self, alias: &str, link: &str) -> Result<String, DesktopError> {
        let link = text_arg(link, "hirzla-invitation:")?;
        let (router, core) = self.check_can_add()?;
        // One enrolment at a time: the previous provisional core stops with its connection.
        *guard(&self.creation) = None;
        let mut creation = VaultCreation::begin(&router, alias.trim(), None, &core, START_TIMEOUT)?;
        match creation
            .client()
            .call_server(&ServerRequest::DeviceEnrolStart { link })?
        {
            Ok(ServerReply::EnrolCode(code)) => {
                *guard(&self.creation) = Some(creation);
                Ok(code)
            }
            Ok(_) => Err(DesktopError::Protocol),
            Err(code) => Err(DesktopError::from_server(code)),
        }
    }

    /// One look at the mailbox of the device being enrolled: the member fingerprint to
    /// compare, once the certifying device has answered.
    ///
    /// # Errors
    /// [`DesktopError`]; an invalid package ends the enrolment.
    pub fn add_vault_enrol_wait(&self) -> Result<Option<String>, DesktopError> {
        let mut pending = guard(&self.creation);
        let creation = pending
            .as_mut()
            .ok_or(DesktopError::Invalid("Aucun enrôlement en cours."))?;
        match creation
            .client()
            .call_server(&ServerRequest::DeviceEnrolWait)
        {
            Ok(Ok(ServerReply::EnrolState(fingerprint))) => Ok(fingerprint),
            Ok(Ok(_)) => Err(DesktopError::Protocol),
            Ok(Err(code)) => Err(DesktopError::from_server(code)),
            Err(e) => {
                // The provisional core is gone: there is nothing to wait for any more.
                *pending = None;
                Err(e.into())
            }
        }
    }

    /// Ends the enrolment: the user confirmed `fingerprint` and chose the master password
    /// of the new vault. The core creates the vault, joins the server and synchronises; the
    /// vault is then registered and locked at its own core.
    ///
    /// # Errors
    /// [`DesktopError`]. While no vault was created the enrolment is kept, and may be
    /// ended again (another fingerprint typed, the package not arrived yet).
    pub fn add_vault_enrol_finish(
        &self,
        password: Zeroizing<String>,
        confirmation: Zeroizing<String>,
        fingerprint: &str,
    ) -> Result<AddedDto, DesktopError> {
        check_new_master(&password, &confirmation)?;
        drop(confirmation);
        let mut creation = guard(&self.creation)
            .take()
            .ok_or(DesktopError::Invalid("Aucun enrôlement en cours."))?;
        let finished = match creation
            .client()
            .call_server(&ServerRequest::DeviceEnrolFinish {
                password,
                kdf: None,
                fingerprint: fingerprint.trim().to_owned(),
            }) {
            Ok(Ok(_)) => Ok(()),
            Ok(Err(code)) => Err(DesktopError::from_server(code)),
            Err(e) => Err(DesktopError::from(e)),
        };
        // A failure after the creation leaves the vault created (§ 15.11, point 3): it is
        // registered all the same. Before the creation, the enrolment is kept.
        if let Err(e) = &finished {
            match creation.created() {
                Ok(true) => {}
                Ok(false) => {
                    *guard(&self.creation) = Some(creation);
                    return Err(e.clone());
                }
                Err(_) => return Err(e.clone()),
            }
        }
        self.finish_creation(creation, None, finished.err().map(|e| e.message()))
    }

    /// Gives the enrolment up: nothing is created, the provisional core stops.
    pub fn add_vault_enrol_cancel(&self) {
        if let Some(mut creation) = guard(&self.creation).take() {
            let _ = creation
                .client()
                .call_server(&ServerRequest::DeviceEnrolCancel);
            creation.abandon();
        }
    }
}

/// See [`AppState::vaults`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn list_vaults(state: State<'_>) -> Result<VaultsDto, DesktopError> {
    state.vaults()
}

/// See [`AppState::select_vault`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn select_vault(state: State<'_>, id: String) -> Result<(), DesktopError> {
    state.select_vault(&id)
}

/// See [`AppState::lock_vault`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn lock_vault(state: State<'_>, id: String) -> Result<(), DesktopError> {
    state.lock_vault(&id)
}

/// See [`AppState::lock_all`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn lock_all_vaults(state: State<'_>) {
    state.lock_all();
}

/// See [`AppState::search_all`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn search_vaults(
    state: State<'_>,
    query: Option<Zeroizing<String>>,
) -> Result<SearchDto, DesktopError> {
    state.search_all(query)
}

/// See [`AppState::rename_vault`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn rename_vault(state: State<'_>, id: String, alias: String) -> Result<(), DesktopError> {
    state.rename_vault(&id, &alias)
}

/// See [`AppState::set_default_vault`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn set_default_vault(state: State<'_>, id: String) -> Result<(), DesktopError> {
    state.set_default_vault(&id)
}

/// See [`AppState::remove_vault`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn remove_vault(state: State<'_>, id: String) -> Result<String, DesktopError> {
    state.remove_vault(&id)
}

/// See [`AppState::add_vault_create`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn add_vault_create(
    state: State<'_>,
    alias: String,
    password: Zeroizing<String>,
    confirmation: Zeroizing<String>,
) -> Result<AddedDto, DesktopError> {
    state.add_vault_create(&alias, password, confirmation)
}

/// See [`AppState::add_vault_join`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn add_vault_join(
    state: State<'_>,
    alias: String,
    link: String,
    password: Zeroizing<String>,
    confirmation: Zeroizing<String>,
) -> Result<AddedDto, DesktopError> {
    state.add_vault_join(&alias, &link, password, confirmation)
}

/// See [`AppState::add_vault_enrol_start`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn add_vault_enrol_start(
    state: State<'_>,
    alias: String,
    link: String,
) -> Result<String, DesktopError> {
    state.add_vault_enrol_start(&alias, &link)
}

/// See [`AppState::add_vault_enrol_wait`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn add_vault_enrol_wait(state: State<'_>) -> Result<Option<String>, DesktopError> {
    state.add_vault_enrol_wait()
}

/// See [`AppState::add_vault_enrol_finish`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn add_vault_enrol_finish(
    state: State<'_>,
    password: Zeroizing<String>,
    confirmation: Zeroizing<String>,
    fingerprint: String,
) -> Result<AddedDto, DesktopError> {
    state.add_vault_enrol_finish(password, confirmation, &fingerprint)
}

/// See [`AppState::add_vault_enrol_cancel`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn add_vault_enrol_cancel(state: State<'_>) {
    state.add_vault_enrol_cancel();
}
