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

use std::sync::{Mutex, OnceLock, PoisonError};

use serde::Deserialize;
use zeroize::Zeroizing;

use crate::bridge::{error_reply, ok_reply, Bridge};
use crate::error::IosError;

/// The bridge to the core of this process, once started.
static APP: OnceLock<Bridge> = OnceLock::new();
/// Held while the core starts: one start at a time. A failed start may be tried again.
static STARTING: Mutex<()> = Mutex::new(());

/// The start command, the only one before the core runs.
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
        let bridge = start_core(std::path::Path::new(dir))?;
        let _ = APP.set(bridge);
    }
    ok_reply(&())
}

/// Starts the core on its own thread and waits until it listens.
#[cfg(target_os = "ios")]
fn start_core(dir: &std::path::Path) -> Result<Bridge, IosError> {
    use hirzla_core::slots::{SlotLayout, SlotStart};

    let failed = |m: &str| IosError::CoreFailed(m.to_owned());
    if !dir.is_absolute() {
        return Err(failed("répertoire de l'application invalide."));
    }
    std::fs::create_dir_all(dir).map_err(|_| failed("répertoire de l'application illisible."))?;
    let layout =
        SlotLayout::resolve(dir).map_err(|_| failed("répertoire de l'application illisible."))?;
    let endpoint = layout
        .endpoint(0, &SlotStart::First)
        .map_err(|_| failed("point de connexion invalide."))?;
    let (tx, rx) = std::sync::mpsc::channel();
    let dir = dir.to_owned();
    std::thread::Builder::new()
        .name("hirzla-core".to_owned())
        .spawn(move || {
            if let Err(message) = hirzla_core::daemon::run_ios(&dir) {
                let _ = tx.send(message);
            }
        })
        .map_err(|_| failed("fil du noyau impossible à créer."))?;
    let bridge = Bridge::new(endpoint);
    match bridge.wait_for_core() {
        Ok(()) => Ok(bridge),
        Err(e) => Err(rx.try_recv().map(IosError::CoreFailed).unwrap_or(e)),
    }
}

/// Elsewhere the core runs in its own process: the tests drive [`Bridge`] directly.
#[cfg(not(target_os = "ios"))]
fn start_core(_dir: &std::path::Path) -> Result<Bridge, IosError> {
    Err(IosError::Invalid(
        "Démarrage du noyau intégré : iOS seulement.",
    ))
}

#[cfg(all(test, unix))]
mod tests;
