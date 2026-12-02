//! Notification area icon and window that closes without locking (ADR 0071).
//!
//! - The icon carries a menu of three fixed entries and, when the device holds several
//!   vaults, one line per vault with its alias and its state (ADR 0085 § 4,
//!   `docs/api-locale.md` § 25.10). The alias is readable without unlocking by definition;
//!   no title, locker name or count ever reaches the menu, and the tooltip names no vault:
//!   both are drawn by the system, outside the web view.
//! - Closing the window hides it and reloads the page, so that nothing revealed, typed or
//!   opened stays in it. The vault stays open until its inactivity delay, a sleep, a session
//!   lock (ADR 0033), « Verrouiller » or « Quitter ».
//! - A thread asks every core every two seconds whether the window was called for
//!   (`AppPoll`): the extension's « Ouvrir Hirzla » and a second start of the application
//!   both go through a core's `ShowApp`, which is what makes this the only instance.
//!
//! Without a notification area (GNOME without an extension), or with the preference off,
//! closing the window stops the application and locks the vault, as before (ADR 0024).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use tauri::image::Image;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Runtime};

use crate::commands::{guard, AppState, State};
use crate::error::DesktopError;
use crate::prefs::{Preferences, PrefsStore};

/// Identifier of the icon and of the window.
const TRAY_ID: &str = "main";
const WINDOW: &str = "main";
/// Time between two `AppPoll`. The core counts the application as listening for ten seconds
/// after the last one.
const POLL: Duration = Duration::from_secs(2);

/// Identifiers of the fixed entries of the menu.
const OPEN: &str = "open";
const LOCK: &str = "lock";
const QUIT: &str = "quit";
/// Prefix of the identifier of the entry of one vault, followed by the vault identifier.
const VAULT_PREFIX: &str = "vault:";

/// One vault as the icon shows it: its identifier, its alias (readable without unlocking,
/// by definition) and its state. Never a title, a locker name or a count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultLine {
    /// Vault identifier, hexadecimal.
    pub id: String,
    /// Alias of the vault.
    pub alias: String,
    /// State, as in [`crate::vaults::VaultDto`].
    pub state: &'static str,
}

impl VaultLine {
    /// The state in the words of the interface.
    #[must_use]
    pub fn state_label(&self) -> &'static str {
        match self.state {
            "unlocked" => "ouvert",
            "locked" => "verrouillé",
            "absent" => "fichier absent",
            "stopped" => "noyau arrêté",
            "busy" => "ne répond pas",
            _ => "injoignable",
        }
    }
}

/// The entries of the menu, identifier and label (`docs/api-locale.md` § 25.10): « Ouvrir
/// Hirzla », one line per vault when the device holds several, « Verrouiller » or « Tout
/// verrouiller », « Quitter ».
#[must_use]
pub fn menu_entries(vaults: &[VaultLine]) -> Vec<(String, String)> {
    let mut entries = vec![(OPEN.to_owned(), "Ouvrir Hirzla".to_owned())];
    let several = vaults.len() > 1;
    if several {
        entries.extend(vaults.iter().map(|v| {
            (
                format!("{VAULT_PREFIX}{}", v.id),
                format!("{} : {}", v.alias, v.state_label()),
            )
        }));
    }
    entries.push((
        LOCK.to_owned(),
        if several {
            "Tout verrouiller"
        } else {
            "Verrouiller"
        }
        .to_owned(),
    ));
    entries.push((QUIT.to_owned(), "Quitter".to_owned()));
    entries
}

/// What the icon shows of the vaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    /// Not known yet, or no vault.
    Unknown,
    /// The vault is locked; with several vaults, none is open.
    Locked {
        /// The device holds several vaults.
        several: bool,
    },
    /// The vault is open; with several vaults, one at least.
    Open {
        /// The device holds several vaults.
        several: bool,
    },
}

impl Shown {
    /// From the states of the vaults.
    #[must_use]
    pub fn of(vaults: &[VaultLine]) -> Shown {
        let several = vaults.len() > 1;
        if vaults.iter().any(|v| v.state == "unlocked") {
            Shown::Open { several }
        } else if vaults.iter().any(|v| v.state == "locked") {
            Shown::Locked { several }
        } else {
            Shown::Unknown
        }
    }

    /// The tooltip: a fixed text, never an alias nor anything from a vault.
    #[must_use]
    pub fn tooltip(self) -> &'static str {
        match self {
            Shown::Unknown => "Hirzla",
            Shown::Locked { several: false } => "Hirzla : coffre verrouillé",
            Shown::Locked { several: true } => "Hirzla : coffres verrouillés",
            Shown::Open { several: false } => "Hirzla : coffre ouvert",
            Shown::Open { several: true } => "Hirzla : un coffre au moins est ouvert",
        }
    }

    fn is_open(self) -> bool {
        matches!(self, Shown::Open { .. })
    }
}

