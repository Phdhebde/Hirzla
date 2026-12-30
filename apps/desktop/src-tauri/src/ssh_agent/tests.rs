//! Every refusal of the agent (ADR 0109 § 3 to § 5), through its real socket or pipe, with a vault and a
//! user made for the test. The core's own refusals are in `hirzla-core`; a real `sshd` is in
//! `tests/ssh_agent.rs`.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use std::sync::atomic::AtomicU64;

use hirzla_core::transport::Connection;
use hirzla_crypto::ssh::test_keys::{host_signature, key_file, Request};
use hirzla_crypto::ssh::{SshKeyFile, SshKeyType};

use super::protocol::client;
use super::*;

const SESSION: [u8; 32] = [0x5a; 32];
const KEY: SecretLink = SecretLink {
    locker: [1; 16],
    secret: [2; 16],
};
const CONNECTION: SecretLink = SecretLink {
    locker: [1; 16],
    secret: [3; 16],
};
const YES: Answer = Answer::Allowed {
    remember: false,
    save: false,
};

type Log = Mutex<Vec<ConsentOutcome>>;

/// A vault with one key.
struct Vault {
    opening: AtomicU64,
    file: Zeroizing<Vec<u8>>,
    log: Log,
    saved: Mutex<Vec<String>>,
}

impl Keys for Vault {
    fn opening(&self) -> u64 {
        self.opening.load(Ordering::SeqCst)
    }
    fn holds(&self, key: &SecretLink, public: &[u8]) -> bool {
        *key == KEY && SshKeyFile::parse(&self.file).unwrap().public_blob() == public
    }
    fn sign(&self, key: &SecretLink, target: &AuthTarget<'_>, request: &[u8]) -> Option<Vec<u8>> {
        assert_eq!(*key, KEY);
        SshKeyFile::parse(&self.file)
            .unwrap()
            .sign_auth_request(None, target, request)
            .ok()
    }
    fn save_host_key(&self, connection: &SecretLink, fingerprint: &str) -> bool {
        assert_eq!(*connection, CONNECTION);
        guard(&self.saved).push(fingerprint.to_owned());
        true
    }
    fn note(&self, outcome: ConsentOutcome) {
        guard(&self.log).push(outcome);
    }
}

/// A user who always gives the same answer.
struct User {
    answer: Mutex<Answer>,
    asked: Mutex<Vec<Question>>,
    told: Mutex<Vec<Notice>>,
    /// Locked while the question is on screen.
    locks: Mutex<Option<Arc<Vault>>>,
}

impl Desk for User {
    fn ask(&self, question: &Question, still: &dyn Fn() -> bool) -> Answer {
        assert!(still());
        guard(&self.asked).push(question.clone());
        if let Some(vault) = guard(&self.locks).take() {
            vault.opening.fetch_add(1, Ordering::SeqCst);
            assert!(!still());
        }
        *guard(&self.answer)
    }
    fn tell(&self, notice: Notice, title: &str) {
        assert_eq!(title, "Serveur");
        guard(&self.told).push(notice);
    }
}

struct Bench {
    agent: Arc<Agent>,
    vault: Arc<Vault>,
    user: Arc<User>,
    public: Vec<u8>,
    host: Vec<u8>,
    host_file: Zeroizing<Vec<u8>>,
}

impl Drop for Bench {
    fn drop(&mut self) {
        self.agent.close();
    }
}

impl Bench {
    fn new(answer: Answer) -> Bench {
        static OPENINGS: AtomicU64 = AtomicU64::new(1000);
        let file = key_file(SshKeyType::Ed25519, None);
        let host_file = key_file(SshKeyType::EcdsaP256, None);
        let user = Arc::new(User {
            answer: Mutex::new(answer),
            asked: Mutex::default(),
            told: Mutex::default(),
            locks: Mutex::default(),
        });
        let agent = Arc::new(Agent::default());
        agent.set_desk(Arc::clone(&user) as Arc<dyn Desk>);
        Bench {
            agent,
            user,
            public: SshKeyFile::parse(&file).unwrap().public_blob().to_vec(),
            host: host_signature(&host_file, &SESSION).0,
            host_file,
            vault: Arc::new(Vault {
                opening: AtomicU64::new(OPENINGS.fetch_add(1000, Ordering::SeqCst)),
                file,
                log: Mutex::default(),
                saved: Mutex::default(),
            }),
        }
    }

