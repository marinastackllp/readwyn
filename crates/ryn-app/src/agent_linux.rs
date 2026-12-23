//! The background server on Linux: the tray icon, the notifications, and the start of
//! the app.
//!
//! - The icon is a StatusNotifierItem with its menu over D-Bus (`ksni`): the tray of KDE,
//!   and of GNOME with the AppIndicator extension. It shows while the setting "Show the
//!   Readwyn icon in the system tray" is on, as the menu bar icon on macOS.
//! - The notifications go to org.freedesktop.Notifications (`notify-rust`), with the
//!   actions Deny and Allow.
//! - The app with a window is a process of this binary without `--server` (`/proc`).
//!
//! If the session has no D-Bus, no tray, or no notification service, the server runs
//! without it. The tray icon waits for a tray that starts after the server at login. A
//! request without a notification service still shows in the app.
//!
//! The rules of the tray (`LinuxTray.dc.html`):
//! - KDE shows the icon in its system tray. GNOME shows it with the AppIndicator extension,
//!   which Ubuntu enables by default. The icon shows while Readwyn server is on and the
//!   setting is on (`ServerConfig::menu_bar_icon`, the same setting as the menu bar icon).
//! - The icon is the mark as a symbolic icon. The server writes `readwyn-symbolic.svg` to
//!   `<cache>/icons` (`~/.cache/readwyn/icons`) and gives that folder as `IconThemePath`.
//!   GNOME draws a `-symbolic` icon in the colour of the panel text, as macOS draws a
//!   template image, and KDE colours its class `ColorScheme-Text`. A tray that does not find
//!   the icon by its name draws the mark from pixels, in the text colour of the dark top
//!   bar of the design (`#f2f3f5`).
//! - A click on the icon opens the menu. The menu has the same items as on macOS, with the
//!   green dot in the status line. GNOME draws the dot at the right end of the status line,
//!   not at its start as the board shows. The menu reads the status each time the server
//!   changes. An action of the menu runs on its own thread, because the tray waits for its
//!   callback.
//! - "Don’t show this icon" hides the icon, posts the notification "The system tray icon is
//!   hidden" with "To show it again, open Settings › Other devices.", and opens the app at
//!   `readwyn://server/menu-bar`.
//!
//! The notifications have the app name "Readwyn" and the icon and desktop entry
//! `com.readwyn.Readwyn`. A request has the buttons Deny and Allow, in this order, with the
//! same texts as on macOS. A click on the notification itself opens the app at
//! `readwyn://server`. Allow and Deny answer only the request that the notification shows,
//! as on macOS. `crate::waiters` gives the waiter of each request slot.
//!
//! The start of the app: the app with a window is a process of the user that runs the same
//! executable as the server, without `--server`. The server finds it in `/proc`: the link
//! `exe` (without the mark " (deleted)" of a binary that a new build replaced) and the
//! arguments in `cmdline`. If the app runs, the server sets `ServerStatus::show`, as on
//! macOS; "Open Readwyn" sets the URL `readwyn://`, for which the window shows no page and
//! comes to the front. If the app does not run, the server starts the binary with
//! `--open URL`, in a process group of its own, and the 10 s rule against a second instance
//! applies too (`crate::agent`). On GNOME with Wayland, a window that the app activates
//! without an activation token does not come to the front: GNOME shows the notification
//! "“Other devices” is ready" instead of the window.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use async_channel::{Receiver, Sender};
use ksni::blocking::TrayMethods;
use ryn_api::child::executable;

use super::waiters::{Mailbox, Waiters};
use super::*;

/// The window reads a page from the status to come to the front: Linux has no
/// activation of another process. An "Open Readwyn" without a page asks for this URL,
/// which shows no page.
pub const FRONT_URL: Option<&str> = Some("readwyn://");

/// The name of the icon in the folder of `icon_dir`. A name that ends in `-symbolic`
/// makes GNOME draw it in the colour of the panel text, as macOS draws a template image.
const ICON_NAME: &str = "readwyn-symbolic";

/// The desktop entry and the icon of the app, which the package installs.
const APP_ID: &str = "com.readwyn.Readwyn";

