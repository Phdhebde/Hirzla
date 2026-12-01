//! The commands the Swift interface may send (and nothing else), as JSON, translated into
//! requests of the local API (`docs/api-locale.md`) to the core (ADR 0090 § 3).
//!
//! Every argument is deserialised into a strict type (unknown fields refused) and checked
//! before reaching the core. The interface receives index data (titles, user names, hosts) or
//! the one field it asked for; never a key. The core is reached as any client reaches it: a
//! connection to its endpoint, admitted by the core's gate.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use hirzla_core::client::Client;
use hirzla_core::methods::proto::{MethodCode, MethodReply, MethodRequest};
use hirzla_core::proto::{
    classes, ApiValue, ListEntry, Reply, Request, Selector, SetChanges, VaultState, MAX_PASSWORD,
    MAX_QUERY, MAX_TEXT,
};
use hirzla_core::registry::{id_hex, parse_id_hex};
use hirzla_core::totp::proto::{TotpReply, TotpRequest};
use hirzla_core::transport::Endpoint;
use hirzla_vault::model::Id16;
use hirzla_vault::secret::{Field, SecretType};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::error::IosError;

/// `kind` of the iOS keychain unlock method (`docs/format.md` § 4.2.1, ADR 0090).
pub const KIND_IOS_KEYCHAIN: u8 = 9;
/// Shortest master password accepted when creating a vault, in characters (as on the
/// desktop and on Android).
pub const MIN_MASTER_CHARS: usize = 12;
/// Longest URL of a login, bytes.
const MAX_URL: usize = 2048;
/// Longest wait for the core to listen after the application started it.
const START_WAIT: Duration = Duration::from_secs(10);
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
    /// Create the vault, then leave it unlocked.
    Create {
        /// Master password.
        password: Zeroizing<String>,
        /// The same, typed again.
        confirmation: Zeroizing<String>,
    },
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

/// Fields the interface may read.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FieldName {
    /// User name.
    Username,
    /// Password.
    Password,
    /// Notes.
    Notes,
}

