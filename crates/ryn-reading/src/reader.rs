//! The reader: a book's render tree, its highlights in place, and the reading position.

use ryn_text::text;
use std::path::Path;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::fault::Fault;
use ryn_api::reading_place::open_place;
use ryn_api::{
    ApiError, ApiResult, BookId, DeviceKind, LibraryId, ReaderBook, ReadingPosition, RenderChapter,
    Timestamp,
};
use ryn_reader::ReaderDoc;
use ryn_store::{Event, Store};

use ryn_host::store::{detail_without_notes, reading_state, store_error};

use crate::ReadingHost;

/// The book that the reader has open. The core keeps one, so turning pages does not open
/// the file again.
pub(crate) struct OpenBook {
    library: LibraryId,
    book: BookId,
    content_hash: String,
    doc: Arc<Mutex<ReaderDoc>>,
}

pub(crate) type OpenBookSlot = Mutex<Option<OpenBook>>;

/// The fault of the computer that stopped the read or the write of a book file at `path`,
/// if an error of the system stopped it (`docs/storage.md`, "Faults of the computer"). A
/// fault of the disk is not a damaged book.
pub(crate) fn format_fault(path: &Path, error: &ryn_formats::FormatError) -> Option<Fault> {
    match error {
        ryn_formats::FormatError::Io(e) => Fault::of_io(path, e),
        _ => None,
    }
}

/// The error of a book file at `path` that does not read: the message of its fault
/// (`format_fault`), else the error of the reader, for developers.
pub fn format_error(path: &Path, error: ryn_formats::FormatError) -> ApiError {
    match format_fault(path, &error) {
        Some(fault) => fault.error(),
        None => ApiError::other(error.to_string()),
    }
}

/// Closes the document in `slot` if it is a book of `library`: the library is deleted
/// (`Core::delete`).
pub(crate) fn close_library(slot: &OpenBookSlot, library: &LibraryId) {
    let mut open = slot.lock();
    if open.as_ref().is_some_and(|o| &o.library == library) {
        *open = None;
    }
}

/// The document in `slot` if it is `book` of `library` with the content `hash`.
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

