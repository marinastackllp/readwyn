//! macOS counts this process as Readwyn: while only it runs, `open` of Readwyn activates it, and it
//! has no window. So it opens the app itself.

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
    /// Only the requests that wait: a peer on the network creates requests, so a map of every
    /// request would grow without a bound.
    notified: Mutex<Notified>,
}

static STATE: OnceLock<State> = OnceLock::new();

fn app_bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let bundle = exe.parent()?.parent()?.parent()?;
    (bundle.extension().is_some_and(|e| e == "app")).then(|| bundle.to_owned())
}

fn open_app(url: Option<&str>) {
    let urls = url.or(platform::FRONT_URL).map(str::to_owned);
    open_app_at(urls.as_slice(), url.is_some());
}

/// macOS ignores the arguments of `NSWorkspaceOpenConfiguration` for a caller in the App Sandbox:
/// there the window reads the URLs with its first status.
fn start_arguments(urls: &[String], sandboxed: bool) -> &[String] {
    if sandboxed { &[] } else { urls }
}

fn open_app_at(urls: &[String], starts_at: bool) {
    if !starts_app(platform::activate_app()) {
        if let Some(state) = STATE.get() {
            state.server.request_show_all(urls);
        }
        ryn_ui::presence::wake_app();
        return;
    }
    let urls = if starts_at { urls } else { &[] };
    let sandboxed = ryn_core::access::sandboxed();
    if sandboxed && let Some(state) = STATE.get() {
        state.server.request_show_all(urls);
    }
    let arguments = start_arguments(urls, sandboxed);
    match app_bundle() {
        Some(bundle) => platform::launch_app(&bundle, arguments),
        None => {
            wait_for_the_end(platform::launch_binary(arguments));
        }
    }
}

fn wait_for_the_end(
    started: std::io::Result<std::process::Child>,
) -> Option<std::thread::JoinHandle<()>> {
    let mut app = match started {
        Ok(app) => app,
        Err(error) => {
            eprintln!("Readwyn could not start: {error}");
            app_ended(None);
            return None;
        }
    };
    let start = Instant::now();
    std::thread::Builder::new()
        .name("readwyn-app-end".into())
        .spawn(move || {
            let _ = app.wait();
            app_ended(Some(start.elapsed()));
        })
        .ok()
}

/// In the App Sandbox, the system gave this process the access to the files, not the app: a
/// security-scoped bookmark gives it to the app.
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
pub use platform::older_app_runs;

/// One `open` of Readwyn can give this process an activation and a URL: it starts the app once.
static LAUNCHED: Mutex<Option<Instant>> = Mutex::new(None);
#[cfg(target_os = "macos")]
static URL_AT: Mutex<Option<Instant>> = Mutex::new(None);

fn starts_app(runs: bool) -> bool {
    let mut launched = LAUNCHED.lock();
    let lately = launched.is_some_and(|at| at.elapsed() < Duration::from_secs(10));
    let starts = !runs && !lately;
    if starts {
        *launched = Some(Instant::now());
    }
    starts
}

/// The end of an app from before the last start leaves that start as it is.
fn app_ended(ran: Option<Duration>) {
    LAUNCHED
        .lock()
        .take_if(|at| ran.is_none_or(|ran| at.elapsed() >= ran));
}

fn turn_off() {
    let state = STATE
        .get()
        .expect("the menu shows only after `run` sets `STATE`");
    if let Err(error) = stop_sharing(&state.server) {
        let (title, body) = not_off_notification(&error);
        platform::notify_text("not-off", title, &body);
        return open_app(Some("readwyn://server"));
    }
    let _ = LoginItem.unregister();
    exit_after_stop();
}

fn exit_after_stop() -> ! {
    #[cfg(windows)]
    platform::end_icon();
    std::process::exit(0);
}

/// If the setting is not stored, keep the libraries: the next holder would share them again.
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

#[cfg(target_os = "macos")]
fn right_click_entries() -> Vec<MenuEntry> {
    vec![MenuEntry::Action(hide_icon_label(), MenuAction::HideIcon)]
}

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

fn hidden_notification() -> (&'static str, &'static str) {
    (
        ryn_text::text!("agent-hidden-title"),
        ryn_text::text!("agent-hidden-body"),
    )
}

struct AfterHide {
    id: &'static str,
    title: &'static str,
    body: String,
    page: &'static str,
}

fn hide_icon_of(server: &Arc<Server>) -> AfterHide {
    if let Err(error) = server.set_menu_bar_icon(false) {
        return AfterHide {
            id: "not-hidden",
            title: ryn_text::text!("agent-not-hidden-title"),
            body: error.message,
            page: "readwyn://server",
        };
    }
    let (title, body) = hidden_notification();
    AfterHide {
        id: "hidden",
        title,
        body: body.to_owned(),
        page: "readwyn://server/menu-bar",
    }
}

