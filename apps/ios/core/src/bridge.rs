//! The commands the Swift interface may send (and nothing else), as JSON, translated into
//! requests of the local API (`docs/api-locale.md`) to the core (ADR 0090 § 3).
//!
//! Every argument is deserialised into a strict type (unknown fields refused) and checked
//! before reaching the core. The interface receives index data (titles, user names, hosts) or
//! the one field it asked for; never a key. Each vault has its own core (ADR 0085, one thread
//! each on iOS), reached as any client reaches it: a connection to its endpoint, admitted by
//! the core's gate. Which core, and when it starts, is the business of
//! [`hirzla_mobile_vaults::vaults::Vaults`], shared with Android.

use std::sync::{Mutex, MutexGuard, PoisonError};

use hirzla_core::methods::proto::{MethodCode, MethodReply, MethodRequest};
use hirzla_core::proto::{
    classes, ApiValue, ErrorCode, ListEntry, Reply, Request, Selector, SetChanges, VaultState,
    MAX_QUERY, MAX_TEXT,
};
use hirzla_core::registry::id_hex;
use hirzla_core::server_mode::proto::{ServerCode, ServerReply, ServerRequest};
use hirzla_core::totp::proto::{TotpReply, TotpRequest};
pub use hirzla_mobile_vaults::dto::FieldName;
use hirzla_mobile_vaults::dto::{check_master, check_new_master, id16, text};
use hirzla_mobile_vaults::error::MobileError;
use hirzla_mobile_vaults::link::CoreLink;
use hirzla_mobile_vaults::vaults::{vault_id, Platform, VaultDto, Vaults};
use hirzla_screens::org::form::KindValues;
use hirzla_screens::org::screen::{self, Step};
use hirzla_vault::secret::{Field, SecretType};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::error::IosError;

/// `kind` of the iOS keychain unlock method (`docs/format.md` § 4.2.1, ADR 0090).
pub const KIND_IOS_KEYCHAIN: u8 = 9;
/// Longest URL of a login, bytes.
const MAX_URL: usize = 2048;
/// Longest invitation link, bytes.
const MAX_LINK: usize = 128 * 1024;
/// Bytes reserved for a reply before it is written, so that the buffer holding a revealed
/// value is not reallocated (and an unerased copy left behind) while it is written.
const REPLY_RESERVE: usize = 16 * 1024;

