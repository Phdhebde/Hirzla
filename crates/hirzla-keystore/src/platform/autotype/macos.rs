//! macOS: the front application, and the text fields it shows, through the accessibility
//! service. A value is written into its field, not typed: no other window can receive it, and
//! a password only goes into a password field. An application whose field cannot be written (a
//! terminal) gets Quartz key events instead, where the system allows them.
//!
//! The user allows this. Since macOS 27.3 it can be for one application only, which is what
//! [`allowed`] asks for; before, it was for all of them.

use std::ffi::{c_char, c_void, CStr};
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;
use std::time::{Duration, Instant};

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
    fn AXUIElementSetMessagingTimeout(element: CFTypeRef, seconds: f32) -> i32;
    fn AXUIElementCopyAttributeValue(
        element: CFTypeRef,
        attribute: CFStringRef,
        value: *mut CFTypeRef,
    ) -> i32;
    fn AXUIElementGetTypeID() -> usize;
    fn AXUIElementCreateSystemWide() -> CFTypeRef;
    fn AXUIElementGetPid(element: CFTypeRef, pid: *mut i32) -> i32;
    fn AXUIElementIsAttributeSettable(
        element: CFTypeRef,
        attribute: CFStringRef,
        settable: *mut u8,
    ) -> i32;
    fn AXUIElementSetAttributeValue(
        element: CFTypeRef,
        attribute: CFStringRef,
        value: CFTypeRef,
    ) -> i32;
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> CFArrayRef;
    fn CGEventSourceCreate(state: i32) -> CFTypeRef;
    fn CGEventCreateKeyboardEvent(source: CFTypeRef, key: u16, down: bool) -> CFTypeRef;
    fn CGEventSetFlags(event: CFTypeRef, flags: u64);
    fn CGEventKeyboardSetUnicodeString(event: CFTypeRef, length: usize, units: *const u16);
    fn CGEventPostToPid(pid: i32, event: CFTypeRef);
    fn CGPreflightPostEventAccess() -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFAllocatorNull: CFTypeRef;
    fn CFStringCreateWithCharactersNoCopy(
        allocator: CFTypeRef,
        units: *const u16,
        length: isize,
        deallocator: CFTypeRef,
    ) -> CFTypeRef;
}

#[link(name = "AppKit", kind = "framework")]
extern "C" {}

#[link(name = "objc")]
extern "C" {
    fn objc_getClass(name: *const c_char) -> *mut c_void;
    fn sel_registerName(name: *const c_char) -> *mut c_void;
    fn objc_msgSend();
    fn objc_autoreleasePoolPush() -> *mut c_void;
    fn objc_autoreleasePoolPop(pool: *mut c_void);
}

/// Time between two keys.
const CADENCE: Duration = Duration::from_millis(8);
/// The window that has the keyboard is checked again every so many characters.
const RECHECK: usize = 16;
/// How long the application asked may take to answer, in seconds.
const ANSWER: f32 = 0.5;
/// How long an application may take to show its fields: a browser only describes its pages
/// once it has been asked.
const FIELDS: Duration = Duration::from_millis(2500);
const FIELDS_POLL: Duration = Duration::from_millis(100);
/// How long a value written may take to be seen in its field.
const WRITTEN: Duration = Duration::from_millis(800);
/// Most elements looked at in a window or a page, and how deep.
const MAX_ELEMENTS: usize = 5000;
const MAX_DEPTH: usize = 100;
/// `kAXErrorAPIDisabled`: the user has not allowed this application.
const API_DISABLED: i32 = -25211;
/// `kVK_Tab`.
const TAB: u16 = 48;
/// `kCGEventSourceStatePrivate`: the keys the user still holds do not mix with these.
const PRIVATE_STATE: i32 = -1;
/// `kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements`.
const ON_SCREEN: u32 = 1 | (1 << 4);

pub(super) fn supported() -> bool {
    true
}

