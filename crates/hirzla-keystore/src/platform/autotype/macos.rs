//! macOS: the application that has the keyboard, asked from the accessibility service, and
//! keys posted as Quartz events that carry their character (no layout). Both need the
//! « Accessibility » permission, which the user gives to the application in the system
//! settings.

use std::ffi::c_void;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;
use std::time::Duration;

use core_foundation::array::{CFArray, CFArrayRef};
use core_foundation::base::{CFType, CFTypeRef, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::number::CFNumber;
use core_foundation::string::{CFString, CFStringRef};

use super::{AutoTypeError, Piece, TargetWindow};

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> u8;
    fn AXUIElementCreateApplication(pid: i32) -> CFTypeRef;
    fn AXUIElementCreateSystemWide() -> CFTypeRef;
    fn AXUIElementSetMessagingTimeout(element: CFTypeRef, seconds: f32) -> i32;
    fn AXUIElementCopyAttributeValue(
        element: CFTypeRef,
        attribute: CFStringRef,
        value: *mut CFTypeRef,
    ) -> i32;
    fn AXUIElementGetTypeID() -> usize;
    fn AXUIElementGetPid(element: CFTypeRef, pid: *mut i32) -> i32;
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> CFArrayRef;
    fn CGEventSourceCreate(state: i32) -> CFTypeRef;
    fn CGEventCreateKeyboardEvent(source: CFTypeRef, key: u16, down: bool) -> CFTypeRef;
    fn CGEventSetFlags(event: CFTypeRef, flags: u64);
    fn CGEventKeyboardSetUnicodeString(event: CFTypeRef, length: usize, units: *const u16);
    fn CGEventPost(tap: u32, event: CFTypeRef);
}

/// Time between two keys.
const CADENCE: Duration = Duration::from_millis(8);
/// The window that has the keyboard is checked again every so many characters.
const RECHECK: usize = 16;
/// How long the application asked may take to answer, in seconds.
const ANSWER: f32 = 0.5;
/// How many applications are asked whether they are the active one.
const ASKED: usize = 4;
/// `kVK_Tab`.
const TAB: u16 = 48;
/// `kCGHIDEventTap`.
const HID_TAP: u32 = 0;
/// `kCGEventSourceStatePrivate`: the keys the user still holds do not mix with these.
const PRIVATE_STATE: i32 = -1;
/// `kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements`.
const ON_SCREEN: u32 = 1 | (1 << 4);

pub(super) fn supported() -> bool {
    true
}

pub(super) fn allowed(ask: bool) -> bool {
    let options = CFDictionary::from_CFType_pairs(&[(
        CFString::from_static_string("AXTrustedCheckOptionPrompt"),
        CFBoolean::from(ask),
    )]);
    // SAFETY: `options` is a valid dictionary, alive for the whole call, which only reads it.
    #[allow(unsafe_code)]
    let trusted = unsafe { AXIsProcessTrustedWithOptions(options.as_concrete_TypeRef()) };
    trusted != 0
}

/// Takes ownership of what a `Create` or `Copy` function returned; `None` for null.
fn owned(value: CFTypeRef) -> Option<CFType> {
    if value.is_null() {
        return None;
    }
    // SAFETY: not null, and by the naming rule of Core Foundation the caller owns one
    // reference, which `CFType` releases exactly once.
    #[allow(unsafe_code)]
    Some(unsafe { CFType::wrap_under_create_rule(value) })
}

/// An attribute of an accessibility element.
fn attribute(element: &CFType, name: &'static str) -> Option<CFType> {
    let name = CFString::from_static_string(name);
    let mut value: CFTypeRef = std::ptr::null();
    // SAFETY: `element` is an AXUIElement (see the callers), `name` a valid string, and
    // `value` a valid place for the reference returned, owned by the caller on success.
    #[allow(unsafe_code)]
    let status = unsafe {
        AXUIElementCopyAttributeValue(
            element.as_CFTypeRef(),
            name.as_concrete_TypeRef(),
            &mut value,
        )
    };
    if status == 0 {
        owned(value)
    } else {
        None
    }
}

/// Whether `value` is an accessibility element, as an attribute may hold anything.
fn is_element(value: &CFType) -> bool {
    // SAFETY: no precondition; returns a constant.
    #[allow(unsafe_code)]
    let element = unsafe { AXUIElementGetTypeID() };
    value.type_of() == element
}