/// A command of the interface. No `Debug`: some hold a password.
#[derive(Deserialize)]
// Variants without fields are written `{}`: serde refuses unknown fields in struct variants
// only.
#[serde(tag = "cmd", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    /// State of the vault and of Face ID / Touch ID.
    Status {},
    /// Create a Self vault: the first one stays open; one more, named `alias`, is locked
    /// once created (`docs/api-locale.md` § 25.13).
    Create {
        /// Master password.
        password: Zeroizing<String>,
        /// The same, typed again.
        confirmation: Zeroizing<String>,
        /// Local name of one more vault; ignored for the first.
        #[serde(default)]
        alias: Option<String>,
    },
    /// The registered vaults and their state.
    ListVaults {},
    /// Make a vault the active one: every other command talks to its core.
    SelectVault {
        /// Identifier, hexadecimal.
        vault: String,
    },
    /// Lock every vault whose core runs.
    LockAll {},
    /// Erase the active vault from this iPhone (`docs/api-locale.md` § 26, ADR 0091), after
    /// the first confirmation the screen held for 5 seconds. The second one: the vault is
    /// locked, then opened again by the master password, or by Face ID / Touch ID when
    /// `password` is absent.
    EraseVault {
        /// Master password; absent: Face ID or Touch ID.
        #[serde(default)]
        password: Option<Zeroizing<String>>,
    },
    /// Start the enrolment of this iPhone with an invitation link (ADR 0081): the code to
    /// type on the certification device.
    EnrolStart {
        /// The invitation link.
        link: String,
        /// Local name of the vault to come, when the iPhone already holds one.
        #[serde(default)]
        alias: Option<String>,
    },
    /// Look once for the enrolment package: the member fingerprint once it arrived.
    EnrolWait {},
    /// Create the vault with the identity received, join and synchronise.
    EnrolFinish {
        /// Master password of the vault to create.
        password: Zeroizing<String>,
        /// The same, typed again.
        confirmation: Zeroizing<String>,
        /// The member fingerprint the user confirmed.
        fingerprint: String,
    },
    /// Abandon the enrolment in progress.
    EnrolCancel {},
    /// Synchronise the shared lockers of the active vault: how many.
    ServerSync {},
    /// The code this iPhone showed while joining, to find it in the device list of a computer.
    DeviceCode {},
    /// Unlock with the master password.
    Unlock {
        /// Master password.
        password: Zeroizing<String>,
    },
    /// Unlock with Face ID or Touch ID: the system asks for the gesture.
    UnlockBiometrics {},
    /// Add Face ID / Touch ID; the master password is asked again (ADR 0075 § 1).
    EnrolBiometrics {
        /// Master password.
        password: Zeroizing<String>,
    },
    /// Remove Face ID / Touch ID.
    RemoveBiometrics {},
    /// Lock.
    Lock {},
    /// Active secrets, filtered.
    List {
        /// Search text.
        query: Option<Zeroizing<String>>,
    },
    /// Active secrets that match a text, the most relevant first, or suggestions.
    Search {
        /// Search text.
        query: Zeroizing<String>,
    },
    /// One field of one secret.
    Reveal {
        /// Locker, hexadecimal.
        locker: String,
        /// Secret, hexadecimal.
        id: String,
        /// Field.
        field: FieldName,
    },
    /// A new login in the personal locker.
    CreateLogin(Login),
    /// Change a login: fields given are set, empty ones cleared.
    UpdateLogin {
        /// Locker, hexadecimal.
        locker: String,
        /// Secret, hexadecimal.
        id: String,
        /// New values.
        #[serde(flatten)]
        login: Login,
    },
    /// Move a secret to the trash.
    Delete {
        /// Locker, hexadecimal.
        locker: String,
        /// Secret, hexadecimal.
        id: String,
    },
    /// A random password.
    Generate {
        /// Length, characters.
        length: u32,
        /// Include symbols.
        symbols: bool,
    },
    /// The current TOTP code of a secret.
    Totp {
        /// Locker, hexadecimal.
        locker: String,
        /// Secret, hexadecimal.
        id: String,
    },
    /// Set the TOTP of a secret.
    SetTotp {
        /// Locker, hexadecimal.
        locker: String,
        /// Secret, hexadecimal.
        id: String,
        /// `otpauth://totp/` URI or base32 key.
        input: Zeroizing<String>,
    },
    /// The kind of this account and the rules applied, `null` in Self mode (ADR 0086).
    OrgOverview {},
    /// Create the policy locker.
    OrgCreate {},
    /// Confirm the fingerprint of the policy locker, as typed.
    OrgConfirm {
        /// The fingerprint the administrator gave.
        fingerprint: String,
    },
    /// The accounts and the policy, for an owner of the policy locker.
    OrgManagement {},
    /// Accounts of the directory.
    OrgFind {
        /// Display name or identifier.
        text: String,
    },
    /// Publish the kind of an account.
    OrgSetKind {
        /// Member, hexadecimal.
        member: String,
        /// Stable name of the kind.
        kind: String,
        /// Deadline, milliseconds since 1970.
        #[serde(default)]
        not_after_ms: Option<u64>,
    },
    /// Remove an expired account from the shared lockers.
    OrgRemoveExpired {
        /// Member, hexadecimal.
        member: String,
    },
    /// Propose a policy to the other owners.
    OrgPropose {
        /// The form, kind by kind.
        kinds: Vec<KindValues>,
    },
    /// Approve or decline a policy proposed by another owner.
    OrgRespond {
        /// Policy locker, hexadecimal.
        locker: String,
        /// Request, hexadecimal.
        request: String,
        /// Sign it.
        accept: bool,
    },
    /// Send, publish or abandon a policy proposed from this iPhone.
    OrgProceed {
        /// Request, hexadecimal.
        request: String,
        /// `send`, `apply` or `cancel`.
        step: Step,
    },
}

