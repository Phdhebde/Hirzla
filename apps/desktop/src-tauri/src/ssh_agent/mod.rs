//! SSH agent backed by the core (ADR 0109 § 2 to § 6, `docs/api-locale.md` § 33.6), for the
//! connections opened with « Ouvrir ».
//!
//! This process holds no key: it listens, checks which host the session is with, asks the user,
//! and lets the core sign. Each connection has **its own socket**, so that a request says by itself
//! which connection and which key it is about, whatever program sends it.
//!
//! - [`protocol`]: the messages;
//! - [`client_config`]: what `ssh` is given to find the socket;
//! - [`consent`]: the window that asks, and the messages shown;
//! - [`open`]: from a connection of the vault to a socket, and the state of a key;
//! - this file: who gets an answer. Everything granted belongs to one opening of the vault
//!   ([`crate::link::Opening`]) and ends with it.

pub mod client_config;
pub mod consent;
pub mod open;
pub mod protocol;

#[cfg(test)]
mod tests;

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use hirzla_core::ssh::proto::ConsentOutcome;
use hirzla_core::transport::{self, Endpoint, Listener, PeerIdentity, TransportError};
use hirzla_crypto::ssh::host::{public_key_line, HostKey};
use hirzla_crypto::ssh::AuthTarget;
use hirzla_vault::secret::SecretLink;
use zeroize::Zeroizing;

use crate::commands::guard;
use client_config::Machine;
use consent::{Answer, Desk, Notice, Question};
use protocol::{AgentMessage, SessionBinding};

/// How long « Ouvrir » is worth a consent.
pub const GRANT: Duration = Duration::from_secs(60);
/// Longest silence of a client: the time to type a password for another machine of the chain.
const SILENCE: Duration = Duration::from_secs(600);
/// Most clients at once on one socket.
const MAX_CLIENTS: usize = 8;
/// Most connections with a socket; the oldest one goes.
const MAX_HOPS: usize = 64;

/// What the agent asks of one vault.
pub trait Keys: Send + Sync {
    /// The number of its opening now.
    fn opening(&self) -> u64;
    /// Whether it is open and holds this key, with this public half, able to sign.
    fn holds(&self, key: &SecretLink, public: &[u8]) -> bool;
    /// Has the core sign.
    fn sign(&self, key: &SecretLink, target: &AuthTarget<'_>, request: &[u8]) -> Option<Vec<u8>>;
    /// Keeps the fingerprint of the host in the connection.
    fn save_host_key(&self, connection: &SecretLink, fingerprint: &str) -> bool;
    /// Tells the core's log.
    fn note(&self, outcome: ConsentOutcome);
}

/// One machine of a chain, whose key is in the vault.
pub struct HopSpec {
    /// The connection.
    pub connection: SecretLink,
    /// Its title.
    pub connection_title: Zeroizing<String>,
    /// Its host, as `ssh` is given it.
    pub host: Zeroizing<String>,
    /// The fingerprint it keeps, if any.
    pub host_key: Option<Zeroizing<String>>,
    /// The key.
    pub key: SecretLink,
    /// Its title.
    pub key_title: Zeroizing<String>,
    /// Its public half (SSH wire format).
    pub public: Vec<u8>,
}

/// What changes in the life of a hop.
struct HopState {
    host_key: Option<Zeroizing<String>>,
    /// One session each, until then.
    grants: Vec<Instant>,
    /// Said since the last « Ouvrir »: a program that insists does not repeat a message.
    told: Vec<Notice>,
}

/// A connection with its socket.
struct Hop {
    keys: Arc<dyn Keys>,
    /// The opening of the vault it belongs to.
    opening: u64,
    spec: HopSpec,
    endpoint: Endpoint,
    public_file: PathBuf,
    state: Mutex<HopState>,
    clients: AtomicUsize,
    closed: AtomicBool,
}

impl Hop {
    fn alive(&self) -> bool {
        !self.closed.load(Ordering::SeqCst) && self.keys.opening() == self.opening
    }

    /// Takes the grant of one « Ouvrir », if one is left.
    fn take_grant(&self, now: Instant) -> bool {
        let mut state = guard(&self.state);
        state.grants.retain(|until| *until > now);
        if state.grants.is_empty() {
            return false;
        }
        state.grants.remove(0);
        true
    }

