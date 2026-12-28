//! Typing a field into another application (ADR 0072).
//!
//! The web view names a secret and what to type; it never sees the value. This process
//! steps aside (its window is minimised; under macOS the application is hidden, which alone
//! gives the keyboard back), learns which window takes the keyboard, and either warns the
//! user, back in its own window, or types at once if the user asked not to be warned for that
//! application. The quick search knows that window already: the one that had the keyboard when
//! its shortcut was pressed ([`crate::quick`]). `hirzla-keystore` sends the keys, or under macOS writes
//! into the field; it checks once more that the window is the same one, and never sends Enter.
//!
//! The « ne plus m'avertir » list belongs to this workstation ([`crate::prefs`]): full
//! paths of executables. A terminal is never in it: what is typed there may end up in a
//! command history. A browser neither: this process knows the application, not the site, and a
//! false page looks like the true one.

use std::path::Path;
use std::time::{Duration, Instant};

use hirzla_core::proto::{Request, Typed};
use hirzla_keystore::platform::{
    auto_type_allowed, auto_type_supported, foreground_window, type_into, AutoTypeError, Piece,
    TargetWindow,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime};
use zeroize::Zeroizing;

use crate::commands::{guard, AppState, FieldName, SecretRef, State};
use crate::error::DesktopError;
use crate::i18n;
use crate::prefs::{trusted_path_is_valid, Preferences, MAX_TRUSTED};
use crate::quick;

const WINDOW: &str = "main";
/// How long the other application has to take, or take back, the keyboard.
const FOCUS_TIMEOUT: Duration = Duration::from_secs(3);
const FOCUS_POLL: Duration = Duration::from_millis(100);

/// Terminals and consoles, by executable name without extension, lower case: the warning
/// always shows for them.
const TERMINALS: [&str; 34] = [
    "alacritty",
    "cmd",
    "conhost",
    "cool-retro-term",
    "foot",
    "ghostty",
    "gnome-terminal",
    "gnome-terminal-server",
    "hyper",
    "iterm",
    "iterm2",
    "kgx",
    "kitty",
    "konsole",
    "lxterminal",
    "mate-terminal",
    "mintty",
    "openconsole",
    "powershell",
    "ptyxis",
    "pwsh",
    "qterminal",
    "rxvt",
    "st",
    "tabby",
    "terminal",
    "terminator",
    "tilix",
    "urxvt",
    "warp",
    "wezterm-gui",
    "windowsterminal",
    "xfce4-terminal",
    "xterm",
];

/// Browsers, named in the same way.
const BROWSERS: [&str; 29] = [
    "arc",
    "brave",
    "brave browser",
    "brave-browser",
    "chrome",
    "chromium",
    "chromium-browser",
    "comet",
    "dia",
    "duckduckgo",
    "epiphany",
    "falkon",
    "firefox",
    "firefox-esr",
    "floorp",
    "google chrome",
    "helium",
    "iexplore",
    "librewolf",
    "microsoft edge",
    "microsoft-edge",
    "msedge",
    "opera",
    "orion",
    "safari",
    "tor browser",
    "vivaldi",
    "waterfox",
    "zen",
];

/// What to type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypedWhat {
    /// The user name.
    Username,
    /// The password.
    Password,
    /// The user name, Tab, the password.
    UsernamePassword,
    /// The notes, if they hold on one line.
    Notes,
    /// The passphrase of an SSH key.
    SshPassphrase,
}

impl TypedWhat {
    fn for_log(self) -> Typed {
        match self {
            TypedWhat::Username => Typed::Username,
            TypedWhat::Password => Typed::Password,
            TypedWhat::UsernamePassword => Typed::UsernameAndPassword,
            TypedWhat::Notes | TypedWhat::SshPassphrase => Typed::Other,
        }
    }
}

/// A typing waiting for the user's agreement.
#[derive(Debug)]
pub struct Pending {
    window: TargetWindow,
    target: SecretRef,
    what: TypedWhat,
}

/// The application about to receive the keys, for the warning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TargetDto {
    /// Name of the executable, or a fixed text when it is not known.
    name: String,
    /// Full path of the executable; empty when it is not known.
    path: String,
    /// Title of the window.
    title: String,
    /// A terminal: the warning cannot be turned off.
    terminal: bool,
    /// A browser: the same, and the user is told to check the site.
    browser: bool,
    /// « Ne plus m'avertir » can be offered.
    can_remember: bool,
}

