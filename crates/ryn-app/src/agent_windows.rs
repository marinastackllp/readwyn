//! The background server on Windows: the icon in the notification area, the toasts, and
//! the start of the app.
//!
//! - The icon is `Shell_NotifyIconW` on a hidden window of this thread. It shows while the
//!   setting "Show the Readwyn icon in the notification area" is on. A click on it, with
//!   either button, opens its menu (`TrackPopupMenu`), with the items of the menu of the
//!   Linux tray (`WindowsTray.dc.html`). Explorer that starts again sends `TaskbarCreated`:
//!   the icon goes back.
//! - A request to pair or for more access is a toast (`Windows.UI.Notifications`) with the
//!   buttons Allow and Deny. The toast of a request has the tag of the request: a newer
//!   toast of the same request takes its place. The AppUserModelID and the Start shortcut
//!   come from the package.
//! - The app with a window holds the named mutex `Local\com.readwyn.Readwyn`
//!   (`crate::instance`). If the mutex exists, the server sets `ServerStatus::show`, as on
//!   macOS, and lets the app come to the front (`AllowSetForegroundWindow`). If the app does
//!   not run, the server starts `readwyn.exe --open URL`, detached. The 10 s rule against a
//!   second instance applies too (`crate::agent`).
//!
//! More rules (`WindowsTray.dc.html`):
//! - The icon is the icon of the program. It shows while Readwyn server is on and the
//!   setting is on (`ServerConfig::menu_bar_icon`). The status lines are disabled items of
//!   the menu of Windows, without the dot and the bold of the board.
//! - "Don’t show this icon" hides the icon, shows the notification "The notification area
//!   icon is hidden" with "To show it again, open Settings › Other devices.", and opens the
//!   app at `readwyn://server/menu-bar`.
//! - The package gives the toasts their app (the AppUserModelID) and its icon. A request has
//!   the buttons Allow and Deny, in this order, with the same texts as on macOS. Allow and
//!   Deny answer only the request that the toast shows, as on macOS. A click on the toast
//!   itself opens the app at `readwyn://server`. Outside the package, Windows shows no
//!   toast: the server writes the title and the body to standard error.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicIsize, Ordering};

use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::{
    ToastActivatedEventArgs, ToastNotification, ToastNotificationManager,
};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION,
    NOTIFYICON_VERSION_4, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DispatchMessageW,
    GetCursorPos, GetMessageW, GetSystemMetrics, HICON, IMAGE_ICON, LR_SHARED, LoadImageW,
    MF_GRAYED, MF_SEPARATOR, MF_STRING, MSG, PostMessageW, RegisterClassW, RegisterWindowMessageW,
    SM_CXSMICON, SM_CYSMICON, SetForegroundWindow, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    TrackPopupMenu, TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP, WM_CONTEXTMENU,
    WM_LBUTTONUP, WM_NULL, WNDCLASSW,
};
use windows::core::{HSTRING, Interface, PCWSTR, w};

use super::*;

/// The window reads a page from the status to come to the front. An "Open Readwyn"
/// without a page asks for this URL, which shows no page.
pub const FRONT_URL: Option<&str> = Some("readwyn://");

/// The message of the icon to the hidden window.
const WM_TRAY: u32 = WM_APP + 1;
/// The message that asks the hidden window to follow the settings and the status.
const WM_REFRESH: u32 = WM_APP + 2;
/// The id of the one icon of the window.
const ICON_ID: u32 = 1;

/// The hidden window of the icon, once `run` made it.
static WINDOW: AtomicIsize = AtomicIsize::new(0);
/// True while the icon is in the notification area.
static SHOWN: Mutex<bool> = Mutex::new(false);
/// The toasts that show, by the tag of their request. A toast that a newer one replaces
/// leaves the map.
static TOASTS: Mutex<Option<HashMap<String, ToastNotification>>> = Mutex::new(None);

