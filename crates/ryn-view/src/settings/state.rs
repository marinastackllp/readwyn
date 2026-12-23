//! The view state of the Settings window: its tabs, the state that every front end shares
//! ([`SettingsState`]), and the lines that its rows show. Each free function is pure. The
//! backend decides; these functions only word what it gives.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ryn_api::devices::{KnownDevice, OnDeviceConnect};
use ryn_api::server::size_label;
use ryn_api::{
    ConnectedMacs, Connection, DeviceInfo, DeviceOptions, DictionaryInfo, DictionaryState, Job,
    JobKind, JobState, Level, Library3dSettings, Library3dState, LibraryId, LibraryInfo,
    LibraryStats, OfflineBooks, PairedMac, PairingCode, PendingChanges, ReaderSettings,
    ServerStatus, ServiceInfo, Timestamp,
};
use ryn_library3d::Tier;

use super::actions::{DevicesReply, EreadersReply, LibrariesReply};
use super::reader_apps::ReaderAppsState;
use crate::asks::Asks;
use crate::download_line::DownloadLine;
use crate::format::{books_text, spoken_line};
use crate::listen::sample::VoiceSample;
use crate::state::{day_month_year, short_date};

/// A tab of the Settings window (`.ptabs`). The title row shows the name of the tab, and the
/// window title is "Settings" with the name of the tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Tab {
    #[default]
    Appearance,
    /// The language of the app and the fonts of the scripts (`SettingsLanguage.dc.html`).
    Language,
    Reading,
    Accessibility,
    Libraries,
    Library3d,
    Ereaders,
    /// The reading services, for example Goodreads, with their developer keys
    /// (`SettingsReadingServices.dc.html`).
    Services,
    Devices,
}

impl Tab {
    pub const ALL: [Tab; 9] = [
        Tab::Appearance,
        Tab::Language,
        Tab::Reading,
        Tab::Accessibility,
        Tab::Libraries,
        Tab::Library3d,
        Tab::Ereaders,
        Tab::Services,
        Tab::Devices,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Appearance => ryn_text::text!("settings-state-appearance"),
            Tab::Language => ryn_text::text!("languages-section"),
            Tab::Reading => ryn_text::text!("settings-state-reading"),
            Tab::Accessibility => ryn_text::text!("settings-state-accessibility"),
            Tab::Libraries => ryn_text::text!("settings-state-libraries"),
            Tab::Library3d => ryn_text::text!("settings-state-3d-library"),
            Tab::Ereaders => ryn_text::text!("settings-state-e-readers"),
            Tab::Services => ryn_text::text!("settings-state-reading-services"),
            Tab::Devices => ryn_text::text!("settings-state-other-devices"),
        }
    }

    /// What the tab holds, for a screen reader: the voices of read-aloud are in Speak at
    /// the end of Reading, and a reader cannot guess where they, Larger text, "Show
    /// progress under covers", and the sound cues of the 3D library are. Reading also says
    /// where the page colour of a book is. A tab that says only its name leaves the readers
    /// to walk every tab to find Rename and "Create library…" in Libraries, and pairing and
    /// the server in Other devices: every tab says what it holds.
    pub fn spoken(self) -> Option<&'static str> {
        Some(match self {
            Tab::Appearance => ryn_text::text!("settings-state-appearance-spoken"),
            Tab::Language => ryn_text::text!("settings-state-language-spoken"),
            Tab::Reading => ryn_text::text!("settings-state-reading-spoken"),
            Tab::Accessibility => ryn_text::text!("settings-state-accessibility-spoken"),
            Tab::Libraries => ryn_text::text!("settings-state-libraries-spoken"),
            Tab::Library3d => ryn_text::text!("settings-state-3d-library-spoken"),
            Tab::Ereaders => ryn_text::text!("settings-state-e-readers-spoken"),
            Tab::Services => ryn_text::text!("settings-state-reading-services-spoken"),
            Tab::Devices => ryn_text::text!("settings-state-other-devices-spoken"),
        })
    }

    /// The lists that the tab loads when it shows, in this order.
    pub fn loads(self) -> &'static [TabLoad] {
        match self {
            Tab::Appearance => &[],
            Tab::Language => &[TabLoad::Language],
            Tab::Reading => &[TabLoad::Reading],
            Tab::Accessibility => &[TabLoad::Reading],
            Tab::Libraries => &[TabLoad::Libraries],
            // The group Space lists the libraries with their books.
            Tab::Library3d => &[TabLoad::Libraries, TabLoad::Library3d],
            Tab::Ereaders => &[TabLoad::Ereaders],
            Tab::Services => &[TabLoad::Services],
            Tab::Devices => &[TabLoad::Devices],
        }
    }

    /// True if a change of the list `list` in another window loads it again: only the
    /// list that the tab shows loads again.
    pub fn reloads(self, list: TabLoad) -> bool {
        match list {
            TabLoad::Libraries => matches!(self, Tab::Libraries | Tab::Library3d),
            TabLoad::Services => self == Tab::Services,
            TabLoad::Ereaders => self == Tab::Ereaders,
            TabLoad::Devices => self == Tab::Devices,
            TabLoad::Reading | TabLoad::Library3d | TabLoad::Language => false,
        }
    }
}

/// A list that a tab of the Settings window loads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabLoad {
    /// The reader settings and the dictionaries.
    Reading,
    /// The libraries with their figures, and the jobs.
    Libraries,
    Library3d,
    Ereaders,
    /// The reading services.
    Services,
    /// The reader apps and Other devices.
    Devices,
    /// The language setting and the fonts of the scripts.
    Language,
}

pub fn tabs(connection: &Connection) -> Vec<Tab> {
    tabs_with(connection, crate::library3d::AVAILABLE)
}

/// The tabs that the window shows for `connection`. The libraries of this Mac show every
/// tab. On another device, Libraries and Reading services need the Admin level, and
/// E-readers the Read level: the developer key and the account of a reading service live
/// on the computer that holds the libraries, and only Admin changes them
/// (`SettingsRemoteGuest.dc.html`). If `library3d` is false, the 3D library tab does not
/// show.
pub fn tabs_with(connection: &Connection, library3d: bool) -> Vec<Tab> {
    let another = connection.shows_another_mac();
    let level = connection.effective_level();
    Tab::ALL
        .into_iter()
        .filter(|tab| match tab {
            Tab::Library3d => library3d,
            Tab::Libraries | Tab::Services => !another || level.is_admin(),
            Tab::Ereaders => !another || level.can_save(),
            _ => true,
        })
        .collect()
}

/// The section of the Readwyn icon in Other devices: the menu bar of macOS, the
/// notification area of Windows, the system tray of Linux (`LinuxSettingsMacs.dc.html`).
/// `system` is the value of `$system`: "mac", "windows", or "linux".
pub fn tray_section(system: &str) -> String {
    ryn_text::text!("settings-state-tray-section", system = system)
}

/// The option that shows the Readwyn icon in the section [`tray_section`].
pub fn tray_option(system: &str) -> String {
    ryn_text::text!("settings-state-tray-option", system = system)
}

/// The message of `readwyn://server/menu-bar`: the user hid the icon, and Other devices
/// shows where to show it again ([`tray_option`]).
pub fn tray_hidden(system: &str) -> String {
    ryn_text::text!("settings-state-tray-hidden", system = system)
}

/// The note under the accent colours in Appearance. Only macOS has a Dock icon of the
/// accent (`LinuxSettings.dc.html`).
pub fn accent_note(mac: bool) -> &'static str {
    if mac {
        ryn_text::text!("settings-state-colours-main-button-current-place-progress-app-icon-dock")
    } else {
        ryn_text::text!("settings-state-colours-main-button-current-place")
    }
}

/// The help of "Look speed" in Settings › 3D library. macOS names the trackpad, and every
/// other system names the touchpad (`LinuxSettings3d.dc.html`).
pub fn look_speed_note(mac: bool) -> &'static str {
    if mac {
        ryn_text::text!("settings-state-how-far-view-turns-when-you-move-mouse-one-finger")
    } else {
        ryn_text::text!("settings-state-how-far-view-turns-when")
    }
}

/// The note of "Moving" in Settings › 3D library: the setting of the system that makes a
/// glide a fade (`ryn_ui::motion`). `system` is the value of `$system`
/// (`LinuxSettings3d.dc.html`).
pub fn moving_note(system: &str) -> String {
    ryn_text::text!("settings-state-moving-note", system = system)
}