/// Answer of [`auto_type_prepare`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PrepareDto {
    /// The value was typed already: the application is in the list.
    typed: bool,
    /// macOS: whether the user has allowed Hirzla to act on this application. If not,
    /// [`auto_type_permission`] comes first.
    allowed: bool,
    target: TargetDto,
}

/// Whether `executable` is a terminal or a console.
#[must_use]
pub fn is_terminal(executable: Option<&Path>) -> bool {
    is_one_of(executable, &TERMINALS)
}

/// Whether `executable` is a browser.
#[must_use]
pub fn is_browser(executable: Option<&Path>) -> bool {
    is_one_of(executable, &BROWSERS)
}

/// By the name of the executable, or of the macOS application that holds it: the executable of
/// Warp is `stable`, and a test version adds a word to its name (`Google Chrome Beta`).
fn is_one_of(executable: Option<&Path>, names: &[&str]) -> bool {
    let Some(executable) = executable else {
        return false;
    };
    let known = |name: &str| {
        let name = name.to_lowercase();
        names.iter().any(|n| {
            name.strip_prefix(n).is_some_and(|rest| {
                matches!(
                    rest,
                    "" | " beta"
                        | " dev"
                        | " canary"
                        | " nightly"
                        | " developer edition"
                        | " technology preview"
                )
            })
        })
    };
    executable
        .file_stem()
        .and_then(|n| n.to_str())
        .is_some_and(known)
        || bundle_names(executable).any(known)
}

/// The names of the macOS applications an executable belongs to, the outer one first: `Safari`
/// for `/Applications/Safari.app/Contents/MacOS/Safari`.
fn bundle_names(executable: &Path) -> impl DoubleEndedIterator<Item = &str> {
    executable
        .components()
        .filter_map(|c| c.as_os_str().to_str()?.strip_suffix(".app"))
}

/// The path under which an application enters the list, if it can.
fn trust_key(window: &TargetWindow) -> Option<String> {
    trust_key_of(window.executable.as_deref())
}

/// A terminal or a browser never enters the list, nor an application whose executable is not known.
fn trust_key_of(executable: Option<&Path>) -> Option<String> {
    let path = executable?.to_str()?;
    (trusted_path_is_valid(path) && !is_terminal(executable) && !is_browser(executable))
        .then(|| path.to_owned())
}

/// Whether the warning may be skipped for `window`.
#[must_use]
pub fn is_trusted(prefs: &Preferences, window: &TargetWindow) -> bool {
    trust_key(window).is_some_and(|k| prefs.auto_type_trusted.contains(&k))
}

fn describe(window: &TargetWindow) -> TargetDto {
    let executable = window.executable.as_deref();
    TargetDto {
        name: executable
            .and_then(|e| {
                bundle_names(e)
                    .next_back()
                    .map(str::to_owned)
                    .or_else(|| Some(e.file_name()?.to_string_lossy().into_owned()))
            })
            .unwrap_or_else(|| i18n::t("autotype.unknown_app")),
        path: executable.map_or_else(String::new, |p| p.to_string_lossy().into_owned()),
        title: window.title.clone(),
        terminal: is_terminal(executable),
        browser: is_browser(executable),
        can_remember: trust_key(window).is_some(),
    }
}

fn refusal(e: AutoTypeError) -> DesktopError {
    DesktopError::Invalid(match e {
        AutoTypeError::Unsupported => "autotype.unsupported",
        AutoTypeError::NotAllowed => "autotype.not_allowed",
        AutoTypeError::NoTarget => "autotype.no_target",
        AutoTypeError::TargetChanged => "autotype.target_changed",
        AutoTypeError::NoField => "autotype.no_field",
        AutoTypeError::NoPasswordField => "autotype.no_password_field",
        AutoTypeError::Refused => "autotype.refused",
        AutoTypeError::Denied => "autotype.denied",
        AutoTypeError::Failed => "autotype.failed",
    })
}

