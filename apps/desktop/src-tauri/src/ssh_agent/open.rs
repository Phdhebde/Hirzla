//! From a connection of the vault to the sockets of its chain, and what a key can do.

use std::sync::{Arc, Mutex};

use hirzla_core::connections::command::{arguments, Tool};
use hirzla_core::connections::proto::{
    ConnectionCard, ConnectionFields, ConnectionReply, ConnectionRequest, LinkState,
};
use hirzla_core::proto::{ErrorCode, ErrorReply};
use hirzla_core::ssh::proto::{ConsentOutcome, IdentityState, SshIdentity, SshReply, SshRequest};
use hirzla_crypto::ssh::AuthTarget;
use hirzla_vault::secret::SecretLink;
use serde::Serialize;
use zeroize::Zeroizing;

use super::{HopSpec, Keys, Prepared};
use crate::commands::{guard, AppState, SecretRef, State};
use crate::error::DesktopError;
use crate::link::{CoreLink, Opening};

/// The vault a connection was opened from: it stays the same when the user shows another one.
struct Vault {
    link: Arc<Mutex<CoreLink>>,
    opening: Opening,
}

impl Vault {
    fn identities(&self) -> Result<Vec<SshIdentity>, DesktopError> {
        match guard(&self.link).call_ssh(&SshRequest::Identities)? {
            SshReply::Identities(l) => Ok(l),
            _ => Err(DesktopError::Protocol),
        }
    }

    fn card(&self, connection: &SecretLink) -> Result<ConnectionCard, DesktopError> {
        match guard(&self.link).call_connection(&ConnectionRequest::Read {
            locker: connection.locker,
            id: connection.secret,
        })? {
            ConnectionReply::Card(card) => Ok(*card),
            _ => Err(DesktopError::Protocol),
        }
    }
}

impl Keys for Vault {
    fn opening(&self) -> u64 {
        self.opening.number()
    }

    fn holds(&self, key: &SecretLink, public: &[u8]) -> bool {
        self.identities().is_ok_and(|l| {
            l.iter().any(|i| {
                i.locker == key.locker
                    && i.id == key.secret
                    && matches!(&i.state, IdentityState::Usable(_, blob) if blob == public)
            })
        })
    }

    fn sign(&self, key: &SecretLink, target: &AuthTarget<'_>, request: &[u8]) -> Option<Vec<u8>> {
        let request = SshRequest::Sign {
            locker: key.locker,
            id: key.secret,
            session: target.session_id.to_vec(),
            host_key: target.host_key.to_vec(),
            request: request.to_vec(),
        };
        match guard(&self.link).call_ssh(&request) {
            Ok(SshReply::Signature(s)) => Some(s),
            _ => None,
        }
    }

    fn save_host_key(&self, connection: &SecretLink, fingerprint: &str) -> bool {
        guard(&self.link)
            .call_connection(&ConnectionRequest::Update {
                locker: connection.locker,
                id: connection.secret,
                set: ConnectionFields {
                    host_key: Some(Zeroizing::new(fingerprint.to_owned())),
                    ..ConnectionFields::default()
                },
                clear: Vec::new(),
            })
            .is_ok()
    }

    fn note(&self, outcome: ConsentOutcome) {
        let _ = guard(&self.link).call_ssh(&SshRequest::Consent(outcome));
    }
}

/// How the client will sign in, for the message shown after « Ouvrir ».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyUse {
    /// No key of the vault in this connection.
    None,
    /// With the keys of the vault.
    Agent,
    /// The passphrase of a key is not in the vault.
    PassphraseMissing,
    /// A key has a type Hirzla does not sign with.
    TypeRefused,
    /// A key file cannot be read, or the key is not there any more.
    Unreadable,
    /// This workstation cannot carry the agent.
    Unsupported,
}

/// What a key of the vault can do, for its record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeyStateDto {
    /// Whether it can sign, and why not.
    state: KeyUse,
    /// SSH name of its type, when it can be read and is one Hirzla signs with.
    key_type: Option<&'static str>,
    /// Whether it is under the size the ANSSI recommends.
    below_threshold: bool,
}

/// A connection ready to be opened.
pub struct Launch {
    /// Arguments of the client, without the configuration.
    pub arguments: Vec<String>,
    /// What the agent prepared, if it serves this connection.
    pub prepared: Option<Prepared>,
    /// What to say of the key.
    pub key: KeyUse,
}

