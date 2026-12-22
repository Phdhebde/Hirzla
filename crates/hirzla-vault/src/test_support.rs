//! Test-only helpers.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]

use std::path::{Path, PathBuf};

use hirzla_crypto::password;
use rusqlite::Connection;

use crate::model::decode_header;
use crate::{CreateOptions, KdfCost, Vault, VaultError};

pub fn hex(s: &str) -> Vec<u8> {
    assert!(s.len().is_multiple_of(2), "odd hex length");
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The master password of the test vaults.
pub const PASSWORD: &str = "correct horse battery staple";

/// A temporary directory reached without symbolic links. On macOS the system temporary
/// directory is under `/var`, a link to `/private/var`, which `SQLITE_OPEN_NOFOLLOW` refuses.
pub fn tempdir() -> tempfile::TempDir {
    let base = std::env::temp_dir();
    #[cfg(unix)]
    let base = base.canonicalize().unwrap();
    tempfile::tempdir_in(base).unwrap()
}

/// The cheapest allowed derivation cost.
pub fn cost() -> KdfCost {
    KdfCost::Params {
        m_kib: password::MIN_M_KIB,
        t: password::MIN_T,
        p: 1,
    }
}

/// The creation options of a test vault, at the cheapest allowed cost.
pub fn options() -> CreateOptions {
    CreateOptions {
        device_label: "test device".into(),
        personal_locker_name: "Personnel".into(),
        kdf: cost(),
    }
}

/// Unwraps, and on failure reports the extended SQLite code behind a storage error.
pub fn diag<T>(r: Result<T, VaultError>, what: &str) -> T {
    r.unwrap_or_else(|e| {
        panic!(
            "{what}: {e:?} (extended SQLite code {:?})",
            crate::error::diagnostics::last_sqlite_code()
        )
    })
}

/// A new vault `test.hirzla` under [`PASSWORD`] in a new temporary directory.
pub fn new_vault() -> (tempfile::TempDir, PathBuf, Vault) {
    let dir = tempdir();
    let path = dir.path().join("test.hirzla");
    let v = diag(Vault::create(&path, PASSWORD, &options()), "create");
    (dir, path, v)
}

/// `(user_version, format_version of the header)` as stored, read without the vault code.
pub fn stored_versions(path: &Path) -> (i64, u16) {
    let conn = Connection::open(path).unwrap();
    let user: i64 = conn
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap();
    let body: Vec<u8> = conn
        .query_row("SELECT body FROM header", [], |r| r.get(0))
        .unwrap();
    (user, decode_header(&body).unwrap().format_version)
}
