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
use ryn_kobo::schema::Part;
use ryn_kobo::write::{BookChange, BookmarkChange, DeviceWrite, NewBookmark, NoteChange};
use ryn_parse::clean::{clean_lines, clean_text, clean_value};
use ryn_store::{AnnotationCapture, DeviceTime, Event, Store};

use crate::ereader::Ereader;
use crate::word_sync::{self, SyncedBook, WordAction, WordScope};
use crate::{DeviceSync, annotation_event, reading, store_error};
use ryn_host::Host;

pub struct PendingSync {
    pub id: u64,
    library: LibraryId,
    pub mount: PathBuf,
    direction: SyncDirection,
    key: String,
    left_out: u32,
    device_id: Option<String>,
    new_id: Option<String>,
    housekeeping: Vec<Event>,
    captures: Vec<StoredCapture>,
    rows: Vec<(SyncRow, Action)>,
}

impl PendingSync {
    /// A sync through another Mac reads a new copy of the device, at a new path, for each preview.
    fn same_device(&self, other: &PendingSync) -> bool {
        self.mount == other.mount || (self.device_id.is_some() && self.device_id == other.device_id)
    }
}

enum Action {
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
    LibraryStatus {
        state: ReadState,
        at: Option<Timestamp>,
        was: Option<ReadingStatus>,
    },
    LibraryProgress {
        percent: u8,
        read_at: Option<Timestamp>,
        rest_estimate: Option<u64>,
        was: (Option<f32>, Option<Timestamp>),
    },
    LibraryRating {
        quarters: u8,
        at: Timestamp,
        was: Option<u8>,
    },
    LibraryTimeSpent {
        seconds: u64,
        at: Timestamp,
        was: Option<DeviceTime>,
    },
    LibraryShelf {
        shelf: String,
        on: bool,
    },
    Insert(NewBookmark),
    UpdateOnDevice {
        change: BookmarkChange,
        only_note: bool,
    },
    DeleteOnDevice(String),
    DeviceValues(BookChange),
    CollectionAdd(Membership),
    CollectionRemove(Membership),
    Word(WordAction),
}

/// Highlight positions map through the EPUB with the major version of the book on the device: a
/// KEPUB made from an EPUB 2 says `2.0`, one from an EPUB 3 says `3.0`.
/// A file that the disk cannot read is an error, not a reason for the reading EPUB: a highlight
/// must not get the content hash of another file in its anchor.
pub(crate) fn library_file<'d>(
    detail: &'d ryn_api::BookDetail,
    version: Option<&str>,
) -> ApiResult<Option<&'d ryn_api::FileInfo>> {
    let major = |v: &str| v.trim().split('.').next().unwrap_or("").to_owned();
    if let Some(version) = version {
        let wanted = major(version);
        let group = detail.file_group_hashes();
        let in_group = |f: &&ryn_api::FileInfo| {
            f.format == Format::Epub && group.contains(&f.content_hash.as_str())
        };
        for file in detail.files.iter().filter(in_group) {
            let found = match ryn_formats::epub_version_checked(&file.path) {
                Ok(found) => found,
                Err(ryn_formats::FormatError::Io(_)) if is_gone(&file.path) => None,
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

fn is_gone(path: &Path) -> bool {
    std::fs::metadata(path).is_err_and(|error| {
        ryn_api::fault::Fault::of_io(path, &error) == Some(ryn_api::fault::Fault::FileGone)
    })
}

/// The conversion can rename a chapter, and the reader looks for an anchor in the reading EPUB.
/// `None` also if the file is gone.
fn anchor_file<'d>(
    detail: &'d ryn_api::BookDetail,
    epub: Option<&'d ryn_api::FileInfo>,
) -> ApiResult<Option<&'d ryn_api::FileInfo>> {
    let (Some(epub), Some(reading)) = (epub, detail.reading_epub()) else {
        return Ok(epub);
    };
    if is_gone(&reading.path) {
        return Ok(None);
    }
    if epub.path == reading.path {
        return Ok(Some(epub));
    }
    let chapters = |file: &ryn_api::FileInfo| match ryn_formats::Epub::open(&file.path) {
        Ok(book) => Ok(book.spine_documents()),
        Err(ryn_formats::FormatError::Io(error)) => {
            Err(ryn_api::fault::io_error(&file.path, &error))
        }
        Err(_) => Ok(Vec::new()),
    };
    let kept: HashSet<String> = chapters(reading)?.into_iter().collect();
    let renamed = chapters(epub)?.iter().any(|path| !kept.contains(path));
    Ok(Some(if renamed { reading } else { epub }))
}

use crate::ereader::device_error;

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

#[cfg(feature = "test-support")]
pub fn label_of_rating(stars: u8) -> String {
    rating_label(stars)
}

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

fn time_labels(from: Option<u64>, to: u64) -> (Option<String>, String) {
    if from.is_some_and(|f| f / 60 == to / 60) {
        (from.map(exact_time_label), exact_time_label(to))
    } else {
        (from.map(time_label), time_label(to))
    }
}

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

fn library_reading(state: &ryn_store::ReadingState, device: &str) -> Reading {
    Reading {
        state: ReadState::from_library(state.status),
        progress: state.percent_read.map(|p| Progress {
            percent: p.round().clamp(0.0, 100.0) as u8,
            last_read: state.last_read,
        }),
        rating: state.rating.map(plan::stars),
        time_spent_seconds: state.time_on(device).map(|t| t.seconds),
    }
}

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

/// The notes of a device come clean (`clean_texts`), so the plan compares the notes of the library
/// in that form too.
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
            // Only a highlight from `My Clippings.txt` keeps its ID when the reader extends or
            // shortens it.
            text: from_clippings(a).then(|| a.text.clone()),
        })
        .collect()
}