pub fn library_size_line(stats: &LibraryStats) -> String {
    let books = books_text(u64::from(stats.books));
    let size = library_bytes(stats.size_bytes);
    match &stats.volume {
        Some(volume) => ryn_text::text!(
            "settings-state-library-size-on",
            books = books,
            size = size,
            volume = volume.as_str()
        ),
        None => ryn_text::text!("settings-state-library-size", books = books, size = size),
    }
}

pub fn library_compact_line(stats: &LibraryStats, now: Timestamp) -> String {
    let free = if stats.reclaimable_bytes > 0 {
        ryn_text::text!(
            "settings-state-to-free",
            size = size_label(stats.reclaimable_bytes)
        )
    } else {
        ryn_text::text!("settings-state-nothing-to-free").to_owned()
    };
    let when = match stats.compacted_at {
        Some(at) => ryn_text::text!("settings-state-compacted", date = lower_date(at, now)),
        None => ryn_text::text!("settings-state-never-compacted").to_owned(),
    };
    format!("{free} · {when}")
}

/// The size of a library on disk: from 1 GB in GB with one decimal ("41.0 GB", as the
/// design shows), else as [`size_label`] gives it.
fn library_bytes(bytes: u64) -> String {
    const GB: f64 = 1_000_000_000.0;
    if bytes as f64 >= GB {
        ryn_text::text!(
            "server-size-gb",
            value = format!("{:.1}", bytes as f64 / GB)
        )
    } else {
        size_label(bytes)
    }
}

fn lower_date(at: Timestamp, now: Timestamp) -> String {
    const DAY: i64 = 86_400_000;
    match now.0.div_euclid(DAY) - at.0.div_euclid(DAY) {
        0 => ryn_text::text!("settings-state-today").to_owned(),
        1 => ryn_text::text!("settings-state-yesterday").to_owned(),
        _ => short_date(Some(at), now),
    }
}

pub fn compacting_line(percent: u8) -> String {
    ryn_text::text!("settings-state-compacting", percent = percent)
}

/// What a screen reader hears of the row of a library in Settings › Libraries, as the
/// description of its Rename button: whether it is open now, and its lines, in sentences
/// ("Open now. 21 books, 13 MB. 120 MB to free, last freed 12 Oct."). The drawn texts are
/// loose texts, which Orca ran together with a stray "·". The name of the library is not
/// in it: the name of the button says it, and Orca 46 dropped the row with
/// the name as a description too like the name ("Rename Home library…" and "Home library.
/// 0 books."). `compacting` is the share of a compaction that runs, in percent.
///
/// The row says only what a reader can use. A library that a compaction would not change
/// and that was never compacted says no compact line: "Nothing to free, never compacted"
/// was the first thing that a reader heard of a new library, and its Compact button is no
/// tab stop. An empty library, without books and with nothing to compact,
/// says no size: the size of an empty library tells nothing, and it is not known before
/// the list loads again. The row of a new library then says the same words from its save
/// to the load, and its Rename button, which has the focus, keeps its description: Orca
/// said a changed description of the focused button again.
pub fn library_lines_spoken(
    open_now: bool,
    stats: &LibraryStats,
    compacting: Option<u8>,
    now: Timestamp,
) -> String {
    let size = if stats.books == 0 && !stats.can_compact() && stats.volume.is_none() {
        books_text(0)
    } else {
        spoken_line(&library_size_line(stats))
    };
    let compact = match compacting {
        Some(percent) => Some(compacting_line(percent)),
        None if !stats.can_compact() && stats.compacted_at.is_none() => None,
        None => Some(library_compact_line(stats, now)),
    }
    .map(|line| spoken_line(&line));
    match (open_now, compact) {
        (true, Some(compact)) => ryn_text::text!(
            "settings-state-library-lines-open-spoken",
            size = size,
            compact = compact
        ),
        (false, Some(compact)) => ryn_text::text!(
            "settings-state-library-lines-spoken",
            size = size,
            compact = compact
        ),
        (true, None) => ryn_text::text!(
            "settings-state-library-lines-open-short-spoken",
            size = size
        ),
        (false, None) => ryn_text::text!("settings-state-library-lines-short-spoken", size = size),
    }
}

/// What a screen reader hears of the row of an e-reader in Settings › E-readers: its name,
/// whether it is connected, and its line, in sentences ("Kobo Libra Colour. 21 books,
/// syncing since 1 Dec 2026."). The drawn name is a loose text that Orca reads apart from
/// the row.
pub fn ereader_row_spoken(device: &KnownDevice) -> String {
    let line = spoken_line(&ereader_line(device));
    if device.connected.is_some() {
        ryn_text::text!(
            "settings-state-ereader-row-connected-spoken",
            name = device.name.as_str(),
            line = line
        )
    } else {
        ryn_text::text!(
            "settings-state-ereader-row-spoken",
            name = device.name.as_str(),
            line = line
        )
    }
}

/// The line of an e-reader: "31 books synced · syncing since 14 Mar 2024". The count is of
/// the books that the e-reader synced, not of the books on it (`SettingsDevices.dc.html`).
pub fn ereader_line(device: &KnownDevice) -> String {
    let books = crate::sync::books_synced(device.books);
    match device.last_synced {
        Some(last) if device.connected.is_none() => {
            ryn_text::text!(
                "settings-state-ereader-last-synced",
                books = books,
                date = day_month_year(last)
            )
        }
        _ => ryn_text::text!(
            "settings-state-ereader-since",
            books = books,
            date = day_month_year(device.first_synced)
        ),
    }
}

pub fn dictionary_line(info: &DictionaryInfo, now: Timestamp) -> DownloadLine {
    match &info.state {
        DictionaryState::Ready if info.downloadable => {
            let mut parts: Vec<String> = Vec::new();
            parts.extend(info.language.clone());
            if let Some(size) = info.disk_size {
                parts.push(ryn_text::text!(
                    "settings-state-size-here",
                    size = size_label(size)
                ));
            }
            if let Some(at) = info.installed_at {
                parts.push(ryn_text::text!(
                    "settings-state-updated",
                    date = lower_date(at, now)
                ));
            }
            DownloadLine::Plain(parts.join(" · "))
        }
        DictionaryState::Ready => {
            DownloadLine::Plain(ryn_text::text!("settings-state-on-this-mac-2").to_owned())
        }
        DictionaryState::NotDownloaded => match info.download_size {
            Some(total) if info.kept > 0 => DownloadLine::Plain(ryn_text::text!(
                "settings-state-kept",
                size = bytes_of(info.kept, total)
            )),
            Some(total) => DownloadLine::Plain(ryn_text::text!(
                "settings-state-offline-size",
                size = size_label(total)
            )),
            None => {
                DownloadLine::Plain(ryn_text::text!("settings-state-not-on-this-mac").to_owned())
            }
        },
        DictionaryState::Downloading {
            done,
            total,
            seconds_left,
        } => {
            let (share, mut line) = match total {
                Some(total) if *total > 0 => (share_of(*done, *total), bytes_of(*done, *total)),
                _ => (0.0, size_label(*done)),
            };
            if let Some(left) = crate::state::time_left(*seconds_left) {
                line.push_str(&format!(" · {left}"));
            }
            DownloadLine::Progress(share, line)
        }
        DictionaryState::Finishing { done, total } => {
            let share = share_of(*done, *total);
            DownloadLine::Progress(
                share,
                ryn_text::text!(
                    "settings-state-getting-ready",
                    percent = (share * 100.0).floor() as u32
                ),
            )
        }
        DictionaryState::Failed { message } => DownloadLine::Error(if info.kept > 0 {
            ryn_text::text!(
                "settings-state-failed-kept",
                reason = message.as_str(),
                size = size_label(info.kept)
            )
        } else {
            message.clone()
        }),
    }
}

fn share_of(done: u64, total: u64) -> f32 {
    if total == 0 {
        return 0.0;
    }
    let share = (done as f64 / total as f64).clamp(0.0, 1.0);
    ((share * 100.0).round() / 100.0) as f32
}

pub fn bytes_of(done: u64, total: u64) -> String {
    let (done, total) = (size_label(done), size_label(total));
    match (
        ryn_api::server::size_value_and_unit(&done),
        ryn_api::server::size_value_and_unit(&total),
    ) {
        (Some((value, unit)), Some((_, total_unit))) if unit == total_unit => {
            ryn_text::text!(
                "settings-state-bytes-of",
                done = value,
                total = total.as_str()
            )
        }
        _ => ryn_text::text!(
            "settings-state-bytes-of",
            done = done.as_str(),
            total = total.as_str()
        ),
    }
}

