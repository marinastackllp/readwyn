use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{BookId, Format, SyncDirection, Timestamp};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeviceConnection {
    #[default]
    Usb,
    Mtp,
}

impl DeviceConnection {
    pub fn label(self) -> &'static str {
        match self {
            // Not UI text: the name of the protocol, the same in each language.
            DeviceConnection::Usb => "USB",
            DeviceConnection::Mtp => ryn_text::text!("sync-connection-mtp"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeviceBlockReason {
    Busy,
    HeldByAnotherProgram,
    NoPermission,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DeviceBlocked {
    pub reason: DeviceBlockReason,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeviceKind {
    #[default]
    Kobo,
    Kindle,
    AndroidTolino,
}

impl DeviceKind {
    pub fn of_key(key: &str) -> DeviceKind {
        if key.starts_with("kindle:") {
            DeviceKind::Kindle
        } else if key.starts_with("tolino:") {
            DeviceKind::AndroidTolino
        } else {
            DeviceKind::Kobo
        }
    }

    /// A sync records the path of every book that it matches, also a PDF or an AZW3.
    pub fn send_replaces(self, sent: Format, convert_to_kepub: bool, path: &str) -> bool {
        let path = path.to_ascii_lowercase();
        let extension = format!(".{}", sent.extension());
        match self {
            DeviceKind::Kindle => path.ends_with(".mobi"),
            DeviceKind::Kobo if sent == Format::Epub => {
                path.ends_with(".epub") && path.ends_with(".kepub.epub") == convert_to_kepub
            }
            DeviceKind::Kobo => path.ends_with(&extension),
            DeviceKind::AndroidTolino => path.starts_with("books/") && path.ends_with(&extension),
        }
    }

    pub fn maker(self) -> &'static str {
        match self {
            // Not UI text: the names of the makers, which a translation keeps.
            DeviceKind::Kobo => "Kobo",
            DeviceKind::Kindle => "Kindle", // Not UI text: a name of a maker.
            DeviceKind::AndroidTolino => "Tolino", // Not UI text: a name of a maker.
        }
    }

    /// Kobo made some models of Tolino: such a device is of the kind `Kobo`, and its user knows it
    /// as a Tolino.
    pub fn maker_of(self, model: Option<&str>) -> &'static str {
        let tolino = DeviceKind::AndroidTolino.maker();
        match model {
            Some(model) if model.starts_with(tolino) => tolino,
            _ => self.maker(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeviceFeature {
    Model,
    Firmware,
    Progress,
    Status,
    Rating,
    TimeSpent,
    ProgressToDevice,
    ReadingToDevice,
    HighlightColors,
    HighlightDeletions,
    HighlightsToDevice,
    MyWords,
    MyWordsToDevice,
    Collections,
    CollectionsToDevice,
}

impl DeviceFeature {
    pub fn label(self) -> &'static str {
        match self {
            DeviceFeature::Model => ryn_text::text!("sync-feature-model"),
            DeviceFeature::Firmware => ryn_text::text!("sync-feature-firmware"),
            DeviceFeature::Progress => ryn_text::text!("sync-feature-progress"),
            DeviceFeature::Status => ryn_text::text!("sync-feature-status"),
            DeviceFeature::Rating => ryn_text::text!("sync-feature-rating"),
            DeviceFeature::TimeSpent => ryn_text::text!("sync-feature-time-read"),
            DeviceFeature::ProgressToDevice => ryn_text::text!("sync-feature-progress-to-device"),
            DeviceFeature::ReadingToDevice => ryn_text::text!("sync-feature-reading-to-device"),
            DeviceFeature::HighlightColors => ryn_text::text!("sync-feature-highlight-colours"),
            DeviceFeature::HighlightDeletions => {
                ryn_text::text!("sync-feature-highlight-deletions")
            }
            DeviceFeature::HighlightsToDevice => {
                ryn_text::text!("sync-feature-highlights-to-device")
            }
            DeviceFeature::MyWords => ryn_text::text!("sync-feature-my-words"),
            DeviceFeature::MyWordsToDevice => ryn_text::text!("sync-feature-my-words-to-device"),
            DeviceFeature::Collections => ryn_text::text!("sync-feature-collections"),
            DeviceFeature::CollectionsToDevice => {
                ryn_text::text!("sync-feature-collections-to-device")
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnavailableFeature {
    pub feature: DeviceFeature,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ChangeCount {
    pub changes: u32,
    pub books: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SyncCounts {
    pub from_device: ChangeCount,
    pub to_device: ChangeCount,
}

impl SyncCounts {
    pub fn total(&self) -> u32 {
        u32::saturating_add(self.from_device.changes, self.to_device.changes)
    }

    pub fn of(&self, direction: SyncDirection) -> ChangeCount {
        match direction {
            SyncDirection::FromDevice => self.from_device,
            SyncDirection::ToDevice => self.to_device,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncRecord {
    pub at: Timestamp,
    /// The device key (`kobo:<uuid>`), or `service:<id>` for a reading service.
    pub peer: String,
    pub name: String,
    pub direction: Option<SyncDirection>,
    pub changes: u32,
    pub unticked: u32,
    pub left_out: u32,
}

impl SyncRecord {
    pub fn title(&self) -> String {
        match self.direction {
            Some(SyncDirection::FromDevice) => {
                ryn_text::text!("sync-record-from-device").to_owned()
            }
            Some(SyncDirection::ToDevice) => ryn_text::text!("sync-record-to-device").to_owned(),
            None => ryn_text::text!("sync-record-service", name = self.name.as_str()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownDevice {
    pub key: String,
    pub name: String,
    pub custom_name: Option<String>,
    pub model: Option<String>,
    pub volume: String,
    pub art: Option<String>,
    pub first_synced: Timestamp,
    pub last_synced: Option<Timestamp>,
    pub books: u32,
    pub connected: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceBackup {
    pub name: String,
    pub kind: DeviceKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    pub time: String,
    pub files: Vec<String>,
}

pub const BACKUP_DEVICE_LEN: usize = 8;

pub const BACKUP_TIME_LEN: usize = 20;

pub fn backup_device(id: &str) -> Option<String> {
    let short: String = id
        .chars()
        .filter(char::is_ascii_hexdigit)
        .take(BACKUP_DEVICE_LEN)
        .collect::<String>()
        .to_ascii_lowercase();
    (short.len() == BACKUP_DEVICE_LEN).then_some(short)
}

pub fn backup_time(name: &str) -> Option<Timestamp> {
    let time = name.get(..BACKUP_TIME_LEN)?;
    let (date, clock) = time.split_once('T')?;
    Timestamp::parse_rfc3339(&format!("{date}T{}", clock.replace('-', ":")))
}

impl DeviceBackup {
    pub fn at(&self) -> Option<Timestamp> {
        backup_time(&self.time)
    }

    pub fn is_of(&self, kind: DeviceKind, id: &str) -> bool {
        self.kind == kind && self.device.is_some() && self.device == backup_device(id)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestoreReport {
    pub files: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backup: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_out: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OnDeviceConnect {
    #[default]
    ShowSync,
    Stay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LeftOutKind {
    Word,
    Book,
    Highlight,
    Shelf,
    AllHighlights,
    AllRatings,
    AllReading,
    AllCollections,
    AllWords,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeftOutRow {
    pub kind: LeftOutKind,
    pub book: Option<BookId>,
    pub book_title: String,
    pub text: Option<String>,
    pub reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_path: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeviceFileFormat {
    Kepub,
    Epub,
    Cbz,
    Mobi,
    Other,
}

impl DeviceFileFormat {
    pub fn of_path(path: &str) -> DeviceFileFormat {
        let lower = path.to_ascii_lowercase();
        if lower.ends_with(".kepub.epub") || lower.ends_with(".kepub") {
            DeviceFileFormat::Kepub
        } else if lower.ends_with(".epub") {
            DeviceFileFormat::Epub
        } else if lower.ends_with(".cbz") {
            DeviceFileFormat::Cbz
        } else if [".mobi", ".azw", ".azw3", ".prc"]
            .iter()
            .any(|e| lower.ends_with(e))
        {
            DeviceFileFormat::Mobi
        } else {
            DeviceFileFormat::Other
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            DeviceFileFormat::Kepub => "KEPUB",
            DeviceFileFormat::Epub => "EPUB",
            DeviceFileFormat::Cbz => "CBZ",
            DeviceFileFormat::Mobi => "MOBI",
            DeviceFileFormat::Other => ryn_text::text!("sync-file-other"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceFile {
    pub key: String,
    pub device_name: String,
    pub mount: PathBuf,
    /// A path on the card starts with `card:`.
    pub path: String,
    pub format: DeviceFileFormat,
    pub size: u64,
    pub sent: Option<Timestamp>,
    /// A book of another program on a Kindle that keeps highlights or reading progress for it.
    #[serde(default)]
    pub other_program: bool,
}

pub fn syncing_since(
    registered: Option<&crate::RegisteredDevice>,
    known: Option<&KnownDevice>,
) -> Option<crate::Timestamp> {
    registered
        .map(|r| r.first_seen)
        .or_else(|| known.map(|k| k.first_synced))
}

pub fn last_synced(known: &[KnownDevice]) -> Option<(crate::Timestamp, &KnownDevice)> {
    known
        .iter()
        .filter_map(|d| d.last_synced.map(|at| (at, d)))
        .max_by_key(|(at, _)| *at)
}

pub fn direction_carries(
    direction: crate::SyncDirection,
    lacks: &[DeviceFeature],
) -> Vec<&'static str> {
    use DeviceFeature as F;
    let has = |f| !lacks.contains(&f);
    let to_device = direction == crate::SyncDirection::ToDevice;
    let goes = |f, to| has(f) && (!to_device || has(to));
    let mut parts: Vec<&str> = Vec::new();
    if goes(F::Progress, F::ProgressToDevice) {
        parts.push(ryn_text::text!("sync-carries-progress"));
    }
    if goes(F::Status, F::ReadingToDevice) {
        parts.push(ryn_text::text!("sync-carries-status"));
    }
    if goes(F::Rating, F::ReadingToDevice) {
        parts.push(ryn_text::text!("sync-carries-rating"));
    }
    if !to_device && has(F::TimeSpent) {
        parts.push(ryn_text::text!("sync-carries-time-read"));
    }
    if !to_device || has(F::HighlightsToDevice) {
        parts.extend([
            ryn_text::text!("sync-carries-highlights"),
            ryn_text::text!("sync-carries-notes"),
        ]);
    }
    if goes(F::Collections, F::CollectionsToDevice) {
        parts.push(ryn_text::text!("sync-carries-shelves"));
    }
    if goes(F::MyWords, F::MyWordsToDevice) {
        parts.push(ryn_text::text!("sync-carries-my-words"));
    }
    parts
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub name: String,
    pub mount_point: PathBuf,
    pub model: Option<String>,
    pub firmware: Option<String>,
    pub art: Option<String>,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub needs_access: bool,
    #[serde(default)]
    pub key: Option<String>,
    #[serde(default)]
    pub connection: DeviceConnection,
    #[serde(default)]
    pub free_bytes: Option<u64>,
    #[serde(default)]
    pub capacity_bytes: Option<u64>,
    #[serde(default)]
    pub book_count: Option<u32>,
    #[serde(default)]
    pub writing: bool,
    #[serde(default)]
    pub kind: DeviceKind,
    #[serde(default)]
    pub unavailable: Vec<UnavailableFeature>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked: Option<DeviceBlocked>,
}

impl DeviceInfo {
    pub fn readable(&self) -> bool {
        !self.needs_access && self.blocked.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisteredDevice {
    pub key: String,
    pub model: Option<String>,
    pub volume: String,
    pub first_seen: Timestamp,
}

impl DeviceInfo {
    pub fn shown_name(
        &self,
        registered: Option<&RegisteredDevice>,
        known: Option<&KnownDevice>,
    ) -> String {
        known
            .map(|k| k.name.clone())
            .or_else(|| registered.and_then(|r| r.model.clone()))
            .or_else(|| self.model.clone())
            .unwrap_or_else(|| self.name.clone())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeviceBookInfo {
    pub title: String,
    pub author: Option<String>,
    pub path: String,
    pub on_card: bool,
    pub percent_read: Option<f32>,
    pub in_device_database: bool,
    #[serde(default)]
    pub size: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DeviceContents {
    pub in_library: Vec<BookId>,
    pub not_in_library: Vec<DeviceBookInfo>,
    #[serde(default)]
    pub registered: Option<RegisteredDevice>,
    /// A Kobo adds the files to its database after the eject.
    #[serde(default)]
    pub not_yet_added: u32,
}

impl DeviceContents {
    pub fn adding_books(&self) -> bool {
        self.books_to_add() > 0
    }

    pub fn books_to_add(&self) -> u32 {
        let strangers = self.not_in_library.iter().filter(|b| !b.in_device_database);
        self.not_yet_added + strangers.count() as u32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceOptions {
    #[serde(default)]
    pub skip_finished_when_reopened: bool,
    #[serde(default = "default_true")]
    pub convert_to_kepub: bool,
    #[serde(default = "default_true")]
    pub merge: bool,
    #[serde(default)]
    pub kindle_content_type: KindleContentType,
}

/// The value of EXTH 501. The Kindle lists an `EBOK` under "Books" and a `PDOC` under "Documents".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum KindleContentType {
    #[default]
    Ebok,
    Pdoc,
}

impl KindleContentType {
    pub fn code(self) -> &'static [u8; 4] {
        match self {
            KindleContentType::Ebok => b"EBOK",
            KindleContentType::Pdoc => b"PDOC",
        }
    }
}

fn default_true() -> bool {
    true
}

impl Default for DeviceOptions {
    fn default() -> DeviceOptions {
        DeviceOptions {
            skip_finished_when_reopened: false,
            convert_to_kepub: true,
            merge: true,
            kindle_content_type: KindleContentType::Ebok,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SendReport {
    pub copied: Vec<BookId>,
    pub already_on_device: Vec<BookId>,
    pub skipped: Vec<(BookId, String)>,
}

#[cfg(test)]
#[path = "devices_panic_tests.rs"]
mod panic_tests;
#[cfg(test)]
#[path = "devices_tests.rs"]
mod tests;
