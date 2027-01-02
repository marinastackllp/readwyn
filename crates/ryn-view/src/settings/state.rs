use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ryn_api::devices::{KnownDevice, OnDeviceConnect};
use ryn_api::server::size_label;
use ryn_api::{
    ApiError, ConnectedMacs, Connection, DeviceInfo, DeviceOptions, DictionaryInfo,
    DictionaryState, Job, JobKind, JobState, Level, Library3dSettings, Library3dState, LibraryId,
    LibraryInfo, LibraryStats, OfflineBooks, PairedMac, PairingCode, PendingChanges,
    ReaderSettings, ServerStatus, ServiceInfo, Timestamp,
};
use ryn_library3d::Tier;

use super::actions::{DevicesReply, EreaderOptionsReply, EreadersReply, LibrariesReply};
use super::notices::OpenTry;
use super::reader_apps::ReaderAppsState;
use crate::asks::Asks;
use crate::download_line::DownloadLine;
use crate::failure::not_done;
use crate::format::{books_text, days_between, spoken_line};
use crate::listen::sample::VoiceSample;
use crate::state::{day_month_year, short_date};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Tab {
    #[default]
    Appearance,
    Language,
    Reading,
    Accessibility,
    Libraries,
    Library3d,
    Ereaders,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabLoad {
    Reading,
    Libraries,
    Library3d,
    Ereaders,
    Services,
    Devices,
    Language,
}

pub fn tabs(connection: &Connection) -> Vec<Tab> {
    tabs_with(connection, crate::library3d::AVAILABLE)
}

/// The developer key and the account of a reading service live on the computer that holds the
/// libraries, and only Admin changes them.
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

pub fn tray_section(system: &str) -> String {
    ryn_text::text!("settings-state-tray-section", system = system)
}

pub fn tray_option(system: &str) -> String {
    ryn_text::text!("settings-state-tray-option", system = system)
}

pub fn tray_hidden(system: &str) -> String {
    ryn_text::text!("settings-state-tray-hidden", system = system)
}

pub fn accent_note(mac: bool) -> &'static str {
    if mac {
        ryn_text::text!("settings-state-colours-main-button-current-place-progress-app-icon-dock")
    } else {
        ryn_text::text!("settings-state-colours-main-button-current-place")
    }
}

pub fn look_speed_note(mac: bool) -> &'static str {
    if mac {
        ryn_text::text!("settings-state-how-far-view-turns-when-you-move-mouse-one-finger")
    } else {
        ryn_text::text!("settings-state-how-far-view-turns-when")
    }
}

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
    match days_between(at, now) {
        0 => ryn_text::text!("settings-state-today").to_owned(),
        1 => ryn_text::text!("settings-state-yesterday").to_owned(),
        _ => short_date(Some(at), now),
    }
}

pub fn compacting_line(percent: u8) -> String {
    ryn_text::text!("settings-state-compacting", percent = percent)
}

/// The name of the library is not in it: Orca 46 drops the row if the description is too like the
/// name of the button.
/// Orca says a changed description of the focused button again, so the row of a new, empty library
/// says no size: the size is not known before the list loads again.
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

/// The drawn name is a loose text that Orca reads apart from the row.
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

pub fn pending_library_id() -> LibraryId {
    LibraryId(String::new())
}

pub fn library_opens(library: &LibraryId, open_now: bool) -> bool {
    !open_now && *library != pending_library_id()
}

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

pub fn server_note(status: &ServerStatus) -> &'static str {
    if status.background {
        ryn_text::text!("settings-state-other-devices-can-open-libraries")
    } else {
        ryn_text::text!("settings-state-other-devices-can-open-libraries-mac-while-app-open-turn")
    }
}

pub fn listen_note(status: &ServerStatus) -> Option<&'static str> {
    (status.enabled && !status.listen.is_open())
        .then(|| ryn_text::text!("settings-state-listens-itself-only"))
}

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
    let days = days_between(at, now);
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
    pub closed: Option<&'static str>,
    pub foot: &'static str,
}