fn problem(state: &IdentityState) -> Option<KeyUse> {
    match state {
        IdentityState::Usable(..) => None,
        IdentityState::PassphraseMissing(..) => Some(KeyUse::PassphraseMissing),
        IdentityState::TypeRefused => Some(KeyUse::TypeRefused),
        IdentityState::Unreadable => Some(KeyUse::Unreadable),
    }
}

impl AppState {
    /// Prepares « Ouvrir » (ADR 0109 § 5 and § 6): the arguments of `tool`, and for each machine of
    /// the chain whose key can sign, a socket and the consent for one session.
    ///
    /// # Errors
    /// [`DesktopError`]; `not_found` when the connection has no such command (RDP, broken
    /// chain, value to quote) or is in the trash.
    pub fn prepare_connection(
        &self,
        target: &SecretRef,
        tool: Tool,
    ) -> Result<Launch, DesktopError> {
        let (locker, secret) = target.ids()?;
        let link = self.vaults.active_link()?;
        let opening = guard(&link).opening().clone();
        let vault = Vault { link, opening };
        let target = SecretLink { locker, secret };
        let card = vault.card(&target)?;
        let arguments = arguments(&card, tool)
            .filter(|_| !card.trashed)
            .ok_or_else(|| DesktopError::Refused(ErrorReply::new(ErrorCode::NotFound)))?;

        let mut chain = Vec::with_capacity(card.jumps.len() + 1);
        for jump in &card.jumps {
            chain.push((jump.link, vault.card(&jump.link)?));
        }
        // `ssh` goes through the furthest jump host first; the card lists it last.
        chain.reverse();
        chain.push((target, card));

        let mut first_problem = None;
        let mut specs = Vec::new();
        if chain.iter().any(|(_, c)| c.ssh_key.is_some()) {
            let identities = vault.identities()?;
            for (connection, card) in chain {
                let (Some(key), Some(host)) = (card.ssh_key, card.fields.host) else {
                    continue;
                };
                let identity = identities.iter().find(|i| {
                    key.state == LinkState::Valid
                        && i.locker == key.link.locker
                        && i.id == key.link.secret
                });
                match identity.map(|i| (i, &i.state)) {
                    Some((i, IdentityState::Usable(_, public))) => specs.push(HopSpec {
                        connection,
                        connection_title: card.fields.title.unwrap_or_default(),
                        host,
                        host_key: card.fields.host_key,
                        key: key.link,
                        key_title: i.title.clone(),
                        public: public.clone(),
                    }),
                    other => {
                        first_problem = first_problem.or(Some(
                            other
                                .and_then(|(_, s)| problem(s))
                                .unwrap_or(KeyUse::Unreadable),
                        ));
                    }
                }
            }
        }
        if specs.is_empty() {
            return Ok(Launch {
                arguments,
                prepared: None,
                key: first_problem.unwrap_or(KeyUse::None),
            });
        }
        let keys: Arc<dyn Keys> = Arc::new(vault);
        // Without an agent the client still opens, with what the user has on this workstation.
        let prepared = self.agent.open(&keys, specs).ok().flatten();
        let key = match &prepared {
            Some(_) => first_problem.unwrap_or(KeyUse::Agent),
            None => KeyUse::Unsupported,
        };
        Ok(Launch {
            arguments,
            prepared,
            key,
        })
    }

    /// What an SSH key of the active vault can do.
    ///
    /// # Errors
    /// [`DesktopError`]; `not_found` if it is not an active SSH key.
    pub fn ssh_key_state(&self, target: &SecretRef) -> Result<KeyStateDto, DesktopError> {
        let (locker, id) = target.ids()?;
        let identities = match self.with_link(|l| l.call_ssh(&SshRequest::Identities))? {
            SshReply::Identities(l) => l,
            _ => return Err(DesktopError::Protocol),
        };
        let state = identities
            .into_iter()
            .find(|i| i.locker == locker && i.id == id)
            .ok_or_else(|| DesktopError::Refused(ErrorReply::new(ErrorCode::NotFound)))?
            .state;
        let key_type = match &state {
            IdentityState::Usable(t, _) | IdentityState::PassphraseMissing(t, _) => Some(*t),
            _ => None,
        };
        Ok(KeyStateDto {
            state: problem(&state).unwrap_or(KeyUse::Agent),
            key_type: key_type.map(|t| t.name()),
            below_threshold: key_type.is_some_and(|t| !t.reaches_anssi_threshold()),
        })
    }
}

/// See [`AppState::ssh_key_state`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn ssh_key_state(state: State<'_>, target: SecretRef) -> Result<KeyStateDto, DesktopError> {
    state.ssh_key_state(&target)
}