/// State of the icon.
#[derive(Debug, Default)]
pub struct TrayState {
    /// The icon is installed: closing the window hides it.
    active: AtomicBool,
    /// What the icon and its menu show now.
    shown: Mutex<Vec<VaultLine>>,
}

impl TrayState {
    /// Whether closing the window hides it instead of stopping the application.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.active.load(Ordering::SeqCst)
    }
}

/// The application icon in shades of grey, for a vault that is not open. Same size, same
/// transparency. `rgba` holds four bytes per pixel.
#[must_use]
pub fn greyed(rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(rgba.len());
    for px in rgba.chunks(4) {
        if let [r, g, b, a] = *px {
            // Integer luma (ITU-R BT.601), at most 255.
            let y = (u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114) / 1000;
            let y = u8::try_from(y).unwrap_or(u8::MAX);
            out.extend_from_slice(&[y, y, y, a]);
        } else {
            out.extend_from_slice(px);
        }
    }
    out
}

fn icon_for<R: Runtime>(app: &AppHandle<R>, shown: Shown) -> Option<Image<'static>> {
    let base = app.default_window_icon()?;
    let rgba = if shown.is_open() {
        base.rgba().to_vec()
    } else {
        greyed(base.rgba())
    };
    Some(Image::new_owned(rgba, base.width(), base.height()))
}

/// Whether this desktop can show the icon. Under Linux the icon is a status notifier item:
/// without a watcher on the session bus nothing would be drawn, and a hidden window could
/// not be brought back.
#[must_use]
pub fn available() -> bool {
    #[cfg(target_os = "linux")]
    {
        linux::has_status_notifier_watcher()
    }
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use gio::glib;
    use gio::prelude::*;
    use gio::{BusType, DBusCallFlags};

    const WATCHER: &str = "org.kde.StatusNotifierWatcher";

    /// One `NameHasOwner` call on the session bus; nothing else is sent.
    pub fn has_status_notifier_watcher() -> bool {
        let Ok(bus) = gio::bus_get_sync(BusType::Session, gio::Cancellable::NONE) else {
            return false;
        };
        let Ok(reply_type) = glib::VariantTy::new("(b)") else {
            return false;
        };
        bus.call_sync(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
            "NameHasOwner",
            Some(&(WATCHER,).to_variant()),
            Some(reply_type),
            DBusCallFlags::NONE,
            2_000,
            gio::Cancellable::NONE,
        )
        .ok()
        .and_then(|v| v.get::<(bool,)>())
        .is_some_and(|(owned,)| owned)
    }
}

/// Brings the window back to the front.
pub fn show_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(w) = app.get_webview_window(WINDOW) {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// Hides the window and reloads its page: revealed values, open dialogs and half-typed forms
/// go with the old page. What the page needs again comes from the core.
fn hide_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(w) = app.get_webview_window(WINDOW) {
        let _ = w.hide();
        let _ = w.reload();
    }
}

/// On a request to close the window: `true` if the window was hidden and the close must be
/// prevented, `false` if the application may stop.
pub fn on_close_requested<R: Runtime>(app: &AppHandle<R>) -> bool {
    if !app.state::<TrayState>().is_active() {
        return false;
    }
    app.state::<AppState>().forget();
    hide_window(app);
    true
}

fn build_menu<R: Runtime>(
    app: &AppHandle<R>,
    vaults: &[VaultLine],
) -> tauri::Result<tauri::menu::Menu<R>> {
    let mut menu = MenuBuilder::new(app);
    for (id, label) in menu_entries(vaults) {
        menu = menu.item(&MenuItemBuilder::with_id(id, label).build(app)?);
    }
    menu.build()
}

/// Shows `vaults` on the icon: its menu, its tooltip and its colour. Nothing is redrawn
/// when nothing changed. Must run on the main thread.
fn refresh<R: Runtime>(app: &AppHandle<R>, vaults: Vec<VaultLine>) {
    let state = app.state::<TrayState>();
    {
        let mut shown = guard(&state.shown);
        if *shown == vaults {
            return;
        }
        shown.clone_from(&vaults);
    }
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let shown = Shown::of(&vaults);
        if let Ok(menu) = build_menu(app, &vaults) {
            let _ = tray.set_menu(Some(menu));
        }
        let _ = tray.set_icon(icon_for(app, shown));
        let _ = tray.set_tooltip(Some(shown.tooltip()));
    }
}

