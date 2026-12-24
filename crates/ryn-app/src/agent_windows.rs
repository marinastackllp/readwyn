use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicIsize, Ordering};

use parking_lot::ReentrantMutex;
use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::{
    ToastActivatedEventArgs, ToastNotification, ToastNotificationManager,
};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION,
    NOTIFY_ICON_MESSAGE, NOTIFYICON_VERSION_4, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DispatchMessageW,
    GetCursorPos, GetMessageW, GetSystemMetrics, HICON, IMAGE_ICON, LR_SHARED, LoadImageW,
    MF_GRAYED, MF_SEPARATOR, MF_STRING, MSG, PostMessageW, RegisterClassW, RegisterWindowMessageW,
    SM_CXSMICON, SM_CYSMICON, SetForegroundWindow, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    TrackPopupMenu, TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP, WM_NULL, WNDCLASSW,
};
use windows::core::{HSTRING, Interface, PCWSTR, w};

use super::*;
use crate::tray::{Icon, Menu, NotificationArea, keyboard_anchor};

/// The window reads this URL from the status and comes to the front. It shows no page.
pub const FRONT_URL: Option<&str> = Some("readwyn://");

const WM_TRAY: u32 = WM_APP + 1;
const WM_REFRESH: u32 = WM_APP + 2;
const ICON_ID: u32 = 1;

static WINDOW: AtomicIsize = AtomicIsize::new(0);
/// Reentrant: `TaskbarCreated` can arrive while `Shell_NotifyIconW` waits on the same thread.
static ICON: ReentrantMutex<Icon> = ReentrantMutex::new(Icon::new());
static MENU: Menu = Menu::new();
/// Holds each toast until the user clicks it or a newer one replaces it. A dismissed toast stays.
static TOASTS: Mutex<Option<HashMap<String, ToastNotification>>> = Mutex::new(None);

/// The app with a window holds the mutex of `crate::instance`.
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

pub fn open_shown(urls: &[String]) {
    super::open_app_at(urls, true);
}

pub fn launch_app(_bundle: &Path, urls: &[String]) {
    launch_binary(urls);
}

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

pub fn refresh_on_main_thread() {
    let window = WINDOW.load(Ordering::Acquire);
    if window != 0 {
        // SAFETY: the window lives as long as the process.
        let _ = unsafe { PostMessageW(Some(HWND(window as _)), WM_REFRESH, WPARAM(0), LPARAM(0)) };
    }
}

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

struct ServerIcon(NOTIFYICONDATAW);

impl ServerIcon {
    fn notify(&self, message: NOTIFY_ICON_MESSAGE) -> bool {
        // SAFETY: the data is a valid NOTIFYICONDATAW of the window of this process.
        unsafe { Shell_NotifyIconW(message, &self.0) }.as_bool()
    }
}

impl NotificationArea for ServerIcon {
    fn add(&self) -> bool {
        self.notify(NIM_ADD)
    }

    fn set_version(&self) {
        let mut icon = ServerIcon(self.0);
        icon.0.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        icon.notify(NIM_SETVERSION);
    }

    fn modify(&self) -> bool {
        self.notify(NIM_MODIFY)
    }

    fn delete(&self) {
        self.notify(NIM_DELETE);
    }
}

fn icon_is_on() -> bool {
    STATE
        .get()
        .is_some_and(|state| state.server.config().menu_bar_icon)
}

fn refresh(window: HWND) {
    ICON.lock()
        .refresh(icon_is_on(), &ServerIcon(icon_data(window)));
}

/// Windows keeps the icon of a process that ended until the pointer moves over it.
pub fn end_icon() {
    let window = WINDOW.load(Ordering::Acquire);
    if window != 0 {
        ICON.lock().end(&ServerIcon(icon_data(HWND(window as _))));
    }
}

fn show_menu(window: HWND, anchor: Option<(i32, i32)>) {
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
        match anchor {
            Some((x, y)) => at = POINT { x, y },
            None => {
                let _ = GetCursorPos(&mut at);
            }
        }
        // The menu closes on a click elsewhere only if its window is in front.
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
            // The action can wait for the server.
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
            super::open_app(Some("readwyn://server/menu-bar"));
        }
    }
}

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

#[derive(Debug, Clone)]
struct Request {
    kind: RequestKind,
    id: String,
    key: String,
}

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
            MENU.on_event(event, || {
                show_menu(window, keyboard_anchor(event, wparam.0));
            });
            LRESULT(0)
        }
        WM_REFRESH => {
            refresh(window);
            LRESULT(0)
        }
        _ if message == taskbar_created() => {
            ICON.lock()
                .taskbar_created(icon_is_on(), &ServerIcon(icon_data(window)));
            LRESULT(0)
        }
        // SAFETY: the default procedure of a window of this thread.
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}

fn taskbar_created() -> u32 {
    static MESSAGE: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    // SAFETY: the name is a static wide string.
    *MESSAGE.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

/// A top-level window, never shown: a message-only window does not get `TaskbarCreated`.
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
