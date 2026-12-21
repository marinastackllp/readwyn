//! The types of the Sync screen and of the e-reader settings: the connected devices and what
//! is on them, the change counts of both directions, the record of each applied sync, the
//! devices that synced with the libraries, the "Left out" rows of a review, and the book file
//! on a device.
//! `docs/features.md` rows 7, 8, and 10 tell what the user sees.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{BookId, SyncDirection, Timestamp};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeviceConnection {
    /// The device is a USB drive: a Kobo in USB mode.
    #[default]
    Usb,
    /// The device shows its files over MTP on USB: a Kindle of 2024 and later
    /// (`docs/devices/kindle.md`, "Kindles that connect over MTP"). Readwyn works on a
    /// mirror of the device in the app folder.
    Mtp,
}

impl DeviceConnection {
    /// "USB", as in "Connected over USB". The brackets of "USB (MTP)" take the form of the
    /// language: "USB（MTP）" in Chinese and Japanese (`sync-connection-mtp`).
    pub fn label(self) -> &'static str {
        match self {
            // Not UI text: the name of the protocol, the same in each language.
            DeviceConnection::Usb => "USB",
            DeviceConnection::Mtp => ryn_text::text!("sync-connection-mtp"),
        }
    }
}

/// Why Readwyn cannot read a connected MTP device now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeviceBlockReason {
    /// The device did not answer within the time limit.
    Busy,
    /// Another program holds the device. Readwyn never stops it.
    HeldByAnotherProgram,
    /// The system does not let this user open the device.
    NoPermission,
}

/// A connected device that Readwyn cannot read now. The Sync screen shows the message and
/// "Try again".
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DeviceBlocked {
    pub reason: DeviceBlockReason,
    /// What happened, with the steps that free the device.
    pub message: String,
}

/// The maker of an e-reader. The device key in the log starts with its name:
/// `kobo:<uuid>`, `kindle:<uuid>`, or `tolino:<uuid>`. A Kobo-made Tolino (firmware 5.x)
/// is a Kobo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeviceKind {
    #[default]
    Kobo,
    Kindle,
    /// A Tolino of the Android line (firmware 1.x to 16.x). The device keeps its reading
    /// data inside the device, where a computer cannot reach it. Readwyn sends books to it,
    /// removes books from it, and reads the highlights and notes of its file `notes.txt`
    /// (`docs/devices/kobo.md`, "The Android Tolinos").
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

    /// The maker's name, as a sentence names the device: "Kobo" or "Kindle".
    pub fn maker(self) -> &'static str {
        match self {
            // Not UI text: the names of the makers, which a translation keeps.
            DeviceKind::Kobo => "Kobo",
            DeviceKind::Kindle => "Kindle", // Not UI text: a name of a maker.
            DeviceKind::AndroidTolino => "Tolino", // Not UI text: a name of a maker.
        }
    }
}

/// A part of e-reader support that a connected device can lack. The Sync screen lists
/// each one that the device lacks, with the reason (`docs/devices/kindle.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeviceFeature {
    /// The model name and its drawing.
    Model,
    Firmware,
    /// The reading progress, in both directions.
    Progress,
    /// The reading status, in both directions.
    Status,
    Rating,
    TimeSpent,
    ProgressToDevice,
    /// The reading status, the rating, and the time read from Readwyn to the device. A
    /// Kobo whose database Readwyn does not know takes none of them (`docs/devices/kobo.md`).
    ReadingToDevice,
    /// Highlight colours: a device without them shows every highlight in one colour.
    HighlightColors,
    /// A highlight that the device deletes leaves Readwyn too.
    HighlightDeletions,
    /// Highlights and notes from Readwyn to the device.
    HighlightsToDevice,
    /// The words of My Words, in both directions.
    MyWords,
    MyWordsToDevice,
    /// Shelves as collections, in both directions.
    Collections,
    CollectionsToDevice,
}

impl DeviceFeature {
    /// The name of the feature in the list of the Sync screen: "Reading status".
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
    /// One sentence: "Kindle firmware 1 to 4 keeps no reading status."
    pub reason: String,
}

/// The changes that one direction of a sync would make: "8 changes in 3 books". It counts
/// the rows that the review would apply with the merge option of the device: a row that
/// merging keeps is not a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ChangeCount {
    pub changes: u32,
    pub books: u32,
}

/// The change counts of both directions of a sync with one device, for the sync cards
/// and the sidebar. Each direction is counted against the library and the device as they
/// are now: after one direction applies, the other counts again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SyncCounts {
    pub from_device: ChangeCount,
    pub to_device: ChangeCount,
}