fn hide_icon() {
    let Some(state) = STATE.get() else { return };
    let after = hide_icon_of(&state.server);
    platform::notify_text(after.id, after.title, &after.body);
    // The notification can be off: the app shows the setting too.
    open_app(Some(after.page));
}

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
    Open,
}

fn answer_of(action: &str) -> Answer {
    match action {
        "allow" => Answer::Allow,
        "deny" => Answer::Deny,
        _ => Answer::Open,
    }
}

/// The ID comes last, so a `:` in it cannot make two keys equal.
fn pair_key(request: &PairRequest) -> String {
    // Not UI text: a key.
    format!("pair:{}:{}:{}", request.at.0, request.address, request.id)
}

/// With the level, Allow of an old notification cannot give the level of a newer request of the
/// same millisecond.
fn access_key(request: &AccessRequest) -> String {
    // Not UI text: a key.
    format!("access:{}:{:?}:{}", request.at.0, request.level, request.id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Pair(Timestamp),
    Access(Level, Timestamp),
    Gone,
    Changed,
}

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

fn answer_shown(kind: RequestKind, id: &str, shown: Option<&str>, answer: Answer) {
    let Some(state) = STATE.get() else { return };
    if let Some(page) = page_after_answer(&state.server, kind, id, shown, answer) {
        open_app(Some(page));
    }
}

fn page_after_answer(
    server: &Server,
    kind: RequestKind,
    id: &str,
    shown: Option<&str>,
    answer: Answer,
) -> Option<&'static str> {
    let requests = Some("readwyn://server");
    let allow = match answer {
        Answer::Allow => true,
        Answer::Deny => false,
        Answer::Open => return requests,
    };
    let result = match shown_request(&server.connected_macs(), kind, id, shown) {
        Target::Gone => return None,
        Target::Changed => return requests,
        Target::Pair(at) => server.answer_request_shown(id, at, allow, Level::Reading),
        Target::Access(level, at) => server.answer_access_request_shown(id, allow, level, at),
    };
    match result {
        Err(error) if error.kind != ErrorKind::NotFound => {
            eprintln!("The answer to a request was not stored: {error}");
            requests
        }
        _ => None,
    }
}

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

type Notified = HashMap<(RequestKind, String), String>;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Posting {
    kind: RequestKind,
    id: String,
    key: String,
    title: String,
    body: String,
}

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

fn notify_requests() {
    let Some(state) = STATE.get() else { return };
    post_new_requests(state, |posting| {
        platform::notify_request(
            posting.kind,
            &posting.id,
            &posting.key,
            &posting.title,
            &posting.body,
        );
    });
}

fn post_new_requests(state: &State, post: impl FnMut(Posting)) {
    // Read the list under the lock: of two calls on two threads, the later one must see the later
    // list.
    let mut notified = state.notified.lock();
    let (postings, waiting) = to_post(&state.server.connected_macs(), &notified);
    postings.into_iter().for_each(post);
    *notified = waiting;
}

/// Status 0: launchd starts the agent again after any other status, every 10 s.
fn cannot_start(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(0);
}

