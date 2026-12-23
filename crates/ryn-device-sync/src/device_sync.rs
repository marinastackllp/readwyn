//! The directed sync with a device: one direction at a time, with a preview.
//!
//! A sync is two steps. `DeviceSync::preview_sync` builds the plan: it reads the device and
//! the library, compares each book with [`ryn_device::plan::plan_book`], and writes nothing.
//! The core keeps the plan: the last plan of each direction of one device and library, so
//! that the review can show the other direction again without a new read of the device.
//! `DeviceSync::apply_sync` applies the rows that the user left checked, and then forgets every
//! plan: an apply changes the device, so the plan of the other direction is out of date. If a
//! checked row would replace or delete a value of the library that changed after the preview,
//! the apply writes no row and gives `core-sync-out-of-date` ([`changed_after_review`]).
//!
//! Each device has an identity: the UUID in `.readwyn/device-id`, and the device key
//! `kobo:<uuid>` in the log. A device without the file gets a new UUID when a sync
//! applies.
//!
//! A sync never adds a book to the device and never deletes one from it: books go to the
//! device only with "Send to device", and "Remove from device" deletes them. A sync plans
//! only the books that are on the device during the sync: the highlights of a book that left
//! the device stay in the library, also when the sync replaces.

use ryn_text::text;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use ryn_api::DeviceFeature;
use ryn_api::{
    Annotation, AnnotationKind, ApiError, ApiResult, BookId, ChangeCount, DeviceOptions, Format,
    HighlightColor, HighlightVersion, LeftOutKind, LeftOutRow, LibraryId, ReadingStatus,
    SyncAction, SyncChoices, SyncCounts, SyncDirection, SyncField, SyncItem, SyncNotice,
    SyncPreview, SyncReport, SyncRow, Timestamp,
};
use ryn_device::Membership;
use ryn_device::files::{FatFolders, FileFinder};
use ryn_device::plan::{self, Change, Progress, ReadState, Reading, Side};
use ryn_device::{DeviceAnnotation, DeviceBook};
use ryn_formats::BookText;
use ryn_kobo::KoboDevice;
use ryn_kobo::write::{BookChange, BookmarkChange, DeviceWrite, NewBookmark, NoteChange};
use ryn_parse::clean::{clean_lines, clean_text, clean_value};
use ryn_store::{AnnotationCapture, Event, Store};

use crate::ereader::Ereader;
use crate::word_sync::{self, SyncedBook, WordAction, WordScope};
use crate::{DeviceSync, annotation_event, reading, store_error};
use ryn_host::Host;

pub struct PendingSync {
    pub id: u64,
    library: LibraryId,
    pub mount: PathBuf,
    direction: SyncDirection,
    /// The device key of the sync.
    key: String,
    left_out: u32,
    /// The device's ID when the plan was built; `None` before its first sync.
    device_id: Option<String>,
    /// The ID to write to the device, for a device without one.
    new_id: Option<String>,
    /// Records that every applied sync writes: the registration of the device and the
    /// device paths of its books.
    housekeeping: Vec<Event>,
    /// Captures of stored highlights that had none (device to Readwyn only).
    captures: Vec<StoredCapture>,
    rows: Vec<(SyncRow, Action)>,
}

impl PendingSync {
    /// True if `other` is a plan of the same device: the device at the same path, or a
    /// device with the same ID. A sync through another Mac reads a new copy of the device,
    /// at a new path, for each preview.
    fn same_device(&self, other: &PendingSync) -> bool {
        self.mount == other.mount || (self.device_id.is_some() && self.device_id == other.device_id)
    }
}

enum Action {
    // To the library.
    AddToLibrary {
        annotation: DeviceAnnotation,
        capture: Option<AnnotationCapture>,
    },
    UpdateInLibrary {
        annotation: DeviceAnnotation,
        capture: Option<AnnotationCapture>,
    },
    RemoveFromLibrary {
        id: String,
    },
    // `was` is the value of the library that the plan read ([`changed_after_review`]).
    LibraryStatus {
        state: ReadState,
        at: Timestamp,
        was: Option<ReadingStatus>,
    },
    LibraryProgress {
        percent: u8,
        at: Timestamp,
        rest_estimate: Option<u64>,
        was: (Option<f32>, Option<Timestamp>),
    },
    LibraryRating {
        /// In quarter stars.
        quarters: u8,
        at: Timestamp,
        was: Option<u8>,
    },
    LibraryTimeSpent {
        seconds: u64,
        at: Timestamp,
        was: Option<u64>,
    },
    /// The book goes into a library shelf (`on`) or leaves it.
    LibraryShelf {
        shelf: String,
        on: bool,
    },
    // To the device.
    Insert(NewBookmark),
    UpdateOnDevice {
        change: BookmarkChange,
        /// Only the device has a note: it stays if the sync merges
        /// ([`ryn_api::keeps_note`]).
        only_note: bool,
    },
    DeleteOnDevice(String),
    DeviceValues(BookChange),
    CollectionAdd(Membership),
    CollectionRemove(Membership),
    // A word of My Words, in either direction.
    Word(WordAction),
}

/// The EPUB of the library book through which highlight positions map, in both
/// directions, to and from a book on the device whose package has `version` (a KEPUB made
/// from an EPUB 2 says `2.0`, one from an EPUB 3 says `3.0`): the file of the book's file
/// group with the same major version. The EPUB 2 original and the converted EPUB 3 have the
/// same chapters and canonical text, so a highlight anchored in the converted EPUB 3 is at
/// the same text in the EPUB 2 original. Without a file of that version, the reading EPUB:
/// the converted EPUB 3, else the original EPUB. Readwyn never rewrites a KEPUB on the
/// device to make the positions work. A file of the library that the disk cannot read is
/// an error of the Mac: the sync never takes the reading EPUB because one read failed, so a
/// highlight never gets the content hash of another file in its anchor.
pub(crate) fn library_file<'d>(
    detail: &'d ryn_api::BookDetail,
    version: Option<&str>,
) -> ApiResult<Option<&'d ryn_api::FileInfo>> {
    let major = |v: &str| v.trim().split('.').next().unwrap_or("").to_owned();
    if let Some(version) = version {
        let wanted = major(version);
        for file in detail.files.iter().filter(|f| f.format == Format::Epub) {
            let found = match ryn_formats::epub_version_checked(&file.path) {
                Ok(found) => found,
                Err(ryn_formats::FormatError::Io(error)) => {
                    return Err(ryn_api::fault::io_error(&file.path, &error));
                }
                Err(_) => None,
            };
            if found.is_some_and(|v| major(&v) == wanted) {
                return Ok(Some(file));
            }
        }
    }
    Ok(detail.reading_epub())
}

use crate::ereader::device_error;

/// The error of a write to the database of a Kobo. A row of the write that is in the
/// database already means that another sync wrote to the Kobo after the preview, for
/// example a second copy of the app: the preview is out of date. The transaction of the
/// write rolled back, so the Kobo is as before the write.
fn kobo_write_error(error: ryn_kobo::KoboError) -> ApiError {
    if error.is_conflict() {
        return ApiError::invalid(text!("core-sync-out-of-date"));
    }
    device_error(error)
}

fn version(note: &Option<String>, color: HighlightColor) -> HighlightVersion {
    HighlightVersion {
        note: note.clone(),
        color,
    }
}

fn state_label(state: ReadState) -> &'static str {
    match state {
        ReadState::Unread => text!("core-sync-state-unread"),
        ReadState::Reading => text!("core-sync-state-reading"),
        ReadState::Finished => text!("core-sync-state-finished"),
    }
}

fn library_status_label(state: ReadState) -> &'static str {
    state.to_library().label()
}

/// The percent read as the review shows it: "22%", with the estimated page of a book of
/// `pages` pages ("22% · ~p. 194").
fn progress_label(progress: Progress, pages: Option<u32>) -> String {
    let page = pages
        .and_then(|pages| ryn_api::PageNumber::estimated_at(f32::from(progress.percent), pages));
    match page {
        Some(page) => format!("{} · {}", ryn_text::percent(progress.percent), page.label()),
        None => ryn_text::percent(progress.percent),
    }
}

fn rating_label(stars: u8) -> String {
    format!(
        "{}{}",
        "★".repeat(stars as usize),
        "☆".repeat(5 - stars as usize)
    )
}

/// [`rating_label`] for the lock tests of `ryn-core` (the feature `test-support`).
#[cfg(feature = "test-support")]
pub fn label_of_rating(stars: u8) -> String {
    rating_label(stars)
}

/// The two progress labels of a review row. A change can differ only in its last-read
/// date (the percent is the same in whole numbers): both labels then add the date, so
/// that the row does not show the same value on both sides ("100% · read 9 Oct 2026").
fn progress_labels(
    from: Option<Progress>,
    to: Progress,
    pages: Option<u32>,
) -> (Option<String>, String) {
    let from_label = from.map(|p| progress_label(p, pages));
    let to_label = progress_label(to, pages);
    if from_label.as_deref() != Some(to_label.as_str()) {
        return (from_label, to_label);
    }
    let dated = |label: String, at: Option<Timestamp>| match at {
        Some(at) => text!(
            "core-sync-progress-read-on",
            progress = label,
            date = ryn_api::details::pubdate_shown(&at.date_string())
        ),
        None => label,
    };
    (
        from.zip(from_label).map(|(p, l)| dated(l, p.last_read)),
        dated(to_label, to.last_read),
    )
}

/// The two time-read labels of a review row. Two times in the same minute show their
/// seconds, so that the row does not show the same value on both sides.
fn time_labels(from: Option<u64>, to: u64) -> (Option<String>, String) {
    if from.is_some_and(|f| f / 60 == to / 60) {
        (from.map(exact_time_label), exact_time_label(to))
    } else {
        (from.map(time_label), time_label(to))
    }
}

/// A time read with its seconds: "35 h 26 min 40 s".
fn exact_time_label(seconds: u64) -> String {
    text!(
        "core-sync-time-and-seconds",
        time = time_label(seconds),
        seconds = seconds % 60
    )
}

fn time_label(seconds: u64) -> String {
    let minutes = seconds / 60;
    match (minutes / 60, minutes % 60) {
        (0, m) => text!("core-sync-minutes", minutes = m),
        (h, 0) => text!("core-sync-hours", hours = h),
        (h, m) => text!("core-sync-hours-minutes", hours = h, minutes = m),
    }
}

fn library_reading(state: &ryn_store::ReadingState) -> Reading {
    Reading {
        state: ReadState::from_library(state.status),
        progress: state.percent_read.map(|p| Progress {
            percent: p.round().clamp(0.0, 100.0) as u8,
            last_read: state.last_read,
        }),
        rating: state.rating.map(plan::stars),
        time_spent_seconds: state.time_spent,
    }
}

/// The device's reading values. As a source, a book that was never opened has no state
/// and no progress: it carries nothing. As a target (`target`), it is unread at 0 %.
fn device_reading(book: &DeviceBook, target: bool) -> Reading {
    let opened = book.read_status > 0 || book.last_read.is_some();
    let percent = book.percent_read.or(target.then_some(0.0));
    Reading {
        state: (opened || target).then(|| ReadState::from_device(book.read_status)),
        progress: percent.filter(|_| opened || target).map(|p| Progress {
            percent: p.round().clamp(0.0, 100.0) as u8,
            last_read: book.last_read,
        }),
        rating: book
            .rating
            .map(|(half, _)| plan::stars(ryn_api::rating::from_half_stars(half))),
        time_spent_seconds: book.time_spent_seconds,
    }
}

/// The highlights of the library for the plan. The library has a note as the user wrote it,
/// and a note of a device comes under the clean text rule ([`clean_texts`]): the plan
/// compares both under that rule.
fn library_highlights(annotations: &[Annotation]) -> Vec<plan::Highlight> {
    annotations
        .iter()
        .map(|a| plan::Highlight {
            id: a.id.clone(),
            note: a.note.as_deref().map(clean_lines),
            color: Some(a.color),
            // The time that a write gives the device row.
            modified: a.modified.or(a.created),
            text: Some(a.text.clone()),
        })
        .collect()
}

fn device_highlights(annotations: &[&DeviceAnnotation]) -> Vec<plan::Highlight> {
    annotations
        .iter()
        .map(|a| plan::Highlight {
            id: a.id.clone(),
            note: a.note.clone(),
            color: a.color,
            modified: a.modified,
            // Only a highlight from `My Clippings.txt` keeps its ID when the reader extends
            // or shortens it.
            text: from_clippings(a).then(|| a.text.clone()),
        })
        .collect()
}

/// The note `device` of a device, or the note `library` as the user wrote it if the clean
/// text rule ([`clean_texts`]) makes them equal: such a note did not change.
fn note_as_written(library: &Option<String>, device: &Option<String>) -> Option<String> {
    let clean = library.as_deref().map(clean_lines).unwrap_or_default();
    if clean.trim() == device.as_deref().unwrap_or_default().trim() {
        library.clone()
    } else {
        device.clone()
    }
}

/// True if the device highlight comes from `My Clippings.txt`.
fn from_clippings(device: &DeviceAnnotation) -> bool {
    ryn_kindle::clippings::location_of(device).is_some()
}

/// True if a device highlight from `My Clippings.txt` has other words than the library's
/// highlight of its ID, whitespace ignored: the reader extended or shortened it.
fn new_words(current: &Annotation, device: &DeviceAnnotation) -> bool {
    from_clippings(device)
        && ryn_device::squeeze(&current.text) != ryn_device::squeeze(&device.text)
}

/// The library books with what device matching needs, with the device paths recorded
/// under `device_key`.
pub(crate) fn library_books(
    store: &Store,
    device_key: &str,
) -> ApiResult<Vec<ryn_device::calibre::LibraryBook>> {
    let rows = store
        .cache()
        .list_books(&ryn_api::BookQuery::default(), store.blobs())
        .map_err(store_error)?;
    let mut uuids = store
        .cache()
        .extra_values(ryn_importer::CALIBRE_UUID)
        .map_err(store_error)?;
    let mut paths: HashMap<BookId, String> = store
        .cache()
        .device_paths(device_key)
        .map_err(store_error)?
        .into_iter()
        .collect();
    Ok(rows
        .into_iter()
        .map(|row| ryn_device::calibre::LibraryBook {
            device_path: paths.remove(&row.id),
            calibre_uuid: uuids.remove(&row.id),
            id: row.id,
            title: row.title,
            authors: row.authors,
        })
        .collect())
}

