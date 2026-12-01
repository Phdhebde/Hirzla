//! macOS: `ptrace(PT_DENY_ATTACH)`, `RLIMIT_CORE`, `proc_pidpath`. No `mlockall` for
//! unprivileged processes (the system swap is encrypted). The peer of the local channel is
//! read as on iOS (`apple.rs`).

use std::ffi::OsString;
use std::io;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

use super::unix::disable_core_dumps;
use super::{HardeningReport, HardeningStatus};

pub(super) fn os_harden_process(_lock: bool) -> HardeningReport {
    // No process-wide memory locking here: `_lock` changes nothing.
    // SAFETY: PT_DENY_ATTACH takes no address nor data (null and zero) and only flags the
    // current process.
    #[allow(unsafe_code)]
    let deny_attach =
        unsafe { libc::ptrace(libc::PT_DENY_ATTACH, 0, std::ptr::null_mut(), 0) } == 0;
    HardeningReport {
        memory_locked: HardeningStatus::Unsupported,
        dumps_disabled: if disable_core_dumps() {
            HardeningStatus::Applied
        } else {
            HardeningStatus::Failed
        },
        tracing_blocked: if deny_attach {
            HardeningStatus::Applied
        } else {
            HardeningStatus::Failed
        },
    }
}

/// Executable of a running process (`proc_pidpath`).
///
/// # Errors
/// The process is gone or not readable.
pub fn process_executable(pid: u32) -> io::Result<PathBuf> {
    let pid =
        libc::c_int::try_from(pid).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
    let mut buf = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    let size =
        u32::try_from(buf.len()).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
    // SAFETY: `buf` is writable for `size` bytes for the duration of the call; proc_pidpath
    // writes at most that many and returns the length written.
    #[allow(unsafe_code)]
    let n = unsafe { libc::proc_pidpath(pid, buf.as_mut_ptr().cast(), size) };
    let n = usize::try_from(n).map_err(|_| io::Error::last_os_error())?;
    if n == 0 || n > buf.len() {
        return Err(io::Error::last_os_error());
    }
    buf.truncate(n);
    Ok(PathBuf::from(OsString::from_vec(buf)))
}

/// No `RLIMIT_MEMLOCK` to report on this system (the memory of the core is not locked,
/// `docs/api-locale.md` § 9).
#[must_use]
pub fn memory_lock_limit() -> Option<u64> {
    None
}