fn on_menu<R: Runtime>(app: &AppHandle<R>, id: &str) {
    match id {
        OPEN => show_window(app),
        LOCK => {
            // Off the main thread: a core may be busy with a long request.
            let app = app.clone();
            let _ = std::thread::Builder::new()
                .name("tray-lock".into())
                .spawn(move || app.state::<AppState>().lock_all());
        }
        QUIT => app.exit(0),
        other => {
            let Some(vault) = other.strip_prefix(VAULT_PREFIX) else {
                return;
            };
            // The window comes back on that vault, on a fresh page: nothing the previous
            // vault showed stays in it.
            if app.state::<AppState>().select_vault(vault).is_ok() {
                if let Some(w) = app.get_webview_window(WINDOW) {
                    let _ = w.reload();
                }
                show_window(app);
            }
        }
    }
}

/// Installs the icon. Must run on the main thread.
///
/// # Errors
/// A failure of the window system; the application then behaves as without an icon.
pub fn install<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let state = app.state::<TrayState>();
    if state.is_active() {
        return Ok(());
    }
    let shown = Shown::Unknown;
    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(shown.tooltip())
        .menu(&build_menu(app, &[])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| on_menu(app, event.id().as_ref()))
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        });
    if let Some(icon) = icon_for(app, shown) {
        tray = tray.icon(icon);
    }
    tray.build(app)?;
    guard(&state.shown).clear();
    state.active.store(true, Ordering::SeqCst);
    Ok(())
}

/// Removes the icon. Must run on the main thread. The window is shown first: without an
/// icon a hidden window could not be brought back.
pub fn remove<R: Runtime>(app: &AppHandle<R>) {
    let state = app.state::<TrayState>();
    if state.active.swap(false, Ordering::SeqCst) {
        show_window(app);
        drop(app.remove_tray_by_id(TRAY_ID));
    }
}

/// Installs or removes the icon to match the preference and what the desktop offers.
fn apply<R: Runtime>(app: &AppHandle<R>, keep_in_tray: bool) {
    if keep_in_tray && available() {
        // A failure leaves the application without an icon: closing stops it.
        let _ = install(app);
    } else {
        remove(app);
    }
}

/// The vaults as the icon shows them, from the state of each core; and whether the active
/// vault is open.
fn lines(state: &AppState) -> (Vec<VaultLine>, bool) {
    let Ok(overview) = state.vaults() else {
        return (Vec::new(), false);
    };
    let active_open = overview
        .vaults()
        .iter()
        .any(|v| v.is_active() && v.state() == "unlocked");
    let lines = overview
        .vaults()
        .iter()
        .map(|v| VaultLine {
            id: v.id().to_owned(),
            alias: v.alias().to_owned(),
            state: v.state(),
        })
        .collect();
    (lines, active_open)
}

/// At start: loads the preferences, installs the icon if they ask for it, and starts the
/// thread that asks every core whether the window was called for.
pub fn start<R: Runtime>(app: &AppHandle<R>) {
    if let Ok(dir) = app.path().app_config_dir() {
        *guard(&app.state::<AppState>().prefs) = PrefsStore::load(&dir);
    }
    let keep_in_tray = guard(&app.state::<AppState>().prefs).get().keep_in_tray;
    apply(app, keep_in_tray);
    let app = app.clone();
    let _ = std::thread::Builder::new()
        .name("window-call".into())
        .spawn(move || loop {
            std::thread::sleep(POLL);
            let state = app.state::<AppState>();
            let called = state.poll_all();
            let (vaults, active_open) = lines(&state);
            // This process's clipboard copy does not outlive the open vault it came from.
            if !active_open {
                state.forget();
            }
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || {
                refresh(&handle, vaults);
                if called {
                    show_window(&handle);
                }
            });
        });
}

/// What the settings screen shows of the local preferences.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct PreferencesDto {
    keep_in_tray: bool,
    /// Whether this desktop has a notification area.
    tray_available: bool,
}

/// The local preferences.
#[tauri::command(async, rename_all = "snake_case")]
pub fn get_preferences(state: State<'_>) -> PreferencesDto {
    PreferencesDto {
        keep_in_tray: guard(&state.prefs).get().keep_in_tray,
        tray_available: available(),
    }
}