/// The fields of a login. No `Debug`: it holds the password.
#[derive(Deserialize)]
pub struct Login {
    title: Zeroizing<String>,
    username: Option<Zeroizing<String>>,
    password: Option<Zeroizing<String>>,
    url: Option<Zeroizing<String>>,
    notes: Option<Zeroizing<String>>,
}

/// State of the vault, for the first screen.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct StatusDto {
    /// `absent`, `locked` or `unlocked`.
    pub state: &'static str,
    /// Face ID / Touch ID is enrolled and usable.
    pub biometrics: bool,
    /// The core can enrol it on this device.
    pub can_enrol_biometrics: bool,
    /// Clipboard clearing delay, seconds.
    pub clipboard_clear_s: u64,
    /// Automatic lock delay, seconds.
    pub auto_lock_s: u64,
    /// A server is joined (shared lockers are synchronised).
    pub joined: bool,
    /// Local name of the active vault; `None` before a vault is registered.
    pub alias: Option<String>,
    /// How many vaults are registered.
    pub vaults: usize,
}

/// A secret of the list (index data only). No `Debug`: it holds the title and user name.
#[derive(Serialize)]
struct EntryDto {
    locker: String,
    id: String,
    title: Zeroizing<String>,
    username: Option<Zeroizing<String>>,
    hosts: Vec<String>,
    favorite: bool,
}

impl From<ListEntry> for EntryDto {
    fn from(e: ListEntry) -> Self {
        EntryDto {
            locker: id_hex(&e.locker),
            id: id_hex(&e.id),
            title: e.title,
            username: e.username,
            hosts: e.hosts,
            favorite: e.favorite,
        }
    }
}

/// What a search found. No `Debug`, as for [`EntryDto`].
#[derive(Serialize)]
struct FoundDto {
    entries: Vec<EntryDto>,
    /// Nothing matches exactly: near spellings.
    suggested: bool,
}

/// A TOTP code. No `Debug`: it holds the code.
#[derive(Serialize)]
struct TotpDto {
    code: Zeroizing<String>,
    seconds_left: u32,
    period: u16,
}

/// A created secret.
#[derive(Serialize)]
struct CreatedDto {
    locker: String,
    id: String,
}

/// The vaults of the iPhone and the system that starts their cores.
pub struct Bridge<P: Platform> {
    platform: P,
    vaults: Mutex<Vaults>,
}

fn guard<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn selector(locker: &str, id: &str) -> Result<Selector, IosError> {
    Ok(Selector::Id {
        locker: id16(locker)?,
        id: id16(id)?,
    })
}

fn nonempty(v: Option<Zeroizing<String>>) -> Option<Zeroizing<String>> {
    v.filter(|v| !v.trim().is_empty())
}

fn check_url(u: &Option<Zeroizing<String>>) -> Result<(), IosError> {
    if u.as_ref().is_some_and(|u| u.len() > MAX_URL) {
        return Err(IosError::Mobile(MobileError::Invalid(
            "invalid.url_too_long",
        )));
    }
    Ok(())
}

fn check_title(t: &str) -> Result<(), IosError> {
    if t.trim().is_empty() {
        return Err(IosError::Mobile(MobileError::Invalid(
            "invalid.title_required",
        )));
    }
    Ok(())
}

/// Writes `{"ok": value}` into an erasing buffer.
pub(crate) fn ok_reply<T: Serialize>(value: &T) -> Result<Zeroizing<Vec<u8>>, IosError> {
    #[derive(Serialize)]
    struct Ok<'a, T> {
        ok: &'a T,
    }
    let mut out = Zeroizing::new(Vec::with_capacity(REPLY_RESERVE));
    serde_json::to_writer(&mut *out, &Ok { ok: value })
        .map_err(|_| IosError::Mobile(MobileError::Protocol))?;
    Ok(out)
}

