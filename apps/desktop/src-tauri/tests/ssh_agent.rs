//! « Ouvrir » against a real `sshd` and the `ssh` of the system (ADR 0109, lot 3): a real core
//! holds the key, the agent asks a user made for the test, and OpenSSH opens the session, through
//! a jump host too. Everything runs in the current account, on the loopback, on free ports, with
//! keys drawn for the test. Skipped, and said so, where `sshd` is not installed, unless
//! `HIRZLA_REQUIRE_SSHD=1`.
#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::io::Read;
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::{config, private_dir, socket, start_core, z};
use hirzla_core::connections::command::Tool;
use hirzla_crypto::ssh::test_keys::key_file;
use hirzla_crypto::ssh::{SshKeyFile, SshKeyType};
use hirzla_desktop::commands::{AppState, SecretRef};
use hirzla_desktop::link::CoreLink;
use hirzla_desktop::ssh_agent::consent::{Answer, Desk, Notice, Question};
use hirzla_desktop::ssh_agent::open::KeyUse;

/// A program of the system's OpenSSH: the one « Ouvrir » starts, not one found in `PATH`.
fn openssh(name: &str) -> PathBuf {
    if cfg!(windows) {
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        return Path::new(&root)
            .join("System32")
            .join("OpenSSH")
            .join(format!("{name}.exe"));
    }
    let folder = if name == "sshd" {
        "/usr/sbin"
    } else {
        "/usr/bin"
    };
    Path::new(folder).join(name)
}

/// A path as the files of OpenSSH take it.
fn shown(path: &Path) -> String {
    path.display().to_string().replace('\\', "/")
}

const PHRASE: &str = "Phrase-De-Passe-2f61";
const YES: Answer = Answer::Allowed {
    remember: false,
    save: false,
};

struct Sshd(Child);