/// Changes the local preferences; the icon follows at once.
///
/// # Errors
/// [`DesktopError::Invalid`] if the file cannot be written.
#[tauri::command(async, rename_all = "snake_case")]
pub fn set_preferences<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_>,
    keep_in_tray: bool,
) -> Result<PreferencesDto, DesktopError> {
    {
        let mut store = guard(&state.prefs);
        let prefs = Preferences {
            keep_in_tray,
            ..store.get()
        };
        store.set(prefs)?;
    }
    let handle = app.clone();
    app.run_on_main_thread(move || apply(&handle, keep_in_tray))
        .map_err(|_| {
            DesktopError::Invalid("La zone de notification n'a pas pu être mise à jour.")
        })?;
    Ok(PreferencesDto {
        keep_in_tray,
        tray_available: available(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(id: &str, alias: &str, state: &'static str) -> VaultLine {
        VaultLine {
            id: id.to_owned(),
            alias: alias.to_owned(),
            state,
        }
    }

    fn labels(vaults: &[VaultLine]) -> Vec<String> {
        menu_entries(vaults).into_iter().map(|(_, l)| l).collect()
    }

    /// One vault, or none: the three fixed entries of ADR 0071, and no alias anywhere.
    #[test]
    fn a_single_vault_keeps_the_three_fixed_entries() {
        for vaults in [vec![], vec![line("aa", "Client secret", "unlocked")]] {
            assert_eq!(
                labels(&vaults),
                ["Ouvrir Hirzla", "Verrouiller", "Quitter"],
                "{vaults:?}"
            );
        }
        assert_eq!(Shown::of(&[]), Shown::Unknown);
        assert_eq!(
            Shown::of(&[line("aa", "x", "unlocked")]),
            Shown::Open { several: false }
        );
        assert_eq!(
            Shown::of(&[line("aa", "x", "locked")]),
            Shown::Locked { several: false }
        );
        assert_eq!(Shown::of(&[line("aa", "x", "absent")]), Shown::Unknown);
        assert_eq!(Shown::of(&[line("aa", "x", "stopped")]), Shown::Unknown);
    }

    /// Several vaults (`docs/api-locale.md` § 25.10): one line per vault with its alias and
    /// its state, each with the identifier of its vault, and « Tout verrouiller ».
    #[test]
    fn several_vaults_have_one_line_each() {
        let vaults = [
            line("aa", "perso", "unlocked"),
            line("bb", "Client X", "locked"),
            line("cc", "société", "busy"),
            line("dd", "ancien", "stopped"),
            line("ee", "perdu", "absent"),
            line("ff", "autre", "unreachable"),
        ];
        let entries = menu_entries(&vaults);
        assert_eq!(
            entries.iter().map(|(_, l)| l.as_str()).collect::<Vec<_>>(),
            [
                "Ouvrir Hirzla",
                "perso : ouvert",
                "Client X : verrouillé",
                "société : ne répond pas",
                "ancien : noyau arrêté",
                "perdu : fichier absent",
                "autre : injoignable",
                "Tout verrouiller",
                "Quitter"
            ]
        );
        assert_eq!(entries[1].0, "vault:aa");
        assert_eq!(entries[2].0, "vault:bb");
        // One open vault is enough for the coloured icon; none open, the grey one.
        assert_eq!(Shown::of(&vaults), Shown::Open { several: true });
        assert_eq!(Shown::of(&vaults[1..]), Shown::Locked { several: true });
        assert!(Shown::of(&vaults).is_open());
        assert!(!Shown::of(&vaults[1..]).is_open());
    }

    /// The tooltip is one of five fixed texts: it names no vault.
    #[test]
    fn tooltips_are_fixed_texts() {
        let all = [
            Shown::Unknown,
            Shown::Locked { several: false },
            Shown::Locked { several: true },
            Shown::Open { several: false },
            Shown::Open { several: true },
        ];
        let texts: Vec<&str> = all.iter().map(|s| s.tooltip()).collect();
        assert_eq!(
            texts,
            [
                "Hirzla",
                "Hirzla : coffre verrouillé",
                "Hirzla : coffres verrouillés",
                "Hirzla : coffre ouvert",
                "Hirzla : un coffre au moins est ouvert"
            ]
        );
    }

    #[test]
    fn greyed_icon_keeps_size_and_transparency() {
        let rgba = [255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 0, 10, 10, 10, 7];
        let grey = greyed(&rgba);
        assert_eq!(grey.len(), rgba.len());
        for (before, after) in rgba.chunks(4).zip(grey.chunks(4)) {
            assert_eq!(after[0], after[1]);
            assert_eq!(after[1], after[2]);
            assert_eq!(after[3], before[3]);
        }
        assert_eq!(&grey[..4], &[76, 76, 76, 255]);
        assert_eq!(&grey[12..], &[10, 10, 10, 7]);
    }

    #[test]
    fn closing_stops_the_application_without_an_icon() {
        assert!(!TrayState::default().is_active());
    }
}
