//! The background server: `readwyn --server`.
//!
//! When the user turns on Readwyn server, macOS runs the app's binary with `--server` as
//! a login item. This process holds the libraries of the user, answers the app of this
//! Mac through the Unix socket and the paired Macs through TCP, and keeps running after
//! the app quits. It shows the menu bar icon while the setting "Show the menu bar icon"
//! is on, and a macOS notification for each request to pair and each access request.
//!
//! On Linux, the autostart of the desktop runs it (`login_item`). It holds the
//! libraries and serves the socket and TCP in the same way. It shows the icon in the
//! system tray (StatusNotifierItem) and the notifications of the desktop
//! (org.freedesktop.Notifications) over D-Bus: see `agent_linux.rs`.
//!
//! On macOS, `readwyn --server` is an accessory app: it has no Dock icon and no window.
//! - The menu bar icon is the Readwyn mark. Its menu has "Readwyn server is running" with a
//!   green dot, the status line (`ServerStatus::summary`, for example "2 devices connected
//!   · 1 asks to connect"), "Open Readwyn", "Pair a device…", "Connected devices…", "Turn
//!   off Readwyn server", and "Don’t show this icon" (`MenuBar.dc.html`). A right-click
//!   gives "Don’t show this icon" only. "Open Readwyn" opens the app, "Pair a device…"
//!   opens `readwyn://server/pair`, and "Connected devices…" opens `readwyn://server`.
//! - "Don’t show this icon" hides the icon, posts the notification "The menu bar icon is
//!   hidden" with "To show it again, open Settings › Other devices.", and opens the app at
//!   `readwyn://server/menu-bar`: Settings › Other devices, at the Menu bar section ("Show
//!   the Readwyn icon in the menu bar"). The notification alone is not enough: the user can
//!   turn notifications off.
//! - The menu of the icon runs its own event loop. The background server holds no lock
//!   while the menu shows, and it removes the icon after the loop ends
//!   (`performSelector:withObject:afterDelay:`).
//! - A request to pair posts a notification with the actions Allow and Deny and the pairing
//!   number; Allow gives the Read level. An access request posts a notification with Allow
//!   and Deny; Allow gives the level that the notification shows. Allow and Deny answer
//!   only that request, with its `at` and its level (`Server::answer_request_shown`,
//!   `Server::answer_access_request_shown`): if another request of the device waits now,
//!   the button answers nothing, and the app opens at Settings › Other devices, which shows
//!   the request that waits now; if no request of the device waits, the button does
//!   nothing. A new request of the same Mac replaces the notification of the old request
//!   ([`notify_requests`], `State::notified`).
//!
//! The start of the app from the background server. macOS counts the background server as
//! Readwyn, because it runs the binary of the app bundle: while only the background server
//! runs, `open` of Readwyn (the Dock, Finder, a `readwyn://` URL) activates the background
//! server, which has no window. So the background server opens the app itself:
//! - If an app with a window runs (a process of the bundle with the regular activation
//!   policy), the background server activates it. For a URL, it sets `ServerStatus::show`
//!   (an ID, the URL, and the time `at`). The window reads the status every 2 s, shows the
//!   page when the ID changes, and brings the app to the front. If the first status that
//!   the window reads has a request from 10 s or less before the window started, the window
//!   shows it: the background server made it for this window. Else the first status only
//!   sets the ID, so an old request does not show a page at launch.
//! - If no app with a window runs, the background server starts a new instance of the app
//!   with `NSWorkspaceOpenConfiguration.createsNewApplicationInstance` and the arguments
//!   `--open URL`.
//! - It does this when it becomes active (`applicationDidBecomeActive:`), on a reopen
//!   event, and for each URL that macOS gives it. One `open` of a URL makes macOS activate
//!   the background server and then give it the URL: so the background server waits 0.5 s
//!   after it becomes active, and if a URL came in the last 1.5 s, it does nothing more.
//! - For 10 s after it starts an instance, the background server starts no other one: for
//!   a URL, it sets `ServerStatus::show` instead. Without the rule, one
//!   `open readwyn://server` can start two instances of the app.
//! - A book file reaches this process too, as a `file://` URL. It goes the same way:
//!   `ServerStatus::show` with its other files in `ShowRequest::more`, or a new instance with
//!   one `--open URL` for each file.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use ryn_api::calls::*;
use ryn_api::{
    AccessRequest, ApiError, ApiResult, ConnectedMacs, ErrorKind, Level, PairRequest, Timestamp,
};
use ryn_client::Agent;
use ryn_core::Core;
use ryn_server::{LibraryLock, Server, ServerConfig};

use crate::login_item::LoginItem;

struct State {
    server: Arc<Server>,
    /// The requests that wait and that a notification showed already: for each kind and
    /// device ID, the key (`pair_key`, `access_key`) of the request that the notification
    /// shows. Only the requests that still wait stay in it: a peer on the network creates
    /// requests to pair, so a map that kept every request would grow without a bound.
    notified: Mutex<Notified>,
}

static STATE: OnceLock<State> = OnceLock::new();

fn app_bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let bundle = exe.parent()?.parent()?.parent()?;
    (bundle.extension().is_some_and(|e| e == "app")).then(|| bundle.to_owned())
}

/// Opens the app, at `url` if given (`readwyn://server`, `readwyn://server/pair`).
///
/// macOS counts this process as Readwyn too: `open` would only activate this process,
/// which has no window. So the app that runs comes to the front and reads the page from
/// the status of the server; if no app runs, a new instance of the app starts with
/// `--open URL`. On Linux, the app that runs is a process of the same binary without
/// `--server`.
fn open_app(url: Option<&str>) {
    let urls = url.or(platform::FRONT_URL).map(str::to_owned);
    open_app_at(urls.as_slice(), url.is_some());
}

