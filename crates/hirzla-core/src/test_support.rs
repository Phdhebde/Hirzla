//! Helpers shared by the in-process tests of the core: a log sink, a temporary directory, a
//! configuration and a core with a new, open vault.
#![allow(clippy::unwrap_used)]

use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex};

use hirzla_crypto::password::{MIN_M_KIB, MIN_T};
use hirzla_keystore::platform::{HardeningReport, HardeningStatus};
use zeroize::Zeroizing;

use crate::events::Log;
use crate::proto::{KdfParams, Request};
use crate::service::{Config, Core};

/// The master password of every test vault.
pub(crate) const PASSWORD: &str = "maître-mot-de-passe-de-test";

/// A log destination that keeps what is written, to check what the log never contains.
#[derive(Clone, Default)]
pub(crate) struct Sink(Arc<Mutex<Vec<u8>>>);

impl Write for Sink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Sink {
    /// Everything written so far.
    pub(crate) fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

pub(crate) fn z(s: &str) -> Zeroizing<String> {
    Zeroizing::new(s.to_owned())
}

/// A temporary directory reached without symbolic links (`/var` is a link on macOS, which
/// `SQLITE_OPEN_NOFOLLOW` refuses).
pub(crate) fn tempdir() -> tempfile::TempDir {
    let base = std::env::temp_dir();
    #[cfg(unix)]
    let base = base.canonicalize().unwrap();
    tempfile::tempdir_in(base).unwrap()
}

/// The hardening report of a test core: nothing locked in memory, the rest applied.
pub(crate) fn hardening() -> HardeningReport {
    HardeningReport {
        memory_locked: HardeningStatus::Unsupported,
        dumps_disabled: HardeningStatus::Applied,
        tracing_blocked: HardeningStatus::Applied,
    }
}

/// The configuration of a test core: `coffre.hirzla` in `dir`, no automatic lock.
pub(crate) fn config(dir: &Path) -> Config {
    Config {
        vault_path: dir.join("coffre.hirzla"),
        auto_lock: None,
        hardening: hardening(),
    }
}

/// The cheapest allowed derivation cost.
pub(crate) fn floor() -> KdfParams {
    KdfParams {
        m_kib: MIN_M_KIB,
        t: MIN_T,
        p: 1,
    }
}

/// A core on [`config`] with its log in a [`Sink`], no vault yet.
pub(crate) fn new_core(dir: &Path) -> (Core, Sink) {
    let sink = Sink::default();
    let log = Arc::new(Log::new(Box::new(sink.clone())));
    (Core::new(config(dir), log), sink)
}

/// Creates the vault of `c` with [`PASSWORD`] at the cheapest allowed cost.
pub(crate) fn init(c: &mut Core) {
    c.handle(Request::Init {
        password: z(PASSWORD),
        kdf: Some(floor()),
    })
    .unwrap();
}

/// A core with a new, open vault at the cheapest allowed cost.
pub(crate) fn open_core(dir: &Path) -> (Core, Sink) {
    let (mut c, sink) = new_core(dir);
    init(&mut c);
    (c, sink)
}
