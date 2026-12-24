pub fn alert_text(reason: &str) -> (&'static str, String) {
    (
        ryn_text::text!("window-start-failed-title"),
        ryn_text::text!("window-start-failed-text", reason = reason),
    )
}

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
pub const ALERT_ARG: &str = "--start-failed";

/// The new program holds no libraries and no socket while the alert shows: Rust opens each file
/// with `O_CLOEXEC`.
#[cfg(target_os = "linux")]
fn show(title: &str, text: &str) {
    use std::os::unix::process::CommandExt;
    if let Ok(program) = std::env::current_exe() {
        let error = std::process::Command::new(ryn_api::child::executable(&program))
            .args([ALERT_ARG, title, text])
            .exec();
        eprintln!("readwyn: the alert has no process of its own: {error}");
    }
    let _ = crate::notification_linux::show_until_closed(title, text);
}

#[cfg(target_os = "linux")]
pub fn show_if_wanted(args: &[std::ffi::OsString]) {
    if let [_, arg, title, text] = args
        && arg == ALERT_ARG
    {
        let (title, text) = (title.to_string_lossy(), text.to_string_lossy());
        let _ = crate::notification_linux::show_until_closed(&title, &text);
        std::process::exit(1);
    }
}

#[cfg(test)]
#[path = "start_failure_tests.rs"]
mod tests;
