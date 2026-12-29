//! What « Ouvrir » hands to `ssh` so that it finds the agent (ADR 0109 § 6): a configuration file,
//! passed with `-F`, and the public keys it names. `-o` would do for a direct connection, but `ssh`
//! does not pass it on to the second `ssh` it starts for a jump host. Nothing here is secret.

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// How long a configuration file is needed: `ssh` reads it when it starts.
pub const CONFIG_LIFETIME: Duration = Duration::from_secs(60);
/// Longest life of the other files of an application that stopped without cleaning.
const STALE: Duration = Duration::from_secs(24 * 3600);

/// One machine of the chain, by the name `ssh` was given, and where its key is.
pub struct Machine<'a> {
    /// Host, already free of anything a shell or `ssh` could read otherwise.
    pub host: &'a str,
    /// Socket of the agent.
    pub agent: &'a Path,
    /// Public key file.
    pub key: &'a Path,
}

/// Whether `path` means the same in this file, in a shell and in the command `ssh` writes for a
/// jump host, which quotes nothing.
#[must_use]
pub fn is_plain(path: &Path) -> bool {
    path.is_absolute()
        && path.to_str().is_some_and(|p| {
            p.chars()
                .all(|c| c.is_ascii_alphanumeric() || "/._-+".contains(c))
        })
}

/// The configuration: one block for each machine, then what `ssh` would have read without `-F`.
/// The first value `ssh` reads wins.
#[must_use]
pub fn text(machines: &[Machine<'_>]) -> String {
    let mut out = String::from("# Hirzla\n");
    for m in machines {
        out.push_str(&format!(
            "Host {}\n  IdentityAgent {}\n  IdentitiesOnly yes\n  IdentityFile {}\n  ForwardAgent no\n",
            m.host,
            m.agent.display(),
            m.key.display(),
        ));
    }
    out.push_str("Host *\n  Include ~/.ssh/config\n  Include /etc/ssh/ssh_config\n");
    out
}

/// Writes a new file only the user can read.
///
/// # Errors
/// The system error; a file already there is one.
pub fn write_private(path: &Path, text: &str) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)?.write_all(text.as_bytes())
}

/// Removes what an application that was killed left in `folder`. Files in use are younger, or
/// belong to a socket that is.
pub fn remove_stale(folder: &Path) {
    let Ok(files) = std::fs::read_dir(folder) else {
        return;
    };
    for file in files.flatten() {
        let path = file.path();
        let ours = file
            .file_name()
            .to_str()
            .is_some_and(|n| n.starts_with("agent-"));
        let after = match path.extension().and_then(|e| e.to_str()) {
            Some("conf") => CONFIG_LIFETIME,
            Some("pub" | "sock") => STALE,
            _ => continue,
        };
        let old = file
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|t| t < SystemTime::now() - after);
        if ours && old && !socket_answers(&path) {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// Whether the socket named like `file` still has a listener.
fn socket_answers(file: &Path) -> bool {
    #[cfg(unix)]
    {
        file.extension().is_some_and(|e| e != "conf")
            && std::os::unix::net::UnixStream::connect(file.with_extension("sock")).is_ok()
    }
    #[cfg(not(unix))]
    {
        let _ = file;
        false
    }
}

/// Removes `path` once `ssh` has read it.
pub fn remove_later(path: PathBuf) {
    std::thread::spawn(move || {
        std::thread::sleep(CONFIG_LIFETIME);
        let _ = std::fs::remove_file(path);
    });
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_path_ssh_or_a_shell_could_read_otherwise_is_refused() {
        #[cfg(unix)]
        assert!(is_plain(Path::new(
            "/var/folders/a_b/T/hirzla/agent-0f.sock"
        )));
        for bad in [
            "agent.sock",
            "/a b/c",
            "/a%h",
            "/a'b",
            "/a$b",
            "/é",
            "/a\nb",
            "/~a",
            "/a\"b",
        ] {
            assert!(!is_plain(Path::new(bad)), "{bad:?}");
        }
    }

    #[test]
    fn the_configuration_names_each_machine_then_the_usual_files() {
        let t = text(&[Machine {
            host: "web-01",
            agent: Path::new("/run/agent-1.sock"),
            key: Path::new("/run/agent-1.pub"),
        }]);
        assert_eq!(
            t,
            "# Hirzla\nHost web-01\n  IdentityAgent /run/agent-1.sock\n  IdentitiesOnly yes\n  \
             IdentityFile /run/agent-1.pub\n  ForwardAgent no\nHost *\n  Include ~/.ssh/config\n  \
             Include /etc/ssh/ssh_config\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_file_is_private_and_only_old_ones_are_removed() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = |n: &str| dir.path().join(n);
        for n in [
            "agent-1.conf",
            "agent-1.pub",
            "agent-2.conf",
            "agent-2.pub",
            "core.sock",
            "other.conf",
        ] {
            write_private(&path(n), "x").unwrap();
            let mode = std::fs::metadata(path(n)).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        assert!(write_private(&path("agent-1.conf"), "x").is_err());
        let age = |n: &str, by: Duration| {
            let f = std::fs::File::options().write(true).open(path(n)).unwrap();
            f.set_modified(SystemTime::now() - by).unwrap();
        };
        age("agent-1.conf", CONFIG_LIFETIME * 2);
        age("agent-1.pub", CONFIG_LIFETIME * 2);
        age("agent-2.pub", STALE * 2);
        age("core.sock", STALE * 2);
        age("other.conf", STALE * 2);
        remove_stale(dir.path());
        let mut left: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|f| f.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        assert_eq!(
            left,
            ["agent-1.pub", "agent-2.conf", "core.sock", "other.conf"]
        );
    }
}
