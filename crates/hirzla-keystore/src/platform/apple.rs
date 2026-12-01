//! macOS and iOS: the peer of a Unix domain socket (`getpeereid`, `LOCAL_PEERPID`).

use std::io;
use std::os::fd::{AsRawFd, BorrowedFd};

use super::unix::PeerCredentials;

/// Credentials of the peer of a connected Unix domain socket (`getpeereid`, `LOCAL_PEERPID`).
///
/// # Errors
/// The `getpeereid` error.
pub fn peer_credentials(socket: BorrowedFd<'_>) -> io::Result<PeerCredentials> {
    let mut uid: libc::uid_t = 0;
    let mut gid: libc::gid_t = 0;
    // SAFETY: `socket` is open for the duration of the call; `uid` and `gid` are writable.
    #[allow(unsafe_code)]
    let rc = unsafe { libc::getpeereid(socket.as_raw_fd(), &mut uid, &mut gid) };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }
    let mut pid: libc::pid_t = 0;
    let mut len = libc::socklen_t::try_from(std::mem::size_of::<libc::pid_t>())
        .map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
    // SAFETY: as above; `pid` is writable and `len` holds its size.
    #[allow(unsafe_code)]
    let rc = unsafe {
        libc::getsockopt(
            socket.as_raw_fd(),
            libc::SOL_LOCAL,
            libc::LOCAL_PEERPID,
            (&mut pid as *mut libc::pid_t).cast(),
            &mut len,
        )
    };
    let pid = if rc == 0 {
        u32::try_from(pid).ok().filter(|p| *p != 0)
    } else {
        None
    };
    Ok(PeerCredentials { uid, pid })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use std::os::fd::{AsFd, AsRawFd};
    use std::os::unix::net::UnixStream;

    #[test]
    fn local_peerpid_reports_this_process() {
        let (a, _b) = UnixStream::pair().unwrap();
        let mut pid: libc::pid_t = -1;
        let mut len = std::mem::size_of::<libc::pid_t>() as libc::socklen_t;
        // SAFETY: `a` is open; `pid` is writable and `len` holds its size.
        #[allow(unsafe_code)]
        let rc = unsafe {
            libc::getsockopt(
                a.as_raw_fd(),
                libc::SOL_LOCAL,
                libc::LOCAL_PEERPID,
                (&mut pid as *mut libc::pid_t).cast(),
                &mut len,
            )
        };
        let err = std::io::Error::last_os_error();
        assert_eq!(
            (rc, pid, len),
            (0, std::process::id() as libc::pid_t, 4),
            "getsockopt(LOCAL_PEERPID): {err}"
        );
        let creds = super::peer_credentials(a.as_fd()).unwrap();
        assert_eq!(creds.pid, Some(std::process::id()));
    }
}