impl FieldName {
    fn field(self) -> Field {
        match self {
            FieldName::Username => Field::Username,
            FieldName::Password => Field::Password,
            FieldName::Notes => Field::Notes,
        }
    }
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

/// The connection to the core of the application, opened on demand and opened again once
/// when the core closed it.
pub struct Bridge {
    endpoint: Endpoint,
    link: Mutex<Option<Client>>,
}

fn guard<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn id16(s: &str) -> Result<Id16, IosError> {
    parse_id_hex(s).ok_or(IosError::Invalid("Identifiant de secret non valide."))
}

fn selector(locker: &str, id: &str) -> Result<Selector, IosError> {
    Ok(Selector::Id {
        locker: id16(locker)?,
        id: id16(id)?,
    })
}

fn check_master(password: &str) -> Result<(), IosError> {
    if password.is_empty() || password.len() > MAX_PASSWORD {
        return Err(IosError::Invalid(
            "Le mot de passe maître doit compter de 1 à 4 096 octets.",
        ));
    }
    Ok(())
}

/// The master password of a vault to create, typed twice.
fn check_new_master(password: &str, confirmation: &str) -> Result<(), IosError> {
    check_master(password)?;
    if password.chars().count() < MIN_MASTER_CHARS {
        return Err(IosError::Invalid(
            "Le mot de passe maître doit compter au moins 12 caractères.",
        ));
    }
    if !hirzla_crypto::util::constant_time_eq(password.as_bytes(), confirmation.as_bytes()) {
        return Err(IosError::Invalid("Les deux saisies diffèrent."));
    }
    Ok(())
}

fn text(t: Zeroizing<String>, max: usize) -> Result<ApiValue, IosError> {
    if t.len() > max {
        return Err(IosError::Invalid("Valeur trop longue."));
    }
    Ok(ApiValue::Text(t))
}

fn nonempty(v: Option<Zeroizing<String>>) -> Option<Zeroizing<String>> {
    v.filter(|v| !v.trim().is_empty())
}

fn check_url(u: &Option<Zeroizing<String>>) -> Result<(), IosError> {
    if u.as_ref().is_some_and(|u| u.len() > MAX_URL) {
        return Err(IosError::Invalid("Adresse trop longue."));
    }
    Ok(())
}

fn check_title(t: &str) -> Result<(), IosError> {
    if t.trim().is_empty() {
        return Err(IosError::Invalid("Le titre est obligatoire."));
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
    serde_json::to_writer(&mut *out, &Ok { ok: value }).map_err(|_| IosError::Protocol)?;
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

impl Bridge {
    /// A bridge to the core listening on `endpoint`.
    #[must_use]
    pub fn new(endpoint: Endpoint) -> Bridge {
        Bridge {
            endpoint,
            link: Mutex::new(None),
        }
    }

    /// Waits until the core listens (it was just started on its thread), up to 10 seconds.
    ///
    /// # Errors
    /// [`IosError::CoreNotRunning`] when it never does.
    pub fn wait_for_core(&self) -> Result<(), IosError> {
        let started = Instant::now();
        loop {
            match Client::connect(&self.endpoint, None) {
                Ok(client) => {
                    *guard(&self.link) = Some(client);
                    return Ok(());
                }
                Err(_) if started.elapsed() < START_WAIT => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(_) => return Err(IosError::CoreNotRunning),
            }
        }
    }

    /// Runs `f` on the connection; opens it again once if the core closed it.
    fn with_client<T>(
        &self,
        f: impl Fn(&mut Client) -> Result<T, hirzla_core::client::ClientError>,
    ) -> Result<T, IosError> {
        let mut link = guard(&self.link);
        for attempt in 0..2 {
            if link.is_none() {
                *link = Some(Client::connect(&self.endpoint, None)?);
            }
            let Some(client) = link.as_mut() else {
                return Err(IosError::CoreNotRunning);
            };
            match f(client) {
                Ok(v) => return Ok(v),
                Err(hirzla_core::client::ClientError::Io(_)) if attempt == 0 => *link = None,
                Err(e) => return Err(e.into()),
            }
        }
        Err(IosError::CoreNotRunning)
    }

    fn call(&self, r: &Request) -> Result<Reply, IosError> {
        self.with_client(|c| c.call(r))
    }

    fn call_methods(&self, r: &MethodRequest) -> Result<MethodReply, IosError> {
        self.with_client(|c| c.call_methods(r))?
            .map_err(|(code, _)| IosError::Method(code))
    }

    fn call_totp(&self, r: &TotpRequest) -> Result<TotpReply, IosError> {
        self.with_client(|c| c.call_totp(r))?
            .map_err(IosError::Totp)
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
            _ => Err(IosError::Protocol),
        }
    }

    /// Handles one JSON command and returns the JSON reply. Never fails: a refusal is an
    /// `error` reply.
    #[must_use]
    pub fn handle(&self, input: &[u8]) -> Zeroizing<Vec<u8>> {
        let command = match serde_json::from_slice::<Command>(input) {
            Ok(c) => c,
            Err(_) => return error_reply(&IosError::Invalid("Commande non reconnue.")),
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
            } => {
                check_new_master(&password, &confirmation)?;
                drop(confirmation);
                self.call(&Request::Init {
                    password,
                    kdf: None,
                })?;
                ok_reply(&())
            }
            Command::Unlock { password } => {
                check_master(&password)?;
                self.call(&Request::Unlock { password })?;
                ok_reply(&())
            }
            Command::UnlockBiometrics {} => {
                let (rank, _) = self.biometrics()?;
                let rank = rank.ok_or(IosError::Method(MethodCode::Unavailable))?;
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
                    _ => Err(IosError::Protocol),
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
            Command::Reveal { locker, id, field } => {
                let request = Request::Read {
                    selector: selector(&locker, &id)?,
                    field: field.field(),
                };
                match self.call(&request)? {
                    Reply::Value(ApiValue::Text(t)) => ok_reply(&t),
                    _ => Err(IosError::Protocol),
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
                    return Err(IosError::Invalid(
                        "La longueur doit être comprise entre 8 et 128 caractères.",
                    ));
                }
                let classes = if symbols {
                    classes::ALL
                } else {
                    classes::LOWER | classes::UPPER | classes::DIGITS
                };
                match self.call(&Request::Generate { length, classes })? {
                    Reply::Generated(p) => ok_reply(&p),
                    _ => Err(IosError::Protocol),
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
                _ => Err(IosError::Protocol),
            },
            Command::SetTotp { locker, id, input } => {
                if input.trim().is_empty() || input.len() > MAX_QUERY {
                    return Err(IosError::Invalid("Clé TOTP vide ou trop longue."));
                }
                self.call_totp(&TotpRequest::Set {
                    locker: id16(&locker)?,
                    id: id16(&id)?,
                    input,
                })?;
                ok_reply(&())
            }
        }
    }

    fn status(&self) -> Result<StatusDto, IosError> {
        let info = match self.call(&Request::Status)? {
            Reply::Status(s) => s,
            _ => return Err(IosError::Protocol),
        };
        let (biometrics, can_enrol_biometrics) = match info.state {
            VaultState::Absent => (false, false),
            _ => {
                let (rank, can) = self.biometrics()?;
                (rank.is_some(), can)
            }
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
        })
    }

    fn list(&self, query: Option<Zeroizing<String>>) -> Result<Zeroizing<Vec<u8>>, IosError> {
        let query = query.filter(|q| !q.trim().is_empty());
        if query.as_ref().is_some_and(|q| q.len() > MAX_QUERY) {
            return Err(IosError::Invalid("Recherche trop longue."));
        }
        match self.call(&Request::List {
            query,
            include_trash: false,
        })? {
            Reply::List { entries, .. } => {
                let entries: Vec<EntryDto> = entries.into_iter().map(Into::into).collect();
                ok_reply(&entries)
            }
            _ => Err(IosError::Protocol),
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
            _ => Err(IosError::Protocol),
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
            _ => return Err(IosError::Protocol),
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