fn note_as_written(library: &Option<String>, device: &Option<String>) -> Option<String> {
    let clean = library.as_deref().map(clean_lines).unwrap_or_default();
    if clean.trim() == device.as_deref().unwrap_or_default().trim() {
        library.clone()
    } else {
        device.clone()
    }
}

fn from_clippings(device: &DeviceAnnotation) -> bool {
    ryn_kindle::clippings::location_of(device).is_some()
}

fn new_words(current: &Annotation, device: &DeviceAnnotation) -> bool {
    from_clippings(device)
        && ryn_device::squeeze(&current.text) != ryn_device::squeeze(&device.text)
}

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
            comic: ryn_api::BookKind::of(&row.formats) == ryn_api::BookKind::Comic,
            id: row.id,
            title: row.title,
            authors: row.authors,
        })
        .collect())
}

pub(crate) fn model(device: &KoboDevice) -> Option<String> {
    device.version()?.product_id.map(model_of_product)
}

/// The registration of a Kobo must not keep "no model" for a read that failed.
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
        // A clipping with a place has the text of the EPUB, which can differ from the stored text
        // in its spaces.
        text: if new_words || (from_clippings(device) && placed) {
            device.text.clone()
        } else {
            current.text.clone()
        },
        note: note.clone(),
        chapter_title: current
            .chapter_title
            .clone()
            .or_else(|| device.chapter_title.clone())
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

/// The apply takes the rest of the highlight from the library as it is then: the reader can change
/// or delete it while the review is open.
struct StoredCapture {
    book: BookId,
    id: String,
    position: String,
    capture: AnnotationCapture,
    text: Option<String>,
    chapter_title: Option<String>,
}

impl StoredCapture {
    fn has_words_of(&self, current: &Annotation) -> bool {
        let squeeze = ryn_device::squeeze;
        let text = self.text.as_deref();
        text.is_none_or(|text| squeeze(text) == squeeze(&current.text))
    }

    /// Without this, a highlight whose capture never gets a location counts at each sync.
    fn completes(&self, stored: Option<&AnnotationCapture>) -> bool {
        let new = &self.capture;
        let has = |part: fn(&AnnotationCapture) -> bool| stored.is_some_and(part);
        (new.location.is_some() && !has(|c| c.location.is_some()))
            || (new.anchor.is_some() && !has(|c| c.anchor.is_some()))
            || (new.context.is_some() && !has(|c| c.context.is_some()))
    }
}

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
        text: from_clippings(annotation).then(|| annotation.text.clone()),
        chapter_title: annotation.chapter_title.clone(),
    })
}

fn placed_highlights(
    books: &HashMap<BookId, KnownBook>,
    captures: &[StoredCapture],
    rows: &[(SyncRow, Action)],
) -> u32 {
    let placed = |capture: &StoredCapture| {
        books.get(&capture.book).is_some_and(|known| {
            let mut stored = known.detail.annotations.iter();
            capture.completes(known.captures.get(&capture.id))
                && stored.any(|a| a.id == capture.id && capture.has_words_of(a))
        })
    };
    let unchanged = captures.iter().filter(|c| placed(c)).count();
    let updated = rows.iter().filter_map(capture_of_unchanged);
    (unchanged + updated.filter(placed).count()) as u32
}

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
            .or_else(|| stored.chapter_title.clone())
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
        if let Some(current) = detail.annotations.iter().find(|a| a.id == capture.id)
            && capture.has_words_of(current)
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
    words: Option<Vec<ryn_device::words::DeviceWord>>,
    dict_languages: Vec<String>,
    collections: Option<HashMap<String, BTreeSet<String>>>,
    collections_new: bool,
    fixed_collections: HashSet<String>,
    notes: Vec<String>,
    unread_parts: Vec<Part>,
    unwritten_parts: Vec<Part>,
    unread_highlights: bool,
    unread_books: HashSet<String>,
    /// The plan deletes none of the highlights of these books: one of them can be of another book.
    unsure_books: HashSet<String>,
    /// They are on the device: the plan adds none of them to it, and takes none of them as deleted
    /// there.
    too_long: HashSet<String>,
    books_too_long: HashSet<String>,
}

