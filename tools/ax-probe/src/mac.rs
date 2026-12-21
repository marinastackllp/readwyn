//! The macOS client: the AXUIElement API of ApplicationServices.

use std::cell::RefCell;
use std::ffi::c_void;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use core_foundation::array::CFArray;
use core_foundation::base::{CFType, CFTypeRef, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::string::{CFString, CFStringRef};

use crate::tree::{Node, Rect, is_document, mac_role};

type AxRef = CFTypeRef;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXUIElementCreateApplication(pid: i32) -> AxRef;
    fn AXUIElementCopyAttributeValue(e: AxRef, attr: CFStringRef, value: *mut CFTypeRef) -> i32;
    fn AXUIElementPerformAction(e: AxRef, action: CFStringRef) -> i32;
    fn AXUIElementCopyActionNames(e: AxRef, names: *mut CFTypeRef) -> i32;
    fn AXUIElementIsAttributeSettable(e: AxRef, attr: CFStringRef, settable: *mut u8) -> i32;
    fn AXUIElementSetAttributeValue(e: AxRef, attr: CFStringRef, value: CFTypeRef) -> i32;
    fn AXUIElementSetMessagingTimeout(e: AxRef, seconds: f32) -> i32;
    fn AXIsProcessTrusted() -> bool;
    fn AXValueGetValue(value: CFTypeRef, kind: u32, out: *mut c_void) -> bool;
    fn AXValueCreate(kind: u32, value: *const c_void) -> CFTypeRef;
    fn AXUIElementCopyParameterizedAttributeNames(e: AxRef, names: *mut CFTypeRef) -> i32;
    fn AXUIElementCopyParameterizedAttributeValue(
        e: AxRef,
        attr: CFStringRef,
        parameter: CFTypeRef,
        value: *mut CFTypeRef,
    ) -> i32;
}

/// A point of the screen in points, from the top left.
#[repr(C)]
#[derive(Clone, Copy)]
struct CgPoint {
    x: f64,
    y: f64,
}

/// A range of characters of Core Foundation.
#[repr(C)]
#[derive(Clone, Copy)]
struct CfRange {
    location: isize,
    length: isize,
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFAttributedStringGetLength(string: CFTypeRef) -> isize;
    fn CFAttributedStringGetAttribute(
        string: CFTypeRef,
        location: isize,
        name: CFStringRef,
        effective: *mut CfRange,
    ) -> CFTypeRef;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventCreateKeyboardEvent(source: CFTypeRef, key: u16, down: bool) -> CFTypeRef;
    fn CGEventSetFlags(event: CFTypeRef, flags: u64);
    fn CGEventPostToPid(pid: i32, event: CFTypeRef);
    fn CGEventCreateMouseEvent(
        source: CFTypeRef,
        kind: u32,
        point: CgPoint,
        button: u32,
    ) -> CFTypeRef;
    fn CGEventPost(tap: u32, event: CFTypeRef);
    fn CGEventSourceCreate(state: i32) -> CFTypeRef;
    fn CGEventKeyboardSetUnicodeString(event: CFTypeRef, length: usize, text: *const u16);
}

/// The virtual key code of a key name.
fn key_code(name: &str) -> Option<u16> {
    Some(match name {
        "tab" => 48,
        "return" | "enter" => 36,
        "space" => 49,
        "escape" => 53,
        "left" => 123,
        "right" => 124,
        "down" => 125,
        "up" => 126,
        "home" => 115,
        "end" => 119,
        "pageup" => 116,
        "pagedown" => 121,
        "f5" => 96,
        "f10" => 109,
        "=" => 24,
        "-" => 27,
        "0" => 29,
        "[" => 33,
        // The letters and the digits of the US layout of the guest.
        "a" => 0,
        "s" => 1,
        "d" => 2,
        "f" => 3,
        "h" => 4,
        "g" => 5,
        "z" => 6,
        "x" => 7,
        "c" => 8,
        "v" => 9,
        "b" => 11,
        "q" => 12,
        "w" => 13,
        "e" => 14,
        "r" => 15,
        "y" => 16,
        "t" => 17,
        "1" => 18,
        "2" => 19,
        "3" => 20,
        "4" => 21,
        "6" => 22,
        "5" => 23,
        "9" => 25,
        "7" => 26,
        "8" => 28,
        "o" => 31,
        "u" => 32,
        "i" => 34,
        "p" => 35,
        "l" => 37,
        "j" => 38,
        "k" => 40,
        "n" => 45,
        "m" => 46,
        "/" => 44,
        _ => return None,
    })
}

/// Posts a pointer event of `kind` (5 moved, 1 left down, 2 left up) at `x`, `y` to the
/// system, as the mouse does.
fn post_mouse(kind: u32, x: f64, y: f64) {
    // SAFETY: a new event from a null source; it is posted and released.
    unsafe {
        let event = CGEventCreateMouseEvent(std::ptr::null(), kind, CgPoint { x, y }, 0);
        if event.is_null() {
            return;
        }
        CGEventPost(0, event);
        core_foundation::base::CFRelease(event);
    }
}

