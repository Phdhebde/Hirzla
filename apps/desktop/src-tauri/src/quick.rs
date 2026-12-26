//! Quick search (ADR 0105): a system shortcut that shows the window in a small format, on a
//! search field, and gives the focus back once a secret is copied.
//!
//! It is the same window and the same web view, resized: this module tells the page which
//! format it has. The shortcut is registered here and nowhere else, through `global-hotkey`; the web
//! view can only name a combination, which [`Combo::parse`] checks. The shortcut opens no
//! vault, and this module never sees a secret.

use std::cell::RefCell;
use std::fmt;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use hirzla_keystore::platform::{foreground_window, TargetWindow};
use tauri::ipc::Channel;
use tauri::{
    AppHandle, LogicalSize, Manager, PhysicalPosition, PhysicalSize, Runtime, WebviewWindow,
};

use crate::commands::AppState;
use crate::error::DesktopError;
use crate::tray;

/// Size of the small format, in logical pixels.
pub const SMALL: (f64, f64) = (800.0, 492.0);
/// Size of the usual format, as in `tauri.conf.json`.
pub const LARGE: (f64, f64) = (1280.0, 800.0);
/// Smallest size of the usual format, as in `tauri.conf.json`.
pub const LARGE_MIN: (f64, f64) = (960.0, 600.0);
/// Under X11 the grabbed key takes the focus away just before the shortcut arrives: a window
/// hidden that recently was hidden by this very press.
const SAME_PRESS: Duration = Duration::from_millis(250);

// -----------------------------------------------------------------------------------------
// The combination
// -----------------------------------------------------------------------------------------

/// A combination this module accepts to register, written `Ctrl+Alt+Shift+Meta+KeyK`: the
/// modifiers in this order, then one key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Combo {
    mods: Modifiers,
    key: Code,
}

/// The modifiers, in the order they are written.
const MODIFIERS: [(&str, Modifiers); 4] = [
    ("Ctrl", Modifiers::CONTROL),
    ("Alt", Modifiers::ALT),
    ("Shift", Modifiers::SHIFT),
    ("Meta", Modifiers::META),
];

/// The keys that may end a combination: Space, the digits and the letters. Media keys are
/// left out on purpose: under macOS they would need a filter on every key pressed.
const KEYS: [Code; 37] = [
    Code::Space,
    Code::Digit0,
    Code::Digit1,
    Code::Digit2,
    Code::Digit3,
    Code::Digit4,
    Code::Digit5,
    Code::Digit6,
    Code::Digit7,
    Code::Digit8,
    Code::Digit9,
    Code::KeyA,
    Code::KeyB,
    Code::KeyC,
    Code::KeyD,
    Code::KeyE,
    Code::KeyF,
    Code::KeyG,
    Code::KeyH,
    Code::KeyI,
    Code::KeyJ,
    Code::KeyK,
    Code::KeyL,
    Code::KeyM,
    Code::KeyN,
    Code::KeyO,
    Code::KeyP,
    Code::KeyQ,
    Code::KeyR,
    Code::KeyS,
    Code::KeyT,
    Code::KeyU,
    Code::KeyV,
    Code::KeyW,
    Code::KeyX,
    Code::KeyY,
    Code::KeyZ,
];

/// The systems whose keyboards differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Os {
    Mac,
    Windows,
    Other,
}

const OS: Os = if cfg!(target_os = "macos") {
    Os::Mac
} else if cfg!(windows) {
    Os::Windows
} else {
    Os::Other
};

impl Combo {
    /// The combination offered: Option Shift Space, or Alt Shift Space.
    pub const DEFAULT: &'static str = "Alt+Shift+Space";

    /// Reads a combination; `None` when it is not one that may be registered on this system.
    #[must_use]
    pub fn parse(text: &str) -> Option<Combo> {
        Combo::parse_on(text, OS)
    }

    fn parse_on(text: &str, os: Os) -> Option<Combo> {
        let mut parts: Vec<&str> = text.split('+').collect();
        let key = parts.pop()?;
        let key = KEYS.into_iter().find(|k| k.to_string() == key)?;
        let mut mods = Modifiers::empty();
        for part in parts {
            mods |= MODIFIERS.iter().find(|(name, _)| *name == part)?.1;
        }
        let combo = Combo { mods, key };
        // One way to write each combination: no modifier twice, nor in another order.
        if combo.to_string() != text {
            return None;
        }
        // Two modifiers: one alone, or none, would take a key used to type or by most
        // applications. Two always include Ctrl, Alt or Command.
        if MODIFIERS.iter().filter(|(_, m)| mods.contains(*m)).count() < 2 {
            return None;
        }
        match os {
            // Ctrl+Alt is AltGr, which writes characters.
            Os::Windows if mods.contains(Modifiers::CONTROL | Modifiers::ALT) => None,
            // The Windows key belongs to the system.
            Os::Windows | Os::Other if mods.contains(Modifiers::META) => None,
            _ => Some(combo),
        }
    }

    fn hotkey(self) -> HotKey {
        HotKey::new(Some(self.mods), self.key)
    }
}

impl fmt::Display for Combo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (name, m) in MODIFIERS {
            if self.mods.contains(m) {
                write!(f, "{name}+")?;
            }
        }
        write!(f, "{}", self.key)
    }
}