pub fn run(home: &Path) -> ! {
    let core = match Core::production(home) {
        Ok(core) => Arc::new(core),
        // Not UI text: the log of the background server, `server.log`.
        Err(error) => cannot_start(&format!("Readwyn server could not start: {error}")),
    };
    let app_support = core.paths().app_support.clone();
    // No time limit: at login, macOS can open the app first, and the app holds the libraries until
    // it quits.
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
    let _ = STATE.set(State {
        server: server.clone(),
        notified: Mutex::new(Notified::new()),
    });
    server.set_on_show(platform::open_shown);
    if let Err(error) = server.start() {
        // Not UI text: the log of the background server, `server.log`.
        cannot_start(&format!("Readwyn server could not listen: {error}"));
    }
    // The setting goes off first: the server in the app reads it, and must not listen.
    server.set_on_stop({
        let server = server.clone();
        move || {
            let _ = server.save_enabled(false);
            server.release();
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_millis(300));
                exit_after_stop();
            });
        }
    });
    server.set_on_change(|| {
        platform::refresh_on_main_thread();
        notify_requests();
    });
    // Warms the library caches, so the first call of a paired Mac is fast.
    std::thread::spawn(move || {
        let _ = core.libraries();
    });
    platform::run()
}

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

    #[link(name = "AppKit", kind = "framework")]
    unsafe extern "C" {
        static NSWorkspaceApplicationKey: Id;
        static NSWorkspaceDidTerminateApplicationNotification: Id;
    }

    #[repr(C)]
    struct Queue {
        _private: [u8; 0],
    }

    unsafe extern "C" {
        static _dispatch_main_q: Queue;
        fn dispatch_async_f(
            queue: *const Queue,
            context: *mut c_void,
            work: extern "C" fn(*mut c_void),
        );
    }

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

    fn app_id() -> Id {
        // SAFETY: NSBundle is always available.
        unsafe {
            let bundle: Id = msg_send![class!(NSBundle), mainBundle];
            let id: Id = msg_send![bundle, bundleIdentifier];
            if id.is_null() {
                string("com.readwyn.Readwyn")
            } else {
                id
            }
        }
    }

    pub fn activate_app() -> bool {
        // SAFETY: NSRunningApplication calls with valid objects.
        unsafe {
            let apps: Id = msg_send![class!(NSRunningApplication), runningApplicationsWithBundleIdentifier: app_id()];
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

    pub const FRONT_URL: Option<&str> = None;

    /// The server calls it on the thread of a connection, and AppKit wants the main thread.
    pub fn open_shown(urls: &[String]) {
        extern "C" fn open(urls: *mut c_void) {
            // SAFETY: the box of `dispatch_async_f` below, which calls this function once.
            let urls = unsafe { Box::from_raw(urls.cast::<Vec<String>>()) };
            super::open_app_at(&urls, true);
        }
        let urls = Box::into_raw(Box::new(urls.to_vec()));
        // SAFETY: the main queue is a static of libdispatch, and `open` takes the box.
        unsafe { dispatch_async_f(&_dispatch_main_q, urls.cast(), open) };
    }

    pub fn launch_binary(urls: &[String]) -> std::io::Result<std::process::Child> {
        let mut command = std::process::Command::new(std::env::current_exe()?);
        for url in urls {
            command.arg("--open").arg(url);
        }
        command.spawn()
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

    extern "C" fn other_app_ended(_: &Object, _: Sel, notification: Id) {
        // SAFETY: a notification of NSWorkspace, whose `userInfo` has the NSRunningApplication.
        unsafe {
            let info: Id = msg_send![notification, userInfo];
            let app: Id = msg_send![info, objectForKey: NSWorkspaceApplicationKey];
            let id: Id = msg_send![app, bundleIdentifier];
            if rust_string(id) != rust_string(app_id()) {
                return;
            }
            // nil for an app that Launch Services did not start.
            let date: Id = msg_send![app, launchDate];
            let ran = (!date.is_null()).then(|| {
                let start: f64 = msg_send![date, timeIntervalSinceNow];
                Duration::try_from_secs_f64(-start).unwrap_or_default()
            });
            super::app_ended(ran);
        }
    }

    extern "C" fn should_reopen(_: &Object, _: Sel, _: Id, _: BOOL) -> BOOL {
        super::open_app(None);
        NO
    }

    extern "C" fn did_become_active(_: &Object, _: Sel, _: Id) {
        // An `open` with a URL also activates this process: wait for the URL.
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
            // Do not hold the lock while the menu shows: its actions can remove the item.
            let item = ITEM.lock().as_ref().map(|item| item.0);
            if let Some(item) = item {
                let _: () = msg_send![item, popUpStatusItemMenu: menu];
            }
        }
    }

    extern "C" fn ignore(_: &Object, _: Sel, _: Id) {}

    extern "C" fn open_app(_: &Object, _: Sel, _: Id) {
        // The activation leaves a minimized window in the Dock: the window reads this URL from the
        // status and comes to the front.
        super::open_app_at(&["readwyn://".to_owned()], false);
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
        super::hide_icon();
        // The menu of the item still runs: remove the item after its loop ends.
        // SAFETY: the target answers `refresh:`.
        unsafe {
            let nil: Id = std::ptr::null_mut();
            let _: () = msg_send![target(), performSelector: sel!(refresh:) withObject: nil afterDelay: 0.0f64];
        }
    }

    extern "C" fn refresh_selector(_: &Object, _: Sel, _: Id) {
        refresh();
    }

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

    /// The identifier has no key: a new request of the same Mac replaces the notification.
    pub fn notify_request(kind: RequestKind, id: &str, key: &str, title: &str, body: &str) {
        notify(
            &format!("{}-{id}", kind.as_str()),
            title,
            body,
            Some((kind, id, key)),
        );
    }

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
                sel!(otherAppEnded:),
                other_app_ended as extern "C" fn(&Object, Sel, Id),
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

    pub fn run() -> ! {
        // SAFETY: AppKit set-up on the main thread.
        unsafe {
            let app: Id = msg_send![class!(NSApplication), sharedApplication];
            // NSApplicationActivationPolicyAccessory.
            let _: BOOL = msg_send![app, setActivationPolicy: 1isize];
            *TARGET.lock() = Some(Item(declare_target()));
            let _: () = msg_send![app, setDelegate: target()];
            let workspace: Id = msg_send![class!(NSWorkspace), sharedWorkspace];
            let center: Id = msg_send![workspace, notificationCenter];
            let _: () = msg_send![center,
                addObserver: target()
                selector: sel!(otherAppEnded:)
                name: NSWorkspaceDidTerminateApplicationNotification
                object: std::ptr::null_mut::<Object>()];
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

// No D-Bus code: its tests run on every system.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
#[path = "waiters.rs"]
mod waiters;

#[cfg(test)]
#[path = "agent_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "agent_notified_requests_stay_bounded_tests.rs"]
mod agent_notified_requests_stay_bounded_tests;
