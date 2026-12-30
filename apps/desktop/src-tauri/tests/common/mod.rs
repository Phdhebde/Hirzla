//! A real `hirzla-core` for the end-to-end tests: started with the test executable in its allow
//! list (the real application is allowed by name, next to the core).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    dead_code,
    unreachable_pub
)]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use hirzla_core::client::router::Route;
use hirzla_core::client::{Client, ClientError};
use hirzla_core::transport::Endpoint;
use hirzla_desktop::link::LinkConfig;
use zeroize::Zeroizing;

/// `hirzla-core`, in the target directory (`cargo test --workspace` builds it; otherwise it
/// is built here).
pub fn core_exe() -> PathBuf {
    static BUILT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    BUILT
        .get_or_init(|| {
            // The test runs from `<profile>/deps/` (Cargo before 1.100) or from
            // `<profile>/build/<package>/<hash>/out/` (Cargo 1.100): the core sits in `<profile>`.
            let me = std::env::current_exe().unwrap();
            let dir = me
                .ancestors()
                .find(|d| {
                    matches!(
                        d.file_name().and_then(|n| n.to_str()),
                        Some("deps" | "build")
                    )
                })
                .and_then(std::path::Path::parent)
                .expect("test executable outside the target directory");
            let path = dir.join(format!("hirzla-core{}", std::env::consts::EXE_SUFFIX));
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

pub fn private_dir() -> tempfile::TempDir {
    let base = std::env::temp_dir();
    #[cfg(unix)]
    let base = base.canonicalize().unwrap();
    let dir = tempfile::tempdir_in(base).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    dir
}

pub fn socket(dir: &Path) -> String {
    #[cfg(unix)]
    {
        dir.join("core.sock").display().to_string()
    }
    #[cfg(windows)]
    {
        let tag = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        format!(r"\\.\pipe\hirzla-desktop-e2e-{}-{tag}", std::process::id())
    }
}

/// A running core, or another process of a test, stopped when dropped.
pub struct Core(pub Child);

impl Drop for Core {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub fn start_core(dir: &Path, sock: &str, allow_me: bool) -> Core {
    let mut cmd = Command::new(core_exe());
    cmd.args(["--socket", sock, "--log"])
        .arg(dir.join("core.log"))
        .arg("--vault")
        .arg(dir.join("coffre.hirzla"));
    if allow_me {
        cmd.arg("--allow-exe").arg(std::env::current_exe().unwrap());
    }
    let child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let core = Core(child);
    let endpoint = Endpoint::parse(sock.as_ref()).unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        match Client::connect(&endpoint, Some(&core_exe())) {
            Ok(_) => break,
            Err(ClientError::NotRunning) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => panic!("core did not start: {e}"),
        }
    }
    core
}

pub fn config(sock: &str) -> LinkConfig {
    LinkConfig {
        route: Route::unregistered(Endpoint::parse(sock.as_ref()).unwrap(), false, Vec::new()),
        core: core_exe(),
        start_core: false,
        // Hardening would make this test process non-dumpable: on Linux, the core could no
        // longer read its executable for the next connections of the other tests.
        harden: false,
    }
}

pub fn z(s: &str) -> Zeroizing<String> {
    Zeroizing::new(s.to_owned())
}