/// Waits until the window that has the keyboard satisfies `wanted`, twice in a row.
fn wait_for(wanted: impl Fn(&TargetWindow) -> bool) -> Result<TargetWindow, AutoTypeError> {
    let deadline = Instant::now() + FOCUS_TIMEOUT;
    let mut previous: Option<TargetWindow> = None;
    loop {
        match foreground_window() {
            Ok(w) if wanted(&w) => {
                if previous.as_ref().is_some_and(|p| p.same_window(&w)) {
                    return Ok(w);
                }
                previous = Some(w);
            }
            Err(AutoTypeError::Unsupported) => return Err(AutoTypeError::Unsupported),
            _ => previous = None,
        }
        if Instant::now() >= deadline {
            return Err(AutoTypeError::NoTarget);
        }
        std::thread::sleep(FOCUS_POLL);
    }
}

fn step_aside<R: Runtime>(app: &AppHandle<R>) {
    if quick::step_aside(app) {
        return;
    }
    // A minimised window would leave Hirzla the active application: the keys would go nowhere.
    #[cfg(target_os = "macos")]
    let _ = app.hide();
    #[cfg(not(target_os = "macos"))]
    if let Some(w) = app.get_webview_window(WINDOW) {
        let _ = w.minimize();
    }
}

fn come_back<R: Runtime>(app: &AppHandle<R>) {
    if quick::come_back(app) {
        return;
    }
    #[cfg(target_os = "macos")]
    let _ = app.show();
    if let Some(w) = app.get_webview_window(WINDOW) {
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

impl AppState {
    /// Reads what `what` asks for and types it into `window`. The values live in erased
    /// buffers, for the time of the typing.
    ///
    /// # Errors
    /// [`DesktopError`]: a refusal of the core, or why nothing (or not everything) was typed.
    pub fn auto_type(
        &self,
        window: &TargetWindow,
        target: &SecretRef,
        what: TypedWhat,
    ) -> Result<(), DesktopError> {
        let read =
            |field| -> Result<Zeroizing<String>, DesktopError> { self.read_text(target, field) };
        let (first, second) = match what {
            TypedWhat::Username => (read(FieldName::Username)?, None),
            TypedWhat::Password => (read(FieldName::Password)?, None),
            TypedWhat::Notes => (read(FieldName::Notes)?, None),
            TypedWhat::SshPassphrase => (read(FieldName::SshPassphrase)?, None),
            TypedWhat::UsernamePassword => {
                (read(FieldName::Username)?, Some(read(FieldName::Password)?))
            }
        };
        let mut pieces = vec![match what {
            TypedWhat::Password | TypedWhat::SshPassphrase => Piece::Password(first.as_str()),
            _ => Piece::Text(first.as_str()),
        }];
        if let Some(second) = &second {
            pieces.push(Piece::Tab);
            pieces.push(Piece::Password(second.as_str()));
        }
        let terminal = is_terminal(window.executable.as_deref());
        type_into(window, &pieces, terminal).map_err(refusal)?;
        // For the core's log: what kind of field, what kind of target. Nothing else.
        let _ = self.with_link(|l| {
            l.call(&Request::AutoTyped {
                what: what.for_log(),
                terminal,
            })
        });
        Ok(())
    }

    /// Adds the application of `window` to the « ne plus m'avertir » list.
    fn remember(&self, window: &TargetWindow) -> Result<(), DesktopError> {
        let Some(key) = trust_key(window) else {
            return Ok(());
        };
        let mut store = guard(&self.prefs);
        let mut prefs = store.get();
        if prefs.auto_type_trusted.contains(&key) {
            return Ok(());
        }
        if prefs.auto_type_trusted.len() >= MAX_TRUSTED {
            return Err(DesktopError::Invalid("autotype.trust_list_full"));
        }
        prefs.auto_type_trusted.push(key);
        store.set(prefs)
    }

    /// The « ne plus m'avertir » list.
    #[must_use]
    pub fn trusted_applications(&self) -> Vec<String> {
        guard(&self.prefs).get().auto_type_trusted
    }

    /// Removes one application from the list, or all of them.
    ///
    /// # Errors
    /// [`DesktopError::Invalid`] if the preferences cannot be written.
    pub fn forget_trusted(&self, path: Option<&str>) -> Result<Vec<String>, DesktopError> {
        let mut store = guard(&self.prefs);
        let mut prefs = store.get();
        match path {
            Some(p) => prefs.auto_type_trusted.retain(|t| t != p),
            None => prefs.auto_type_trusted.clear(),
        }
        store.set(prefs.clone())?;
        Ok(prefs.auto_type_trusted)
    }
}

/// Whether this workstation can type into another application.
#[tauri::command(async, rename_all = "snake_case")]
pub fn auto_type_available() -> bool {
    auto_type_supported()
}

/// First step: steps aside, finds the application that takes the keyboard, then types at
/// once if the user asked not to be warned for it, or comes back with its description.
///
/// # Errors
/// [`DesktopError`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn auto_type_prepare<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_>,
    target: SecretRef,
    what: TypedWhat,
) -> Result<PrepareDto, DesktopError> {
    *guard(&state.pending_auto_type) = None;
    if !auto_type_supported() {
        return Err(refusal(AutoTypeError::Unsupported));
    }
    let small = quick::is_small(&app);
    let window = if small {
        // Known since the shortcut: the small window does not have to go to learn it.
        quick::window_before(&app).ok_or(AutoTypeError::NoTarget)
    } else {
        step_aside(&app);
        wait_for(|w| !w.is_own())
    };
    let window = match window {
        Ok(w) => w,
        Err(e) => {
            come_back(&app);
            return Err(refusal(e));
        }
    };
    let dto = describe(&window);
    let allowed = auto_type_allowed(&window, false);
    let trusted = is_trusted(&guard(&state.prefs).get(), &window);
    let pending = Pending {
        window,
        target,
        what,
    };
    if trusted && allowed {
        type_now(&app, &state, &pending)?;
        return Ok(PrepareDto {
            typed: true,
            allowed,
            target: dto,
        });
    }
    *guard(&state.pending_auto_type) = Some(pending);
    if !small {
        come_back(&app);
    }
    Ok(PrepareDto {
        typed: false,
        allowed,
        target: dto,
    })
}

/// Steps aside, waits for the window to have the keyboard, and types. Comes back if it fails.
fn type_now<R: Runtime>(
    app: &AppHandle<R>,
    state: &AppState,
    pending: &Pending,
) -> Result<(), DesktopError> {
    step_aside(app);
    let result = wait_for(|w| w.same_window(&pending.window))
        .map_err(|e| match e {
            AutoTypeError::NoTarget => refusal(AutoTypeError::TargetChanged),
            e => refusal(e),
        })
        .and_then(|_| state.auto_type(&pending.window, &pending.target, pending.what));
    match result {
        Ok(()) => quick::typed(app),
        Err(_) => come_back(app),
    }
    result
}

/// Second step, after the warning: types into the window that was named. `what` replaces what
/// was asked first, `remember` adds the application to the « ne plus m'avertir » list.
///
/// # Errors
/// [`DesktopError`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn auto_type_confirm<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_>,
    remember: bool,
    what: Option<TypedWhat>,
) -> Result<(), DesktopError> {
    let mut pending = guard(&state.pending_auto_type)
        .take()
        .ok_or(DesktopError::Invalid("autotype.nothing_pending"))?;
    if let Some(what) = what {
        pending.what = what;
    }
    type_now(&app, &state, &pending)?;
    if remember {
        state.remember(&pending.window)?;
    }
    Ok(())
}