/// How a new instance of the app gets `urls`: the arguments of the start, or the status of
/// the server. macOS ignores the arguments of `NSWorkspaceOpenConfiguration` for a caller
/// in the App Sandbox, so there the window reads the URLs with its first status.
fn start_arguments(urls: &[String], sandboxed: bool) -> &[String] {
    if sandboxed { &[] } else { urls }
}

/// Opens the app at `urls`. `starts_at` is true if a new instance starts at them too:
/// "Open Readwyn" asks the app that runs for a page only on Linux.
fn open_app_at(urls: &[String], starts_at: bool) {
    if platform::activate_app() || launched_lately() {
        // The app runs, or starts now: it reads the page from the status.
        if let Some(state) = STATE.get() {
            state.server.request_show_all(urls);
        }
        return;
    }
    *LAUNCHED.lock() = Some(Instant::now());
    let urls = if starts_at { urls } else { &[] };
    let sandboxed = ryn_core::access::sandboxed();
    if sandboxed && let Some(state) = STATE.get() {
        state.server.request_show_all(urls);
    }
    let arguments = start_arguments(urls, sandboxed);
    match app_bundle() {
        Some(bundle) => platform::launch_app(&bundle, arguments),
        None => platform::launch_binary(arguments),
    }
}

/// In the App Sandbox, the system gave this process the access to the files of `urls`, not
/// the app. A security-scoped bookmark in the shared container gives it to the app. The app
/// only reads such a file: the bookmark is read-only. Outside the sandbox, nothing happens.
#[cfg(target_os = "macos")]
fn share_files(urls: &[String]) {
    let Some(state) = STATE.get() else { return };
    for path in urls.iter().filter_map(|url| ryn_api::file_url_path(url)) {
        if let Err(error) = state
            .server
            .core()
            .remember_folder(&path, ryn_api::FolderUse::Read)
        {
            eprintln!("readwyn: {error}");
        }
    }
}

#[cfg(target_os = "linux")]
pub fn app_runs() -> bool {
    platform::activate_app()
}

/// When this process last started the app. One `open` of Readwyn can give this process
/// an activation and a URL: it starts the app once.
static LAUNCHED: Mutex<Option<Instant>> = Mutex::new(None);
#[cfg(target_os = "macos")]
static URL_AT: Mutex<Option<Instant>> = Mutex::new(None);

fn launched_lately() -> bool {
    LAUNCHED
        .lock()
        .is_some_and(|at| at.elapsed() < Duration::from_secs(10))
}

/// Turns Readwyn server off from the menu bar: the libraries go back to the app.
fn turn_off() {
    let state = STATE
        .get()
        .expect("the menu shows only after `run` sets `STATE`");
    if let Err(error) = stop_sharing(&state.server) {
        let (title, body) = not_off_notification(&error);
        platform::notify_text("not-off", title, &body);
        // The notification can be off: the app shows the setting too.
        return open_app(Some("readwyn://server"));
    }
    let _ = LoginItem.unregister();
    std::process::exit(0);
}

