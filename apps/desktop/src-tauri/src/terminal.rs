//! Opens an SSH connection with the system's OpenSSH client, in a terminal (HIR-124, ADR 0109
//! § 1 and § 6).
//!
//! The interface names a connection and a client, never a command: the arguments come from
//! `hirzla_core::connections::command`, built from the vault. Nothing secret is handed over,
//! neither the password nor the key: the client asks for what it needs, signs with a key of the
//! vault through [`crate::ssh_agent`], or uses the user's own key file. The network connection is the client's doing, at the user's request (rule 7).

use std::path::{Path, PathBuf};
use std::process::Command;

use hirzla_core::connections::command::Tool;
use hirzla_core::proto::{ErrorCode, ErrorReply};
use serde::Deserialize;
use tauri::Manager;

use crate::commands::{AppState, SecretRef, State};
use crate::error::DesktopError;
use crate::ssh_agent::client_config;
use crate::ssh_agent::open::{KeyUse, Launch};

const NO_CLIENT: DesktopError = DesktopError::Invalid("invalid.ssh_client_missing");
const NO_TERMINAL: DesktopError = DesktopError::Invalid("invalid.terminal_unavailable");

/// The client to open a connection with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Client {
    /// A shell on the machine.
    Ssh,
    /// Its files.
    Sftp,
}

impl Client {
    fn tool(self) -> Tool {
        match self {
            Client::Ssh => Tool::Ssh,
            Client::Sftp => Tool::Sftp,
        }
    }
}

/// Whether an argument means the same with and without a shell. The core already refuses
/// anything else; checked again here because a terminal may put a shell in between.
fn plain(argument: &str) -> bool {
    !argument.is_empty()
        && argument
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-:@,[]".contains(c))
}

/// The system's OpenSSH client, by its absolute path: never one found through `PATH`.
fn client_path(tool: Tool) -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        system32()
            .join("OpenSSH")
            .join(format!("{}.exe", tool.name()))
    }
    #[cfg(not(target_os = "windows"))]
    {
        Path::new("/usr/bin").join(tool.name())
    }
}

#[cfg(target_os = "windows")]
fn system32() -> PathBuf {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    Path::new(&root).join("System32")
}

/// Starts `client` with `arguments` in a new terminal window, after `-F config` if there is one.
fn launch(
    client: &Path,
    config: Option<&Path>,
    arguments: &[String],
    scripts: &Path,
) -> Result<(), DesktopError> {
    let refused = || DesktopError::Refused(ErrorReply::new(ErrorCode::NotFound));
    if !arguments.iter().all(|a| plain(a)) {
        return Err(refused());
    }
    let config = config
        .map(|c| client_config::plain(c).ok_or_else(refused))
        .transpose()?;
    if !client.is_file() {
        return Err(NO_CLIENT);
    }
    let config = config.map(|c| ["-F".to_owned(), c]);
    let arguments: Vec<String> = config
        .into_iter()
        .flatten()
        .chain(arguments.iter().cloned())
        .collect();
    start(client, &arguments, scripts)
}

/// macOS: Terminal takes no arguments, only a file to run.
#[cfg(target_os = "macos")]
fn start(client: &Path, arguments: &[String], scripts: &Path) -> Result<(), DesktopError> {
    let script = write_script(scripts, &script_text(client, arguments)).map_err(|_| NO_TERMINAL)?;
    let opened = Command::new("/usr/bin/open")
        .arg(&script)
        .status()
        .is_ok_and(|s| s.success());
    if opened {
        Ok(())
    } else {
        let _ = std::fs::remove_file(&script);
        Err(NO_TERMINAL)
    }
}

/// The file handed to Terminal: it removes itself, then becomes the client.
#[cfg(target_os = "macos")]
fn script_text(client: &Path, arguments: &[String]) -> String {
    // Quoted for the brackets of an IPv6 address; `plain` leaves no quote inside.
    let quoted: String = arguments.iter().map(|a| format!(" '{a}'")).collect();
    format!(
        "#!/bin/sh\nrm -f -- \"$0\"\nexec {}{quoted}\n",
        client.display()
    )
}

/// Writes a script only the user can read, in a folder only the user can enter.
#[cfg(target_os = "macos")]
fn write_script(folder: &Path, text: &str) -> std::io::Result<PathBuf> {
    use std::io::Write;
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::{Duration, SystemTime};

    static NEXT: AtomicU32 = AtomicU32::new(0);

    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700))?;
    // A script removes itself when it runs; one that never ran is removed here.
    for old in std::fs::read_dir(folder)?.flatten() {
        let stale = old
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|t| t < SystemTime::now() - Duration::from_secs(60));
        if stale {
            let _ = std::fs::remove_file(old.path());
        }
    }
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = folder.join(format!("hirzla-{stamp}-{n}.command"));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o700)
        .open(&path)?;
    file.write_all(text.as_bytes())?;
    Ok(path)
}

/// Windows: a console of its own. `cmd` keeps it open when the client fails, so that its
/// message can be read; `plain` leaves nothing for it to interpret.
#[cfg(target_os = "windows")]
fn start(client: &Path, arguments: &[String], _scripts: &Path) -> Result<(), DesktopError> {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
    Command::new(system32().join("cmd.exe"))
        .args(["/d", "/c"])
        .arg(client)
        .args(arguments)
        .args(["||", "pause"])
        .creation_flags(CREATE_NEW_CONSOLE)
        .spawn()
        .map(drop)
        .map_err(|_| NO_TERMINAL)
}