/// The model name of a device, from its `.kobo/version`.
pub(crate) fn model(device: &KoboDevice) -> Option<String> {
    device.version()?.product_id.map(model_of_product)
}

/// As [`model`], but a fault of the disk at the read of `.kobo/version` is an error: the
/// registration of a Kobo must not keep "no model" for a read that failed.
pub(crate) fn model_checked(device: &KoboDevice) -> ApiResult<Option<String>> {
    let version = device.version_checked().map_err(device_error)?;
    Ok(version.and_then(|v| v.product_id).map(model_of_product))
}

fn model_of_product(product: u32) -> String {
    match ryn_kobo::model_name(product) {
        Some(name) => name.to_owned(),
        None => text!("core-sync-kobo-product", product = product),
    }
}

/// A library annotation as a record with the device's note, colour, position, and
/// modification time. A note that only the library has stays if the sync merges (`merge`).
fn updated_event(
    book: BookId,
    current: &Annotation,
    device: &DeviceAnnotation,
    capture: Option<AnnotationCapture>,
    place: Option<&AnchorPlace>,
    (now, merge): (Timestamp, bool),
) -> Event {
    let note = if ryn_api::keeps_note(&current.note, &device.note, merge) {
        &current.note
    } else {
        &device.note
    };
    let (chapter_index, chapter_progress) =
        AnchorPlace::chapter(place, current.chapter_index, current.chapter_progress);
    let placed = capture.is_some();
    let new_words = new_words(current, device);
    let capture = capture.unwrap_or_else(|| {
        if new_words {
            // The stored capture is of the old words. Without one, a later sync looks for
            // the place of the new words again.
            return AnnotationCapture::default();
        }
        AnnotationCapture {
            context: current.context.clone(),
            anchor: current.anchor.clone(),
            location: current.location.clone(),
        }
    });
    Event::AnnotationSet {
        book,
        id: current.id.clone(),
        kind: if note.is_some() {
            AnnotationKind::Note
        } else {
            AnnotationKind::Highlight
        },
        // A clipping that the sync found in the EPUB has the text of the EPUB there, which
        // can differ from the stored text in its spaces.
        text: if new_words || (from_clippings(device) && placed) {
            device.text.clone()
        } else {
            current.text.clone()
        },
        note: note.clone(),
        chapter_title: current
            .chapter_title
            .clone()
            .or_else(|| place.and_then(|p| p.title.clone())),
        chapter_index,
        chapter_progress,
        position: device.position.clone(),
        created: current.created,
        modified: device.modified.or(Some(now)),
        source: current.source.clone(),
        color: device.color.unwrap_or(current.color),
        context: capture.context,
        anchor: capture.anchor,
        location: capture.location,
    }
}

/// The capture of a stored highlight that the sync does not change: its context, anchor,
/// and location, with the position on the device. The preview keeps only these. The
/// apply takes the rest of the highlight (note, colour, kind) from the library as it is
/// then, because the reader can change or delete the highlight while the review is open.
struct StoredCapture {
    book: BookId,
    id: String,
    position: String,
    capture: AnnotationCapture,
    /// The text of the highlight as the library's EPUB has it at the anchor of `capture`,
    /// for a highlight that the sync found by its text (`library_texts` of
    /// [`BookPlanner::plan`]).
    text: Option<String>,
}

/// The capture of a highlight whose update the sync does not apply: the user left the row
/// unticked, or only the note differs and the sync merges ([`ryn_api::keeps_note`]). The
/// highlight stays as it is, and still gets the place that the sync found for it. New words
/// that do not come in bring no place.
fn capture_of_unchanged((row, action): &(SyncRow, Action)) -> Option<StoredCapture> {
    let (
        SyncItem::UpdateHighlight {
            new_words: false, ..
        },
        Action::UpdateInLibrary {
            annotation,
            capture: Some(capture),
        },
    ) = (&row.item, action)
    else {
        return None;
    };
    Some(StoredCapture {
        book: row.book,
        id: annotation.id.clone(),
        position: annotation.position.clone(),
        capture: capture.clone(),
        // The plan gave a clipping with a capture the text of the EPUB.
        text: from_clippings(annotation).then(|| annotation.text.clone()),
    })
}

/// A stored annotation as a record with a new capture from the device. It takes the text of
/// the EPUB with the anchor: the reader marks a highlight only where the EPUB has its text.
fn captured_event(
    book: BookId,
    current: &Annotation,
    stored: &StoredCapture,
    place: Option<&AnchorPlace>,
) -> Event {
    let capture = stored.capture.clone();
    let (chapter_index, chapter_progress) =
        AnchorPlace::chapter(place, current.chapter_index, current.chapter_progress);
    Event::AnnotationSet {
        book,
        id: current.id.clone(),
        kind: current.kind,
        text: stored.text.as_ref().unwrap_or(&current.text).clone(),
        note: current.note.clone(),
        chapter_title: current
            .chapter_title
            .clone()
            .or_else(|| place.and_then(|p| p.title.clone())),
        chapter_index,
        chapter_progress,
        position: stored.position.clone(),
        created: current.created,
        modified: current.modified,
        source: current.source.clone(),
        color: current.color,
        context: capture.context,
        anchor: capture.anchor,
        location: capture.location,
    }
}

/// The records of the captures of stored highlights, each built from the highlight as the
/// library has it now. A capture of a highlight that is gone, or that has other words
/// (whitespace ignored) than the capture, is left out.
fn captured_events(
    host: &dyn Host,
    store: &Store,
    captures: &[StoredCapture],
    places: &Places,
) -> ApiResult<Vec<Event>> {
    let mut details: HashMap<BookId, ryn_api::BookDetail> = HashMap::new();
    let mut events = Vec::with_capacity(captures.len());
    for capture in captures {
        let detail = match details.entry(capture.book) {
            std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::hash_map::Entry::Vacant(e) => {
                e.insert(host.detail(store, capture.book)?)
            }
        };
        let same_words = |a: &Annotation| {
            let squeeze = ryn_device::squeeze;
            let text = capture.text.as_deref();
            text.is_none_or(|text| squeeze(text) == squeeze(&a.text))
        };
        if let Some(current) = detail.annotations.iter().find(|a| a.id == capture.id)
            && same_words(current)
        {
            events.push(captured_event(
                capture.book,
                current,
                capture,
                places.get(&(capture.book, capture.id.clone())),
            ));
        }
    }
    Ok(events)
}

struct DeviceState {
    books: Vec<DeviceBook>,
    calibre: Vec<ryn_device::calibre::CalibreEntry>,
    annotations: Vec<DeviceAnnotation>,
    /// The `WordList` table; `None` on a firmware without My Words.
    words: Option<Vec<ryn_device::words::DeviceWord>>,
    dict_languages: Vec<String>,
    /// The collections of each book, by `ContentID`; `None` on a firmware without
    /// collections.
    collections: Option<HashMap<String, BTreeSet<String>>>,
    /// The device has no collections file yet, and Readwyn → Device can make one (a
    /// classic Kindle): that direction plans from no collections.
    collections_new: bool,
    /// The names of the collections that Readwyn neither reads nor changes: a collection of
    /// a Kindle's file in another form (`ryn_kindle::collections::fixed`).
    fixed_collections: HashSet<String>,
    /// What the read of the device left out, as notes of the review: a file that does not
    /// read stops only its own part of the sync.
    notes: Vec<String>,
    /// What Readwyn → Device leaves out, as notes of the review: a table of the device
    /// database that reads but takes no write (`ryn_kobo::schema::LeftOut::unwritten`).
    write_notes: Vec<String>,
    /// True if the highlights of the device did not read (a Kobo whose `Bookmark` table
    /// does not read): no highlight of the library is missing on the device
    /// (`ryn_device::plan::Side::unread_highlights`).
    unread_highlights: bool,
    /// The keys of the books whose own highlights did not read (a Kindle keeps them in a file
    /// beside each book, `ryn_kindle::Annotations::unread`) or can be those of another book
    /// of the same title (`ryn_device::titles::ByTitle::shared`), as `unread_highlights` for
    /// one book.
    unread_books: HashSet<String>,
    /// The IDs of the highlights that stay out of the sync for their length
    /// ([`clean_texts`]). They are on the device: the plan adds none of them to it, and
    /// takes none of them as deleted there.
    too_long: HashSet<String>,
    /// The keys of the books of the highlights of `too_long`.
    books_too_long: HashSet<String>,
}

impl DeviceState {
    fn read(device: &Ereader) -> ApiResult<DeviceState> {
        let device = match device {
            Ereader::Kobo(device) => device,
            Ereader::Kindle(kindle) => return DeviceState::read_kindle(kindle).map(clean_texts),
            Ereader::Tolino(tolino) => return DeviceState::read_tolino(tolino).map(clean_texts),
        };
        // A table of the device database that does not read, or that takes no write (a view,
        // a table that computes its values or lacks columns, a table with a trigger), leaves
        // out its part of the sync with a note, and the rest of the sync goes on. A `content`
        // table that does not read is an error.
        let left_out = device.left_out().map_err(device_error)?;
        let collections = device.read_collections().map_err(device_error)?.map(|all| {
            let mut by_book: HashMap<String, BTreeSet<String>> = HashMap::new();
            for member in all {
                by_book
                    .entry(member.content_id)
                    .or_default()
                    .insert(member.collection);
            }
            by_book
        });
        let mut notes: Vec<String> = left_out
            .unread
            .iter()
            .map(|part| left_out_note(*part, true).to_owned())
            .collect();
        let write_notes = left_out
            .unwritten
            .iter()
            .map(|part| left_out_note(*part, false).to_owned())
            .collect();
        // A `WordList` that does not read (more than `MAX_WORDS` rows, values of another
        // type) leaves out My Words, and the rest of the sync goes on, as for a Kindle.
        // A fault of the disk stops the plan with the fault, as for the other tables.
        let words = match device.read_words() {
            Ok(words) => words,
            Err(e) if e.fault().is_some() => return Err(device_error(e)),
            Err(_) => {
                let note = text!("core-sync-words-left-out");
                if !notes.iter().any(|n| n == note) {
                    notes.push(note.to_owned());
                }
                None
            }
        };
        let unread_highlights = left_out
            .unread
            .contains(&ryn_kobo::schema::Part::Highlights);
        let books = device.read_books().map_err(device_error)?;
        let over_limit: HashMap<String, String> = device
            .highlights_over_limit()
            .map_err(device_error)?
            .into_iter()
            .collect();
        let volumes: HashSet<&str> = over_limit.values().map(String::as_str).collect();
        let books_too_long = books
            .iter()
            .filter(|book| volumes.contains(book.content_id.as_str()))
            .map(DeviceBook::key)
            .collect();
        Ok(clean_texts(DeviceState {
            books,
            calibre: device.calibre_books_checked().map_err(device_error)?,
            annotations: device.read_annotations().map_err(device_error)?,
            words,
            dict_languages: device.dictionary_languages(),
            collections,
            collections_new: false,
            fixed_collections: HashSet::new(),
            notes,
            write_notes,
            unread_highlights,
            unread_books: HashSet::new(),
            too_long: over_limit.into_keys().collect(),
            books_too_long,
        }))
    }

    fn read_kindle(device: &ryn_kindle::KindleDevice) -> ApiResult<DeviceState> {
        // A file of the Kindle that the disk cannot read stops the plan with the fault: the
        // plan never takes it as empty.
        let found = device.read_collections_checked().map_err(device_error)?;
        // Only a missing file is a new one: a damaged file stays as it is, and the sync
        // leaves the collections out.
        let collections_new = device.generation == ryn_kindle::Generation::Classic
            && fs_entry_missing(&device.mount.join(ryn_kindle::collections::FILE));
        let collections = found.map(|all| {
            let mut by_book: HashMap<String, BTreeSet<String>> = HashMap::new();
            for member in all {
                by_book
                    .entry(member.content_id)
                    .or_default()
                    .insert(member.collection);
            }
            by_book
        });
        // `vocab.db` that does not read (damaged, not SQLite, a link, values that SQLite
        // computes) leaves out My Words, and the rest of the sync goes on.
        // A fault of the disk stops the plan with the fault, as for the other files.
        let mut notes = Vec::new();
        let words = match device.read_words() {
            Ok(words) => words,
            Err(e) if e.fault().is_some() => return Err(device_error(e)),
            Err(_) => {
                notes.push(text!("core-sync-words-left-out").to_owned());
                None
            }
        };
        let annotations = device.read_annotations_checked().map_err(device_error)?;
        Ok(DeviceState {
            books: device.list_books_checked().map_err(device_error)?,
            calibre: device.calibre_books_checked().map_err(device_error)?,
            annotations: annotations.found,
            words,
            dict_languages: Vec::new(),
            collections,
            collections_new,
            fixed_collections: device.fixed_collections(),
            notes,
            write_notes: Vec::new(),
            unread_highlights: false,
            unread_books: annotations.unread,
            too_long: HashSet::new(),
            books_too_long: HashSet::new(),
        })
    }

    /// An Android Tolino gives its books and the highlights and notes of `notes.txt`; it
    /// has no words and no collections that a computer can reach (`crate::tolino`). An entry
    /// of `notes.txt` whose form the parser does not know stays out, and the review counts
    /// it.
    fn read_tolino(device: &ryn_device::android_tolino::AndroidTolino) -> ApiResult<DeviceState> {
        let state = crate::tolino::read_state(device)?;
        let mut notes = Vec::new();
        if state.unknown > 0 {
            notes.push(text!(
                "core-sync-tolino-unknown-entries",
                count = state.unknown
            ));
        }
        Ok(DeviceState {
            books: state.books,
            calibre: state.calibre,
            annotations: state.annotations,
            words: None,
            dict_languages: Vec::new(),
            collections: None,
            collections_new: false,
            fixed_collections: HashSet::new(),
            notes,
            write_notes: Vec::new(),
            unread_highlights: false,
            unread_books: state.shared,
            too_long: HashSet::new(),
            books_too_long: HashSet::new(),
        })
    }
}

/// True if nothing is at `path`, not even a symbolic link.
fn fs_entry_missing(path: &Path) -> bool {
    matches!(
        std::fs::symlink_metadata(path),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound
    )
}

