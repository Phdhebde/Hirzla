//! Opens the web site of a secret in the default browser (HIR-46).
//!
//! The interface names a secret, never an address: the address comes from the vault, through
//! the core, and only an `http` or `https` one is handed to the system. Opening it is the
//! browser's doing, at the user's request; this process makes no network call (rule 7).

use std::process::{Command, Stdio};

use hirzla_vault::secret::url_host;
use zeroize::Zeroizing;

use crate::commands::{AppState, SecretRef, State};
use crate::error::DesktopError;

/// Longest address handed to the browser.
const MAX_URL: usize = 2048;

/// The address to open for one URL of a secret, or `None` when it is not a web address.
///
/// An address without a scheme (`exemple.fr/connexion`) is read as `https`. Any other scheme
/// (`file`, `javascript`, `ssh`…) is refused, and so are spaces, control characters and
/// double quotes, which a command line could split or misread.
#[must_use]
pub fn web_address(url: &str) -> Option<String> {
    let url = url.trim();
    if url.is_empty()
        || url.len() > MAX_URL
        || url
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || c == '"')
    {
        return None;
    }
    let (scheme, rest) = match url.split_once("://") {
        Some((scheme, rest)) => (scheme.to_ascii_lowercase(), rest),
        None => {
            // "mailto:x", "javascript:x": a colon before the first slash is a scheme.
            let head = url.split(['/', '?', '#']).next().unwrap_or_default();
            if head.contains(':') && !is_host_and_port(head) {
                return None;
            }
            ("https".to_owned(), url)
        }
    };
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = host.rsplit_once('@').map_or(host, |(_, h)| h);
    if host.is_empty() || host.starts_with(':') || host.starts_with('-') {
        return None;
    }
    Some(format!("{scheme}://{rest}"))
}

/// `exemple.fr:8443`: a host then a port of digits only.
fn is_host_and_port(s: &str) -> bool {
    s.rsplit_once(':').is_some_and(|(host, port)| {
        !host.is_empty() && !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit())
    })
}

/// The first web address among the URLs of a secret, or, given a host, the first one whose
/// host is that one (the hosts the record shows, ADR 0082).
#[must_use]
pub fn first_web_address(urls: &[Zeroizing<String>], host: Option<&str>) -> Option<String> {
    urls.iter().find_map(|u| {
        let address = web_address(u)?;
        match host {
            None => Some(address),
            Some(h) => url_host(&address)
                .is_some_and(|a| a.eq_ignore_ascii_case(h.trim()))
                .then_some(address),
        }
    })
}

/// Hands an address to the system, which opens it in the default browser. No shell is
/// involved: the address is one argument of a fixed program.
fn launch(address: &str) -> Result<(), DesktopError> {
    let mut command = system_opener();
    command
        .arg(address)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
        .spawn()
        .map(drop)
        .map_err(|_| DesktopError::Invalid("invalid.browser_unavailable"))
}

/// Page of the macOS settings where the user lets an application act on the others. Its name
/// changes with the version (« Accessibilité », then « Ignorer les protections du système et
/// des apps » since 27.3), its address does not.
#[cfg(target_os = "macos")]
const CONTROL_SETTINGS: &str =
    "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_Accessibility";

/// Opens that page.
///
/// # Errors
/// [`DesktopError::Invalid`] if the system cannot be asked.
#[cfg(target_os = "macos")]
pub(crate) fn open_control_settings() -> Result<(), DesktopError> {
    launch(CONTROL_SETTINGS)
}

#[cfg(target_os = "macos")]
fn system_opener() -> Command {
    Command::new("/usr/bin/open")
}