/// A constant of the accessibility service that older systems do not have.
fn constant(name: &CStr) -> Option<CFString> {
    // SAFETY: `name` is a C string. `RTLD_DEFAULT` looks among the libraries loaded.
    #[allow(unsafe_code)]
    let place = unsafe { libc::dlsym(libc::RTLD_DEFAULT, name.as_ptr()) }.cast::<CFStringRef>();
    if place.is_null() {
        return None;
    }
    // SAFETY: the symbol is documented as a constant `CFStringRef`, valid for the life of the
    // process; the reference is retained, then released once.
    #[allow(unsafe_code)]
    unsafe {
        let value = *place;
        (!value.is_null()).then(|| CFString::wrap_under_get_rule(value))
    }
}

pub(super) fn allowed(target: &TargetWindow, ask: bool) -> bool {
    let mut options = vec![(
        CFString::from_static_string("AXTrustedCheckOptionPrompt"),
        CFBoolean::from(ask).as_CFType(),
    )];
    // Since macOS 27.3: this application only. Without a name for it, or before, all of them.
    if let (Some(key), Some(bundle)) = (
        constant(c"kAXTrustedCheckOptionTargetBundleIdentifier"),
        target
            .pid
            .and_then(|p| i32::try_from(p).ok())
            .and_then(bundle_of),
    ) {
        options.push((key, bundle.as_CFType()));
    }
    let options = CFDictionary::from_CFType_pairs(&options);
    // SAFETY: `options` is a valid dictionary, alive for the whole call, which only reads it.
    #[allow(unsafe_code)]
    let trusted = unsafe { AXIsProcessTrustedWithOptions(options.as_concrete_TypeRef()) };
    trusted != 0
}

/// The objects a message returns are released when this goes.
struct Pool(*mut c_void);

impl Pool {
    fn new() -> Pool {
        // SAFETY: no precondition; undone once, in `drop`, on the same thread (not `Send`).
        #[allow(unsafe_code)]
        Pool(unsafe { objc_autoreleasePoolPush() })
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        // SAFETY: the pool pushed by `new`, popped once.
        #[allow(unsafe_code)]
        unsafe {
            objc_autoreleasePoolPop(self.0);
        }
    }
}

/// Sends a message without argument that returns an object; null for null.
fn object(receiver: *mut c_void, message: &CStr) -> *mut c_void {
    // SAFETY: a message to null does nothing and returns null. The callers name methods that
    // take no argument and return an object, the type given to `objc_msgSend` here.
    #[allow(unsafe_code)]
    unsafe {
        let send: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const c_void);
        send(receiver, sel_registerName(message.as_ptr()))
    }
}

fn class(name: &CStr) -> *mut c_void {
    // SAFETY: `name` is a C string; null when there is no such class.
    #[allow(unsafe_code)]
    unsafe {
        objc_getClass(name.as_ptr())
    }
}

/// The active application, as the system names it. No permission is needed.
fn front_process() -> Option<i32> {
    let _pool = Pool::new();
    let application = object(
        object(class(c"NSWorkspace"), c"sharedWorkspace"),
        c"frontmostApplication",
    );
    if application.is_null() {
        return None;
    }
    // SAFETY: `application` is an `NSRunningApplication`, whose `processIdentifier` takes no
    // argument and returns a `pid_t`.
    #[allow(unsafe_code)]
    let pid = unsafe {
        let send: unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32 =
            std::mem::transmute(objc_msgSend as *const c_void);
        send(application, sel_registerName(c"processIdentifier".as_ptr()))
    };
    (pid > 0).then_some(pid)
}

/// The identifier of the application that process `pid` runs, if it has one.
fn bundle_of(pid: i32) -> Option<CFString> {
    let _pool = Pool::new();
    // SAFETY: a class method of `NSRunningApplication` that takes a `pid_t` and returns an
    // object or null.
    #[allow(unsafe_code)]
    let application = unsafe {
        let send: unsafe extern "C" fn(*mut c_void, *mut c_void, i32) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const c_void);
        send(
            class(c"NSRunningApplication"),
            sel_registerName(c"runningApplicationWithProcessIdentifier:".as_ptr()),
            pid,
        )
    };
    let name = object(application, c"bundleIdentifier").cast_const();
    if name.is_null() {
        return None;
    }
    // SAFETY: an `NSString`, which is a `CFString`; retained here, before the pool goes.
    #[allow(unsafe_code)]
    Some(unsafe { CFString::wrap_under_get_rule(name.cast()) })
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
    let pid = front_process().ok_or(AutoTypeError::NoTarget)?;
    let window = front_window_of(pid).ok_or(AutoTypeError::NoTarget)?;
    // Known only once the user has allowed this application.
    let title = application_of(pid)
        .and_then(|a| attribute(&a, "AXFocusedWindow"))
        .filter(is_element)
        .and_then(|w| text_of(&w, "AXTitle"))
        .unwrap_or_default();
    Ok(TargetWindow::new(
        window,
        u32::try_from(pid).ok(),
        executable_of(pid),
        &title,
    ))
}