/// `{"error": {"code", "message", "retry_after_s"}}`.
#[must_use]
pub fn error_reply(e: &IosError) -> Zeroizing<Vec<u8>> {
    #[derive(Serialize)]
    struct Err {
        error: crate::error::Wire,
    }
    Zeroizing::new(
        serde_json::to_vec(&Err { error: e.wire() }).unwrap_or_else(|_| {
            br#"{"error":{"code":"protocol","message":"Erreur interne."}}"#.to_vec()
        }),
    )
}

impl<P: Platform> Bridge<P> {
    /// The bridge to the vaults of `platform`; nothing is started before a command needs it.
    #[must_use]
    pub fn new(platform: P) -> Bridge<P> {
        Bridge {
            platform,
            vaults: Mutex::new(Vaults::default()),
        }
    }

    /// Runs `f` on the core of the active vault, started when needed.
    fn with<T>(&self, f: impl Fn(&mut CoreLink) -> Result<T, MobileError>) -> Result<T, IosError> {
        Ok(guard(&self.vaults).with(&self.platform, None, f)?)
    }

    fn call(&self, r: &Request) -> Result<Reply, IosError> {
        self.with(|l| l.call(r))
    }

    fn call_methods(&self, r: &MethodRequest) -> Result<MethodReply, IosError> {
        self.with(|l| l.call_methods(r))
    }

    fn call_totp(&self, r: &TotpRequest) -> Result<TotpReply, IosError> {
        self.with(|l| l.call_totp(r))
    }

    fn call_server(&self, r: &ServerRequest) -> Result<ServerReply, IosError> {
        self.with(|l| l.call_server(r))
    }

    /// Rank of the Face ID / Touch ID method, and whether this device can enrol it.
    fn biometrics(&self) -> Result<(Option<u8>, bool), IosError> {
        match self.call_methods(&MethodRequest::UnlockMethods)? {
            MethodReply::Methods {
                methods,
                enrollable,
                ..
            } => Ok((
                methods
                    .iter()
                    .find(|m| m.kind == KIND_IOS_KEYCHAIN && m.usable)
                    .map(|m| m.rank),
                enrollable.contains(&KIND_IOS_KEYCHAIN),
            )),
            _ => Err(IosError::Mobile(MobileError::Protocol)),
        }
    }

    /// Handles one JSON command and returns the JSON reply. Never fails: a refusal is an
    /// `error` reply.
    #[must_use]
    pub fn handle(&self, input: &[u8]) -> Zeroizing<Vec<u8>> {
        let command = match serde_json::from_slice::<Command>(input) {
            Ok(c) => c,
            Err(_) => {
                return error_reply(&IosError::Mobile(MobileError::Invalid("invalid.command")))
            }
        };
        self.run(command).unwrap_or_else(|e| error_reply(&e))
    }