/// The processes of the app with a window: the processes of this user, other than `me`,
/// whose executable is `exe`. A process with `--server`, `--cli`, or `--cli-host` has no
/// window.
fn app_processes(proc: &Path, exe: &Path, uid: u32, me: u32) -> Vec<u32> {
    use std::os::unix::fs::MetadataExt;
    let exe = executable(exe);
    let Ok(entries) = std::fs::read_dir(proc) else {
        return Vec::new();
    };
    let mut pids: Vec<u32> = entries
        .flatten()
        .filter_map(|entry| {
            let pid: u32 = entry.file_name().to_str()?.parse().ok()?;
            let dir = entry.path();
            if pid == me || dir.metadata().ok()?.uid() != uid {
                return None;
            }
            if executable(&std::fs::read_link(dir.join("exe")).ok()?) != exe {
                return None;
            }
            // The background server, a command of `readwyn-cli`, and its command host run
            // the same executable without a window.
            let cmdline = std::fs::read(dir.join("cmdline")).ok()?;
            let windowless = cmdline
                .split(|&b| b == 0)
                .any(|arg| matches!(arg, b"--server" | b"--cli" | b"--cli-host"));
            (!windowless).then_some(pid)
        })
        .collect();
    pids.sort_unstable();
    pids
}

/// True if the app with a window runs: it then reads the page from the status of the
/// server (`ServerStatus::show`) and comes to the front.
pub fn activate_app() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    // SAFETY: getuid has no preconditions.
    let uid = unsafe { libc::getuid() };
    !app_processes(Path::new("/proc"), &exe, uid, std::process::id()).is_empty()
}

/// Linux has no app bundle: `open_app` starts the binary itself.
pub fn launch_app(_bundle: &Path, urls: &[String]) {
    launch_binary(urls);
}

/// Starts the app: the binary itself, with `--open URL` for each URL, in a process group
/// of its own, so that it keeps running if this process stops.
pub fn launch_binary(urls: &[String]) {
    use std::os::unix::process::CommandExt;
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let mut command = std::process::Command::new(executable(&exe));
    for url in urls {
        command.arg("--open").arg(url);
    }
    command.stdin(std::process::Stdio::null()).process_group(0);
    match command.spawn() {
        // The app is a child of this process: wait for it, so that it leaves no zombie.
        Ok(mut child) => {
            std::thread::spawn(move || child.wait());
        }
        Err(error) => eprintln!("Readwyn could not start: {error}"),
    }
}

static TRAY: Mutex<Option<ksni::blocking::Handle<ReadwynTray>>> = Mutex::new(None);
/// True after the first error of the tray: the error shows once.
static TRAY_FAILED: AtomicBool = AtomicBool::new(false);

/// The StatusNotifierItem of the server. Its menu reads the status when it is built.
struct ReadwynTray {
    icon_dir: Option<PathBuf>,
}

impl ksni::Tray for ReadwynTray {
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        crate::login_item::LABEL.to_owned()
    }

    fn title(&self) -> String {
        ryn_text::text!("agent-name").to_owned()
    }

    fn icon_theme_path(&self) -> String {
        self.icon_dir
            .as_ref()
            .map(|dir| dir.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    fn icon_name(&self) -> String {
        if self.icon_dir.is_some() {
            ICON_NAME.to_owned()
        } else {
            String::new()
        }
    }

    /// The mark as pixels, for a tray that does not find the icon by its name: in the
    /// text colour of the dark top bar of the design.
    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        [16, 22, 24, 32, 48]
            .into_iter()
            .map(|side| ksni::Icon {
                width: side,
                height: side,
                data: mark_argb(side as usize, [0xf2, 0xf3, 0xf5]),
            })
            .collect()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            title: ryn_text::text!("agent-name").to_owned(),
            ..Default::default()
        }
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        let Some(state) = STATE.get() else {
            return Vec::new();
        };
        tray_menu(super::menu_entries(&state.server.status()))
    }
}