    /// Ends the listening thread, which removes the socket.
    fn close(&self) {
        if !self.closed.swap(true, Ordering::SeqCst) {
            let _ = std::fs::remove_file(&self.public_file);
            // Wakes the thread up.
            let _ = transport::connect(&self.endpoint);
        }
    }
}

/// « Ne plus demander pour cette machine »: a key and a host key, never a program.
struct Remembered {
    opening: u64,
    key: SecretLink,
    host_key: String,
}

#[derive(Default)]
struct State {
    hops: Vec<Arc<Hop>>,
    remembered: Vec<Remembered>,
    /// Configuration files not removed yet.
    configs: Vec<(u64, PathBuf)>,
}

/// The SSH agent of this process.
#[derive(Default)]
pub struct Agent {
    state: Mutex<State>,
    desk: Mutex<Option<Arc<dyn Desk>>>,
}

/// What « Ouvrir » hands to the client, and what it granted.
pub struct Prepared {
    /// Configuration file, for `-F`.
    pub config: PathBuf,
    granted: Vec<(Arc<Hop>, Instant)>,
}

/// The host a client is bound to.
struct Bound {
    host: HostKey,
    session: Vec<u8>,
}

impl Agent {
    /// Where the questions and the messages go. Without a desk every question is refused.
    pub fn set_desk(&self, desk: Arc<dyn Desk>) {
        *guard(&self.desk) = Some(desk);
    }

    /// Opens (or keeps) the socket of each machine of `specs`, grants one session to each whose
    /// host key is known, and writes the configuration. `None` when this workstation cannot carry
    /// it: the files would be in a directory whose name `ssh` could misread.
    ///
    /// # Errors
    /// [`TransportError`].
    pub fn open(
        self: &Arc<Self>,
        keys: &Arc<dyn Keys>,
        specs: Vec<HopSpec>,
    ) -> Result<Option<Prepared>, TransportError> {
        self.sweep();
        let Some(config) = Endpoint::for_ssh_agent()?
            .file_beside("conf")
            .filter(|p| client_config::plain(p).is_some())
        else {
            return Ok(None);
        };
        if let Some(folder) = config.parent() {
            client_config::remove_stale(folder);
        }
        let opening = keys.opening();
        let mut hops = Vec::with_capacity(specs.len());
        for spec in specs {
            hops.push(self.hop(keys, opening, spec)?);
        }
        let agents: Vec<String> = hops.iter().map(|h| h.endpoint.for_openssh()).collect();
        let machines: Vec<Machine<'_>> = hops
            .iter()
            .zip(&agents)
            .map(|(h, agent)| Machine {
                host: &h.spec.host,
                agent,
                key: &h.public_file,
            })
            .collect();
        let text = client_config::text(&machines).ok_or(TransportError::Unsafe)?;
        client_config::write_private(&config, &text)?;
        guard(&self.state).configs.push((opening, config.clone()));
        let until = Instant::now() + GRANT;
        for hop in &hops {
            let mut state = guard(&hop.state);
            state.told.clear();
            state.grants.push(until);
        }
        Ok(Some(Prepared {
            config,
            granted: hops.into_iter().map(|h| (h, until)).collect(),
        }))
    }

    /// The client was started: its configuration goes once it is read.
    pub fn started(&self, prepared: &Prepared) {
        client_config::remove_later(prepared.config.clone());
    }

    /// The client could not be started: nothing is granted.
    pub fn give_up(&self, prepared: &Prepared) {
        let _ = std::fs::remove_file(&prepared.config);
        for (hop, until) in &prepared.granted {
            let mut state = guard(&hop.state);
            if let Some(i) = state.grants.iter().position(|g| g == until) {
                state.grants.remove(i);
            }
        }
    }

    /// The socket of a connection: the one it has, or a new one.
    fn hop(
        self: &Arc<Self>,
        keys: &Arc<dyn Keys>,
        opening: u64,
        spec: HopSpec,
    ) -> Result<Arc<Hop>, TransportError> {
        let mut state = guard(&self.state);
        if let Some(i) = state
            .hops
            .iter()
            .position(|h| h.opening == opening && h.spec.connection == spec.connection)
        {
            let old = &state.hops[i].spec;
            let same = old.key == spec.key
                && old.public == spec.public
                && old.host == spec.host
                && old.connection_title == spec.connection_title
                && old.key_title == spec.key_title;
            if same && !state.hops[i].closed.load(Ordering::SeqCst) {
                let hop = Arc::clone(&state.hops[i]);
                guard(&hop.state).host_key = spec.host_key;
                return Ok(hop);
            }
            state.hops.remove(i).close();
        }
        if state.hops.len() >= MAX_HOPS {
            state.hops.remove(0).close();
        }
        let endpoint = Endpoint::for_ssh_agent()?;
        let public_file = endpoint.file_beside("pub").ok_or(TransportError::Unsafe)?;
        let line = public_key_line(&spec.public).map_err(|_| TransportError::Unsafe)?;
        let mut listener = Listener::bind(&endpoint)?;
        client_config::write_private(&public_file, &format!("{line}\n"))?;
        let hop = Arc::new(Hop {
            keys: Arc::clone(keys),
            opening,
            state: Mutex::new(HopState {
                host_key: spec.host_key.clone(),
                grants: Vec::new(),
                told: Vec::new(),
            }),
            spec,
            endpoint,
            public_file,
            clients: AtomicUsize::new(0),
            closed: AtomicBool::new(false),
        });
        state.hops.push(Arc::clone(&hop));
        drop(state);
        let agent = Arc::clone(self);
        let listening = Arc::clone(&hop);
        std::thread::spawn(move || agent.listen(&listening, &mut listener));
        Ok(hop)
    }