pub fn server_state_line(status: &ServerStatus) -> String {
    if status.enabled {
        ryn_text::text!("settings-state-running", summary = status.summary())
    } else {
        ryn_text::text!("settings-state-off").to_owned()
    }
}

/// The id of the row of a new library that shows from its save until the list of
/// libraries loads again ([`SettingsState::show_saved_name`]). No library has it: the row
/// acts on nothing.
pub fn pending_library_id() -> LibraryId {
    LibraryId(String::new())
}

/// True if the row of `library` in Settings › Libraries has "Open": each library that the
/// library window does not show (`open_now` false), but not the row of a new library before
/// the list loads again ([`pending_library_id`]). "Open" makes the library window show the
/// library and come to the front; Settings stays open (`SettingsLibraries.dc.html`).
pub fn library_opens(library: &LibraryId, open_now: bool) -> bool {
    !open_now && *library != pending_library_id()
}

/// What a screen reader hears of [`server_state_line`]: the state and the status in
/// sentences, with the noun of each request ("Running. No devices connected. 1 device asks
/// to connect."). The drawn "1 asks to connect" names nobody that asks.
pub fn server_state_spoken(status: &ServerStatus) -> String {
    if status.enabled {
        ryn_text::text!(
            "settings-state-running-spoken",
            summary = status.summary_spoken()
        )
    } else {
        ryn_text::text!("settings-state-off").to_owned()
    }
}

/// The note under the switch while Readwyn server is on. The server keeps running after
/// the app quits only if it runs in a process of its own (`ServerStatus::background`).
pub fn server_note(status: &ServerStatus) -> &'static str {
    if status.background {
        ryn_text::text!("settings-state-other-devices-can-open-libraries")
    } else {
        ryn_text::text!("settings-state-other-devices-can-open-libraries-mac-while-app-open-turn")
    }
}

/// The line under the note while Readwyn server is on and listens on this Mac only: no
/// other device can reach the server, and the line says which choice of "Network"
/// shares the libraries (`SettingsReaderAppsThisMac.dc.html`).
pub fn listen_note(status: &ServerStatus) -> Option<&'static str> {
    (status.enabled && !status.listen.is_open())
        .then(|| ryn_text::text!("settings-state-listens-itself-only"))
}

/// The address of this Mac under the switch, for "This Mac: Sid’s iMac ·
/// 192.168.1.20:7313". `None` while the server listens on this Mac only.
pub fn this_mac_address(status: &ServerStatus) -> Option<String> {
    status.addresses.first().cloned()
}

pub fn device_seen_line(mac: &PairedMac, now: Timestamp) -> String {
    if mac.connected {
        return ryn_text::text!("settings-state-connected").to_owned();
    }
    seen_line(mac.last_connected, now)
}

pub fn reader_app_seen_line(app: &ryn_api::ReaderApp, now: Timestamp) -> String {
    seen_line(app.last_connected, now)
}

fn seen_line(last: Option<Timestamp>, now: Timestamp) -> String {
    let Some(at) = last else {
        return ryn_text::text!("settings-state-never-connected").to_owned();
    };
    const DAY: i64 = 86_400_000;
    let days = now.0.div_euclid(DAY) - at.0.div_euclid(DAY);
    let when = match days {
        ..=0 => ryn_text::text!("settings-state-today").to_owned(),
        1 => ryn_text::text!("settings-state-yesterday").to_owned(),
        2..=6 => ryn_text::text!("settings-state-days-ago", days = days),
        7..=13 => ryn_text::text!("settings-state-1-week-ago").to_owned(),
        14..=55 => ryn_text::text!("settings-state-weeks-ago", weeks = days / 7),
        _ => lower_date(at, now),
    };
    ryn_text::text!("settings-state-last-connected", when = when)
}

pub fn requested_when(at: Timestamp, now: Timestamp) -> String {
    if now.0.saturating_sub(at.0) < 60_000 {
        ryn_text::text!("settings-state-just-now").to_owned()
    } else {
        crate::state::ago(at, now)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetCode {
    pub code: String,
    /// The message while too many wrong codes closed the code (`PairCodeLocked.dc.html`):
    /// the code shows struck through, with "New code".
    pub closed: Option<&'static str>,
    pub foot: &'static str,
}

/// The pairing sheet of `code` (`PairCode.dc.html`), or of the closed code after too
/// many wrong codes (`ConnectedMacs::codes_closed`, `PairCodeLocked.dc.html`).
pub fn sheet_code(code: &ryn_api::PairingCode, macs: &ryn_api::ConnectedMacs) -> SheetCode {
    let closed = macs.code_message();
    SheetCode {
        code: code.grouped(),
        closed,
        foot: if closed.is_some() {
            ryn_text::text!("settings-state-no-code-is-open")
        } else {
            ryn_text::text!("settings-state-waiting-other-device")
        },
    }
}

pub fn this_mac_libraries_line(count: usize) -> String {
    match count {
        0 => ryn_text::text!("settings-state-no-libraries-yet").to_owned(),
        n => ryn_text::text!(
            "settings-state-library-count",
            count = n,
            shown = crate::format::grouped(n as u64)
        ),
    }
}

/// The action that asks the other device for the next level, and whether it is a link
/// (`.btn-link`): "Ask Sid’s iMac for Admin access…" is a link, "Ask for Read access…" a
/// button. `None` for Admin.
pub fn ask_action(level: Level, name: &str) -> Option<(String, bool)> {
    match level {
        Level::Guest => level.ask_for_next().map(|text| (text, false)),
        Level::Reading => level.ask_name_for_next(name).map(|text| (text, true)),
        Level::Admin => None,
    }
}

pub fn size_share(settings: &ReaderSettings) -> f32 {
    let (min, max) = (ReaderSettings::MIN_FONT_SIZE, ReaderSettings::MAX_FONT_SIZE);
    ((settings.size() - min) / (max - min)).clamp(0.0, 1.0)
}

pub fn size_at(share: f32) -> f32 {
    let (min, max) = (ReaderSettings::MIN_FONT_SIZE, ReaderSettings::MAX_FONT_SIZE);
    (min + share.clamp(0.0, 1.0) * (max - min)).round()
}

pub fn stop_at(share: f32, stops: usize) -> usize {
    let last = stops.saturating_sub(1);
    ((share.clamp(0.0, 1.0) * last as f32).round() as usize).min(last)
}

/// The share of a slider of `steps` steps after `delta` steps from `share`, as an arrow
/// key moves it: from the nearest step, and never past an end. A slider without steps
/// stays.
pub fn stepped_share(share: f32, steps: usize, delta: i32) -> f32 {
    if steps == 0 {
        return share;
    }
    let steps = steps as f32;
    ((share.clamp(0.0, 1.0) * steps).round() + delta as f32).clamp(0.0, steps) / steps
}

pub fn stop_share(index: usize, stops: usize) -> f32 {
    match stops {
        0 | 1 => 0.0,
        n => index.min(n - 1) as f32 / (n - 1) as f32,
    }
}

/// The version line of About Readwyn. The build is `<year>.<month>`, or
/// `<year>.<month>.<day><hour><minute>` (`tools/make-app`): the line shows the year and the
/// month.
pub fn version_line(version: &str, build: Option<&str>) -> String {
    match build {
        Some(build) if !build.is_empty() && build != version => {
            let month = build.splitn(3, '.').take(2).collect::<Vec<_>>().join(".");
            ryn_text::text!("about-version-with-build", version = version, month = month)
        }
        _ => ryn_text::text!("about-version", version = version),
    }
}

pub fn service_scope(id: &str) -> Option<&'static str> {
    match id {
        "goodreads" => Some(ryn_text::text!(
            "settings-state-shelves-ratings-reviews-progress-dates"
        )),
        _ => None,
    }
}

/// The second line of the label of Libraries: the device of the libraries.
pub fn libraries_place(connection: &Connection) -> String {
    if connection.shows_another_mac() {
        ryn_text::text!("settings-state-on-device", name = connection.name.as_str())
    } else {
        ryn_text::text!("settings-state-on-this-mac-2").to_owned()
    }
}

/// The state of a reading service in its row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceStep {
    /// The service is connected. The line says what it syncs, if the app knows it.
    Connected(String),
    /// The browser asks the user to allow access, and the row waits for Finish connecting.
    Connecting,
    NotConnected,
    /// The service needs a developer key and has none: the row offers Add key…
    /// (`SettingsLibrariesServiceKey.dc.html`).
    NeedsKey,
}