/// Has macOS ask the user to allow Hirzla on the application [`auto_type_prepare`] found, and
/// opens the page of its settings where that is given. The question alone is not enough: macOS
/// keeps quiet after a recent refusal, and does not offer one application at a time to a
/// program without a developer signature. The answer comes later, in a window of the system.
///
/// # Errors
/// [`DesktopError::Invalid`] if no typing is pending, or if the settings cannot be opened.
#[tauri::command(async, rename_all = "snake_case")]
pub fn auto_type_permission(state: State<'_>) -> Result<(), DesktopError> {
    let pending = guard(&state.pending_auto_type);
    let pending = pending
        .as_ref()
        .ok_or(DesktopError::Invalid("autotype.nothing_pending"))?;
    let _ = auto_type_allowed(&pending.window, true);
    #[cfg(target_os = "macos")]
    crate::browser::open_control_settings()?;
    Ok(())
}

/// The user declined the warning.
#[tauri::command(async, rename_all = "snake_case")]
pub fn auto_type_cancel(state: State<'_>) {
    *guard(&state.pending_auto_type) = None;
}

/// The « ne plus m'avertir » list, for the settings.
#[tauri::command(async, rename_all = "snake_case")]
pub fn auto_type_trusted(state: State<'_>) -> Vec<String> {
    state.trusted_applications()
}