fn still(target: &TargetWindow) -> Result<i32, AutoTypeError> {
    let pid = front_process().ok_or(AutoTypeError::TargetChanged)?;
    // What the application itself says, when it says it.
    let gone = application_of(pid)
        .and_then(|a| attribute(&a, "AXFrontmost"))
        .and_then(|v| v.downcast::<CFBoolean>())
        .is_some_and(|front| !bool::from(front));
    if !gone && u32::try_from(pid).ok() == target.pid && front_window_of(pid) == Some(target.id) {
        Ok(pid)
    } else {
        Err(AutoTypeError::TargetChanged)
    }
}

/// A text attribute of an element.
fn text_of(element: &CFType, name: &'static str) -> Option<String> {
    attribute(element, name)
        .and_then(|v| v.downcast::<CFString>())
        .map(|v| v.to_string())
}

/// Whether `element` is a password field.
fn is_secure(element: &CFType) -> bool {
    text_of(element, "AXSubrole").as_deref() == Some("AXSecureTextField")
}

/// Whether `element` is a page, or a frame of one.
fn is_page(element: &CFType) -> bool {
    text_of(element, "AXRole").as_deref() == Some("AXWebArea")
}

/// Whether `element` is a text field that takes a value.
fn is_writable_field(element: &CFType) -> bool {
    let field = matches!(
        text_of(element, "AXRole").as_deref(),
        Some("AXTextField" | "AXTextArea" | "AXComboBox")
    );
    if !field {
        return false;
    }
    let name = CFString::from_static_string("AXValue");
    let mut settable = 0u8;
    // SAFETY: `element` is an AXUIElement (see the callers), `name` a valid string, and
    // `settable` a valid place for a `Boolean`.
    #[allow(unsafe_code)]
    let status = unsafe {
        AXUIElementIsAttributeSettable(
            element.as_CFTypeRef(),
            name.as_concrete_TypeRef(),
            &mut settable,
        )
    };
    status == 0 && settable != 0
}

fn set_flag(element: &CFType, name: &'static str, value: bool) {
    let name = CFString::from_static_string(name);
    let value = CFBoolean::from(value);
    // SAFETY: `element` is an AXUIElement (see the callers); the name and the value are valid,
    // and only read. A refusal changes nothing.
    #[allow(unsafe_code)]
    let _ = unsafe {
        AXUIElementSetAttributeValue(
            element.as_CFTypeRef(),
            name.as_concrete_TypeRef(),
            value.as_CFTypeRef(),
        )
    };
}

/// An application asked to describe what it shows. A browser only does so for its pages while
/// it believes that an assistive application is there: it is told so, then told the contrary
/// if it was not the case before.
struct Described {
    application: CFType,
    before: bool,
}

const ENHANCED: &str = "AXEnhancedUserInterface";

impl Described {
    fn new(pid: i32) -> Option<Described> {
        let application = application_of(pid)?;
        let before = attribute(&application, ENHANCED)
            .and_then(|v| v.downcast::<CFBoolean>())
            .is_some_and(bool::from);
        Some(Described {
            application,
            before,
        })
    }

    /// The element that has the cursor.
    fn focused(&self) -> Option<CFType> {
        attribute(&self.application, "AXFocusedUIElement").filter(is_element)
    }

    /// The text field that has the cursor, waiting for a page to be described.
    fn focused_field(&self) -> Option<CFType> {
        let deadline = Instant::now() + FIELDS;
        let mut told = false;
        loop {
            if let Some(field) = self.focused().filter(is_writable_field) {
                return Some(field);
            }
            if !told {
                set_flag(&self.application, ENHANCED, true);
                told = true;
            }
            if Instant::now() >= deadline {
                return None;
            }
            std::thread::sleep(FIELDS_POLL);
        }
    }
}