/// The state of `service`. `connecting` is the service that waits for the browser.
pub fn service_step(service: &ServiceInfo, connecting: Option<&str>) -> ServiceStep {
    if service.connected {
        ServiceStep::Connected(
            service_scope(&service.id)
                .map(|scope| ryn_text::text!("settings-state-connected-scope", scope = scope))
                .unwrap_or_else(|| ryn_text::text!("settings-state-connected").to_owned()),
        )
    } else if service.developer_key.is_missing() {
        ServiceStep::NeedsKey
    } else if connecting == Some(service.id.as_str()) {
        ServiceStep::Connecting
    } else {
        ServiceStep::NotConnected
    }
}

pub use ryn_api::library_name_free;

/// An alert that asks before a change that cannot be undone (`.alert`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Confirm {
    RemoveDevice {
        id: String,
        name: String,
    },
    RemoveReaderApp {
        id: String,
        name: String,
    },
    ForgetEreader {
        key: String,
        name: String,
    },
    RemoveDictionary {
        name: String,
        size: Option<u64>,
    },
    /// "Remove…" of a download of voices: `name` is "the Natural voices" or the name of
    /// one voice.
    RemoveVoices {
        pack: String,
        name: String,
        size: u64,
    },
    DisconnectService {
        id: String,
        name: String,
    },
    Disconnect {
        name: String,
    },
    /// Forget the pinned key of a paired device whose address showed another key
    /// (`PairForgetServer.dc.html`).
    ForgetServer {
        id: String,
        name: String,
    },
    RemoveOffline,
    /// "Remove…" of the materials of the 3D library, with their size.
    RemoveMaterials {
        size: u64,
    },
    /// "Delete…" of a library in Settings › Libraries (`SettingsLibrariesDelete.dc.html`),
    /// with its books and its size.
    DeleteLibrary {
        id: LibraryId,
        name: String,
        books: u32,
        size: u64,
    },
    /// "Remove" of the Readwyn font of a script that the language of the app needs, on a
    /// computer without another font for it (`SettingsLanguageRemove.dc.html`).
    RemoveScriptFont {
        script: ryn_api::Script,
        title: String,
        message: String,
    },
    /// "Reset…" of a file of this computer that does not parse: the settings or the key of
    /// the server (`SettingsMacsResetSettings.dc.html`, `SettingsMacsResetKey.dc.html`), or
    /// the access to the folders (`SettingsLibrariesCommandLineReset.dc.html`).
    ResetFile {
        file: ryn_api::DamagedFile,
    },
}

/// The title, the text, and the action of the alert of "Disconnect…" of the reading service
/// `name`. Settings › Reading services and the Sync screen ask with this one alert
/// (`SyncDisconnectService.dc.html`, `SyncState::ask_disconnect`).
pub fn disconnect_service_alert(name: &str) -> (String, String, &'static str) {
    (
        ryn_text::text!("settings-state-disconnect-service-title", name = name),
        ryn_text::text!("settings-state-disconnect-service", name = name),
        ryn_text::text!("settings-state-disconnect"),
    )
}

/// The title, the text, and the action of the alert of `confirm`.
pub fn confirm_text(
    confirm: &Confirm,
    connection: &Connection,
    offline: &OfflineBooks,
) -> (String, String, &'static str) {
    match confirm {
        Confirm::RemoveDevice { name, .. } => (
            ryn_text::text!("settings-state-remove-quoted-title", name = name.as_str()),
            ryn_text::text!("settings-state-cant-open-these-libraries-until").to_owned(),
            ryn_text::text!("settings-state-remove-device"),
        ),
        Confirm::RemoveReaderApp { name, .. } => (
            ryn_text::text!("settings-state-remove-quoted-title", name = name.as_str()),
            ryn_text::text!("settings-state-cant-open-catalogue-any-more").to_owned(),
            ryn_text::text!("settings-state-remove-reader-app"),
        ),
        Confirm::ForgetEreader { name, .. } => (
            ryn_text::text!("settings-state-forget-quoted-title", name = name.as_str()),
            ryn_text::text!("settings-state-its-syncs-its-options-go").to_owned(),
            ryn_text::text!("settings-state-forget-e-reader"),
        ),
        Confirm::RemoveDictionary { name, size } => (
            ryn_text::text!("settings-state-remove-title", name = name.as_str()),
            match size {
                Some(size) => {
                    ryn_text::text!("settings-state-dictionary-leaves", size = size_label(*size))
                }
                None => ryn_text::text!("settings-state-leaves-mac-you-can-download").to_owned(),
            },
            ryn_text::text!("settings-state-remove"),
        ),
        Confirm::RemoveVoices { name, size, .. } => (
            ryn_text::text!("settings-state-remove-title", name = name.as_str()),
            ryn_text::text!("settings-state-voices-leave", size = size_label(*size)),
            ryn_text::text!("settings-state-remove"),
        ),
        Confirm::DisconnectService { name, .. } => disconnect_service_alert(name),
        Confirm::Disconnect { name } => (
            ryn_text::text!("settings-state-disconnect-title", name = name.as_str()),
            ryn_text::text!("settings-state-mac-shows-its-own-libraries").to_owned(),
            ryn_text::text!("settings-state-disconnect"),
        ),
        Confirm::ForgetServer { name, .. } => (
            ryn_text::text!("settings-state-forget-quoted-title", name = name.as_str()),
            ryn_text::text!("settings-state-forget-server", name = name.as_str()),
            ryn_text::text!("settings-state-forget"),
        ),
        Confirm::RemoveOffline => (
            ryn_text::text!("settings-state-remove-all-offline-books").to_owned(),
            ryn_text::text!(
                "settings-state-remove-offline",
                books = offline.line(),
                name = connection.name.as_str()
            ),
            ryn_text::text!("settings-state-remove-all"),
        ),
        Confirm::RemoveMaterials { size } => (
            ryn_text::text!("settings-state-remove-materials-3d-library").to_owned(),
            ryn_text::text!("settings-state-materials-leave", size = size_label(*size)),
            ryn_text::text!("settings-state-remove"),
        ),
        Confirm::DeleteLibrary {
            name, books, size, ..
        } => (
            ryn_text::text!("settings-state-delete-library-title", name = name.as_str()),
            if *books == 0 {
                ryn_text::text!("settings-state-delete-empty-library").to_owned()
            } else {
                ryn_text::text!(
                    "settings-state-delete-library-books",
                    count = u64::from(*books),
                    books = books_text(u64::from(*books)),
                    size = size_label(*size)
                )
            },
            ryn_text::text!("settings-state-delete-library"),
        ),
        Confirm::RemoveScriptFont { title, message, .. } => (
            title.clone(),
            message.clone(),
            ryn_text::text!("languages-remove"),
        ),
        Confirm::ResetFile { file } => {
            let (title, message) = match file {
                ryn_api::DamagedFile::ServerSettings => (
                    ryn_text::text!("settings-state-reset-server-settings-title"),
                    ryn_text::text!("settings-state-reset-server-settings"),
                ),
                ryn_api::DamagedFile::ServerKey => (
                    ryn_text::text!("settings-state-reset-server-key-title"),
                    ryn_text::text!("settings-state-reset-server-key"),
                ),
                ryn_api::DamagedFile::FolderAccess => (
                    ryn_text::text!("settings-state-reset-folder-access-title"),
                    ryn_text::text!("settings-state-reset-folder-access"),
                ),
            };
            (
                title.to_owned(),
                message.to_owned(),
                ryn_text::text!("settings-state-reset"),
            )
        }
    }
}

/// Why "Delete…" of a library is dimmed ([`SettingsState::delete_blocked`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteBlocked {
    /// The library is the only library of the server.
    OnlyLibrary,
    /// The library runs an import, a compaction, or a search for covers or details.
    RunsJob,
}

impl DeleteBlocked {
    /// The tooltip of the dimmed "Delete…".
    pub fn tooltip(self) -> &'static str {
        match self {
            DeleteBlocked::OnlyLibrary => ryn_text::text!("settings-state-delete-only-library"),
            DeleteBlocked::RunsJob => ryn_text::text!("settings-state-delete-wait-for-job"),
        }
    }
}