/// The accessibility element of process `pid`, which answers within [`ANSWER`].
fn application_of(pid: i32) -> Option<CFType> {
    // SAFETY: a plain value; the caller owns the element returned.
    #[allow(unsafe_code)]
    let application = owned(unsafe { AXUIElementCreateApplication(pid) })?;
    // SAFETY: `application` is an AXUIElement.
    #[allow(unsafe_code)]
    let _ = unsafe { AXUIElementSetMessagingTimeout(application.as_CFTypeRef(), ANSWER) };
    Some(application)
}

/// The process that has the keyboard, as the system names it. It names none to a process that
/// has asked nothing yet, or that shows nothing.
fn focused_process() -> Option<i32> {
    // SAFETY: no precondition; the caller owns the element returned.
    #[allow(unsafe_code)]
    let system = owned(unsafe { AXUIElementCreateSystemWide() })?;
    // SAFETY: `system` is an AXUIElement. On that one, the delay holds for this process.
    #[allow(unsafe_code)]
    let _ = unsafe { AXUIElementSetMessagingTimeout(system.as_CFTypeRef(), ANSWER) };
    let application = attribute(&system, "AXFocusedApplication").filter(is_element)?;
    let mut pid = 0i32;
    // SAFETY: `application` is an AXUIElement, checked above; `pid` is a valid place.
    #[allow(unsafe_code)]
    let status = unsafe { AXUIElementGetPid(application.as_CFTypeRef(), &mut pid) };
    (status == 0 && pid > 0).then_some(pid)
}

/// The active application: the first one on the screen that says it is. Some never answer, or
/// are too busy to: if none says so, the first of those, whose window is above the others'.
fn active_process() -> Option<i32> {
    let mut seen: Vec<i32> = Vec::new();
    let mut silent = None;
    for window in windows() {
        if window.layer != 0 || seen.contains(&window.pid) {
            continue;
        }
        if seen.len() == ASKED {
            break;
        }
        seen.push(window.pid);
        let answer = application_of(window.pid)
            .and_then(|a| attribute(&a, "AXFrontmost"))
            .and_then(|v| v.downcast::<CFBoolean>())
            .map(bool::from);
        match answer {
            Some(true) => return Some(window.pid),
            Some(false) => {}
            None => silent = silent.or(Some(window.pid)),
        }
    }
    silent
}

/// The process that has the keyboard.
fn keyboard_process() -> Option<i32> {
    focused_process().or_else(active_process)
}

/// The full path of the executable of process `pid`.
fn executable_of(pid: i32) -> Option<PathBuf> {
    let mut buffer = vec![0u8; usize::try_from(libc::PROC_PIDPATHINFO_MAXSIZE).ok()?];
    let size = u32::try_from(buffer.len()).ok()?;
    // SAFETY: `buffer` is writable for `size` bytes; the system writes at most that many and
    // returns the count written, or zero or less on failure.
    #[allow(unsafe_code)]
    let written = unsafe { libc::proc_pidpath(pid, buffer.as_mut_ptr().cast::<c_void>(), size) };
    let written = usize::try_from(written).ok().filter(|n| *n > 0)?;
    buffer.truncate(written);
    Some(PathBuf::from(std::ffi::OsString::from_vec(buffer)))
}

/// A window on the screen.
struct Shown {
    id: Option<u64>,
    pid: i32,
    layer: i64,
}

/// The windows on the screen, the front one first.
fn windows() -> Vec<Shown> {
    // SAFETY: plain values; the caller owns the array returned, or null.
    #[allow(unsafe_code)]
    let list = unsafe { CGWindowListCopyWindowInfo(ON_SCREEN, 0) };
    if list.is_null() {
        return Vec::new();
    }
    // SAFETY: not null, owned (`Copy`), and documented as an array of dictionaries whose keys
    // are strings.
    #[allow(unsafe_code)]
    let list: CFArray<CFDictionary<CFString, CFType>> =
        unsafe { CFArray::wrap_under_create_rule(list) };
    let number = |window: &CFDictionary<CFString, CFType>, key: &'static str| {
        window
            .find(CFString::from_static_string(key))
            .and_then(|v| v.downcast::<CFNumber>())
            .and_then(|n| n.to_i64())
    };
    list.iter()
        .filter_map(|window| {
            Some(Shown {
                id: number(&window, "kCGWindowNumber").and_then(|n| u64::try_from(n).ok()),
                pid: i32::try_from(number(&window, "kCGWindowOwnerPID")?).ok()?,
                layer: number(&window, "kCGWindowLayer")?,
            })
        })
        .collect()
}