impl DeviceState {
    fn read(device: &Ereader) -> ApiResult<DeviceState> {
        let device = match device {
            Ereader::Kobo(device) => device,
            Ereader::Kindle(kindle) => return DeviceState::read_kindle(kindle).map(clean_texts),
            Ereader::Tolino(tolino) => return DeviceState::read_tolino(tolino).map(clean_texts),
        };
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
        let unread_highlights = left_out.unread.contains(&Part::Highlights);
        let mut unread_parts = left_out.unread;
        let words = match device.read_words() {
            Ok(words) => words,
            Err(e) if e.fault().is_some() => return Err(device_error(e)),
            Err(_) => {
                if !unread_parts.contains(&Part::Words) {
                    unread_parts.push(Part::Words);
                }
                None
            }
        };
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
            notes: Vec::new(),
            unread_parts,
            unwritten_parts: left_out.unwritten,
            unread_highlights,
            unread_books: HashSet::new(),
            unsure_books: HashSet::new(),
            too_long: over_limit.into_keys().collect(),
            books_too_long,
        }))
    }

    fn read_kindle(device: &ryn_kindle::KindleDevice) -> ApiResult<DeviceState> {
        // A file that the disk cannot read stops the plan: the plan never takes it as empty.
        let found = device.read_collections_checked().map_err(device_error)?;
        // Only a missing file is a new one: a damaged file stays as it is, and the sync leaves the
        // collections out.
        let no_file = fs_entry_missing(&device.mount.join(ryn_kindle::collections::FILE));
        let collections_new = device.generation == ryn_kindle::Generation::Classic && no_file;
        let mut unread_parts = Vec::new();
        if found.is_none() && !no_file && device.generation != ryn_kindle::Generation::Modern {
            unread_parts.push(Part::Collections);
        }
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
        let words = match device.read_words() {
            Ok(words) => words,
            Err(e) if e.fault().is_some() => return Err(device_error(e)),
            Err(_) => {
                unread_parts.push(Part::Words);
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
            notes: Vec::new(),
            unread_parts,
            unwritten_parts: Vec::new(),
            unread_highlights: false,
            unread_books: annotations.unread,
            unsure_books: annotations.unsure,
            too_long: HashSet::new(),
            books_too_long: HashSet::new(),
        })
    }

    fn read_tolino(device: &ryn_device::android_tolino::AndroidTolino) -> ApiResult<DeviceState> {
        let state = crate::tolino::read_state(device)?;
        let mut notes = Vec::new();
        if state.unknown > 0 {
            notes.push(text!(
                "core-sync-tolino-unknown-entries",
                count = state.unknown
            ));
        }
        if state.no_book > 0 {
            notes.push(text!("core-sync-tolino-no-book", count = state.no_book));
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
            unread_parts: Vec::new(),
            unwritten_parts: Vec::new(),
            unread_highlights: false,
            unread_books: HashSet::new(),
            unsure_books: state.shared,
            too_long: HashSet::new(),
            books_too_long: HashSet::new(),
        })
    }
}

fn fs_entry_missing(path: &Path) -> bool {
    matches!(
        std::fs::symlink_metadata(path),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound
    )
}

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

fn left_out_part(part: Part, unread: bool) -> LeftOutRow {
    let kind = match part {
        Part::Highlights => LeftOutKind::AllHighlights,
        Part::Ratings => LeftOutKind::AllRatings,
        Part::ReadingValues => LeftOutKind::AllReading,
        Part::Collections => LeftOutKind::AllCollections,
        Part::Words => LeftOutKind::AllWords,
    };
    let reason = match (part, unread) {
        (Part::Highlights, true) => text!("core-sync-highlights-left-out"),
        (Part::Ratings, true) => text!("core-sync-ratings-left-out"),
        (Part::Collections, true) => text!("core-sync-collections-left-out"),
        (Part::Words, true) => text!("core-sync-words-left-out"),
        (Part::Highlights, false) => text!("core-sync-highlights-not-written"),
        (Part::Ratings, false) => text!("core-sync-ratings-not-written"),
        (Part::ReadingValues, _) => text!("core-sync-reading-not-written"),
        (Part::Collections, false) => text!("core-sync-collections-not-written"),
        (Part::Words, false) => text!("core-sync-words-not-written"),
    };
    LeftOutRow {
        kind,
        book: None,
        book_title: String::new(),
        text: None,
        reason: reason.to_owned(),
        device_path: None,
    }
}

fn unplaced_reason(reason: &str) -> String {
    text!("core-sync-no-place", reason = reason)
}

fn shelf_of_name(name: &str) -> Option<String> {
    let name = clean_value(name)?;
    Some(reading::check_shelf_name(&name).unwrap_or(name))
}

fn shelves_of_names(names: &BTreeSet<String>) -> BTreeSet<String> {
    names
        .iter()
        .filter_map(|name| shelf_of_name(name))
        .collect()
}

/// A book goes into the collection that is there, also if its name is in another Unicode form.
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

fn later(target: Option<Timestamp>, source: Option<Timestamp>) -> bool {
    matches!((target, source), (Some(t), Some(s)) if t > s)
}