/// What the front end does after a new order of the libraries: it loads the libraries
/// again and tells the other windows, so the library switcher follows the order.
pub fn library_order_set() -> Reload {
    Reload::shared(SettingsList::Libraries, SharedChange::Libraries)
}

/// The spoken name of the grip of a library, which moves it in the list.
pub fn move_library_label(name: &str) -> String {
    ryn_text::text!("settings-state-move-library", name = name)
}

/// The name that the Settings window edits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Editing {
    Library(LibraryId),
    NewLibrary,
    Ereader(String),
}

pub fn running_compaction<'a>(jobs: &'a [Job], library: &LibraryId) -> Option<&'a Job> {
    jobs.iter().find(|j| {
        &j.library == library && j.kind == JobKind::Compact && j.state == JobState::Running
    })
}

/// An item of the menu of the 3D library tier of a library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TierItem {
    /// `None` is Automatic.
    pub tier: Option<Tier>,
    pub label: String,
    /// True if the item has the check: it is the tier that shows ([`tier_items`]).
    pub chosen: bool,
}

/// The items of [`crate::library3d::state::tier_menu`], with the check on the tier that
/// shows: the stored choice, or Automatic if there is no choice or the library grew past
/// it (the menu then does not list it).
pub fn tier_items(stored: &Library3dState, books: usize) -> Vec<TierItem> {
    let automatic = ryn_library3d::tier::automatic_of(books, stored);
    let shown = ryn_library3d::tier::chosen_larger(stored, automatic);
    crate::library3d::state::tier_menu(stored, books)
        .into_iter()
        .map(|(tier, label)| TierItem {
            chosen: tier == shown,
            tier,
            label,
        })
        .collect()
}

/// What a press of Save or Return does with the name in edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameSave {
    /// Nothing changes: the name cannot be saved, or nothing is in edit.
    Nothing,
    /// The edit closed, and nothing is saved: the name has only spaces.
    Closed,
    Save(NameRequest),
}

/// The request that saves a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameRequest {
    pub editing: Editing,
    pub name: String,
}

/// What a saved name changed. The front end loads that list again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameSaved {
    Library,
    Ereader,
}

impl NameSaved {
    pub fn reload(self) -> Reload {
        match self {
            NameSaved::Library => Reload::shared(SettingsList::Libraries, SharedChange::Libraries),
            NameSaved::Ereader => Reload::shared(SettingsList::Ereaders, SharedChange::Ereaders),
        }
    }
}

/// A list of the Settings window that loads again after a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsList {
    Libraries,
    Ereaders,
    /// The reading services.
    Services,
    /// Other devices.
    Devices,
    ReaderApps,
    Dictionaries,
    /// The voices of Speak.
    Speak,
    /// The materials of the 3D library.
    Materials,
    /// The language setting and the fonts of the scripts.
    Languages,
}

/// A change that the other windows of the app load again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharedChange {
    Libraries,
    Ereaders,
    /// A reading service connected or disconnected, or its developer key changed: the Sync
    /// screen loads the services again.
    Services,
    /// The settings of Readwyn server, its paired devices, or its requests.
    Server,
}

/// What the front end does after a saved name or a confirmed call: it loads `list`
/// again, then tells the other windows about `publish`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reload {
    pub list: SettingsList,
    pub publish: Option<SharedChange>,
}

impl Reload {
    fn only(list: SettingsList) -> Reload {
        Reload {
            list,
            publish: None,
        }
    }

    fn shared(list: SettingsList, change: SharedChange) -> Reload {
        Reload {
            list,
            publish: Some(change),
        }
    }
}

/// What a confirmed alert does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfirmRun {
    /// The window goes back to the libraries of this Mac.
    Disconnect,
    /// The window forgets the pinned key of this device.
    ForgetServer(String),
    Call(ConfirmCall),
}

/// The backend call of a confirmed alert.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfirmCall {
    RemoveDevice(String),
    RemoveReaderApp(String),
    ForgetEreader(String),
    RemoveDictionary(String),
    RemoveVoicePack(String),
    DisconnectService(String),
    RemoveOffline,
    RemoveMaterials,
    RemoveScriptFont(ryn_api::Script),
    DeleteLibrary(LibraryId),
    ResetDamagedFile(ryn_api::DamagedFile),
}

/// What a confirmed call changed. The front end loads the list of that change again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirmed {
    DeviceRemoved,
    ReaderAppRemoved,
    EreaderForgotten,
    DictionaryRemoved,
    VoicesRemoved,
    ServiceDisconnected,
    OfflineRemoved,
    MaterialsRemoved,
    ScriptFontRemoved,
    LibraryDeleted,
    /// The file went aside, and the app started that part again.
    FileReset(ryn_api::DamagedFile),
}

impl Confirmed {
    pub fn reload(self) -> Reload {
        match self {
            Confirmed::DeviceRemoved => Reload::shared(SettingsList::Devices, SharedChange::Server),
            Confirmed::ReaderAppRemoved => Reload::only(SettingsList::ReaderApps),
            Confirmed::EreaderForgotten => {
                Reload::shared(SettingsList::Ereaders, SharedChange::Ereaders)
            }
            Confirmed::DictionaryRemoved => Reload::only(SettingsList::Dictionaries),
            Confirmed::VoicesRemoved => Reload::only(SettingsList::Speak),
            Confirmed::ServiceDisconnected => {
                Reload::shared(SettingsList::Services, SharedChange::Services)
            }
            Confirmed::OfflineRemoved => {
                Reload::shared(SettingsList::Devices, SharedChange::Libraries)
            }
            Confirmed::MaterialsRemoved => Reload::only(SettingsList::Materials),
            Confirmed::ScriptFontRemoved => Reload::only(SettingsList::Languages),
            Confirmed::LibraryDeleted => {
                Reload::shared(SettingsList::Libraries, SharedChange::Libraries)
            }
            Confirmed::FileReset(
                ryn_api::DamagedFile::ServerSettings | ryn_api::DamagedFile::ServerKey,
            ) => Reload::shared(SettingsList::Devices, SharedChange::Server),
            Confirmed::FileReset(ryn_api::DamagedFile::FolderAccess) => {
                Reload::only(SettingsList::Libraries)
            }
        }
    }
}

/// What the front end does after a new connection state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionApplied {
    /// The address of the other device. An empty address field takes it.
    pub address: Option<String>,
    /// True if the connection now shows another device: the tab loads again.
    pub other: bool,
}

/// A load of the list of Settings › E-readers. `seq` numbers the load: the reply of an
/// earlier load is stale ([`SettingsState::ereaders_request`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EreadersRequest {
    pub seq: u64,
}

/// What the front end does after [`SettingsState::apply_devices`], in this order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevicesApplied {
    /// The port that the port field now shows, if it changed.
    pub port: Option<u16>,
    /// The connection state of the reply. The front end shows it last.
    pub connection: Connection,
}

/// The load that a tick of the poll of the Settings window starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TickLoad {
    Nothing,
    Dictionaries,
    /// The materials of the 3D library, while their download goes on.
    Materials,
    /// The version of the list of libraries: another device can change the list
    /// ([`SettingsState::libraries_changed`]).
    LibrariesVersion,
    /// The voices of Speak, while a download of voices goes on.
    Speak,
    Jobs,
    Devices,
    /// The fonts of the scripts, while one downloads.
    Language,
}

/// A load that runs ([`SettingsState::begin_load`]).
#[derive(Debug, Clone, Default)]
pub(crate) struct RunningLoad {
    /// The work began to read: a change after this is perhaps not in its reply.
    reads: Arc<AtomicBool>,
    stale: bool,
}

