//! Opens the web site of a secret in the default browser (HIR-46).
//!
//! The interface names a secret, never an address: the address comes from the vault, through
//! the core, and only an `http` or `https` one is handed to the system
//! ([`hirzla_screens::web`], the same rule on every device). Opening it is the
//! browser's doing, at the user's request; this process makes no network call (rule 7).

use std::process::{Command, Stdio};

use hirzla_screens::web::first_web_address;

use crate::commands::{AppState, SecretRef, State};
use crate::error::DesktopError;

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