struct BookPlanner<'a> {
    snapshot: &'a LibrarySnapshot<'a>,
    device: &'a Ereader,
    key: &'a str,
    direction: SyncDirection,
    skip_finished: bool,
    count_only: bool,
    now: Timestamp,
    housekeeping: Vec<Event>,
    rows: Vec<(SyncRow, Action)>,
    captures: Vec<StoredCapture>,
    notes: Vec<String>,
    left_out: Vec<LeftOutRow>,
    unplaced: usize,
    collections: Option<&'a HashMap<String, BTreeSet<String>>>,
    collection_names: HashMap<String, String>,
    fixed_collections: &'a HashSet<String>,
    fixed_shelves: HashSet<String>,
    lacks: HashSet<DeviceFeature>,
    parts_left_out: Vec<Part>,
    unread_highlights: bool,
    unread_books: &'a HashSet<String>,
    unsure_books: &'a HashSet<String>,
    too_long: &'a HashSet<String>,
    books_too_long: &'a HashSet<String>,
    on_any_copy: HashSet<&'a str>,
    books_unread: Vec<BookId>,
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

    fn mark_newer(&mut self, target: Option<Timestamp>, source: Option<Timestamp>) {
        if later(target, source)
            && let Some((row, _)) = self.rows.last_mut()
        {
            row.target_newer = true;
            row.target_modified = target;
        }
    }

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
            reading: library_reading(state, self.key),
        };
        let unread_book = self.unread_books.contains(&device_key);
        let unsure_book = self.unsure_books.contains(&device_key);
        let device = Side {
            highlights: device_highlights(on_device),
            unread_highlights: self.unread_highlights || unread_book || unsure_book,
            reading: device_reading(device_book, self.direction == SyncDirection::ToDevice),
        };
        if device.unread_highlights || self.books_too_long.contains(&device_key) {
            self.books_unread.push(book);
        }
        let mut changes = match self.direction {
            SyncDirection::FromDevice => plan::plan_book(&device, &library),
            SyncDirection::ToDevice => plan::plan_book(&library, &device),
        };
        let to_device = self.direction == SyncDirection::ToDevice;
        let lacks = |feature| self.lacks.contains(&feature);
        let leaves_out = |part| self.parts_left_out.contains(&part);
        let takes_reading = !(to_device && lacks(DeviceFeature::ReadingToDevice));
        // `notes.txt` of an Android Tolino only grows, and the entry of a deleted highlight stays
        // in it: only new highlights come to the library.
        let adds_only = !to_device && lacks(DeviceFeature::HighlightDeletions);
        changes.retain(|c| match c {
            Change::Status { .. } | Change::Progress { .. } if leaves_out(Part::ReadingValues) => {
                false
            }
            Change::Rating { .. } if leaves_out(Part::Ratings) => false,
            Change::Add { .. }
            | Change::Update { .. }
            | Change::Date { .. }
            | Change::OnlyOnTarget { .. }
                if leaves_out(Part::Highlights) =>
            {
                false
            }
            Change::Add { id } | Change::OnlyOnTarget { id } if self.too_long.contains(id) => false,
            Change::OnlyOnTarget { id } if !to_device && self.on_any_copy.contains(id.as_str()) => {
                false
            }
            Change::Progress { .. } if lacks(DeviceFeature::Progress) => false,
            Change::Update { .. } | Change::Date { .. } | Change::OnlyOnTarget { .. }
                if adds_only =>
            {
                false
            }
            Change::Status { .. } => takes_reading && !lacks(DeviceFeature::Status),
            Change::Rating { .. } => takes_reading && !lacks(DeviceFeature::Rating),
            Change::TimeSpent { .. } => !to_device && !lacks(DeviceFeature::TimeSpent),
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
        if (unread_book || unsure_book) && !to_device {
            self.left_out.push(LeftOutRow {
                kind: LeftOutKind::Book,
                book: Some(book),
                book_title: detail.row.title.clone(),
                text: None,
                reason: if unread_book {
                    text!("core-sync-highlights-left-out").to_owned()
                } else {
                    text!("core-sync-highlights-of-another-book").to_owned()
                },
                device_path: Some(device_key.clone()),
            });
        }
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

        // A stored highlight without a complete capture counts too: a later sync completes what an
        // earlier sync could not place.
        let mut captured: HashMap<String, AnnotationCapture> = HashMap::new();
        let mut library_texts: HashMap<String, String> = HashMap::new();
        let mut titles: HashMap<String, String> = HashMap::new();
        if self.direction == SyncDirection::FromDevice && !self.count_only {
            let stored = &known.captures;
            let complete = |id: &str| stored.get(id).is_some_and(|c| c.location.is_some());
            let (wanted, captured_before): (Vec<&DeviceAnnotation>, Vec<&DeviceAnnotation>) =
                on_device.iter().copied().partition(|a| {
                    !complete(&a.id) || by_id.get(a.id.as_str()).is_some_and(|c| new_words(c, a))
                });
            if !wanted.is_empty() {
                let library_epub =
                    anchor_file(detail, epub)?.map(|f| (f.path.as_path(), f.content_hash.as_str()));
                captured = match self.device {
                    // The library EPUB is gone. A capture without it has no anchor and still counts
                    // as complete, so no later sync would add the anchor.
                    _ if epub.is_some() && library_epub.is_none() => HashMap::new(),
                    // A book file that the disk cannot read stops the plan: a highlight never comes
                    // without its anchor because of a fault.
                    Ereader::Kobo(kobo) => kobo
                        .capture_checked_with(&wanted, library_epub, &mut self.finder)
                        .map_err(device_error)?,
                    Ereader::Kindle(kindle) => {
                        let (captures, texts) = kindle_capture(
                            kindle,
                            device_book,
                            (&wanted, &captured_before),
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
                    if let Some(title) = c.chapter_title {
                        titles.insert(id.clone(), title);
                    }
                    let capture = AnnotationCapture {
                        context: Some(c.context),
                        anchor: c.anchor,
                        location: c.location,
                    };
                    (id, capture)
                })
                .collect();
            }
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
                        chapter_title: (device_by_id[id.as_str()].chapter_title.clone())
                            .or_else(|| titles.get(id).cloned()),
                    });
                }
            }
        }

        let mut placer = None;
        let mut placer_error: Option<String> = None;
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
        // The time that calibre kept becomes the time of this e-reader. Otherwise, the time of
        // another e-reader would replace it.
        if !to_device
            && let Some(time) = state.time_on(self.key)
            && time.device.is_none()
            && Some(time.seconds) == device_book.time_spent_seconds
        {
            self.housekeeping.push(Event::TimeSpentRecorded {
                book,
                seconds: time.seconds,
                at: time.at,
                device: Some(self.key.to_owned()),
            });
        }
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
                    if annotation.chapter_title.is_none() {
                        annotation.chapter_title = titles.get(&id).cloned();
                    }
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
                    let mut annotation = device_by_id[id.as_str()].clone();
                    if annotation.chapter_title.is_none() {
                        annotation.chapter_title = titles.get(&id).cloned();
                    }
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
                    self.mark_newer(current.modified.or(current.created), annotation.modified);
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
                    // The Kobo has one row for each highlight ID, so an insert of this one fails.
                    let other_copy = self
                        .on_any_copy
                        .contains(id.as_str())
                        .then(|| text!("core-sync-highlight-in-another-copy").to_owned());
                    if let Some(reason) = other_copy.or_else(|| placer_error.clone()) {
                        self.leave_out_highlight(
                            (book, &device_key),
                            &title,
                            &annotation.text,
                            &reason,
                        );
                        continue;
                    }
                    if placer.is_none() {
                        let opened = match (anchor_file(detail, epub)?, self.device) {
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
                            from: version(&device_note, on_device.color.unwrap_or(color)),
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
                    self.mark_newer(
                        on_device.modified,
                        annotation.modified.or(annotation.created),
                    );
                }
                // The Kobo changes `DateModified` only with the note or the colour, which an update
                // carries, so the library keeps its date.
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
                            at: device_book.last_read,
                            was: state.status,
                        },
                        SyncDirection::ToDevice => Action::DeviceValues(BookChange {
                            read_status: Some(to.to_device()),
                            ..values.clone()
                        }),
                    };
                    self.push(book, &title, item, false, action);
                    // A reading keeps the status that the book has at that time.
                    let library_at = state.status_at.max(state.last_read);
                    match direction {
                        SyncDirection::FromDevice => {
                            self.mark_newer(library_at, device_book.last_read)
                        }
                        SyncDirection::ToDevice => {
                            self.mark_newer(device_book.last_read, library_at)
                        }
                    }
                }
                (direction, Change::Progress { from, to }) => {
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
                            read_at: to.last_read,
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
                // An e-reader counts its own time only: the time in the reader never goes to it.
                (SyncDirection::ToDevice, Change::TimeSpent { .. }) => {}
                (SyncDirection::FromDevice, Change::TimeSpent { to, .. }) => {
                    let time = DeviceTime {
                        device: Some(self.key.to_owned()),
                        seconds: to,
                        at: device_time,
                    };
                    let (from_label, to_label) =
                        time_labels(state.time_spent, state.time_spent_with(time));
                    let was = state.time_on(self.key).cloned();
                    let before = was.as_ref().map(|t| t.at);
                    let item = SyncItem::Field {
                        field: SyncField::TimeSpent,
                        from: from_label,
                        to: to_label,
                    };
                    let action = Action::LibraryTimeSpent {
                        seconds: to,
                        at: device_time,
                        was,
                    };
                    self.push(book, &title, item, false, action);
                    self.mark_newer(before, device_book.last_read);
                }
            }
        }
        self.plan_shelves(book, &title, device_book, &state.shelves);
        Ok(())
    }

    /// Device → Readwyn does not know the books of such a collection, so a book stays on the shelf.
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

    fn device_keeps_collection(&self, name: &str) -> bool {
        matches!(self.device, Ereader::Kobo(_)) && ryn_kobo::collections::is_system_collection(name)
    }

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
            || self.parts_left_out.contains(&Part::Collections)
        {
            return;
        }
        if device_book.content_id.is_empty() {
            return;
        }
        let empty = BTreeSet::new();
        let on_device = collections.get(&device_book.content_id).unwrap_or(&empty);
        let in_library: BTreeSet<String> = library_shelves.iter().cloned().collect();
        // Readwyn → Device keeps the names of the device as they are, so it changes the exact
        // collection.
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
            // The apply would refuse such a name and fail the whole sync.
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
            if self.direction == SyncDirection::ToDevice
                && self.device_keeps_collection(shelf)
                && let Ereader::Kobo(kobo) = self.device
            {
                self.left_out.push(LeftOutRow {
                    kind: LeftOutKind::Shelf,
                    book: Some(book),
                    book_title: title.to_owned(),
                    text: Some(shelf.clone()),
                    reason: ryn_kobo::collections::system_collection_reason(kobo.maker(), shelf),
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
            let item = SyncItem::TargetOnlyShelf {
                shelf: clean_text(shelf),
            };
            self.push(book, title, item, false, action);
        }
    }
}