/// Whether this session lets an application listen to a system shortcut. Wayland does not.
#[must_use]
pub fn available() -> bool {
    if cfg!(any(target_os = "macos", windows)) {
        return true;
    }
    let set = |name| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    x11_session(
        set("DISPLAY"),
        set("WAYLAND_DISPLAY"),
        std::env::var("XDG_SESSION_TYPE").ok().as_deref(),
    )
}

/// An X11 session, and not the X11 server a Wayland session keeps for older applications: a
/// shortcut registered there would only work while such an application has the focus.
fn x11_session(display: bool, wayland: bool, kind: Option<&str>) -> bool {
    display && !wayland && kind != Some("wayland")
}

// -----------------------------------------------------------------------------------------
// The system listener
// -----------------------------------------------------------------------------------------

struct Listener {
    manager: GlobalHotKeyManager,
    current: Option<Combo>,
}

thread_local! {
    /// Lives on the main thread, where the system delivers the shortcut (its Windows
    /// handle must not leave that thread).
    static LISTENER: RefCell<Option<Listener>> = const { RefCell::new(None) };
}

/// Registers `combo` in place of the one before, or only removes that one. Must run on the
/// main thread. On a refusal by the system, the one before stays.
fn listen<R: Runtime>(app: &AppHandle<R>, combo: Option<Combo>) -> Result<(), DesktopError> {
    let refused = || DesktopError::Invalid("invalid.shortcut_refused");
    LISTENER.with_borrow_mut(|slot| -> Result<(), DesktopError> {
        if slot.is_none() {
            if combo.is_none() {
                return Ok(());
            }
            let manager = GlobalHotKeyManager::new().map_err(|_| refused())?;
            let app = app.clone();
            GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
                if event.state == HotKeyState::Pressed {
                    let handle = app.clone();
                    let _ = app.run_on_main_thread(move || on_press(&handle));
                }
            }));
            *slot = Some(Listener {
                manager,
                current: None,
            });
        }
        let Some(listener) = slot.as_mut() else {
            return Ok(());
        };
        if listener.current == combo {
            return Ok(());
        }
        if let Some(new) = combo {
            listener
                .manager
                .register(new.hotkey())
                .map_err(|_| refused())?;
        }
        if let Some(old) = listener.current.take() {
            let _ = listener.manager.unregister(old.hotkey());
        }
        listener.current = combo;
        Ok(())
    })?;
    guard(&app.state::<Quick>().inner).registered = combo;
    Ok(())
}

/// Removes the shortcut, when the application stops. Must run on the main thread.
pub fn stop<R: Runtime>(app: &AppHandle<R>) {
    let _ = listen(app, None);
    LISTENER.with_borrow_mut(|slot| *slot = None);
}

/// At start: registers the combination kept in the preferences. A refusal by the system is
/// shown in the settings. Must run on the main thread.
pub fn start<R: Runtime>(app: &AppHandle<R>, combo: Option<&str>) {
    if available() {
        if let Some(combo) = combo.and_then(Combo::parse) {
            let _ = listen(app, Some(combo));
        }
    }
}

/// Changes the shortcut, from a command (never the main thread, which it waits for):
/// `None` turns it off.
///
/// # Errors
/// [`DesktopError::Invalid`] if the combination is not accepted, if this session has no
/// system shortcut, or if the system refuses it; the one before then stays.
pub fn change<R: Runtime>(app: &AppHandle<R>, combo: Option<&str>) -> Result<(), DesktopError> {
    let combo = match combo {
        None => None,
        Some(text) => {
            if !available() {
                return Err(DesktopError::Invalid("invalid.shortcut_refused"));
            }
            Some(Combo::parse(text).ok_or(DesktopError::Invalid("invalid.shortcut"))?)
        }
    };
    let (done, wait) = std::sync::mpsc::channel();
    let handle = app.clone();
    app.run_on_main_thread(move || {
        let _ = done.send(listen(&handle, combo));
    })
    .map_err(|_| DesktopError::Invalid("invalid.shortcut_refused"))?;
    wait.recv()
        .unwrap_or(Err(DesktopError::Invalid("invalid.shortcut_refused")))
}

// -----------------------------------------------------------------------------------------
// The two formats of the window
// -----------------------------------------------------------------------------------------

/// What a press of the shortcut does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Press {
    /// The usual window is in use: to the front, as it is.
    Front,
    /// The usual window is open behind another application, or on another desktop: the small
    /// format takes its place, unless the page says that something is being written there.
    Ask,
    /// Nothing is shown: the small format.
    Open,
    /// The small format is shown: it goes.
    Hide,
    Nothing,
}

/// Top left corner and size of a window.
type Place = (PhysicalPosition<i32>, PhysicalSize<u32>);

/// Where the usual window was, to put it back.
#[derive(Debug, Clone, Copy)]
struct Before {
    /// Unknown for a window that was minimized: the usual size, at the centre.
    place: Option<Place>,
    maximized: bool,
}