/// The device state with the text and the note of each annotation under the clean text
/// rule, with their lines kept (`ryn_parse::clean::clean_lines`): a device can write a NUL,
/// a carriage return, or a character that hides letters into them.
///
/// A highlight whose text or note is longer than `ryn_device::MAX_ANNOTATION_TEXT` stays
/// on the device: the sync leaves it out with the note `core-sync-highlight-too-long`, so
/// that a crafted device file cannot fill the log and the disk. Its ID goes to
/// [`DeviceState::too_long`], and the key of its book to [`DeviceState::books_too_long`].
fn clean_texts(mut state: DeviceState) -> DeviceState {
    let (too_long, books_too_long) = (&mut state.too_long, &mut state.books_too_long);
    state.annotations.retain(|annotation| {
        let within = annotation.within_text_limit();
        if !within {
            too_long.insert(annotation.id.clone());
            books_too_long.insert(annotation.book_key());
        }
        within
    });
    if !state.too_long.is_empty() {
        state
            .notes
            .push(text!("core-sync-highlight-too-long").to_owned());
    }
    for annotation in &mut state.annotations {
        annotation.text = clean_lines(&annotation.text);
        annotation.note = annotation.note.as_deref().map(clean_lines);
    }
    state
}

/// The note of the review for a part of a Kobo that the sync leaves out: `unread` if its
/// table does not read, else its table takes no write.
fn left_out_note(part: ryn_kobo::schema::Part, unread: bool) -> &'static str {
    use ryn_kobo::schema::Part;
    match (part, unread) {
        (Part::Highlights, true) => text!("core-sync-highlights-left-out"),
        (Part::Ratings, true) => text!("core-sync-ratings-left-out"),
        (Part::Collections, true) => text!("core-sync-collections-left-out"),
        (Part::Words, true) => text!("core-sync-words-left-out"),
        (Part::Highlights, false) => text!("core-sync-highlights-not-written"),
        (Part::Ratings, false) => text!("core-sync-ratings-not-written"),
        (Part::ReadingValues, _) => text!("core-sync-reading-not-written"),
        (Part::Collections, false) => text!("core-sync-collections-not-written"),
        (Part::Words, false) => text!("core-sync-words-not-written"),
    }
}

fn unplaced_reason(reason: &str) -> String {
    text!("core-sync-no-place", reason = reason)
}

/// The shelf that the name of a collection or of a shelf means, in the form of
/// [`reading::check_shelf_name`]: two names of one shelf give the same text. A name that
/// cannot be a shelf keeps its clean text, and a name of only hidden characters gives none.
fn shelf_of_name(name: &str) -> Option<String> {
    let name = clean_value(name)?;
    Some(reading::check_shelf_name(&name).unwrap_or(name))
}

/// The shelves that the names of the collections or of the shelves of a book mean
/// ([`shelf_of_name`]).
fn shelves_of_names(names: &BTreeSet<String>) -> BTreeSet<String> {
    names
        .iter()
        .filter_map(|name| shelf_of_name(name))
        .collect()
}

/// The exact name on the device of the collection of each shelf ([`shelf_of_name`]), so a
/// book goes into the collection that is there, also if its name is in another Unicode
/// form. Of two names of one shelf, the name of the shelf itself wins, else the first in
/// order. A collection of `fixed` counts only if no other has the shelf.
fn names_of_collections(
    collections: &HashMap<String, BTreeSet<String>>,
    fixed: &HashSet<String>,
) -> HashMap<String, String> {
    let with_books: BTreeSet<&String> = collections.values().flatten().collect();
    let fixed: BTreeSet<&String> = fixed.iter().collect();
    let mut names: HashMap<String, String> = HashMap::new();
    for name in with_books {
        match shelf_of_name(name) {
            Some(shelf) if *name == shelf => {
                names.insert(shelf, name.clone());
            }
            Some(shelf) => {
                names.entry(shelf).or_insert_with(|| name.clone());
            }
            None => {}
        }
    }
    for name in fixed {
        if let Some(shelf) = shelf_of_name(name) {
            names.entry(shelf).or_insert_with(|| name.clone());
        }
    }
    names
}

/// True if `target` is later than `source`, when both are known.
fn later(target: Option<Timestamp>, source: Option<Timestamp>) -> bool {
    matches!((target, source), (Some(t), Some(s)) if t > s)
}

struct BookPlanner<'a> {
    /// What the plan reads from the library, read before the plan reads the device.
    snapshot: &'a LibrarySnapshot<'a>,
    device: &'a Ereader,
    direction: SyncDirection,
    skip_finished: bool,
    /// Counting only: no captures of highlight context.
    count_only: bool,
    now: Timestamp,
    rows: Vec<(SyncRow, Action)>,
    captures: Vec<StoredCapture>,
    notes: Vec<String>,
    left_out: Vec<LeftOutRow>,
    /// The highlights that come to the library without a place in the book: an Android
    /// Tolino gives no place, and the marked text is not in the book once.
    unplaced: usize,
    collections: Option<&'a HashMap<String, BTreeSet<String>>>,
    /// The name on the device of the collection of each shelf ([`names_of_collections`]),
    /// for Readwyn → Device.
    collection_names: HashMap<String, String>,
    /// The collections that Readwyn neither reads nor changes
    /// (`DeviceState::fixed_collections`).
    fixed_collections: &'a HashSet<String>,
    /// The shelves that `fixed_collections` mean ([`shelf_of_name`]).
    fixed_shelves: HashSet<String>,
    /// What the device lacks (`DeviceInfo::unavailable`).
    lacks: HashSet<DeviceFeature>,
    /// True if the highlights of the device did not read (`DeviceState::unread_highlights`).
    unread_highlights: bool,
    /// The books whose own highlights did not read (`DeviceState::unread_books`).
    unread_books: &'a HashSet<String>,
    /// The highlights of the device that stay out for their length (`DeviceState::too_long`).
    too_long: &'a HashSet<String>,
    /// The books of the highlights of `too_long` (`DeviceState::books_too_long`).
    books_too_long: &'a HashSet<String>,
    /// The books with a highlight on the device that the sync leaves out
    /// ([`SyncPreview::unread_highlights`]).
    books_unread: Vec<BookId>,
    /// The files of the books, and the files beside them on a Kindle, found through one
    /// read of each folder of the device for the whole plan: a read of the folder for each
    /// book made the plan of a large device quadratic in the number of books when the
    /// names on the device are in another Unicode form or letter case.
    finder: FileFinder,
    folders: FatFolders,
}