/// The tray menu of `entries`. A tray has one menu for both mouse buttons, so the
/// right-click menu of macOS has no counterpart: its item is in this menu.
fn tray_menu(entries: Vec<MenuEntry>) -> Vec<ksni::MenuItem<ReadwynTray>> {
    use ksni::menu::StandardItem;
    entries
        .into_iter()
        .map(|entry| match entry {
            // The status line of the design is in the text colour, with the green dot.
            MenuEntry::Status(label) => StandardItem {
                label,
                icon_data: live_dot_png(),
                ..Default::default()
            }
            .into(),
            MenuEntry::Line(label) => StandardItem {
                label,
                enabled: false,
                ..Default::default()
            }
            .into(),
            MenuEntry::Action(label, action) => StandardItem {
                label: label.to_owned(),
                // The menu waits for its callback: the action runs on its own thread.
                activate: Box::new(move |_| {
                    std::thread::spawn(move || perform(action));
                }),
                ..Default::default()
            }
            .into(),
            MenuEntry::Separator => ksni::MenuItem::Separator,
        })
        .collect()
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
            refresh();
            let (title, body) = super::hidden_notification();
            notify_text("hidden", title, body);
            // The notification can be off: the app shows the setting too.
            super::open_app(Some("readwyn://server/menu-bar"));
        }
    }
}

fn icon_dir() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let dir = ryn_core::config::Paths::for_home(&home)
        .cache_root
        .join("icons");
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join(format!("{ICON_NAME}.svg"));
    let svg = symbolic_svg();
    if std::fs::read_to_string(&path).ok().as_deref() != Some(svg.as_str()) {
        std::fs::write(&path, svg).ok()?;
    }
    Some(dir)
}

/// The mark of the UI icons as a symbolic icon. GNOME fills its path with the colour of
/// the panel text; KDE colours `ColorScheme-Text` with the text colour of its theme.
fn symbolic_svg() -> String {
    include_str!("../../ryn-ui/assets/icons/mark.svg").replacen(
        "<path fill=\"#000\"",
        "<style>.ColorScheme-Text{color:#232629}</style>\
         <path class=\"ColorScheme-Text\" fill=\"currentColor\"",
        1,
    )
}

fn refresh() {
    let Some(state) = STATE.get() else { return };
    let show = state.server.config().menu_bar_icon;
    let mut tray = TRAY.lock();
    match (show, tray.as_ref()) {
        (true, None) => {
            // The tray of the desktop can start after this process at login: the item
            // waits for it.
            let item = ReadwynTray {
                icon_dir: icon_dir(),
            }
            .assume_sni_available(true)
            .spawn();
            match item {
                Ok(handle) => *tray = Some(handle),
                Err(error) => {
                    if !TRAY_FAILED.swap(true, Ordering::Relaxed) {
                        eprintln!("Readwyn server has no tray icon: {error}");
                    }
                }
            }
        }
        // The menu reads the status anew.
        (true, Some(handle)) => {
            handle.update(|_| {});
        }
        (false, Some(handle)) => {
            handle.shutdown().wait();
            *tray = None;
        }
        (false, None) => {}
    }
}

/// Follows the settings and the status on another thread: the change can come from a
/// callback of the tray menu, which waits for it.
pub fn refresh_on_main_thread() {
    std::thread::spawn(refresh);
}