struct Inner {
    /// The window is shown, in front or behind others, or minimized.
    visible: bool,
    /// The window has the small format; what it was before.
    small: Option<Before>,
    /// The small window received the focus since it was shown.
    focused: bool,
    /// Requests of the system under way (Windows Hello, Touch ID, security key): they take
    /// the focus and give it back.
    prompts: u32,
    /// When the usual window lost the focus, or the small one was hidden for that.
    blurred: Option<Instant>,
    /// The page was asked whether the small format may take the place of the usual window.
    asked: bool,
    /// The usual window is on its way out, or to the small format.
    moving: bool,
    /// The window is leaving full screen.
    leaving: Option<Leaving>,
    /// The window that had the keyboard when the shortcut was pressed: the one to type into
    /// (ADR 0072). Its name and its number, never what it holds; forgotten with the search.
    before: Option<TargetWindow>,
    /// The small window is away while keys are typed into that one.
    typing: bool,
    /// The combination registered.
    registered: Option<Combo>,
    /// Where the page listens.
    page: Option<Channel<QuickEvent>>,
    /// The usual frame was just given back, for a window that was there.
    #[cfg(target_os = "macos")]
    reframe: Option<(Instant, Place)>,
}

impl Default for Inner {
    fn default() -> Inner {
        Inner {
            // The window is shown at start (`tauri.conf.json`).
            visible: true,
            small: None,
            focused: false,
            prompts: 0,
            blurred: None,
            asked: false,
            moving: false,
            leaving: None,
            before: None,
            typing: false,
            registered: None,
            page: None,
            #[cfg(target_os = "macos")]
            reframe: None,
        }
    }
}

impl Inner {
    fn press(&self, now: Instant) -> Press {
        match (self.visible, self.small.is_some()) {
            _ if self.moving || self.typing => Press::Nothing,
            (true, false) if self.focused || self.prompts > 0 || self.just_blurred(now) => {
                Press::Front
            }
            (true, false) => Press::Ask,
            (true, true) if self.prompts > 0 => Press::Nothing,
            (true, true) => Press::Hide,
            (false, _) if self.just_blurred(now) => Press::Nothing,
            (false, _) => Press::Open,
        }
    }

    fn just_blurred(&self, now: Instant) -> bool {
        self.blurred
            .is_some_and(|at| now.saturating_duration_since(at) < SAME_PRESS)
    }

    /// The window lost the focus. Returns whether it must go.
    fn blur(&mut self) -> bool {
        let had = std::mem::take(&mut self.focused);
        had && self.visible && self.small.is_some() && self.prompts == 0
    }

    fn small_shown(&self) -> bool {
        self.visible && self.small.is_some()
    }
}

/// State of the quick search.
#[derive(Default)]
pub struct Quick {
    inner: Mutex<Inner>,
    /// One change of the preferences at a time: the shortcut registered and the one written
    /// must be the same. Never taken by the main thread.
    changes: Mutex<()>,
}

impl Quick {
    /// Holds back any other change of the shortcut while it lives.
    pub(crate) fn changing(&self) -> MutexGuard<'_, ()> {
        self.changes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The combination registered with the system, if any.
    #[must_use]
    pub fn registered(&self) -> Option<String> {
        guard(&self.inner).registered.map(|c| c.to_string())
    }
}

fn guard(m: &Mutex<Inner>) -> MutexGuard<'_, Inner> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the page is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QuickEvent {
    /// The shortcut was received while the usual window was shown.
    Pressed,
    /// The shortcut was received while the usual window was open but not in use: may the small
    /// one take its place?
    Asked,
    /// The window has the small format now.
    Small,
    /// The window has the usual format again.
    Large,
}

/// What the page of the small window may ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuickAction {
    /// Hide it, and give the focus back.
    Hide,
    /// The usual format, without leaving the page.
    Expand,
    /// Answers [`QuickEvent::Asked`]: nothing would be lost.
    Free,
    /// Answers [`QuickEvent::Asked`]: something is being written.
    Busy,
}

fn window<R: Runtime>(app: &AppHandle<R>) -> Option<WebviewWindow<R>> {
    app.get_webview_window(tray::WINDOW)
}

/// Whether the window is in full screen, or not known to have left it.
fn in_full_screen<R: Runtime>(app: &AppHandle<R>) -> bool {
    guard(&app.state::<Quick>().inner).leaving.is_some()
        || window(app).is_some_and(|w| w.is_fullscreen().unwrap_or(false))
}

fn on_press<R: Runtime>(app: &AppHandle<R>) {
    let press = guard(&app.state::<Quick>().inner).press(Instant::now());
    if matches!(press, Press::Open | Press::Ask) {
        let before = foreground_window().ok().filter(|w| !w.is_own());
        guard(&app.state::<Quick>().inner).before = before;
    }
    match press {
        Press::Front => {
            tray::show_window(app);
            tell(app, QuickEvent::Pressed);
        }
        Press::Ask if app.state::<tray::TrayState>().is_active() => ask(app),
        // Without the icon, closing the usual window would stop the application.
        Press::Ask => tray::show_window(app),
        // A window hidden in full screen cannot take another size: the usual one comes back.
        Press::Open if in_full_screen(app) => {
            tray::show_window(app);
        }
        Press::Open => open_small(app),
        Press::Hide => hide_small(app),
        Press::Nothing => {}
    }
}

