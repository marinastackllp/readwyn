//! The alert of a start of the app that failed (`StartFailed.dc.html`, `docs/features.md`,
//! "A start that fails"). The app has no window yet, or the system refused the window, so
//! the alert is an alert of the system: `NSAlert` on macOS, `MessageBoxW` on Windows, and a
//! notification of the desktop on Linux. The reason also goes to the standard error.

/// The title and the text of the alert of a start that failed for `reason`.
pub fn alert_text(reason: &str) -> (&'static str, String) {
    (
        ryn_text::text!("window-start-failed-title"),
        ryn_text::text!("window-start-failed-text", reason = reason),
    )
}

/// Shows the alert of a start that failed for `reason`, and ends the app with status 1
/// after the user closes it.
pub fn fail(reason: &str) -> ! {
    let (title, text) = alert_text(reason);
    eprintln!("{title}: {reason}");
    show(title, &text);
    std::process::exit(1);
}

#[cfg(target_os = "macos")]
fn show(title: &str, text: &str) {
    use std::ffi::CString;

    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};

    fn string(text: &str) -> *mut Object {
        let text = CString::new(text.replace('\0', "")).expect("`replace` removed each NUL");
        // SAFETY: NSString copies the C string.
        unsafe { msg_send![class!(NSString), stringWithUTF8String: text.as_ptr()] }
    }
    // SAFETY: the calls run on the main thread, before any other use of AppKit. `runModal`
    // runs its own event loop until the user presses the button.
    unsafe {
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let _: () = msg_send![app, activateIgnoringOtherApps: true];
        let alert: *mut Object = msg_send![class!(NSAlert), new];
        let _: () = msg_send![alert, setMessageText: string(title)];
        let _: () = msg_send![alert, setInformativeText: string(text)];
        let _: *mut Object = msg_send![
            alert,
            addButtonWithTitle: string(ryn_text::text!("window-start-failed-quit"))
        ];
        let _: isize = msg_send![alert, runModal];
    }
}

#[cfg(windows)]
fn show(title: &str, text: &str) {
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
    use windows::core::HSTRING;
    // SAFETY: both strings live until the call returns; no owner window.
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(text),
            &HSTRING::from(title),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
fn show(_: &str, _: &str) {}

#[cfg(target_os = "linux")]
fn show(title: &str, text: &str) {
    // Not UI text: the ID of the app for the desktop.
    let app_id = "com.readwyn.Readwyn";
    let _ = notify_rust::Notification::new()
        .appname(ryn_text::text!("agent-app-name"))
        .icon(app_id)
        .hint(notify_rust::Hint::DesktopEntry(app_id.to_owned()))
        .summary(title)
        .body(&ryn_parse::escape::text(text))
        .show();
}

#[cfg(test)]
#[path = "start_failure_tests.rs"]
mod tests;