impl SyncCounts {
    /// The changes of both directions: "13 changes" in the sidebar.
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

/// One applied sync, for "Recent syncs": with a device in one direction, or with a
/// reading service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncRecord {
    pub at: Timestamp,
    /// The device key (`kobo:<uuid>`), or `service:<id>` for a reading service.
    pub peer: String,
    /// The name of the device (its name in the library, else its model) or of the
    /// service, for example "Kobo Clara 2E" or "Goodreads".
    pub name: String,
    /// The direction of a device sync; `None` for a reading service.
    pub direction: Option<SyncDirection>,
    pub changes: u32,
    /// The changes that the user left unticked.
    pub unticked: u32,
    /// What the sync left out ("1 left out").
    pub left_out: u32,
}

impl SyncRecord {
    /// "Device → Readwyn", "Readwyn → Device", or "Readwyn ⇄ Goodreads".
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

/// A device that synced with a library of the server, as Settings › E-readers and the
/// Sync screen without a device list it. One device that synced with several libraries
/// is one entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownDevice {
    /// The device key, for example `kobo:<uuid>`.
    pub key: String,
    /// The name to show: the name that the user gave it, else the model, else the volume
    /// name.
    pub name: String,
    /// The name that the user gave the device, if any.
    pub custom_name: Option<String>,
    pub model: Option<String>,
    /// The volume name, for example `KOBOeReader`.
    pub volume: String,
    /// Which drawing of the device to show, as in [`crate::DeviceInfo::art`].
    pub art: Option<String>,
    /// The date of the first sync or send ("syncing since 14 Mar 2024").
    pub first_synced: Timestamp,
    /// The date of the last applied sync ("last synced 2 Aug 2026").
    pub last_synced: Option<Timestamp>,
    /// The books of the libraries that the device holds, as the libraries recorded them
    /// at the last sync or send ("34 books").
    pub books: u32,
    /// The mount point, while the device is connected to this Mac.
    pub connected: Option<PathBuf>,
}

/// A backup of the files of an e-reader on this Mac: the folder `kobo-backups/<name>` of
/// the app folder (`docs/storage.md`, "kobo-backups/").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceBackup {
    /// The name of the folder of the backup: `2026-10-03T20-19-47Z-kindle.1a2b3c4d`.
    pub name: String,
    pub kind: DeviceKind,
    /// The first 8 hexadecimal digits of the ID of the device, if the backup names them.
    /// The backups of an e-reader without an ID name no device.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    /// The time of the write that made the backup, in UTC: `2026-10-03T20-19-47Z`.
    pub time: String,
    /// The files of the backup: the paths on the e-reader, or the database of a Kobo and its
    /// `-wal` file (`ryn_kobo::files::DATABASE_NAME`).
    pub files: Vec<String>,
}

/// The length of the device part of a backup name: the first 8 hexadecimal digits of the ID
/// of the e-reader ([`backup_device`]).
pub const BACKUP_DEVICE_LEN: usize = 8;

/// The length of the time part of a backup name: `2026-10-03T20-19-47Z`.
pub const BACKUP_TIME_LEN: usize = 20;

/// The device part of the name of a backup of the e-reader with the ID `id`
/// (`.readwyn/device-id`): its first 8 hexadecimal digits, in lowercase. `None` if the ID
/// has fewer: the backup then names no device.
pub fn backup_device(id: &str) -> Option<String> {
    let short: String = id
        .chars()
        .filter(char::is_ascii_hexdigit)
        .take(BACKUP_DEVICE_LEN)
        .collect::<String>()
        .to_ascii_lowercase();
    (short.len() == BACKUP_DEVICE_LEN).then_some(short)
}

/// The time of a backup name, or of its time part: `2026-10-03T20-19-47Z…` gives
/// 2026-10-03T20:19:47Z. `None` if the name does not start with a time.
pub fn backup_time(name: &str) -> Option<Timestamp> {
    let time = name.get(..BACKUP_TIME_LEN)?;
    let (date, clock) = time.split_once('T')?;
    Timestamp::parse_rfc3339(&format!("{date}T{}", clock.replace('-', ":")))
}

impl DeviceBackup {
    /// The time of the write that made the backup ([`backup_time`]).
    pub fn at(&self) -> Option<Timestamp> {
        backup_time(&self.time)
    }

    /// True if the backup names the e-reader of the kind `kind` with the ID `id`. A backup
    /// that names no device is of no e-reader by this rule: the core restores it to any
    /// e-reader of its kind.
    pub fn is_of(&self, kind: DeviceKind, id: &str) -> bool {
        self.kind == kind && self.device.is_some() && self.device == backup_device(id)
    }
}