/// Asks the page whether its window may close for the small format. Without an answer, the
/// usual window comes to the front.
fn ask<R: Runtime>(app: &AppHandle<R>) {
    guard(&app.state::<Quick>().inner).asked = true;
    tell(app, QuickEvent::Asked);
    later(app, ANSWER, |app| answer(app, false));
}

/// Runs `then` on the main thread after `wait`.
fn later<R: Runtime>(
    app: &AppHandle<R>,
    wait: Duration,
    then: impl FnOnce(&AppHandle<R>) + Send + 'static,
) {
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(wait);
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || then(&handle));
    });
}

/// The answer to [`ask`], once.
fn answer<R: Runtime>(app: &AppHandle<R>, free: bool) {
    if !std::mem::take(&mut guard(&app.state::<Quick>().inner).asked) {
        return;
    }
    if !free {
        tray::show_window(app);
        return;
    }
    out_of_full_screen(app, |app| {
        guard(&app.state::<Quick>().inner).moving = true;
        app.state::<AppState>().forget_all_but_the_copy();
        tray::hide_window(app);
        later(app, SETTLE, |app| {
            guard(&app.state::<Quick>().inner).moving = false;
            open_small(app);
        });
    });
}

/// The way out of full screen, which macOS animates. Its frame must not be changed meanwhile:
/// macOS stops the application for that. The window system says at once that the window is no
/// longer in full screen; only the sizes it reports tell the end.
#[derive(Debug, Clone, Copy)]
struct Leaving {
    /// The size in full screen, then the last one reported.
    size: Option<PhysicalSize<u32>>,
    /// When it took another size.
    changed: Option<Instant>,
    /// The same size was reported again, which macOS does when it has finished.
    done: bool,
}

impl Leaving {
    fn resized(&mut self, size: PhysicalSize<u32>, now: Instant) {
        if self.size == Some(size) {
            self.done |= self.changed.is_some();
        } else {
            self.size = Some(size);
            self.changed = Some(now);
        }
    }

    fn over(&self, now: Instant) -> bool {
        self.done
            || self
                .changed
                .is_some_and(|at| now.saturating_duration_since(at) >= STILL)
    }
}

/// Runs `then` once the window has left full screen, at once if it was not there. If it does
/// not leave, nothing more happens to it.
pub(crate) fn out_of_full_screen<R: Runtime>(
    app: &AppHandle<R>,
    then: impl FnOnce(&AppHandle<R>) + Send + 'static,
) {
    fn wait<R: Runtime>(
        app: &AppHandle<R>,
        tries: u32,
        then: impl FnOnce(&AppHandle<R>) + Send + 'static,
    ) {
        {
            let quick = app.state::<Quick>();
            let mut inner = guard(&quick.inner);
            if inner.leaving.is_none_or(|way| way.over(Instant::now())) {
                inner.leaving = None;
                inner.moving = false;
                drop(inner);
                then(app);
                return;
            }
            if tries == 0 {
                inner.moving = false;
                return;
            }
        }
        later(app, Duration::from_millis(50), move |app| {
            wait(app, tries - 1, then);
        });
    }
    if let Some(w) = window(app).filter(|w| w.is_fullscreen().unwrap_or(false)) {
        let size = w.inner_size().ok();
        {
            let quick = app.state::<Quick>();
            let mut inner = guard(&quick.inner);
            inner.moving = true;
            inner.leaving = Some(Leaving {
                size,
                changed: None,
                done: false,
            });
        }
        let _ = w.set_fullscreen(false);
    }
    wait(app, 80, then);
}

/// Without a new size for that long, the window is taken to have left full screen.
const STILL: Duration = Duration::from_millis(700);
/// Time left to the page to answer [`ask`].
const ANSWER: Duration = Duration::from_millis(400);
/// Time between the usual window going and the small one coming: the page is read again, and
/// macOS learns that Hirzla left the Dock.
const SETTLE: Duration = Duration::from_millis(250);

fn tell<R: Runtime>(app: &AppHandle<R>, event: QuickEvent) {
    let page = guard(&app.state::<Quick>().inner).page.clone();
    if let Some(page) = page {
        let _ = page.send(event);
    }
}

/// A rectangle, in the unit its caller places windows with.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Area {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl Area {
    fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    /// Where a window of `w` by `h` starts to be at the centre; never above or left of the
    /// area, however small it is.
    fn centre(&self, w: f64, h: f64) -> (f64, f64) {
        (
            self.x + ((self.w - w) / 2.0).max(0.0),
            self.y + ((self.h - h) / 2.0).max(0.0),
        )
    }
}