    /// Closes what belongs to a vault locked since.
    pub fn sweep(&self) {
        self.close_where(|h| !h.alive());
    }

    /// Closes everything: this process stops.
    pub fn close(&self) {
        self.close_where(|_| true);
    }

    fn close_where(&self, gone: impl Fn(&Hop) -> bool) {
        let mut ended = Vec::new();
        {
            let mut state = guard(&self.state);
            let mut i = 0;
            while i < state.hops.len() {
                if gone(&state.hops[i]) {
                    ended.push(state.hops.remove(i));
                } else {
                    i += 1;
                }
            }
            let over: Vec<u64> = ended.iter().map(|h| h.opening).collect();
            let live: Vec<u64> = state.hops.iter().map(|h| h.opening).collect();
            let is_over = |o: &u64| over.contains(o) && !live.contains(o);
            state.remembered.retain(|r| !is_over(&r.opening));
            state.configs.retain(|(opening, path)| {
                if is_over(opening) {
                    let _ = std::fs::remove_file(path);
                }
                !is_over(opening) && path.exists()
            });
        }
        for hop in ended {
            hop.close();
        }
    }

    fn listen(self: &Arc<Self>, hop: &Arc<Hop>, listener: &mut Listener) {
        while !hop.closed.load(Ordering::SeqCst) {
            let Ok((mut client, peer)) = listener.accept() else {
                // Too many open files, for example: not worth a busy loop.
                std::thread::sleep(Duration::from_millis(50));
                continue;
            };
            if !peer.same_user
                || !hop.alive()
                || hop.clients.load(Ordering::SeqCst) >= MAX_CLIENTS
                || client.set_read_timeout(Some(SILENCE)).is_err()
            {
                continue;
            }
            hop.clients.fetch_add(1, Ordering::SeqCst);
            let (agent, hop) = (Arc::clone(self), Arc::clone(hop));
            std::thread::spawn(move || {
                agent.serve(&hop, &peer, &mut client);
                hop.clients.fetch_sub(1, Ordering::SeqCst);
            });
        }
    }

    /// Answers one client until it leaves, or says something malformed.
    fn serve(&self, hop: &Hop, peer: &PeerIdentity, client: &mut (impl Read + Write)) {
        // `None`: not bound yet. `Some(None)`: refused, for good.
        let mut bound: Option<Option<Bound>> = None;
        while let Ok(Some(message)) = protocol::read_message(client) {
            if !hop.alive() {
                return;
            }
            let reply = match protocol::parse(&message) {
                None => return,
                Some(AgentMessage::Other) => protocol::failure(),
                Some(AgentMessage::Bind(b)) => {
                    // A second binding is what a forwarded agent does.
                    let accepted = match &bound {
                        None => self.bind(hop, b),
                        Some(Some(_)) => {
                            self.refuse(hop, ConsentOutcome::Forwarded, Notice::Forwarded)
                        }
                        Some(None) => None,
                    };
                    let done = accepted.is_some();
                    bound = Some(accepted);
                    if done {
                        protocol::success()
                    } else {
                        protocol::failure()
                    }
                }
                Some(AgentMessage::Identities) => {
                    if bound.is_none() {
                        bound = Some(self.refuse(hop, ConsentOutcome::NotBound, Notice::NotBound));
                    }
                    let listed = matches!(bound, Some(Some(_)))
                        && hop.keys.holds(&hop.spec.key, &hop.spec.public);
                    protocol::identities(listed.then_some(hop.spec.public.as_slice()))
                }
                Some(AgentMessage::Sign { key, data }) => match &bound {
                    Some(Some(b)) => self
                        .sign(hop, peer, b, &key, &data)
                        .map_or_else(protocol::failure, |s| protocol::signature(&s)),
                    _ => protocol::failure(),
                },
            };
            if client.write_all(&reply).is_err() || client.flush().is_err() {
                return;
            }
        }
    }