/// True if the app with a window runs: it holds the named mutex of `crate::instance`. It
/// then reads the page from the status of the server and comes to the front.
pub fn activate_app() -> bool {
    use windows::Win32::System::Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE};
    // SAFETY: the name is a static wide string; the handle closes below.
    match unsafe {
        OpenMutexW(
            SYNCHRONIZATION_SYNCHRONIZE,
            false,
            w!("Local\\com.readwyn.Readwyn"),
        )
    } {
        Ok(handle) => {
            // SAFETY: the handle is open, and only this function holds it.
            let _ = unsafe { windows::Win32::Foundation::CloseHandle(handle) };
            true
        }
        Err(_) => false,
    }
}

/// Windows has no app bundle: `open_app` starts the program itself.
pub fn launch_app(_bundle: &Path, urls: &[String]) {
    launch_binary(urls);
}

/// Starts the app: the program itself, with `--open URL` for each URL, detached from this
/// process, so that it keeps running if this process stops.
pub fn launch_binary(urls: &[String]) {
    use std::os::windows::process::CommandExt;
    /// `DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP`.
    const DETACHED: u32 = 0x0000_0008 | 0x0000_0200;
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let mut command = std::process::Command::new(exe);
    for url in urls {
        command.arg("--open").arg(url);
    }
    command
        .stdin(std::process::Stdio::null())
        .creation_flags(DETACHED);
    if let Err(error) = command.spawn() {
        eprintln!("Readwyn could not start: {error}");
    }
}

/// Follows the settings and the status on the thread of the window: a change can come
/// from any thread.
pub fn refresh_on_main_thread() {
    let window = WINDOW.load(Ordering::Acquire);
    if window != 0 {
        // SAFETY: the window lives as long as the process.
        let _ = unsafe { PostMessageW(Some(HWND(window as _)), WM_REFRESH, WPARAM(0), LPARAM(0)) };
    }
}

/// The data of the icon, with the icon of the program (resource 1) at the size of a small
/// icon.
fn icon_data(window: HWND) -> NOTIFYICONDATAW {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: ICON_ID,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP,
        uCallbackMessage: WM_TRAY,
        ..Default::default()
    };
    // SAFETY: the module of this process has the icon as resource 1
    // (`windows/app/readwyn.rc`); a shared icon needs no release.
    unsafe {
        if let Ok(module) = GetModuleHandleW(None)
            && let Ok(icon) = LoadImageW(
                Some(module.into()),
                PCWSTR(1 as _),
                IMAGE_ICON,
                GetSystemMetrics(SM_CXSMICON),
                GetSystemMetrics(SM_CYSMICON),
                LR_SHARED,
            )
        {
            data.hIcon = HICON(icon.0);
        }
    }
    let tip: Vec<u16> = ryn_text::text!("agent-name").encode_utf16().collect();
    let n = tip.len().min(data.szTip.len() - 1);
    data.szTip[..n].copy_from_slice(&tip[..n]);
    data
}

/// Shows or hides the icon as the setting says.
fn refresh(window: HWND) {
    let Some(state) = STATE.get() else { return };
    let show = state.server.config().menu_bar_icon;
    let mut shown = SHOWN.lock();
    let mut data = icon_data(window);
    // SAFETY: `data` is a valid NOTIFYICONDATAW of this window.
    unsafe {
        match (show, *shown) {
            (true, false) => {
                if Shell_NotifyIconW(NIM_ADD, &data).as_bool() {
                    data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
                    let _ = Shell_NotifyIconW(NIM_SETVERSION, &data);
                    *shown = true;
                }
            }
            (true, true) => {
                let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
            }
            (false, true) => {
                let _ = Shell_NotifyIconW(NIM_DELETE, &data);
                *shown = false;
            }
            (false, false) => {}
        }
    }
}