/// The state of the Settings window that every front end shares.
#[derive(Debug, Clone)]
pub struct SettingsState {
    pub connection: Connection,
    pub server: Option<ServerStatus>,
    /// A change of the switch "Readwyn server" that the status of the server does not
    /// show yet.
    pub server_switch: Option<super::devices::ServerSwitch>,
    pub macs: ConnectedMacs,
    pub reader: ReaderSettings,
    /// `reader` holds the stored settings. While it is false (the first read runs, or it
    /// failed), `reader` holds the defaults, and the front end saves no change of them: a
    /// save writes the whole group, so it would put the defaults over the settings of the
    /// user. A change then reads the settings again.
    pub reader_read: bool,
    pub library3d: Library3dSettings,
    /// As `reader_read`, for `library3d`.
    pub library3d_read: bool,
    /// The materials of the 3D library on this computer (Settings › 3D library).
    pub materials: Option<ryn_api::Library3dMaterials>,
    /// Settings › Language: the language of the app and the fonts of the scripts.
    pub languages: crate::languages::LanguagesState,
    pub dictionaries: Vec<DictionaryInfo>,
    /// "Trying again…" of a row of the dictionaries.
    pub retry: super::retry::Retry,
    /// Settings › Reading › Listen.
    pub speak: ryn_api::SpeakSettings,
    /// The voice whose sample plays.
    pub speak_sample: VoiceSample,
    pub libraries: Vec<LibraryInfo>,
    /// The message for each entry of the list of the libraries that does not read
    /// (`SettingsLibrariesUnread.dc.html`).
    pub unread_libraries: Vec<String>,
    /// The version of the list that `libraries` holds.
    pub(crate) libraries_version: Option<u64>,
    pub stats: HashMap<LibraryId, LibraryStats>,
    /// The message of each library whose figures do not read: its row shows it in place of
    /// the figures (`SettingsLibrariesUnread.dc.html`).
    pub stats_unread: HashMap<LibraryId, String>,
    pub jobs: Vec<Job>,
    pub services: Vec<ServiceInfo>,
    /// Settings › Libraries › Command line, on a Mac.
    pub command_line: crate::settings::command_line::CommandLineGroup,
    pub connecting: Option<String>,
    /// The sheet of the developer key of a reading service (`SettingsServiceKey.dc.html`).
    pub service_key: crate::settings::service_key::ServiceKeyState,
    pub ereaders: Vec<KnownDevice>,
    /// The e-readers that are connected now, also one that has not synced yet.
    pub connected_ereaders: Vec<DeviceInfo>,
    /// The backups of the e-readers under "Backups" of Settings › E-readers.
    pub backups: super::backups::BackupsState,
    /// The devices of the last check for devices of the library window, if one came after
    /// the last load of the list was asked ([`SettingsState::apply_detected_devices`]).
    pub detected: Option<Vec<DeviceInfo>>,
    /// The loads of the list ([`EreadersRequest::seq`]).
    pub(crate) ereaders_asked: Asks,
    pub device_options: DeviceOptions,
    pub on_connect: OnDeviceConnect,
    pub offline: OfflineBooks,
    pub this_mac_libraries: Option<usize>,
    pub pending: PendingChanges,
    pub confirm: Option<Confirm>,
    pub editing: Option<Editing>,
    pub pairing: Option<PairingCode>,
    pub pairing_level: Level,
    /// The paired devices when the sheet opened, and the device that paired since.
    pub paired_before: Vec<String>,
    pub newly_paired: Option<String>,
    pub request_levels: Vec<(String, Level)>,
    /// The request that the owner answered last ([`super::devices::Answered`]).
    pub answered: Option<super::devices::Answered>,
    pub message: Option<String>,
    pub choosing_another: bool,
    /// The port that the port field shows, so a reload does not overwrite a typed port.
    pub port_shown: Option<u16>,
    /// The loads that run now ([`SettingsState::begin_load`]).
    pub(crate) loads: HashMap<&'static str, RunningLoad>,
    pub ticks: u64,
}

impl Default for SettingsState {
    fn default() -> SettingsState {
        SettingsState {
            connection: Connection::this_mac(ryn_text::text!("settings-state-this-mac")),
            server: None,
            server_switch: None,
            macs: ConnectedMacs::default(),
            reader: ReaderSettings::default(),
            reader_read: false,
            library3d: Library3dSettings::default(),
            library3d_read: false,
            materials: None,
            languages: crate::languages::LanguagesState::default(),
            dictionaries: Vec::new(),
            retry: Default::default(),
            speak: ryn_api::SpeakSettings::default(),
            speak_sample: VoiceSample::default(),
            libraries: Vec::new(),
            unread_libraries: Vec::new(),
            libraries_version: None,
            stats: HashMap::new(),
            stats_unread: HashMap::new(),
            jobs: Vec::new(),
            services: Vec::new(),
            command_line: Default::default(),
            connecting: None,
            service_key: Default::default(),
            ereaders: Vec::new(),
            connected_ereaders: Vec::new(),
            backups: Default::default(),
            detected: None,
            ereaders_asked: Asks::default(),
            device_options: DeviceOptions::default(),
            on_connect: OnDeviceConnect::default(),
            offline: OfflineBooks::default(),
            this_mac_libraries: None,
            pending: PendingChanges::default(),
            confirm: None,
            editing: None,
            pairing: None,
            pairing_level: Level::Reading,
            paired_before: Vec::new(),
            newly_paired: None,
            request_levels: Vec::new(),
            answered: None,
            message: None,
            choosing_another: false,
            port_shown: None,
            loads: HashMap::new(),
            ticks: 0,
        }
    }
}

impl SettingsState {
    /// Starts the load `name`, and gives the mark that its work sets before it reads. `None`
    /// while the load runs: a load that a change asked (`after_change`) runs after it if it
    /// reads already, and a load of a poll waits for the next poll. Else a load that takes
    /// longer than the time between two polls would never show its reply.
    pub fn begin_load(
        &mut self,
        name: &'static str,
        after_change: bool,
    ) -> Option<Arc<AtomicBool>> {
        match self.loads.entry(name) {
            Entry::Vacant(load) => Some(load.insert(RunningLoad::default()).reads.clone()),
            Entry::Occupied(mut load) => {
                let load = load.get_mut();
                load.stale |= after_change && load.reads.load(Ordering::SeqCst);
                None
            }
        }
    }

    /// True while the load `name` runs.
    pub fn load_runs(&self, name: &'static str) -> bool {
        self.loads.contains_key(name)
    }

    /// Ends the load `name`. True if its reply is stale: the front end leaves the reply out
    /// and starts the load again.
    pub fn end_load(&mut self, name: &'static str) -> bool {
        self.loads.remove(name).is_some_and(|load| load.stale)
    }

    /// The tab that the window shows for a wanted `tab`: a tab that the level hides gives
    /// way to Other devices.
    pub fn shown_tab(&self, tab: Tab) -> Tab {
        if tabs(&self.connection).contains(&tab) {
            tab
        } else {
            Tab::Devices
        }
    }

    /// Shows the tab for a wanted `tab` while the window shows `shown`. It returns the new
    /// tab if the tab changes: the edit and the message then close, and the front end
    /// loads [`Tab::loads`]. It returns `None` if the tab stays.
    pub fn show_tab(&mut self, shown: Tab, tab: Tab) -> Option<Tab> {
        let tab = self.shown_tab(tab);
        if tab == shown {
            return None;
        }
        self.editing = None;
        self.message = None;
        Some(tab)
    }

    /// True if the name in the field can be saved. A library name needs a character other
    /// than a space and must differ from the name of each other library, without regard
    /// to case ([`library_name_free`]).
    pub fn name_free(&self, name: &str) -> bool {
        match &self.editing {
            Some(Editing::Library(id)) => library_name_free(name, &self.libraries, Some(id)),
            Some(Editing::NewLibrary) => library_name_free(name, &self.libraries, None),
            _ => true,
        }
    }

    /// Starts to save the name in edit. A library name that cannot be saved keeps the edit
    /// open.
    pub fn begin_save_name(&mut self, name: &str) -> NameSave {
        if !self.name_free(name) {
            return NameSave::Nothing;
        }
        let Some(editing) = self.editing.take() else {
            return NameSave::Nothing;
        };
        let name = name.trim().to_owned();
        if name.is_empty() {
            return NameSave::Closed;
        }
        NameSave::Save(NameRequest { editing, name })
    }

    /// Shows the name of `request` in its row at once, before the list loads again: the
    /// Rename button that takes the focus says the new name, and not the old name first.
    /// A new library shows a row of its own at once, with the id [`pending_library_id`],
    /// until the list loads again: otherwise the focus goes to "Create library…" first and
    /// to the row of the new library only after the load, and Orca says "Create library…"
    /// before the result.
    pub fn show_saved_name(&mut self, request: &NameRequest) {
        match &request.editing {
            Editing::Library(id) => {
                if let Some(library) = self.libraries.iter_mut().find(|l| &l.id == id) {
                    library.name = request.name.clone();
                }
            }
            Editing::Ereader(key) => {
                if let Some(device) = self.ereaders.iter_mut().find(|d| &d.key == key) {
                    device.name = request.name.clone();
                    device.custom_name = Some(request.name.clone());
                }
            }
            Editing::NewLibrary => {
                if !self.libraries.iter().any(|l| l.name == request.name) {
                    self.libraries.push(LibraryInfo {
                        id: pending_library_id(),
                        name: request.name.clone(),
                        data_folder: std::path::PathBuf::new(),
                    });
                }
            }
        }
    }