impl Drop for Sshd {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// Runs `command`, for 30 s at most: whether it succeeded, and what it wrote.
fn run(command: &mut Command) -> (bool, String) {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    let status = loop {
        if let Some(s) = child.try_wait().unwrap() {
            break s;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            panic!("the command did not end");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let mut out = String::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut out)
        .unwrap();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut out)
        .unwrap();
    (status.success(), out)
}

/// A server with a host key of `kind`, which accepts the key of `authorized`: its port and its
/// fingerprint.
fn start_sshd(dir: &Path, name: &str, kind: &str, authorized: &str) -> (Sshd, u16, String) {
    let at = |f: &str| dir.join(format!("{name}-{f}"));
    let host = at("host");
    let made = run(Command::new(openssh("ssh-keygen"))
        .args(["-q", "-t", kind, "-N", "", "-f"])
        .arg(&host));
    assert!(made.0, "{}", made.1);
    let print = run(Command::new(openssh("ssh-keygen")).arg("-lf").arg(&host)).1;
    let print = print.split_whitespace().nth(1).unwrap().to_owned();
    std::fs::write(at("keys"), authorized).unwrap();
    // PAM does not exist on Windows, where the option is an error.
    let pam = if cfg!(windows) { "" } else { "UsePAM no\n" };
    let port = free_port();
    std::fs::write(
        at("config"),
        format!(
            "ListenAddress 127.0.0.1:{port}\nHostKey {}\nAuthorizedKeysFile {}\nPidFile none\n\
             StrictModes no\nPasswordAuthentication no\n\
             KbdInteractiveAuthentication no\n{pam}",
            shown(&host),
            shown(&at("keys")),
        ),
    )
    .unwrap();
    let server = Sshd(
        Command::new(openssh("sshd"))
            .arg("-D")
            .arg("-f")
            .arg(at("config"))
            .arg("-E")
            .arg(at("log"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let deadline = Instant::now() + Duration::from_secs(10);
    while TcpStream::connect(("127.0.0.1", port)).is_err() {
        assert!(
            Instant::now() < deadline,
            "sshd did not start: {}",
            std::fs::read_to_string(at("log")).unwrap_or_default()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    (server, port, print)
}

struct User {
    answer: Mutex<Answer>,
    asked: Mutex<Vec<Question>>,
    told: Mutex<Vec<Notice>>,
}

impl User {
    fn questions(&self) -> Vec<Question> {
        std::mem::take(&mut *self.asked.lock().unwrap())
    }
    fn notices(&self) -> Vec<Notice> {
        std::mem::take(&mut *self.told.lock().unwrap())
    }
}

impl Desk for User {
    fn ask(&self, question: &Question, _: &dyn Fn() -> bool) -> Answer {
        self.asked.lock().unwrap().push(question.clone());
        *self.answer.lock().unwrap()
    }
    fn tell(&self, notice: Notice, _: &str) {
        self.told.lock().unwrap().push(notice);
    }
}

struct Bench {
    state: AppState,
    known: PathBuf,
}

impl Bench {
    /// « Ouvrir », with the client run here instead of in a terminal.
    fn prepare(&self, target: &SecretRef) -> (PathBuf, Vec<String>) {
        let launch = self.state.prepare_connection(target, Tool::Ssh).unwrap();
        assert_eq!(launch.key, KeyUse::Agent);
        let config = launch.prepared.unwrap().config;
        // The jump host is reached by a second `ssh`, which reads only this file.
        let text = std::fs::read_to_string(&config).unwrap();
        let ours = format!(
            "BatchMode yes\nStrictHostKeyChecking accept-new\nUserKnownHostsFile {}\n{text}",
            shown(&self.known)
        );
        std::fs::write(&config, ours).unwrap();
        (config, launch.arguments)
    }

    fn ssh(
        &self,
        (config, arguments): &(PathBuf, Vec<String>),
        options: &[&str],
        then: &str,
    ) -> (bool, String) {
        run(Command::new(openssh("ssh"))
            .env_remove("SSH_AUTH_SOCK")
            .arg("-F")
            .arg(config)
            .args(options)
            .args(arguments)
            .arg(then))
    }

    fn connection(&self, fields: serde_json::Value) -> SecretRef {
        let new = serde_json::json!({ "kind": "ssh", "locker": null, "fields": fields });
        self.state
            .create_connection(serde_json::from_value(new).unwrap())
            .unwrap()
    }

    fn host_key(&self, target: &SecretRef) -> serde_json::Value {
        serde_json::to_value(self.state.connection_card(target).unwrap()).unwrap()["host_key"]
            .clone()
    }
}

#[test]
fn openssh_signs_in_with_a_key_of_the_vault() {
    let sshd = openssh("sshd");
    if !sshd.is_file() {
        assert!(
            std::env::var_os("HIRZLA_REQUIRE_SSHD").is_none_or(|v| v != "1"),
            "{} is not installed",
            sshd.display()
        );
        eprintln!("SKIPPED: {} is not installed", sshd.display());
        return;
    }
    // Windows: `whoami` puts the computer or the domain before the name.
    let me = run(&mut Command::new("whoami")).1;
    let me = me.trim().rsplit('\\').next().unwrap().to_owned();
    let logs = |dir: &Path| {
        ["rebond-log", "cible-log"]
            .map(|f| std::fs::read_to_string(dir.join(f)).unwrap_or_default())
            .join("\n")
    };
    let dir = private_dir();
    let sock = socket(dir.path());
    let _core = start_core(dir.path(), &sock, true);
    let state = AppState::new(Ok(CoreLink::new(config(&sock))));
    let master = "Mot-de-passe-maître-agent-5d0a";
    state.create_vault(z(master), z(master)).unwrap();
    let user = Arc::new(User {
        answer: Mutex::new(Answer::Refused),
        asked: Mutex::default(),
        told: Mutex::default(),
    });
    state.agent().set_desk(Arc::clone(&user) as Arc<dyn Desk>);

    // An encrypted key, whose passphrase only the vault holds.
    let file = key_file(SshKeyType::EcdsaP384, Some((PHRASE, 16)));
    let public =
        hirzla_crypto::ssh::host::public_key_line(SshKeyFile::parse(&file).unwrap().public_blob())
            .unwrap();
    let path = dir.path().join("cle");
    std::fs::write(&path, &*file).unwrap();
    let key = serde_json::json!({ "locker": null, "title": "Clé", "passphrase": PHRASE });
    let key = state
        .create_ssh_key(&path, serde_json::from_value(key).unwrap())
        .unwrap();
    std::fs::remove_file(&path).unwrap();

    let (_a, jump_port, jump_print) = start_sshd(dir.path(), "rebond", "rsa", &public);
    let (_b, port, print) = start_sshd(dir.path(), "cible", "ed25519", &public);
    let b = Bench {
        state,
        known: dir.path().join("known_hosts"),
    };
    let jump = b.connection(serde_json::json!({
        "title": "Rebond", "host": "localhost", "port": jump_port, "username": me,
        "ssh_key": key, "host_key": jump_print,
    }));
    let target = b.connection(serde_json::json!({
        "title": "Cible", "host": "127.0.0.1", "port": port, "username": me,
        "ssh_key": key, "host_key": print, "jump": jump,
    }));

    // « Ouvrir » is the consent, for each machine of the chain, once.
    let opened = b.prepare(&target);
    let (ok, out) = b.ssh(&opened, &[], "echo bonjour");
    assert!(ok && out.contains("bonjour"), "{out}\n{}", logs(dir.path()));
    assert!(user.questions().is_empty() && user.notices().is_empty());
    let (ok, _) = b.ssh(&opened, &[], "echo bonjour");
    assert!(!ok);
    let asked = user.questions();
    assert_eq!(asked[0].connection.as_str(), "Rebond");
    assert_eq!(
        (asked[0].fingerprint.as_str(), asked[0].program.as_str()),
        (
            jump_print.as_str(),
            openssh("ssh").file_name().unwrap().to_str().unwrap()
        )
    );

    // Without a fingerprint, « Ouvrir » does not say which machine: the window does, and saves it.
    let direct = b.connection(serde_json::json!({
        "title": "Directe", "host": "127.0.0.1", "port": port, "username": me, "ssh_key": key,
    }));
    *user.answer.lock().unwrap() = Answer::Allowed {
        remember: false,
        save: true,
    };
    let opened = b.prepare(&direct);
    let (ok, out) = b.ssh(&opened, &[], "echo bonjour");
    assert!(ok, "{out}");
    let asked = user.questions();
    assert!(asked.len() == 1 && !asked[0].known && asked[0].fingerprint == print);
    assert_eq!(b.host_key(&direct), print.as_str());

    // A forwarded agent has nothing for the machine it is forwarded to.
    let opened = b.prepare(&direct);
    let list = if cfg!(windows) {
        "ssh-add -L 2>&1 & echo fin"
    } else {
        "ssh-add -L 2>&1; echo fin"
    };
    let (_, out) = b.ssh(&opened, &["-A"], list);
    assert!(out.contains("fin") && !out.contains("ecdsa-sha2"), "{out}");
    // The `sshd` of Windows does not bring the request of `ssh-add` back to the agent: there, the
    // refusal itself is only in the tests of the module.
    let forwards = cfg!(unix);
    let notices = user.notices();
    assert!(
        notices == [Notice::Forwarded] || (!forwards && notices.is_empty()),
        "{notices:?}"
    );

    // The same key signs no file, even with a user who says yes to everything.
    *user.answer.lock().unwrap() = YES;
    let config = std::fs::read_to_string(&opened.0).unwrap();
    let value = |name: &str| {
        let line = config.lines().find(|l| l.trim().starts_with(name)).unwrap();
        line.split_whitespace().nth(1).unwrap().to_owned()
    };
    let (ok, _) = run(Command::new(openssh("ssh-keygen"))
        .env("SSH_AUTH_SOCK", value("IdentityAgent"))
        .args(["-Y", "sign", "-n", "file", "-f", &value("IdentityFile")])
        .arg(dir.path().join("cible-config")));
    assert!(!ok);
    assert!(user.questions().is_empty());

    // Another machine answers at the address of the connection.
    let impostor = b.connection(serde_json::json!({
        "title": "Imposteur", "host": "127.0.0.1", "port": port, "username": me,
        "ssh_key": key, "host_key": jump_print,
    }));
    user.notices();
    let (ok, _) = b.ssh(&b.prepare(&impostor), &[], "echo bonjour");
    assert!(!ok);
    assert_eq!(user.notices(), [Notice::HostChanged]);
    assert!(user.questions().is_empty());

    // Locked: the sockets go, and nothing opens.
    let opened = b.prepare(&direct);
    b.state.lock().unwrap();
    assert!(!b.ssh(&opened, &[], "echo bonjour").0);
    assert!(!opened.0.exists());

    // The log says what happened, and names nothing.
    let log = std::fs::read_to_string(dir.path().join("core.log")).unwrap();
    for outcome in ["opened", "refused", "allowed", "forwarded", "host_changed"] {
        if outcome == "forwarded" && !forwards {
            continue;
        }
        assert!(
            log.contains(&format!("event=ssh_consent outcome={outcome}")),
            "{outcome}"
        );
    }
    for name in ["Cible", "Rebond", "127.0.0.1", "SHA256:", PHRASE] {
        assert!(!log.contains(name), "{name}");
    }
}
