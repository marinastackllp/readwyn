use ryn_text::text;
use std::path::Path;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::fault::Fault;
use ryn_api::reading_place::{end_of_chapter, open_place, percent_at};
use ryn_api::{
    ApiError, ApiResult, BookId, DeviceKind, ErrorKind, LibraryId, ListenSource, ReaderBook,
    ReadingPosition, RenderChapter, Timestamp,
};
use ryn_reader::ReaderDoc;
use ryn_store::{Event, Store};

use ryn_host::store::{detail_without_notes, reading_state, store_error};

use crate::ReadingHost;

pub(crate) struct OpenBook {
    library: LibraryId,
    book: BookId,
    content_hash: String,
    doc: Arc<Mutex<ReaderDoc>>,
}

pub(crate) type OpenBookSlot = Mutex<Option<OpenBook>>;

pub(crate) fn format_fault(path: &Path, error: &ryn_formats::FormatError) -> Option<Fault> {
    match error {
        ryn_formats::FormatError::Io(e) => Fault::of_io(path, e),
        _ => None,
    }
}

pub fn format_error(path: &Path, error: ryn_formats::FormatError) -> ApiError {
    match format_fault(path, &error) {
        Some(fault) => fault.error(),
        None => ApiError::other(error.into_error(path).message),
    }
}

/// For a file that no add replaces: an opened file, or an offline copy.
pub fn copy_format_error(path: &Path, error: ryn_formats::FormatError) -> ApiError {
    match format_fault(path, &error) {
        Some(fault) => fault.error(),
        None => ApiError::other(error.into_error_of_copy(path).message),
    }
}

/// Not a fault of the volume: that one ends, and a damaged or missing file of a book can stay so.
pub(crate) fn book_does_not_open(error: &ApiError) -> bool {
    error.kind == ErrorKind::Other || error.message == Fault::FileGone.message()
}

pub(crate) fn close_library(slot: &OpenBookSlot, library: &LibraryId) {
    let mut open = slot.lock();
    if open.as_ref().is_some_and(|o| &o.library == library) {
        *open = None;
    }
}

fn open_in(
    slot: &Option<OpenBook>,
    library: &LibraryId,
    book: BookId,
    hash: &str,
) -> Option<Arc<Mutex<ReaderDoc>>> {
    let open = slot.as_ref()?;
    if open.library == *library && open.book == book && open.content_hash == hash {
        Some(open.doc.clone())
    } else {
        None
    }
}

pub(crate) fn reader_step<T>(step: impl FnOnce() -> ApiResult<T>) -> ApiResult<T> {
    ryn_host::contained(|| {
        #[cfg(any(test, feature = "test-support"))]
        if READER_PANICS.get() {
            panic!("a defect of the reader, for a test");
        }
        step()
    })
    .unwrap_or_else(|| Err(ApiError::other(text!("core-reader-failed"))))
}

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    pub static READER_PANICS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn named_kind(key: &str, model: Option<&str>) -> DeviceKind {
    let kind = DeviceKind::of_key(key);
    if kind.maker_of(model) == DeviceKind::AndroidTolino.maker() {
        DeviceKind::AndroidTolino
    } else {
        kind
    }
}

/// The longest chapter of a reading position, in bytes. The chapter is a path in a ZIP archive, and
/// a name there has at most 65,535 bytes.
pub(crate) const MAX_POSITION_CHAPTER: usize = 65_535;

pub(crate) fn check_position(position: &ReadingPosition) -> ApiResult<()> {
    if position.chapter.len() > MAX_POSITION_CHAPTER {
        return Err(ApiError::invalid(format!(
            // Not UI text: an error for developers: a limit of the call.
            "The reading position names a chapter of {} bytes; a chapter has at most \
             {MAX_POSITION_CHAPTER}.",
            position.chapter.len()
        )));
    }
    Ok(())
}