/// Puts the small window at the centre of the screen where the pointer is. macOS places
/// windows in points, common to every screen; the others in pixels.
fn place<R: Runtime>(app: &AppHandle<R>, w: &WebviewWindow<R>) {
    let points = cfg!(target_os = "macos");
    let Ok(screens) = app.available_monitors() else {
        return;
    };
    let primary = app.primary_monitor().ok().flatten();
    let pointer = app.cursor_position().ok().map(|p| {
        // The pointer comes in pixels of the main screen.
        let k = match &primary {
            Some(m) if points => m.scale_factor(),
            _ => 1.0,
        };
        (p.x / k, p.y / k)
    });
    let areas = |m: &tauri::Monitor| {
        let k = if points { m.scale_factor() } else { 1.0 };
        let area = |x: i32, y: i32, w: u32, h: u32| Area {
            x: f64::from(x) / k,
            y: f64::from(y) / k,
            w: f64::from(w) / k,
            h: f64::from(h) / k,
        };
        let (p, s, work) = (m.position(), m.size(), m.work_area());
        (
            area(p.x, p.y, s.width, s.height),
            area(
                work.position.x,
                work.position.y,
                work.size.width,
                work.size.height,
            ),
        )
    };
    let under = pointer.and_then(|(x, y)| screens.iter().find(|m| areas(m).0.contains(x, y)));
    let Some(screen) = under.or(primary.as_ref()).or(screens.first()) else {
        return;
    };
    let k = if points { 1.0 } else { screen.scale_factor() };
    let (x, y) = areas(screen).1.centre(SMALL.0 * k, SMALL.1 * k);
    let _ = if points {
        w.set_position(tauri::LogicalPosition::new(x, y))
    } else {
        w.set_position(tauri::PhysicalPosition::new(x, y))
    };
}

/// Gives the hidden window its small shape, and remembers the usual one.
fn shrink<R: Runtime>(app: &AppHandle<R>, w: &WebviewWindow<R>) {
    let quick = app.state::<Quick>();
    if guard(&quick.inner).small.is_some() {
        return;
    }
    let place = match (w.is_minimized(), w.outer_position(), w.inner_size()) {
        (Ok(false), Ok(position), Ok(size)) if size.width > 0 => Some((position, size)),
        _ => None,
    };
    let before = Before {
        place,
        maximized: w.is_maximized().unwrap_or(false),
    };
    if before.maximized {
        let _ = w.unmaximize();
    }
    guard(&quick.inner).small = Some(before);
    let _ = w.set_decorations(false);
    let _ = w.set_shadow(true);
    // On the desktop in front, rather than taking the user to the one where it was.
    let _ = w.set_visible_on_all_workspaces(true);
    resize(w);
    tell(app, QuickEvent::Small);
}

fn resize<R: Runtime>(w: &WebviewWindow<R>) {
    let size = LogicalSize::new(SMALL.0, SMALL.1);
    let _ = w.set_min_size(Some(size));
    let _ = w.set_size(size);
    let _ = w.set_max_size(Some(size));
}

/// Shows the window in the small format. It takes its shape while hidden: nothing moves on
/// screen.
fn open_small<R: Runtime>(app: &AppHandle<R>) {
    let Some(w) = window(app) else {
        return;
    };
    shrink(app, &w);
    // First on its screen, whose scale its size then follows.
    place(app, &w);
    resize(&w);
    place(app, &w);
    {
        let quick = app.state::<Quick>();
        let mut inner = guard(&quick.inner);
        inner.visible = true;
        inner.focused = false;
        inner.blurred = None;
    }
    // macOS queues the shape and the place, but would show the window at once, where it was.
    #[cfg(target_os = "macos")]
    {
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(ONE_FRAME);
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || show_small(&handle));
        });
    }
    #[cfg(not(target_os = "macos"))]
    show_small(app);
}

/// Time left to macOS to apply what was asked of a hidden window.
#[cfg(target_os = "macos")]
const ONE_FRAME: Duration = Duration::from_millis(16);

/// Shows the small window, now in its shape, and gives it the keyboard.
fn show_small<R: Runtime>(app: &AppHandle<R>) {
    let shown = guard(&app.state::<Quick>().inner).small_shown();
    let Some(w) = window(app).filter(|_| shown) else {
        return;
    };
    // `hide_small` hides the whole application, which alone gives the focus back.
    #[cfg(target_os = "macos")]
    let _ = app.show();
    let _ = w.show();
    let _ = w.set_focus();
    // X11 shows the window a little later, and refuses the keyboard to one not shown yet.
    #[cfg(target_os = "linux")]
    {
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || {
                let shown = guard(&handle.state::<Quick>().inner).small_shown();
                if let Some(w) = window(&handle).filter(|_| shown) {
                    let _ = w.set_focus();
                }
            });
        });
    }
}

/// Hides the small window, and gives the focus back to the application before. The clipboard
/// keeps the copy until its delay: without it there would be nothing to paste. All the rest
/// goes with the page.
fn hide_small<R: Runtime>(app: &AppHandle<R>) {
    {
        let quick = app.state::<Quick>();
        let mut inner = guard(&quick.inner);
        if !inner.small_shown() {
            return;
        }
        inner.visible = false;
        inner.focused = false;
        inner.before = None;
    }
    app.state::<AppState>().forget_all_but_the_copy();
    if let Some(w) = window(app) {
        raise(&w);
        let _ = w.hide();
        // Hiding the window alone would leave Hirzla the active application, without a
        // window, and the next keys would go nowhere.
        #[cfg(target_os = "macos")]
        let _ = app.hide();
        let _ = w.reload();
    }
}

/// Whether the small window is shown.
pub(crate) fn is_small<R: Runtime>(app: &AppHandle<R>) -> bool {
    guard(&app.state::<Quick>().inner).small_shown()
}

