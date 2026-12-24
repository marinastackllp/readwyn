use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use async_channel::{Receiver, Sender};
use ksni::blocking::TrayMethods;
use ryn_api::child::executable;

use super::waiters::{Mailbox, Waiters};
use super::*;

/// Linux has no activation of another process: the window reads this URL from the status and comes
/// to the front. It shows no page.
pub const FRONT_URL: Option<&str> = Some("readwyn://");

/// GNOME draws an icon whose name ends in `-symbolic` in the colour of the panel text.
const ICON_NAME: &str = "readwyn-symbolic";

const APP_ID: &str = "com.readwyn.Readwyn";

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

/// The PID decides between two starts in the same clock tick.
fn start_order(proc: &Path, pid: u32) -> Option<(u64, u32)> {
    let stat = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).ok()?;
    let (_, fields) = stat.rsplit_once(')')?;
    // `starttime` is field 22 of proc_pid_stat(5), and the state after the `)` is field 3.
    Some((fields.split_whitespace().nth(19)?.parse().ok()?, pid))
}

fn older_app_among(proc: &Path, exe: &Path, uid: u32, me: u32) -> bool {
    let mine = start_order(proc, me);
    app_processes(proc, exe, uid, me)
        .into_iter()
        .filter_map(|pid| start_order(proc, pid))
        .any(|other| mine.is_none_or(|mine| other < mine))
}

fn with_processes(find: impl Fn(&Path, &Path, u32, u32) -> bool) -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    // SAFETY: getuid has no preconditions.
    let uid = unsafe { libc::getuid() };
    find(Path::new("/proc"), &exe, uid, std::process::id())
}

pub fn activate_app() -> bool {
    with_processes(|proc, exe, uid, me| !app_processes(proc, exe, uid, me).is_empty())
}

/// Not each other app: of two starts at the same moment, both would hand their books over, and no
/// window would open them.
pub fn older_app_runs() -> bool {
    with_processes(older_app_among)
}

pub fn open_shown(urls: &[String]) {
    super::open_app_at(urls, true);
}

pub fn launch_app(_bundle: &Path, urls: &[String]) {
    launch_binary(urls);
}

/// In a process group of its own, so that the app keeps running if this process stops.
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
        // Without the wait, the app leaves a zombie.
        Ok(mut child) => {
            std::thread::spawn(move || child.wait());
        }
        Err(error) => eprintln!("Readwyn could not start: {error}"),
    }
}

static TRAY: Mutex<Option<ksni::blocking::Handle<ReadwynTray>>> = Mutex::new(None);
static TRAY_FAILED: AtomicBool = AtomicBool::new(false);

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

fn tray_menu(entries: Vec<MenuEntry>) -> Vec<ksni::MenuItem<ReadwynTray>> {
    use ksni::menu::StandardItem;
    entries
        .into_iter()
        .map(|entry| match entry {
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

/// GNOME fills the path with the colour of the panel text. KDE colours the class
/// `ColorScheme-Text`.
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
            // The tray of the desktop can start after this process at login: the item waits for it.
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
        // The empty update: the menu reads the status anew.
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

/// On another thread: the change can come from a callback of the tray menu, which waits for it.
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

/// ARGB32 in network byte order.
fn mark_argb(side: usize, rgb: [u8; 3]) -> Vec<u8> {
    let points: Vec<(f64, f64)> = mark_points()
        .into_iter()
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

fn png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mut raw = Vec::new();
    for row in rgba.chunks(width as usize * 4) {
        raw.push(0);
        raw.extend_from_slice(row);
    }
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
    header.extend_from_slice(&[8, 6, 0, 0, 0]);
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

/// Deny and Allow carry the `key` of the request: a replaced notification has the same ID as the
/// new one.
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

static WAITERS: Mutex<Option<Waiters<Sender<Content>>>> = Mutex::new(None);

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

fn wait(slot: &str, generation: u64, content: Content, mail: Receiver<Content>) {
    let result = zbus::block_on(async {
        let bus = RequestBus::open().await?;
        serve(slot, generation, content, &mail, bus, super::answer_shown).await
    });
    if let Err(error) = result {
        eprintln!("The notification of a request failed ({error})");
        WAITERS
            .lock()
            .get_or_insert_default()
            .forget(slot, generation);
    }
}

enum Event {
    Mail(Content),
    Action { action: String, replaced: bool },
    Closed,
}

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
                    answer_shown(content.kind, &content.id, key, answer);
                }
                if replaced {
                    continue;
                }
            }
            Event::Closed => {}
        }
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
        shown = bus.notify(0, &content).await?;
    }
}

fn newest(mut content: Content, mail: &Receiver<Content>) -> Content {
    while let Ok(newer) = mail.try_recv() {
        content = newer;
    }
    content
}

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

    /// A signal from before the reply is of the notification that `shown` replaced: the close of
    /// that one is no event.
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