impl BookPlanner<'_> {
    fn push(
        &mut self,
        book: BookId,
        title: &str,
        item: SyncItem,
        target_newer: bool,
        action: Action,
    ) {
        let row = SyncRow {
            id: self.rows.len() as u32 + 1,
            book,
            book_title: title.to_owned(),
            item,
            target_newer,
            target_modified: None,
            moves_back: false,
            device_ahead: false,
        };
        self.rows.push((row, action));
    }

    /// Marks the last row as one whose target is newer: `target` is later than `source`,
    /// to the second ([`Timestamp`]). Progress compares the last-read times of the two
    /// sides, a rating the times of the ratings, and the time spent the time of the
    /// library's last time-read record (a session in the reader, or the device's last-read
    /// time of an earlier sync) with the device's last-read time (`DateLastRead` of a Kobo).
    fn mark_newer(&mut self, target: Option<Timestamp>, source: Option<Timestamp>) {
        if later(target, source)
            && let Some((row, _)) = self.rows.last_mut()
        {
            row.target_newer = true;
            row.target_modified = target;
        }
    }

    /// Leaves out a highlight of `book`, whose file on the device has the device key
    /// `device_path`.
    fn leave_out_highlight(
        &mut self,
        (book, device_path): (BookId, &str),
        title: &str,
        text: &str,
        reason: &str,
    ) {
        self.left_out.push(LeftOutRow {
            kind: LeftOutKind::Highlight,
            book: Some(book),
            book_title: title.to_owned(),
            text: Some(text.to_owned()),
            reason: unplaced_reason(reason),
            device_path: Some(device_path.to_owned()),
        });
    }

    fn plan(
        &mut self,
        book: BookId,
        device_book: &DeviceBook,
        on_device: &[&DeviceAnnotation],
    ) -> ApiResult<()> {
        let snapshot = self.snapshot;
        // The snapshot has each matched book: a book that is not there was removed.
        let known = snapshot
            .books
            .get(&book)
            .ok_or_else(|| ApiError::not_found(text!("core-book-gone")))?;
        let detail = &known.detail;
        let device_key = device_book.key();
        let state = &known.state;
        let library = Side {
            highlights: library_highlights(&detail.annotations),
            unread_highlights: false,
            reading: library_reading(state),
        };
        let unread_book = self.unread_books.contains(&device_key);
        let device = Side {
            highlights: device_highlights(on_device),
            unread_highlights: self.unread_highlights || unread_book,
            reading: device_reading(device_book, self.direction == SyncDirection::ToDevice),
        };
        if device.unread_highlights || self.books_too_long.contains(&device_key) {
            self.books_unread.push(book);
        }
        let mut changes = match self.direction {
            SyncDirection::FromDevice => plan::plan_book(&device, &library),
            SyncDirection::ToDevice => plan::plan_book(&library, &device),
        };
        // What the device lacks has no rows.
        let to_device = self.direction == SyncDirection::ToDevice;
        let lacks = |feature| self.lacks.contains(&feature);
        // A device that takes no reading values (a Kobo whose database Readwyn does not
        // know) has no rows of them to it.
        let takes_reading = !(to_device && lacks(DeviceFeature::ReadingToDevice));
        // A device whose highlights only grow (`notes.txt` of an Android Tolino) only adds
        // to the library: a highlight that the library has keeps its note, its colour, its
        // text, and its time, also after a saved change on the device, and a highlight that
        // the device no longer has stays in the library. A deletion on the device never
        // comes to the library: the entry stays in the file.
        let adds_only = !to_device && lacks(DeviceFeature::HighlightDeletions);
        changes.retain(|c| match c {
            Change::Add { id } | Change::OnlyOnTarget { id } if self.too_long.contains(id) => false,
            Change::Progress { .. } if lacks(DeviceFeature::Progress) => false,
            Change::Update { .. } | Change::Date { .. } | Change::OnlyOnTarget { .. }
                if adds_only =>
            {
                false
            }
            Change::Status { .. } => takes_reading && !lacks(DeviceFeature::Status),
            Change::Rating { .. } => takes_reading && !lacks(DeviceFeature::Rating),
            Change::TimeSpent { .. } => takes_reading && !lacks(DeviceFeature::TimeSpent),
            Change::Progress { .. } if to_device => !lacks(DeviceFeature::ProgressToDevice),
            Change::Add { .. }
            | Change::Update { .. }
            | Change::Date { .. }
            | Change::OnlyOnTarget { .. }
                if to_device =>
            {
                !lacks(DeviceFeature::HighlightsToDevice)
            }
            _ => true,
        });
        // The highlights of the other books of the device read, so the review names the book.
        if unread_book && !to_device {
            self.left_out.push(LeftOutRow {
                kind: LeftOutKind::Book,
                book: Some(book),
                book_title: detail.row.title.clone(),
                text: None,
                reason: text!("core-sync-highlights-left-out").to_owned(),
                device_path: Some(device_key.clone()),
            });
        }
        // A Kindle takes progress only for a book with a file of the Kindle's own form.
        if to_device
            && let Ereader::Kindle(kindle) = self.device
            && changes.iter().any(|c| matches!(c, Change::Progress { .. }))
            && let Err(reason) =
                kindle.progress_target_with(&device_book.path, &mut self.finder, &self.folders)
        {
            changes.retain(|c| !matches!(c, Change::Progress { .. }));
            self.left_out.push(LeftOutRow {
                kind: LeftOutKind::Book,
                book: Some(book),
                book_title: detail.row.title.clone(),
                text: None,
                reason: text!("core-sync-progress-stays", reason = reason.as_str()),
                device_path: Some(device_key.clone()),
            });
        }
        // "Keep finished books": a book that the library shows as finished keeps its
        // reading data when it is opened again on the device.
        if self.direction == SyncDirection::FromDevice
            && self.skip_finished
            && state
                .percent_read
                .map_or(state.status == Some(ReadingStatus::Read), |p| p >= 100.0)
        {
            changes.retain(|c| {
                !matches!(
                    c,
                    Change::Status { .. } | Change::Progress { .. } | Change::TimeSpent { .. }
                )
            });
        }
        let title = detail.row.title.clone();
        let pages = detail.page_count;
        let by_id: HashMap<&str, &Annotation> = detail
            .annotations
            .iter()
            .map(|a| (a.id.as_str(), a))
            .collect();
        let device_by_id: HashMap<&str, &DeviceAnnotation> =
            on_device.iter().map(|a| (a.id.as_str(), *a)).collect();
        // The library file of the version of the book on the device (case 1), else the
        // reading EPUB, whose chapters are then found by their text (case 2).
        // A book file that the disk cannot read stops the plan with the fault: the plan never
        // takes another file of the library.
        let device_version = match self.device {
            Ereader::Kobo(kobo) => kobo
                .book_version_checked_with(device_book, &mut self.finder)
                .map_err(device_error)?,
            Ereader::Kindle(_) | Ereader::Tolino(_) => None,
        };
        let epub = library_file(detail, device_version.as_deref())?;
        let group: Vec<String> = detail
            .file_group_hashes()
            .into_iter()
            .map(str::to_owned)
            .collect();
        let group: Vec<&str> = group.iter().map(String::as_str).collect();

        // Captures (context, footnotes, page, anchor) of the device highlights that come
        // to the library, and of stored ones without a complete capture, so a later sync
        // completes a highlight that an earlier sync could not place. The sync opens the
        // book file once for all of them.
        let mut captured: HashMap<String, AnnotationCapture> = HashMap::new();
        // The text of a highlight as the library's EPUB has it, where the device's text
        // differs in its spaces (a highlight from `My Clippings.txt`).
        let mut library_texts: HashMap<String, String> = HashMap::new();
        if self.direction == SyncDirection::FromDevice && !self.count_only {
            let stored = &known.captures;
            let complete = |id: &str| stored.get(id).is_some_and(|c| c.location.is_some());
            // A stored highlight whose words changed on the device is captured again for
            // its new words.
            let wanted: Vec<&DeviceAnnotation> = on_device
                .iter()
                .copied()
                .filter(|a| {
                    !complete(&a.id) || by_id.get(a.id.as_str()).is_some_and(|c| new_words(c, a))
                })
                .collect();
            if !wanted.is_empty() {
                let library_epub = epub.map(|f| (f.path.as_path(), f.content_hash.as_str()));
                captured = match self.device {
                    // A book file that the disk cannot read stops the plan with the fault: a
                    // highlight never comes without its anchor.
                    Ereader::Kobo(kobo) => kobo
                        .capture_checked_with(&wanted, library_epub, &mut self.finder)
                        .map_err(device_error)?,
                    Ereader::Kindle(kindle) => {
                        let (captures, texts) = kindle_capture(
                            kindle,
                            device_book,
                            &wanted,
                            library_epub,
                            (&by_id, &group),
                            &mut self.finder,
                        )?;
                        library_texts = texts;
                        captures
                    }
                    Ereader::Tolino(_) => {
                        let (captures, texts) = tolino_capture(&wanted, library_epub)?;
                        library_texts = texts;
                        captures
                    }
                }
                .into_iter()
                .map(|(id, c)| {
                    let capture = AnnotationCapture {
                        context: Some(c.context),
                        anchor: c.anchor,
                        location: c.location,
                    };
                    (id, capture)
                })
                .collect();
            }
            // Stored highlights that the sync does not change get their capture now.
            let changed: HashSet<&str> = changes
                .iter()
                .filter_map(|c| match c {
                    Change::Add { id } | Change::Update { id, .. } => Some(id.as_str()),
                    _ => None,
                })
                .collect();
            for (id, capture) in &captured {
                if let Some(current) = by_id.get(id.as_str())
                    && !changed.contains(id.as_str())
                {
                    self.captures.push(StoredCapture {
                        book,
                        id: current.id.clone(),
                        position: device_by_id[id.as_str()].position.clone(),
                        capture: capture.clone(),
                        text: library_texts.get(id).cloned(),
                    });
                }
            }
        }

        let mut placer = None;
        let mut placer_error: Option<String> = None;
        // The library highlights that go to the device: the placer works out their
        // places in the book on the device at once.
        let to_place: Vec<&Annotation> = if to_device {
            changes
                .iter()
                .filter_map(|c| match c {
                    Change::Add { id } => by_id.get(id.as_str()).copied(),
                    _ => None,
                })
                .collect()
        } else {
            Vec::new()
        };
        let values = BookChange {
            content_id: device_book.content_id.clone(),
            ..BookChange::default()
        };
        let device_time = device_book.last_read.unwrap_or(self.now);
        for change in changes {
            match (self.direction, change) {
                (SyncDirection::FromDevice, Change::Add { id }) => {
                    if matches!(self.device, Ereader::Tolino(_))
                        && !self.count_only
                        && !captured.contains_key(&id)
                    {
                        self.unplaced += 1;
                    }
                    let mut annotation = device_by_id[id.as_str()].clone();
                    if let Some(text) = library_texts.get(&id) {
                        annotation.text = text.clone();
                    }
                    let annotation = &annotation;
                    self.push(
                        book,
                        &title,
                        SyncItem::AddHighlight {
                            text: annotation.text.clone(),
                            version: version(
                                &annotation.note,
                                annotation.color.unwrap_or_default(),
                            ),
                        },
                        false,
                        Action::AddToLibrary {
                            annotation: annotation.clone(),
                            capture: captured.get(&id).cloned(),
                        },
                    );
                }
                (SyncDirection::FromDevice, Change::Update { id, target_newer }) => {
                    let current = by_id[id.as_str()];
                    // A device highlight without a colour that the library has (every
                    // highlight of a device without colours) keeps the library's colour.
                    let mut annotation = device_by_id[id.as_str()].clone();
                    if annotation.color.is_none() {
                        annotation.color = Some(current.color);
                    }
                    annotation.note = note_as_written(&current.note, &annotation.note);
                    if let Some(text) = library_texts.get(&id) {
                        annotation.text = text.clone();
                    }
                    let annotation = &annotation;
                    let new_words = new_words(current, annotation);
                    self.push(
                        book,
                        &title,
                        SyncItem::UpdateHighlight {
                            // The new words of a highlight that the reader extended.
                            text: if new_words {
                                annotation.text.clone()
                            } else {
                                current.text.clone()
                            },
                            from: version(&current.note, current.color),
                            to: version(&annotation.note, annotation.color.unwrap_or_default()),
                            new_words,
                        },
                        target_newer,
                        Action::UpdateInLibrary {
                            annotation: annotation.clone(),
                            capture: captured.get(&id).cloned(),
                        },
                    );
                }
                (SyncDirection::FromDevice, Change::OnlyOnTarget { id }) => {
                    let current = by_id[id.as_str()];
                    self.push(
                        book,
                        &title,
                        SyncItem::TargetOnlyHighlight {
                            text: current.text.clone(),
                            version: version(&current.note, current.color),
                        },
                        false,
                        Action::RemoveFromLibrary { id },
                    );
                }
                (SyncDirection::ToDevice, Change::Add { id }) => {
                    let annotation = by_id[id.as_str()];
                    if let Some(reason) = placer_error.clone() {
                        self.leave_out_highlight(
                            (book, &device_key),
                            &title,
                            &annotation.text,
                            &reason,
                        );
                        continue;
                    }
                    if placer.is_none() {
                        let opened = match (epub, self.device) {
                            (None, _) => Err(text!("core-sync-no-epub").to_owned()),
                            (Some(epub), Ereader::Kobo(kobo)) => {
                                ryn_kobo::position::Placer::open_with(
                                    kobo,
                                    device_book,
                                    (epub.path.as_path(), group.as_slice()),
                                    &mut self.finder,
                                )
                            }
                            (Some(_), Ereader::Kindle(_)) => {
                                Err(text!("core-sync-no-highlights-kindle").to_owned())
                            }
                            // An Android Tolino lacks highlights to the device: the plan has
                            // no row of them (`crate::tolino::unavailable`).
                            (Some(_), Ereader::Tolino(_)) => {
                                Err(text!("core-tolino-lacks-highlights-to-device").to_owned())
                            }
                        };
                        match opened {
                            Ok(mut opened) => {
                                opened.prepare(&to_place);
                                placer = Some(opened);
                            }
                            Err(reason) => {
                                self.notes.push(text!(
                                    "core-sync-highlights-cannot-go",
                                    title = title.as_str(),
                                    reason = reason.as_str()
                                ));
                                self.leave_out_highlight(
                                    (book, &device_key),
                                    &title,
                                    &annotation.text,
                                    &reason,
                                );
                                placer_error = Some(reason);
                                placer = None;
                            }
                        }
                    }
                    let Some(placer) = placer.as_mut() else {
                        continue;
                    };
                    match placer.bookmark(annotation) {
                        Ok(row) => self.push(
                            book,
                            &title,
                            SyncItem::AddHighlight {
                                text: annotation.text.clone(),
                                version: version(&annotation.note, annotation.color),
                            },
                            false,
                            Action::Insert(row),
                        ),
                        Err(reason) => {
                            self.notes
                                .push(format!("{title}: “{}”: {reason}", annotation.text));
                            self.leave_out_highlight(
                                (book, &device_key),
                                &title,
                                &annotation.text,
                                &reason,
                            );
                        }
                    }
                }
                (SyncDirection::ToDevice, Change::Update { id, target_newer }) => {
                    let annotation = by_id[id.as_str()];
                    let on_device = device_by_id[id.as_str()];
                    let color = annotation.color;
                    let device_note = note_as_written(&annotation.note, &on_device.note);
                    self.push(
                        book,
                        &title,
                        SyncItem::UpdateHighlight {
                            text: annotation.text.clone(),
                            from: version(&device_note, on_device.color.unwrap_or_default()),
                            to: version(&annotation.note, color),
                            new_words: false,
                        },
                        target_newer,
                        Action::UpdateOnDevice {
                            only_note: ryn_api::keeps_note(&on_device.note, &annotation.note, true),
                            change: BookmarkChange {
                                id,
                                note: NoteChange::Set(
                                    annotation.note.clone().filter(|n| !n.trim().is_empty()),
                                ),
                                color,
                                modified: annotation.modified.or(annotation.created),
                            },
                        },
                    );
                }
                // The Kobo changes `DateModified` only with the note or the colour, which
                // an update carries. A date-only difference is no change of the highlight:
                // the library keeps its date.
                (SyncDirection::FromDevice, Change::Date { .. }) => {}
                (SyncDirection::ToDevice, Change::Date { id }) => {
                    let annotation = by_id[id.as_str()];
                    let on_device = device_by_id[id.as_str()];
                    let Some(date) = annotation.modified.or(annotation.created) else {
                        continue;
                    };
                    self.push(
                        book,
                        &title,
                        SyncItem::UpdateHighlightDate {
                            text: annotation.text.clone(),
                            from: on_device.modified,
                            to: date,
                        },
                        false,
                        Action::UpdateOnDevice {
                            only_note: false,
                            change: BookmarkChange {
                                id,
                                note: NoteChange::Keep,
                                color: on_device.color.unwrap_or_default(),
                                modified: Some(date),
                            },
                        },
                    );
                }
                (SyncDirection::ToDevice, Change::OnlyOnTarget { id }) => {
                    let on_device = device_by_id[id.as_str()];
                    self.push(
                        book,
                        &title,
                        SyncItem::TargetOnlyHighlight {
                            text: on_device.text.clone(),
                            version: version(&on_device.note, on_device.color.unwrap_or_default()),
                        },
                        false,
                        Action::DeleteOnDevice(id),
                    );
                }
                (direction, Change::Status { from, to }) => {
                    // The library side names its own status: "To read" → "Reading".
                    let item = match direction {
                        SyncDirection::FromDevice => SyncItem::Field {
                            field: SyncField::Status,
                            from: state.status.map(|s| s.label().to_owned()),
                            to: library_status_label(to).to_owned(),
                        },
                        SyncDirection::ToDevice => SyncItem::Field {
                            field: SyncField::Status,
                            from: from.map(|s| state_label(s).to_owned()),
                            to: state_label(to).to_owned(),
                        },
                    };
                    let action = match direction {
                        SyncDirection::FromDevice => Action::LibraryStatus {
                            state: to,
                            at: device_time,
                            was: state.status,
                        },
                        SyncDirection::ToDevice => Action::DeviceValues(BookChange {
                            read_status: Some(to.to_device()),
                            ..values.clone()
                        }),
                    };
                    self.push(book, &title, item, false, action);
                }
                (direction, Change::Progress { from, to }) => {
                    // Device → Readwyn goes from the library to the device; Readwyn →
                    // Device the other way.
                    let device_ahead = match direction {
                        SyncDirection::FromDevice => from.is_none_or(|f| f.percent < to.percent),
                        SyncDirection::ToDevice => from.is_some_and(|f| f.percent > to.percent),
                    };
                    let (from_label, to_label) = progress_labels(from, to, pages);
                    let moves_back = direction == SyncDirection::ToDevice && device_ahead;
                    let item = SyncItem::Field {
                        field: SyncField::Progress,
                        from: from_label,
                        to: to_label,
                    };
                    let action = match direction {
                        SyncDirection::FromDevice => Action::LibraryProgress {
                            percent: to.percent,
                            at: to.last_read.unwrap_or(self.now),
                            rest_estimate: device_book.rest_estimate_seconds,
                            was: (state.percent_read, state.last_read),
                        },
                        SyncDirection::ToDevice => Action::DeviceValues(BookChange {
                            progress: Some((to.percent, to.last_read)),
                            ..values.clone()
                        }),
                    };
                    self.push(book, &title, item, false, action);
                    self.mark_newer(from.and_then(|f| f.last_read), to.last_read);
                    if let Some((row, _)) = self.rows.last_mut() {
                        row.moves_back = moves_back;
                        row.device_ahead = device_ahead;
                    }
                }
                (direction, Change::Rating { from, to }) => {
                    let item = SyncItem::Field {
                        field: SyncField::Rating,
                        from: from.map(rating_label),
                        to: rating_label(to),
                    };
                    let action = match direction {
                        SyncDirection::FromDevice => Action::LibraryRating {
                            quarters: plan::quarters(to),
                            at: device_book
                                .rating
                                .and_then(|(_, at)| at)
                                .or(device_book.last_read)
                                .unwrap_or(self.now),
                            was: state.rating,
                        },
                        SyncDirection::ToDevice => Action::DeviceValues(BookChange {
                            rating: Some(to),
                            ..values.clone()
                        }),
                    };
                    self.push(book, &title, item, false, action);
                    let device_at = device_book.rating.and_then(|(_, at)| at);
                    match direction {
                        SyncDirection::FromDevice => self.mark_newer(state.rating_at, device_at),
                        SyncDirection::ToDevice => self.mark_newer(device_at, state.rating_at),
                    }
                }
                (direction, Change::TimeSpent { from, to }) => {
                    // As progress: the device is ahead if it has more time read.
                    let device_ahead = match direction {
                        SyncDirection::FromDevice => from.is_none_or(|f| f < to),
                        SyncDirection::ToDevice => from.is_some_and(|f| f > to),
                    };
                    let (from_label, to_label) = time_labels(from, to);
                    let moves_back = direction == SyncDirection::ToDevice && device_ahead;
                    let item = SyncItem::Field {
                        field: SyncField::TimeSpent,
                        from: from_label,
                        to: to_label,
                    };
                    let action = match direction {
                        SyncDirection::FromDevice => Action::LibraryTimeSpent {
                            seconds: to,
                            at: device_time,
                            was: state.time_spent,
                        },
                        SyncDirection::ToDevice => Action::DeviceValues(BookChange {
                            time_spent_seconds: Some(to),
                            ..values.clone()
                        }),
                    };
                    self.push(book, &title, item, false, action);
                    // As progress: the library's time read changed at its last record,
                    // the device's at its last read.
                    match direction {
                        SyncDirection::FromDevice => {
                            self.mark_newer(state.time_spent_at, device_book.last_read)
                        }
                        SyncDirection::ToDevice => {
                            self.mark_newer(device_book.last_read, state.time_spent_at)
                        }
                    }
                    if let Some((row, _)) = self.rows.last_mut() {
                        row.moves_back = moves_back;
                        row.device_ahead = device_ahead;
                    }
                }
            }
        }
        self.plan_shelves(book, &title, device_book, &state.shelves);
        Ok(())
    }

    /// True if the sync leaves out a change of the collection or the shelf `name` of the
    /// target: the collection has a form in the Kindle's file that Readwyn neither reads nor
    /// changes. Device → Readwyn does not know its books, so a book stays on the shelf. The
    /// review gets the note `kindle-collection-form` once, and the rest of the sync goes
    /// on.
    fn leaves_out_collection(&mut self, name: &str) -> bool {
        let fixed = match self.direction {
            SyncDirection::FromDevice => {
                shelf_of_name(name).is_some_and(|shelf| self.fixed_shelves.contains(&shelf))
            }
            SyncDirection::ToDevice => self.fixed_collections.contains(name.trim()),
        };
        if !fixed {
            return false;
        }
        let note = ryn_kindle::collections::form_note();
        if !self.notes.iter().any(|n| n == note) {
            self.notes.push(note.to_owned());
        }
        true
    }

    /// True if the device is a Kobo that keeps the collection `name` for itself: Readwyn
    /// neither reads nor writes it (`ryn_kobo::collections::is_system_collection`).
    fn device_keeps_collection(&self, name: &str) -> bool {
        matches!(self.device, Ereader::Kobo(_)) && ryn_kobo::collections::is_system_collection(name)
    }

    /// The shelf rows of `book`. A library shelf is a collection of the same name on the Kobo
    /// or the classic Kindle: a shelf that only the source has goes to the target
    /// ([`SyncItem::AddShelf`]), and a shelf that only the target has follows the merge option
    /// ([`SyncItem::TargetOnlyShelf`]).
    fn plan_shelves(
        &mut self,
        book: BookId,
        title: &str,
        device_book: &DeviceBook,
        library_shelves: &[String],
    ) {
        let Some(collections) = self.collections else {
            return;
        };
        if self.direction == SyncDirection::ToDevice
            && self.lacks.contains(&DeviceFeature::CollectionsToDevice)
        {
            return;
        }
        if device_book.content_id.is_empty() {
            return;
        }
        let empty = BTreeSet::new();
        let on_device = collections.get(&device_book.content_id).unwrap_or(&empty);
        let in_library: BTreeSet<String> = library_shelves.iter().cloned().collect();
        // The two sides compare by the shelf that each name means. Readwyn → Device
        // keeps the names of the device as they are, so it changes the exact collection.
        let (source, target) = match self.direction {
            SyncDirection::FromDevice => (on_device, &in_library),
            SyncDirection::ToDevice => (&in_library, on_device),
        };
        let source_shelves = shelves_of_names(source);
        let target_shelves = shelves_of_names(target);
        let member = |shelf: &str| Membership {
            collection: shelf.to_owned(),
            content_id: device_book.content_id.clone(),
        };
        for shelf in source_shelves.difference(&target_shelves) {
            // A device collection whose name cannot be a library shelf (blank, longer
            // than `reading::MAX_SHELF_NAME`, or a status) stays out of the review: the
            // apply would refuse it and fail the whole sync.
            if self.direction == SyncDirection::FromDevice
                && reading::check_shelf_name(shelf).is_err()
            {
                continue;
            }
            let collection = self.collection_names.get(shelf).unwrap_or(shelf).clone();
            // Device → Readwyn: another collection of this name did read, and has the book.
            if self.direction == SyncDirection::ToDevice && self.leaves_out_collection(&collection)
            {
                continue;
            }
            // Such a shelf stays in Readwyn, with the reason.
            if self.direction == SyncDirection::ToDevice && self.device_keeps_collection(shelf) {
                self.left_out.push(LeftOutRow {
                    kind: LeftOutKind::Shelf,
                    book: Some(book),
                    book_title: title.to_owned(),
                    text: Some(shelf.clone()),
                    reason: ryn_kobo::collections::system_collection_reason(shelf),
                    device_path: None,
                });
                continue;
            }
            let action = match self.direction {
                SyncDirection::FromDevice => Action::LibraryShelf {
                    shelf: shelf.clone(),
                    on: true,
                },
                SyncDirection::ToDevice => Action::CollectionAdd(member(&collection)),
            };
            let item = SyncItem::AddShelf {
                shelf: shelf.clone(),
            };
            self.push(book, title, item, false, action);
        }
        for shelf in target {
            if shelf_of_name(shelf).is_some_and(|shelf| source_shelves.contains(&shelf)) {
                continue;
            }
            if self.leaves_out_collection(shelf) {
                continue;
            }
            // The Kobo cannot tell which books such a shelf has, so the book stays on it.
            if self.direction == SyncDirection::FromDevice && self.device_keeps_collection(shelf) {
                continue;
            }
            let action = match self.direction {
                SyncDirection::FromDevice => Action::LibraryShelf {
                    shelf: shelf.clone(),
                    on: false,
                },
                SyncDirection::ToDevice => Action::CollectionRemove(member(shelf)),
            };
            // The review shows the name of a collection under the clean text rule.
            let item = SyncItem::TargetOnlyShelf {
                shelf: clean_text(shelf),
            };
            self.push(book, title, item, false, action);
        }
    }
}