    fn fingerprint(&self) -> String {
        HostKey::parse(&self.host).unwrap().fingerprint()
    }

    /// « Ouvrir » on the connection, which keeps `host_key`.
    fn open(&self, host_key: Option<&str>) -> Prepared {
        let keys: Arc<dyn Keys> = Arc::clone(&self.vault) as Arc<dyn Keys>;
        let text = |s: &str| Zeroizing::new(s.to_owned());
        let spec = HopSpec {
            connection: CONNECTION,
            connection_title: text("Serveur"),
            host: text("10.0.0.7"),
            host_key: host_key.map(text),
            key: KEY,
            key_title: text("Clé"),
            public: self.public.clone(),
        };
        self.agent.open(&keys, vec![spec]).unwrap().unwrap()
    }

    fn client(&self) -> Client {
        let hop = Arc::clone(guard(&self.agent.state).hops.last().unwrap());
        Client(transport::connect(&hop.endpoint).unwrap().0)
    }

    fn binding(&self, session: &[u8]) -> SessionBinding {
        let (host_key, signature) = host_signature(&self.host_file, session);
        SessionBinding {
            host_key,
            session: session.to_vec(),
            signature,
            forwarded: false,
        }
    }

    /// The request OpenSSH sends for `session`.
    fn auth(&self, session: &[u8]) -> Vec<u8> {
        Request::new(SshKeyType::Ed25519, &self.public, session, Some(&self.host)).encode()
    }

    /// A whole session, as `ssh` does it: whether a signature came.
    fn session(&self, session: &[u8]) -> bool {
        let mut c = self.client();
        assert!(c.bind(&self.binding(session)));
        assert!(c.lists_the_key());
        c.signs(&self.public, &self.auth(session))
    }

    fn log(&self) -> Vec<ConsentOutcome> {
        std::mem::take(&mut *guard(&self.vault.log))
    }

    fn asked(&self) -> usize {
        guard(&self.user.asked).len()
    }

    fn told(&self) -> Vec<Notice> {
        std::mem::take(&mut *guard(&self.user.told))
    }
}

struct Client(Connection);

impl Client {
    /// The kind of the reply and what follows; `None` when the agent hung up.
    fn call(&mut self, message: &[u8]) -> Option<(u8, Vec<u8>)> {
        self.0.write_all(message).ok()?;
        let reply = protocol::read_message(&mut self.0).ok()??;
        Some((reply[0], reply[1..].to_vec()))
    }
    fn bind(&mut self, b: &SessionBinding) -> bool {
        self.call(&client::bind(b)).unwrap().0 == 6
    }
    fn lists_the_key(&mut self) -> bool {
        let (kind, body) = self.call(&client::list()).unwrap();
        assert_eq!(kind, 12);
        body[3] == 1
    }
    fn signs(&mut self, key: &[u8], data: &[u8]) -> bool {
        self.call(&client::sign(key, data)).unwrap().0 == 14
    }
}

#[test]
fn opening_a_known_machine_grants_one_session() {
    let b = Bench::new(Answer::Refused);
    b.open(Some(&b.fingerprint()));
    assert!(b.session(&SESSION));
    assert_eq!(b.asked(), 0);
    // The next session, even to the same machine, is asked for.
    assert!(!b.session(&[7; 32]));
    let question = guard(&b.user.asked).pop().unwrap();
    assert!(question.known);
    assert_eq!(question.key.as_str(), "Clé");
    assert_eq!(question.connection.as_str(), "Serveur");
    assert_eq!(question.fingerprint, b.fingerprint());
    // This test is the client, as the system names it.
    let me = std::env::current_exe().unwrap();
    assert_eq!(question.program, me.file_name().unwrap().to_str().unwrap());
    assert_eq!(b.log(), [ConsentOutcome::Opened, ConsentOutcome::Refused]);
    // Two « Ouvrir » are worth two sessions.
    b.open(Some(&b.fingerprint()));
    b.open(Some(&b.fingerprint()));
    assert!(b.session(&[8; 32]) && b.session(&[9; 32]) && !b.session(&[10; 32]));
}