    /// Runs one command.
    ///
    /// # Errors
    /// [`IosError`].
    pub fn run(&self, command: Command) -> Result<Zeroizing<Vec<u8>>, IosError> {
        match command {
            Command::Status {} => ok_reply(&self.status()?),
            Command::Create {
                password,
                confirmation,
                alias,
            } => {
                check_new_master(&password, &confirmation)?;
                drop(confirmation);
                guard(&self.vaults).create(&self.platform, alias.as_deref(), &password, None)?;
                ok_reply(&())
            }
            Command::ListVaults {} => {
                let list: Vec<VaultDto> = guard(&self.vaults).list(&self.platform)?;
                ok_reply(&list)
            }
            Command::SelectVault { vault } => {
                guard(&self.vaults).select(&self.platform, vault_id(&vault)?)?;
                ok_reply(&())
            }
            Command::LockAll {} => {
                guard(&self.vaults).lock_all(&self.platform)?;
                ok_reply(&())
            }
            Command::EraseVault { password } => {
                if let Some(p) = &password {
                    check_master(p)?;
                }
                // The second confirmation: the vault opened again moments before.
                self.call(&Request::Lock)?;
                match password {
                    Some(password) => {
                        self.call(&Request::Unlock { password })?;
                    }
                    None => {
                        let (rank, _) = self.biometrics()?;
                        let rank = rank.ok_or(IosError::Mobile(MobileError::Method(
                            MethodCode::Unavailable,
                            None,
                        )))?;
                        self.call_methods(&MethodRequest::UnlockWithMethod { rank, pin: None })?;
                    }
                }
                guard(&self.vaults).erase(&self.platform)?;
                ok_reply(&())
            }
            Command::EnrolStart { link, alias } => {
                if link.len() > MAX_LINK {
                    return Err(IosError::Mobile(MobileError::Invalid(
                        "invalid.link_too_long",
                    )));
                }
                let code =
                    guard(&self.vaults).enrol_start(&self.platform, alias.as_deref(), &link)?;
                ok_reply(&code)
            }
            Command::EnrolWait {} => {
                let fingerprint = guard(&self.vaults).enrol_wait(&self.platform)?;
                ok_reply(&fingerprint)
            }
            Command::EnrolFinish {
                password,
                confirmation,
                fingerprint,
            } => {
                check_new_master(&password, &confirmation)?;
                drop(confirmation);
                guard(&self.vaults).enrol_finish(&self.platform, &password, &fingerprint, None)?;
                ok_reply(&())
            }
            Command::EnrolCancel {} => {
                guard(&self.vaults).enrol_cancel(&self.platform)?;
                ok_reply(&())
            }
            Command::ServerSync {} => match self.call_server(&ServerRequest::ServerSync)? {
                ServerReply::Synced(r) => ok_reply(&(r.len() as u64)),
                _ => Err(IosError::Mobile(MobileError::Protocol)),
            },
            Command::DeviceCode {} => match self.call_server(&ServerRequest::MemberDevices) {
                Ok(ServerReply::Devices(d)) => ok_reply(
                    &d.into_iter()
                        .find(|x| x.this_device)
                        .and_then(|x| x.enrol_code),
                ),
                Ok(_) => Err(IosError::Mobile(MobileError::Protocol)),
                Err(IosError::Mobile(MobileError::Server(ServerCode::NotJoined))) => {
                    ok_reply(&None::<String>)
                }
                Err(e) => Err(e),
            },
            Command::Unlock { password } => {
                check_master(&password)?;
                self.call(&Request::Unlock { password })?;
                ok_reply(&())
            }
            Command::UnlockBiometrics {} => {
                let (rank, _) = self.biometrics()?;
                let rank = rank.ok_or(IosError::Mobile(MobileError::Method(
                    MethodCode::Unavailable,
                    None,
                )))?;
                self.call_methods(&MethodRequest::UnlockWithMethod { rank, pin: None })?;
                ok_reply(&())
            }
            Command::EnrolBiometrics { password } => {
                check_master(&password)?;
                match self.call_methods(&MethodRequest::EnrollMethod {
                    kind: KIND_IOS_KEYCHAIN,
                    password,
                    pin: None,
                    accept_classical_risk: false,
                })? {
                    MethodReply::Enrolled { rank } => ok_reply(&rank),
                    _ => Err(IosError::Mobile(MobileError::Protocol)),
                }
            }
            Command::RemoveBiometrics {} => {
                let (rank, _) = self.biometrics()?;
                if let Some(rank) = rank {
                    self.call_methods(&MethodRequest::RemoveMethod { rank })?;
                }
                ok_reply(&())
            }
            Command::Lock {} => {
                self.call(&Request::Lock)?;
                ok_reply(&())
            }
            Command::List { query } => self.list(query),
            Command::Search { query } => self.search(query),
            Command::Reveal { locker, id, field } => {
                let request = Request::Read {
                    selector: selector(&locker, &id)?,
                    field: field.field(),
                };
                match self.call(&request)? {
                    Reply::Value(ApiValue::Text(t)) => ok_reply(&t),
                    _ => Err(IosError::Mobile(MobileError::Protocol)),
                }
            }
            Command::CreateLogin(login) => self.create_login(login),
            Command::UpdateLogin { locker, id, login } => {
                self.update_login(selector(&locker, &id)?, login)
            }
            Command::Delete { locker, id } => {
                self.call(&Request::Delete {
                    selector: selector(&locker, &id)?,
                    purge: false,
                })?;
                ok_reply(&())
            }
            Command::Generate { length, symbols } => {
                if !(8..=128).contains(&length) {
                    return Err(IosError::Mobile(MobileError::Invalid(
                        "invalid.length_range",
                    )));
                }
                let classes = if symbols {
                    classes::ALL
                } else {
                    classes::LOWER | classes::UPPER | classes::DIGITS
                };
                match self.call(&Request::Generate { length, classes })? {
                    Reply::Generated(p) => ok_reply(&p),
                    _ => Err(IosError::Mobile(MobileError::Protocol)),
                }
            }
            Command::Totp { locker, id } => match self.call_totp(&TotpRequest::Code {
                locker: id16(&locker)?,
                id: id16(&id)?,
                next: false,
            })? {
                TotpReply::Code(info) => ok_reply(&TotpDto {
                    code: info.code,
                    seconds_left: info.seconds_left,
                    period: info.period,
                }),
                _ => Err(IosError::Mobile(MobileError::Protocol)),
            },
            Command::SetTotp { locker, id, input } => {
                if input.trim().is_empty() || input.len() > MAX_QUERY {
                    return Err(IosError::Totp(ErrorCode::InvalidInput));
                }
                self.call_totp(&TotpRequest::Set {
                    locker: id16(&locker)?,
                    id: id16(&id)?,
                    input,
                })?;
                ok_reply(&())
            }
            Command::OrgOverview {} => ok_reply(&self.with(screen::overview)?),
            Command::OrgCreate {} => ok_reply(&self.with(screen::create)?),
            Command::OrgConfirm { fingerprint } => {
                ok_reply(&self.with(|l| screen::confirm(l, &fingerprint))?)
            }
            Command::OrgManagement {} => ok_reply(&self.with(screen::management)?),
            Command::OrgFind { text } => ok_reply(&self.with(|l| screen::find(l, &text))?),
            Command::OrgSetKind {
                member,
                kind,
                not_after_ms,
            } => {
                let member = id16(&member)?;
                ok_reply(&self.with(|l| screen::set_kind(l, member, &kind, not_after_ms))?)
            }
            Command::OrgRemoveExpired { member } => {
                let member = id16(&member)?;
                ok_reply(&self.with(|l| screen::remove_expired(l, member))?)
            }
            Command::OrgPropose { kinds } => ok_reply(&self.with(|l| screen::propose(l, &kinds))?),
            Command::OrgRespond {
                locker,
                request,
                accept,
            } => {
                let (locker, request) = (id16(&locker)?, id16(&request)?);
                ok_reply(&self.with(|l| screen::respond(l, locker, request, accept))?)
            }
            Command::OrgProceed { request, step } => {
                let request = id16(&request)?;
                ok_reply(&self.with(|l| screen::proceed(l, request, step))?)
            }
        }
    }