/// The window that had the keyboard when the shortcut was pressed.
pub(crate) fn window_before<R: Runtime>(app: &AppHandle<R>) -> Option<TargetWindow> {
    guard(&app.state::<Quick>().inner).before.clone()
}

/// The small window goes for the time of the typing, and keeps its page: it may have to say
/// that nothing was typed. `false` if it is not shown.
pub(crate) fn step_aside<R: Runtime>(app: &AppHandle<R>) -> bool {
    {
        let quick = app.state::<Quick>();
        let mut inner = guard(&quick.inner);
        if !inner.small_shown() {
            return false;
        }
        inner.visible = false;
        inner.focused = false;
        inner.typing = true;
    }
    if let Some(w) = window(app) {
        let _ = w.hide();
        #[cfg(target_os = "macos")]
        let _ = app.hide();
    }
    true
}

/// The small window comes back after [`step_aside`]. `false` if it had not gone.
pub(crate) fn come_back<R: Runtime>(app: &AppHandle<R>) -> bool {
    {
        let quick = app.state::<Quick>();
        let mut inner = guard(&quick.inner);
        if !std::mem::take(&mut inner.typing) {
            return inner.small_shown();
        }
        inner.visible = true;
    }
    show_small(app);
    true
}

/// The keys were typed: what was searched is forgotten, as when the small window goes.
pub(crate) fn typed<R: Runtime>(app: &AppHandle<R>) {
    {
        let quick = app.state::<Quick>();
        let mut inner = guard(&quick.inner);
        if !std::mem::take(&mut inner.typing) {
            return;
        }
        inner.before = None;
    }
    app.state::<AppState>().forget_all_but_the_copy();
    if let Some(w) = window(app) {
        let _ = w.reload();
    }
}

/// Before a window is hidden: left minimized, it could not be shown again nor say its place.
pub(crate) fn raise<R: Runtime>(w: &WebviewWindow<R>) {
    if w.is_minimized().unwrap_or(false) {
        let _ = w.unminimize();
    }
}

/// Gives the window its usual format back, if it has the small one.
fn restore<R: Runtime>(app: &AppHandle<R>, w: &WebviewWindow<R>) {
    let Some(before) = guard(&app.state::<Quick>().inner).small.take() else {
        return;
    };
    #[cfg(target_os = "macos")]
    {
        let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
        if !before.maximized {
            guard(&app.state::<Quick>().inner).reframe =
                before.place.map(|place| (Instant::now(), place));
        }
    }
    let _ = w.set_visible_on_all_workspaces(false);
    let _ = w.set_max_size(None::<LogicalSize<f64>>);
    let _ = w.set_decorations(true);
    if let Some((position, size)) = before.place {
        let _ = w.set_position(position);
        let _ = w.set_size(size);
    } else {
        let _ = w.set_size(LogicalSize::new(LARGE.0, LARGE.1));
        let _ = w.center();
    }
    let _ = w.set_min_size(Some(LogicalSize::new(LARGE_MIN.0, LARGE_MIN.1)));
    if before.maximized {
        let _ = w.maximize();
    }
    tell(app, QuickEvent::Large);
}