/// The number the window server gives to the front window of process `pid`. The lists of
/// suggestions and menus, which come and go above it while keys arrive, only count when the
/// process shows nothing else.
fn front_window_of(pid: i32) -> Option<u64> {
    let own: Vec<Shown> = windows().into_iter().filter(|w| w.pid == pid).collect();
    own.iter()
        .find(|w| w.layer == 0)
        .or_else(|| own.first())
        .and_then(|w| w.id)
}

pub(super) fn foreground() -> Result<TargetWindow, AutoTypeError> {
    if !allowed(false) {
        return Err(AutoTypeError::NotAllowed);
    }
    let pid = keyboard_process().ok_or(AutoTypeError::NoTarget)?;
    let window = front_window_of(pid).ok_or(AutoTypeError::NoTarget)?;
    let title = application_of(pid)
        .and_then(|a| attribute(&a, "AXFocusedWindow"))
        .filter(is_element)
        .and_then(|w| attribute(&w, "AXTitle"))
        .and_then(|t| t.downcast::<CFString>())
        .map_or_else(String::new, |t| t.to_string());
    Ok(TargetWindow::new(
        window,
        u32::try_from(pid).ok(),
        executable_of(pid),
        &title,
    ))
}

fn still(target: &TargetWindow) -> Result<(), AutoTypeError> {
    let pid = keyboard_process().ok_or(AutoTypeError::TargetChanged)?;
    if u32::try_from(pid).ok() == target.pid && front_window_of(pid) == Some(target.id) {
        Ok(())
    } else {
        Err(AutoTypeError::TargetChanged)
    }
}

/// Posts one key press and its release. `units` is the character it writes, empty for the
/// key alone.
fn tap(source: &CFType, key: u16, units: &[u16]) -> Result<(), AutoTypeError> {
    for down in [true, false] {
        // SAFETY: `source` is a CGEventSource (see `type_into`); the caller owns the event.
        #[allow(unsafe_code)]
        let event = owned(unsafe { CGEventCreateKeyboardEvent(source.as_CFTypeRef(), key, down) })
            .ok_or(AutoTypeError::Failed)?;
        let raw = event.as_CFTypeRef();
        // SAFETY: `raw` is the CGEvent created above, alive for all these calls. `units` and
        // the zero are readable for the lengths given, and copied. The flags are cleared: no
        // modifier the user holds turns a character into a command.
        #[allow(unsafe_code)]
        unsafe {
            CGEventSetFlags(raw, 0);
            if !units.is_empty() {
                CGEventKeyboardSetUnicodeString(raw, units.len(), units.as_ptr());
            }
            CGEventPost(HID_TAP, raw);
            // The event held a character of the text.
            CGEventKeyboardSetUnicodeString(raw, 1, [0u16].as_ptr());
        }
    }
    Ok(())
}

pub(super) fn type_into(target: &TargetWindow, pieces: &[Piece<'_>]) -> Result<(), AutoTypeError> {
    if !allowed(false) {
        return Err(AutoTypeError::NotAllowed);
    }
    // SAFETY: a plain value; the caller owns the source returned, or null.
    #[allow(unsafe_code)]
    let source =
        owned(unsafe { CGEventSourceCreate(PRIVATE_STATE) }).ok_or(AutoTypeError::Failed)?;
    for piece in pieces {
        still(target)?;
        match piece {
            Piece::Tab => tap(&source, TAB, &[])?,
            Piece::Text(text) => {
                for (i, c) in text.chars().enumerate() {
                    if i != 0 && i % RECHECK == 0 {
                        still(target)?;
                    }
                    let mut units = [0u16; 2];
                    let sent = tap(&source, 0, c.encode_utf16(&mut units));
                    zeroize::Zeroize::zeroize(&mut units);
                    sent?;
                    std::thread::sleep(CADENCE);
                }
            }
        }
        // The next field, or the end: what was posted is read before the check of the window.
        std::thread::sleep(CADENCE * 4);
    }
    Ok(())
}