fn kindle_capture(
    kindle: &ryn_kindle::KindleDevice,
    device_book: &DeviceBook,
    (wanted, captured_before): (&[&DeviceAnnotation], &[&DeviceAnnotation]),
    library_epub: Option<(&Path, &str)>,
    (stored, group): (&HashMap<&str, &Annotation>, &[&str]),
    finder: &mut FileFinder,
) -> ApiResult<(
    HashMap<String, ryn_device::Capture>,
    HashMap<String, String>,
)> {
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
        let found = ryn_kindle::capture::capture_by_text_near(
            library,
            hash,
            (&clipped, captured_before),
            &earlier,
        );
        for (id, (capture, text)) in found {
            captures.insert(id.clone(), capture);
            texts.insert(id, text);
        }
    }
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
        captures.extend(ryn_kindle::capture::captures(&text, library, &positioned));
    }
    Ok((captures, texts))
}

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

/// The page in `notes.txt` depends on the font settings of the device, so a highlight is found by
/// its text in the library's EPUB.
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

#[derive(Debug, Clone)]
struct AnchorPlace {
    title: Option<String>,
    chapter_index: u32,
    chapter_progress: f32,
}

impl AnchorPlace {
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

type Places = HashMap<(BookId, String), AnchorPlace>;

impl DeviceSync<'_> {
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