/// What a restore of a backup did.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestoreReport {
    /// The files that went back to the e-reader, as paths on the e-reader. A file that held
    /// the bytes of the backup is not in the list.
    pub files: Vec<String>,
    /// The name of the new backup of the files that the restore replaced: a restore of
    /// that backup undoes the restore. `None` if the restore replaced no file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backup: Option<String>,
    /// The files of the backup that never go back to the e-reader, as paths on the
    /// e-reader: the files of `vocab.db` of a Kindle (`ryn_kindle::vocab::is_vocab_file`).
    /// The restore left them as they are there. No screen shows the list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_out: Vec<String>,
}

/// What Readwyn does when an e-reader connects (Settings › E-readers).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OnDeviceConnect {
    /// "Show Sync with the changes counted": the window goes to the Sync screen.
    #[default]
    ShowSync,
    /// "Stay where I am": the sidebar still shows the device and its changes.
    Stay,
}

/// The kind of a "Left out" row of a sync review.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LeftOutKind {
    /// A term of My Words whose book is not on both sides.
    Word,
    /// A book that is not on the target side of the sync: a book that the library
    /// recorded on the device but that is not on it now (Readwyn → Device), or a book on
    /// the device with reading data or highlights that is not in the library (Device →
    /// Readwyn).
    Book,
    /// A highlight that has no place in the book on the device.
    Highlight,
    /// A shelf that cannot go to the device: a Kobo keeps the collections `Wishlist` and
    /// `ReadingList` for itself.
    Shelf,
}

/// One thing that a sync leaves out, with the reason. The review lists these rows under
/// "Left out" after the books; they have no checkbox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeftOutRow {
    pub kind: LeftOutKind,
    /// The library book, if the row has one.
    pub book: Option<BookId>,
    pub book_title: String,
    /// The word or the highlight text. `None` for a book.
    pub text: Option<String>,
    /// For example "Not on the device. Send it from its book page first."
    pub reason: String,
    /// For a row of a book or of a highlight of a library book: the device key (the path,
    /// `card:<path>` on the card) of the book file that the row is about: the file that the
    /// sync matched to the book, else the path that the library recorded for the book on
    /// the device. `None` for another row. A
    /// client that syncs a copy of the device finds the rows of a book whose file the copy
    /// leaves out by it (`DeviceCopy::name_left_out` of `ryn-client`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_path: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeviceFileFormat {
    /// A KEPUB (`.kepub.epub`).
    Kepub,
    Epub,
    /// A comic (`.cbz`, `docs/reading/comics.md`).
    Cbz,
    /// A MOBI book for a Kindle (`.mobi`, `.azw`, `.azw3`, `.prc`).
    Mobi,
    Other,
}

impl DeviceFileFormat {
    /// The format of a device path, from its extension.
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

    /// "KEPUB", "EPUB", "CBZ", "MOBI", or "File".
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

/// The file of a library book on a connected device: the "On the device" row of the
/// book's details.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceFile {
    /// The device key, for example `kobo:<uuid>`.
    pub key: String,
    /// The name of the device, as [`KnownDevice::name`].
    pub device_name: String,
    /// The mount point of the device on this Mac.
    pub mount: PathBuf,
    /// The path on the device, as the library recorded it. A path on the card starts
    /// with `card:`.
    pub path: String,
    pub format: DeviceFileFormat,
    pub size: u64,
    /// When the file was written to the device ("sent 2 Oct 2026"): the modification
    /// time of the file.
    pub sent: Option<Timestamp>,
}

/// The day since when a device syncs: the first sight in the record of the library, else
/// the first sync that the server knows.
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