/// The menu of the icon at the pointer. One menu for both buttons: the right-click menu
/// of macOS has no counterpart, and its item is in this menu.
fn show_menu(window: HWND) {
    let Some(state) = STATE.get() else { return };
    let entries = super::menu_entries(&state.server.status());
    let mut actions = Vec::new();
    // SAFETY: the menu is destroyed below; each label lives until the item is appended.
    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        for entry in entries {
            let (flags, label, action) = match entry {
                MenuEntry::Status(label) | MenuEntry::Line(label) => {
                    (MF_STRING | MF_GRAYED, label, None)
                }
                MenuEntry::Action(label, action) => (MF_STRING, label.to_owned(), Some(action)),
                MenuEntry::Separator => (MF_SEPARATOR, String::new(), None),
            };
            let id = match action {
                Some(action) => {
                    actions.push(action);
                    actions.len()
                }
                None => 0,
            };
            let text = HSTRING::from(label);
            let _ = AppendMenuW(menu, flags, id, &text);
        }
        let mut at = POINT::default();
        let _ = GetCursorPos(&mut at);
        // The menu closes when the user clicks elsewhere only if its window is in front.
        let _ = SetForegroundWindow(window);
        let chosen = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
            at.x,
            at.y,
            None,
            window,
            None,
        );
        let _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        let index = usize::try_from(chosen.0).unwrap_or(0);
        if let Some(action) = index.checked_sub(1).and_then(|i| actions.get(i)).copied() {
            // The action can wait for the server: it runs on its own thread.
            std::thread::spawn(move || perform(action));
        }
    }
}

fn perform(action: MenuAction) {
    match action {
        MenuAction::OpenApp => super::open_app(None),
        MenuAction::PairDevice => super::open_app(Some("readwyn://server/pair")),
        MenuAction::ConnectedDevices => super::open_app(Some("readwyn://server")),
        MenuAction::TurnOff => super::turn_off(),
        MenuAction::HideIcon => {
            if let Some(state) = STATE.get() {
                let _ = state.server.set_menu_bar_icon(false);
            }
            refresh_on_main_thread();
            let (title, body) = super::hidden_notification();
            notify_text("hidden", title, body);
            // The toasts can be off: the app shows the setting too.
            super::open_app(Some("readwyn://server/menu-bar"));
        }
    }
}

/// The XML of a toast: the title, the body, and the buttons Allow and Deny of a request.
fn toast_xml(title: &str, body: &str, request: bool) -> String {
    let text = |s: &str| ryn_parse::escape::text(s);
    let actions = if request {
        format!(
            "<actions><action content=\"{}\" arguments=\"allow\" activationType=\"foreground\"/>\
             <action content=\"{}\" arguments=\"deny\" activationType=\"foreground\"/></actions>",
            text(ryn_text::text!("agent-allow")),
            text(ryn_text::text!("agent-deny")),
        )
    } else {
        String::new()
    };
    format!(
        "<toast launch=\"default\"><visual><binding template=\"ToastGeneric\"><text>{}</text>\
         <text>{}</text></binding></visual>{actions}</toast>",
        text(title),
        text(body),
    )
}

/// The request of a toast: what its answer goes to.
#[derive(Debug, Clone)]
struct Request {
    kind: RequestKind,
    id: String,
    key: String,
}