/// The captures of the highlights of one book on a Kindle: from the book's MOBI text, and
/// for a highlight from `My Clippings.txt`, from its text in the library's EPUB. Such a
/// highlight also gets its text as the library's EPUB has it, in the second map. The file of
/// the book is found through `finder` (`BookPlanner::finder`). `stored` holds the highlights
/// of the library by ID, and `group` the content hashes of the files of the book: a stored
/// highlight with new words keeps its place ([`earlier_places`]).
fn kindle_capture(
    kindle: &ryn_kindle::KindleDevice,
    device_book: &DeviceBook,
    wanted: &[&DeviceAnnotation],
    library_epub: Option<(&Path, &str)>,
    (stored, group): (&HashMap<&str, &Annotation>, &[&str]),
    finder: &mut FileFinder,
) -> ApiResult<(
    HashMap<String, ryn_device::Capture>,
    HashMap<String, String>,
)> {
    // A fault of the disk of the Mac at the read of the library's EPUB stops the plan with
    // its message: a highlight never comes without its anchor.
    let library = match library_epub {
        Some((path, hash)) => match BookText::open(path) {
            Ok(text) => Some((text, hash)),
            Err(ryn_formats::FormatError::Io(e)) => return Err(ryn_api::fault::io_error(path, &e)),
            Err(_) => None,
        },
        None => None,
    };
    let library = library.as_ref().map(|(text, hash)| (text, *hash));
    let (clipped, positioned): (Vec<&DeviceAnnotation>, Vec<&DeviceAnnotation>) =
        wanted.iter().partition(|a| {
            a.position
                .starts_with(ryn_kindle::clippings::LOCATION_PREFIX)
        });
    let mut captures = HashMap::new();
    let mut texts = HashMap::new();
    if let (Some((library, hash)), false) = (library, clipped.is_empty()) {
        let earlier = earlier_places(library, &clipped, stored, group);
        let found = ryn_kindle::capture::capture_by_text_near(library, hash, &clipped, &earlier);
        for (id, (capture, text)) in found {
            captures.insert(id.clone(), capture);
            texts.insert(id, text);
        }
    }
    // A book that the disk cannot read stops the plan with the fault.
    let text = if positioned.is_empty() {
        None
    } else {
        match kindle.find_book_file(device_book, finder) {
            Some(file) => {
                ryn_kindle::capture::KindleText::open_checked(&file).map_err(device_error)?
            }
            None => None,
        }
    };
    if let Some(text) = text {
        // Each section of the book is matched with a library chapter once, not once for
        // each annotation: a book with many highlights stays fast.
        captures.extend(ryn_kindle::capture::captures(&text, library, &positioned));
    }
    Ok((captures, texts))
}

/// The places in the library's EPUB of the stored words of the highlights `wanted`, by ID:
/// the chapter and the range in its canonical text. A highlight that the library has without
/// an anchor, or whose stored words are not at it, has none.
fn earlier_places<'a>(
    library: &BookText,
    wanted: &[&'a DeviceAnnotation],
    stored: &HashMap<&str, &'a Annotation>,
    group: &[&str],
) -> HashMap<&'a str, (&'a str, std::ops::Range<usize>)> {
    let place = |a: &&'a DeviceAnnotation| {
        let current = stored.get(a.id.as_str())?;
        let anchor = current.anchor.as_ref()?;
        let chapter = library.chapter(&anchor.chapter)?;
        let placed = ryn_formats::place_in_group(chapter, group, anchor, &current.text);
        Some((a.id.as_str(), (anchor.chapter.as_str(), placed.range()?)))
    };
    wanted.iter().filter_map(place).collect()
}

/// The captures of highlights from `notes.txt` of an Android Tolino, each with the
/// highlight text as the library's EPUB has it. The entry has no place that the library can
/// use: the page of the device depends on its font settings. So a highlight is found by its
/// marked text in the library's EPUB, with whitespace ignored and in NFC
/// ([`ryn_kindle::capture::capture_by_text`]). A text that the EPUB has once gets its
/// anchor, its context, and the page of the library; a text that it has more than once, or
/// not at all, gets none: the highlight comes without a place, and the review says so
/// (`core-sync-tolino-no-place`).
fn tolino_capture(
    wanted: &[&DeviceAnnotation],
    library_epub: Option<(&Path, &str)>,
) -> ApiResult<(
    HashMap<String, ryn_device::Capture>,
    HashMap<String, String>,
)> {
    let Some((path, hash)) = library_epub else {
        return Ok((HashMap::new(), HashMap::new()));
    };
    // A fault of the disk of the Mac at the read of the library's EPUB stops the plan with
    // its message: a highlight never comes without its anchor because of a fault.
    let library = match BookText::open(path) {
        Ok(text) => text,
        Err(ryn_formats::FormatError::Io(e)) => return Err(ryn_api::fault::io_error(path, &e)),
        Err(_) => return Ok((HashMap::new(), HashMap::new())),
    };
    let mut captures = HashMap::new();
    let mut texts = HashMap::new();
    for (id, (capture, text)) in ryn_kindle::capture::capture_by_text(&library, hash, wanted) {
        captures.insert(id.clone(), capture);
        texts.insert(id, text);
    }
    Ok((captures, texts))
}

/// The place of a device highlight in the library EPUB, at the anchor that the capture
/// found: the title of the entry of the table of contents there, the index of the chapter,
/// and the share of the chapter before the anchor, as a highlight made in the reader gets
/// them. So the Notebook, the Highlights tab, "Copy all", and "Export" show the highlight
/// under the title of its own chapter, and a highlight from `My Clippings.txt` shows in
/// reading order, not in the order of the clippings.
#[derive(Debug, Clone)]
struct AnchorPlace {
    title: Option<String>,
    chapter_index: u32,
    chapter_progress: f32,
}

impl AnchorPlace {
    /// The chapter index and the progress of a highlight: the ones of its place in the
    /// library EPUB, else its own. The library orders the highlights of a book by them
    /// (reading order). The own index is a number in the file of the device: a file with a
    /// title page that the library EPUB lacks counts one chapter more.
    fn chapter(
        place: Option<&AnchorPlace>,
        index: Option<u32>,
        progress: f32,
    ) -> (Option<u32>, f32) {
        match place {
            Some(place) => (Some(place.chapter_index), place.chapter_progress),
            None => (index, progress),
        }
    }
}

/// The places of device highlights, by book and highlight ID.
type Places = HashMap<(BookId, String), AnchorPlace>;