#[test]
fn the_grant_ends_after_its_time_and_when_the_client_did_not_start() {
    let b = Bench::new(Answer::Refused);
    let prepared = b.open(Some(&b.fingerprint()));
    let (hop, until) = &prepared.granted[0];
    assert!(until.saturating_duration_since(Instant::now()) <= GRANT);
    assert!(!hop.take_grant(*until));
    let prepared = b.open(Some(&b.fingerprint()));
    b.agent.give_up(&prepared);
    assert!(!prepared.config.exists());
    assert!(!b.session(&SESSION));
    assert_eq!(b.log(), [ConsentOutcome::Refused]);
}

#[test]
fn an_unknown_machine_is_shown_and_can_be_saved() {
    let b = Bench::new(Answer::Allowed {
        remember: false,
        save: true,
    });
    b.open(None);
    assert!(b.session(&SESSION));
    assert!(!guard(&b.user.asked)[0].known);
    assert_eq!(*guard(&b.vault.saved), [b.fingerprint()]);
    // Known from now on: the grant of « Ouvrir », not used yet, is worth the next session.
    assert!(b.session(&[7; 32]));
    assert_eq!(b.log(), [ConsentOutcome::Allowed, ConsentOutcome::Opened]);
    assert_eq!(b.asked(), 1);
}

#[test]
fn a_consent_is_remembered_for_this_key_and_machine_until_the_lock() {
    let b = Bench::new(Answer::Allowed {
        remember: true,
        save: false,
    });
    b.open(None);
    assert!(b.session(&SESSION) && b.session(&[7; 32]));
    assert_eq!(b.asked(), 1);
    assert_eq!(
        b.log(),
        [ConsentOutcome::Allowed, ConsentOutcome::Remembered]
    );
    // Another machine is another question.
    let other = key_file(SshKeyType::Ed25519, None);
    let (host_key, signature) = host_signature(&other, &SESSION);
    let mut c = b.client();
    assert!(c.bind(&SessionBinding {
        host_key: host_key.clone(),
        session: SESSION.to_vec(),
        signature,
        forwarded: false,
    }));
    let request = Request::new(SshKeyType::Ed25519, &b.public, &SESSION, Some(&host_key));
    assert!(c.signs(&b.public, &request.encode()));
    assert_eq!(b.asked(), 2);
    // Locked, then open again: everything is asked again.
    b.vault.opening.fetch_add(1, Ordering::SeqCst);
    b.agent.sweep();
    assert!(guard(&b.agent.state).remembered.is_empty());
    b.open(None);
    assert!(b.session(&SESSION));
    assert_eq!(b.asked(), 3);
}

#[test]
fn a_client_that_does_not_name_its_session_gets_nothing() {
    let b = Bench::new(YES);
    b.open(Some(&b.fingerprint()));
    let mut c = b.client();
    assert!(!c.lists_the_key());
    assert!(!c.signs(&b.public, &b.auth(&SESSION)));
    // Too late.
    assert!(!c.bind(&b.binding(&SESSION)));
    assert!(!b.client().signs(&b.public, &b.auth(&SESSION)));
    assert_eq!(b.told()[0], Notice::NotBound);
    assert_eq!(b.log()[0], ConsentOutcome::NotBound);
    assert_eq!(b.asked(), 0);
}

#[test]
fn a_binding_must_be_signed_by_the_host_of_the_connection() {
    let b = Bench::new(YES);
    b.open(Some(&b.fingerprint()));
    let good = || b.binding(&SESSION);
    let other = host_signature(&key_file(SshKeyType::EcdsaP256, None), &SESSION);
    for (what, binding, notice) in [
        (
            "signature of another session",
            SessionBinding {
                session: vec![7; 32],
                ..good()
            },
            Notice::HostUnverified,
        ),
        (
            "signature of another host",
            SessionBinding {
                signature: other.1.clone(),
                ..good()
            },
            Notice::HostUnverified,
        ),
        (
            "no signature",
            SessionBinding {
                signature: Vec::new(),
                ..good()
            },
            Notice::HostUnverified,
        ),
        (
            "not a key",
            SessionBinding {
                host_key: b"x".to_vec(),
                ..good()
            },
            Notice::HostUnverified,
        ),
        (
            "forwarded",
            SessionBinding {
                forwarded: true,
                ..good()
            },
            Notice::Forwarded,
        ),
        (
            "another machine",
            SessionBinding {
                host_key: other.0.clone(),
                signature: other.1.clone(),
                ..good()
            },
            Notice::HostChanged,
        ),
    ] {
        guard(&guard(&b.agent.state).hops[0].state).told.clear();
        let mut c = b.client();
        assert!(!c.bind(&binding), "{what}");
        assert_eq!(b.told(), [notice], "{what}");
        assert_eq!(b.log().len(), 1, "{what}");
        // Nothing more on this connection, even with a good binding.
        assert!(!c.bind(&good()), "{what}");
        assert!(!c.lists_the_key(), "{what}");
        assert!(!c.signs(&b.public, &b.auth(&SESSION)), "{what}");
    }
    assert_eq!(b.asked(), 0);
}