/// Shows the window in its usual format: the icon, the dock, a second start, « Ouvrir
/// Hirzla ».
pub(crate) fn show_large<R: Runtime>(app: &AppHandle<R>) {
    if let Some(w) = window(app) {
        restore(app, &w);
        guard(&app.state::<Quick>().inner).visible = true;
        #[cfg(target_os = "macos")]
        let _ = app.show();
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// The usual window was closed and is hidden.
///
/// With a shortcut, it takes its small shape now: its page is read again next, and must not
/// hold the list of secrets when the small window appears. Under macOS, Hirzla also leaves the
/// Dock until the usual window comes back. Without both, or if they waited for the shortcut,
/// macOS would leave the application in full screen in front to show the small window on
/// another desktop.
pub(crate) fn hidden<R: Runtime>(app: &AppHandle<R>) {
    guard(&app.state::<Quick>().inner).visible = false;
    if app.state::<Quick>().registered().is_some() {
        if let Some(w) = window(app).filter(|_| !in_full_screen(app)) {
            #[cfg(target_os = "macos")]
            let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            shrink(app, &w);
        }
    }
}

/// On a request to close the window: `true` if it was the small one, which only goes.
pub(crate) fn on_close_requested<R: Runtime>(app: &AppHandle<R>) -> bool {
    let small = guard(&app.state::<Quick>().inner).small_shown();
    if small {
        hide_small(app);
    }
    small
}

/// The window received or lost the focus.
pub fn on_focus<R: Runtime>(app: &AppHandle<R>, focused: bool) {
    let quick = app.state::<Quick>();
    if focused {
        guard(&quick.inner).focused = true;
        return;
    }
    let goes = {
        let mut inner = guard(&quick.inner);
        let goes = inner.blur();
        if goes || inner.small.is_none() {
            inner.blurred = Some(Instant::now());
        }
        goes
    };
    if goes {
        hide_small(app);
    }
}

/// How long after [`restore`] a change of size may still come from it.
#[cfg(target_os = "macos")]
const REFRAMING: Duration = Duration::from_secs(1);

/// The window took another size. Under macOS, removing or giving back the frame hands the
/// keyboard to the window itself, and the page then receives no key; that change is queued by
/// the window system, always before the size that goes with it. So the page takes the keyboard
/// back here, and not where the frame is changed. The frame given back also lacks the setting
/// that lets the page reach under the title bar: the window would grow by that bar each time.
pub fn on_resized<R: Runtime>(app: &AppHandle<R>, size: PhysicalSize<u32>) {
    if let Some(way) = &mut guard(&app.state::<Quick>().inner).leaving {
        way.resized(size, Instant::now());
    }
    #[cfg(target_os = "macos")]
    if let Some(w) = window(app) {
        let due = guard(&app.state::<Quick>().inner)
            .reframe
            .filter(|(since, _)| since.elapsed() < REFRAMING);
        if let Some((_, (position, size))) = due {
            let _ = w.set_title_bar_style(tauri::TitleBarStyle::Visible);
            if w.outer_size().is_ok_and(|now| now != size) {
                let _ = w.set_size(size);
            }
            let _ = w.set_position(position);
        }
        let page: &tauri::Webview<R> = w.as_ref();
        let _ = page.set_focus();
    }
}

/// While it lives, losing the focus does not hide the small window: the system asks for a
/// gesture in a window of its own.
pub(crate) struct Prompt<R: Runtime>(AppHandle<R>);

impl<R: Runtime> Prompt<R> {
    pub(crate) fn new(app: &AppHandle<R>) -> Prompt<R> {
        guard(&app.state::<Quick>().inner).prompts += 1;
        Prompt(app.clone())
    }
}

impl<R: Runtime> Drop for Prompt<R> {
    fn drop(&mut self) {
        let app = self.0.clone();
        // On the main thread, after the focus events the gesture left there.
        let _ = self.0.run_on_main_thread(move || {
            let small = {
                let quick = app.state::<Quick>();
                let mut inner = guard(&quick.inner);
                inner.prompts = inner.prompts.saturating_sub(1);
                inner.small_shown()
            };
            if small {
                if let Some(w) = window(&app) {
                    let _ = w.set_focus();
                }
            }
        });
    }
}

/// Where the page listens to the shortcut; the page before it, if any, no longer does.
/// Returns whether the window has the small format.
#[tauri::command(async, rename_all = "snake_case")]
pub fn quick_watch(quick: tauri::State<'_, Quick>, page: Channel<QuickEvent>) -> bool {
    let mut inner = guard(&quick.inner);
    inner.page = Some(page);
    inner.small.is_some()
}

/// What the page asks of its window. `Hide` and `Expand` have no effect on the usual one, and
/// an answer counts only for a question.
///
/// # Errors
/// [`DesktopError::Invalid`] if the window system does not answer.
#[tauri::command(async, rename_all = "snake_case")]
pub fn quick_window<R: Runtime>(
    app: AppHandle<R>,
    action: QuickAction,
) -> Result<(), DesktopError> {
    let handle = app.clone();
    app.run_on_main_thread(move || match action {
        QuickAction::Hide => hide_small(&handle),
        QuickAction::Free => answer(&handle, true),
        QuickAction::Busy => answer(&handle, false),
        QuickAction::Expand => {
            let small = guard(&handle.state::<Quick>().inner).small_shown();
            if small {
                show_large(&handle);
            }
        }
    })
    .map_err(|_| DesktopError::Invalid("invalid.window"))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    /// ADR 0105 § 1: two modifiers and a letter, a digit or Space.
    #[test]
    fn combinations_accepted_are_read_back_as_written() {
        for ok in [
            Combo::DEFAULT,
            "Alt+Shift+KeyH",
            "Ctrl+Shift+Digit7",
            "Ctrl+Shift+KeyZ",
        ] {
            for os in [Os::Mac, Os::Windows, Os::Other] {
                assert_eq!(Combo::parse_on(ok, os).unwrap().to_string(), ok);
            }
        }
        for mac in ["Shift+Meta+KeyK", "Ctrl+Alt+Shift+Meta+Space"] {
            assert!(Combo::parse_on(mac, Os::Mac).is_some());
            assert!(Combo::parse_on(mac, Os::Windows).is_none());
            assert!(Combo::parse_on(mac, Os::Other).is_none());
        }
        // Every key accepted has one name, which reads back.
        for key in KEYS {
            assert!(Combo::parse_on(&format!("Alt+Shift+{key}"), Os::Other).is_some());
        }
    }

    #[test]
    fn combinations_that_type_or_need_more_rights_are_refused() {
        for bad in [
            "",
            "+",
            "Space",
            "KeyA",
            "Shift+KeyA",
            "Alt+Space",
            "Ctrl+KeyC",
            "Meta+Space",
            "Alt+Shift",
            "Alt+Shift+",
            // Media and function keys.
            "Alt+Shift+MediaPlayPause",
            "Ctrl+Shift+AudioVolumeUp",
            "Alt+Shift+F5",
            "Alt+Shift+Enter",
            "Alt+Shift+Escape",
            "Alt+Shift+Numpad1",
            // One way to write each: order, case, repeats, spaces.
            "Shift+Alt+Space",
            "Alt+Alt+Space",
            "alt+shift+Space",
            "Alt+Shift+space",
            " Alt+Shift+Space",
            "Alt+Shift+Space+Space",
            "Alt+Shift+KeyA+KeyB",
            "Fn+Alt+KeyA",
        ] {
            for os in [Os::Mac, Os::Windows, Os::Other] {
                assert!(Combo::parse_on(bad, os).is_none(), "{bad}");
            }
        }
    }

    /// `Ctrl+Alt` is AltGr under Windows: it would take characters away.
    #[test]
    fn alt_gr_is_refused_on_windows_only() {
        for combo in ["Ctrl+Alt+KeyE", "Ctrl+Alt+Shift+KeyE"] {
            assert!(Combo::parse_on(combo, Os::Windows).is_none());
            assert!(Combo::parse_on(combo, Os::Mac).is_some());
            assert!(Combo::parse_on(combo, Os::Other).is_some());
        }
    }

    /// ADR 0105 § 6: X11 only; the X11 server of a Wayland session does not count.
    #[test]
    fn wayland_has_no_system_shortcut() {
        assert!(x11_session(true, false, Some("x11")));
        assert!(x11_session(true, false, None));
        assert!(!x11_session(true, true, Some("x11")));
        assert!(!x11_session(true, false, Some("wayland")));
        assert!(!x11_session(false, false, None));
    }

    fn before() -> Before {
        Before {
            place: Some((PhysicalPosition::new(10, 20), PhysicalSize::new(1280, 800))),
            maximized: false,
        }
    }

    /// ADR 0105 § 2 and § 3: what a press does in each state.
    #[test]
    fn a_press_shows_the_small_window_only_when_nothing_is_shown() {
        let now = Instant::now();
        // The usual window is in use: it only comes front.
        let mut inner = Inner {
            focused: true,
            ..Inner::default()
        };
        assert_eq!(inner.press(now), Press::Front);
        // Open behind another application, or on another desktop: the page is asked.
        inner.focused = false;
        assert_eq!(inner.press(now), Press::Ask);
        inner.prompts = 1;
        assert_eq!(inner.press(now), Press::Front, "a gesture is under way");
        inner.prompts = 0;
        // Under X11 the press itself has just taken the focus.
        inner.blurred = Some(now);
        assert_eq!(inner.press(now), Press::Front);
        assert_eq!(inner.press(now + SAME_PRESS), Press::Ask);
        inner.blurred = None;
        inner.moving = true;
        assert_eq!(inner.press(now), Press::Nothing, "already on its way");
        inner.moving = false;
        inner.visible = false;
        assert_eq!(inner.press(now), Press::Open);
        inner.visible = true;
        inner.small = Some(before());
        assert_eq!(inner.press(now), Press::Hide);
        inner.prompts = 1;
        assert_eq!(inner.press(now), Press::Nothing);
        // Hidden in the small format: the next press shows it again.
        inner.prompts = 0;
        inner.visible = false;
        assert_eq!(inner.press(now), Press::Open);
        // Unless this very press hid it by taking the focus.
        inner.blurred = Some(now);
        assert_eq!(inner.press(now), Press::Nothing);
        assert_eq!(inner.press(now + SAME_PRESS), Press::Open);
    }

    #[test]
    fn full_screen_is_left_once_the_size_stays() {
        let now = Instant::now();
        let (full, usual) = (PhysicalSize::new(3024, 1964), PhysicalSize::new(2560, 1600));
        let way = || Leaving {
            size: Some(full),
            changed: None,
            done: false,
        };
        let mut a = way();
        a.resized(full, now);
        assert!(!a.over(now + STILL), "still in full screen");
        a.resized(usual, now);
        assert!(!a.over(now), "on its way");
        a.resized(usual, now);
        assert!(a.over(now));
        // Without a second report, only once nothing moves any more.
        let mut b = way();
        b.resized(usual, now);
        assert!(!b.over(now + STILL / 2));
        assert!(b.over(now + STILL));
    }

    #[test]
    fn losing_the_focus_hides_the_small_window_but_not_during_a_gesture() {
        let mut inner = Inner {
            focused: true,
            ..Inner::default()
        };
        assert!(!inner.blur(), "the usual window stays");
        inner.small = Some(before());
        assert!(!inner.blur(), "not focused yet since it was shown");
        inner.focused = true;
        inner.prompts = 1;
        assert!(!inner.blur(), "Touch ID, Windows Hello or a security key");
        inner.focused = true;
        inner.prompts = 0;
        assert!(inner.blur());
        inner.focused = true;
        inner.visible = false;
        assert!(!inner.blur(), "already hidden");
    }

    #[test]
    fn the_small_window_is_centred_and_never_starts_outside() {
        let screen = Area {
            x: -1920.0,
            y: 25.0,
            w: 1920.0,
            h: 1055.0,
        };
        assert!(screen.contains(-1.0, 25.0));
        assert!(!screen.contains(0.0, 25.0));
        assert_eq!(screen.centre(640.0, 440.0), (-1280.0, 332.5));
        assert_eq!(screen.centre(4000.0, 4000.0), (-1920.0, 25.0));
    }
}