impl DeviceSync<'_> {
    /// The places of the device highlights that have an anchor in the library EPUB. They give
    /// the chapter index, and the title of the chapter for a highlight without one (a Kindle
    /// gives no title). A book without an EPUB, whose EPUB is gone,
    /// or whose EPUB is damaged, gives no places. A fault of the disk or of the network at
    /// the open of the EPUB is the error: the sync never saves the highlights without their
    /// chapter.
    fn anchor_places(
        &self,
        library: &LibraryId,
        chosen: &[&(SyncRow, Action)],
        captures: &[StoredCapture],
    ) -> ApiResult<Places> {
        let mut wanted: Vec<(BookId, &str, &ryn_api::AnnotationAnchor)> = Vec::new();
        for (row, action) in chosen {
            if let Action::AddToLibrary {
                annotation,
                capture,
            }
            | Action::UpdateInLibrary {
                annotation,
                capture,
            } = action
                && let Some(anchor) = capture.as_ref().and_then(|c| c.anchor.as_ref())
            {
                wanted.push((row.book, annotation.id.as_str(), anchor));
            }
        }
        for capture in captures {
            if let Some(anchor) = &capture.capture.anchor {
                wanted.push((capture.book, capture.id.as_str(), anchor));
            }
        }
        // One book is open at a time: a first sync can bring highlights of hundreds of books.
        wanted.sort_by_key(|(book, _, _)| *book);
        let mut open: Option<(BookId, _)> = None;
        let mut places = Places::new();
        for (book, id, anchor) in wanted {
            if open.as_ref().is_none_or(|(of, _)| *of != book) {
                drop(open.take());
                let doc = match self.host.open_doc(library, book) {
                    Ok((doc, _)) => Some(doc),
                    // A file of the library that is gone is no fault of a read: the book
                    // has no EPUB to place the highlights in.
                    Err(error)
                        if matches!(
                            error.kind,
                            ryn_api::ErrorKind::Io | ryn_api::ErrorKind::Network
                        ) && error.message != ryn_api::fault::Fault::FileGone.message() =>
                    {
                        return Err(error);
                    }
                    Err(_) => None,
                };
                open = Some((book, doc));
            }
            let Some((_, Some(doc))) = &open else {
                continue;
            };
            let doc = doc.lock();
            let Some(index) = doc.chapter_index(&anchor.chapter) else {
                continue;
            };
            let length = doc.chapter_text(index).map_or(0, |chapter| chapter.len());
            places.insert(
                (book, id.to_owned()),
                AnchorPlace {
                    title: doc.chapter_title(index, anchor.start),
                    chapter_index: index as u32,
                    chapter_progress: anchor.start as f32 / length.max(1) as f32,
                },
            );
        }
        Ok(places)
    }

    /// The mounted e-reader at `mount`: a device under the mount root, or a copy of a
    /// device that another Mac uploaded to the server (a folder with the device's files).
    pub(crate) fn ereader_at(&self, mount: &Path) -> ApiResult<Ereader> {
        if self.is_mtp_mirror(mount) {
            // The mirror of a device that left, or that Readwyn cannot read now, is no
            // e-reader (`crate::mtp`). A background server reads the mirror that the app
            // gives it.
            if self.holds_mtp_mirror(mount)
                && !self.mtp_ereaders().iter().any(|d| d.mount() == mount)
            {
                return Err(ryn_api::fault::Fault::DeviceGone.error());
            }
            return crate::ereader::at(&self.host.paths().mount_roots, mount)
                .map(crate::mtp::mtp_kindle);
        }
        self.host.open_access(mount);
        crate::ereader::at(&self.host.paths().mount_roots, mount)
    }

    /// Finishes each write to `device` that stopped in the middle (a kill, a power loss, an
    /// e-reader that left): its files go back as before that write, or, if every file was
    /// written, only the journal of the write goes (`ryn_device::journal::recover`).
    /// An error leaves the journal for the next try.
    pub(crate) fn finish_stopped_writes(&self, device: &Ereader) -> ApiResult<()> {
        let backups = self.host.paths().app_support.join("kobo-backups");
        ryn_device::journal::recover(&backups, device.mount()).map_err(device_error)
    }

    pub fn preview_sync(
        &self,
        library: &LibraryId,
        mount: &Path,
        direction: SyncDirection,
    ) -> ApiResult<SyncPreview> {
        let options = self.options_of_mount(mount)?;
        self.preview_sync_with(library, mount, direction, &options)
    }

    /// The options of the device at `mount`: its own, or the default options.
    pub fn options_of_mount(&self, mount: &Path) -> ApiResult<DeviceOptions> {
        let key = self.ereader_at(mount).ok().and_then(|d| d.key());
        match key {
            Some(key) => self.host.device_options_for(&key),
            None => self.host.device_options(),
        }
    }

    /// The change counts of both directions of a sync with the device at `mount`, with
    /// the device options of the Mac that the device is connected to. It writes nothing.
    pub fn sync_counts_with(
        &self,
        library: &LibraryId,
        mount: &Path,
        options: &DeviceOptions,
    ) -> ApiResult<SyncCounts> {
        self.on_device(mount, self.sync_counts_of(library, mount, options))
    }

    fn sync_counts_of(
        &self,
        library: &LibraryId,
        mount: &Path,
        options: &DeviceOptions,
    ) -> ApiResult<SyncCounts> {
        self.mtp_refresh(mount)?;
        let device = self.ereader_at(mount)?;
        let state = DeviceState::read(&device)?;
        let words = self.host.stored_words()?;
        let count = |direction| -> ApiResult<ChangeCount> {
            let input = BuildInput {
                library,
                state: &state,
                words: &words,
                direction,
                skip_finished: options.skip_finished_when_reopened,
                count_only: true,
                id: 0,
            };
            let (preview, _) = self.plan_sync(&device, &input)?;
            let changes: Vec<&SyncRow> = preview
                .rows
                .iter()
                .filter(|r| r.action(options.merge) != SyncAction::Keep)
                .collect();
            let books: HashSet<BookId> = changes.iter().map(|r| r.book).collect();
            Ok(ChangeCount {
                changes: changes.len() as u32,
                books: books.len() as u32,
            })
        };
        Ok(SyncCounts {
            from_device: count(SyncDirection::FromDevice)?,
            to_device: count(SyncDirection::ToDevice)?,
        })
    }

    /// The preview of a sync with the device at `mount`, with the device options of the
    /// Mac that the device is connected to.
    pub fn preview_sync_with(
        &self,
        library: &LibraryId,
        mount: &Path,
        direction: SyncDirection,
        options: &ryn_api::DeviceOptions,
    ) -> ApiResult<SyncPreview> {
        // An error of the e-reader names the fault that a probe of the e-reader finds
        // (`fault_probe::refine_device`).
        self.on_device(
            mount,
            self.preview_sync_of(library, mount, direction, options),
        )
    }

    fn preview_sync_of(
        &self,
        library: &LibraryId,
        mount: &Path,
        direction: SyncDirection,
        options: &ryn_api::DeviceOptions,
    ) -> ApiResult<SyncPreview> {
        // A preview waits for the apply of another sync: it reads the e-reader after that
        // write, and its plan replaces the plan of any other preview.
        let _turn = self.host.device_sync_fields().device_sync_turn.lock();
        self.mtp_refresh(mount)?;
        let device = self.ereader_at(mount)?;
        // A sync that stopped in the middle goes back first: the plan reads the e-reader
        // as before that sync.
        self.finish_stopped_writes(&device)?;
        // On an MTP device, the files that went back go to the device too.
        self.mtp_write_back(mount)?;
        let state = DeviceState::read(&device)?;
        let words = self.host.stored_words()?;
        let skip_finished = options.skip_finished_when_reopened;
        let id = self
            .host
            .device_sync_fields()
            .next_preview
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        // The plan reads the e-reader and parses the books without the library lock
        // (`Core::plan_sync`).
        let input = BuildInput {
            library,
            state: &state,
            words: &words,
            direction,
            skip_finished,
            count_only: false,
            id,
        };
        let (preview, pending) = self.plan_sync(&device, &input)?;
        // The last plan of each direction of one device and library: a plan of another
        // device or library, and the earlier plan of this direction, go.
        let mut kept = self.host.device_sync_fields().pending_sync.lock();
        kept.retain(|p| {
            p.direction != direction && &p.library == library && p.same_device(&pending)
        });
        kept.push(PendingSync {
            library: library.clone(),
            ..pending
        });
        Ok(preview)
    }

    pub fn apply_sync(
        &self,
        library: &LibraryId,
        preview: u64,
        choices: &SyncChoices,
    ) -> ApiResult<SyncReport> {
        // One sync writes at a time. The plan of a preview that came after this preview
        // replaced it: this apply is out of date.
        let _turn = self.host.device_sync_fields().device_sync_turn.lock();
        let mount = self
            .host
            .device_sync_fields()
            .pending_sync
            .lock()
            .iter()
            .find(|p| p.id == preview && &p.library == library)
            .map(|p| p.mount.clone());
        if let Some(mount) = &mount {
            self.mtp_refresh_stale(mount)?;
        }
        let report = self.apply_sync_in_turn(library, preview, choices);
        // On an MTP device, the changes of the mirror go to the device within the turn: a
        // preview that refreshes the mirror waits for them (`crate::mtp`).
        match mount {
            Some(mount) => self.after_device_write(&mount, report),
            None => report,
        }
    }

    /// `DeviceSync::apply_sync` while the caller holds the turn of the device syncs.
    fn apply_sync_in_turn(
        &self,
        library: &LibraryId,
        preview: u64,
        choices: &SyncChoices,
    ) -> ApiResult<SyncReport> {
        let mut pending = {
            let mut kept = self.host.device_sync_fields().pending_sync.lock();
            let Some(at) = kept
                .iter()
                .position(|p| p.id == preview && &p.library == library)
            else {
                return Err(ApiError::invalid(text!("core-sync-out-of-date")));
            };
            let pending = kept.swap_remove(at);
            // An apply changes the device: the plan of the other direction is out of date.
            kept.clear();
            pending
        };
        let device = self.ereader_at(&pending.mount)?;
        // An ID file that the disk cannot read is a fault of the e-reader, not another
        // e-reader.
        let now = device.device_id_checked()?;
        if now != pending.device_id {
            // An ID that the plan read and the e-reader no longer gives: the e-reader left
            // or cannot read its files; the probe of the call finds which.
            if now.is_none() {
                return Err(ryn_api::fault::Fault::DeviceGone.error());
            }
            return Err(ApiError::invalid(text!("core-sync-other-device")));
        }
        let unchecked: HashSet<u32> = choices.unchecked.iter().copied().collect();
        let mut captures = std::mem::take(&mut pending.captures);
        let (chosen, left): (Vec<&(SyncRow, Action)>, Vec<_>) =
            pending.rows.iter().partition(|(row, _)| {
                !unchecked.contains(&row.id)
                    && row.action(choices.merge) != ryn_api::SyncAction::Keep
            });
        captures.extend(left.into_iter().filter_map(capture_of_unchanged));
        let unticked = pending
            .rows
            .iter()
            .filter(|(row, _)| {
                unchecked.contains(&row.id)
                    && row.action(choices.merge) != ryn_api::SyncAction::Keep
            })
            .count() as u32;
        // The places of the highlights in the library EPUB, before the first write: a fault
        // of the disk at the open of the EPUB stops the sync before it changes anything.
        let places = self.anchor_places(library, &chosen, &captures)?;
        let mut report = SyncReport::default();

        // The device changes, gathered first, so that a device that is still adding
        // books stops the sync before anything is written.
        let mut write = DeviceWrite::default();
        let mut values: Vec<BookChange> = Vec::new();
        let mut value_at: HashMap<String, usize> = HashMap::new();
        for (_, action) in &chosen {
            match action {
                Action::Insert(row) => write.inserts.push(row.clone()),
                Action::UpdateOnDevice { change, only_note } => {
                    let mut change = change.clone();
                    if choices.merge && *only_note {
                        change.note = NoteChange::Keep;
                    }
                    write.updates.push(change);
                }
                Action::DeleteOnDevice(id) => write.deletes.push(id.clone()),
                Action::Word(WordAction::Insert(word)) => write.word_inserts.push(word.clone()),
                Action::Word(WordAction::Update(word)) => write.word_updates.push(word.clone()),
                Action::Word(WordAction::Delete(text)) => write.word_deletes.push(text.clone()),
                Action::CollectionAdd(member) => write.collection_adds.push(member.clone()),
                Action::CollectionRemove(member) => write.collection_removes.push(member.clone()),
                Action::DeviceValues(change) => {
                    // The changes of one book by its `ContentID` in a map: many books cost
                    // no search of the list for each change.
                    let at = value_at.get(&change.content_id).copied();
                    match at.and_then(|at| values.get_mut(at)) {
                        Some(v) => {
                            v.read_status = v.read_status.or(change.read_status);
                            v.progress = v.progress.or(change.progress);
                            v.rating = v.rating.or(change.rating);
                            v.time_spent_seconds =
                                v.time_spent_seconds.or(change.time_spent_seconds);
                        }
                        None => {
                            value_at.insert(change.content_id.clone(), values.len());
                            values.push(change.clone());
                        }
                    }
                    report.values_set += 1;
                }
                _ => {}
            }
        }
        write.books = values;
        if !write.is_empty()
            && let Ereader::Kobo(kobo) = &device
        {
            // A database whose layout Readwyn does not know gets no write, and the sync
            // changes nothing else either.
            kobo.check_layout().map_err(device_error)?;
            // The message names the files, so the user can find a file that the Kobo
            // never adds.
            let adding = kobo.books_being_added().map_err(device_error)?;
            if !adding.is_empty() {
                return Err(ApiError::other(text!(
                    "core-sync-kobo-adding-files",
                    files = ryn_kobo::write::adding_list(&adding).as_str(),
                    count = adding.len()
                )));
            }
        }

        if let Some(id) = &pending.new_id {
            device.write_device_id(id)?;
        }

        // The record of the sync, for "Recent syncs".
        let sync_record = |at: Timestamp| Event::SyncApplied {
            peer: pending.key.clone(),
            direction: Some(pending.direction),
            changes: chosen.len() as u32,
            unticked,
            left_out: pending.left_out,
            at,
        };
        // All records of the sync go to the library in one append: after
        // a fault, the library is as before the sync or as after it, never a part of it. A
        // sync without a write to the e-reader records itself in the same append; a sync
        // with one records itself after the write. `docs/information/kobo.md`,
        // "Writes to the Kobo database", gives the order of the two writes.
        let writes_device = !write.is_empty();
        ryn_host::with_store(self.host, library, |store| {
            let mut states = HashMap::new();
            for (row, action) in &chosen {
                if changed_after_review(store, &mut states, row, action)? {
                    return Err(ApiError::invalid(text!("core-sync-out-of-date")));
                }
            }
            let mut events = pending.housekeeping.clone();
            let captures = captured_events(self.host, store, &captures, &places)?;
            report.contexts_captured += captures.len() as u32;
            events.extend(captures);
            let mut shelves = HashMap::new();
            for (row, action) in &chosen {
                let found = library_events(
                    (self.host, store),
                    &mut states,
                    &mut shelves,
                    (row.book, &pending.key),
                    (action, choices.merge),
                    &places,
                    &mut report,
                )?;
                events.extend(found);
            }
            if !writes_device {
                events.push(sync_record(store.now()));
            }
            ryn_host::store::append(store, events)
        })?;
        // The words of My Words: in the app's own log, or on the device.
        let mut word_events = Vec::new();
        for (row, action) in &chosen {
            let Action::Word(action) = action else {
                continue;
            };
            match &row.item {
                SyncItem::AddWord { .. } => report.words_added += 1,
                SyncItem::UpdateWord { .. } => report.words_updated += 1,
                SyncItem::TargetOnlyWord { .. } => report.words_deleted += 1,
                _ => {}
            }
            match action {
                WordAction::Save {
                    term,
                    book,
                    saved_at,
                } => word_events.push(Event::WordSaved {
                    term: term.clone(),
                    library: library.clone(),
                    book: *book,
                    saved_at: *saved_at,
                }),
                WordAction::Remove { term } => {
                    word_events.push(Event::WordRemoved { term: term.clone() })
                }
                WordAction::Insert(_) | WordAction::Update(_) | WordAction::Delete(_) => {}
            }
        }
        self.host.with_words(&mut |store| {
            ryn_host::store::append(store, std::mem::take(&mut word_events))
        })?;

        if !write.is_empty() {
            let backups = self.host.paths().app_support.join("kobo-backups");
            let now = ryn_host::with_store(self.host, library, |store| Ok(store.now()))?;
            match &device {
                Ereader::Kobo(kobo) => {
                    let written = kobo
                        .write_annotations(&write, &backups, now)
                        .map_err(kobo_write_error)?;
                    report.highlights_added += written.inserted;
                    report.highlights_updated += written.updated;
                    report.highlights_deleted += written.deleted;
                    report.shelves_added += written.collections_added;
                    report.shelves_removed += written.collections_removed;
                    report.backup = Some(written.backup);
                }
                Ereader::Kindle(kindle) => {
                    // A Kindle takes progress and, on a classic Kindle, collections; the
                    // plan has no other rows to it. All files go as one step: if one write
                    // fails, the files written before it go back.
                    let changes: Vec<ryn_kindle::write::ProgressChange> = write
                        .books
                        .iter()
                        .filter_map(|b| {
                            Some(ryn_kindle::write::ProgressChange {
                                path: b.content_id.clone(),
                                percent: b.progress?.0,
                                last_read: b.progress.and_then(|p| p.1),
                            })
                        })
                        .collect();
                    let collections =
                        !write.collection_adds.is_empty() || !write.collection_removes.is_empty();
                    let written = kindle
                        .write_sync(
                            &changes,
                            &write.collection_adds,
                            &write.collection_removes,
                            &backups,
                            now,
                        )
                        .map_err(device_error)?;
                    // A write without a change makes no backup.
                    report.backup = written.made_backup().map(Path::to_path_buf);
                    if collections {
                        report.shelves_added += written.added;
                        report.shelves_removed += written.removed;
                        report.notice = Some(ryn_kindle::collections::restart_toast().to_owned());
                    }
                }
                // An Android Tolino takes nothing from a sync: the plan has no row to it
                // (`crate::tolino::unavailable`).
                Ereader::Tolino(_) => {}
            }
        }
        if writes_device {
            ryn_host::with_store(self.host, library, |store| {
                let at = store.now();
                ryn_host::store::append(store, vec![sync_record(at)])
            })?;
        }
        Ok(report)
    }
}