    fn status(&self) -> Result<StatusDto, IosError> {
        let info = match self.call(&Request::Status)? {
            Reply::Status(s) => s,
            _ => return Err(IosError::Mobile(MobileError::Protocol)),
        };
        let (biometrics, can_enrol_biometrics) = match info.state {
            VaultState::Absent => (false, false),
            _ => {
                let (rank, can) = self.biometrics()?;
                (rank.is_some(), can)
            }
        };
        let joined = info.state == VaultState::Unlocked
            && matches!(
                self.call_server(&ServerRequest::ServerStatus)?,
                ServerReply::Status {
                    server: Some(_),
                    ..
                }
            );
        let (alias, vaults) = {
            let mut v = guard(&self.vaults);
            (
                v.active(&self.platform)?.map(|(_, alias)| alias),
                v.count(&self.platform)?,
            )
        };
        Ok(StatusDto {
            state: match info.state {
                VaultState::Absent => "absent",
                VaultState::Locked => "locked",
                VaultState::Unlocked => "unlocked",
            },
            biometrics,
            can_enrol_biometrics,
            clipboard_clear_s: info.clipboard_clear_s,
            auto_lock_s: info.auto_lock_s,
            joined,
            alias,
            vaults,
        })
    }

    fn list(&self, query: Option<Zeroizing<String>>) -> Result<Zeroizing<Vec<u8>>, IosError> {
        let query = query.filter(|q| !q.trim().is_empty());
        if query.as_ref().is_some_and(|q| q.len() > MAX_QUERY) {
            return Err(IosError::Mobile(MobileError::Invalid(
                "invalid.search_too_long",
            )));
        }
        match self.call(&Request::List {
            query,
            include_trash: false,
            logins: false,
        })? {
            Reply::List { entries, .. } => {
                let entries: Vec<EntryDto> = entries.into_iter().map(Into::into).collect();
                ok_reply(&entries)
            }
            _ => Err(IosError::Mobile(MobileError::Protocol)),
        }
    }