/// What a direction carries on a device that lacks `lacks`, in the order of the card:
/// each kind of change that the review of that direction can list.
pub fn direction_carries(
    direction: crate::SyncDirection,
    lacks: &[DeviceFeature],
) -> Vec<&'static str> {
    use DeviceFeature as F;
    let has = |f| !lacks.contains(&f);
    let to_device = direction == crate::SyncDirection::ToDevice;
    // Toward the device, a part needs the feature of that direction too.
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
    if goes(F::TimeSpent, F::ReadingToDevice) {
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

/// A connected reading device.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DeviceInfo {
    /// The volume name, for example `KOBOeReader`.
    pub name: String,
    pub mount_point: PathBuf,
    /// The model, for example `Kobo Libra Colour`, if the device tells.
    pub model: Option<String>,
    pub firmware: Option<String>,
    /// Which drawing of the device to show, for example `kobo-390`. A UI that has no
    /// drawing for it shows a generic device.
    pub art: Option<String>,
    /// The ID that Readwyn gave the device at its first sync (`.readwyn/device-id`).
    /// `None` before the first sync.
    #[serde(default)]
    pub id: Option<String>,
    /// In the App Sandbox: the user must select the device in a Finder dialog once
    /// before the app can read it (`Backend::remember_folder`).
    #[serde(default)]
    pub needs_access: bool,
    /// The device key in the log, `kobo:<id>`. `None` before the first sync.
    #[serde(default)]
    pub key: Option<String>,
    /// How the device is connected ("Connected over USB").
    #[serde(default)]
    pub connection: DeviceConnection,
    /// The free bytes of the device's main storage ("11.2 GB free").
    #[serde(default)]
    pub free_bytes: Option<u64>,
    /// The size of the device's main storage in bytes.
    #[serde(default)]
    pub capacity_bytes: Option<u64>,
    /// The books in the device database ("34 books on the device"). `None` before the
    /// app can read the device.
    #[serde(default)]
    pub book_count: Option<u32>,
    /// True while Readwyn writes to the device: a sync applies, a book goes to the
    /// device, or a book leaves it. The UI warns before the user unplugs it.
    #[serde(default)]
    pub writing: bool,
    #[serde(default)]
    pub kind: DeviceKind,
    /// The parts of e-reader support that this device lacks, with the reasons. The Sync
    /// screen lists them.
    #[serde(default)]
    pub unavailable: Vec<UnavailableFeature>,
    /// An MTP device that Readwyn cannot read now: busy, held by another program, or not
    /// open to this user. `None` for a device that Readwyn can read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked: Option<DeviceBlocked>,
}

impl DeviceInfo {
    /// True if Readwyn can read the device now: it needs no access (`needs_access`), and no
    /// MTP fault blocks it (`blocked`).
    pub fn readable(&self) -> bool {
        !self.needs_access && self.blocked.is_none()
    }
}

/// A device that synced with a library, as the library registered it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisteredDevice {
    /// The device key in the log, for example `kobo:<uuid>`.
    pub key: String,
    pub model: Option<String>,
    pub volume: String,
    pub first_seen: Timestamp,
}

impl DeviceInfo {
    /// The name of a connected device: the name that the user gave it, else the model in
    /// the record of the library, else the model, else the volume name.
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

/// A book on the device that no library book matches.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeviceBookInfo {
    pub title: String,
    pub author: Option<String>,
    /// The path on the device or on its card.
    pub path: String,
    pub on_card: bool,
    pub percent_read: Option<f32>,
    /// False for a file that the device has not imported yet.
    pub in_device_database: bool,
    /// The size of the book file in bytes, if the file is on the device ("1.1 MB").
    #[serde(default)]
    pub size: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DeviceContents {
    /// Library books that are on the device, in ID order.
    pub in_library: Vec<BookId>,
    pub not_in_library: Vec<DeviceBookInfo>,
    /// The library's record of the device, after its first sync with the library.
    #[serde(default)]
    pub registered: Option<RegisteredDevice>,
    /// The library books whose file is on the device and that the device has not added
    /// to its database yet: a Kobo adds them after the eject (`docs/devices/kobo.md`).
    #[serde(default)]
    pub not_yet_added: u32,
}

impl DeviceContents {
    /// True while the device has book files that it has not added yet, of this library or
    /// not. A sync that writes to a Kobo waits until the Kobo added them
    /// (`core-sync-kobo-adding-files`).
    pub fn adding_books(&self) -> bool {
        self.not_yet_added > 0 || self.not_in_library.iter().any(|b| !b.in_device_database)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceOptions {
    /// "Keep finished books": the sync Device → Readwyn changes no status, progress, or time
    /// read of a book that the library shows as 100 % read, so a finished book that is
    /// opened again stays finished.
    #[serde(default)]
    pub skip_finished_when_reopened: bool,
    /// Convert an EPUB to KEPUB on the fly when it goes to a Kobo device. On by default.
    #[serde(default = "default_true")]
    pub convert_to_kepub: bool,
    /// The default of "Merge highlights, notes and words" in the review of a sync. On by default.
    /// Off replaces the highlights, notes, and words, so each book on the target ends up
    /// exactly like the source.
    #[serde(default = "default_true")]
    pub merge: bool,
    /// The content type of a MOBI that goes to a Kindle: "Send Kindle books as" in
    /// Settings › E-readers. `EBOK` by default.
    #[serde(default)]
    pub kindle_content_type: KindleContentType,
}

/// The content type of a MOBI that Readwyn sends to a Kindle: the value of EXTH 501
/// (`docs/devices/kindle.md`, "Sending books"). The Kindle lists an `EBOK` under "Books"
/// and a `PDOC` under "Documents".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum KindleContentType {
    /// "Books": the content type of a book of the Kindle store.
    #[default]
    Ebok,
    /// "Personal documents".
    Pdoc,
}

impl KindleContentType {
    /// The four bytes of EXTH 501.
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