impl Drop for Described {
    fn drop(&mut self) {
        if !self.before {
            set_flag(&self.application, ENHANCED, false);
        }
    }
}

/// The page (or the frame) that holds `field`, else its window: the other fields are looked
/// for there, never in the page around a frame nor in the bars of the browser.
fn form_of(field: &CFType) -> Option<CFType> {
    let mut at = field.clone();
    for _ in 0..MAX_DEPTH {
        let Some(parent) = attribute(&at, "AXParent").filter(is_element) else {
            break;
        };
        if matches!(
            text_of(&parent, "AXRole").as_deref(),
            Some("AXWebArea" | "AXSheet" | "AXWindow")
        ) {
            return Some(parent);
        }
        at = parent;
    }
    attribute(field, "AXWindow").filter(is_element)
}

/// The text fields under `root` that take a value, in their order; not those of an inner frame.
fn fields_of(root: &CFType) -> Vec<CFType> {
    let deadline = Instant::now() + FIELDS;
    let mut found = Vec::new();
    let mut waiting = vec![(root.clone(), 0usize)];
    let mut seen = 0usize;
    while let Some((element, depth)) = waiting.pop() {
        seen += 1;
        if seen > MAX_ELEMENTS || Instant::now() >= deadline {
            break;
        }
        if depth > 0 {
            if is_writable_field(&element) {
                found.push(element);
                continue;
            }
            if is_page(&element) {
                continue;
            }
        }
        if depth >= MAX_DEPTH {
            continue;
        }
        let Some(children) =
            attribute(&element, "AXChildren").and_then(|v| v.downcast::<CFArray>())
        else {
            continue;
        };
        for child in children.get_all_values().into_iter().rev() {
            if child.is_null() {
                continue;
            }
            // SAFETY: not null; the array holds Core Foundation objects and is alive here. The
            // object is retained, then released once.
            #[allow(unsafe_code)]
            let child = unsafe { CFType::wrap_under_get_rule(child) };
            if is_element(&child) {
                waiting.push((child, depth + 1));
            }
        }
    }
    found
}

/// Replaces what `field` holds by `text`, then checks that it holds as many characters.
fn write(field: &CFType, text: &str) -> Result<(), AutoTypeError> {
    let units: zeroize::Zeroizing<Vec<u16>> = zeroize::Zeroizing::new({
        // Its full size at once: a buffer that grows would leave copies behind.
        let mut units = Vec::with_capacity(text.len());
        units.extend(text.encode_utf16());
        units
    });
    let length = isize::try_from(units.len()).map_err(|_| AutoTypeError::Refused)?;
    let status = {
        // SAFETY: `units` is readable for `length` units and outlives the string, which refers
        // to it without a copy and never frees it (`kCFAllocatorNull`). The caller owns the
        // string.
        #[allow(unsafe_code)]
        let value = owned(unsafe {
            CFStringCreateWithCharactersNoCopy(
                std::ptr::null(),
                units.as_ptr(),
                length,
                kCFAllocatorNull,
            )
        })
        .ok_or(AutoTypeError::Failed)?;
        let name = CFString::from_static_string("AXValue");
        // SAFETY: `field` is an AXUIElement; the name and the value are valid strings, only
        // read during the call, which sends them to the application.
        #[allow(unsafe_code)]
        unsafe {
            AXUIElementSetAttributeValue(
                field.as_CFTypeRef(),
                name.as_concrete_TypeRef(),
                value.as_CFTypeRef(),
            )
        }
    };
    match status {
        0 => {}
        API_DISABLED => return Err(AutoTypeError::NotAllowed),
        _ => return Err(AutoTypeError::Denied),
    }
    // Some applications accept and do nothing. The text itself is not compared: a password
    // field gives dots, and nothing else should be read back.
    let deadline = Instant::now() + WRITTEN;
    loop {
        let count = attribute(field, "AXNumberOfCharacters")
            .and_then(|v| v.downcast::<CFNumber>())
            .and_then(|n| n.to_i64())
            .and_then(|n| isize::try_from(n).ok())
            .or_else(|| {
                attribute(field, "AXValue")
                    .and_then(|v| v.downcast::<CFString>())
                    .map(|v| v.char_len())
            });
        // A field that tells nothing took the value, as far as it says.
        if count.is_none_or(|n| n == length) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(AutoTypeError::Failed);
        }
        std::thread::sleep(FIELDS_POLL);
    }
}