    fn search(&self, query: Zeroizing<String>) -> Result<Zeroizing<Vec<u8>>, IosError> {
        if query.len() > MAX_QUERY {
            return Err(IosError::Mobile(MobileError::Invalid(
                "invalid.search_too_long",
            )));
        }
        match self.call(&Request::Search {
            query,
            include_trash: false,
        })? {
            Reply::Found {
                entries, suggested, ..
            } => ok_reply(&FoundDto {
                entries: entries.into_iter().map(Into::into).collect(),
                suggested,
            }),
            _ => Err(IosError::Mobile(MobileError::Protocol)),
        }
    }

    fn create_login(&self, login: Login) -> Result<Zeroizing<Vec<u8>>, IosError> {
        check_title(&login.title)?;
        check_url(&login.url)?;
        let mut fields = vec![(Field::Title, text(login.title, MAX_QUERY)?)];
        for (f, v) in [
            (Field::Username, login.username),
            (Field::Password, login.password),
            (Field::Notes, login.notes),
        ] {
            if let Some(v) = v.filter(|v| !v.is_empty()) {
                fields.push((f, text(v, MAX_TEXT)?));
            }
        }
        let urls = nonempty(login.url).into_iter().collect();
        match self.call(&Request::Create {
            locker: None,
            secret_type: SecretType::Password,
            fields,
            urls,
            tags: Vec::new(),
        })? {
            Reply::Created { locker, id } => ok_reply(&CreatedDto {
                locker: id_hex(&locker),
                id: id_hex(&id),
            }),
            _ => Err(IosError::Mobile(MobileError::Protocol)),
        }
    }

    fn update_login(&self, target: Selector, login: Login) -> Result<Zeroizing<Vec<u8>>, IosError> {
        check_title(&login.title)?;
        check_url(&login.url)?;
        let mut set = vec![(Field::Title, text(login.title, MAX_QUERY)?)];
        let mut clear = Vec::new();
        for (f, v) in [
            (Field::Username, login.username),
            (Field::Password, login.password),
            (Field::Notes, login.notes),
        ] {
            match v.filter(|v| !v.is_empty()) {
                Some(v) => set.push((f, text(v, MAX_TEXT)?)),
                None => clear.push(f),
            }
        }
        // The URL of the form replaces the URLs of the secret.
        let current = match self.call(&Request::ReadSets {
            selector: target.clone(),
        })? {
            Reply::Sets { urls, .. } => urls,
            _ => return Err(IosError::Mobile(MobileError::Protocol)),
        };
        let new_url = nonempty(login.url);
        let mut sets = SetChanges::default();
        for u in &current {
            if new_url.as_ref().map(|n| n.as_str()) != Some(u.as_str()) {
                sets.remove_urls.push(u.clone());
            }
        }
        if let Some(u) = new_url {
            if !current.iter().any(|c| c.as_str() == u.as_str()) {
                sets.add_urls.push(u);
            }
        }
        self.call(&Request::Update {
            selector: target,
            set,
            clear,
            sets,
        })?;
        ok_reply(&())
    }
}