    /// Checks a binding: signed by the host, not forwarded, and with the host of the connection.
    fn bind(&self, hop: &Hop, binding: SessionBinding) -> Option<Bound> {
        let Some(host) = HostKey::parse(&binding.host_key).ok().filter(|h| {
            h.verify_session(&binding.session, &binding.signature)
                .is_ok()
        }) else {
            return self.refuse(hop, ConsentOutcome::NotBound, Notice::HostUnverified);
        };
        if binding.forwarded {
            return self.refuse(hop, ConsentOutcome::Forwarded, Notice::Forwarded);
        }
        let expected = guard(&hop.state).host_key.clone();
        if expected.is_some_and(|e| *e != host.fingerprint()) {
            return self.refuse(hop, ConsentOutcome::HostChanged, Notice::HostChanged);
        }
        Some(Bound {
            host,
            session: binding.session,
        })
    }

    /// Logs a refusal, says it once, and returns nothing.
    fn refuse<T>(&self, hop: &Hop, outcome: ConsentOutcome, notice: Notice) -> Option<T> {
        hop.keys.note(outcome);
        self.tell(hop, notice);
        None
    }

    fn tell(&self, hop: &Hop, notice: Notice) {
        {
            let mut state = guard(&hop.state);
            if state.told.contains(&notice) {
                return;
            }
            state.told.push(notice);
        }
        let desk = guard(&self.desk).clone();
        if let Some(desk) = desk {
            desk.tell(notice, &hop.spec.connection_title);
        }
    }

    fn sign(
        &self,
        hop: &Hop,
        peer: &PeerIdentity,
        bound: &Bound,
        key: &[u8],
        data: &[u8],
    ) -> Option<Vec<u8>> {
        let target = AuthTarget {
            session_id: &bound.session,
            host_key: bound.host.blob(),
        };
        // The core checks again; here, so that nobody is asked about something else.
        if key != hop.spec.public || !target.accepts(key, data) {
            return None;
        }
        let outcome = self.consent(hop, peer, &bound.host.fingerprint());
        hop.keys.note(outcome);
        let granted = matches!(
            outcome,
            ConsentOutcome::Opened | ConsentOutcome::Allowed | ConsentOutcome::Remembered
        );
        // Locked while the question was on screen: the answer came too late.
        if !granted || !hop.alive() {
            return None;
        }
        let signature = hop.keys.sign(&hop.spec.key, &target, data);
        if signature.is_none() && hop.alive() {
            self.tell(hop, Notice::KeyUnusable);
        }
        signature
    }

    /// Whether the user agrees (ADR 0109 § 5). The host key was checked against the one of the
    /// connection when the client was bound.
    fn consent(&self, hop: &Hop, peer: &PeerIdentity, fingerprint: &str) -> ConsentOutcome {
        // Read again: another session may have saved it, or « Ouvrir » changed it, since.
        let known = match guard(&hop.state).host_key.as_deref() {
            Some(k) if k.as_str() != fingerprint => return ConsentOutcome::HostChanged,
            k => k.is_some(),
        };
        // Only a known machine is the one « Ouvrir » was pressed for.
        if known && hop.take_grant(Instant::now()) {
            return ConsentOutcome::Opened;
        }
        if guard(&self.state)
            .remembered
            .iter()
            .any(|r| r.opening == hop.opening && r.key == hop.spec.key && r.host_key == fingerprint)
        {
            return ConsentOutcome::Remembered;
        }
        let Some(desk) = guard(&self.desk).clone() else {
            return ConsentOutcome::Refused;
        };
        let (program, path) = program(peer.executable.as_deref());
        let question = Question {
            key: hop.spec.key_title.clone(),
            connection: hop.spec.connection_title.clone(),
            fingerprint: fingerprint.to_owned(),
            known,
            program,
            path,
        };
        match desk.ask(&question, &|| hop.alive()) {
            Answer::Refused => ConsentOutcome::Refused,
            Answer::Expired => ConsentOutcome::Expired,
            Answer::Allowed { remember, save } => {
                if !hop.alive() {
                    return ConsentOutcome::Refused;
                }
                if remember {
                    guard(&self.state).remembered.push(Remembered {
                        opening: hop.opening,
                        key: hop.spec.key,
                        host_key: fingerprint.to_owned(),
                    });
                }
                if save && !known {
                    if hop.keys.save_host_key(&hop.spec.connection, fingerprint) {
                        guard(&hop.state).host_key = Some(Zeroizing::new(fingerprint.to_owned()));
                    } else {
                        self.tell(hop, Notice::NotSaved);
                    }
                }
                ConsentOutcome::Allowed
            }
        }
    }
}

/// The name and the path of the program that asks, as the system gives them: a hint, not a proof.
fn program(executable: Option<&Path>) -> (String, String) {
    executable.map_or_else(Default::default, |p| {
        (
            p.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            p.to_string_lossy().into_owned(),
        )
    })
}
