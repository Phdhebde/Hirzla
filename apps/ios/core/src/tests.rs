//! The bridge end to end on the host: a real `hirzla-core` process, started with this test
//! executable as its only allowed client, in a private temporary directory; the bridge talks to
//! it exactly as it talks to the core thread on iOS. The in-process transport and the keychain
//! method run in the simulator (`apps/ios/HirzlaTests`).
//!
//! Unix only. These tests live in the crate, not under `tests/`: the package has one crate
//! root, the one that denies `unsafe_code` (`hirzla-keystore/tests/unsafe_policy.rs`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;

use hirzla_core::registry;
use hirzla_core::slots::{SlotLayout, SlotStart};
use hirzla_mobile_vaults::error::MobileError;
use hirzla_mobile_vaults::vaults::Platform;
use serde_json::{json, Value};

use crate::bridge::Bridge;

const MASTER: &str = "Mot-de-passe-du-coffre-iphone-71b2";
const SECOND: &str = "Mot-de-passe-du-coffre-pro-0c44";

fn core_exe() -> PathBuf {
    static BUILT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    BUILT
        .get_or_init(|| {
            let me = std::env::current_exe().unwrap();
            let dir = me
                .ancestors()
                // `deps` in the classic layout, `build/<crate>/<hash>/out` with a separate build
                // directory (the CI): either way, the profile directory is its parent.
                .find(|d| {
                    matches!(
                        d.file_name().and_then(|n| n.to_str()),
                        Some("deps" | "build")
                    )
                })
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

/// The iPhone on the host: where iOS runs a core on a thread per slot, this platform runs
/// `hirzla-core` in a process per slot, with the arguments that give the same core, in a
/// private temporary directory laid out as the application's.
struct Processes {
    dir: tempfile::TempDir,
    cores: Mutex<BTreeMap<u8, Child>>,
}

impl Processes {
    fn new() -> Processes {
        // A short base: a socket path must fit in 104 bytes on macOS.
        let base = std::fs::canonicalize("/tmp").unwrap();
        let dir = tempfile::tempdir_in(base).unwrap();
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(dir.path().join("files"))
            .unwrap();
        Processes {
            dir,
            cores: Mutex::new(BTreeMap::new()),
        }
    }
}

impl Drop for Processes {
    fn drop(&mut self) {
        // A test that panicked while holding the lock must still stop its cores, not abort.
        let mut cores = self
            .cores
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for core in cores.values_mut() {
            let _ = core.kill();
            let _ = core.wait();
        }
    }
}

impl Platform for Processes {
    fn files_dir(&self) -> Result<PathBuf, MobileError> {
        Ok(self.dir.path().join("files"))
    }

    fn start_core(&self, slot: u8, start: &SlotStart) -> Result<(), MobileError> {
        let mut cores = self.cores.lock().unwrap();
        if let Some(core) = cores.get_mut(&slot) {
            if matches!(core.try_wait(), Ok(None)) {
                return Ok(());
            }
        }
        let layout = SlotLayout::resolve(&self.dir.path().join("files")).unwrap();
        let _ = std::fs::DirBuilder::new()
            .mode(0o700)
            .create(layout.core_dir());
        let mut cmd = Command::new(core_exe());
        cmd.arg("--socket")
            .arg(layout.endpoint(slot, start).unwrap().display())
            .arg("--vault")
            .arg(layout.vault(slot).unwrap())
            .arg("--log")
            .arg(layout.log(slot).unwrap())
            .arg("--allow-exe")
            .arg(std::env::current_exe().unwrap());
        match start {
            SlotStart::First => {}
            SlotStart::Vault(id) => {
                cmd.args(["--vault-id", &registry::id_hex(id)]);
            }
            SlotStart::New => {
                cmd.arg("--provisional");
            }
        }
        let core = cmd
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| MobileError::Native)?;
        cores.insert(slot, core);
        Ok(())
    }
}

struct Phone {
    bridge: Bridge<Processes>,
}

fn phone() -> Phone {
    Phone {
        bridge: Bridge::new(Processes::new()),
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
        "password_too_short"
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
    let found = p.ok(&json!({"cmd": "search", "query": "administration CONSOLE"}));
    assert_eq!(found["suggested"], false);
    assert_eq!(found["entries"][0]["title"], "Console d'administration");
    let found = p.ok(&json!({"cmd": "search", "query": "cnosole"}));
    assert_eq!(found["suggested"], true);
    assert_eq!(found["entries"].as_array().unwrap().len(), 1);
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

#[test]
fn one_more_vault_is_registered_locked_and_selected_by_identifier() {
    let p = phone();
    p.ok(&json!({"cmd": "create", "password": MASTER, "confirmation": MASTER}));
    p.ok(
        &json!({"cmd": "create_login", "title": "Perso", "username": null,
                 "password": "a", "url": null, "notes": null}),
    );
    let status = p.ok(&json!({"cmd": "status"}));
    assert_eq!(status["vaults"], 1);
    assert_eq!(status["alias"], "principal");

    p.ok(
        &json!({"cmd": "create", "password": SECOND, "confirmation": SECOND,
                 "alias": "Travail"}),
    );
    let vaults = p.ok(&json!({"cmd": "list_vaults"}));
    let vaults = vaults.as_array().unwrap();
    assert_eq!(vaults.len(), 2);
    let work = vaults.iter().find(|v| v["alias"] == "Travail").unwrap();
    let first = vaults.iter().find(|v| v["alias"] == "principal").unwrap();
    // The new vault is the active one, locked; the first one stayed open.
    assert_eq!(
        (work["state"].as_str(), work["active"].as_bool()),
        (Some("locked"), Some(true))
    );
    assert_eq!(first["state"], "unlocked");
    assert_eq!(p.state(), "locked");
    assert_eq!(
        p.error(&json!({"cmd": "unlock", "password": MASTER})),
        "unlock_failed"
    );
    p.ok(&json!({"cmd": "unlock", "password": SECOND}));
    // Each vault its own secrets.
    assert!(p.ok(&json!({"cmd": "list"})).as_array().unwrap().is_empty());
    assert_eq!(p.ok(&json!({"cmd": "status"}))["alias"], "Travail");
    // Back to the first vault, by its identifier: still open, with its secret.
    p.ok(&json!({"cmd": "select_vault", "vault": first["id"]}));
    assert_eq!(p.ok(&json!({"cmd": "list"}))[0]["title"], "Perso");

    p.ok(&json!({"cmd": "lock_all"}));
    for v in p.ok(&json!({"cmd": "list_vaults"})).as_array().unwrap() {
        assert_eq!(v["state"], "locked", "{v}");
    }
    assert_eq!(
        p.error(&json!({"cmd": "select_vault", "vault": "00000000000000000000000000000000"})),
        "unknown_vault"
    );
    assert_eq!(
        p.error(&json!({"cmd": "select_vault", "vault": "pas-hexa"})),
        "invalid"
    );
}

#[test]
fn server_commands_without_a_server() {
    let p = phone();
    p.ok(&json!({"cmd": "create", "password": MASTER, "confirmation": MASTER}));
    assert_eq!(p.ok(&json!({"cmd": "status"}))["joined"], false);
    assert_eq!(p.ok(&json!({"cmd": "device_code"})), Value::Null);
    assert_eq!(p.error(&json!({"cmd": "server_sync"})), "not_joined");
    // A malformed invitation link is refused before anything is created.
    let code = p.error(&json!({"cmd": "enrol_start", "link": "pas un lien"}));
    assert_ne!(code, "invalid_command");
    assert_eq!(
        p.ok(&json!({"cmd": "list_vaults"}))
            .as_array()
            .unwrap()
            .len(),
        1
    );
    p.ok(&json!({"cmd": "enrol_cancel"}));
}

/// `erase_vault` (ADR 0091, § 26): a wrong master password erases nothing; the right one
/// erases the active vault, and the other vault becomes the active one.
#[test]
fn erase_vault_asks_the_master_password_again() {
    let p = phone();
    p.ok(&json!({"cmd": "create", "password": MASTER, "confirmation": MASTER}));
    p.ok(
        &json!({"cmd": "create_login", "title": "Perso", "username": null,
                 "password": "a", "url": null, "notes": null}),
    );
    p.ok(
        &json!({"cmd": "create", "password": SECOND, "confirmation": SECOND,
                 "alias": "Travail"}),
    );
    assert_eq!(p.ok(&json!({"cmd": "status"}))["alias"], "Travail");

    // Wrong password: refused, the vault stays, locked.
    assert_eq!(
        p.error(&json!({"cmd": "erase_vault", "password": MASTER})),
        "unlock_failed"
    );
    assert_eq!(
        p.ok(&json!({"cmd": "list_vaults"}))
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(p.state(), "locked");
    // No biometrics enrolled: refused.
    assert_ne!(p.error(&json!({"cmd": "erase_vault"})), "invalid_command");
    assert_eq!(
        p.ok(&json!({"cmd": "list_vaults"}))
            .as_array()
            .unwrap()
            .len(),
        2
    );

    p.ok(&json!({"cmd": "erase_vault", "password": SECOND}));
    let vaults = p.ok(&json!({"cmd": "list_vaults"}));
    let vaults = vaults.as_array().unwrap();
    assert_eq!(vaults.len(), 1);
    assert_eq!(vaults[0]["alias"], "principal");
    assert_eq!(vaults[0]["active"], true);
    assert_eq!(p.ok(&json!({"cmd": "status"}))["alias"], "principal");
    assert_eq!(p.ok(&json!({"cmd": "list"}))[0]["title"], "Perso");
}

/// The « Organisation » commands (ADR 0086): nothing to show in Self mode, strict arguments.
#[test]
fn organisation_commands_without_a_server() {
    let p = phone();
    p.ok(&json!({"cmd": "create", "password": MASTER, "confirmation": MASTER}));
    assert_eq!(p.ok(&json!({"cmd": "org_overview"})), Value::Null);
    let member = "01".repeat(16);
    for command in [
        json!({"cmd": "org_create"}),
        json!({"cmd": "org_management"}),
        json!({"cmd": "org_set_kind", "member": member, "kind": "internal", "not_after_ms": null}),
        json!({"cmd": "org_propose", "kinds": [{"kind": "internal", "values": {"export": ["1"]}}]}),
    ] {
        assert_eq!(p.error(&command), "org_no_server", "{command}");
    }
    assert_eq!(
        p.error(&json!({"cmd": "org_confirm", "fingerprint": "ABCDE"})),
        "org_fingerprint_mismatch"
    );
    for command in [
        json!({"cmd": "org_remove_expired", "member": "pas-hexa"}),
        json!({"cmd": "org_set_kind", "member": "pas-hexa", "kind": "internal"}),
        json!({"cmd": "org_proceed", "request": member, "step": "force"}),
        json!({"cmd": "org_overview", "vault": member}),
    ] {
        assert_eq!(p.error(&command), "invalid", "{command}");
    }
}
