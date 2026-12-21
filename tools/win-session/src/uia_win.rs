//! The calls of UI Automation for `ryn-win-session uia` (`uia.rs`): it finds the window,
//! walks its control view, and prints one line for each element.

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomationElement, IUIAutomationElement2,
    IUIAutomationElement8, IUIAutomationTreeWalker, IUIAutomationValuePattern, UIA_ValuePatternId,
};
use windows::Win32::UI::WindowsAndMessaging::GetWindowTextW;
use windows::core::Interface;

use crate::uia::{Element, line, title_matches};

/// The deepest level that the dump walks, so that a cycle in a broken tree ends.
const MAX_DEPTH: usize = 64;
/// The most elements that the dump prints.
const MAX_ELEMENTS: usize = 20_000;

/// Prints the tree of the first visible top-level window whose title contains `title`.
pub fn dump(title: &str) -> Result<(), String> {
    let hwnd = find_window(title)?;
    // SAFETY: COM is initialized for this thread before the first COM call; a second
    // initialization fails harmlessly, and the error of `CoCreateInstance` then tells.
    let automation: IUIAutomation = unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
    }
    .map_err(|e| format!("CUIAutomation: {e}"))?;
    // SAFETY: `hwnd` is a window that `EnumWindows` gave.
    let root = unsafe { automation.ElementFromHandle(hwnd) }
        .map_err(|e| format!("ElementFromHandle: {e}"))?;
    // SAFETY: no preconditions.
    let walker =
        unsafe { automation.ControlViewWalker() }.map_err(|e| format!("ControlViewWalker: {e}"))?;
    let mut count = 0;
    walk(&walker, &root, 0, &mut count);
    if count >= MAX_ELEMENTS {
        eprintln!("ryn-win-session: the dump stopped after {MAX_ELEMENTS} elements");
    }
    Ok(())
}

/// Prints `element` at `depth`, then its children in the control view.
fn walk(
    walker: &IUIAutomationTreeWalker,
    element: &IUIAutomationElement,
    depth: usize,
    count: &mut usize,
) {
    if *count >= MAX_ELEMENTS {
        return;
    }
    *count += 1;
    println!("{}", line(depth, &read(element)));
    if depth >= MAX_DEPTH {
        return;
    }
    // SAFETY: the walker and the element are valid COM objects. UI Automation gives an
    // error or no element when there is no child or no next sibling.
    let mut child = unsafe { walker.GetFirstChildElement(element) }.ok();
    while let Some(next) = child {
        walk(walker, &next, depth + 1, count);
        if *count >= MAX_ELEMENTS {
            return;
        }
        // SAFETY: as above.
        child = unsafe { walker.GetNextSiblingElement(&next) }.ok();
    }
}

/// The properties of `element` that the dump shows. A property that UI Automation does not
/// give takes its default.
fn read(element: &IUIAutomationElement) -> Element {
    // SAFETY: each call reads a property of a valid COM object.
    unsafe {
        let value = element
            .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
            .ok()
            .and_then(|pattern| pattern.CurrentValue().ok())
            .map(|value| value.to_string());
        let heading_level = element
            .cast::<IUIAutomationElement8>()
            .ok()
            .and_then(|e| e.CurrentHeadingLevel().ok())
            .map(|level| level.0);
        let live = element
            .cast::<IUIAutomationElement2>()
            .ok()
            .and_then(|e| e.CurrentLiveSetting().ok())
            .map_or(0, |live| live.0);
        Element {
            control_type: element.CurrentControlType().map_or(0, |t| t.0),
            name: element
                .CurrentName()
                .map(|name| name.to_string())
                .unwrap_or_default(),
            value,
            heading_level,
            live,
            focused: element.CurrentHasKeyboardFocus().is_ok_and(|b| b.as_bool()),
            focusable: element
                .CurrentIsKeyboardFocusable()
                .is_ok_and(|b| b.as_bool()),
        }
    }
}

/// The first visible top-level window whose title contains `title`.
fn find_window(title: &str) -> Result<HWND, String> {
    crate::win::visible_windows()?
        .into_iter()
        .find(|hwnd| {
            let mut text = [0u16; 512];
            // SAFETY: `hwnd` is a window that `EnumWindows` gave, and the buffer has
            // its length.
            let n = unsafe { GetWindowTextW(*hwnd, &mut text) };
            let n = usize::try_from(n).unwrap_or(0).min(text.len());
            title_matches(&String::from_utf16_lossy(&text[..n]), title)
        })
        .ok_or_else(|| format!("no visible window whose title contains {title:?}"))
}