/// Stores that Readwyn server is off, then gives the libraries up. If the setting is not
/// stored, the server goes on: the next holder of the libraries would share them again.
fn stop_sharing(server: &Arc<Server>) -> ApiResult<()> {
    server.save_enabled(false)?;
    server.release();
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuAction {
    OpenApp,
    PairDevice,
    ConnectedDevices,
    TurnOff,
    HideIcon,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum MenuEntry {
    /// The first line: the state of the server, with a green dot.
    Status(String),
    Line(String),
    Action(&'static str, MenuAction),
    Separator,
}

fn hide_icon_label() -> &'static str {
    ryn_text::text!("agent-hide-icon")
}

fn menu_entries(status: &ryn_api::ServerStatus) -> Vec<MenuEntry> {
    vec![
        MenuEntry::Status(ryn_text::text!("agent-running").to_owned()),
        MenuEntry::Line(status.summary()),
        MenuEntry::Separator,
        MenuEntry::Action(ryn_text::text!("agent-open-app"), MenuAction::OpenApp),
        MenuEntry::Action(ryn_text::text!("agent-pair-device"), MenuAction::PairDevice),
        MenuEntry::Action(
            ryn_text::text!("agent-connected-devices"),
            MenuAction::ConnectedDevices,
        ),
        MenuEntry::Separator,
        MenuEntry::Action(ryn_text::text!("agent-turn-off"), MenuAction::TurnOff),
        MenuEntry::Action(hide_icon_label(), MenuAction::HideIcon),
    ]
}

/// The menu of a right-click on the icon. A tray on Linux has one menu for both buttons.
#[cfg(target_os = "macos")]
fn right_click_entries() -> Vec<MenuEntry> {
    vec![MenuEntry::Action(hide_icon_label(), MenuAction::HideIcon)]
}

/// The title and the body of the notification of a request to pair, with its pairing
/// number: the owner allows the request only if the device that asks shows the same
/// number. Allow gives the default level of a pairing.
fn pair_notification(name: &str, number: &str) -> (String, String) {
    (
        ryn_text::text!("agent-pair-title", name = name),
        ryn_text::text!(
            "agent-pair-body",
            number = ryn_api::server::grouped(number),
            check = ryn_api::server::same_number(name),
            level = Level::Reading.label()
        ),
    )
}

fn access_notification(name: &str, level: Level) -> (String, String) {
    (
        ryn_text::text!("agent-access-title", name = name, access = level.access()),
        ryn_text::text!("agent-access-body", level = level.label()),
    )
}

/// The notification after "Don’t show this icon". Linux has a system tray, as the section
/// "System tray" of Settings › Other devices says.
fn hidden_notification() -> (&'static str, &'static str) {
    (
        ryn_text::text!("agent-hidden-title"),
        ryn_text::text!("agent-hidden-body"),
    )
}

/// The notification after a "Turn off Readwyn server" that failed with `error`.
fn not_off_notification(error: &ApiError) -> (&'static str, String) {
    (
        ryn_text::text!("agent-not-off-title"),
        ryn_text::text!("agent-not-off-body", reason = error.message.as_str()),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum RequestKind {
    Pair,
    Access,
}

impl RequestKind {
    fn as_str(self) -> &'static str {
        match self {
            RequestKind::Pair => "pair",
            RequestKind::Access => "access",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Allow,
    Deny,
    /// A click on the notification itself: the app opens at Settings › Other devices.
    Open,
}

fn answer_of(action: &str) -> Answer {
    match action {
        "allow" => Answer::Allow,
        "deny" => Answer::Deny,
        _ => Answer::Open,
    }
}

/// The key of a request to pair as a notification shows it. A request that replaces
/// another request of the same device has another key: another time or another address.
/// The ID comes last, so a `:` in it cannot make two keys equal.
fn pair_key(request: &PairRequest) -> String {
    // Not UI text: a key.
    format!("pair:{}:{}:{}", request.at.0, request.address, request.id)
}

/// The key of an access request as a notification shows it. The level is part of it: a
/// request for another level in the same millisecond has another key, so it notifies
/// again, and Allow of the old notification does not give the new level.
fn access_key(request: &AccessRequest) -> String {
    // Not UI text: a key.
    format!("access:{}:{:?}:{}", request.at.0, request.level, request.id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Pair(Timestamp),
    Access(Level, Timestamp),
    Gone,
    /// Another request of the device waits now (the device asked again, or another device
    /// asked with the same ID), or the notification carries no key.
    Changed,
}

/// The request of the kind `kind` of the device `id` that a notification answers: the
/// request that waits now, if its key is `shown`, the key that the notification carries.
fn shown_request(macs: &ConnectedMacs, kind: RequestKind, id: &str, shown: Option<&str>) -> Target {
    let (key, target) = match kind {
        RequestKind::Pair => match macs.requests.iter().find(|r| r.id == id) {
            Some(request) => (pair_key(request), Target::Pair(request.at)),
            None => return Target::Gone,
        },
        RequestKind::Access => match macs.access_requests.iter().find(|r| r.id == id) {
            Some(request) => (
                access_key(request),
                Target::Access(request.level, request.at),
            ),
            None => return Target::Gone,
        },
    };
    if shown == Some(key.as_str()) {
        target
    } else {
        Target::Changed
    }
}

/// Answers the request `kind` of the device `id` as the user did in its notification.
/// `shown` is the key (`pair_key`, `access_key`) of the request that the notification
/// showed. Allow and Deny answer only that request, with its time `at` (and the level of
/// an access request): the server refuses an answer to a request that another request
/// replaced. If the request that waits now is another one (the device asked again, or
/// another device asked with the same ID), the app opens at Settings › Other devices,
/// which shows the request that waits now.
fn answer_shown(kind: RequestKind, id: &str, shown: Option<&str>, answer: Answer) {
    let Some(state) = STATE.get() else { return };
    let allow = match answer {
        Answer::Allow => true,
        Answer::Deny => false,
        Answer::Open => return open_app(Some("readwyn://server")),
    };
    let result = match shown_request(&state.server.connected_macs(), kind, id, shown) {
        Target::Gone => return,
        Target::Changed => return open_app(Some("readwyn://server")),
        // Allow of a request to pair gives the default level of a pairing.
        Target::Pair(at) => state
            .server
            .answer_request_shown(id, at, allow, Level::Reading),
        Target::Access(level, at) => state
            .server
            .answer_access_request_shown(id, allow, level, at),
    };
    // Another request replaced the shown one since the look above.
    if result.is_err_and(|error| error.kind == ErrorKind::Invalid) {
        open_app(Some("readwyn://server"));
    }
}

/// The points of the mark, from the mark of the UI icons (made by
/// `tools/make-brand`). Its corner arcs have a radius of 1 unit on a 64-unit
/// grid: at the size of the menu bar or the tray, a straight line to the end of each
/// arc draws the same. Windows takes the icon of the program instead.
#[cfg(not(windows))]
fn mark_points() -> Vec<(f64, f64)> {
    let svg = include_str!("../../ryn-ui/assets/icons/mark.svg");
    let d = svg
        .split("d=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("the embedded mark.svg has a `d` attribute");
    let mut tokens: Vec<String> = Vec::new();
    let mut current = String::new();
    for c in d.chars() {
        if c.is_ascii_alphabetic() {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
            tokens.push(c.to_string());
        } else if c == ' ' || c == ',' {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
        } else {
            current.push(c);
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    let mut points = Vec::new();
    let (mut x, mut y) = (0.0, 0.0);
    let mut i = 0;
    let num = |t: &str| t.parse::<f64>().unwrap_or(0.0);
    let mut command = String::new();
    while i < tokens.len() {
        if tokens[i].chars().all(|c| c.is_ascii_alphabetic()) {
            command = tokens[i].clone();
            i += 1;
            continue;
        }
        match command.as_str() {
            "M" | "L" => {
                x = num(&tokens[i]);
                y = num(&tokens[i + 1]);
                i += 2;
            }
            "H" => {
                x = num(&tokens[i]);
                i += 1;
            }
            "V" => {
                y = num(&tokens[i]);
                i += 1;
            }
            "A" => {
                x = num(&tokens[i + 5]);
                y = num(&tokens[i + 6]);
                i += 7;
            }
            _ => i += 1,
        }
        points.push((x, y));
    }
    points
}

/// For each kind and device ID of a request that waits, the key of the request that its
/// notification shows (`State::notified`).
type Notified = HashMap<(RequestKind, String), String>;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Posting {
    kind: RequestKind,
    id: String,
    key: String,
    title: String,
    body: String,
}

/// The notifications to post for the requests of `macs`, and the requests that the
/// notifications show after that. A request whose kind and device ID show the same key
/// already posts nothing. A new request of the same kind and device ID (another key)
/// posts again: its notification replaces the notification of the old request. The map
/// holds only the requests of `macs`.
fn to_post(macs: &ConnectedMacs, notified: &Notified) -> (Vec<Posting>, Notified) {
    let mut postings = Vec::new();
    let mut waiting = Notified::new();
    let pairs = macs.requests.iter().map(|request| {
        let (title, body) = pair_notification(&request.name, &request.number);
        (
            RequestKind::Pair,
            &request.id,
            pair_key(request),
            title,
            body,
        )
    });
    let accesses = macs.access_requests.iter().map(|request| {
        let (title, body) = access_notification(&request.name, request.level);
        (
            RequestKind::Access,
            &request.id,
            access_key(request),
            title,
            body,
        )
    });
    for (kind, id, key, title, body) in pairs.chain(accesses) {
        let slot = (kind, id.clone());
        if notified.get(&slot) != Some(&key) {
            postings.push(Posting {
                kind,
                id: id.clone(),
                key: key.clone(),
                title,
                body,
            });
        }
        waiting.insert(slot, key);
    }
    (postings, waiting)
}

/// Posts a notification for each new request to pair and each new access request.
///
/// The map of the notified requests then holds the requests that wait, and no other: it
/// stays as small as the lists of the server.
fn notify_requests() {
    let Some(state) = STATE.get() else { return };
    // The list is read under the lock: of two calls on two threads, the later one sees
    // the later list, so an answered request does not notify again.
    let mut notified = state.notified.lock();
    let (postings, waiting) = to_post(&state.server.connected_macs(), &notified);
    for posting in postings {
        platform::notify_request(
            posting.kind,
            &posting.id,
            &posting.key,
            &posting.title,
            &posting.body,
        );
    }
    *notified = waiting;
}

/// Ends a start of the background server that failed (the libraries do not open, the lock
/// fails, the socket does not start), with status 0. launchd starts the agent again only
/// after an exit with another status (`KeepAlive` `SuccessfulExit` false,
/// `macos/server-agent.plist`): a server that cannot start would start again every 10 s.
/// The reason goes to the standard error, which is the log of the background server
/// (`server.log`, `crate::server_log`). The app holds the libraries at its next start, and
/// Settings › Other devices says that the server runs in the app.
fn cannot_start(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(0);
}

/// Runs the background server until the app or the menu turns it off.
///
/// It waits for the lock of the libraries without a time limit: if the app holds them, this
/// process takes them within 1 s after the app quits. If it gets the lock and Readwyn server
/// is off, it exits with status 0.
pub fn run(home: &Path) -> ! {
    let core = match Core::production(home) {
        Ok(core) => Arc::new(core),
        // Not UI text: the log of the background server, `server.log`.
        Err(error) => cannot_start(&format!("Readwyn server could not start: {error}")),
    };
    let app_support = core.paths().app_support.clone();
    // The app gives the libraries up just before it starts this process. At login, the
    // app can hold them if macOS opened it first: this process takes them when the app
    // quits.
    // The command host of `readwyn-cli` gives up the libraries when it is asked: this
    // process asks every 5 s while it waits.
    let identity = ryn_client::Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: ryn_server::config::mac_name(),
    };
    let mut asked: Option<Instant> = None;
    let lock = loop {
        match LibraryLock::try_take(&app_support) {
            Ok(Some(lock)) => break lock,
            Ok(None) => {
                if asked.is_none_or(|at| at.elapsed() >= Duration::from_secs(5)) {
                    asked = Some(Instant::now());
                    ryn_client::stop_command_host(&core, &identity);
                }
                std::thread::sleep(Duration::from_millis(500));
            }
            // Not UI text: the log of the background server, `server.log`.
            Err(error) => cannot_start(&format!("Readwyn server could not start: {error}")),
        }
    };
    // The user can turn Readwyn server off while this process waits.
    if !ServerConfig::load(&app_support).enabled {
        std::process::exit(0);
    }
    let server = match Server::with_lock(
        core.clone(),
        Arc::new(ryn_store::SystemClock),
        lock,
        ryn_server::config::mac_name(),
    ) {
        Ok(server) => server,
        // Not UI text: the log of the background server, `server.log`.
        Err(error) => cannot_start(&format!("Readwyn server could not start: {error}")),
    };
    if let Err(error) = server.start() {
        // Not UI text: the log of the background server, `server.log`.
        cannot_start(&format!("Readwyn server could not listen: {error}"));
    }
    // The app asks this process to stop when the user turns Readwyn server off there.
    // The setting goes off first: the server in the app reads it, and must not listen.
    server.set_on_stop({
        let server = server.clone();
        move || {
            let _ = server.save_enabled(false);
            server.release();
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_millis(300));
                std::process::exit(0);
            });
        }
    });
    server.set_on_change(|| {
        platform::refresh_on_main_thread();
        notify_requests();
    });
    let _ = STATE.set(State {
        server: server.clone(),
        notified: Mutex::new(Notified::new()),
    });
    // The library caches of the app's last session stay valid: warm them in the
    // background, so the first call of a paired Mac is fast.
    std::thread::spawn(move || {
        let _ = core.libraries();
    });
    platform::run()
}

// The `msg_send!` macro of objc 0.2 tests the old `cargo-clippy` feature.
#[cfg(target_os = "macos")]
mod platform {
    use std::ffi::{CStr, CString, c_void};

    use block::ConcreteBlock;
    use objc::declare::ClassDecl;
    use objc::runtime::{BOOL, Class, NO, Object, Sel, YES};
    use objc::{class, msg_send, sel, sel_impl};

    use super::*;

    #[link(name = "UserNotifications", kind = "framework")]
    unsafe extern "C" {}

    type Id = *mut Object;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Point {
        x: f64,
        y: f64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Size {
        width: f64,
        height: f64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Rect {
        origin: Point,
        size: Size,
    }

    /// The status item, while it shows. Only the main thread touches it.
    struct Item(Id);
    // SAFETY: the pointer is read and written on the main thread only.
    unsafe impl Send for Item {}

    static ITEM: Mutex<Option<Item>> = Mutex::new(None);
    static TARGET: Mutex<Option<Item>> = Mutex::new(None);

    const NS_EVENT_TYPE_RIGHT_MOUSE_UP: usize = 4;
    const NS_EVENT_MASK_LEFT_MOUSE_UP: usize = 1 << 2;
    const NS_EVENT_MASK_RIGHT_MOUSE_UP: usize = 1 << 4;
    const NS_CONTROL_KEY_MASK: usize = 1 << 18;

    fn string(text: &str) -> Id {
        let text = CString::new(text.replace('\0', "")).expect("`replace` removed each NUL");
        // SAFETY: NSString copies the C string.
        unsafe { msg_send![class!(NSString), stringWithUTF8String: text.as_ptr()] }
    }

    fn rust_string(text: Id) -> String {
        if text.is_null() {
            return String::new();
        }
        // SAFETY: `text` is an NSString.
        unsafe {
            let utf8: *const std::ffi::c_char = msg_send![text, UTF8String];
            CStr::from_ptr(utf8).to_string_lossy().into_owned()
        }
    }

    fn target() -> Id {
        TARGET
            .lock()
            .as_ref()
            .expect("`run` sets `TARGET` before AppKit calls a selector")
            .0
    }

    /// Brings the app with the window to the front: another process of this bundle with
    /// the regular activation policy. False if none runs.
    pub fn activate_app() -> bool {
        // SAFETY: NSRunningApplication calls with valid objects.
        unsafe {
            let bundle: Id = msg_send![class!(NSBundle), mainBundle];
            let mut id: Id = msg_send![bundle, bundleIdentifier];
            if id.is_null() {
                id = string("com.readwyn.Readwyn");
            }
            let apps: Id = msg_send![class!(NSRunningApplication), runningApplicationsWithBundleIdentifier: id];
            let count: usize = msg_send![apps, count];
            let me = std::process::id() as i32;
            for index in 0..count {
                let app: Id = msg_send![apps, objectAtIndex: index];
                let pid: i32 = msg_send![app, processIdentifier];
                // NSApplicationActivationPolicyRegular.
                let policy: isize = msg_send![app, activationPolicy];
                if pid != me && policy == 0 {
                    // NSApplicationActivateAllWindows | NSApplicationActivateIgnoringOtherApps.
                    let _: BOOL = msg_send![app, activateWithOptions: 3usize];
                    return true;
                }
            }
            false
        }
    }

    /// The app comes to the front in `activate_app`: an "Open Readwyn" without a page
    /// asks for no page.
    pub const FRONT_URL: Option<&str> = None;

    pub fn launch_binary(urls: &[String]) {
        if let Ok(exe) = std::env::current_exe() {
            let mut command = std::process::Command::new(exe);
            for url in urls {
                command.arg("--open").arg(url);
            }
            let _ = command.spawn();
        }
    }

    pub fn launch_app(bundle: &std::path::Path, urls: &[String]) {
        // SAFETY: NSWorkspace calls with valid objects; a nil completion handler.
        unsafe {
            let workspace: Id = msg_send![class!(NSWorkspace), sharedWorkspace];
            let path = string(&bundle.to_string_lossy());
            let bundle_url: Id = msg_send![class!(NSURL), fileURLWithPath: path];
            let configuration: Id = msg_send![class!(NSWorkspaceOpenConfiguration), configuration];
            let _: () = msg_send![configuration, setCreatesNewApplicationInstance: YES];
            let _: () = msg_send![configuration, setActivates: YES];
            if !urls.is_empty() {
                let arguments: Vec<Id> = urls
                    .iter()
                    .flat_map(|url| [string("--open"), string(url)])
                    .collect();
                let array: Id = msg_send![class!(NSArray), arrayWithObjects: arguments.as_ptr() count: arguments.len()];
                let _: () = msg_send![configuration, setArguments: array];
            }
            let nil: Id = std::ptr::null_mut();
            let _: () = msg_send![workspace, openApplicationAtURL: bundle_url configuration: configuration completionHandler: nil];
        }
    }

    /// A click on Readwyn in the Dock or in Finder while only this process runs.
    extern "C" fn should_reopen(_: &Object, _: Sel, _: Id, _: BOOL) -> BOOL {
        super::open_app(None);
        NO
    }

    /// `open` of Readwyn while only this process runs activates this process: it brings
    /// the app with the window instead.
    extern "C" fn did_become_active(_: &Object, _: Sel, _: Id) {
        // An `open` with a URL also activates this process: the URL decides, so wait
        // for it a little.
        // SAFETY: the target answers `openAppLater:`.
        unsafe {
            let nil: Id = std::ptr::null_mut();
            let _: () = msg_send![target(), performSelector: sel!(openAppLater:) withObject: nil afterDelay: 0.5f64];
        }
    }

    extern "C" fn open_app_later(_: &Object, _: Sel, _: Id) {
        let url_lately = super::URL_AT
            .lock()
            .is_some_and(|at| at.elapsed() < Duration::from_millis(1500));
        if !url_lately {
            super::open_app(None);
        }
    }

    /// A `readwyn://` URL or book files that macOS gave this process instead of the app.
    extern "C" fn open_urls(_: &Object, _: Sel, _: Id, urls: Id) {
        // SAFETY: `urls` is an NSArray of NSURL.
        let texts: Vec<String> = unsafe {
            let count: usize = msg_send![urls, count];
            (0..count)
                .map(|index| {
                    let url: Id = msg_send![urls, objectAtIndex: index];
                    let text: Id = msg_send![url, absoluteString];
                    rust_string(text)
                })
                .collect()
        };
        *super::URL_AT.lock() = Some(Instant::now());
        super::share_files(&texts);
        super::open_app_at(&texts, true);
    }

    /// The mark as a template image for the menu bar: macOS colours it.
    fn mark_image() -> Id {
        let (box_x, box_y, box_w, box_h) = (16.0, 4.0, 32.0, 53.0);
        let height = 16.0;
        let scale = height / box_h;
        let width = box_w * scale;
        // SAFETY: AppKit calls on the main thread; the image draws into itself.
        unsafe {
            let image: Id = msg_send![class!(NSImage), alloc];
            let image: Id = msg_send![image, initWithSize: Size { width, height }];
            let _: () = msg_send![image, lockFocus];
            let path: Id = msg_send![class!(NSBezierPath), bezierPath];
            for (index, (x, y)) in mark_points().into_iter().enumerate() {
                // The SVG grid runs down; AppKit runs up.
                let point = Point {
                    x: (x - box_x) * scale,
                    y: height - (y - box_y) * scale,
                };
                if index == 0 {
                    let _: () = msg_send![path, moveToPoint: point];
                } else {
                    let _: () = msg_send![path, lineToPoint: point];
                }
            }
            let _: () = msg_send![path, closePath];
            let black: Id = msg_send![class!(NSColor), blackColor];
            let _: () = msg_send![black, setFill];
            let _: () = msg_send![path, fill];
            let _: () = msg_send![image, unlockFocus];
            let _: () = msg_send![image, setTemplate: YES];
            image
        }
    }

    fn menu_item(title: &str, action: Option<Sel>) -> Id {
        // SAFETY: AppKit calls on the main thread.
        unsafe {
            let item: Id = msg_send![class!(NSMenuItem), alloc];
            let selector = action.unwrap_or(sel!(ignore:));
            let item: Id = msg_send![item, initWithTitle: string(title) action: selector keyEquivalent: string("")];
            let _: () = msg_send![item, setTarget: target()];
            let _: () = msg_send![item, setEnabled: if action.is_some() { YES } else { NO }];
            msg_send![item, autorelease]
        }
    }

    fn separator() -> Id {
        // SAFETY: AppKit call on the main thread.
        unsafe { msg_send![class!(NSMenuItem), separatorItem] }
    }

    fn menu(items: Vec<Id>) -> Id {
        // SAFETY: AppKit calls on the main thread.
        unsafe {
            let menu: Id = msg_send![class!(NSMenu), alloc];
            let menu: Id = msg_send![menu, initWithTitle: string(ryn_text::text!("agent-name"))];
            let _: () = msg_send![menu, setAutoenablesItems: NO];
            for item in items {
                let _: () = msg_send![menu, addItem: item];
            }
            msg_send![menu, autorelease]
        }
    }

    fn live_dot() -> Id {
        let side = 8.0;
        // SAFETY: AppKit calls on the main thread; the image draws into itself.
        unsafe {
            let image: Id = msg_send![class!(NSImage), alloc];
            let image: Id = msg_send![image, initWithSize: Size { width: side, height: side }];
            let _: () = msg_send![image, lockFocus];
            let rect = Rect {
                origin: Point { x: 0.0, y: 0.0 },
                size: Size {
                    width: side,
                    height: side,
                },
            };
            let path: Id = msg_send![class!(NSBezierPath), bezierPathWithOvalInRect: rect];
            let green: Id = msg_send![class!(NSColor), systemGreenColor];
            let _: () = msg_send![green, setFill];
            let _: () = msg_send![path, fill];
            let _: () = msg_send![image, unlockFocus];
            msg_send![image, autorelease]
        }
    }

    fn selector(action: MenuAction) -> Sel {
        match action {
            MenuAction::OpenApp => sel!(openApp:),
            MenuAction::PairDevice => sel!(pairMac:),
            MenuAction::ConnectedDevices => sel!(connectedMacs:),
            MenuAction::TurnOff => sel!(turnOff:),
            MenuAction::HideIcon => sel!(hideIcon:),
        }
    }

    fn build_menu(entries: Vec<MenuEntry>) -> Id {
        menu(
            entries
                .into_iter()
                .map(|entry| match entry {
                    MenuEntry::Status(text) => {
                        let item = menu_item(&text, None);
                        // SAFETY: AppKit call on the main thread.
                        unsafe {
                            let _: () = msg_send![item, setImage: live_dot()];
                        }
                        item
                    }
                    MenuEntry::Line(text) => menu_item(&text, None),
                    MenuEntry::Action(title, action) => menu_item(title, Some(selector(action))),
                    MenuEntry::Separator => separator(),
                })
                .collect(),
        )
    }

    fn main_menu() -> Id {
        let state = STATE
            .get()
            .expect("the status item shows only after `run` sets `STATE`");
        build_menu(super::menu_entries(&state.server.status()))
    }

    extern "C" fn clicked(_: &Object, _: Sel, _: Id) {
        // SAFETY: AppKit calls on the main thread.
        unsafe {
            let app: Id = msg_send![class!(NSApplication), sharedApplication];
            let event: Id = msg_send![app, currentEvent];
            let kind: usize = if event.is_null() {
                0
            } else {
                msg_send![event, type]
            };
            let flags: usize = if event.is_null() {
                0
            } else {
                msg_send![event, modifierFlags]
            };
            let right = kind == NS_EVENT_TYPE_RIGHT_MOUSE_UP || flags & NS_CONTROL_KEY_MASK != 0;
            let menu = if right {
                build_menu(super::right_click_entries())
            } else {
                main_menu()
            };
            // The menu runs its own loop, and its actions can remove the item: the lock
            // must not be held while it shows.
            let item = ITEM.lock().as_ref().map(|item| item.0);
            if let Some(item) = item {
                let _: () = msg_send![item, popUpStatusItemMenu: menu];
            }
        }
    }

    extern "C" fn ignore(_: &Object, _: Sel, _: Id) {}

    extern "C" fn open_app(_: &Object, _: Sel, _: Id) {
        super::open_app(None);
    }

    extern "C" fn pair_mac(_: &Object, _: Sel, _: Id) {
        super::open_app(Some("readwyn://server/pair"));
    }

    extern "C" fn connected_macs(_: &Object, _: Sel, _: Id) {
        super::open_app(Some("readwyn://server"));
    }

    extern "C" fn turn_off(_: &Object, _: Sel, _: Id) {
        super::turn_off();
    }

    extern "C" fn hide_icon(_: &Object, _: Sel, _: Id) {
        if let Some(state) = STATE.get() {
            let _ = state.server.set_menu_bar_icon(false);
        }
        // The menu of the item still runs: remove the item after its loop ends.
        // SAFETY: the target answers `refresh:`.
        unsafe {
            let nil: Id = std::ptr::null_mut();
            let _: () = msg_send![target(), performSelector: sel!(refresh:) withObject: nil afterDelay: 0.0f64];
        }
        let (title, body) = super::hidden_notification();
        notify_text("hidden", title, body);
        // The notification can be off: the app shows the setting too.
        super::open_app(Some("readwyn://server/menu-bar"));
    }

    extern "C" fn refresh_selector(_: &Object, _: Sel, _: Id) {
        refresh();
    }

    /// Shows or hides the status item as the setting says. Main thread only.
    fn refresh() {
        let Some(state) = STATE.get() else { return };
        let show = state.server.config().menu_bar_icon;
        let mut item = ITEM.lock();
        // SAFETY: AppKit calls on the main thread.
        unsafe {
            let bar: Id = msg_send![class!(NSStatusBar), systemStatusBar];
            match (show, item.as_ref()) {
                (true, None) => {
                    let status: Id = msg_send![bar, statusItemWithLength: -1.0f64];
                    let _: Id = msg_send![status, retain];
                    let button: Id = msg_send![status, button];
                    let _: () = msg_send![button, setImage: mark_image()];
                    let _: () =
                        msg_send![button, setToolTip: string(ryn_text::text!("agent-name"))];
                    let _: () = msg_send![button, setTarget: target()];
                    let _: () = msg_send![button, setAction: sel!(clicked:)];
                    let mask = NS_EVENT_MASK_LEFT_MOUSE_UP | NS_EVENT_MASK_RIGHT_MOUSE_UP;
                    let _: isize = msg_send![button, sendActionOn: mask];
                    *item = Some(Item(status));
                }
                (false, Some(status)) => {
                    let _: () = msg_send![bar, removeStatusItem: status.0];
                    let _: () = msg_send![status.0, release];
                    *item = None;
                }
                _ => {}
            }
        }
    }

    pub fn refresh_on_main_thread() {
        let Some(target) = TARGET.lock().as_ref().map(|t| t.0) else {
            return;
        };
        // SAFETY: the target lives for the life of the process.
        unsafe {
            let _: () = msg_send![target,
                performSelectorOnMainThread: sel!(refresh:)
                withObject: std::ptr::null_mut::<Object>()
                waitUntilDone: NO];
        }
    }

    fn has_bundle() -> bool {
        // SAFETY: NSBundle is always available.
        unsafe {
            let bundle: Id = msg_send![class!(NSBundle), mainBundle];
            let id: Id = msg_send![bundle, bundleIdentifier];
            !id.is_null()
        }
    }

    fn center() -> Option<Id> {
        if !has_bundle() {
            return None;
        }
        let class = Class::get("UNUserNotificationCenter")?;
        // SAFETY: UserNotifications is linked; the app has a bundle.
        Some(unsafe { msg_send![class, currentNotificationCenter] })
    }

    /// Posts a notification. `request` makes it a request of a Mac, with Allow and Deny:
    /// the kind, the ID of the Mac, and the key of the request that it shows.
    fn notify(id: &str, title: &str, body: &str, request: Option<(RequestKind, &str, &str)>) {
        let Some(center) = center() else {
            eprintln!("{title}. {body}");
            return;
        };
        // SAFETY: UserNotifications calls with valid objects.
        unsafe {
            let content: Id = msg_send![class!(UNMutableNotificationContent), new];
            let _: () = msg_send![content, setTitle: string(title)];
            let _: () = msg_send![content, setBody: string(body)];
            if let Some((kind, mac, key)) = request {
                let _: () = msg_send![content, setCategoryIdentifier: string("pair")];
                let info: Id = msg_send![class!(NSMutableDictionary), dictionary];
                let _: () = msg_send![info, setObject: string(mac) forKey: string("mac")];
                let _: () =
                    msg_send![info, setObject: string(kind.as_str()) forKey: string("kind")];
                let _: () = msg_send![info, setObject: string(key) forKey: string("request")];
                let _: () = msg_send![content, setUserInfo: info];
            }
            let request: Id = msg_send![class!(UNNotificationRequest),
                requestWithIdentifier: string(id)
                content: content
                trigger: std::ptr::null_mut::<Object>()];
            let _: () = msg_send![center, addNotificationRequest: request
                withCompletionHandler: std::ptr::null_mut::<c_void>()];
            let _: () = msg_send![content, release];
        }
    }

    pub fn notify_text(id: &str, title: &str, body: &str) {
        notify(id, title, body, None);
    }

    /// The notification of the request `key` of Mac `id`, with Allow and Deny. A new
    /// request of the same Mac replaces it: the identifier has no key.
    pub fn notify_request(kind: RequestKind, id: &str, key: &str, title: &str, body: &str) {
        notify(
            &format!("{}-{id}", kind.as_str()),
            title,
            body,
            Some((kind, id, key)),
        );
    }

    /// The answer of the user to a notification: Allow, Deny, or a click.
    extern "C" fn did_receive(_: &Object, _: Sel, _: Id, response: Id, handler: Id) {
        // SAFETY: `response` is a UNNotificationResponse; `handler` a block to call once.
        unsafe {
            let action: Id = msg_send![response, actionIdentifier];
            let action = rust_string(action);
            let notification: Id = msg_send![response, notification];
            let request: Id = msg_send![notification, request];
            let content: Id = msg_send![request, content];
            let info: Id = msg_send![content, userInfo];
            let mac: Id = msg_send![info, objectForKey: string("mac")];
            let mac = rust_string(mac);
            let kind: Id = msg_send![info, objectForKey: string("kind")];
            let kind = if rust_string(kind) == RequestKind::Access.as_str() {
                RequestKind::Access
            } else {
                RequestKind::Pair
            };
            let shown: Id = msg_send![info, objectForKey: string("request")];
            let shown = rust_string(shown);
            let shown = (!shown.is_empty()).then_some(shown.as_str());
            if STATE.get().is_some() && !mac.is_empty() {
                super::answer_shown(kind, &mac, shown, super::answer_of(&action));
            } else if action.ends_with("DefaultActionIdentifier") {
                super::open_app(Some("readwyn://server"));
            }
            let block = handler as *mut block::Block<(), ()>;
            if !block.is_null() {
                (*block).call(());
            }
        }
    }

    /// Shows a notification also while this process is in front.
    extern "C" fn will_present(_: &Object, _: Sel, _: Id, _: Id, handler: Id) {
        // SAFETY: `handler` is a block that takes the presentation options.
        unsafe {
            let block = handler as *mut block::Block<(usize,), ()>;
            if !block.is_null() {
                // Banner, list, and sound.
                (*block).call(((1 << 4) | (1 << 3) | (1 << 1),));
            }
        }
    }

    fn setup_notifications() {
        let Some(center) = center() else { return };
        // SAFETY: UserNotifications calls with valid objects.
        unsafe {
            let _: () = msg_send![center, setDelegate: target()];
            let allow: Id = msg_send![class!(UNNotificationAction),
                actionWithIdentifier: string("allow") title: string(ryn_text::text!("agent-allow")) options: 0usize];
            let deny: Id = msg_send![class!(UNNotificationAction),
                actionWithIdentifier: string("deny") title: string(ryn_text::text!("agent-deny")) options: 0usize];
            let actions: Id =
                msg_send![class!(NSArray), arrayWithObjects: [allow, deny].as_ptr() count: 2usize];
            let empty: Id = msg_send![class!(NSArray), array];
            let category: Id = msg_send![class!(UNNotificationCategory),
                categoryWithIdentifier: string("pair")
                actions: actions
                intentIdentifiers: empty
                options: 0usize];
            let set: Id = msg_send![class!(NSSet), setWithObject: category];
            let _: () = msg_send![center, setNotificationCategories: set];
            let handler = ConcreteBlock::new(|_granted: BOOL, _error: Id| {}).copy();
            // Alert, sound.
            let _: () = msg_send![center, requestAuthorizationWithOptions: (1usize << 2) | (1usize << 1)
                completionHandler: &*handler];
        }
    }

    fn declare_target() -> Id {
        let mut decl = ClassDecl::new("ReadwynServerTarget", class!(NSObject))
            .expect("only `run` declares this class, once in the process");
        // SAFETY: each method has the signature of its selector.
        unsafe {
            decl.add_method(sel!(clicked:), clicked as extern "C" fn(&Object, Sel, Id));
            decl.add_method(
                sel!(applicationShouldHandleReopen:hasVisibleWindows:),
                should_reopen as extern "C" fn(&Object, Sel, Id, BOOL) -> BOOL,
            );
            decl.add_method(
                sel!(openAppLater:),
                open_app_later as extern "C" fn(&Object, Sel, Id),
            );
            decl.add_method(
                sel!(applicationDidBecomeActive:),
                did_become_active as extern "C" fn(&Object, Sel, Id),
            );
            decl.add_method(
                sel!(application:openURLs:),
                open_urls as extern "C" fn(&Object, Sel, Id, Id),
            );
            decl.add_method(sel!(ignore:), ignore as extern "C" fn(&Object, Sel, Id));
            decl.add_method(sel!(openApp:), open_app as extern "C" fn(&Object, Sel, Id));
            decl.add_method(sel!(pairMac:), pair_mac as extern "C" fn(&Object, Sel, Id));
            decl.add_method(
                sel!(connectedMacs:),
                connected_macs as extern "C" fn(&Object, Sel, Id),
            );
            decl.add_method(sel!(turnOff:), turn_off as extern "C" fn(&Object, Sel, Id));
            decl.add_method(
                sel!(hideIcon:),
                hide_icon as extern "C" fn(&Object, Sel, Id),
            );
            decl.add_method(
                sel!(refresh:),
                refresh_selector as extern "C" fn(&Object, Sel, Id),
            );
            decl.add_method(
                sel!(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:),
                did_receive as extern "C" fn(&Object, Sel, Id, Id, Id),
            );
            decl.add_method(
                sel!(userNotificationCenter:willPresentNotification:withCompletionHandler:),
                will_present as extern "C" fn(&Object, Sel, Id, Id, Id),
            );
        }
        let class = decl.register();
        // SAFETY: a plain NSObject subclass.
        unsafe { msg_send![class, new] }
    }

    /// Runs the AppKit loop of the background server: no Dock icon, no window.
    pub fn run() -> ! {
        // SAFETY: AppKit set-up on the main thread.
        unsafe {
            let app: Id = msg_send![class!(NSApplication), sharedApplication];
            // NSApplicationActivationPolicyAccessory.
            let _: BOOL = msg_send![app, setActivationPolicy: 1isize];
            *TARGET.lock() = Some(Item(declare_target()));
            let _: () = msg_send![app, setDelegate: target()];
            refresh();
            setup_notifications();
            super::notify_requests();
            let _: () = msg_send![app, run];
        }
        std::process::exit(0)
    }
}

#[cfg(target_os = "linux")]
#[path = "agent_linux.rs"]
mod platform;

#[cfg(windows)]
#[path = "agent_windows.rs"]
mod platform;

// The waiters of the request notifications of `agent_linux.rs`. The bookkeeping has no
// D-Bus code: its tests run on every system.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
#[path = "waiters.rs"]
mod waiters;

#[cfg(test)]
#[path = "agent_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "agent_notified_requests_stay_bounded_tests.rs"]
mod agent_notified_requests_stay_bounded_tests;
