//! `libhirzla_ios.a`: Hirzla on iOS (ADR 0090).
//!
//! An iOS application cannot start a second process. The core runs on a thread of the
//! application ([`hirzla_core::daemon::run_ios`]) and listens on an endpoint of this process
//! only (a socket pair handed to it, `hirzla_core::transport`); the [`bridge`] is its client,
//! as the Tauri commands are on Android, and the Swift interface sends it JSON commands
//! through two C functions (`include/hirzla.h`).
//!
//! The first command is `{"cmd": "start", "dir": "…"}`, with the application's private
//! directory (`Library/Application Support`); every other command is one of
//! [`bridge::Command`]. Replies are `{"ok": …}` or `{"error": {"code", "message"}}`.
//!
//! **The third exception to rule 6 of `CLAUDE.md`** (ADR 0090, decision 2): exporting a C
//! symbol and reading the caller's buffer are `unsafe` to Rust. This crate root denies
//! `unsafe_code` and allows it on the module `ffi` only, whose every block carries its own
//! `// SAFETY:` comment; `hirzla-keystore/tests/unsafe_policy.rs` checks it.

#![deny(unsafe_code)]

pub mod bridge;
pub mod error;

// SAFETY: `ffi` holds the two exported C functions of `include/hirzla.h` and nothing else;
// each `unsafe` block in it states the contract of the header it relies on (ADR 0090,
// decision 2).
#[allow(unsafe_code)]
mod ffi;

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock, PoisonError};

use hirzla_core::slots::SlotStart;
use hirzla_mobile_vaults::error::MobileError;
use hirzla_mobile_vaults::vaults::Platform;
use serde::Deserialize;
use zeroize::Zeroizing;

use crate::bridge::{error_reply, ok_reply, Bridge};
use crate::error::IosError;

/// The bridge to the vaults of this process, once started.
static APP: OnceLock<Bridge<Threads>> = OnceLock::new();
/// Held while the bridge starts: one start at a time. A failed start may be tried again.
static STARTING: Mutex<()> = Mutex::new(());

/// The start command, the only one before the bridge exists.
#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case", deny_unknown_fields)]
enum Boot {
    Start { dir: String },
}

/// Handles one JSON command of the interface and returns its JSON reply.
#[must_use]
pub fn call(input: &[u8]) -> Zeroizing<Vec<u8>> {
    if let Ok(Boot::Start { dir }) = serde_json::from_slice::<Boot>(input) {
        return start(&dir).unwrap_or_else(|e| error_reply(&e));
    }
    match APP.get() {
        Some(bridge) => bridge.handle(input),
        None => error_reply(&IosError::CoreNotRunning),
    }
}

fn start(dir: &str) -> Result<Zeroizing<Vec<u8>>, IosError> {
    let _starting = STARTING.lock().unwrap_or_else(PoisonError::into_inner);
    if APP.get().is_none() {
        let threads = Threads::new(PathBuf::from(dir))?;
        let _ = APP.set(Bridge::new(threads));
    }
    ok_reply(&())
}

/// The cores of this process (ADR 0090 § 2): one thread per core slot, as Android has one
/// process per slot (`docs/api-locale.md` § 25.13). A slot whose thread still runs ignores a
/// new start, as a started Android service does; a core that stopped (`Shutdown`, a
/// provisional core left by its client) ends its thread and frees its slot.
pub struct Threads {
    dir: PathBuf,
    running: Mutex<Vec<(u8, std::thread::JoinHandle<()>)>>,
}

impl Threads {
    fn new(dir: PathBuf) -> Result<Threads, IosError> {
        let failed = |m: &str| IosError::CoreFailed(m.to_owned());
        if !dir.is_absolute() {
            return Err(failed("répertoire de l'application invalide."));
        }
        std::fs::create_dir_all(&dir)
            .map_err(|_| failed("répertoire de l'application illisible."))?;
        Ok(Threads {
            dir,
            running: Mutex::new(Vec::new()),
        })
    }
}

impl Platform for Threads {
    fn files_dir(&self) -> Result<PathBuf, MobileError> {
        Ok(self.dir.clone())
    }

    fn start_core(&self, slot: u8, start: &SlotStart) -> Result<(), MobileError> {
        let mut running = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        running.retain(|(_, thread)| !thread.is_finished());
        if running.iter().any(|(s, _)| *s == slot) {
            return Ok(());
        }
        let thread = spawn_core(self.dir.clone(), slot, *start)?;
        running.push((slot, thread));
        Ok(())
    }
}

#[cfg(target_os = "ios")]
fn spawn_core(
    dir: PathBuf,
    slot: u8,
    start: SlotStart,
) -> Result<std::thread::JoinHandle<()>, MobileError> {
    std::thread::Builder::new()
        .name(format!("hirzla-core-{slot}"))
        .spawn(move || {
            // A core that cannot start leaves its slot free; the bridge reports the core
            // as not answering after its wait.
            let _ = hirzla_core::daemon::run_ios(&dir, slot, &start);
        })
        .map_err(|_| MobileError::Native)
}

/// Elsewhere a core runs in its own process: the tests use a platform of their own.
#[cfg(not(target_os = "ios"))]
fn spawn_core(
    _dir: PathBuf,
    _slot: u8,
    _start: SlotStart,
) -> Result<std::thread::JoinHandle<()>, MobileError> {
    Err(MobileError::Native)
}

#[cfg(all(test, unix))]
mod tests;