/// Posts a key press to the app: `KEY` with modifiers, for example `cmd-shift-g`.
fn post_key(pid: i32, spec: &str) -> bool {
    let mut flags = 0u64;
    let mut parts: Vec<&str> = spec.split('-').collect();
    let Some(name) = parts.pop() else {
        return false;
    };
    for modifier in parts {
        flags |= match modifier {
            "cmd" => 0x0010_0000,
            "shift" => 0x0002_0000,
            "alt" => 0x0008_0000,
            "ctrl" => 0x0004_0000,
            _ => return false,
        };
    }
    let Some(code) = key_code(name) else {
        return false;
    };
    for down in [true, false] {
        // SAFETY: a new event from a null source; it is posted and released.
        unsafe {
            let event = CGEventCreateKeyboardEvent(std::ptr::null(), code, down);
            if event.is_null() {
                return false;
            }
            CGEventSetFlags(event, flags);
            CGEventPostToPid(pid, event);
            core_foundation::base::CFRelease(event);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

/// Posts a key press to the system as the keyboard does: each modifier of `spec` is a key
/// press of its own around the key, from the state of the HID system. VoiceOver takes its
/// commands (`ctrl-alt-a`, read all) only from such events: it ignored the same key with the
/// modifiers only as flags. The Commander of VoiceOver has no command for read all.
/// `tools/readwyn-vm key ctrl-alt-a` (VNC) also starts it, but the VNC connection can stop
/// the VM. "pause or resume speaking" of the Commander stops a read-all.
fn post_system_key(spec: &str) -> bool {
    let mut parts: Vec<&str> = spec.split('-').collect();
    let Some(name) = parts.pop() else {
        return false;
    };
    let mut modifiers: Vec<(u16, u64)> = Vec::new();
    for modifier in parts {
        modifiers.push(match modifier {
            "cmd" => (55, 0x0010_0000),
            "shift" => (56, 0x0002_0000),
            "alt" => (58, 0x0008_0000),
            "ctrl" => (59, 0x0004_0000),
            "fn" => (63, 0x0080_0000),
            _ => return false,
        });
    }
    let Some(code) = key_code(name) else {
        return false;
    };
    // SAFETY: a source of the HID system state; it is released at the end.
    let source = unsafe { CGEventSourceCreate(1) };
    let post = |key: u16, down: bool, flags: u64| {
        // SAFETY: a new event from `source`; it is posted and released.
        unsafe {
            let event = CGEventCreateKeyboardEvent(source, key, down);
            if event.is_null() {
                return;
            }
            CGEventSetFlags(event, flags);
            CGEventPost(0, event);
            core_foundation::base::CFRelease(event);
        }
        std::thread::sleep(Duration::from_millis(30));
    };
    let mut flags = 0u64;
    for (key, flag) in &modifiers {
        flags |= flag;
        post(*key, true, flags);
    }
    post(code, true, flags);
    post(code, false, flags);
    for (key, flag) in modifiers.iter().rev() {
        flags &= !flag;
        post(*key, false, flags);
    }
    if !source.is_null() {
        // SAFETY: the source of `CGEventSourceCreate`, released once.
        unsafe { core_foundation::base::CFRelease(source) };
    }
    true
}

/// An element of the tree, retained.
struct Element(CFType);

impl Element {
    fn application(pid: i32) -> Self {
        // SAFETY: the call creates a new reference that `wrap_under_create_rule` takes.
        let raw = unsafe { AXUIElementCreateApplication(pid) };
        // SAFETY: `raw` is a new, valid AXUIElement.
        let element = Element(unsafe { CFType::wrap_under_create_rule(raw) });
        // SAFETY: the element is valid.
        unsafe { AXUIElementSetMessagingTimeout(element.0.as_CFTypeRef(), 5.0) };
        element
    }

    fn attribute(&self, name: &str) -> Option<CFType> {
        let name = CFString::new(name);
        let mut value: CFTypeRef = std::ptr::null();
        // SAFETY: the element and the name are valid; the call writes a new reference.
        let status = unsafe {
            AXUIElementCopyAttributeValue(
                self.0.as_CFTypeRef(),
                name.as_concrete_TypeRef(),
                &mut value,
            )
        };
        if status != 0 || value.is_null() {
            return None;
        }
        // SAFETY: the call returned a new reference.
        Some(unsafe { CFType::wrap_under_create_rule(value) })
    }

    /// The value of attribute `name`: `None` if the element has no such value, and the AX
    /// error for any other failure (`kAXErrorCannotComplete` when the app does not answer).
    fn checked(&self, name: &str) -> Result<Option<CFType>, i32> {
        /// `kAXErrorAttributeUnsupported` and `kAXErrorNoValue`.
        const NO_VALUE: [i32; 2] = [-25205, -25212];
        let key = CFString::new(name);
        let mut value: CFTypeRef = std::ptr::null();
        // SAFETY: the element and the name are valid; the call writes a new reference.
        let status = unsafe {
            AXUIElementCopyAttributeValue(
                self.0.as_CFTypeRef(),
                key.as_concrete_TypeRef(),
                &mut value,
            )
        };
        if NO_VALUE.contains(&status) {
            return Ok(None);
        }
        if status != 0 {
            return Err(status);
        }
        if value.is_null() {
            return Ok(None);
        }
        // SAFETY: the call returned a new reference.
        Ok(Some(unsafe { CFType::wrap_under_create_rule(value) }))
    }

    /// The elements of attribute `name`, as [`Element::checked`] reads it.
    fn checked_elements(&self, name: &str) -> Result<Vec<Element>, i32> {
        let Some(value) = self.checked(name)? else {
            return Ok(Vec::new());
        };
        let Some(array) = value.downcast::<CFArray>() else {
            return Ok(Vec::new());
        };
        Ok(array
            .iter()
            .filter(|item| !item.is_null())
            // SAFETY: each item of the array is a valid CF object that the array retains.
            .map(|item| Element(unsafe { CFType::wrap_under_get_rule(*item) }))
            .collect())
    }

    fn string(&self, name: &str) -> String {
        match self.attribute(name) {
            Some(value) => {
                if let Some(s) = value.downcast::<CFString>() {
                    s.to_string()
                } else if let Some(b) = value.downcast::<CFBoolean>() {
                    bool::from(b).to_string()
                } else if let Some(n) = value.downcast::<core_foundation::number::CFNumber>() {
                    n.to_f64().map(|n| n.to_string()).unwrap_or_default()
                } else {
                    String::new()
                }
            }
            None => String::new(),
        }
    }

    fn flag(&self, name: &str) -> Option<bool> {
        self.attribute(name)
            .and_then(|v| v.downcast::<CFBoolean>())
            .map(bool::from)
    }

    fn children(&self) -> Vec<Element> {
        self.elements("AXChildren")
    }

    fn elements(&self, name: &str) -> Vec<Element> {
        let Some(value) = self.attribute(name) else {
            return Vec::new();
        };
        let Some(array) = value.downcast::<CFArray>() else {
            return Vec::new();
        };
        array
            .iter()
            .filter(|item| !item.is_null())
            // SAFETY: each item of the array is a valid CF object that the array retains.
            .map(|item| Element(unsafe { CFType::wrap_under_get_rule(*item) }))
            .collect()
    }

    fn element(&self, name: &str) -> Option<Element> {
        self.attribute(name).map(Element)
    }

    /// The answer to the parameterized attribute `name` with the parameter `parameter`.
    fn parameterized(&self, name: &str, parameter: &CFType) -> Result<CFType, i32> {
        let name = CFString::new(name);
        let mut value: CFTypeRef = std::ptr::null();
        // SAFETY: the element, the name, and the parameter are valid; the call writes a
        // new reference.
        let status = unsafe {
            AXUIElementCopyParameterizedAttributeValue(
                self.0.as_CFTypeRef(),
                name.as_concrete_TypeRef(),
                parameter.as_CFTypeRef(),
                &mut value,
            )
        };
        if status != 0 || value.is_null() {
            return Err(status);
        }
        // SAFETY: the call returned a new reference.
        Ok(unsafe { CFType::wrap_under_create_rule(value) })
    }

    /// The languages of the text of a text element, as a screen reader reads them: the
    /// attribute `AXLanguage` of each run of its `AXAttributedStringForRange`.
    fn languages(&self) -> Vec<String> {
        let Some(count) = self
            .attribute("AXNumberOfCharacters")
            .and_then(|n| n.downcast::<core_foundation::number::CFNumber>())
            .and_then(|n| n.to_i64())
            .filter(|n| *n > 0)
        else {
            return Vec::new();
        };
        let range = CfRange {
            location: 0,
            length: count as isize,
        };
        let attr = CFString::new("AXAttributedStringForRange");
        let name = CFString::new("AXLanguage");
        let mut languages: Vec<String> = Vec::new();
        // SAFETY: the range is a CFRange (type 4); the value that the call copies is
        // released by its wrapper, and the attribute that `GetAttribute` gives is owned
        // by the string.
        unsafe {
            let parameter = AXValueCreate(4, (&raw const range).cast());
            if parameter.is_null() {
                return languages;
            }
            let parameter = CFType::wrap_under_create_rule(parameter);
            let mut value: CFTypeRef = std::ptr::null();
            let error = AXUIElementCopyParameterizedAttributeValue(
                self.0.as_CFTypeRef(),
                attr.as_concrete_TypeRef(),
                parameter.as_CFTypeRef(),
                &mut value,
            );
            if error != 0 || value.is_null() {
                return languages;
            }
            let string = CFType::wrap_under_create_rule(value);
            let length = CFAttributedStringGetLength(string.as_CFTypeRef());
            let mut at = 0;
            while at < length {
                let mut effective = CfRange {
                    location: at,
                    length: 0,
                };
                let language = CFAttributedStringGetAttribute(
                    string.as_CFTypeRef(),
                    at,
                    name.as_concrete_TypeRef(),
                    &mut effective,
                );
                if !language.is_null()
                    && let Some(language) =
                        CFType::wrap_under_get_rule(language).downcast::<CFString>()
                {
                    let language = language.to_string();
                    if !languages.contains(&language) {
                        languages.push(language);
                    }
                }
                at = (effective.location + effective.length).max(at + 1);
            }
        }
        languages
    }

    fn frame(&self) -> Option<(f64, f64, f64, f64)> {
        let mut point = [0f64; 2];
        let mut size = [0f64; 2];
        let position = self.attribute("AXPosition")?;
        let extent = self.attribute("AXSize")?;
        // SAFETY: AXPosition holds a CGPoint (type 1) and AXSize a CGSize (type 2).
        let ok = unsafe {
            AXValueGetValue(position.as_CFTypeRef(), 1, point.as_mut_ptr().cast())
                && AXValueGetValue(extent.as_CFTypeRef(), 2, size.as_mut_ptr().cast())
        };
        ok.then_some((point[0], point[1], size[0], size[1]))
    }

    fn press(&self) -> bool {
        let action = CFString::new("AXPress");
        // SAFETY: the element and the action name are valid.
        unsafe {
            AXUIElementPerformAction(self.0.as_CFTypeRef(), action.as_concrete_TypeRef()) == 0
        }
    }

    /// The names of the actions of the element (`AXPress`, `AXIncrement`, ...).
    fn actions(&self) -> Vec<String> {
        let mut names: CFTypeRef = std::ptr::null();
        // SAFETY: the element is valid; the call writes a new reference.
        let status = unsafe { AXUIElementCopyActionNames(self.0.as_CFTypeRef(), &mut names) };
        if status != 0 || names.is_null() {
            return Vec::new();
        }
        // SAFETY: the call returned a new reference.
        let value = unsafe { CFType::wrap_under_create_rule(names) };
        value
            .downcast::<CFArray>()
            .map(|array| {
                array
                    .iter()
                    .filter(|item| !item.is_null())
                    // SAFETY: each item is a valid CF object that the array retains.
                    .map(|item| unsafe { CFType::wrap_under_get_rule(*item) })
                    .filter_map(|item| item.downcast::<CFString>().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Whether a client can set the attribute `name`, for example `AXFocused`.
    fn settable(&self, name: &str) -> bool {
        let name = CFString::new(name);
        let mut settable = 0u8;
        // SAFETY: the element and the name are valid; the call writes one byte.
        let status = unsafe {
            AXUIElementIsAttributeSettable(
                self.0.as_CFTypeRef(),
                name.as_concrete_TypeRef(),
                &mut settable,
            )
        };
        status == 0 && settable != 0
    }

    fn role(&self) -> String {
        self.string("AXRole")
    }

    /// The name that a screen reader speaks: the title, the description, or the value of
    /// a static text.
    fn name(&self) -> String {
        let title = self.string("AXTitle");
        if !title.is_empty() {
            return title;
        }
        let description = self.string("AXDescription");
        if !description.is_empty() {
            return description;
        }
        if self.role() == "AXStaticText" {
            return self.string("AXValue");
        }
        String::new()
    }

    fn line(&self) -> String {
        let mut line = self.role();
        let subrole = self.string("AXSubrole");
        if !subrole.is_empty() {
            line.push('/');
            line.push_str(&subrole);
        }
        let name = self.name();
        if !name.is_empty() {
            line.push_str(&format!(" \"{name}\""));
        }
        let value = self.string("AXValue");
        if !value.is_empty() && value != name {
            line.push_str(&format!(" value=\"{value}\""));
        }
        let languages = self.languages();
        if !languages.is_empty() {
            line.push_str(&format!(" lang={}", languages.join(",")));
        }
        if self.flag("AXFocused") == Some(true) {
            line.push_str(" [focused]");
        }
        if self.flag("AXEnabled") == Some(false) {
            line.push_str(" [disabled]");
        }
        if let Some((x, y, w, h)) = self.frame() {
            line.push_str(&format!(" @{x:.0},{y:.0} {w:.0}x{h:.0}"));
        }
        line
    }
}

/// The roles of controls: each needs a name.
const CONTROLS: [&str; 12] = [
    "AXButton",
    "AXCheckBox",
    "AXRadioButton",
    "AXTextField",
    "AXTextArea",
    "AXLink",
    "AXMenuItem",
    "AXMenuButton",
    "AXPopUpButton",
    "AXSlider",
    "AXImage",
    "AXTab",
];

fn walk(element: &Element, depth: usize, max: usize, visit: &mut dyn FnMut(&Element, usize)) {
    visit(element, depth);
    if depth >= max {
        return;
    }
    for child in element.children() {
        walk(&child, depth + 1, max, visit);
    }
}

fn find(app: &Element, text: &str, role: Option<&str>) -> Option<Element> {
    let mut exact = None;
    let mut partial = None;
    let lower = text.to_lowercase();
    walk(app, 0, 64, &mut |e, _| {
        if exact.is_some() {
            return;
        }
        if role.is_some_and(|r| e.role() != r) {
            return;
        }
        let name = e.name();
        let value = e.string("AXValue");
        if name == text || value == text {
            exact = Some(Element(e.0.clone()));
        } else if partial.is_none()
            && (name.to_lowercase().contains(&lower) || value.to_lowercase().contains(&lower))
        {
            partial = Some(Element(e.0.clone()));
        }
    });
    exact.or(partial)
}

pub fn run(pid: i32, args: &[String]) -> ExitCode {
    // SAFETY: a plain query of the process.
    if !unsafe { AXIsProcessTrusted() } {
        eprintln!("ryn-ax-probe has no Accessibility permission");
        return ExitCode::from(3);
    }
    let app = Element::application(pid);
    let command = args.first().map(String::as_str).unwrap_or("tree");
    match command {
        "tree" => {
            let max = args.get(1).and_then(|d| d.parse().ok()).unwrap_or(40);
            walk(&app, 0, max, &mut |e, depth| {
                println!("{}{}", "  ".repeat(depth), e.line());
            });
            ExitCode::SUCCESS
        }
        "search" => search(&app, args),
        "attr" => {
            // `attr NAME`: the attribute NAME of the focused element, as Core Foundation
            // describes it, and the parameterized attributes of the element.
            let Some(element) = app.element("AXFocusedUIElement") else {
                println!("(none)");
                return ExitCode::from(1);
            };
            println!("{}", element.line());
            if let Some(name) = args.get(1) {
                println!("{name}: {:?}", element.attribute(name));
            }
            let mut names: CFTypeRef = std::ptr::null();
            // SAFETY: the element is valid; the call writes a new reference.
            let status = unsafe {
                AXUIElementCopyParameterizedAttributeNames(element.0.as_CFTypeRef(), &mut names)
            };
            if status == 0 && !names.is_null() {
                // SAFETY: the call returned a new reference.
                println!("parameterized: {:?}", unsafe {
                    CFType::wrap_under_create_rule(names)
                });
            }
            ExitCode::SUCCESS
        }
        "focused" => match app.element("AXFocusedUIElement") {
            Some(e) => {
                println!("{}", e.line());
                ExitCode::SUCCESS
            }
            None => {
                println!("(none)");
                ExitCode::from(1)
            }
        },
        "press" => {
            let Some(text) = args.get(1) else {
                eprintln!("press needs a text");
                return ExitCode::from(2);
            };
            let role = args.get(2).map(String::as_str);
            match find(&app, text, role) {
                Some(e) => {
                    println!("{}", e.line());
                    if e.press() {
                        ExitCode::SUCCESS
                    } else {
                        eprintln!("AXPress failed");
                        ExitCode::from(1)
                    }
                }
                None => {
                    eprintln!("no element named {text}");
                    ExitCode::from(1)
                }
            }
        }
        "unnamed" => {
            let mut count = 0;
            walk(&app, 0, 64, &mut |e, _| {
                let role = e.role();
                // The window buttons take their names from their subroles, and a separator
                // of a menu is an item without a title that does nothing.
                let subrole = e.string("AXSubrole");
                let system = subrole.ends_with("Button") && subrole != "AXButton";
                let separator = role == "AXMenuItem" && e.flag("AXEnabled") == Some(false);
                if CONTROLS.contains(&role.as_str()) && !system && !separator && e.name().is_empty()
                {
                    let value = e.string("AXValue");
                    let placeholder = e.string("AXPlaceholderValue");
                    if value.is_empty() && placeholder.is_empty() {
                        count += 1;
                        println!("{}", e.line());
                    }
                }
            });
            println!("{count} controls without a name");
            if count == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "walk" => {
            if let Some(code) = front_or_exit(&app) {
                return code;
            }
            // Tab until the focus comes back to the first stop, at most LIMIT times; print
            // each stop, and exit with status 1 if a stop comes twice before the cycle ends.
            let limit = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(200usize);
            let mut seen: Vec<String> = Vec::new();
            for _ in 0..limit {
                if !post_key(pid, "tab") {
                    return ExitCode::from(2);
                }
                std::thread::sleep(Duration::from_millis(250));
                let line = app
                    .element("AXFocusedUIElement")
                    .map_or("(none)".to_owned(), |e| e.line());
                if line == "(none)" && seen.is_empty() {
                    continue;
                }
                if seen.first() == Some(&line) {
                    println!("{} stops", seen.len());
                    return ExitCode::SUCCESS;
                }
                println!("{line}");
                if seen.contains(&line) {
                    println!("repeated before the cycle ended");
                    return ExitCode::from(1);
                }
                seen.push(line);
            }
            println!("no cycle after {limit} stops");
            ExitCode::from(1)
        }
        "syswalk" => {
            if let Some(code) = front_or_exit(&app) {
                return code;
            }
            // As `walk`, with Tab as a key of the keyboard for the whole system: Full
            // Keyboard Access hears it and moves its focus.
            // Full Keyboard Access lets a press go by now and then (also in System
            // Settings), and its focus on the window buttons leaves the focus of the app
            // where it was: its focus can stay on one control for up to five Tabs before it
            // goes on, in Safari as in Readwyn, so the same stop up to seven times in a row (the
            // first and up to six repeats) is one stop.
            // The element that has the focus before the first Tab need not be a stop (the
            // page of the reader is not): the cycle starts at the first other element, and
            // the start counts only if Tab comes back to it.
            let limit = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(200usize);
            let start = app
                .element("AXFocusedUIElement")
                .map_or("(none)".to_owned(), |e| e.line().replace(" [focused]", ""));
            let mut seen: Vec<String> = Vec::new();
            let mut still = 0;
            for _ in 0..limit {
                if !post_system_key("tab") {
                    return ExitCode::from(2);
                }
                std::thread::sleep(Duration::from_millis(400));
                let line = app
                    .element("AXFocusedUIElement")
                    .map_or("(none)".to_owned(), |e| e.line().replace(" [focused]", ""));
                if seen.is_empty() && (line == "(none)" || line == start) {
                    continue;
                }
                if !seen.is_empty() && seen.last() == Some(&line) && still < 6 {
                    still += 1;
                    continue;
                }
                still = 0;
                if seen.first() == Some(&line) {
                    println!("{} stops", seen.len());
                    return ExitCode::SUCCESS;
                }
                println!("{line}");
                if seen.contains(&line) {
                    println!("repeated before the cycle ended");
                    return ExitCode::from(1);
                }
                seen.push(line);
            }
            println!("no cycle after {limit} stops");
            ExitCode::from(1)
        }
        "actionless" => actionless(&app),
        "focusable" => {
            // Each control of the windows, with `focusable` if a client can set its
            // `AXFocused`, as Full Keyboard Access does to move its focus.
            let mut count = 0;
            for window in app.elements("AXWindows") {
                walk(&window, 0, 64, &mut |e, _| {
                    let role = e.role();
                    if CONTROLS.contains(&role.as_str()) && role != "AXImage" {
                        let focusable = e.settable("AXFocused");
                        count += usize::from(!focusable);
                        println!("{} {}", if focusable { "focusable" } else { "-" }, e.line());
                    }
                });
            }
            println!("{count} controls without a focus that a client can set");
            ExitCode::SUCCESS
        }
        "switch" => switch(&app, args),
        "key" => {
            // The keys go to the app, not to VoiceOver: move the VoiceOver cursor with
            // AppleScript (`tell vo cursor to move right`) and read `text under cursor of vo
            // cursor`. `content of last phrase` gives the hint ("You are currently on a
            // link…"), not the name.
            if let Some(code) = front_or_exit(&app) {
                return code;
            }
            // Each argument is one key press; after the keys, the focused element.
            for spec in &args[1..] {
                if !post_key(pid, spec) {
                    eprintln!("unknown key {spec}");
                    return ExitCode::from(2);
                }
                std::thread::sleep(Duration::from_millis(250));
            }
            match app.element("AXFocusedUIElement") {
                Some(e) => println!("{}", e.line()),
                None => println!("(none)"),
            }
            ExitCode::SUCCESS
        }
        "syskey" => {
            // Keys of the keyboard for the system: VoiceOver hears them, as it does not hear
            // the keys of `key`. The rotor of VoiceOver takes the arrow keys and Return of
            // `syskey`: no VNC is needed. The rotor opens on the menu that was used last, and
            // the first down arrow goes to the first item. VoiceOver says "On item NAME" for a
            // menu with a current item, not the name of the menu.
            for spec in &args[1..] {
                if !post_system_key(spec) {
                    eprintln!("unknown key {spec}");
                    return ExitCode::from(2);
                }
                std::thread::sleep(Duration::from_millis(250));
            }
            ExitCode::SUCCESS
        }
        "move" | "click" => {
            // A pointer event of the system at a point of the screen, without VNC: a
            // control that takes no AXPress (the target chooser of Accessibility
            // Inspector).
            let (Some(x), Some(y)) = (
                args.get(1).and_then(|s| s.parse::<f64>().ok()),
                args.get(2).and_then(|s| s.parse::<f64>().ok()),
            ) else {
                eprintln!("{command} needs X and Y");
                return ExitCode::from(2);
            };
            let kinds: &[u32] = if command == "click" { &[5, 1, 2] } else { &[5] };
            for kind in kinds {
                post_mouse(*kind, x, y);
                std::thread::sleep(Duration::from_millis(80));
            }
            println!("{command} {x} {y}");
            ExitCode::SUCCESS
        }
        "wait" => {
            let Some(text) = args.get(1) else {
                eprintln!("wait needs a text");
                return ExitCode::from(2);
            };
            let seconds = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(10);
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(seconds) {
                if let Some(e) = find(&app, text, None) {
                    println!("{}", e.line());
                    return ExitCode::SUCCESS;
                }
                std::thread::sleep(Duration::from_millis(250));
            }
            eprintln!("no element named {text} after {seconds} s");
            ExitCode::from(1)
        }
        other => {
            eprintln!("unknown command {other}");
            ExitCode::from(2)
        }
    }
}

/// `actionless`: each control of the windows of the app that Voice Control and Switch
/// Control cannot use: a control without the action `AXPress` (a slider without
/// `AXIncrement`; a text field is used by its focus). It prints each control with its
/// actions, and exits with status 1 if one has none.
fn actionless(app: &Element) -> ExitCode {
    let mut checked = 0;
    let mut faults = 0;
    for window in app.elements("AXWindows") {
        walk(&window, 0, 64, &mut |e, _| {
            let role = e.role();
            if !CONTROLS.contains(&role.as_str()) || role == "AXImage" {
                return;
            }
            if e.frame().is_none_or(|(_, _, w, h)| w < 1.0 || h < 1.0) {
                return;
            }
            checked += 1;
            let actions = e.actions();
            let usable = match role.as_str() {
                "AXTextField" | "AXTextArea" => true,
                "AXSlider" => actions.iter().any(|a| a == "AXIncrement"),
                _ => actions.iter().any(|a| a == "AXPress"),
            };
            if !usable {
                faults += 1;
                println!("{} actions={actions:?}", e.line());
            }
        });
    }
    println!("{checked} controls, {faults} without an action");
    if faults == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// `switch LABEL [on|off]`: the switch (a check box) in the row of the text LABEL, as in
/// System Settings, where a switch has no name of its own. With `on` or `off` it presses
/// the switch if its state differs. It prints the state.
fn switch(app: &Element, args: &[String]) -> ExitCode {
    let Some(label) = args.get(1) else {
        eprintln!("switch needs the text of its row");
        return ExitCode::from(2);
    };
    let wanted = match args.get(2).map(String::as_str) {
        Some("on") => Some(true),
        Some("off") => Some(false),
        None => None,
        Some(other) => {
            eprintln!("switch takes on or off, not {other}");
            return ExitCode::from(2);
        }
    };
    let mut text = None;
    let mut boxes = Vec::new();
    walk(app, 0, 64, &mut |e, _| {
        let role = e.role();
        if role == "AXStaticText" && text.is_none() && e.name() == *label {
            text = e.frame();
        } else if role == "AXCheckBox"
            && let Some(frame) = e.frame()
        {
            boxes.push((Element(e.0.clone()), frame));
        }
    });
    let Some((tx, ty, _, th)) = text else {
        eprintln!("no text {label}");
        return ExitCode::from(1);
    };
    let middle = ty + th / 2.0;
    let found = boxes
        .into_iter()
        .filter(|(_, (x, y, _, h))| *x > tx && (y + h / 2.0 - middle).abs() <= 12.0)
        .min_by(|a, b| {
            let da = (a.1.1 + a.1.3 / 2.0 - middle).abs();
            let db = (b.1.1 + b.1.3 / 2.0 - middle).abs();
            da.total_cmp(&db)
        });
    let Some((element, (x, y, w, h))) = found else {
        eprintln!("no switch in the row of {label}");
        return ExitCode::from(1);
    };
    let state = |e: &Element| e.string("AXValue") == "1";
    if let Some(wanted) = wanted
        && state(&element) != wanted
        && !element.press()
    {
        // A switch that takes no AXPress takes a click of the system.
        for kind in [5, 1, 2] {
            post_mouse(kind, x + w / 2.0, y + h / 2.0);
            std::thread::sleep(Duration::from_millis(80));
        }
    }
    std::thread::sleep(Duration::from_millis(500));
    println!("{label}: {}", if state(&element) { "on" } else { "off" });
    ExitCode::SUCCESS
}

/// The time that the system has to make the app the frontmost app.
const FRONT_LIMIT: Duration = Duration::from_secs(3);

/// Makes the app the frontmost app, so that its key window takes the keys, and waits until
/// the app says `AXFrontmost`. An error if the call fails or the app does not come to the
/// front in [`FRONT_LIMIT`].
fn set_front(app: &Element) -> Result<(), String> {
    if app.flag("AXFrontmost") == Some(true) {
        return Ok(());
    }
    let front = CFString::new("AXFrontmost");
    // SAFETY: the element, the name, and the boolean are valid.
    let status = unsafe {
        AXUIElementSetAttributeValue(
            app.0.as_CFTypeRef(),
            front.as_concrete_TypeRef(),
            CFBoolean::true_value().as_CFTypeRef(),
        )
    };
    if status != 0 {
        return Err(format!("AXFrontmost failed ({status})"));
    }
    let start = std::time::Instant::now();
    while start.elapsed() < FRONT_LIMIT {
        if app.flag("AXFrontmost") == Some(true) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    Err(format!(
        "the app did not come to the front in {} s",
        FRONT_LIMIT.as_secs()
    ))
}

/// [`set_front`] for a command of the program: an error ends the command.
fn front_or_exit(app: &Element) -> Option<ExitCode> {
    match set_front(app) {
        Ok(()) => None,
        Err(e) => {
            eprintln!("{e}");
            Some(ExitCode::from(1))
        }
    }
}

/// `search KEY [previous]`: ask the first window and the elements of its first two levels
/// for `AXUIElementsForSearchPredicate` with the search key KEY (for example
/// `AXHeadingSearchKey`), as the rotor of VoiceOver asks, and print the answer of each.
fn search(app: &Element, args: &[String]) -> ExitCode {
    use core_foundation::dictionary::CFDictionary;
    use core_foundation::number::CFNumber;
    let Some(key) = args.get(1) else {
        eprintln!("search needs a search key, for example AXHeadingSearchKey");
        return ExitCode::from(2);
    };
    let direction = if args.get(2).is_some_and(|d| d == "previous") {
        "AXDirectionPrevious"
    } else {
        "AXDirectionNext"
    };
    let pairs: Vec<(CFType, CFType)> = vec![
        (
            CFString::new("AXSearchKey").as_CFType(),
            CFString::new(key).as_CFType(),
        ),
        (
            CFString::new("AXDirection").as_CFType(),
            CFString::new(direction).as_CFType(),
        ),
        (
            CFString::new("AXResultsLimit").as_CFType(),
            CFNumber::from(-1i64).as_CFType(),
        ),
    ];
    let parameter = CFDictionary::from_CFType_pairs(&pairs).as_CFType();
    let Some(window) = app.elements("AXWindows").into_iter().next() else {
        eprintln!("the app has no window");
        return ExitCode::from(1);
    };
    let mut asked = vec![window];
    for child in asked[0].children() {
        let grandchildren = child.children();
        asked.push(child);
        asked.extend(grandchildren);
    }
    let mut found_any = false;
    for element in &asked {
        let count = element
            .parameterized("AXUIElementCountForSearchPredicate", &parameter)
            .ok()
            .and_then(|n| n.downcast::<CFNumber>())
            .and_then(|n| n.to_i64());
        match element.parameterized("AXUIElementsForSearchPredicate", &parameter) {
            Ok(value) => {
                let found: Vec<Element> = value
                    .downcast::<CFArray>()
                    .map(|array| {
                        array
                            .iter()
                            .filter(|item| !item.is_null())
                            // SAFETY: each item of the array is a valid CF object that the
                            // array retains.
                            .map(|item| Element(unsafe { CFType::wrap_under_get_rule(*item) }))
                            // AppKit gives each result as a dictionary with the element
                            // under `AXSearchResultElement`.
                            .map(|item| search_result_element(&item.0).unwrap_or(item))
                            .collect()
                    })
                    .unwrap_or_default();
                println!("{} gives {} (count {count:?})", element.line(), found.len());
                for e in &found {
                    let line = e.line();
                    if line.is_empty() {
                        // Not an element that answers: its description tells what it is.
                        println!("  ? {:?}", e.0);
                    } else {
                        println!("  {line}");
                    }
                }
                found_any |= !found.is_empty();
            }
            Err(status) => println!("{} gives error {status}", element.line()),
        }
    }
    if found_any {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// The element of a result of `AXUIElementsForSearchPredicate`: AppKit gives a dictionary
/// with the element under `AXSearchResultElement`.
fn search_result_element(item: &CFType) -> Option<Element> {
    use core_foundation::dictionary::CFDictionary;
    let dictionary = item.downcast::<CFDictionary>()?;
    let key = CFString::new("AXSearchResultElement");
    let value = dictionary.find(key.as_CFTypeRef().cast())?;
    // SAFETY: the dictionary holds a valid CF object under the key, and retains it.
    Some(Element(unsafe { CFType::wrap_under_get_rule(*value) }))
}

/// The deepest level of the tree that a snapshot reads.
const MAX_DEPTH: usize = 64;

/// The tree of one app through the AX API, for a program that drives the app: the journeys
/// of `tools/journeys`.
pub struct App {
    pid: i32,
    app: Element,
    /// The elements of the last snapshot, by the id of their node.
    elements: RefCell<Vec<Element>>,
}

impl App {
    /// The app of the process `pid`. An error without the Accessibility permission.
    pub fn connect(pid: u32) -> Result<App, String> {
        // SAFETY: a plain query of the process.
        if !unsafe { AXIsProcessTrusted() } {
            return Err("this program has no Accessibility permission".to_owned());
        }
        let pid = i32::try_from(pid).map_err(|e| e.to_string())?;
        Ok(App {
            pid,
            app: Element::application(pid),
            elements: RefCell::new(Vec::new()),
        })
    }

    /// A snapshot of the tree: the application and its windows, without the menu bar. The
    /// children of a document are not read ([`is_document`]). A read that fails (the app
    /// does not answer in the messaging timeout, or it ended) makes the snapshot an error,
    /// never a smaller tree: only an element that went away during the walk is left out.
    pub fn snapshot(&self) -> Result<Node, String> {
        let mut elements = Vec::new();
        self.app
            .checked("AXRole")
            .map_err(|status| format!("the app does not answer: AXRole failed ({status})"))?;
        let mut root = node_of(&self.app, &mut elements);
        root.active = self.app.flag("AXFrontmost") == Some(true);
        let windows = self
            .app
            .checked_elements("AXWindows")
            .map_err(|status| format!("the app does not answer: AXWindows failed ({status})"))?;
        for window in windows {
            if let Some(node) = read_node(&window, 1, &mut elements)? {
                root.children.push(node);
            }
        }
        *self.elements.borrow_mut() = elements;
        Ok(root)
    }

    fn element(&self, id: usize) -> Result<Element, String> {
        self.elements
            .borrow()
            .get(id)
            .map(|e| Element(e.0.clone()))
            .ok_or_else(|| format!("no node {id} in the last snapshot"))
    }

    /// Presses the node `id` of the last snapshot (`AXPress`).
    pub fn press(&self, id: usize) -> Result<(), String> {
        if self.element(id)?.press() {
            Ok(())
        } else {
            Err("AXPress failed".to_owned())
        }
    }

    /// Gives the keyboard focus to the node `id` of the last snapshot (`AXFocused`).
    pub fn focus(&self, id: usize) -> Result<(), String> {
        let element = self.element(id)?;
        let focused = CFString::new("AXFocused");
        // SAFETY: the element, the name, and the boolean are valid.
        let status = unsafe {
            AXUIElementSetAttributeValue(
                element.0.as_CFTypeRef(),
                focused.as_concrete_TypeRef(),
                CFBoolean::true_value().as_CFTypeRef(),
            )
        };
        if status == 0 {
            Ok(())
        } else {
            Err(format!("AXFocused failed ({status})"))
        }
    }

    /// Makes the app the frontmost app, then presses a key with its modifiers, for example
    /// `cmd-q`, `shift-tab`, or `right`.
    pub fn key(&self, spec: &str) -> Result<(), String> {
        set_front(&self.app)?;
        if post_key(self.pid, spec) {
            Ok(())
        } else {
            Err(format!("unknown key {spec}"))
        }
    }

    /// Clicks the middle of the node `id` of the last snapshot with the pointer of the
    /// system, after the app comes to the front.
    pub fn click(&self, id: usize) -> Result<(), String> {
        let element = self.element(id)?;
        let (x, y, w, h) = element
            .frame()
            .ok_or_else(|| "the node has no bounds".to_owned())?;
        set_front(&self.app)?;
        for kind in [5, 1, 2] {
            post_mouse(kind, x + w / 2.0, y + h / 2.0);
        }
        Ok(())
    }

    /// The selected text of the node `id` of the last snapshot (`AXSelectedText`): empty
    /// if nothing is selected.
    pub fn selected_text(&self, id: usize) -> Result<String, String> {
        Ok(self.element(id)?.string("AXSelectedText"))
    }

    /// Presses a key as the keyboard does, to the window that has the focus of the system:
    /// a panel of the system, such as the open dialog, takes no key that goes to the app.
    pub fn system_key(&self, spec: &str) -> Result<(), String> {
        if post_system_key(spec) {
            Ok(())
        } else {
            Err(format!("unknown key {spec}"))
        }
    }

    /// Types `text` as [`App::type_text`] does, to the window that has the focus of the
    /// system.
    pub fn system_type(&self, text: &str) -> Result<(), String> {
        post_text(None, text)
    }

    /// Makes the app the frontmost app, then types `text`, one character at a time, as an
    /// input method does: each event carries its character, whatever the layout.
    pub fn type_text(&self, text: &str) -> Result<(), String> {
        set_front(&self.app)?;
        post_text(Some(self.pid), text)
    }
}

/// Posts `text` one character at a time: to the process `pid`, or to the system.
fn post_text(pid: Option<i32>, text: &str) -> Result<(), String> {
    for c in text.chars() {
        let mut units = [0u16; 2];
        let units = c.encode_utf16(&mut units);
        for down in [true, false] {
            // SAFETY: a new event from a null source; it is posted and released.
            unsafe {
                let event = CGEventCreateKeyboardEvent(std::ptr::null(), 0, down);
                if event.is_null() {
                    return Err("no keyboard event".to_owned());
                }
                CGEventKeyboardSetUnicodeString(event, units.len(), units.as_ptr());
                match pid {
                    Some(pid) => CGEventPostToPid(pid, event),
                    None => CGEventPost(0, event),
                }
                core_foundation::base::CFRelease(event);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    Ok(())
}

/// One node of a snapshot, without its children.
fn node_of(element: &Element, elements: &mut Vec<Element>) -> Node {
    let id = elements.len();
    elements.push(Element(element.0.clone()));
    let native_role = element.role();
    let subrole = element.string("AXSubrole");
    let name = element.name();
    let value = element.string("AXValue");
    let description = element.string("AXDescription");
    Node {
        id,
        role: mac_role(&native_role, &subrole),
        native_role,
        name,
        value,
        description,
        focused: element.flag("AXFocused") == Some(true),
        enabled: element.flag("AXEnabled") != Some(false),
        active: element.flag("AXMain") == Some(true),
        bounds: element.frame().map(|(x, y, width, height)| Rect {
            x,
            y,
            width,
            height,
        }),
        children: Vec::new(),
    }
}

/// The AX error of an element that went away (`kAXErrorInvalidUIElement`).
const AX_ERROR_GONE: i32 = -25202;

/// The node of `element` with its children, `None` if it went away during the walk, and an
/// error for any other failed read.
fn read_node(
    element: &Element,
    depth: usize,
    elements: &mut Vec<Element>,
) -> Result<Option<Node>, String> {
    match element.checked("AXRole") {
        Err(AX_ERROR_GONE) => return Ok(None),
        Err(status) => return Err(format!("AXRole failed ({status})")),
        Ok(_) => {}
    }
    let mut node = node_of(element, elements);
    if is_document(&node.role) || depth >= MAX_DEPTH {
        return Ok(Some(node));
    }
    let children = match element.checked_elements("AXChildren") {
        Err(AX_ERROR_GONE) => return Ok(None),
        Err(status) => return Err(format!("AXChildren of {} failed ({status})", node.role)),
        Ok(children) => children,
    };
    for child in children {
        if let Some(child) = read_node(&child, depth + 1, elements)? {
            node.children.push(child);
        }
    }
    Ok(Some(node))
}