#[test]
fn a_second_binding_is_a_forwarded_agent() {
    let b = Bench::new(YES);
    b.open(Some(&b.fingerprint()));
    let mut c = b.client();
    assert!(c.bind(&b.binding(&SESSION)));
    assert!(!c.bind(&b.binding(&[7; 32])));
    assert!(!c.lists_the_key());
    assert!(!c.signs(&b.public, &b.auth(&SESSION)));
    assert_eq!(b.log()[0], ConsentOutcome::Forwarded);
}

#[test]
fn nobody_is_asked_about_something_else_than_a_session() {
    let b = Bench::new(YES);
    b.open(Some(&b.fingerprint()));
    let mut c = b.client();
    assert!(c.bind(&b.binding(&SESSION)));
    let other = key_file(SshKeyType::Ed25519, None);
    let other = SshKeyFile::parse(&other).unwrap().public_blob().to_vec();
    let service = Request {
        service: b"autre-service",
        ..Request::new(SshKeyType::Ed25519, &b.public, &SESSION, Some(&b.host))
    };
    for (what, key, data) in [
        ("arbitrary bytes", &b.public, b"SSHSIG quelconque".to_vec()),
        ("another service", &b.public, service.encode()),
        ("another session", &b.public, b.auth(&[7; 32])),
        ("another key", &other, b.auth(&SESSION)),
        (
            "another host",
            &b.public,
            Request::new(SshKeyType::Ed25519, &b.public, &SESSION, Some(&other)).encode(),
        ),
    ] {
        assert!(!c.signs(key, &data), "{what}");
    }
    // Adding a key, locking the agent: a refusal, and the connection goes on.
    assert_eq!(c.call(&[0, 0, 0, 1, 17]).unwrap().0, 5);
    assert!(b.log().is_empty() && b.asked() == 0);
    assert!(c.signs(&b.public, &b.auth(&SESSION)));
    // A malformed message ends it.
    assert!(c.call(&[0, 0, 0, 1, 13]).is_none());
}

#[test]
fn a_locked_vault_answers_nothing_and_leaves_no_file() {
    let b = Bench::new(YES);
    let prepared = b.open(None);
    let hop = Arc::clone(&prepared.granted[0].0);
    let files = [
        prepared.config.clone(),
        hop.public_file.clone(),
        #[cfg(unix)]
        hop.endpoint.file_beside("sock").unwrap(),
    ];
    #[cfg(unix)]
    for f in &files {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(f).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "{}", f.display());
    }
    // Locked while the question is on screen: a « yes » is worth nothing.
    *guard(&b.user.locks) = Some(Arc::clone(&b.vault));
    let mut c = b.client();
    assert!(c.bind(&b.binding(&SESSION)));
    assert!(!c.signs(&b.public, &b.auth(&SESSION)));
    assert_eq!(b.asked(), 1);
    assert!(c.call(&client::list()).is_none());
    // The other sockets of this vault are closed at the next look at its state.
    b.agent.sweep();
    let gone = Instant::now() + Duration::from_secs(5);
    while files.iter().any(|f| f.exists()) || transport::connect(&hop.endpoint).is_ok() {
        assert!(Instant::now() < gone, "files left");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(transport::connect(&hop.endpoint).is_err());
}

#[test]
fn clients_are_bounded() {
    let b = Bench::new(YES);
    b.open(Some(&b.fingerprint()));
    let mut held: Vec<Client> = Vec::new();
    for _ in 0..MAX_CLIENTS {
        let mut c = b.client();
        assert!(c.bind(&b.binding(&SESSION)));
        held.push(c);
    }
    assert!(b.client().call(&client::list()).is_none());
}