impl dyn ReadingHost + '_ {
    /// `keep` is only for the open call of the reader: the other calls can come after the reader
    /// closes.
    /// Every library shares the two slots, so hold their locks only to look and to fill. The store
    /// can wait for minutes behind a send or a compaction.
    fn doc(
        &self,
        library: &LibraryId,
        book: BookId,
        keep: bool,
        remember: bool,
    ) -> ApiResult<(Arc<Mutex<ReaderDoc>>, String)> {
        let detail = self.with_store(library, |store| detail_without_notes(store, book))?;
        let epub = detail.reading_epub().ok_or_else(|| {
            ApiError::not_found(text!(
                "core-reader-no-epub",
                title = detail.row.title.as_str()
            ))
        })?;
        let hash = &epub.content_hash;
        if let Some(doc) = self.kept_doc(library, book, hash, keep) {
            return Ok((doc, hash.clone()));
        }
        // Take it before the open: a close of the library closes it first, then empties the slots
        // of the documents.
        let store_slot = self.store_slot(library);
        let images = self.paths().reader_images(library, hash);
        let doc = Arc::new(Mutex::new(reader_step(|| {
            ReaderDoc::open(&epub.path, &images).map_err(|e| format_error(&epub.path, e))
        })?));
        if !keep && !remember {
            return Ok((doc, hash.clone()));
        }
        let mut slot = self.reading_fields().reader.lock();
        let mut recent = self.reading_fields().recent.lock();
        if let Some(won) = open_in(&slot, library, book, hash) {
            return Ok((won, hash.clone()));
        }
        if remember && let Some(won) = open_in(&recent, library, book, hash) {
            if keep {
                *slot = recent.take();
            }
            return Ok((won, hash.clone()));
        }
        // A close of the library closes its store slot, then empties these slots under their locks.
        // If the store slot is still open here, the close empties them after this fill.
        if store_slot.is_none_or(|s| s.is_closed()) {
            return Ok((doc, hash.clone()));
        }
        let open = Some(OpenBook {
            library: library.clone(),
            book,
            content_hash: hash.clone(),
            doc: doc.clone(),
        });
        if keep {
            *slot = open;
        } else {
            *recent = open;
        }
        Ok((doc, hash.clone()))
    }

    fn kept_doc(
        &self,
        library: &LibraryId,
        book: BookId,
        hash: &str,
        keep: bool,
    ) -> Option<Arc<Mutex<ReaderDoc>>> {
        let mut slot = self.reading_fields().reader.lock();
        if let Some(doc) = open_in(&slot, library, book, hash) {
            return Some(doc);
        }
        let mut recent = self.reading_fields().recent.lock();
        let doc = open_in(&recent, library, book, hash)?;
        if keep {
            *slot = recent.take();
        }
        Some(doc)
    }

    pub fn open_doc(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<(Arc<Mutex<ReaderDoc>>, String)> {
        self.doc(library, book, false, false)
    }

    /// The chapters for the voice: `None` after the last one.
    pub fn chapters_of(
        &self,
        source: &ListenSource,
    ) -> ApiResult<impl Fn(u32) -> ApiResult<Option<RenderChapter>> + Send + Sync + use<>> {
        let (doc, not_read): (_, fn(&Path, _) -> _) = match source {
            ListenSource::Book { library, book } => {
                (self.open_doc(library, *book)?.0, format_error)
            }
            ListenSource::File(file) => (self.open_doc_of(*file)?, copy_format_error),
        };
        Ok(move |index| {
            let doc = doc.lock();
            if index as usize >= doc.chapters().len() {
                return Ok(None);
            }
            let chapter = doc.chapter(index as usize).map(Some);
            chapter.map_err(|e| not_read(doc.file(), e))
        })
    }

    pub(crate) fn open_doc_recent(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<(Arc<Mutex<ReaderDoc>>, String)> {
        self.doc(library, book, false, true)
    }

    pub(crate) fn reader_has_open(&self, library: &LibraryId, book: BookId) -> bool {
        self.reading_fields()
            .reader
            .lock()
            .as_ref()
            .is_some_and(|open| open.library == *library && open.book == book)
    }

    pub(crate) fn close_reader_book(&self, library: &LibraryId, book: BookId) {
        let mut slot = self.reading_fields().reader.lock();
        if slot
            .as_ref()
            .is_some_and(|open| open.library == *library && open.book == book)
        {
            *slot = None;
        }
        drop(slot);
        let mut recent = self.reading_fields().recent.lock();
        if recent
            .as_ref()
            .is_some_and(|open| open.library == *library && open.book == book)
        {
            *recent = None;
        }
    }

    pub(crate) fn open_reader_book(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<ReaderBook> {
        self.reader_book(library, book, true, true)
    }

    pub fn open_place_of(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<Option<ReadingPosition>> {
        Ok(self.reader_book(library, book, false, false)?.position)
    }

    pub fn reader_book_of(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        self.reader_book(library, book, false, true)
    }

    fn reader_book(
        &self,
        library: &LibraryId,
        book: BookId,
        keep: bool,
        remember: bool,
    ) -> ApiResult<ReaderBook> {
        let (doc, _) = self.doc(library, book, keep, remember)?;
        let (title, language, stored_at, percent, (progress_at, device), bookmarks, again) =
            self.with_store(library, |store| {
                let detail = self.detail(store, book)?;
                let stored_at = store
                    .cache()
                    .reading_position_at(book)
                    .map_err(store_error)?;
                let state = reading_state(store, book)?;
                let device = match state.progress_source {
                    Some(key) => {
                        let device = store.cache().registered_device(&key).map_err(store_error)?;
                        Some(named_kind(&key, device.and_then(|d| d.model).as_deref()))
                    }
                    None => None,
                };
                let progress_at = (state.progress_at, device);
                let language = detail.row.languages.first().cloned();
                // Not the status: a book with the status Read and a later progress of a device
                // opens at that progress.
                let percent = detail
                    .row
                    .percent_read
                    .filter(|_| !detail.row.read_to_end());
                let again = detail.row.read_to_end();
                Ok((
                    detail.row.title,
                    language,
                    stored_at,
                    percent,
                    progress_at,
                    detail.bookmarks,
                    again,
                ))
            })?;
        let doc = doc.lock();
        // A book that only a device read has a percent and no place (a Kobo gives
        // `___PercentRead`): it opens at that share of the book.
        let lengths = doc.chapter_lengths();
        let (mut position, place_at) = stored_at.unzip();
        let stored = position.as_ref().and_then(|p| {
            let index = u32::try_from(doc.chapter_index(&p.chapter)?).ok()?;
            Some((index, p.offset))
        });
        let later = percent.filter(|_| stored.is_none() || progress_at > place_at);
        let place = open_place(&lengths, stored, later);
        let mut opened_from_device = None;
        if place != stored
            && let Some((index, offset)) = place
            && let Some(chapter) = doc.chapters().get(index as usize)
        {
            position = Some(ReadingPosition {
                chapter: chapter.clone(),
                offset,
            });
            opened_from_device = device;
        }
        if again {
            position = None;
            opened_from_device = None;
        }
        let mut reader = ReaderBook {
            book,
            title,
            chapters: doc.chapters().to_vec(),
            chapter_lengths: lengths,
            toc: doc.toc().to_vec(),
            position,
            language: language.map(|code| doc.language(code)),
            bookmarks: Vec::new(),
            opened_from_device,
        };
        reader.set_bookmarks(bookmarks);
        Ok(reader)
    }

    /// The start of the book gives `None`: opening a book is not reading it.
    pub(crate) fn reading_percent(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<Option<f32>> {
        check_position(position)?;
        let (doc, _) = self.open_doc(library, book)?;
        let doc = doc.lock();
        let Some(index) = doc.chapter_index(&position.chapter) else {
            return Ok(None);
        };
        if index == 0 && position.offset == 0 {
            return Ok(None);
        }
        let lengths = doc.chapter_lengths();
        let index = index as u32;
        let offset = position.offset.min(end_of_chapter(&lengths, index));
        Ok(Some(percent_at(&lengths, index, offset) as f32))
    }

    pub fn render_chapter(
        &self,
        library: &LibraryId,
        book: BookId,
        index: u32,
    ) -> ApiResult<RenderChapter> {
        let (doc, hash) = self.open_doc(library, book)?;
        let (annotations, group) = self.with_store(library, |store| {
            let detail = self.detail(store, book)?;
            let group: Vec<String> = detail
                .file_group_hashes()
                .into_iter()
                .map(str::to_owned)
                .collect();
            Ok((detail.annotations, group))
        })?;
        let group: Vec<&str> = group.iter().map(String::as_str).collect();
        let doc = doc.lock();
        if index as usize >= doc.chapters().len() {
            return Err(ApiError::not_found(format!(
                // Not UI text: an error for developers: the reader asks only for a chapter of the book.
                "the book has no chapter {index}"
            )));
        }
        let (chapter, moved) = reader_step(|| {
            let mut chapter = doc
                .chapter(index as usize)
                .map_err(|e| format_error(doc.file(), e))?;
            let placed = doc.place_and_find_moved(index as usize, &group, &hash, &annotations);
            chapter.highlights = placed.highlights;
            Ok((chapter, placed.moved))
        })?;
        drop(doc);
        // A failed write keeps the old anchor, and the next build finds the highlight again.
        if !moved.is_empty() {
            let _ = self.store_moved_highlights(library, book, &moved);
        }
        Ok(chapter)
    }
}

/// An equal position is stored again if a later progress came: the reader would open at that
/// progress.
pub(crate) fn position_events(
    store: &Store,
    book: BookId,
    position: &ReadingPosition,
    at: Timestamp,
) -> ApiResult<Vec<Event>> {
    check_position(position)?;
    let stored = store
        .cache()
        .reading_position_at(book)
        .map_err(store_error)?;
    if let Some((stored, stored_at)) = stored
        && stored == *position
        && reading_state(store, book)?.progress_at <= Some(stored_at)
    {
        return Ok(Vec::new());
    }
    Ok(vec![Event::ReadingPositionSet {
        book,
        chapter: position.chapter.clone(),
        offset: position.offset,
        at,
    }])
}

#[cfg(any(test, feature = "test-support"))]
pub mod doors {
    use std::sync::Arc;

    use parking_lot::Mutex;
    use ryn_api::{ApiResult, BookId, LibraryId, ReaderBook};
    use ryn_reader::ReaderDoc;

    use crate::ReadingHost;

    pub fn open_doc_recent(
        host: &dyn ReadingHost,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<(Arc<Mutex<ReaderDoc>>, String)> {
        host.open_doc_recent(library, book)
    }

    pub fn reader_has_open(host: &dyn ReadingHost, library: &LibraryId, book: BookId) -> bool {
        host.reader_has_open(library, book)
    }

    pub fn open_reader_book(
        host: &dyn ReadingHost,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<ReaderBook> {
        host.open_reader_book(library, book)
    }
}

#[cfg(test)]
#[path = "reader_faults_tests.rs"]
mod reader_faults_tests;