/// Runs a step of the reader on a book file: the open of the book, or the build of a
/// chapter. A panic of the reader fails this step only, with an error
/// (`docs/security.md`): a call of the server or of the app on its main thread does not
/// end the process.
fn reader_step<T>(step: impl FnOnce() -> ApiResult<T>) -> ApiResult<T> {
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
    /// A test sets it on its own thread: each step of the reader on that thread panics
    /// ([`reader_step`]).
    pub static READER_PANICS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The longest chapter of a reading position, in bytes. The chapter is the path of a file
/// inside the EPUB or the name of a page inside a comic archive, and a name in a ZIP
/// archive (and a path name of the EPUB container) has at most 65,535 bytes. A position
/// comes from a client and goes into the append-only log, so a longer chapter is refused.
/// `docs/security.md` gives the rule.
pub(crate) const MAX_POSITION_CHAPTER: usize = 65_535;

/// Refuses a reading position that no book can have: a chapter longer than
/// [`MAX_POSITION_CHAPTER`].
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
    /// The document of a book: the open book if it is this book, else the book opened
    /// now. A book opened now is kept in the reader's slot only if `keep` is true. Only the
    /// reader's open call keeps a book there; the other calls can come after the reader
    /// closes. With `remember`, a call also uses and fills a slot of its own
    /// (`ReadingFields::recent`), so a series of such calls on one book opens its file once; only
    /// the calls that make highlights and `reader_book_of` fill the slot, every call looks in
    /// it, and closing the reader of the book empties it.
    ///
    /// The two slots are shared by every library, so a call holds their locks only to look
    /// in them and to fill them. The read of the detail waits for the store of the library
    /// (a send or a compaction can hold it for minutes), and the open of the book reads and
    /// parses all its text: both run with no lock of a slot. Two calls can then open one
    /// book at once: the first to fill a slot wins, and the other call takes its document.
    /// A close of the library that runs during the open has emptied the slots or empties
    /// them after the fill, so a closed library never gets a document back in a slot.
    fn doc(
        &self,
        library: &LibraryId,
        book: BookId,
        keep: bool,
        remember: bool,
    ) -> ApiResult<(Arc<Mutex<ReaderDoc>>, String)> {
        // Only the files and the title: the highlights of the book are not read here, so
        // the cost of a call does not grow with them (`docs/security.md`).
        let detail = self.with_store(library, |store| detail_without_notes(store, book))?;
        // The converted EPUB 3 of the file group, else the EPUB original.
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
        // The slot of the store of the library, taken before the open: a close of the
        // library closes it first, then empties the slots of the documents.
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
        // Another call that opened the book meanwhile and filled a slot first wins.
        if let Some(won) = open_in(&slot, library, book, hash) {
            return Ok((won, hash.clone()));
        }
        if remember && let Some(won) = open_in(&recent, library, book, hash) {
            if keep {
                *slot = recent.take();
            }
            return Ok((won, hash.clone()));
        }
        // A close of the library closes its store slot, then takes the locks of these
        // slots to empty them. So if the store slot is still open here, the close empties
        // them after this fill. If it is closed, the document goes to this call only.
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

    /// The document of `book` with the content `hash` in the reader's slot, else in the
    /// slot of `ReadingFields::recent`. With `keep`, a document of the second slot moves to the
    /// reader's slot. The two locks are held only for the look.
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

    /// The open book, or the book of the last call that remembered one, or the book opened
    /// now, without keeping it.
    pub fn open_doc(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<(Arc<Mutex<ReaderDoc>>, String)> {
        self.doc(library, book, false, false)
    }

    /// The open book, or the book of the last call that remembered one, or the book
    /// opened now and remembered (`ReadingFields::recent`). For the calls that make highlights: a
    /// peer that makes thousands of highlights opens the file once
    /// (`docs/security.md`).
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

    /// The place where the reader opens `book` now, without a reading session and
    /// without keeping the book open: a copy of the book on another Mac opens there.
    pub fn open_place_of(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<Option<ReadingPosition>> {
        Ok(self.reader_book(library, book, false, false)?.position)
    }

    /// The book as the reader opens it, without a reading session
    /// (`ReaderCalls::reader_book`). The calls that follow (its chapters, a search) do not
    /// open the file again.
    pub fn reader_book_of(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        self.reader_book(library, book, false, true)
    }

    /// The book as the reader opens it. `keep` and `remember` are those of `doc`.
    fn reader_book(
        &self,
        library: &LibraryId,
        book: BookId,
        keep: bool,
        remember: bool,
    ) -> ApiResult<ReaderBook> {
        let (doc, _) = self.doc(library, book, keep, remember)?;
        let (title, language, stored_at, percent, (progress_at, source), bookmarks, again) =
            self.with_store(library, |store| {
                let detail = self.detail(store, book)?;
                let stored_at = store
                    .cache()
                    .reading_position_at(book)
                    .map_err(store_error)?;
                let state = reading_state(store, book)?;
                // The time of the progress, and the device whose sync gave it.
                let progress_at = (state.progress_at, state.progress_source);
                let language = detail.row.languages.first().cloned();
                // Only the percent of a book that is not read to its end: a book at 100 %
                // opens at its start ("Read again", below). A book with the status Read and a
                // later progress of a device (a new read on the Kindle) opens at that
                // progress, as its main button "Continue reading" says. A later 0 %
                // ("Reading" again in the app, or "Set" 0 in the Details tab) moves the place
                // to the start.
                let percent = detail
                    .row
                    .percent_read
                    .filter(|_| !detail.row.read_to_end());
                // "Read again": a book read to its end opens at its start.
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
        // A progress that came later than the stored place (a device sync, or "Set" in the
        // Details tab) moves the place to the progress. A book that only a device read has
        // a percent and no place (a Kobo gives `___PercentRead`, `docs/devices/kobo.md`): it opens
        // at that share of its text, so that "Continue reading" continues. A progress of
        // the reader has the time of its own place, so a place without progress (the start
        // of the book) stays where the user left it.
        let lengths = doc.chapter_lengths();
        let (mut position, place_at) = stored_at.unzip();
        let stored = position.as_ref().and_then(|p| {
            let index = u32::try_from(doc.chapter_index(&p.chapter)?).ok()?;
            Some((index, p.offset))
        });
        let later = percent.filter(|_| stored.is_none() || progress_at > place_at);
        let place = open_place(&lengths, stored, later);
        // The reader says which device gave the place: only a progress of a sync of a Kobo
        // or a Kindle names one.
        let mut opened_from_device = None;
        if place != stored
            && let Some((index, offset)) = place
            && let Some(chapter) = doc.chapters().get(index as usize)
        {
            position = Some(ReadingPosition {
                chapter: chapter.clone(),
                offset,
            });
            opened_from_device = source.as_deref().map(DeviceKind::of_key);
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
            language,
            bookmarks: Vec::new(),
            opened_from_device,
        };
        reader.set_bookmarks(bookmarks);
        Ok(reader)
    }

    /// The progress at `position`, in whole percent of the book's text. The start of the
    /// book gives `None`: opening a book is not reading it.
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
        let total: u64 = lengths.iter().map(|l| *l as u64).sum();
        let before: u64 = lengths[..index].iter().map(|l| *l as u64).sum::<u64>()
            + position.offset.min(lengths[index]) as u64;
        Ok((before * 100)
            .checked_div(total)
            .map(|percent| percent.min(100) as f32))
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
        // A chapter reads the EPUB and writes its images to the images folder of the book.
        let images = self.paths().reader_images(library, &hash);
        let (chapter, moved) = reader_step(|| {
            let mut chapter = doc
                .chapter(index as usize)
                .map_err(|e| format_error(&images, e))?;
            let placed = doc.place_and_find_moved(index as usize, &group, &hash, &annotations);
            chapter.highlights = placed.highlights;
            Ok((chapter, placed.moved))
        })?;
        drop(doc);
        // A highlight that the reader found at a new place is stored there
        // (`docs/storage.md`, "Highlight anchors"). A failed write keeps the old anchor:
        // the chapter shows all the same, and the next build finds the highlight again.
        if !moved.is_empty() {
            let _ = self.store_moved_highlights(library, book, &moved);
        }
        Ok(chapter)
    }
}

/// The record that stores a reading position at `at`, unless it equals the stored one and
/// no progress came later than the stored one (the reader would then open at that
/// progress, not where the user is now). A position that [`check_position`] refuses
/// gives an error.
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

/// The private calls of the reader that the tests of `Core` in `ryn-core` make
/// (`crates/ryn-core/src/hosts/reading_*_tests.rs`). Only the feature `test-support` gives
/// them.
#[cfg(any(test, feature = "test-support"))]
pub mod doors {
    use std::sync::Arc;

    use parking_lot::Mutex;
    use ryn_api::{ApiResult, BookId, LibraryId, ReaderBook};
    use ryn_reader::ReaderDoc;

    use crate::ReadingHost;

    /// The open book, or the book of the last call that remembered one (`open_doc_recent`).
    pub fn open_doc_recent(
        host: &dyn ReadingHost,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<(Arc<Mutex<ReaderDoc>>, String)> {
        host.open_doc_recent(library, book)
    }

    /// True if the reader has `book` open (`reader_has_open`).
    pub fn reader_has_open(host: &dyn ReadingHost, library: &LibraryId, book: BookId) -> bool {
        host.reader_has_open(library, book)
    }

    /// The book as the reader opens it, kept open (`open_reader_book`).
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
