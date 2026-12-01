//! iOS (ADR 0090 § 2): the core runs in the application's process, on a thread of its own.
//!
//! - No `mlockall` for an application, and no swap file on iOS: memory pages of a suspended
//!   application are compressed in memory, never written to disk.
//! - Core dumps: `RLIMIT_CORE` set to zero, as on the other Unix systems.
//! - Tracing: the system refuses any debugger to an application signed for distribution (no
//!   `get-task-allow`); `PT_DENY_ATTACH` would add nothing and is not a public API on iOS.
//! - The executable of a peer cannot be read (`proc_pidpath` is private on iOS): the core
//!   admits the processes of the application's sandbox, the only ones that can reach a socket
//!   in its container (`ClientPolicy::SameApp`).

use std::io;
use std::path::PathBuf;

use super::unix::disable_core_dumps;
use super::{HardeningReport, HardeningStatus};

pub(super) fn os_harden_process(_lock: bool) -> HardeningReport {
    HardeningReport {
        memory_locked: HardeningStatus::Unsupported,
        dumps_disabled: if disable_core_dumps() {
            HardeningStatus::Applied
        } else {
            HardeningStatus::Failed
        },
        tracing_blocked: HardeningStatus::Unsupported,
    }
}

/// The executable of another process cannot be read on iOS.
///
/// # Errors
/// Always [`io::ErrorKind::Unsupported`].
pub fn process_executable(_pid: u32) -> io::Result<PathBuf> {
    Err(io::Error::from(io::ErrorKind::Unsupported))
}

/// No `RLIMIT_MEMLOCK` to report on this system.
#[must_use]
pub fn memory_lock_limit() -> Option<u64> {
    None
}