    pub(crate) fn ereader_at(&self, mount: &Path) -> ApiResult<Ereader> {
        if self.is_mtp_mirror(mount) {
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

    pub fn options_of_mount(&self, mount: &Path) -> ApiResult<DeviceOptions> {
        let key = self.ereader_at(mount).ok().and_then(|d| d.key());
        match key {
            Some(key) => self.host.device_options_for(&key),
            None => self.host.device_options(),
        }
    }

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
        let words = self.host.stored_words(Some(library))?;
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

    pub fn preview_sync_with(
        &self,
        library: &LibraryId,
        mount: &Path,
        direction: SyncDirection,
        options: &ryn_api::DeviceOptions,
    ) -> ApiResult<SyncPreview> {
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
        let _turn = self.host.device_sync_fields().device_sync_turn.lock();
        let mirror = self.mtp_write_turn(mount);
        self.mtp_refresh(mount)?;
        let device = self.ereader_at(mount)?;
        self.finish_stopped_writes(&device)?;
        self.mtp_write_back(mount)?;
        drop(mirror);
        let state = DeviceState::read(&device)?;
        let words = self.host.stored_words(Some(library))?;
        let skip_finished = options.skip_finished_when_reopened;
        let id = self
            .host
            .device_sync_fields()
            .next_preview
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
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
        let _turn = self.host.device_sync_fields().device_sync_turn.lock();
        let mount = self
            .host
            .device_sync_fields()
            .pending_sync
            .lock()
            .iter()
            .find(|p| p.id == preview && &p.library == library)
            .map(|p| p.mount.clone());
        let _mirror = mount.as_deref().and_then(|m| self.mtp_write_turn(m));
        if let Some(mount) = &mount {
            self.mtp_refresh_stale(mount)?;
        }
        let report = self.apply_sync_in_turn(library, preview, choices);
        // Within the turn: a preview that refreshes the mirror of an MTP device waits for these
        // changes.
        match mount {
            Some(mount) => self.after_device_write(&mount, report),
            None => report,
        }
    }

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
        let now = device.device_id_checked()?;
        if now != pending.device_id {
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
        // Before the first write: a fault at the open of an EPUB stops the sync before it changes
        // anything.
        let places = self.anchor_places(library, &chosen, &captures)?;
        let mut report = SyncReport::default();

        // The device changes come first, so that a device that is still adding books stops the sync
        // before anything is written.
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
                    let at = value_at.get(&change.content_id).copied();
                    match at.and_then(|at| values.get_mut(at)) {
                        Some(v) => {
                            v.read_status = v.read_status.or(change.read_status);
                            v.progress = v.progress.or(change.progress);
                            v.rating = v.rating.or(change.rating);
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
            kobo.check_layout().map_err(device_error)?;
            let adding = kobo.books_being_added().map_err(device_error)?;
            if !adding.is_empty() {
                return Err(ApiError::other(text!(
                    "core-sync-kobo-adding-files",
                    maker = kobo.maker(),
                    files = ryn_kobo::write::adding_list(&adding).as_str(),
                    count = adding.len()
                )));
            }
        }

        if let Some(id) = &pending.new_id {
            device.write_device_id(id)?;
        }

        let sync_record = |at: Timestamp| Event::SyncApplied {
            peer: pending.key.clone(),
            direction: Some(pending.direction),
            changes: chosen.len() as u32,
            unticked,
            left_out: pending.left_out,
            at,
        };
        // One append for all records: after a fault, the library is as before the sync or as after
        // it, never a part of it.
        let writes_device = !write.is_empty();
        let kobo_kind = match &device {
            Ereader::Kobo(kobo) => kobo.device_kind(),
            _ => ryn_kobo::DEVICE_KIND,
        };
        ryn_host::with_store(self.host, library, |store| {
            let mut states = HashMap::new();
            for (row, action) in &chosen {
                if changed_after_review(store, &mut states, (row, &pending.key), action)? {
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
                    (row.book, &pending.key, kobo_kind),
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
                    report.backup = written.made_backup().map(Path::to_path_buf);
                    if collections {
                        report.shelves_added += written.added;
                        report.shelves_removed += written.removed;
                        report.notice = Some(ryn_kindle::collections::restart_toast().to_owned());
                    }
                }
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

/// Runs before the app reads a file of an e-reader.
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

fn changed_after_review(
    store: &Store,
    states: &mut HashMap<BookId, ryn_store::ReadingState>,
    (row, device): (&SyncRow, &str),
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
            Ok(state_of(store, states, row.book)?.time_on(device) != was.as_ref())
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

/// All rows go in one append, so `states` and `shelves` hold what the rows before this one changed.
fn library_events(
    (host, store): (&dyn Host, &Store),
    states: &mut HashMap<BookId, ryn_store::ReadingState>,
    shelves: &mut HashMap<BookId, HashSet<String>>,
    (book, device, kobo_kind): (BookId, &str, &str),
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
                kobo_kind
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
            reading::device_status_events(book, current, state.to_library(), *at)
        }
        Action::LibraryProgress {
            percent,
            read_at,
            rest_estimate,
            ..
        } => {
            report.values_set += 1;
            let current = &*state_of(store, states, book)?;
            let percent = f32::from(*percent);
            let mut events =
                reading::device_progress_events(store, (book, current), device, percent, *read_at)?;
            if let Some(seconds) = rest_estimate {
                events.push(Event::RestEstimateRecorded {
                    book,
                    seconds: *seconds,
                    at: read_at.unwrap_or(now),
                });
            }
            events
        }
        Action::LibraryRating { quarters, at, .. } => {
            report.values_set += 1;
            let current = &*state_of(store, states, book)?;
            reading::rating_events(book, current, Some(*quarters), *at)?
        }
        Action::LibraryTimeSpent { seconds, at, .. } => {
            report.values_set += 1;
            vec![Event::TimeSpentRecorded {
                book,
                seconds: *seconds,
                at: *at,
                device: Some(device.to_owned()),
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

fn changes_reading(event: &Event) -> bool {
    matches!(
        event,
        Event::StatusSet { .. }
            | Event::ReadSet { .. }
            | Event::ProgressRecorded { .. }
            | Event::RatingSet { .. }
    )
}

/// Applies `events` to `state` as the cache applies them: the later rows of the same sync read
/// these values.
fn fold_reading(state: &mut ryn_store::ReadingState, events: &[Event]) {
    for event in events {
        match event {
            Event::StatusSet { status, at, .. } => {
                state.status = *status;
                state.status_at = *at;
            }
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
            Event::ProgressRecorded {
                percent,
                at,
                undated,
                ..
            } => {
                state.percent_read = Some(*percent);
                state.progress_at = Some(*at);
                if !undated {
                    state.last_read = Some(*at);
                }
            }
            Event::RatingSet { rating, at, .. } => {
                state.rating = *rating;
                state.rating_at = Some(*at);
            }
            _ => {}
        }
    }
}

fn identity_events(store: &Store, device: &Ereader, key: &str) -> ApiResult<Vec<Event>> {
    let unknown = store
        .cache()
        .registered_device(key)
        .map_err(store_error)?
        .is_none();
    registration(device, key, unknown.then(|| store.now()))
}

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

/// A newer version of Readwyn can have written the file, so Readwyn keeps it, and nothing writes to
/// the device.
fn check_id_file(device: &Ereader) -> ApiResult<()> {
    match ryn_device::identity::holds_unread_id(device.mount()) {
        Ok(false) => Ok(()),
        Ok(true) => Err(ApiError::other(text!("core-device-id-unreadable"))),
        Err(error) => Err(device_error(error)),
    }
}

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

struct DeviceIdentity {
    device_id: Option<String>,
    new_id: Option<String>,
    key: String,
    lacks: HashSet<DeviceFeature>,
}

impl DeviceIdentity {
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

struct LibrarySnapshot<'s> {
    version: u64,
    now: Timestamp,
    registered: Option<ryn_store::RegisteredDevice>,
    first_seen: Option<Timestamp>,
    library: Vec<ryn_device::calibre::LibraryBook>,
    matches: Vec<(BookId, &'s DeviceBook)>,
    books: HashMap<BookId, KnownBook>,
}

struct KnownBook {
    detail: ryn_api::BookDetail,
    state: ryn_store::ReadingState,
    captures: HashMap<String, AnnotationCapture>,
    language: Option<String>,
}

impl<'s> LibrarySnapshot<'s> {
    /// The caller holds the library lock: this reads no file of the device and parses no book.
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

#[cfg(any(test, feature = "test-support"))]
pub type PlanPause = std::sync::Arc<dyn Fn(&Path) + Send + Sync>;

#[cfg(any(test, feature = "test-support"))]
pub static PLAN_PAUSE: parking_lot::Mutex<Option<PlanPause>> = parking_lot::const_mutex(None);

/// The most builds of one plan while the library changes.
const MAX_BUILDS: usize = 3;

impl DeviceSync<'_> {
    /// The build runs without the library lock, so a change of the library during it makes the plan
    /// build again: a plan always comes from one state of the library.
    /// The counts lead to no apply, so the counts of the last build stand.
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
    // A send records the title as the library has it, which can be in another Unicode form
    // than the key of the device.
    let mut recorded: HashMap<BookId, String> = HashMap::new();
    for book in library {
        if let Some(path) = &book.device_path {
            recorded.insert(book.id, ryn_device::nfc(path));
        }
    }
    let is_recorded = |book: &BookId, key: &str| recorded.get(book) == Some(&ryn_device::nfc(key));
    let matches = snapshot.matches.as_slice();
    let mut by_book: HashMap<String, Vec<&DeviceAnnotation>> = HashMap::new();
    for annotation in &state.annotations {
        by_book
            .entry(annotation.book_key())
            .or_default()
            .push(annotation);
    }
    let mut unsure_books = state.unsure_books.clone();
    if matches!(device, Ereader::Tolino(_)) {
        unsure_books.extend(crate::tolino::leave_out_of_two_books(matches, &mut by_book));
    }

    let unwritten_parts = match direction {
        SyncDirection::ToDevice => state.unwritten_parts.as_slice(),
        SyncDirection::FromDevice => &[],
    };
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
        key,
        direction,
        skip_finished,
        count_only,
        now,
        housekeeping: Vec::new(),
        rows: Vec::new(),
        captures: Vec::new(),
        notes: state.notes.clone(),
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
        parts_left_out: [state.unread_parts.as_slice(), unwritten_parts].concat(),
        unread_highlights: state.unread_highlights,
        unread_books: &state.unread_books,
        unsure_books: &unsure_books,
        too_long: &state.too_long,
        books_too_long: &state.books_too_long,
        on_any_copy: state.annotations.iter().map(|a| a.id.as_str()).collect(),
        books_unread: Vec::new(),
        finder: FileFinder::new(),
        folders: FatFolders::default(),
    };
    // A library book can have two files on the device: an EPUB of an earlier send and the KEPUB of
    // a later one.
    let mut chosen: HashMap<BookId, usize> = HashMap::new();
    for (i, (book, device_book)) in matches.iter().enumerate() {
        let better = chosen.get(book).is_none_or(|&j| {
            let other = matches[j].1;
            match (
                is_recorded(book, &device_book.key()),
                is_recorded(book, &other.key()),
            ) {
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
        // A path that leaves the device is never recorded: a later send or removal would write or
        // delete outside the device.
        let path = device_book.key();
        if !is_recorded(book, &path) && device.is_safe_key(&path) {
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
    let mut left_out = Vec::new();
    let words_go = !planner.parts_left_out.contains(&Part::Words)
        && (direction == SyncDirection::FromDevice
            || !lacks.contains(&DeviceFeature::MyWordsToDevice));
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
        housekeeping: from_books,
        ..
    } = planner;
    housekeeping.extend(from_books);
    let unread = state.unread_parts.iter().map(|p| left_out_part(*p, true));
    let unwritten = unwritten_parts.iter().map(|p| left_out_part(*p, false));
    let mut left_out_rows: Vec<LeftOutRow> = unread.chain(unwritten).collect();
    left_out_rows.extend(left_out.iter().map(|w: &ryn_api::LeftOutWord| LeftOutRow {
        kind: LeftOutKind::Word,
        book: None,
        book_title: String::new(),
        text: Some(w.word.clone()),
        reason: w.reason.clone(),
        device_path: None,
    }));
    left_out_rows.extend(left_out_books);
    left_out_rows.extend(left_out_highlights);
    rows.sort_by(|(a, _), (b, _)| a.book_title.cmp(&b.book_title).then(a.id.cmp(&b.id)));
    let device_name = snapshot
        .registered
        .as_ref()
        .and_then(|r| r.name.clone().or_else(|| r.model.clone()))
        .or_else(|| device.model())
        .unwrap_or_else(|| device.name().to_owned());
    let device_name = clean_text(&device_name).trim().to_owned();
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
        placed_highlights: placed_highlights(&snapshot.books, &captures, &rows),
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