    /// Takes the confirmed alert, and says what it does. `None` if no alert shows.
    pub fn begin_confirmed(&mut self) -> Option<ConfirmRun> {
        Some(match self.confirm.take()? {
            Confirm::RemoveDevice { id, .. } => ConfirmRun::Call(ConfirmCall::RemoveDevice(id)),
            Confirm::RemoveReaderApp { id, .. } => {
                ConfirmRun::Call(ConfirmCall::RemoveReaderApp(id))
            }
            Confirm::ForgetEreader { key, .. } => ConfirmRun::Call(ConfirmCall::ForgetEreader(key)),
            Confirm::RemoveDictionary { name, .. } => {
                ConfirmRun::Call(ConfirmCall::RemoveDictionary(name))
            }
            Confirm::RemoveVoices { pack, .. } => {
                ConfirmRun::Call(ConfirmCall::RemoveVoicePack(pack))
            }
            Confirm::DisconnectService { id, .. } => {
                ConfirmRun::Call(ConfirmCall::DisconnectService(id))
            }
            Confirm::Disconnect { .. } => ConfirmRun::Disconnect,
            Confirm::ForgetServer { id, .. } => ConfirmRun::ForgetServer(id),
            Confirm::RemoveOffline => ConfirmRun::Call(ConfirmCall::RemoveOffline),
            Confirm::RemoveMaterials { .. } => ConfirmRun::Call(ConfirmCall::RemoveMaterials),
            Confirm::RemoveScriptFont { script, .. } => {
                ConfirmRun::Call(ConfirmCall::RemoveScriptFont(script))
            }
            Confirm::DeleteLibrary { id, .. } => ConfirmRun::Call(ConfirmCall::DeleteLibrary(id)),
            Confirm::ResetFile { file } => ConfirmRun::Call(ConfirmCall::ResetDamagedFile(file)),
        })
    }

    /// Shows a new connection state. `None` if the window shows this state already.
    pub fn apply_connection(&mut self, connection: Connection) -> Option<ConnectionApplied> {
        if connection == self.connection {
            return None;
        }
        let other = connection.target != self.connection.target;
        let address = if let ryn_api::Target::AnotherMac { address } = &connection.target {
            Some(address.clone())
        } else {
            None
        };
        self.connection = connection;
        if self.connection.is_remote() {
            self.choosing_another = false;
        }
        Some(ConnectionApplied { address, other })
    }

    pub fn apply_materials(&mut self, materials: ryn_api::Library3dMaterials) {
        self.materials = Some(materials);
    }

    pub fn apply_library3d(&mut self, settings: Library3dSettings) {
        self.library3d = settings;
        self.library3d_read = true;
    }

    pub fn apply_reading(&mut self, settings: ReaderSettings) {
        self.reader = settings;
        self.reader_read = true;
    }

    pub fn apply_speak(&mut self, speak: ryn_api::SpeakSettings) {
        self.speak = speak;
    }

    pub fn apply_dictionaries(&mut self, dictionaries: Vec<DictionaryInfo>) {
        self.retry.follow(&dictionaries, Timestamp::now());
        self.dictionaries = dictionaries;
    }

    pub fn apply_libraries(&mut self, reply: LibrariesReply) {
        self.libraries = reply.libraries;
        self.unread_libraries = reply.unread;
        self.libraries_version = reply.version;
        self.stats = reply.stats;
        self.stats_unread = reply.stats_unread;
        self.jobs = reply.jobs;
        self.command_line.apply(reply.command_line);
        self.command_line
            .apply_folders_load(reply.command_line_folders);
    }

    /// True if the window must load the libraries again: the server has another version of
    /// the list than the window shows. Without this, a move of a library would send the old
    /// order over the order that another device set.
    pub fn libraries_changed(&self, version: Option<u64>) -> bool {
        version.is_some() && version != self.libraries_version
    }

    /// Shows the reading services of Settings › Reading services.
    pub fn apply_services(&mut self, services: Vec<ServiceInfo>) {
        self.services = services;
    }

    /// Why "Delete…" of `library` is dimmed, or `None` if the user can delete it. The
    /// server keeps at least one library, and a library that runs a job stays until the
    /// job ends.
    pub fn delete_blocked(&self, library: &LibraryId) -> Option<DeleteBlocked> {
        if self.libraries.len() <= 1 {
            Some(DeleteBlocked::OnlyLibrary)
        } else if self
            .jobs
            .iter()
            .any(|j| &j.library == library && j.state == JobState::Running)
        {
            Some(DeleteBlocked::RunsJob)
        } else {
            None
        }
    }

    /// The alert of "Delete…" of `library`, with its books and its size. `None` if the
    /// window does not list the library, or the user cannot delete it.
    pub fn delete_library_confirm(&self, library: &LibraryId) -> Option<Confirm> {
        if self.delete_blocked(library).is_some() {
            return None;
        }
        let info = self.libraries.iter().find(|l| &l.id == library)?;
        let stats = self.stats.get(library).cloned().unwrap_or_default();
        Some(Confirm::DeleteLibrary {
            id: info.id.clone(),
            name: info.name.clone(),
            books: stats.books,
            size: stats.size_bytes,
        })
    }

    /// Moves the library at `from` to `to` at once, and gives the new order for
    /// [`super::actions::set_library_order`]. `None` if nothing moves.
    pub fn begin_move_library(&mut self, from: usize, to: usize) -> Option<Vec<LibraryId>> {
        if from == to || from >= self.libraries.len() || to >= self.libraries.len() {
            return None;
        }
        let moved = self.libraries.remove(from);
        self.libraries.insert(to, moved);
        Some(self.libraries.iter().map(|l| l.id.clone()).collect())
    }

    /// Shows the jobs. True if a compaction ended: it changed the figures of its library.
    pub fn apply_jobs(&mut self, jobs: Vec<Job>) -> bool {
        let ended = self.jobs.iter().any(|old| {
            old.state == JobState::Running
                && jobs
                    .iter()
                    .any(|new| new.id == old.id && new.state != JobState::Running)
        });
        self.jobs = jobs;
        ended
    }

    /// A new load of the list of Settings › E-readers. Every earlier load is stale. The
    /// backend marks "Connected" with its own check for devices, which is newer than every
    /// check of the library window that came before: those checks no longer count.
    pub fn ereaders_request(&mut self) -> EreadersRequest {
        self.detected = None;
        EreadersRequest {
            seq: self.ereaders_asked.ask(),
        }
    }

    /// Shows the e-readers that the load `asked` gave. The reply of an earlier load changes
    /// nothing. If a check for devices of the library window came after the load was
    /// asked, "Connected" follows the devices of that check: the load can give the devices
    /// before it. Else "Connected" is the backend's.
    pub fn apply_ereaders(&mut self, asked: &EreadersRequest, reply: EreadersReply) {
        if !self.ereaders_asked.is_latest(asked.seq) {
            return;
        }
        self.ereaders = reply.ereaders;
        self.connected_ereaders = reply.connected;
        if let Some(devices) = &self.detected {
            crate::sync::state::mark_connected(&mut self.ereaders, devices);
            self.connected_ereaders = devices.clone();
        }
        self.device_options = reply.options;
        self.on_connect = reply.on_connect;
        if let Some(message) = self.backups.apply_list(reply.backups) {
            self.message = Some(message);
        }
    }

    /// The line of "Your e-readers" without a device that synced. A connected device
    /// shows here only after its first sync or send, so the line names it and does not
    /// ask for a USB cable.
    pub fn no_ereader_line(&self) -> String {
        match self.connected_ereaders.first() {
            Some(device) => ryn_text::text!(
                "settings-ereaders-connected-not-synced",
                name = device.shown_name(None, None)
            ),
            None => ryn_text::text!("settings-ereaders-no-e-reader-has-synced").to_owned(),
        }
    }