/// Shows a toast. A toast of a request has the tag of the request, and its buttons answer
/// it. Without a package (a build outside the package), Windows shows no toast: the
/// title and the body go to stderr.
fn toast(title: &str, body: &str, request: Option<Request>) {
    let shown = (|| -> windows::core::Result<()> {
        let xml = XmlDocument::new()?;
        xml.LoadXml(&HSTRING::from(toast_xml(title, body, request.is_some())))?;
        let toast = ToastNotification::CreateToastNotification(&xml)?;
        let tag = request
            .as_ref()
            .map(|r| format!("{}-{}", r.kind.as_str(), r.id));
        if let Some(tag) = &tag {
            toast.SetTag(&HSTRING::from(tag.as_str()))?;
            toast.SetGroup(&HSTRING::from("requests"))?;
        }
        if let Some(request) = request.clone() {
            let tag = tag.clone().unwrap_or_default();
            toast.Activated(&TypedEventHandler::new(
                move |_, args: windows::core::Ref<'_, windows::core::IInspectable>| {
                    let action = args
                        .ok()
                        .and_then(|a| a.cast::<ToastActivatedEventArgs>())
                        .and_then(|a| a.Arguments())
                        .map(|a| a.to_string())
                        .unwrap_or_default();
                    super::answer_shown(
                        request.kind,
                        &request.id,
                        Some(&request.key),
                        super::answer_of(&action),
                    );
                    if let Some(toasts) = TOASTS.lock().as_mut() {
                        toasts.remove(&tag);
                    }
                    Ok(())
                },
            ))?;
        }
        ToastNotificationManager::CreateToastNotifier()?.Show(&toast)?;
        if let Some(tag) = tag {
            TOASTS.lock().get_or_insert_default().insert(tag, toast);
        }
        Ok(())
    })();
    if let Err(error) = shown {
        eprintln!("{title} {body} ({error})");
    }
}

pub fn notify_text(_id: &str, title: &str, body: &str) {
    toast(title, body, None);
}

pub fn notify_request(kind: RequestKind, id: &str, key: &str, title: &str, body: &str) {
    let request = Request {
        kind,
        id: id.to_owned(),
        key: key.to_owned(),
    };
    toast(title, body, Some(request));
}

/// The window procedure of the hidden window.
extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_TRAY => {
            // NOTIFYICON_VERSION_4: the low word of `lparam` is the event.
            let event = (lparam.0 as u32) & 0xffff;
            if event == WM_CONTEXTMENU || event == WM_LBUTTONUP {
                show_menu(window);
            }
            LRESULT(0)
        }
        WM_REFRESH => {
            refresh(window);
            LRESULT(0)
        }
        _ if message == taskbar_created() => {
            // Explorer started again: the icon goes back.
            *SHOWN.lock() = false;
            refresh(window);
            LRESULT(0)
        }
        // SAFETY: the default procedure of a window of this thread.
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}

/// The message that Explorer sends to every top-level window when the taskbar starts.
fn taskbar_created() -> u32 {
    static MESSAGE: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    // SAFETY: the name is a static wide string.
    *MESSAGE.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

/// The hidden window of the icon. A top-level window, never shown: a message-only window
/// does not get `TaskbarCreated`.
fn make_window() -> Option<HWND> {
    // SAFETY: the class and the window live as long as the process.
    unsafe {
        let module = GetModuleHandleW(None).ok()?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: module.into(),
            lpszClassName: w!("ReadwynServerIcon"),
            ..Default::default()
        };
        RegisterClassW(&class);
        let window = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("ReadwynServerIcon"),
            // Not UI text: the title of a window that never shows.
            w!("Readwyn"),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(module.into()),
            None,
        )
        .ok()?;
        taskbar_created();
        Some(window)
    }
}

/// Serves until the process ends: the server runs on its own threads, and this thread
/// runs the icon and its menu.
pub fn run() -> ! {
    // The toasts call WinRT from any thread.
    // SAFETY: no preconditions; the apartment lives as long as the process.
    let _ = unsafe { windows::Win32::System::Com::CoIncrementMTAUsage() };
    let Some(window) = make_window() else {
        eprintln!("Readwyn server has no icon in the notification area");
        super::notify_requests();
        loop {
            std::thread::park();
        }
    };
    WINDOW.store(window.0 as isize, Ordering::Release);
    refresh(window);
    super::notify_requests();
    let mut message = MSG::default();
    // SAFETY: the loop of the messages of this thread.
    unsafe {
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    std::process::exit(0)
}

#[cfg(test)]
#[path = "agent_windows_tests.rs"]
mod tests;