#[cfg(target_os = "windows")]
fn system_opener() -> Command {
    // `rundll32 url.dll,FileProtocolHandler` hands the address to the default browser
    // without going through `cmd`, whose parsing of `&` and `^` would split it.
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let mut c = Command::new(
        std::path::Path::new(&root)
            .join("System32")
            .join("rundll32.exe"),
    );
    c.arg("url.dll,FileProtocolHandler");
    c
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn system_opener() -> Command {
    Command::new("xdg-open")
}

impl AppState {
    /// Opens the first web address of a secret in the default browser: the first one of all
    /// (double click in the list), or the first one on `host` (a site of the record).
    ///
    /// # Errors
    /// [`DesktopError`]; `no_web_address` when the secret has none, or none on `host`.
    pub fn open_site(&self, target: &SecretRef, host: Option<&str>) -> Result<(), DesktopError> {
        let sets = self.secret_sets(target)?;
        let address = first_web_address(sets.urls(), host).ok_or(DesktopError::NoWebAddress)?;
        launch(&address)
    }
}

/// See [`AppState::open_site`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn open_site(
    state: State<'_>,
    target: SecretRef,
    host: Option<String>,
) -> Result<(), DesktopError> {
    state.open_site(&target, host.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_addresses_are_kept() {
        assert_eq!(
            web_address("https://exemple.fr/a?b=1&c=2").as_deref(),
            Some("https://exemple.fr/a?b=1&c=2")
        );
        assert_eq!(
            web_address("  http://exemple.fr  ").as_deref(),
            Some("http://exemple.fr")
        );
        assert_eq!(
            web_address("HTTPS://Exemple.fr").as_deref(),
            Some("https://Exemple.fr")
        );
        assert_eq!(
            web_address("exemple.fr/connexion").as_deref(),
            Some("https://exemple.fr/connexion")
        );
        assert_eq!(
            web_address("exemple.fr:8443/x").as_deref(),
            Some("https://exemple.fr:8443/x")
        );
        assert_eq!(
            web_address("https://[::1]:8443/").as_deref(),
            Some("https://[::1]:8443/")
        );
    }

    #[test]
    fn other_schemes_and_odd_characters_are_refused() {
        for bad in [
            "",
            "   ",
            "javascript:alert(1)",
            "file:///etc/passwd",
            "ftp://exemple.fr",
            "mailto:a@exemple.fr",
            "ssh://hote",
            "https://",
            "https:///chemin",
            "https://-oProxy=x",
            "https://exemple.fr/a b",
            "https://exemple.fr/\"x",
            "https://exemple.fr/\nx",
            "exemple.fr:abc",
        ] {
            assert_eq!(web_address(bad), None, "{bad:?}");
        }
        assert_eq!(
            web_address(&format!("https://exemple.fr/{}", "a".repeat(MAX_URL))),
            None
        );
    }

    #[test]
    fn the_first_web_address_wins() {
        let urls = [
            Zeroizing::new("android://com.exemple".to_owned()),
            Zeroizing::new("exemple.fr".to_owned()),
            Zeroizing::new("https://autre.fr".to_owned()),
        ];
        assert_eq!(
            first_web_address(&urls, None).as_deref(),
            Some("https://exemple.fr")
        );
        assert_eq!(first_web_address(&urls[..1], None), None);
    }

    #[test]
    fn a_site_of_the_record_opens_its_own_address() {
        let urls = [
            Zeroizing::new("android://com.exemple".to_owned()),
            Zeroizing::new("https://exemple.fr/connexion".to_owned()),
            Zeroizing::new("https://Autre.fr:8443/espace".to_owned()),
            Zeroizing::new("https://autre.fr/second".to_owned()),
        ];
        assert_eq!(
            first_web_address(&urls, Some("autre.fr")).as_deref(),
            Some("https://Autre.fr:8443/espace")
        );
        assert_eq!(
            first_web_address(&urls, Some("EXEMPLE.fr")).as_deref(),
            Some("https://exemple.fr/connexion")
        );
        // A host the secret has no web address on opens nothing, not another site.
        assert_eq!(first_web_address(&urls, Some("com.exemple")), None);
        assert_eq!(first_web_address(&urls, Some("inconnu.fr")), None);
        assert_eq!(first_web_address(&urls, Some("")), None);
    }
}