/// At the start of the app (`Core::new`), before the app reads a file of an e-reader: each
/// write to a connected e-reader that stopped in the middle finishes
/// (`Core::finish_stopped_writes`), then what a stopped write left in the backups goes
/// (`ryn_device::journal::tidy`). An e-reader that does not answer keeps its journal for its
/// next sync. Then the temporary files of each write to the e-reader whose process no longer
/// runs go (`ryn_device::files::sweep_device`): a send that stopped leaves no part of a book
/// on the e-reader.
pub fn finish_stopped_writes_at_start(paths: &crate::config::Paths) {
    let backups = paths.app_support.join("kobo-backups");
    let devices = crate::ereader::detect_in(&paths.mount_roots);
    for device in &devices {
        let _ = ryn_device::journal::recover(&backups, device.mount());
    }
    ryn_device::journal::tidy(&backups);
    for device in &devices {
        ryn_device::files::sweep_device(device.mount());
        if let Ereader::Kobo(kobo) = device
            && let Some(card) = &kobo.card
        {
            ryn_device::files::sweep_device(card);
        }
    }
}

/// True if the library has another value than the review showed for this row, and the apply
/// of the row would replace or delete it: the user changed a highlight or a reading value
/// while the review was open, for example on a paired computer. The user approved the
/// change of the value that the row showed, so the apply is out of date and writes nothing.
/// A highlight that is gone has nothing to lose. A shelf row and a word row say all that
/// they change: the book on the shelf, and the word.
fn changed_after_review(
    store: &Store,
    states: &mut HashMap<BookId, ryn_store::ReadingState>,
    row: &SyncRow,
    action: &Action,
) -> ApiResult<bool> {
    let highlight = |id: &str| -> ApiResult<bool> {
        let (SyncItem::AddHighlight { version: shown, .. }
        | SyncItem::UpdateHighlight { from: shown, .. }
        | SyncItem::TargetOnlyHighlight { version: shown, .. }) = &row.item
        else {
            return Ok(false);
        };
        let current = store
            .cache()
            .annotation(row.book, id)
            .map_err(store_error)?;
        Ok(current.is_some_and(|a| version(&a.note, a.color) != *shown))
    };
    match action {
        Action::AddToLibrary { annotation, .. } | Action::UpdateInLibrary { annotation, .. } => {
            highlight(&annotation.id)
        }
        Action::RemoveFromLibrary { id } => highlight(id),
        Action::LibraryStatus { was, .. } => Ok(state_of(store, states, row.book)?.status != *was),
        Action::LibraryProgress { was, .. } => {
            let state = state_of(store, states, row.book)?;
            Ok((state.percent_read, state.last_read) != *was)
        }
        Action::LibraryRating { was, .. } => Ok(state_of(store, states, row.book)?.rating != *was),
        Action::LibraryTimeSpent { was, .. } => {
            Ok(state_of(store, states, row.book)?.time_spent != *was)
        }
        Action::LibraryShelf { .. }
        | Action::Insert(_)
        | Action::UpdateOnDevice { .. }
        | Action::DeleteOnDevice(_)
        | Action::DeviceValues(_)
        | Action::CollectionAdd(_)
        | Action::CollectionRemove(_)
        | Action::Word(_) => Ok(false),
    }
}

/// The records of the library for the row `action` of `book`. `states` holds the reading
/// state of each book with the records of the rows before this one: all rows go in one
/// append, and a later row (a rating after a finished read) reads the state as the rows
/// before it left it. `shelves` holds the shelves of each book with the shelf rows before
/// this one, read once for the apply: a book of many shelf rows costs no read and no
/// search of its shelves for each row. `device` is the key of the
/// device of the sync: a progress records it as its source. `merge` is the merge option of
/// the sync.
fn library_events(
    (host, store): (&dyn Host, &Store),
    states: &mut HashMap<BookId, ryn_store::ReadingState>,
    shelves: &mut HashMap<BookId, HashSet<String>>,
    (book, device): (BookId, &str),
    (action, merge): (&Action, bool),
    places: &Places,
    report: &mut SyncReport,
) -> ApiResult<Vec<Event>> {
    let place = |id: &str| places.get(&(book, id.to_owned()));
    let now = store.now();
    let events = match action {
        Action::AddToLibrary {
            annotation,
            capture,
        } => {
            report.highlights_added += 1;
            report.contexts_captured += u32::from(capture.is_some());
            let source = if annotation.id.starts_with("kindle-") {
                ryn_kindle::DEVICE_KIND
            } else if annotation.id.starts_with("tolino-") {
                ryn_device::android_tolino::DEVICE_KIND
            } else {
                ryn_kobo::DEVICE_KIND
            };
            let mut annotation = annotation.clone();
            let place = place(&annotation.id);
            if annotation.chapter_title.is_none() {
                annotation.chapter_title = place.and_then(|p| p.title.clone());
            }
            (annotation.chapter_index, annotation.chapter_progress) =
                AnchorPlace::chapter(place, annotation.chapter_index, annotation.chapter_progress);
            vec![annotation_event(book, &annotation, capture.clone(), source)]
        }
        Action::UpdateInLibrary {
            annotation,
            capture,
        } => {
            let detail = host.detail(store, book)?;
            let Some(current) = detail.annotations.iter().find(|a| a.id == annotation.id) else {
                return Ok(Vec::new());
            };
            report.highlights_updated += 1;
            report.contexts_captured += u32::from(capture.is_some());
            vec![updated_event(
                book,
                current,
                annotation,
                capture.clone(),
                place(&annotation.id),
                (now, merge),
            )]
        }
        Action::RemoveFromLibrary { id } => {
            report.highlights_deleted += 1;
            vec![Event::AnnotationRemoved {
                book,
                id: id.clone(),
            }]
        }
        Action::LibraryStatus { state, at, .. } => {
            report.values_set += 1;
            let current = &*state_of(store, states, book)?;
            reading::status_events(book, current, Some(state.to_library()), *at)
        }
        Action::LibraryProgress {
            percent,
            at,
            rest_estimate,
            ..
        } => {
            report.values_set += 1;
            let mut events = vec![Event::ProgressRecorded {
                book,
                percent: f32::from(*percent),
                at: *at,
                source: Some(device.to_owned()),
            }];
            if let Some(seconds) = rest_estimate {
                events.push(Event::RestEstimateRecorded {
                    book,
                    seconds: *seconds,
                    at: *at,
                });
            }
            events
        }
        Action::LibraryRating { quarters, at, .. } => {
            report.values_set += 1;
            // After the status row: a finished read takes the rating of the device.
            let current = &*state_of(store, states, book)?;
            reading::rating_events(book, current, Some(*quarters), *at)?
        }
        Action::LibraryTimeSpent { seconds, at, .. } => {
            report.values_set += 1;
            vec![Event::TimeSpentRecorded {
                book,
                seconds: *seconds,
                at: *at,
            }]
        }
        Action::LibraryShelf { shelf, on } => {
            if *on {
                report.shelves_added += 1;
            } else {
                report.shelves_removed += 1;
            }
            let on_shelves = match shelves.entry(book) {
                std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::hash_map::Entry::Vacant(entry) => {
                    let current = state_of(store, states, book)?;
                    entry.insert(current.shelves.iter().cloned().collect())
                }
            };
            let shelf = reading::check_shelf_name(shelf)?;
            let has = on_shelves.contains(&shelf);
            if *on {
                on_shelves.insert(shelf.clone());
            } else {
                on_shelves.remove(&shelf);
            }
            reading::shelf_change(book, shelf, has, *on)
        }
        Action::CollectionAdd(_) | Action::CollectionRemove(_) => Vec::new(),
        Action::Insert(_)
        | Action::UpdateOnDevice { .. }
        | Action::DeleteOnDevice(_)
        | Action::DeviceValues(_)
        | Action::Word(_) => Vec::new(),
    };
    if events.iter().any(changes_reading) {
        fold_reading(state_of(store, states, book)?, &events);
    }
    Ok(events)
}

/// The reading state of `book` in `states`: the state of the library, read once, with the
/// records of the rows so far ([`fold_reading`]).
fn state_of<'a>(
    store: &Store,
    states: &'a mut HashMap<BookId, ryn_store::ReadingState>,
    book: BookId,
) -> ApiResult<&'a mut ryn_store::ReadingState> {
    Ok(match states.entry(book) {
        std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
        std::collections::hash_map::Entry::Vacant(entry) => {
            entry.insert(ryn_host::store::reading_state(store, book)?)
        }
    })
}

/// True if `event` changes a value of the reading state that a later row reads. The shelf
/// rows keep the shelves of a book in their own set ([`library_events`]).
fn changes_reading(event: &Event) -> bool {
    matches!(
        event,
        Event::StatusSet { .. }
            | Event::ReadSet { .. }
            | Event::ProgressRecorded { .. }
            | Event::RatingSet { .. }
    )
}

/// Applies `events` to `state` as the cache applies them: the status, the reads (by their
/// number), the progress, and the rating. The reading records of a later row of the same
/// sync read these values (`reading::status_events`, `reading::rating_events`).
fn fold_reading(state: &mut ryn_store::ReadingState, events: &[Event]) {
    for event in events {
        match event {
            Event::StatusSet { status, .. } => state.status = *status,
            Event::ReadSet {
                read,
                started,
                finished,
                outcome,
                rating,
                ..
            } => {
                let record = ryn_api::ReadRecord {
                    number: *read,
                    started: *started,
                    finished: *finished,
                    outcome: *outcome,
                    rating: *rating,
                };
                match state.reads.iter_mut().find(|r| r.number == *read) {
                    Some(found) => *found = record,
                    None => {
                        state.reads.push(record);
                        state.reads.sort_by_key(|r| r.number);
                    }
                }
            }
            Event::ProgressRecorded { percent, at, .. } => {
                state.percent_read = Some(*percent);
                state.progress_at = Some(*at);
                state.last_read = Some(*at);
            }
            Event::RatingSet { rating, at, .. } => {
                state.rating = *rating;
                state.rating_at = Some(*at);
            }
            _ => {}
        }
    }
}

/// The records that register the device with key `key` in the library, if it is not
/// registered yet.
fn identity_events(store: &Store, device: &Ereader, key: &str) -> ApiResult<Vec<Event>> {
    let unknown = store
        .cache()
        .registered_device(key)
        .map_err(store_error)?
        .is_none();
    registration(device, key, unknown.then(|| store.now()))
}

/// The record that registers the device with key `key`, first seen at `first_seen`. A
/// device that the library knows (`first_seen` is `None`) gets no record. It reads the
/// model from the device.
fn registration(
    device: &Ereader,
    key: &str,
    first_seen: Option<Timestamp>,
) -> ApiResult<Vec<Event>> {
    let Some(first_seen) = first_seen else {
        return Ok(Vec::new());
    };
    Ok(vec![Event::DeviceRegistered {
        key: key.to_owned(),
        model: device.model_checked()?,
        volume: device.name().to_owned(),
        first_seen,
    }])
}

/// Refuses a device whose `.readwyn/device-id` holds no ID that this version reads (a newer
/// version wrote it, or it is damaged, [`ryn_device::identity::holds_unread_id`]): the
/// preview of a sync and a send stop with `core-device-id-unreadable`, Readwyn keeps the
/// file, and nothing writes to the device or registers it. The user updates Readwyn, or
/// removes the file: the device then counts as a new device. An ID file that the disk
/// cannot read gives the message of its fault.
fn check_id_file(device: &Ereader) -> ApiResult<()> {
    match ryn_device::identity::holds_unread_id(device.mount()) {
        Ok(false) => Ok(()),
        Ok(true) => Err(ApiError::other(text!("core-device-id-unreadable"))),
        Err(error) => Err(device_error(error)),
    }
}

/// The key of the device. A device without an ID gets one now: the ID file is written,
/// and the device is registered in the library. A device whose ID file does not read is
/// refused ([`check_id_file`]).
pub(crate) fn identify(store: &mut Store, device: &Ereader) -> ApiResult<String> {
    let (id, new) = match device.device_id() {
        Some(id) => (id, false),
        None => {
            check_id_file(device)?;
            (uuid::Uuid::new_v4().hyphenated().to_string(), true)
        }
    };
    if new {
        device.write_device_id(&id)?;
    }
    let key = device.key_of(&id);
    let events = identity_events(store, device, &key)?;
    ryn_host::store::append(store, events)?;
    Ok(key)
}

struct BuildInput<'a> {
    library: &'a LibraryId,
    state: &'a DeviceState,
    words: &'a [ryn_store::StoredWord],
    direction: SyncDirection,
    skip_finished: bool,
    count_only: bool,
    id: u64,
}

/// What the plan of a sync reads from the device before it reads the library: the ID of
/// the device, its key, and what it lacks.
struct DeviceIdentity {
    /// The device's ID; `None` before its first sync.
    device_id: Option<String>,
    /// The ID to write to the device, for a device without one.
    new_id: Option<String>,
    /// The device key of the sync.
    key: String,
    /// What the device lacks (`DeviceInfo::unavailable`).
    lacks: HashSet<DeviceFeature>,
}

impl DeviceIdentity {
    /// The identity of `device`. A device whose ID file does not read is refused
    /// ([`check_id_file`]): no plan gives it a new ID.
    fn read(device: &Ereader) -> ApiResult<DeviceIdentity> {
        let device_id = device.device_id();
        let (key, new_id) = match &device_id {
            Some(id) => (device.key_of(id), None),
            None => {
                check_id_file(device)?;
                let id = uuid::Uuid::new_v4().hyphenated().to_string();
                (device.key_of(&id), Some(id))
            }
        };
        Ok(DeviceIdentity {
            device_id,
            new_id,
            key,
            lacks: device.unavailable().iter().map(|u| u.feature).collect(),
        })
    }
}

