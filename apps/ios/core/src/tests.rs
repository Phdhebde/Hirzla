//! The bridge end to end on the host: a real `hirzla-core` process, started with this test
//! executable as its only allowed client, in a private temporary directory; the bridge talks to
//! it exactly as it talks to the core thread on iOS. The in-process transport and the keychain
//! method run in the simulator (`apps/ios/HirzlaTests`).
//!
//! Unix only. These tests live in the crate, not under `tests/`: the package has one crate
//! root, the one that denies `unsafe_code` (`hirzla-keystore/tests/unsafe_policy.rs`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use hirzla_core::transport::Endpoint;
use serde_json::{json, Value};

use crate::bridge::Bridge;

const MASTER: &str = "Mot-de-passe-du-coffre-iphone-71b2";

fn core_exe() -> PathBuf {
    static BUILT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    BUILT
        .get_or_init(|| {
            let me = std::env::current_exe().unwrap();
            let dir = me
                .ancestors()
                .find(|d| d.file_name().and_then(|n| n.to_str()) == Some("deps"))
                .and_then(std::path::Path::parent)
                .expect("test executable outside the target directory");
            let path = dir.join("hirzla-core");
            if !path.exists() {
                let status = Command::new(env!("CARGO"))
                    .args(["build", "-p", "hirzla-core", "--bin", "hirzla-core"])
                    .status()
                    .expect("cargo build hirzla-core");
                assert!(status.success(), "cannot build hirzla-core");
            }
            path
        })
        .clone()
}

/// A core of its own, stopped with the test.
struct Phone {
    _dir: tempfile::TempDir,
    core: Child,
    bridge: Bridge,
}

impl Drop for Phone {
    fn drop(&mut self) {
        let _ = self.core.kill();
        let _ = self.core.wait();
    }
}

fn phone() -> Phone {
    let dir = tempfile::Builder::new().prefix("hz").tempdir().unwrap();
    let root = std::fs::canonicalize(dir.path()).unwrap();
    let core_dir = root.join("core");
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&core_dir)
        .unwrap();
    let socket = core_dir.join("core.sock");
    let core = Command::new(core_exe())
        .arg("--socket")
        .arg(&socket)
        .arg("--vault")
        .arg(root.join("coffre.hirzla"))
        .arg("--log")
        .arg(core_dir.join("core.log"))
        .arg("--allow-exe")
        .arg(std::env::current_exe().unwrap())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let bridge = Bridge::new(Endpoint::parse(socket.as_os_str()).unwrap());
    bridge.wait_for_core().unwrap();
    Phone {
        _dir: dir,
        core,
        bridge,
    }
}

impl Phone {
    fn send(&self, command: &Value) -> Value {
        let out = self.bridge.handle(command.to_string().as_bytes());
        serde_json::from_slice(&out).unwrap()
    }

    fn ok(&self, command: &Value) -> Value {
        let reply = self.send(command);
        assert!(reply.get("error").is_none(), "{command} → {reply}");
        reply["ok"].clone()
    }

    fn error(&self, command: &Value) -> String {
        let reply = self.send(command);
        reply["error"]["code"]
            .as_str()
            .unwrap_or_else(|| panic!("{command} should fail: {reply}"))
            .to_owned()
    }

    fn state(&self) -> String {
        self.ok(&json!({"cmd": "status"}))["state"]
            .as_str()
            .unwrap()
            .to_owned()
    }
}

#[test]
fn create_unlock_and_read_a_login() {
    let p = phone();
    assert_eq!(p.state(), "absent");
    // The master password is checked by the bridge before the core sees it.
    assert_eq!(
        p.error(&json!({"cmd": "create", "password": "court", "confirmation": "court"})),
        "invalid"
    );
    assert_eq!(
        p.error(&json!({"cmd": "create", "password": MASTER, "confirmation": "autre chose"})),
        "invalid"
    );
    p.ok(&json!({"cmd": "create", "password": MASTER, "confirmation": MASTER}));
    assert_eq!(p.state(), "unlocked");
    let status = p.ok(&json!({"cmd": "status"}));
    // No keychain method on the host.
    assert_eq!(status["biometrics"], false);
    assert_eq!(status["can_enrol_biometrics"], false);

    let created = p.ok(&json!({
        "cmd": "create_login",
        "title": "Console d'administration",
        "username": "admin",
        "password": "s3cr3t-très-long",
        "url": "https://console.example",
        "notes": null,
    }));
    let (locker, id) = (
        created["locker"].as_str().unwrap().to_owned(),
        created["id"].as_str().unwrap().to_owned(),
    );
    let list = p.ok(&json!({"cmd": "list", "query": "console"}));
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(list[0]["title"], "Console d'administration");
    assert_eq!(list[0]["username"], "admin");
    assert_eq!(list[0]["hosts"][0], "console.example");
    // The list never carries the password.
    assert!(!list.to_string().contains("s3cr3t"));
    assert_eq!(
        p.ok(&json!({"cmd": "reveal", "locker": locker, "id": id, "field": "password"})),
        "s3cr3t-très-long"
    );
    assert!(p
        .ok(&json!({"cmd": "list", "query": "introuvable"}))
        .as_array()
        .unwrap()
        .is_empty());

    p.ok(&json!({"cmd": "lock"}));
    assert_eq!(p.state(), "locked");
    assert_eq!(
        p.error(&json!({"cmd": "reveal", "locker": locker, "id": id, "field": "password"})),
        "locked"
    );
    assert_eq!(
        p.error(&json!({"cmd": "unlock", "password": "pas le bon mot de passe"})),
        "unlock_failed"
    );
    p.ok(&json!({"cmd": "unlock", "password": MASTER}));
    assert_eq!(
        p.ok(&json!({"cmd": "reveal", "locker": locker, "id": id, "field": "username"})),
        "admin"
    );
}