fn inside(points: &[(f64, f64)], x: f64, y: f64) -> bool {
    let mut inside = false;
    let mut j = points.len() - 1;
    for i in 0..points.len() {
        let ((xi, yi), (xj, yj)) = (points[i], points[j]);
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// The mark on a square of `side` pixels, as the UI icon places it on its 64-unit grid,
/// in the colour `rgb`: ARGB32 in network byte order, with 4 × 4 samples per pixel.
fn mark_argb(side: usize, rgb: [u8; 3]) -> Vec<u8> {
    let points: Vec<(f64, f64)> = mark_points()
        .into_iter()
        // The UI icon moves the mark down 1.5 units to centre it.
        .map(|(x, y)| (x, y + 1.5))
        .collect();
    let scale = 64.0 / side as f64;
    let mut data = Vec::with_capacity(side * side * 4);
    for py in 0..side {
        for px in 0..side {
            let mut hits = 0u32;
            for sy in 0..4 {
                for sx in 0..4 {
                    let x = (px as f64 + (sx as f64 + 0.5) / 4.0) * scale;
                    let y = (py as f64 + (sy as f64 + 0.5) / 4.0) * scale;
                    hits += inside(&points, x, y) as u32;
                }
            }
            data.push((hits * 255 / 16) as u8);
            data.extend_from_slice(&rgb);
        }
    }
    data
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in bytes {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// A PNG of `width` × `height` RGBA pixels, without compression.
fn png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mut raw = Vec::new();
    for row in rgba.chunks(width as usize * 4) {
        raw.push(0); // No filter.
        raw.extend_from_slice(row);
    }
    // zlib: stored blocks, then the Adler-32 of the data.
    let mut zlib = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = raw.chunks(65_535).collect();
    for (index, block) in blocks.iter().enumerate() {
        zlib.push((index + 1 == blocks.len()) as u8);
        let len = block.len() as u16;
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&(!len).to_le_bytes());
        zlib.extend_from_slice(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in &raw {
        a = (a + byte as u32) % 65_521;
        b = (b + a) % 65_521;
    }
    zlib.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut header = Vec::new();
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[8, 6, 0, 0, 0]); // 8 bits, RGBA.
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    for (kind, data) in [
        (b"IHDR", header.as_slice()),
        (b"IDAT", zlib.as_slice()),
        (b"IEND", &[][..]),
    ] {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let start = out.len();
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        let crc = crc32(&out[start..]);
        out.extend_from_slice(&crc.to_be_bytes());
    }
    out
}

/// The green dot of the status line: 8 px in the middle of 16 px, the green of the
/// design (`#28c840`).
fn live_dot_png() -> Vec<u8> {
    let side = 16usize;
    let mut rgba = Vec::with_capacity(side * side * 4);
    for py in 0..side {
        for px in 0..side {
            let mut hits = 0u32;
            for sy in 0..4 {
                for sx in 0..4 {
                    let x = px as f64 + (sx as f64 + 0.5) / 4.0 - 8.0;
                    let y = py as f64 + (sy as f64 + 0.5) / 4.0 - 8.0;
                    hits += (x * x + y * y <= 16.0) as u32;
                }
            }
            rgba.extend_from_slice(&[0x28, 0xc8, 0x40, (hits * 255 / 16) as u8]);
        }
    }
    png(side as u32, side as u32, &rgba)
}

const NOTIFICATIONS: &str = "org.freedesktop.Notifications";
const NOTIFICATIONS_PATH: &str = "/org/freedesktop/Notifications";

/// The buttons of a request notification, as pairs of an action and its label. "default"
/// is a click on the notification itself; the buttons show in this order. Deny and Allow
/// carry the `key` of the request: a replaced notification has the same ID as the new one.
fn request_actions(key: &str) -> [String; 6] {
    [
        "default".to_owned(),
        ryn_text::text!("agent-open-app").to_owned(),
        // Not UI text: an action.
        format!("deny:{key}"),
        ryn_text::text!("agent-deny").to_owned(),
        // Not UI text: an action.
        format!("allow:{key}"),
        ryn_text::text!("agent-allow").to_owned(),
    ]
}

/// The waiters of the request notifications: one thread with one D-Bus connection for
/// each request slot (`waiters.rs`). An entry leaves when its notification closes or gets
/// an answer: the map holds only the notifications that show, also when peers on the
/// network ask with many device IDs.
static WAITERS: Mutex<Option<Waiters<Sender<Content>>>> = Mutex::new(None);

/// What the notification of a request shows, and the request that its buttons answer:
/// the kind, the ID of the device, and the key of the request (`pair_key`, `access_key`
/// of agent.rs).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Content {
    kind: RequestKind,
    id: String,
    key: String,
    title: String,
    body: String,
}

impl Mailbox for Sender<Content> {
    type Mail = Content;

    fn deliver(&self, mail: Content) -> Result<(), Content> {
        self.try_send(mail)
            .map_err(async_channel::TrySendError::into_inner)
    }

    fn has_mail(&self) -> bool {
        !self.is_empty()
    }
}

/// The answer of an action of the notification service to a request notification, with the
/// key of its request (`request_actions`): none if the notification closed without an action.
fn answer_of_action(action: &str) -> Option<(Answer, Option<&str>)> {
    let (name, key) = match action.split_once(':') {
        Some((name, key)) => (name, Some(key)),
        None => (action, None),
    };
    (action != "__closed").then(|| (super::answer_of(name), key))
}

pub fn notify_text(_id: &str, title: &str, body: &str) {
    let (title, body) = (title.to_owned(), body.to_owned());
    std::thread::spawn(move || {
        let shown = notify_rust::Notification::new()
            .appname(ryn_text::text!("agent-app-name"))
            .icon(APP_ID)
            .hint(notify_rust::Hint::DesktopEntry(APP_ID.to_owned()))
            .summary(&title)
            .body(&ryn_parse::escape::text(&body))
            .show();
        if let Err(error) = shown {
            eprintln!("{title} {body} ({error})");
        }
    });
}

/// The notification of the request `key` of the device `id`, with Deny and Allow. Allow
/// and Deny answer only the request `key`: if the device asked again, the app opens at
/// Settings › Other devices (`answer_shown` of agent.rs). A new request of the same kind
/// and device updates the notification of the waiter of that request, as macOS replaces
/// it: it opens no D-Bus connection and starts no thread.
pub fn notify_request(kind: RequestKind, id: &str, key: &str, title: &str, body: &str) {
    let slot = format!("{}-{id}", kind.as_str());
    let content = Content {
        kind,
        id: id.to_owned(),
        key: key.to_owned(),
        title: title.to_owned(),
        body: body.to_owned(),
    };
    let mut waiters = WAITERS.lock();
    let waiters = waiters.get_or_insert_default();
    let Err(content) = waiters.post(&slot, content) else {
        return;
    };
    let (mailbox, mail) = async_channel::unbounded();
    let generation = waiters.start(&slot, mailbox);
    let started = std::thread::Builder::new()
        .name("readwyn-request-notification".into())
        .spawn({
            let slot = slot.clone();
            move || wait(&slot, generation, content, mail)
        });
    if let Err(error) = started {
        waiters.forget(&slot, generation);
        eprintln!("{title} {body} ({error})");
    }
}

/// The waiter of the request slot `slot`: it shows the notification of `content`, updates
/// it with each mail, and answers the request with the action of the user. After an
/// answer or a close, it goes on with the mail that came meanwhile, or it ends.
fn wait(slot: &str, generation: u64, content: Content, mail: Receiver<Content>) {
    let result = zbus::block_on(async {
        let bus = RequestBus::open().await?;
        serve(slot, generation, content, &mail, bus, super::answer_shown).await
    });
    if let Err(error) = result {
        // No D-Bus or no notification service: the request still shows in the app.
        eprintln!("The notification of a request failed ({error})");
        WAITERS
            .lock()
            .get_or_insert_default()
            .forget(slot, generation);
    }
}

enum Event {
    Mail(Content),
    /// `replaced`: the user acted on the notification that the shown one replaced.
    Action {
        action: String,
        replaced: bool,
    },
    Closed,
}

/// A notification that shows: its ID, and the position of the reply that gave the ID.
#[derive(Clone, Copy)]
struct Shown {
    id: u32,
    since: zbus::message::Sequence,
}

async fn serve(
    slot: &str,
    generation: u64,
    mut content: Content,
    mail: &Receiver<Content>,
    mut bus: RequestBus,
    answer_shown: impl Fn(RequestKind, &str, Option<&str>, Answer),
) -> zbus::Result<()> {
    let mut shown = bus.notify(0, &content).await?;
    loop {
        let event = futures_lite::future::or(
            async {
                match mail.recv().await {
                    Ok(newer) => Ok(Event::Mail(newer)),
                    // Only the entry of this waiter has the mailbox; it is gone.
                    // Not UI text: an error for developers.
                    Err(_) => Err(zbus::Error::Failure("the waiter left its slot".into())),
                }
            },
            bus.event_of(shown),
        )
        .await?;
        match event {
            Event::Mail(newer) => {
                content = newest(newer, mail);
                shown = bus.notify(shown.id, &content).await?;
                continue;
            }
            Event::Action { action, replaced } => {
                if let Some((answer, key)) = answer_of_action(&action) {
                    // The answer runs `notify_requests`, which can post into this mailbox.
                    answer_shown(content.kind, &content.id, key, answer);
                }
                if replaced {
                    continue;
                }
            }
            Event::Closed => {}
        }
        // The notification is done. The lock of the waiters makes sure that no mail
        // comes between the check and the end.
        if WAITERS
            .lock()
            .get_or_insert_default()
            .may_end(slot, generation)
        {
            return Ok(());
        }
        let Ok(newer) = mail.try_recv() else {
            return Ok(());
        };
        content = newest(newer, mail);
        // The old notification closed: the service gives a new ID.
        shown = bus.notify(0, &content).await?;
    }
}

/// The newest of `content` and the mail that waits: a waiter shows only the request
/// that waits now.
fn newest(mut content: Content, mail: &Receiver<Content>) -> Content {
    while let Ok(newer) = mail.try_recv() {
        content = newer;
    }
    content
}

/// The D-Bus connection of a waiter, with the stream of the signals of the notification
/// service. The match rules go to the bus once, when the waiter starts.
struct RequestBus {
    connection: zbus::Connection,
    signals: zbus::MessageStream,
}

impl RequestBus {
    async fn open() -> zbus::Result<RequestBus> {
        let connection = zbus::Connection::session().await?;
        let signals = zbus::MessageStream::from(&connection);
        let proxy = zbus::fdo::DBusProxy::new(&connection).await?;
        for member in ["ActionInvoked", "NotificationClosed"] {
            let rule = zbus::MatchRule::builder()
                .msg_type(zbus::message::Type::Signal)
                .interface(NOTIFICATIONS)?
                .path(NOTIFICATIONS_PATH)?
                .member(member)?
                .build();
            proxy.add_match_rule(rule).await?;
        }
        Ok(RequestBus {
            connection,
            signals,
        })
    }

    /// Shows `content` in the notification `id`, or in a new notification if `id` is 0.
    async fn notify(&self, id: u32, content: &Content) -> zbus::Result<Shown> {
        let mut hints: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
        hints.insert("desktop-entry", APP_ID.into());
        let reply = self
            .connection
            .call_method(
                Some(NOTIFICATIONS),
                NOTIFICATIONS_PATH,
                Some(NOTIFICATIONS),
                // Not UI text: a method of D-Bus.
                "Notify",
                &(
                    ryn_text::text!("agent-app-name"),
                    id,
                    APP_ID,
                    content.title.as_str(),
                    ryn_parse::escape::text(&content.body).as_str(),
                    &request_actions(&content.key)[..],
                    hints,
                    -1i32,
                ),
            )
            .await?;
        Ok(Shown {
            id: reply.body().deserialize()?,
            since: reply.recv_position(),
        })
    }

    /// The next event of `shown`. A signal from before its reply is of the notification that
    /// it replaced: the close of that one is no event.
    async fn event_of(&mut self, shown: Shown) -> zbus::Result<Event> {
        use futures_lite::StreamExt;
        while let Some(message) = self.signals.next().await {
            let Ok(message) = message else { continue };
            let replaced = message.recv_position() < shown.since;
            let header = message.header();
            if header.message_type() != zbus::message::Type::Signal {
                continue;
            }
            match header.member().map(|member| member.as_str()) {
                Some("ActionInvoked") => {
                    if let Ok((id, action)) = message.body().deserialize::<(u32, String)>()
                        && id == shown.id
                    {
                        return Ok(Event::Action { action, replaced });
                    }
                }
                Some("NotificationClosed") => {
                    if let Ok((id, _reason)) = message.body().deserialize::<(u32, u32)>()
                        && id == shown.id
                        && !replaced
                    {
                        return Ok(Event::Closed);
                    }
                }
                _ => {}
            }
        }
        // Not UI text: an error for developers.
        Err(zbus::Error::Failure("the D-Bus connection ended".into()))
    }
}

/// Serves until the process ends: the server, the tray, and the notifications run on
/// their own threads.
pub fn run() -> ! {
    refresh();
    super::notify_requests();
    loop {
        std::thread::park();
    }
}

#[cfg(test)]
#[path = "agent_linux_tests.rs"]
mod tests;