pub fn sheet_code(
    code: &ryn_api::PairingCode,
    macs: &ryn_api::ConnectedMacs,
    now: Timestamp,
) -> SheetCode {
    let expired = code.expires <= now;
    let closed = macs
        .code_message()
        .or_else(|| expired.then(|| ryn_text::text!("settings-state-code-expired")));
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

pub fn ask_action(level: Level, name: &str) -> Option<(String, bool)> {
    match level {
        Level::Guest => level.ask_for_next().map(|text| (text, false)),
        Level::Reading => level.ask_name_for_next(name).map(|text| (text, true)),
        Level::Admin => None,
    }
}

pub fn size_share(size: f32) -> f32 {
    let (min, max) = (ReaderSettings::MIN_FONT_SIZE, ReaderSettings::MAX_FONT_SIZE);
    ((size - min) / (max - min)).clamp(0.0, 1.0)
}

pub fn size_at(share: f32) -> f32 {
    let (min, max) = (ReaderSettings::MIN_FONT_SIZE, ReaderSettings::MAX_FONT_SIZE);
    (min + share.clamp(0.0, 1.0) * (max - min)).round()
}

pub fn stop_at(share: f32, stops: usize) -> usize {
    let last = stops.saturating_sub(1);
    ((share.clamp(0.0, 1.0) * last as f32).round() as usize).min(last)
}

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

pub fn libraries_place(connection: &Connection) -> String {
    if connection.shows_another_mac() {
        ryn_text::text!("settings-state-on-device", name = connection.name.as_str())
    } else {
        ryn_text::text!("settings-state-on-this-mac-2").to_owned()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceStep {
    Connected(String),
    Connecting,
    NotConnected,
    NeedsKey,
}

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

pub fn unreadable_service_line(service: &ServiceInfo) -> Option<&'static str> {
    if !service.unreadable {
        None
    } else if service.developer_key.is_missing() {
        Some(ryn_text::text!("settings-libraries-key-unreadable"))
    } else {
        Some(ryn_text::text!("settings-libraries-sign-in-unreadable"))
    }
}

pub use ryn_api::library_name_free;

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
    ForgetServer {
        id: String,
        name: String,
    },
    RemoveOffline,
    RemoveMaterials {
        size: u64,
    },
    DeleteLibrary {
        id: LibraryId,
        name: String,
        /// None: the library did not answer, so it can hold books.
        stats: Option<LibraryStats>,
    },
    RemoveScriptFont {
        script: ryn_api::Script,
        title: String,
        message: String,
    },
    ResetFile {
        file: ryn_api::DamagedFile,
    },
}

pub fn disconnect_service_alert(name: &str) -> (String, String, &'static str) {
    (
        ryn_text::text!("settings-state-disconnect-service-title", name = name),
        ryn_text::text!("settings-state-disconnect-service", name = name),
        ryn_text::text!("settings-state-disconnect"),
    )
}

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
        Confirm::DeleteLibrary { name, stats, .. } => (
            ryn_text::text!("settings-state-delete-library-title", name = name.as_str()),
            match stats {
                None => ryn_text::text!("settings-state-delete-unread-library").to_owned(),
                Some(stats) if stats.books == 0 => {
                    ryn_text::text!("settings-state-delete-empty-library").to_owned()
                }
                Some(stats) => ryn_text::text!(
                    "settings-state-delete-library-books",
                    count = u64::from(stats.books),
                    books = books_text(u64::from(stats.books)),
                    size = size_label(stats.size_bytes)
                ),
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
                ryn_api::DamagedFile::PairedDevices => (
                    ryn_text::text!("settings-state-reset-paired-devices-title"),
                    ryn_text::text!("settings-state-reset-paired-devices"),
                ),
                ryn_api::DamagedFile::ReaderApps => (
                    ryn_text::text!("settings-state-reset-reader-apps-title"),
                    ryn_text::text!("settings-state-reset-reader-apps"),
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteBlocked {
    OnlyLibrary,
    RunsJob,
}

impl DeleteBlocked {
    pub fn tooltip(self) -> &'static str {
        match self {
            DeleteBlocked::OnlyLibrary => ryn_text::text!("settings-state-delete-only-library"),
            DeleteBlocked::RunsJob => ryn_text::text!("settings-state-delete-wait-for-job"),
        }
    }
}

pub fn library_order_set() -> Reload {
    Reload::shared(SettingsList::Libraries, SharedChange::Libraries)
}

pub fn move_library_label(name: &str) -> String {
    ryn_text::text!("settings-state-move-library", name = name)
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TierItem {
    /// `None` is Automatic.
    pub tier: Option<Tier>,
    pub label: String,
    pub chosen: bool,
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameSave {
    Nothing,
    Closed,
    Save(NameRequest),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameRequest {
    pub editing: Editing,
    pub name: String,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsList {
    Libraries,
    Ereaders,
    Services,
    Devices,
    ReaderApps,
    Dictionaries,
    Speak,
    Materials,
    Languages,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharedChange {
    Libraries,
    Ereaders,
    Services,
    Server,
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfirmRun {
    Disconnect,
    ForgetServer(String),
    Call(ConfirmCall),
}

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
                ryn_api::DamagedFile::ServerSettings
                | ryn_api::DamagedFile::ServerKey
                | ryn_api::DamagedFile::PairedDevices,
            ) => Reload::shared(SettingsList::Devices, SharedChange::Server),
            Confirmed::FileReset(ryn_api::DamagedFile::ReaderApps) => {
                Reload::only(SettingsList::ReaderApps)
            }
            Confirmed::FileReset(ryn_api::DamagedFile::FolderAccess) => {
                Reload::only(SettingsList::Libraries)
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionApplied {
    pub address: Option<String>,
    pub other: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EreadersRequest {
    pub seq: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevicesApplied {
    pub port: Option<u16>,
    pub connection: Option<Connection>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TickLoad {
    Nothing,
    Dictionaries,
    Materials,
    LibrariesVersion,
    Speak,
    Jobs,
    Devices,
    Language,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct RunningLoad {
    reads: Arc<AtomicBool>,
    stale: bool,
}

impl RunningLoad {
    fn read_again(&mut self) {
        self.stale |= self.reads.load(Ordering::SeqCst);
    }
}

#[derive(Debug, Clone)]
pub struct SettingsState {
    pub connection: Connection,
    pub server: Option<ServerStatus>,
    pub server_switch: Option<super::devices::ServerSwitch>,
    pub macs: ConnectedMacs,
    pub reader: ReaderSettings,
    /// False until the stored settings are read: `reader` then holds the defaults, and the front
    /// end must not save it, because a save writes the whole group.
    pub reader_read: bool,
    pub library3d: Library3dSettings,
    pub library3d_read: bool,
    pub materials: Option<ryn_api::Library3dMaterials>,
    pub languages: crate::languages::LanguagesState,
    pub dictionaries: Vec<DictionaryInfo>,
    pub retry: super::retry::Retry,
    pub speak: ryn_api::SpeakSettings,
    pub speak_sample: VoiceSample,
    pub libraries: Vec<LibraryInfo>,
    pub unread_libraries: Vec<String>,
    pub(crate) libraries_version: Option<u64>,
    pub stats: HashMap<LibraryId, LibraryStats>,
    pub stats_unread: HashMap<LibraryId, String>,
    pub jobs: Vec<Job>,
    pub services: Vec<ServiceInfo>,
    pub command_line: crate::settings::command_line::CommandLineGroup,
    pub connecting: Option<String>,
    pub service_key: crate::settings::service_key::ServiceKeyState,
    pub ereaders: Vec<KnownDevice>,
    pub connected_ereaders: Vec<DeviceInfo>,
    pub backups: super::backups::BackupsState,
    pub detected: Option<Vec<DeviceInfo>>,
    pub(crate) ereaders_asked: Asks,
    pub device_options: DeviceOptions,
    pub device_options_read: bool,
    pub on_connect: OnDeviceConnect,
    pub offline: OfflineBooks,
    pub this_mac_libraries: Option<usize>,
    pub pending: PendingChanges,
    pub confirm: Option<Confirm>,
    pub editing: Option<Editing>,
    pub pairing: Option<PairingCode>,
    pub pairing_level: Level,
    pub pairing_since: Option<Timestamp>,
    pub newly_paired: Option<String>,
    pub request_levels: Vec<(String, Level)>,
    pub answered: Option<super::devices::Answered>,
    /// The line under the form: for a typed value or a hint. A refused change goes to `notices`.
    pub message: Option<String>,
    pub notices: super::notices::SettingsNotices,
    pub(super) load_errors: BTreeMap<&'static str, String>,
    pub choosing_another: bool,
    pub running_connects: u32,
    pub pairing_runs: bool,
    pub port_shown: Option<u16>,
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
            device_options_read: false,
            on_connect: OnDeviceConnect::default(),
            offline: OfflineBooks::default(),
            this_mac_libraries: None,
            pending: PendingChanges::default(),
            confirm: None,
            editing: None,
            pairing: None,
            pairing_level: Level::Reading,
            pairing_since: None,
            newly_paired: None,
            request_levels: Vec::new(),
            answered: None,
            message: None,
            notices: Default::default(),
            load_errors: BTreeMap::new(),
            choosing_another: false,
            running_connects: 0,
            pairing_runs: false,
            port_shown: None,
            loads: HashMap::new(),
            ticks: 0,
        }
    }
}

pub const CONNECTION_LOAD: &str = "connection";
pub const DEVICES_LOAD: &str = "devices";

impl SettingsState {
    /// The work sets the mark before it reads: a change after that can be missing in its reply.
    /// A poll does not make the load stale: a load slower than the polls would never show its
    /// reply.
    pub fn begin_load(
        &mut self,
        name: &'static str,
        after_change: bool,
    ) -> Option<Arc<AtomicBool>> {
        match self.loads.entry(name) {
            Entry::Vacant(load) => Some(load.insert(RunningLoad::default()).reads.clone()),
            Entry::Occupied(mut load) => {
                if after_change {
                    load.get_mut().read_again();
                }
                None
            }
        }
    }

    pub fn load_runs(&self, name: &'static str) -> bool {
        self.loads.contains_key(name)
    }

    pub fn end_load(&mut self, name: &'static str) -> bool {
        self.loads.remove(name).is_some_and(|load| load.stale)
    }

    /// The sentence goes on here, so no load can show only its reason.
    pub fn set_load_error(&mut self, name: &'static str, error: Option<ApiError>) {
        match error.map(not_done(|reason| {
            ryn_text::text!("settings-not-loaded", reason = reason)
        })) {
            Some(error) => self.load_errors.insert(name, error.message),
            None => self.load_errors.remove(name),
        };
    }

    pub fn clear_load_errors(&mut self) {
        self.load_errors.clear();
    }

    pub fn error(&self) -> Option<&str> {
        let of_a_load = || self.load_errors.values().next();
        self.message.as_ref().or_else(of_a_load).map(String::as_str)
    }

    pub fn shown_tab(&self, tab: Tab) -> Tab {
        if tabs(&self.connection).contains(&tab) {
            tab
        } else {
            Tab::Devices
        }
    }

    pub fn show_tab(&mut self, shown: Tab, tab: Tab) -> Option<Tab> {
        let tab = self.shown_tab(tab);
        if tab == shown {
            return None;
        }
        self.editing = None;
        self.message = None;
        self.load_errors.clear();
        Some(tab)
    }

    pub fn name_free(&self, name: &str) -> bool {
        match &self.editing {
            Some(Editing::Library(id)) => library_name_free(name, &self.libraries, Some(id)),
            Some(Editing::NewLibrary) => library_name_free(name, &self.libraries, None),
            _ => true,
        }
    }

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

    /// Without the row of the new library, the focus goes to "Create library…" until the list loads
    /// again, and Orca says that button before the result.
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
        // They can have read the connection of before. Settings tells each one to all windows.
        for name in [CONNECTION_LOAD, DEVICES_LOAD] {
            if let Some(load) = self.loads.get_mut(name) {
                load.read_again();
            }
        }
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
        if let Some(jobs) = reply.jobs {
            self.jobs = jobs;
        }
        self.command_line.apply(reply.command_line);
        self.command_line
            .apply_folders_load(reply.command_line_folders);
    }

    /// From an old list, a move of a library would overwrite the order that another device set.
    pub fn libraries_changed(&self, version: Option<u64>) -> bool {
        version.is_some() && version != self.libraries_version
    }

    pub fn apply_services(&mut self, services: Vec<ServiceInfo>) {
        crate::sync::state::end_finished_start(&mut self.connecting, &services);
        self.services = services;
    }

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

    pub fn delete_library_confirm(&self, library: &LibraryId) -> Option<Confirm> {
        if self.delete_blocked(library).is_some() {
            return None;
        }
        let info = self.libraries.iter().find(|l| &l.id == library)?;
        Some(Confirm::DeleteLibrary {
            id: info.id.clone(),
            name: info.name.clone(),
            stats: self.stats.get(library).cloned(),
        })
    }

    pub fn begin_move_library(&mut self, from: usize, to: usize) -> Option<Vec<LibraryId>> {
        if from == to || from >= self.libraries.len() || to >= self.libraries.len() {
            return None;
        }
        let moved = self.libraries.remove(from);
        self.libraries.insert(to, moved);
        Some(self.libraries.iter().map(|l| l.id.clone()).collect())
    }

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

    /// The load makes its own check for devices, which is newer than every earlier check of the
    /// library window.
    pub fn ereaders_request(&mut self) -> EreadersRequest {
        self.detected = None;
        EreadersRequest {
            seq: self.ereaders_asked.ask(),
        }
    }

    /// The load can give the devices from before a later check of the library window: the devices
    /// of that check win.
    pub fn apply_ereaders(&mut self, asked: &EreadersRequest, reply: EreadersReply) {
        if !self.ereaders_asked.is_latest(asked.seq) {
            return;
        }
        let mut failed = self.backups.apply_list(reply.backups);
        match reply.ereaders {
            Ok(ereaders) => self.ereaders = ereaders,
            Err(error) => failed = Some(error),
        }
        self.set_load_error("ereaders", failed);
        self.connected_ereaders = reply.connected;
        if let Some(devices) = &self.detected {
            crate::sync::state::mark_connected(&mut self.ereaders, devices);
            self.connected_ereaders = devices.clone();
        }
    }

    pub fn apply_ereader_options(&mut self, reply: EreaderOptionsReply) {
        self.device_options = reply.options;
        self.device_options_read = true;
        self.on_connect = reply.on_connect;
    }

    pub fn show_default_options(&mut self, options: DeviceOptions) {
        if self.device_options_read {
            self.device_options = options;
        }
    }

    pub fn no_ereader_line(&self) -> String {
        match self.connected_ereaders.first() {
            Some(device) => ryn_text::text!(
                "settings-ereaders-connected-not-synced",
                name = device.shown_name(None, None)
            ),
            None => ryn_text::text!("settings-ereaders-no-e-reader-has-synced").to_owned(),
        }
    }

    pub fn apply_detected_devices(&mut self, devices: Vec<DeviceInfo>) {
        crate::sync::state::mark_connected(&mut self.ereaders, &devices);
        self.connected_ereaders = devices.clone();
        self.detected = Some(devices);
    }

    pub fn needs_server_status(&self, tab: Tab) -> bool {
        tab != Tab::Devices && !self.connection.shows_another_mac()
    }

    pub fn apply_server_status(&mut self, tab: Tab, status: Option<ServerStatus>) {
        if self.needs_server_status(tab) {
            self.server = status;
        }
    }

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
            self.newly_paired = self.pairing_since.and_then(|since| {
                let macs = reply.macs.macs.iter();
                macs.filter(|mac| mac.paired_at >= since)
                    .max_by_key(|mac| mac.paired_at)
                    .map(|mac| mac.name.clone())
            });
        }
        self.macs = reply.macs;
        self.note_answered_rows();
        self.this_mac_libraries = reply.this_mac.flatten();
        self.offline = reply.offline.unwrap_or_default();
        self.pending = reply.pending.unwrap_or_default();
        let unread = reply.connection.as_ref().err().cloned();
        self.set_load_error(CONNECTION_LOAD, unread);
        DevicesApplied {
            port,
            connection: reply.connection.ok(),
        }
    }

    pub fn apply_compact(&mut self, job: Job) {
        self.jobs.retain(|j| j.id != job.id);
        self.jobs.push(job);
    }

    pub fn apply_service_key_changed(&mut self, service: &str) {
        crate::sync::state::end_start_of(&mut self.connecting, service);
    }

    pub fn apply_begin_connect(&mut self, service: String) {
        self.connecting = Some(service);
    }

    pub fn apply_finish_connect(&mut self) {
        self.connecting = None;
    }

    pub fn apply_finish_connect_failed(
        &mut self,
        tried: &OpenTry,
        service: &str,
        error: ryn_api::ApiError,
    ) {
        crate::sync::state::end_refused_start(&mut self.connecting, service, &error);
        tried.refused(&error.message);
    }

    pub fn look_speed_settings(&self, speed: f64, again: bool) -> Option<Library3dSettings> {
        if (speed - self.library3d.look_speed).abs() < 1e-9 && !again {
            return None;
        }
        let mut settings = self.library3d.clone();
        settings.look_speed = speed;
        Some(settings)
    }

    pub fn tier_settings(&self, library: &LibraryId, tier: Option<Tier>) -> Library3dSettings {
        let mut settings = self.library3d.clone();
        let mut stored = settings.library(library);
        stored.chosen = tier.map(|t| t.id().to_owned());
        settings.set_library(library, stored);
        settings
    }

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsEscape {
    Menu,
    Confirm,
    Restore,
    Editing,
    Pairing,
    ReaderAppSheet,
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

#[derive(Debug, Clone, PartialEq)]
pub enum MaterialsLine {
    Kept(String),
    Progress(f32, String),
    None(String),
    Agreed(String),
    Error(String),
}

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
        DictionaryState::NotDownloaded | DictionaryState::Ready if m.accepted => {
            MaterialsLine::Agreed(
                ryn_text::text!("settings-state-not-downloaded-3d-library-downloads").to_owned(),
            )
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