/// Which field gets which text: `secure` tells the password fields of the form, in order, and
/// `at` is the field that has the cursor. A password only goes into a password field.
fn plan<'a>(
    secure: &[bool],
    at: usize,
    pieces: &[Piece<'a>],
) -> Result<Vec<(usize, &'a str)>, AutoTypeError> {
    let in_password = secure.get(at).copied().unwrap_or(false);
    let values: Vec<&Piece<'a>> = pieces.iter().filter(|p| !matches!(p, Piece::Tab)).collect();
    match values.as_slice() {
        [Piece::Text(text)] => Ok(vec![(at, text)]),
        [Piece::Password(password)] if in_password => Ok(vec![(at, password)]),
        // The cursor is in the password already: the name goes just before it, if it can.
        [Piece::Text(name), Piece::Password(password)] if in_password => {
            let before = at.checked_sub(1).filter(|i| secure.get(*i) == Some(&false));
            let mut plan: Vec<_> = before.map(|i| (i, *name)).into_iter().collect();
            plan.push((at, password));
            Ok(plan)
        }
        [Piece::Text(name), Piece::Password(password)] => {
            let after = (at + 1..secure.len()).find(|i| secure.get(*i) == Some(&true));
            let after = after.ok_or(AutoTypeError::NoPasswordField)?;
            Ok(vec![(at, name), (after, password)])
        }
        _ => Err(AutoTypeError::NoPasswordField),
    }
}

/// [`plan`] when only the page is known to have the cursor. The page must leave no doubt: one
/// password field, no more, with the name just before it; a name alone also goes into the only
/// field there is.
fn plan_in_page<'a>(
    secure: &[bool],
    pieces: &[Piece<'a>],
) -> Result<Vec<(usize, &'a str)>, AutoTypeError> {
    let mut passwords = (0..secure.len()).filter(|i| secure.get(*i) == Some(&true));
    let only = match (passwords.next(), passwords.next()) {
        (Some(at), None) => Some(at),
        _ => None,
    };
    if let [Piece::Text(name)] = pieces {
        let at = match only {
            Some(at) => at.checked_sub(1),
            None if secure == [false] => Some(0),
            None => None,
        };
        return at.map(|at| vec![(at, *name)]).ok_or(AutoTypeError::NoField);
    }
    let plan = plan(secure, only.ok_or(AutoTypeError::NoPasswordField)?, pieces)?;
    // Without its place, the name would be left out in silence: the cursor is not known here.
    let values = pieces.iter().filter(|p| !matches!(p, Piece::Tab)).count();
    if plan.len() == values {
        Ok(plan)
    } else {
        Err(AutoTypeError::NoField)
    }
}

/// Writes `pieces` into the field that has the cursor and those of the same form. Everything
/// is found before anything is written.
fn write_fields(
    target: &TargetWindow,
    focused: &CFType,
    pieces: &[Piece<'_>],
) -> Result<(), AutoTypeError> {
    let fields = form_of(focused).map(|f| fields_of(&f)).unwrap_or_default();
    // A field that its own form does not list is still the one that has the cursor.
    let (fields, at) = match fields.iter().position(|f| f == focused) {
        Some(at) => (fields, at),
        None => (vec![focused.clone()], 0),
    };
    let secure: Vec<bool> = fields.iter().map(is_secure).collect();
    write_plan(target, &fields, &plan(&secure, at, pieces)?)
}

/// Writes each text into its field, by its place in `fields`.
fn write_plan(
    target: &TargetWindow,
    fields: &[CFType],
    plan: &[(usize, &str)],
) -> Result<(), AutoTypeError> {
    let plan: Vec<(&CFType, &str)> = plan
        .iter()
        .filter_map(|(i, text)| Some((fields.get(*i)?, *text)))
        .collect();
    for (field, text) in &plan {
        still(target)?;
        write(field, text)?;
    }
    if let Some((last, _)) = plan.last() {
        // Where the user goes on from: Enter, which Hirzla never sends.
        set_flag(last, "AXFocused", true);
    }
    Ok(())
}

/// Posts one key press and its release to process `pid`, and to no other. `units` is the character it writes, empty for the
/// key alone.
fn tap(pid: i32, source: &CFType, key: u16, units: &[u16]) -> Result<(), AutoTypeError> {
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
            CGEventPostToPid(pid, raw);
            // The event held a character of the text.
            CGEventKeyboardSetUnicodeString(raw, 1, [0u16].as_ptr());
        }
    }
    Ok(())
}

