//! What « Ouvrir » hands to `ssh` so that it finds the agent (ADR 0109 § 6): a configuration file,
//! passed with `-F`, and the public keys it names. `-o` would do for a direct connection, but `ssh`
//! does not pass it on to the second `ssh` it starts for a jump host. Nothing here is secret.

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use hirzla_core::transport::{self, Endpoint};

/// How long a configuration file is needed: `ssh` reads it when it starts.
pub const CONFIG_LIFETIME: Duration = Duration::from_secs(60);
/// Longest life of the other files of an application that stopped without cleaning.
const STALE: Duration = Duration::from_secs(24 * 3600);

/// One machine of the chain, by the name `ssh` was given, and where its key is.
pub struct Machine<'a> {
    /// Host, already free of anything a shell or `ssh` could read otherwise.
    pub host: &'a str,
    /// The agent, as `IdentityAgent` takes it.
    pub agent: &'a str,
    /// Public key file.
    pub key: &'a Path,
}

/// The system's own configuration, by the name `ssh` knows it.
const SYSTEM_CONFIG: &str = if cfg!(windows) {
    "__PROGRAMDATA__/ssh/ssh_config"
} else {
    "/etc/ssh/ssh_config"
};

/// `path` as `ssh` is given it, if it means the same in this file, in a shell and in the command
/// `ssh` writes for a jump host, which quotes nothing: a Windows profile named with a space is
/// refused. Windows: with forward slashes, which `ssh` does not read as an escape.
#[must_use]
pub fn plain(path: &Path) -> Option<String> {
    let text = path.to_str().filter(|_| path.is_absolute())?;
    #[cfg(windows)]
    let text = text.replace('\\', "/");
    #[cfg(windows)]
    let text = text.as_str();
    let name = match text.as_bytes() {
        [drive, b':', b'/', ..] if cfg!(windows) && drive.is_ascii_alphabetic() => text.get(2..)?,
        _ => text,
    };
    name.chars()
        .all(|c| c.is_ascii_alphanumeric() || "/._-+".contains(c))
        .then(|| text.to_owned())
}

/// The configuration: one block for each machine, then what `ssh` would have read without `-F`.
/// The first value `ssh` reads wins. `None` if a key file has a name `ssh` could misread.
#[must_use]
pub fn text(machines: &[Machine<'_>]) -> Option<String> {
    let mut out = String::from("# Hirzla\n");
    for m in machines {
        out.push_str(&format!(
            "Host {}\n  IdentityAgent {}\n  IdentitiesOnly yes\n  IdentityFile {}\n  ForwardAgent no\n",
            m.host,
            m.agent,
            plain(m.key)?,
        ));
    }
    out.push_str(&format!(
        "Host *\n  Include ~/.ssh/config\n  Include {SYSTEM_CONFIG}\n"
    ));
    Some(out)
}

/// Writes a new file only the user can read: by its mode on Unix, by its folder in the profile of
/// the user on Windows, created here.
///
/// # Errors
/// The system error; a file already there is one.
pub fn write_private(path: &Path, text: &str) -> io::Result<()> {
    #[cfg(windows)]
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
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

/// Whether the endpoint `file` belongs to still has a listener.
fn socket_answers(file: &Path) -> bool {
    file.extension().is_some_and(|e| e != "conf")
        && Endpoint::of_ssh_agent_file(file).is_some_and(|e| transport::connect(&e).is_ok())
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
        {
            let good = "/var/folders/a_b/T/hirzla/agent-0f.conf";
            assert_eq!(plain(Path::new(good)).as_deref(), Some(good));
        }
        #[cfg(windows)]
        {
            assert_eq!(
                plain(Path::new(r"C:\Users\m.dupont\agent-0f.conf")).as_deref(),
                Some("C:/Users/m.dupont/agent-0f.conf")
            );
            for bad in [
                r"C:\Users\Marie Dupont\a",
                r"C:\Users\%a%\a",
                r"C:\Users\Zoé\a",
                r"C:\a:b",
                r"C:a",
            ] {
                assert_eq!(plain(Path::new(bad)), None, "{bad}");
            }
        }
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
            assert_eq!(plain(Path::new(bad)), None, "{bad:?}");
        }
    }

    #[test]
    fn the_configuration_names_each_machine_then_the_usual_files() {
        let (agent, key, shown, system) = if cfg!(windows) {
            (
                "//./pipe/hirzla-agent-1",
                r"C:\run\agent-1.pub",
                "C:/run/agent-1.pub",
                "__PROGRAMDATA__/ssh/ssh_config",
            )
        } else {
            (
                "/run/agent-1.sock",
                "/run/agent-1.pub",
                "/run/agent-1.pub",
                "/etc/ssh/ssh_config",
            )
        };
        let machine = |key| Machine {
            host: "web-01",
            agent,
            key: Path::new(key),
        };
        assert_eq!(
            text(&[machine(key)]).unwrap(),
            format!(
                "# Hirzla\nHost web-01\n  IdentityAgent {agent}\n  IdentitiesOnly yes\n  \
                 IdentityFile {shown}\n  ForwardAgent no\nHost *\n  Include ~/.ssh/config\n  \
                 Include {system}\n"
            )
        );
        assert_eq!(text(&[machine("/a b.pub")]), None);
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