    /// Takes the devices of a check for devices of the library window, which found another
    /// list of devices: "Connected" of each e-reader follows them at once, while the tab
    /// shows, and over the reply of a load that was asked before.
    pub fn apply_detected_devices(&mut self, devices: Vec<DeviceInfo>) {
        crate::sync::state::mark_connected(&mut self.ereaders, &devices);
        self.connected_ereaders = devices.clone();
        self.detected = Some(devices);
    }

    /// Shows what Other devices loaded. While the pairing sheet shows, this notes the
    /// device that paired since the sheet opened.
    pub fn apply_devices(&mut self, reply: DevicesReply) -> DevicesApplied {
        let port = reply
            .status
            .as_ref()
            .map(|status| status.port)
            .filter(|port| self.port_shown != Some(*port));
        if port.is_some() {
            self.port_shown = port;
        }
        self.server = reply.status;
        self.end_server_switch();
        if self.pairing.is_some() {
            self.newly_paired = reply
                .macs
                .macs
                .iter()
                .find(|m| !self.paired_before.contains(&m.id))
                .map(|m| m.name.clone());
        }
        self.macs = reply.macs;
        self.note_answered_rows();
        self.this_mac_libraries = reply.this_mac.flatten();
        self.offline = reply.offline.unwrap_or_default();
        self.pending = reply.pending.unwrap_or_default();
        DevicesApplied {
            port,
            connection: reply.connection,
        }
    }

    /// A compaction started: it replaces the job of the same id.
    pub fn apply_compact(&mut self, job: Job) {
        self.jobs.retain(|j| j.id != job.id);
        self.jobs.push(job);
    }

    /// The service now waits for the browser.
    pub fn apply_begin_connect(&mut self, service: String) {
        self.connecting = Some(service);
    }

    pub fn apply_finish_connect(&mut self) {
        self.connecting = None;
    }

    /// The settings with a new look speed. `None` if the speed does not change.
    pub fn look_speed_settings(&self, speed: f64) -> Option<Library3dSettings> {
        if (speed - self.library3d.look_speed).abs() < 1e-9 {
            return None;
        }
        let mut settings = self.library3d.clone();
        settings.look_speed = speed;
        Some(settings)
    }

    /// The settings with the tier of the 3D library of `library`: `None` is Automatic.
    pub fn tier_settings(&self, library: &LibraryId, tier: Option<Tier>) -> Library3dSettings {
        let mut settings = self.library3d.clone();
        let mut stored = settings.library(library);
        stored.chosen = tier.map(|t| t.id().to_owned());
        settings.set_library(library, stored);
        settings
    }

    /// Counts one tick of the poll, and says what the tab `tab` loads now: a download, a
    /// compaction, the requests and the devices of Readwyn server, and at each fourth tick
    /// the version of the libraries that the tab lists.
    pub fn tick(&mut self, tab: Tab) -> TickLoad {
        self.ticks += 1;
        if tab.reloads(TabLoad::Libraries)
            && self.ticks.is_multiple_of(4)
            && !self.connection.is_unreachable()
        {
            return TickLoad::LibrariesVersion;
        }
        match tab {
            Tab::Reading => {
                let busy = self.retry.goes_on()
                    || self.dictionaries.iter().any(|d| {
                        matches!(
                            d.state,
                            DictionaryState::Downloading { .. } | DictionaryState::Finishing { .. }
                        )
                    });
                let voices = self.speak.packs.iter().any(|p| {
                    matches!(
                        p.state,
                        DictionaryState::Downloading { .. } | DictionaryState::Finishing { .. }
                    )
                });
                if busy && (!voices || self.ticks.is_multiple_of(2)) {
                    TickLoad::Dictionaries
                } else if voices {
                    TickLoad::Speak
                } else {
                    TickLoad::Nothing
                }
            }
            Tab::Libraries => {
                if self.jobs.iter().any(|j| j.state == JobState::Running) {
                    TickLoad::Jobs
                } else {
                    TickLoad::Nothing
                }
            }
            Tab::Devices => {
                if self.ticks.is_multiple_of(4) || self.pairing.is_some() {
                    TickLoad::Devices
                } else {
                    TickLoad::Nothing
                }
            }
            Tab::Library3d
                if self.materials.as_ref().is_some_and(|m| {
                    matches!(
                        m.download,
                        DictionaryState::Downloading { .. } | DictionaryState::Finishing { .. }
                    )
                }) =>
            {
                TickLoad::Materials
            }
            Tab::Language if self.languages.any_download() => TickLoad::Language,
            Tab::Appearance
            | Tab::Accessibility
            | Tab::Ereaders
            | Tab::Services
            | Tab::Library3d
            | Tab::Language => TickLoad::Nothing,
        }
    }

    /// What one Escape closes: the innermost item first. `menu` is true while a menu of
    /// the window is open; `apps` holds the reader-app sheet.
    pub fn escape_target(&self, menu: bool, apps: &ReaderAppsState) -> SettingsEscape {
        if menu {
            SettingsEscape::Menu
        } else if self.confirm.is_some() {
            SettingsEscape::Confirm
        } else if self.backups.asking() {
            SettingsEscape::Restore
        } else if self.editing.is_some() {
            SettingsEscape::Editing
        } else if self.pairing.is_some() {
            SettingsEscape::Pairing
        } else if apps.sheet.is_some() {
            SettingsEscape::ReaderAppSheet
        } else if self.service_key.sheet.is_some() {
            SettingsEscape::ServiceKeySheet
        } else {
            SettingsEscape::Nothing
        }
    }
}

/// What Escape closes in the Settings window ([`SettingsState::escape_target`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsEscape {
    Menu,
    Confirm,
    /// The alert of the restore of a backup of an e-reader (`super::backups`).
    Restore,
    Editing,
    Pairing,
    ReaderAppSheet,
    /// The sheet of the developer key of a reading service.
    ServiceKeySheet,
    Nothing,
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "state_apply_tests.rs"]
mod apply_tests;

#[cfg(test)]
#[path = "state_reload_tests.rs"]
mod reload_tests;

#[cfg(test)]
#[path = "state_spoken_tests.rs"]
mod spoken_tests;

#[cfg(test)]
#[path = "state_open_library_tests.rs"]
mod open_library_tests;

#[cfg(test)]
#[path = "state_libraries_tests.rs"]
mod libraries_tests;

/// The line of the row "Materials" of Settings › 3D library (`Settings3d.dc.html`,
/// `Settings3dDownloading.dc.html`, `Settings3dNoMaterials.dc.html`).
#[derive(Debug, Clone, PartialEq)]
pub enum MaterialsLine {
    /// "84 MB on this Mac", with "Remove…".
    Kept(String),
    /// The share of the bar and "34 of 84 MB · about 1 min left", with "Stop".
    Progress(f32, String),
    /// "Not downloaded. The 3D library asks when you open it."
    None(String),
    /// The reason of a failed download, with "Remove…" if bytes are kept.
    Error(String),
}

/// The note under the row "Materials".
pub fn materials_note() -> &'static str {
    ryn_text::text!("settings-state-wood-plaster-furniture-3d-libraries")
}

pub fn materials_line(m: &ryn_api::Library3dMaterials) -> MaterialsLine {
    match &m.download {
        DictionaryState::Downloading {
            done,
            total,
            seconds_left,
        } => {
            let total = total.unwrap_or(*done).max(1);
            let mut line = bytes_of(*done, total);
            if let Some(left) = crate::state::time_left(*seconds_left) {
                line.push_str(&format!(" · {left}"));
            }
            MaterialsLine::Progress(share_of(*done, total), line)
        }
        DictionaryState::Finishing { done, total } => MaterialsLine::Progress(
            share_of(*done, *total),
            ryn_text::text!(
                "settings-state-getting-ready",
                percent = (share_of(*done, *total) * 100.0).floor() as u32
            ),
        ),
        DictionaryState::Failed { message } => MaterialsLine::Error(message.clone()),
        DictionaryState::NotDownloaded | DictionaryState::Ready if m.kept > 0 => {
            MaterialsLine::Kept(ryn_text::text!(
                "settings-state-size-here",
                size = size_label(m.kept)
            ))
        }
        DictionaryState::NotDownloaded | DictionaryState::Ready => MaterialsLine::None(
            ryn_text::text!("settings-state-not-downloaded-3d-library-asks").to_owned(),
        ),
    }
}

#[cfg(test)]
#[path = "state_materials_tests.rs"]
mod materials_tests;

#[cfg(test)]
#[path = "state_reset_tests.rs"]
mod reset_tests;