pub(super) fn type_into(
    target: &TargetWindow,
    pieces: &[Piece<'_>],
    terminal: bool,
) -> Result<(), AutoTypeError> {
    if !allowed(target, false) {
        return Err(AutoTypeError::NotAllowed);
    }
    let pid = still(target)?;
    if terminal {
        return type_keys(target, None, pieces);
    }
    let described = Described::new(pid).ok_or(AutoTypeError::Failed)?;
    if let Some(field) = described.focused_field() {
        return write_fields(target, &field, pieces);
    }
    // Firefox and its kin name the page, not the field, when they start to describe it late.
    if let Some(page) = described.focused().filter(is_page) {
        let fields = fields_of(&page);
        let secure: Vec<bool> = fields.iter().map(is_secure).collect();
        return write_plan(target, &fields, &plan_in_page(&secure, pieces)?);
    }
    // No field to write into: keys, for what may go that way.
    let field = described.focused().filter(is_secure);
    if !keys_allowed(field.is_some(), pieces) {
        return Err(AutoTypeError::NoField);
    }
    type_keys(target, field.as_ref().map(|f| (&described, f)), pieces)
}

/// Whether an application that is no terminal, and shows no field to write into, may get keys.
/// A password only if the cursor is known to be in a password field (`secure`), and alone:
/// where a Tab leads is not known.
fn keys_allowed(secure: bool, pieces: &[Piece<'_>]) -> bool {
    match pieces {
        [Piece::Password(_)] => secure,
        _ => !pieces.iter().any(|p| matches!(p, Piece::Password(_))),
    }
}

/// The process that has the keyboard, when the system names it. It is not always the active
/// application: a floating window can take the keys and leave the other one active.
fn keyboard_process() -> Option<i32> {
    // SAFETY: no precondition; the caller owns the element returned, or null.
    #[allow(unsafe_code)]
    let system = owned(unsafe { AXUIElementCreateSystemWide() })?;
    let application = attribute(&system, "AXFocusedApplication").filter(is_element)?;
    let mut pid = 0i32;
    // SAFETY: `application` is an AXUIElement, checked above; `pid` is a valid place.
    #[allow(unsafe_code)]
    let status = unsafe { AXUIElementGetPid(application.as_CFTypeRef(), &mut pid) };
    (status == 0 && pid > 0).then_some(pid)
}

/// [`still`], for keys: also stops if the system names another application as having the
/// keyboard. When it names none, the keys still go to this process alone.
fn still_has_keyboard(target: &TargetWindow) -> Result<i32, AutoTypeError> {
    let pid = still(target)?;
    match keyboard_process() {
        Some(other) if other != pid => Err(AutoTypeError::TargetChanged),
        _ => Ok(pid),
    }
}

/// Sends `pieces` as key presses to the application of `target`, and to no other. `field`: the
/// password field that must keep the cursor, checked again before each character; a terminal
/// has none.
fn type_keys(
    target: &TargetWindow,
    field: Option<(&Described, &CFType)>,
    pieces: &[Piece<'_>],
) -> Result<(), AutoTypeError> {
    // SAFETY: no precondition; asks nothing to the user.
    #[allow(unsafe_code)]
    if !unsafe { CGPreflightPostEventAccess() } {
        return Err(AutoTypeError::NoField);
    }
    let in_field = || match field {
        Some((described, field)) => {
            let now = described.focused();
            if now.is_some_and(|f| f == *field && is_secure(&f)) {
                Ok(())
            } else {
                Err(AutoTypeError::TargetChanged)
            }
        }
        None => Ok(()),
    };
    // SAFETY: a plain value; the caller owns the source returned, or null.
    #[allow(unsafe_code)]
    let source =
        owned(unsafe { CGEventSourceCreate(PRIVATE_STATE) }).ok_or(AutoTypeError::Failed)?;
    for piece in pieces {
        let pid = still_has_keyboard(target)?;
        match piece {
            Piece::Tab => tap(pid, &source, TAB, &[])?,
            Piece::Text(text) | Piece::Password(text) => {
                for (i, c) in text.chars().enumerate() {
                    if i != 0 && i % RECHECK == 0 {
                        still_has_keyboard(target)?;
                    }
                    in_field()?;
                    let mut units = [0u16; 2];
                    let sent = tap(pid, &source, 0, c.encode_utf16(&mut units));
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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    const BOTH: [Piece<'static>; 3] = [Piece::Text("ada"), Piece::Tab, Piece::Password("mdp")];

    #[test]
    fn a_password_only_goes_into_a_password_field() {
        let refused = Err(AutoTypeError::NoPasswordField);
        assert_eq!(plan(&[false], 0, &[Piece::Password("mdp")]), refused);
        // The password field is elsewhere: the cursor decides, not the form.
        assert_eq!(plan(&[false, true], 0, &[Piece::Password("mdp")]), refused);
        assert_eq!(plan(&[], 0, &[Piece::Password("mdp")]), refused);
        // A page that asks for the name first, and one whose password field is before.
        assert_eq!(plan(&[false], 0, &BOTH), refused);
        assert_eq!(plan(&[true, false], 1, &BOTH), refused);
        assert_eq!(
            plan(&[true], 0, &[Piece::Password("mdp")]),
            Ok(vec![(0, "mdp")])
        );
    }

    #[test]
    fn the_name_and_the_password_find_their_fields() {
        // A search field first, another one between the two.
        let form = [false, false, false, true, true];
        assert_eq!(plan(&form, 1, &BOTH), Ok(vec![(1, "ada"), (3, "mdp")]));
        assert_eq!(plan(&form, 3, &BOTH), Ok(vec![(2, "ada"), (3, "mdp")]));
        assert_eq!(plan(&form, 4, &BOTH), Ok(vec![(4, "mdp")]));
        assert_eq!(plan(&[true], 0, &BOTH), Ok(vec![(0, "mdp")]));
        assert_eq!(plan(&form, 2, &[Piece::Text("ada")]), Ok(vec![(2, "ada")]));
    }

    #[test]
    fn a_page_without_a_known_cursor_must_leave_no_doubt() {
        let password = [Piece::Password("mdp")];
        let name = [Piece::Text("ada")];
        let form = [false, false, true];
        assert_eq!(plan_in_page(&form, &BOTH), Ok(vec![(1, "ada"), (2, "mdp")]));
        assert_eq!(plan_in_page(&form, &password), Ok(vec![(2, "mdp")]));
        assert_eq!(plan_in_page(&form, &name), Ok(vec![(1, "ada")]));
        assert_eq!(plan_in_page(&[false], &name), Ok(vec![(0, "ada")]));
        // Two password fields: a sign-up, or a change of password.
        let twice = [false, true, true];
        for pieces in [&BOTH[..], &password[..]] {
            for page in [&twice[..], &[false], &[]] {
                assert_eq!(
                    plan_in_page(page, pieces),
                    Err(AutoTypeError::NoPasswordField)
                );
            }
        }
        for page in [&twice[..], &[false, false], &[true], &[]] {
            assert_eq!(plan_in_page(page, &name), Err(AutoTypeError::NoField));
        }
        assert_eq!(plan_in_page(&[true], &BOTH), Err(AutoTypeError::NoField));
    }

    #[test]
    fn keys_never_carry_a_password_to_an_unknown_place() {
        let password = [Piece::Password("mdp")];
        assert!(!keys_allowed(false, &password));
        assert!(!keys_allowed(false, &BOTH));
        assert!(!keys_allowed(true, &BOTH));
        assert!(keys_allowed(true, &password));
        assert!(keys_allowed(false, &[Piece::Text("ada")]));
    }

    #[test]
    fn nothing_is_written_into_an_application_that_is_gone() {
        let target = TargetWindow::new(1, Some(u32::MAX), None, "");
        assert!(type_into(&target, &BOTH, false).is_err());
        assert!(type_into(&target, &BOTH, true).is_err());
    }
}