/// What the plan of a sync reads from the library, as owned values. The plan reads the
/// device and parses the books from this copy, without the library lock
/// (`Core::plan_sync`).
struct LibrarySnapshot<'s> {
    /// The version of the store at the read (`Store::version`).
    version: u64,
    now: Timestamp,
    /// The registration of the device, if the library has it.
    registered: Option<ryn_store::RegisteredDevice>,
    /// The time at which the library first sees a device that it does not know.
    first_seen: Option<Timestamp>,
    library: Vec<ryn_device::calibre::LibraryBook>,
    /// The device books that match a library book.
    matches: Vec<(BookId, &'s DeviceBook)>,
    /// Each matched library book.
    books: HashMap<BookId, KnownBook>,
}

/// One matched library book of a [`LibrarySnapshot`].
struct KnownBook {
    detail: ryn_api::BookDetail,
    state: ryn_store::ReadingState,
    /// The stored captures of its highlights. Empty unless the plan is Device → Readwyn
    /// and not a count.
    captures: HashMap<String, AnnotationCapture>,
    /// Its first language, for My Words. `None` if the device has no words.
    language: Option<String>,
}

impl<'s> LibrarySnapshot<'s> {
    /// Reads what the plan needs from `store`, for the device with key `key`. It reads no
    /// file of the device and parses no book: the caller holds the library lock.
    fn take(
        host: &dyn Host,
        store: &Store,
        key: &str,
        input: &BuildInput<'s>,
    ) -> ApiResult<LibrarySnapshot<'s>> {
        let cache = store.cache();
        let now = store.now();
        let registered = cache.registered_device(key).map_err(store_error)?;
        let first_seen = registered.is_none().then(|| store.now());
        let library = library_books(store, key)?;
        let state = input.state;
        let matches = ryn_device::calibre::match_books(&state.books, &library, &state.calibre);
        let captures = input.direction == SyncDirection::FromDevice && !input.count_only;
        let mut books = HashMap::new();
        for (book, _) in &matches {
            let std::collections::hash_map::Entry::Vacant(entry) = books.entry(*book) else {
                continue;
            };
            let language = if state.words.is_some() {
                cache
                    .book_row(*book, store.blobs())
                    .map_err(store_error)?
                    .and_then(|row| row.languages.into_iter().next())
            } else {
                None
            };
            entry.insert(KnownBook {
                detail: host.detail(store, *book)?,
                state: ryn_host::store::reading_state(store, *book)?,
                captures: if captures {
                    cache.annotation_captures(*book).map_err(store_error)?
                } else {
                    HashMap::new()
                },
                language,
            });
        }
        Ok(LibrarySnapshot {
            version: store.version(),
            now,
            registered,
            first_seen,
            library,
            matches,
            books,
        })
    }
}

/// Runs once for each build of the plan of a sync, after the read of the library and
/// before the plan reads the device, with the mount of the device, for the tests of the
/// locks.
#[cfg(any(test, feature = "test-support"))]
pub type PlanPause = std::sync::Arc<dyn Fn(&Path) + Send + Sync>;

#[cfg(any(test, feature = "test-support"))]
pub static PLAN_PAUSE: parking_lot::Mutex<Option<PlanPause>> = parking_lot::const_mutex(None);

/// The most builds of one plan (`Core::plan_sync`).
const MAX_BUILDS: usize = 3;

impl DeviceSync<'_> {
    /// Builds the plan of a sync in three steps, so that the other calls of the library
    /// go on while the plan reads the device and parses the books:
    ///
    /// 1. Under the library lock, a short read of the library ([`LibrarySnapshot`]).
    /// 2. Without the lock, the plan from that read: the reads of the device (the model,
    ///    the book files, the highlights) and the parse of the books.
    /// 3. Under the lock again, a check of the version of the store. If the library did
    ///    not change since step 1, the plan stands. Else the plan reads the library again
    ///    and builds again, at most [`MAX_BUILDS`] builds in all. If the library changed
    ///    during each build, the result is the error "out of date".
    ///
    /// So a plan always comes from one state of the library, and no plan from an earlier
    /// state reaches the apply. A build that fails while the library changes also builds
    /// again. The counts of a sync (`count_only`) lead to no apply: the counts of the last
    /// build stand, also if the library changed during it.
    fn plan_sync(
        &self,
        device: &Ereader,
        input: &BuildInput,
    ) -> ApiResult<(SyncPreview, PendingSync)> {
        let identity = DeviceIdentity::read(device)?;
        for build_number in 1..=MAX_BUILDS {
            let snapshot = ryn_host::with_store(self.host, input.library, |store| {
                LibrarySnapshot::take(self.host, store, &identity.key, input)
            })?;
            #[cfg(any(test, feature = "test-support"))]
            {
                let pause = PLAN_PAUSE.lock().clone();
                if let Some(pause) = pause {
                    pause(device.mount().as_path());
                }
            }
            let built = build(&snapshot, device, input, &identity);
            let version =
                ryn_host::with_store(self.host, input.library, |store| Ok(store.version()))?;
            if version == snapshot.version || (input.count_only && build_number == MAX_BUILDS) {
                return built;
            }
        }
        Err(ApiError::invalid(text!("core-sync-out-of-date")))
    }
}

/// Builds the plan of a sync from `snapshot` and the device. It reads the device and
/// writes nothing.
fn build(
    snapshot: &LibrarySnapshot,
    device: &Ereader,
    input: &BuildInput,
    identity: &DeviceIdentity,
) -> ApiResult<(SyncPreview, PendingSync)> {
    let BuildInput {
        state,
        direction,
        skip_finished,
        count_only,
        id,
        ..
    } = *input;
    let now = snapshot.now;
    let DeviceIdentity {
        device_id,
        new_id,
        key,
        lacks,
    } = identity;

    let mut housekeeping = registration(device, key, snapshot.first_seen)?;
    let library = snapshot.library.as_slice();
    let mut recorded: HashMap<BookId, String> = HashMap::new();
    for book in library {
        if let Some(path) = &book.device_path {
            recorded.insert(book.id, path.clone());
        }
    }
    let matches = snapshot.matches.as_slice();
    let mut by_book: HashMap<String, Vec<&DeviceAnnotation>> = HashMap::new();
    for annotation in &state.annotations {
        by_book
            .entry(annotation.book_key())
            .or_default()
            .push(annotation);
    }

    // A classic Kindle without a collections file takes collections from none.
    let no_collections = HashMap::new();
    let collections = state
        .collections
        .as_ref()
        .or(
            (direction == SyncDirection::ToDevice && state.collections_new)
                .then_some(&no_collections),
        );
    let mut planner = BookPlanner {
        snapshot,
        device,
        direction,
        skip_finished,
        count_only,
        now,
        rows: Vec::new(),
        captures: Vec::new(),
        notes: if direction == SyncDirection::ToDevice {
            [state.notes.as_slice(), state.write_notes.as_slice()].concat()
        } else {
            state.notes.clone()
        },
        left_out: Vec::new(),
        unplaced: 0,
        collections,
        collection_names: match (direction, collections) {
            (SyncDirection::ToDevice, Some(collections)) => {
                names_of_collections(collections, &state.fixed_collections)
            }
            _ => HashMap::new(),
        },
        fixed_collections: &state.fixed_collections,
        fixed_shelves: state
            .fixed_collections
            .iter()
            .filter_map(|name| shelf_of_name(name))
            .collect(),
        lacks: lacks.clone(),
        unread_highlights: state.unread_highlights,
        unread_books: &state.unread_books,
        too_long: &state.too_long,
        books_too_long: &state.books_too_long,
        books_unread: Vec::new(),
        finder: FileFinder::new(),
        folders: FatFolders::default(),
    };
    // Two device files of one library book (an EPUB of an earlier send and the KEPUB of a
    // later one): the file at the recorded device path counts, else the one read last.
    let mut chosen: HashMap<BookId, usize> = HashMap::new();
    for (i, (book, device_book)) in matches.iter().enumerate() {
        let better = chosen.get(book).is_none_or(|&j| {
            let other = matches[j].1;
            let at_recorded = |b: &DeviceBook| recorded.get(book) == Some(&b.key());
            match (at_recorded(device_book), at_recorded(other)) {
                (true, false) => true,
                (false, true) => false,
                _ => device_book.last_read > other.last_read,
            }
        });
        if better {
            chosen.insert(*book, i);
        }
    }
    let mut planned: HashSet<BookId> = HashSet::new();
    for (i, (book, device_book)) in matches.iter().enumerate() {
        if chosen.get(book) != Some(&i) {
            continue;
        }
        // Remember where the device keeps the book, so the next sync matches by path. A
        // path that leaves the device (an absolute path or a `..` part from the device
        // database, or a symbolic link on the device) is never recorded: a later send or
        // removal would write or delete outside the device.
        let path = device_book.key();
        if recorded.get(book) != Some(&path) && device.is_safe_key(&path) {
            housekeeping.push(Event::DevicePathSet {
                book: *book,
                device: key.clone(),
                path: Some(path.clone()),
            });
        }
        planned.insert(*book);
        let on_device = by_book.remove(&path).unwrap_or_default();
        planner.plan(*book, device_book, &on_device)?;
    }
    if planner.unplaced > 0 {
        let note = text!("core-sync-tolino-no-place", count = planner.unplaced);
        planner.notes.push(note);
    }
    let mut left_out_books = Vec::new();
    match direction {
        SyncDirection::ToDevice => {
            for book in library {
                if book.device_path.is_some() && !planned.contains(&book.id) {
                    left_out_books.push(LeftOutRow {
                        kind: LeftOutKind::Book,
                        book: Some(book.id),
                        book_title: book.title.clone(),
                        text: None,
                        reason: text!("core-sync-send-first").into(),
                        device_path: book.device_path.clone(),
                    });
                }
            }
        }
        SyncDirection::FromDevice => {
            let matched: HashSet<String> = matches.iter().map(|(_, b)| b.key()).collect();
            for device_book in &state.books {
                let key = device_book.key();
                let has_data = device_book.read_status > 0
                    || device_book.percent_read.is_some_and(|p| p > 0.0)
                    || device_book.rating.is_some()
                    || by_book.contains_key(&key);
                if has_data && !matched.contains(&key) {
                    left_out_books.push(LeftOutRow {
                        kind: LeftOutKind::Book,
                        book: None,
                        book_title: device_book.title.clone(),
                        text: None,
                        reason: text!("core-sync-not-in-library").into(),
                        device_path: None,
                    });
                }
            }
        }
    }
    // The words of My Words, for the synced books.
    let mut left_out = Vec::new();
    let words_go =
        direction == SyncDirection::FromDevice || !lacks.contains(&DeviceFeature::MyWordsToDevice);
    if let Some(device_words) = state.words.as_ref().filter(|_| words_go) {
        let titles: HashMap<BookId, String> =
            library.iter().map(|b| (b.id, b.title.clone())).collect();
        let mut synced = Vec::new();
        for (book, device_book) in matches {
            let language = snapshot.books.get(book).and_then(|b| b.language.clone());
            synced.push(SyncedBook {
                key: device_book.key(),
                book: *book,
                title: titles.get(book).cloned().unwrap_or_default(),
                content_id: device_book.content_id.clone(),
                language,
            });
        }
        let scope = WordScope {
            library: input.library,
            synced,
            titles,
            device_titles: state
                .books
                .iter()
                .map(|b| (b.key(), b.title.clone()))
                .collect(),
            dict_languages: state.dict_languages.clone(),
            now,
        };
        let plan = word_sync::plan_words(direction, &scope, input.words, device_words);
        for row in plan.rows {
            planner.push(
                row.book,
                &row.title,
                row.item,
                false,
                Action::Word(row.action),
            );
        }
        left_out = plan.left_out;
    }
    let BookPlanner {
        mut rows,
        captures,
        notes,
        left_out: left_out_highlights,
        books_unread,
        ..
    } = planner;
    let mut left_out_rows: Vec<LeftOutRow> = left_out
        .iter()
        .map(|w: &ryn_api::LeftOutWord| LeftOutRow {
            kind: LeftOutKind::Word,
            book: None,
            book_title: String::new(),
            text: Some(w.word.clone()),
            reason: w.reason.clone(),
            device_path: None,
        })
        .collect();
    left_out_rows.extend(left_out_books);
    left_out_rows.extend(left_out_highlights);
    rows.sort_by(|(a, _), (b, _)| a.book_title.cmp(&b.book_title).then(a.id.cmp(&b.id)));
    // The device gives its name: it gets the clean text rule.
    let device_name = snapshot
        .registered
        .as_ref()
        .and_then(|r| r.name.clone().or_else(|| r.model.clone()))
        .or_else(|| device.model())
        .unwrap_or_else(|| device.name().to_owned());
    let device_name = clean_text(&device_name).trim().to_owned();
    // A classic Kindle loads the collections at its next restart.
    let collection_rows = rows.iter().any(|(_, action)| {
        matches!(
            action,
            Action::CollectionAdd(_) | Action::CollectionRemove(_)
        )
    });
    let notice = (matches!(device, Ereader::Kindle(_)) && collection_rows).then(|| SyncNotice {
        title: ryn_kindle::collections::restart_title().to_owned(),
        text: ryn_kindle::collections::restart_steps().to_owned(),
        experimental: true,
    });
    let preview = SyncPreview {
        id,
        direction,
        device_name,
        rows: rows.iter().map(|(row, _)| row.clone()).collect(),
        notes,
        left_out,
        left_out_rows,
        unread_highlights: books_unread,
        notice,
    };
    let pending = PendingSync {
        id,
        direction,
        key: key.clone(),
        left_out: preview.left_out_rows.len() as u32,
        library: LibraryId(String::new()),
        mount: device.mount().clone(),
        device_id: device_id.clone(),
        new_id: new_id.clone(),
        housekeeping,
        captures,
        rows,
    };
    Ok((preview, pending))
}

#[cfg(test)]
#[path = "device_sync_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "device_sync_labels_and_device_values_tests.rs"]
mod device_sync_labels_and_device_values_tests;

#[cfg(test)]
#[path = "device_sync_library_file_read_error_tests.rs"]
mod library_file_read_error_tests;

#[cfg(test)]
#[path = "device_sync_clean_text_tests.rs"]
mod device_sync_clean_text_tests;