#[test]
fn update_delete_generate_and_totp() {
    let p = phone();
    p.ok(&json!({"cmd": "create", "password": MASTER, "confirmation": MASTER}));
    let created = p.ok(&json!({
        "cmd": "create_login",
        "title": "Messagerie",
        "username": "alice",
        "password": "ancien",
        "url": "https://mail.example",
        "notes": "à changer",
    }));
    let (locker, id) = (
        created["locker"].as_str().unwrap().to_owned(),
        created["id"].as_str().unwrap().to_owned(),
    );
    // Update: new password, URL replaced, notes cleared.
    p.ok(&json!({
        "cmd": "update_login", "locker": locker, "id": id,
        "title": "Messagerie pro", "username": "alice", "password": "nouveau",
        "url": "https://webmail.example", "notes": "",
    }));
    let list = p.ok(&json!({"cmd": "list"}));
    assert_eq!(list[0]["title"], "Messagerie pro");
    assert_eq!(list[0]["hosts"], json!(["webmail.example"]));
    assert_eq!(
        p.ok(&json!({"cmd": "reveal", "locker": locker, "id": id, "field": "password"})),
        "nouveau"
    );
    assert_eq!(
        p.error(&json!({"cmd": "reveal", "locker": locker, "id": id, "field": "notes"})),
        "not_found"
    );

    // TOTP: RFC 6238 key, a code of 6 digits.
    assert_eq!(
        p.error(&json!({"cmd": "totp", "locker": locker, "id": id})),
        "not_found"
    );
    p.ok(&json!({"cmd": "set_totp", "locker": locker, "id": id,
                 "input": "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"}));
    let code = p.ok(&json!({"cmd": "totp", "locker": locker, "id": id}));
    let digits = code["code"].as_str().unwrap();
    assert_eq!(digits.len(), 6);
    assert!(digits.bytes().all(|b| b.is_ascii_digit()));
    assert_eq!(code["period"], 30);

    let generated = p.ok(&json!({"cmd": "generate", "length": 24, "symbols": false}));
    let generated = generated.as_str().unwrap();
    assert_eq!(generated.chars().count(), 24);
    assert!(generated.chars().all(char::is_alphanumeric));
    assert_eq!(
        p.error(&json!({"cmd": "generate", "length": 4, "symbols": true})),
        "invalid"
    );

    p.ok(&json!({"cmd": "delete", "locker": locker, "id": id}));
    assert!(p.ok(&json!({"cmd": "list"})).as_array().unwrap().is_empty());
}

#[test]
fn malformed_commands_are_refused_before_the_core() {
    let p = phone();
    for bad in [
        json!({"cmd": "shutdown"}),
        json!({"cmd": "status", "extra": 1}),
        json!({"cmd": "unlock"}),
        json!({"cmd": "reveal", "locker": "zz", "id": "00", "field": "password"}),
        json!({"cmd": "reveal", "locker": "00000000000000000000000000000000",
               "id": "00000000000000000000000000000000", "field": "ssh_private_key"}),
        json!("status"),
    ] {
        assert_eq!(p.error(&bad), "invalid", "{bad}");
    }
    // The core still runs: nothing reached it.
    assert_eq!(p.state(), "absent");
}

#[test]
fn biometrics_are_refused_without_the_method() {
    let p = phone();
    p.ok(&json!({"cmd": "create", "password": MASTER, "confirmation": MASTER}));
    assert_eq!(p.error(&json!({"cmd": "unlock_biometrics"})), "method");
    // The host has no keychain method: the core refuses the enrolment.
    assert_eq!(
        p.error(&json!({"cmd": "enrol_biometrics", "password": MASTER})),
        "method"
    );
    // Removing what is not there is not an error.
    p.ok(&json!({"cmd": "remove_biometrics"}));
}