/// Removes `path` from the list, or empties it when `path` is absent.
///
/// # Errors
/// [`DesktopError`].
#[tauri::command(async, rename_all = "snake_case")]
pub fn auto_type_forget(
    state: State<'_>,
    path: Option<String>,
) -> Result<Vec<String>, DesktopError> {
    state.forget_trusted(path.as_deref())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn terminals_are_recognised_by_executable_name() {
        for t in [
            "/usr/bin/xterm",
            "/usr/libexec/gnome-terminal-server",
            r"C:\Windows\System32\cmd.exe",
            "C:/Program Files/PowerShell/7/PWSH.EXE",
            "/Applications/iTerm.app/Contents/MacOS/iTerm2",
            "WindowsTerminal.exe",
            "/System/Applications/Utilities/Terminal.app/Contents/MacOS/Terminal",
        ] {
            let name = t.rsplit(['/', '\\']).next().unwrap();
            assert!(is_terminal(Some(Path::new(name))), "{t}");
        }
        let warp = Path::new("/Applications/Warp.app/Contents/MacOS/stable");
        assert!(is_terminal(Some(warp)));
        for a in [
            "notepad.exe",
            "gedit",
            "xterm-helper",
            "Terminal Services Client.exe",
        ] {
            assert!(!is_terminal(Some(Path::new(a))), "{a}");
        }
        assert!(!is_terminal(None));
    }

    #[test]
    fn terminals_and_unknown_applications_never_enter_the_list() {
        assert_eq!(
            trust_key_of(Some(Path::new("/usr/bin/gedit"))).as_deref(),
            Some("/usr/bin/gedit")
        );
        assert_eq!(trust_key_of(Some(Path::new("/usr/bin/xterm"))), None);
        assert_eq!(trust_key_of(Some(Path::new("/usr/bin/a\nb"))), None);
        assert_eq!(trust_key_of(Some(Path::new(""))), None);
        assert_eq!(trust_key_of(None), None);
    }

    #[test]
    fn browsers_are_recognised_and_never_enter_the_list() {
        for b in [
            "/Applications/Safari.app/Contents/MacOS/Safari",
            "/Applications/Safari Technology Preview.app/Contents/MacOS/Safari Technology Preview",
            "/Applications/Google Chrome Beta.app/Contents/MacOS/Google Chrome Beta",
            "/Applications/Zen.app/Contents/MacOS/zen",
            "/usr/lib/firefox/firefox",
            "msedge.exe",
        ] {
            assert!(is_browser(Some(Path::new(b))), "{b}");
            assert_eq!(trust_key_of(Some(Path::new(b))), None, "{b}");
        }
        for a in [
            "/Applications/Arcade.app/Contents/MacOS/Arcade",
            "/usr/bin/zenity",
            "/Applications/Diagrams.app/Contents/MacOS/Diagrams",
        ] {
            assert!(!is_browser(Some(Path::new(a))), "{a}");
        }
        assert!(!is_browser(None));
    }

    #[test]
    fn the_lists_of_names_are_sorted_lower_case_and_without_duplicates() {
        for names in [&TERMINALS[..], &BROWSERS[..]] {
            assert!(names.windows(2).all(|w| w[0] < w[1]));
            assert!(names.iter().all(|t| *t == t.to_lowercase()));
        }
    }

    #[test]
    fn refusals_never_suggest_that_something_was_typed_silently() {
        for e in [
            AutoTypeError::Unsupported,
            AutoTypeError::NotAllowed,
            AutoTypeError::NoTarget,
            AutoTypeError::TargetChanged,
            AutoTypeError::NoField,
            AutoTypeError::NoPasswordField,
            AutoTypeError::Refused,
            AutoTypeError::Denied,
            AutoTypeError::Failed,
        ] {
            assert_eq!(refusal(e).code(), "invalid");
        }
    }
}