/// Terminals of the usual desktops and the option before the program to run, the user's own
/// choice first.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const TERMINALS: &[(&str, &[&str])] = &[
    ("xdg-terminal-exec", &[]),
    ("x-terminal-emulator", &["-e"]),
    ("gnome-terminal", &["--"]),
    ("kgx", &["--"]),
    ("konsole", &["-e"]),
    ("xfce4-terminal", &["-x"]),
    ("xterm", &["-e"]),
];

/// Keeps the window open when the client fails, so that its message can be read. A fixed
/// text: the client and its arguments are passed beside it, never written into it.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const HOLD: &str = "\"$@\" || read -r _";

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn start(client: &Path, arguments: &[String], _scripts: &Path) -> Result<(), DesktopError> {
    use std::process::Stdio;
    for (name, before) in TERMINALS {
        let terminal = Path::new("/usr/bin").join(name);
        if !terminal.is_file() {
            continue;
        }
        let started = Command::new(terminal)
            .args(*before)
            .args(["/bin/sh", "-c", HOLD, "sh"])
            .arg(client)
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        if let Ok(mut child) = started {
            // Some terminals live as long as their window: waited for elsewhere.
            std::thread::spawn(move || child.wait());
            return Ok(());
        }
    }
    Err(NO_TERMINAL)
}

impl AppState {
    /// Opens a connection with the system's client, and says how it will sign in. `scripts` is a
    /// private folder of the application, used on macOS only.
    ///
    /// # Errors
    /// [`DesktopError`]; `not_found` when the connection has no such command (RDP, broken
    /// chain, value to quote) or is in the trash.
    pub fn open_connection(
        &self,
        target: &SecretRef,
        client: Client,
        scripts: &Path,
    ) -> Result<KeyUse, DesktopError> {
        let Launch {
            arguments,
            prepared,
            key,
        } = self.prepare_connection(target, client.tool())?;
        let config = prepared.as_ref().map(|p| p.config.as_path());
        let started = launch(&client_path(client.tool()), config, &arguments, scripts);
        if let Some(prepared) = &prepared {
            match started {
                Ok(()) => self.agent.started(prepared),
                Err(_) => self.agent.give_up(prepared),
            }
        }
        started.map(|()| key)
    }
}

/// See [`AppState::open_connection`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn open_connection(
    app: tauri::AppHandle,
    state: State<'_>,
    target: SecretRef,
    client: Client,
) -> Result<KeyUse, DesktopError> {
    let scripts = app
        .path()
        .app_cache_dir()
        .map_err(|_| NO_TERMINAL)?
        .join("terminal");
    state.open_connection(&target, client, &scripts)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn an_argument_a_shell_could_read_otherwise_is_refused() {
        for ok in ["-p", "2200", "marie@10.0.0.7", "a@[2001:db8::1]:22,b"] {
            assert!(plain(ok), "{ok}");
        }
        for bad in [
            "", "a b", "a;b", "$(x)", "`x`", "a'b", "a\"b", "a|b", "a&b", "%X%", "a\nb",
        ] {
            assert!(!plain(bad), "{bad:?}");
            // Refused before the client is even looked for.
            let refused = launch(
                Path::new("/missing"),
                None,
                &[bad.to_owned()],
                Path::new("/missing"),
            );
            assert_eq!(refused.unwrap_err().code(), "not_found", "{bad:?}");
        }
    }

    #[test]
    fn a_missing_client_is_said() {
        assert_eq!(
            launch(
                Path::new("/missing/ssh"),
                None,
                &["h".to_owned()],
                Path::new("/missing")
            ),
            Err(NO_CLIENT)
        );
    }

    #[test]
    fn a_configuration_a_shell_could_read_otherwise_is_refused() {
        let refused = launch(
            Path::new("/missing"),
            Some(Path::new("/tmp/a b.conf")),
            &["h".to_owned()],
            Path::new("/missing"),
        );
        assert_eq!(refused.unwrap_err().code(), "not_found");
    }

    #[test]
    fn only_the_two_clients_are_accepted() {
        assert!(serde_json::from_str::<Client>(r#""ssh""#).is_ok());
        assert!(serde_json::from_str::<Client>(r#""sftp""#).is_ok());
        assert!(serde_json::from_str::<Client>(r#""scp""#).is_err());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_script_is_private_removes_itself_and_passes_the_arguments() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("with space");
        let arguments = ["-J", "m@[2001:db8::1]:2222", "admin@web-01"].map(str::to_owned);
        // `echo` stands for the client: it prints the arguments it was given.
        let path = write_script(&folder, &script_text(Path::new("/bin/echo"), &arguments)).unwrap();
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&folder), 0o700);
        assert_eq!(mode(&path), 0o700);
        let out = Command::new(&path).output().unwrap();
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            "-J m@[2001:db8::1]:2222 admin@web-01\n"
        );
        assert!(!path.exists());
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    #[test]
    fn the_holding_shell_passes_the_arguments_untouched() {
        let out = Command::new("/bin/sh")
            .args([
                "-c",
                HOLD,
                "sh",
                "/bin/echo",
                "-J",
                "m@[2001:db8::1]:2222",
                "h",
            ])
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            "-J m@[2001:db8::1]:2222 h\n"
        );
    }
}
