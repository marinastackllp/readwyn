//! Adding book files and counting words.

use ryn_text::text;
use std::path::{Path, PathBuf};

use ryn_api::language_code::three_letter;
use ryn_api::{
    AddProgress, AddReport, AddStep, ApiError, ApiResult, BookDetail, BookId, Format, LibraryId,
    WordCountReport,
};
use ryn_formats::EmbeddedMetadata;
use ryn_formats::comic::ComicScan;
use ryn_parse::clean::clean_value;
use ryn_store::{BlobRef, BlobStore, Event, Store, UncheckedFile};

pub(crate) use ryn_host::add_files::{AddMode, Review};
use ryn_match::duplicates::{self, Facts, Keys, MatchIndex};
use ryn_match::files;
use ryn_match::print;

use ryn_host::store::{StoreLock, lock_store, store_error};

use crate::AddHost;

/// What [`add_files_for`] gives the caller of a comic that it added: the blob of the archive
/// and the scan, so the core keeps the page list without a second scan.
pub(crate) type OnComic<'a> = &'a mut dyn FnMut(&BlobRef, &ComicScan);

/// What [`add_files_for`] tells its caller after each change of its progress: the files
/// that are done, the files of the run, and the step of the current file.
pub(crate) type OnProgress<'a> = &'a mut dyn FnMut(AddProgress);

/// The spine image of a book file (`book_file_spine` of `ryn-spines`). A function pointer,
/// because `add_file` runs without the core.
pub type SpineReader = fn(&Path, Format) -> Option<ryn_api::SpinePreview>;

/// What [`add_file`] tells the loop of [`add_files_for`] while it adds one file, and the
/// spine reader that it calls.
struct Hooks<'a> {
    /// A comic that it added.
    on_comic: OnComic<'a>,
    /// The step of the file, each time that it changes.
    on_step: &'a mut dyn FnMut(AddStep),
    /// The spine image of a book file.
    spine: SpineReader,
}

pub(crate) enum Added {
    New(BookId),
    Existing(BookId),
    /// The file is not a book, for a reason that is not an error.
    Skipped(ryn_api::SkipReason),
    /// The file looks like a book of the library: it waits for the review.
    Review(Review),
    /// The file became another format of a book ("Add to that book").
    Joined(BookId),
}

/// The title of a book file without a title of its own, from its file name `stem`. A name
/// without a space is a slug: its hyphens and underscores are spaces, a last part
/// "pg" and digits (the number of a Project Gutenberg file) goes, and a slug in small
/// letters gets a capital first letter. "the-first-six-books-of-euclid-pg21076" gives
/// "The first six books of euclid". A name with a space stays as it is.
fn title_from_file_name(stem: &str) -> String {
    let stem = stem.trim();
    if stem.contains(' ') {
        return stem.to_owned();
    }
    let mut words: Vec<&str> = stem.split(['-', '_']).filter(|w| !w.is_empty()).collect();
    let gutenberg = |word: &str| {
        word.len() > 2
            && word.get(..2).is_some_and(|p| p.eq_ignore_ascii_case("pg"))
            && word.bytes().skip(2).all(|b| b.is_ascii_digit())
    };
    if words.len() > 1 && words.last().is_some_and(|w| gutenberg(w)) {
        words.pop();
    }
    let title = words.join(" ");
    if title.is_empty() {
        return stem.to_owned();
    }
    if title.chars().any(char::is_uppercase) {
        return title;
    }
    let mut chars = title.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => title,
    }
}

fn title_and_authors(metadata: &EmbeddedMetadata, path: &Path) -> (String, Vec<String>) {
    let title = metadata
        .title
        .clone()
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| {
            // The name of the file gets the clean text rule, as the metadata does.
            path.file_stem()
                .and_then(|s| clean_value(&title_from_file_name(&s.to_string_lossy())))
                // Not UI text: the stored title of a book without a title, a value of the library.
                .unwrap_or_else(|| "Untitled".to_owned())
        });
    // "Thoreau, Henry David" of a book file is stored as "Henry David Thoreau".
    let mut authors: Vec<String> = metadata
        .authors
        .iter()
        .filter(|a| !a.trim().is_empty())
        .map(|a| ryn_api::author_name::first_name_first(a))
        .collect();
    if authors.is_empty() {
        // The stored name of a book without an author, which the store compares
        // (`ryn_store::author_sort`). Not UI text: a value of the library.
        authors.push("Unknown".to_owned());
    }
    (title, authors)
}

/// The match keys of a file from its embedded metadata, without its text.
fn file_keys(
    metadata: &EmbeddedMetadata,
    path: &Path,
    comic: bool,
    volume: Option<String>,
) -> Keys {
    let (title, authors) = title_and_authors(metadata, path);
    let language = metadata.languages.first().map(|l| three_letter(l));
    duplicates::keys(&Facts {
        title: &title,
        authors: &authors,
        language: language.as_deref(),
        isbn: metadata.identifiers.get("isbn").map(String::as_str),
        edition: metadata.identifiers.get("openlibrary").map(String::as_str),
        work_id: metadata
            .identifiers
            .get("openlibrary_work")
            .map(String::as_str),
        print: None,
        series: metadata.series.as_ref().map(|s| (s.name.as_str(), s.index)),
        volume: volume.as_deref(),
        comic,
    })
}

fn review(
    metadata: &EmbeddedMetadata,
    path: &Path,
    format: Format,
    (book, strength): (BookId, ryn_api::health::MatchStrength),
) -> Added {
    let (title, authors) = title_and_authors(metadata, path);
    Added::Review(Review {
        book,
        strength,
        title,
        authors,
        format,
    })
}

/// The match index of the library, made at the first file that needs it.
pub(crate) type Index = Option<MatchIndex>;

/// The match index in `index`. The first file that needs it takes the store to read the
/// rows of the library, and makes the index without the store.
fn match_index<'a, S: StoreAccess>(
    store: &mut S,
    index: &'a mut Index,
) -> ApiResult<&'a mut MatchIndex> {
    if index.is_none() {
        let rows = store.with(|store| store.cache().health_rows().map_err(store_error))?;
        *index = Some(MatchIndex::new(&rows));
    }
    Ok(index
        .as_mut()
        .expect("the index is set above if it was empty"))
}

/// The match that `find` gives for a file. Another call can remove a book after the index
/// was made: a match with such a book makes the index again.
fn live_match<S: StoreAccess>(
    store: &mut S,
    index: &mut Index,
    find: impl Fn(&MatchIndex) -> Option<(BookId, ryn_api::health::MatchStrength)>,
) -> ApiResult<Option<(BookId, ryn_api::health::MatchStrength)>> {
    while let Some(found) = find(match_index(store, index)?) {
        if store.with(|store| store.cache().book_exists(found.0).map_err(store_error))? {
            return Ok(Some(found));
        }
        *index = None;
    }
    Ok(None)
}

/// How "Add books" reaches the store of a library. "Add books" takes the store only to
/// check for a duplicate, to read the rows of the match index, and to append the
/// records. It reads, parses, converts, and checks each file without the store: a slow
/// book file then does not block the other callers of the library, and a parser that
/// panics cannot poison the library lock.
pub(crate) trait StoreAccess {
    fn with<T>(&mut self, f: impl FnOnce(&mut Store) -> ApiResult<T>) -> ApiResult<T>;
}

impl StoreAccess for &mut Store {
    fn with<T>(&mut self, f: impl FnOnce(&mut Store) -> ApiResult<T>) -> ApiResult<T> {
        f(self)
    }
}

/// The shared store of a library: each [`StoreAccess::with`] takes its lock.
impl StoreAccess for &StoreLock {
    fn with<T>(&mut self, f: impl FnOnce(&mut Store) -> ApiResult<T>) -> ApiResult<T> {
        let mut store = lock_store(self)?;
        f(&mut store)
    }
}

enum Parsed {
    Book {
        format: Format,
        metadata: Box<EmbeddedMetadata>,
    },
    Comic {
        format: Format,
        scan: Box<ComicScan>,
        metadata: Box<EmbeddedMetadata>,
    },
    Skipped(ryn_api::SkipReason),
}

/// The conversion of a book file, with the converted EPUB 3 stored as a blob. `epub`
/// keeps the bytes until the records are appended, so that the blob can be put again
/// (see [`restore_blobs`]).
enum Conversion {
    NotNeeded,
    Converted {
        blob: BlobRef,
        size: u64,
        epub: Vec<u8>,
        /// The notes of the converter: not empty for a conversion in part.
        notes: Vec<ryn_api::conversion::ConversionNote>,
    },
    Failed(ryn_api::conversion::ConversionFailure),
}

/// What a book file (not a comic) gives besides its metadata: its conversion, its voice,
/// its word count, and the fingerprint of its text. All of it is made without the store.
struct Derived {
    conversion: Conversion,
    /// The `VoiceDetected` record, made before the book has its ID: [`voice_for`] gives
    /// it the ID.
    voice: Event,
    words: Option<u64>,
    /// The text fingerprint of Library health.
    print: Option<String>,
}

/// The book ID of a record that is made before the book has its ID.
const PENDING_BOOK: BookId = BookId(0);

/// `voice`, a `VoiceDetected` record made for [`PENDING_BOOK`], for `book`.
fn voice_for(book: BookId, voice: Event) -> Event {
    match voice {
        Event::VoiceDetected {
            voice,
            source,
            rules,
            ..
        } => Event::VoiceDetected {
            book,
            voice,
            source,
            rules,
        },
        other => other,
    }
}

pub(crate) use ryn_host::contained;

/// Reads the format and the metadata of a file, or the scan of a comic archive.
fn parse(path: &Path) -> ApiResult<Parsed> {
    let format = ryn_formats::detect_format(path)
        .ok_or_else(|| ApiError::invalid(text!("core-not-a-book-file")))?;
    // A file that only its extension names a PDF, without the PDF header, is no book
    // file: the reader of PDF files reads no file without the header (for example, a JPEG
    // image named `.pdf`).
    if format == Format::Pdf && matches!(ryn_formats::pdf::file_has_header(path), Ok(false)) {
        return Err(ApiError::invalid(text!("core-not-a-book-file")));
    }
    if format.is_comic() {
        // A comic does not convert: its archive is its only file. Its metadata comes from
        // `ComicInfo.xml`. An archive without a page image does not add.
        let scan = match ryn_formats::comic::scan(path, format) {
            Ok(scan) => scan,
            Err(ryn_formats::FormatError::NoPages) => {
                return Ok(Parsed::Skipped(ryn_api::SkipReason::NoPages));
            }
            Err(e) => return Err(read_error(path, format, e, comic_reason)),
        };
        let metadata = Box::new(ryn_formats::comic::metadata(&scan));
        return Ok(Parsed::Comic {
            format,
            scan: Box::new(scan),
            metadata,
        });
    }
    // A book file whose metadata does not read is damaged, for example cut short: the
    // refusal is a message of `locales/en/`, not the bare error of the reader.
    // A fault of the computer gives the message of its fault ([`read_error`]).
    let metadata = ryn_formats::read_metadata(path, format).map_err(|e| {
        read_error(path, format, e, |e| {
            log::warn!("a book file does not read: {}: {e}", path.display());
            text!("core-file-does-not-read").to_owned()
        })
    })?;
    Ok(Parsed::Book {
        format,
        metadata: Box::new(metadata),
    })
}

/// The error of a book file at `path` that does not read. A fault of the computer (a file
/// that is gone, a disk error) gives the message of the fault, and a file with copy
/// protection gives its own message; any other error is a file that the reader refuses, with
/// the reason that `reason` gives.
fn read_error(
    path: &Path,
    format: Format,
    error: ryn_formats::FormatError,
    reason: impl FnOnce(ryn_formats::FormatError) -> String,
) -> ApiError {
    if let ryn_formats::FormatError::Io(e) = &error
        && let Some(fault) = ryn_api::fault::Fault::of_io(path, e)
    {
        return fault.error();
    }
    if matches!(ryn_formats::is_protected(path, format), Ok(true)) {
        return ApiError::invalid(text!("core-file-protected"));
    }
    ApiError::invalid(reason(error))
}

/// Runs `convert`, the conversion of a book file of `format`. If the format converts, the
/// step is Converting just before the conversion, and Reading again after it.
fn converting<T>(
    on_step: &mut dyn FnMut(AddStep),
    format: Format,
    convert: impl FnOnce() -> T,
) -> T {
    if !format.converts_on_add() {
        return convert();
    }
    on_step(AddStep::Converting);
    let result = convert();
    on_step(AddStep::Reading);
    result
}

/// Converts a book file without the store. The converted EPUB 3 becomes a blob (step 1
/// of the write order). It gives the conversion and the path of the converted EPUB 3. A
/// MOBI book that the converter finds damaged is refused: the reader reads a MOBI book only
/// through its conversion, so the book would have no text.
fn convert_file(
    path: &Path,
    format: Format,
    blobs: &BlobStore,
) -> ApiResult<(Conversion, Option<PathBuf>)> {
    // Readwyn converts at import: an older format gets its converted EPUB 3. A panic of
    // the converter is the defined fallback of a file that does not convert. A file that
    // does not read stops the add with the message of the fault: the book must not keep
    // the record of a conversion that failed only because the disk failed.
    let outcome = match contained(|| crate::conversion::convert_stored(path)) {
        Some(outcome) => outcome?,
        None => crate::conversion::Outcome::Failed(
            ryn_api::conversion::ConversionFailure::ConverterFailed,
        ),
    };
    Ok(match outcome {
        crate::conversion::Outcome::NotNeeded => (Conversion::NotNeeded, None),
        crate::conversion::Outcome::Damaged(reason) if format == Format::Mobi => {
            log::warn!("a MOBI file does not convert: {reason:?}");
            return Err(ApiError::invalid(text!("core-file-does-not-read")));
        }
        crate::conversion::Outcome::Failed(reason)
        | crate::conversion::Outcome::Damaged(reason) => (Conversion::Failed(reason), None),
        crate::conversion::Outcome::Converted { epub, notes } => {
            let blob = blobs.put_bytes(&epub, "epub").map_err(store_error)?;
            let converted = blobs.path(&blob);
            let size = epub.len() as u64;
            (
                Conversion::Converted {
                    blob,
                    size,
                    epub,
                    notes,
                },
                Some(converted),
            )
        }
    })
}

/// Converts a book file, reads its text, and detects its voice, its word count, and the
/// fingerprint of its text. `on_step` gets the step of the conversion.
fn derive(
    path: &Path,
    format: Format,
    metadata: &EmbeddedMetadata,
    blobs: &BlobStore,
    on_step: &mut dyn FnMut(AddStep),
) -> ApiResult<Derived> {
    let (conversion, converted) =
        converting(on_step, format, || convert_file(path, format, blobs))?;
    // The local word count and the voice come from the text when a book is added. A
    // file without text keeps no count. They read the converted EPUB 3 if there is one:
    // it reads every older format.
    let read = || match &converted {
        Some(epub) => ryn_formats::extract_text(epub, Format::Epub),
        None => ryn_formats::extract_text(path, format),
    };
    // A read that the disk failed is not a file without text: it is read once more, and a second
    // failure stops the add with the message of the fault, so that no book keeps a missing count.
    let text = match contained(|| match read() {
        Err(ryn_formats::FormatError::Io(_)) => read(),
        other => other,
    }) {
        Some(Err(ryn_formats::FormatError::Io(e))) => {
            return Err(ryn_host::config::io_error(path, e));
        }
        Some(result) => result.ok(),
        None => None,
    };
    // The voice and the word count read the whole text, so they also run without the
    // store. If the voice detection panics on the text, the voice comes from the
    // metadata only, as for a comic.
    let language = metadata.languages.first().map(|l| three_letter(l));
    let isbn = metadata.identifiers.get("isbn");
    let detect = |text: &str| {
        ryn_host::voice::voice_event(PENDING_BOOK, language.as_deref(), isbn, metadata, text)
    };
    let voice =
        contained(|| detect(text.as_deref().unwrap_or_default())).unwrap_or_else(|| detect(""));
    let words = contained(|| text.as_deref().map(ryn_formats::count_words))
        .flatten()
        .filter(|&words| words > 0);
    // Library health reads the text now, so the panel does not read it again.
    let print = contained(|| text.as_deref().and_then(print::fingerprint)).flatten();
    Ok(Derived {
        conversion,
        voice,
        words,
        print,
    })
}

/// What Library health reads of a file that the library just got, read without the store,
/// so the panel does not read it again. A read that panics gives nothing: the panel reads
/// that file later.
fn health_read(file: UncheckedFile, path: &Path) -> Option<files::Read> {
    contained(|| files::read(file, path))
}

/// The file checks of an EPUB original, read without the store.
fn epub_read(format: Format, blob: &BlobRef, path: &Path) -> Option<files::Read> {
    if format != Format::Epub {
        return None;
    }
    health_read(UncheckedFile::Epub { blob: blob.clone() }, path)
}

/// Puts each blob of a file again if it is gone. The file is read, converted, and put
/// without the store; meanwhile compaction (which holds the store) can delete a blob
/// that only removed books used, for example the same file added again. The records
/// must not name a blob that does not exist. A put that gives another blob (the file
/// changed meanwhile) fails the file.
fn restore_blobs(
    blobs: &BlobStore,
    path: &Path,
    format: Format,
    source: &BlobRef,
    conversion: Option<&Conversion>,
    cover: Option<(&BlobRef, &ryn_formats::Cover)>,
) -> ApiResult<()> {
    keep_blob(blobs, source, || blobs.put_file(path, format.extension()))?;
    if let Some(Conversion::Converted { blob, epub, .. }) = conversion {
        keep_blob(blobs, blob, || blobs.put_bytes(epub, "epub"))?;
    }
    if let Some((blob, embedded)) = cover {
        keep_blob(blobs, blob, || {
            blobs.put_bytes(&embedded.bytes, &embedded.extension)
        })?;
    }
    Ok(())
}

/// Puts `blob` again with `put` if the blob store does not hold it.
fn keep_blob(
    blobs: &BlobStore,
    blob: &BlobRef,
    put: impl FnOnce() -> Result<BlobRef, ryn_store::StoreError>,
) -> ApiResult<()> {
    if blobs.contains(blob) {
        return Ok(());
    }
    if put().map_err(store_error)? != *blob {
        return Err(ApiError::other(text!("core-file-changed-while-added")));
    }
    Ok(())
}

/// The size of the stored file of `blob`. The record of a format gives the size of the blob,
/// not of the file that the user added: that file can be gone after the blob was written (a
/// disk that left, a file that another program moved), and a book never gets the size 0 of
/// a file that is gone.
fn stored_size(blobs: &BlobStore, blob: &BlobRef) -> ApiResult<u64> {
    let path = blobs.path(blob);
    std::fs::metadata(&path)
        .map(|m| m.len())
        .map_err(|e| ryn_host::config::io_error(&path, e))
}

/// Adds one file in its mode. Only the duplicate check, the rows of the match index, the
/// check of the blobs, and the append take the store: the file is read, parsed,
/// converted, and checked without it. `hooks` get each comic that it adds and the step of
/// the file.
fn add_file<S: StoreAccess>(
    store: &mut S,
    blobs: &BlobStore,
    path: &Path,
    service_schemes: &[&str],
    hooks: &mut Hooks<'_>,
    mode: AddMode,
    matches: &mut Index,
) -> ApiResult<Added> {
    let parsed = contained(|| parse(path))
        .unwrap_or_else(|| Err(ApiError::invalid(text!("core-reader-failed"))))?;
    let (format, metadata, scan) = match parsed {
        Parsed::Skipped(reason) => return Ok(Added::Skipped(reason)),
        Parsed::Book { format, metadata } => (format, *metadata, None),
        Parsed::Comic {
            format,
            scan,
            metadata,
        } => (format, *metadata, Some(*scan)),
    };
    let metadata = without_service_identifiers(metadata, service_schemes);
    // The same file is a duplicate before anything is stored. A file that does not come in
    // stores no blob.
    let hashed = blobs
        .hash_file(path, format.extension())
        .map_err(store_error)?;
    let existing =
        store.with(|store| store.cache().book_with_blob(&hashed).map_err(store_error))?;
    if let Some(existing) = existing {
        return Ok(Added::Existing(existing));
    }
    if let AddMode::Into(book) = mode {
        return add_format(store, blobs, path, format, book, &mut *hooks.on_step);
    }
    let volume = scan
        .as_ref()
        .and_then(|scan| scan.info.as_ref())
        .and_then(|i| i.volume)
        .map(|v| v.to_string());
    let mut keys = file_keys(&metadata, path, scan.is_some(), volume);
    if mode == AddMode::Check {
        if scan.is_none() {
            let found = live_match(store, matches, |index| index.find_by_details(&keys))?;
            if let Some(found) = found {
                return Ok(review(&metadata, path, format, found));
            }
            keys.print = contained(|| {
                ryn_formats::extract_text(path, format)
                    .ok()
                    .and_then(|text| print::fingerprint(&text))
            })
            .flatten()
            .map(|p| print::keys(&p))
            .unwrap_or_default();
        }
        if let Some(found) = live_match(store, matches, |index| index.find(&keys))? {
            return Ok(review(&metadata, path, format, found));
        }
    }
    // Step 1 of the write order: the blob.
    let blob = blobs
        .put_file(path, format.extension())
        .map_err(store_error)?;
    let size = stored_size(blobs, &blob)?;
    let derived = match &scan {
        Some(_) => None,
        None => Some(derive(path, format, &metadata, blobs, &mut *hooks.on_step)?),
    };
    let cover = match &metadata.cover {
        Some(cover) => Some(
            blobs
                .put_bytes(&cover.bytes, &cover.extension)
                .map_err(store_error)?,
        ),
        None => None,
    };
    // The spine image of a book file, read without the store. A comic has none.
    let spine = match &scan {
        Some(_) => None,
        None => (hooks.spine)(path, format),
    };
    let spine_blob = match &spine {
        Some(spine) => Some(
            blobs
                .put_bytes(&spine.bytes, &spine.extension)
                .map_err(store_error)?,
        ),
        None => None,
    };
    // Library health reads a book file now (not a comic), so the panel does not read it
    // again: the fingerprint of the text (of the converted EPUB 3 if there is one), the
    // file checks of an EPUB, and the size of the cover.
    let text_print = derived.as_ref().and_then(|derived| derived.print.clone());
    let mut reads = Vec::new();
    if let Some(derived) = &derived {
        let text_blob = match &derived.conversion {
            Conversion::Converted { blob, .. } => blob.clone(),
            _ => blob.clone(),
        };
        reads.push(files::Read::Print(text_blob, derived.print.clone()));
        reads.extend(epub_read(format, &blob, path));
        if let Some(cover) = &cover {
            let file = UncheckedFile::Cover {
                blob: cover.clone(),
            };
            reads.extend(health_read(file, &blobs.path(cover)));
        }
    }
    let added = store.with(|store| {
        // Another caller may have added the same file meanwhile.
        if let Some(existing) = store.cache().book_with_blob(&blob).map_err(store_error)? {
            return Ok(Added::Existing(existing));
        }
        restore_blobs(
            store.blobs(),
            path,
            format,
            &blob,
            derived.as_ref().map(|derived| &derived.conversion),
            cover.as_ref().zip(metadata.cover.as_ref()),
        )?;
        if let (Some(blob), Some(spine)) = (&spine_blob, &spine) {
            keep_blob(store.blobs(), blob, || {
                store.blobs().put_bytes(&spine.bytes, &spine.extension)
            })?;
        }
        let book = store.next_book_id().map_err(store_error)?;
        let original_name = path
            .file_name()
            .and_then(|n| clean_value(&n.to_string_lossy()));
        let mut events = metadata_events(book, &metadata, path, store.now());
        events.push(Event::FormatAdded {
            book,
            format,
            blob: blob.clone(),
            size,
            original_name,
        });
        match (&scan, derived) {
            (Some(scan), _) => events.extend(comic_events(book, &metadata, cover.clone(), scan)),
            (None, Some(derived)) => {
                events.extend(book_events(book, &blob, cover.clone(), derived))
            }
            (None, None) => {}
        }
        if let (Some(blob), Some(spine)) = (&spine_blob, &spine) {
            events.push(Event::SpineSet {
                book,
                spine: Some(blob.clone()),
                origin: Some(ryn_api::SpineOrigin::BookFile),
                width: spine.width,
                height: spine.height,
            });
        }
        // Steps 2 and 3: append and flush the records, then apply them.
        store.append(events).map_err(store_error)?;
        let _ = files::keep(store, reads);
        Ok(Added::New(book))
    })?;
    if let Added::New(book) = &added {
        if let Some(scan) = &scan {
            (hooks.on_comic)(&blob, scan);
        }
        if let Some(index) = matches.as_mut() {
            if keys.print.is_empty() {
                keys.print = text_print.as_deref().map(print::keys).unwrap_or_default();
            }
            index.insert(*book, &keys);
        }
    }
    Ok(added)
}

/// "Add to that book": the file becomes another format of `book`, with its converted
/// EPUB 3. The details of the book stay. The file is converted and checked without the
/// store. `on_step` gets the step of the conversion.
fn add_format<S: StoreAccess>(
    store: &mut S,
    blobs: &BlobStore,
    path: &Path,
    format: Format,
    book: BookId,
    on_step: &mut dyn FnMut(AddStep),
) -> ApiResult<Added> {
    store.with(|store| can_add_format(store, book, format))?;
    let blob = blobs
        .put_file(path, format.extension())
        .map_err(store_error)?;
    let size = stored_size(blobs, &blob)?;
    let conversion = if format.is_comic() {
        None
    } else {
        Some(converting(on_step, format, || convert_file(path, format, blobs))?.0)
    };
    // Library health checks an EPUB now, so the panel does not read it again.
    let reads: Vec<files::Read> = epub_read(format, &blob, path).into_iter().collect();
    store.with(|store| {
        // Another caller may have changed the book, or added the same file, meanwhile.
        if let Some(existing) = store.cache().book_with_blob(&blob).map_err(store_error)? {
            return Ok(Added::Existing(existing));
        }
        can_add_format(store, book, format)?;
        restore_blobs(
            store.blobs(),
            path,
            format,
            &blob,
            conversion.as_ref(),
            None,
        )?;
        let original_name = path
            .file_name()
            .and_then(|n| clean_value(&n.to_string_lossy()));
        let mut events = vec![Event::FormatAdded {
            book,
            format,
            blob: blob.clone(),
            size,
            original_name,
        }];
        events.extend(conversion.map(|conversion| conversion_event(book, &blob, conversion)));
        store.append(events).map_err(store_error)?;
        let _ = files::keep(store, reads);
        Ok(Added::Joined(book))
    })
}

/// Fails if `book` is gone, or if it has a file of `format` already.
fn can_add_format(store: &Store, book: BookId, format: Format) -> ApiResult<()> {
    let formats = store.cache().formats_of(book).map_err(store_error)?;
    if !store.cache().book_exists(book).map_err(store_error)? {
        // Another window or another copy of the app can remove the book that this one shows.
        return Err(ApiError::not_found(text!("core-book-gone")));
    }
    if formats.iter().any(|f| f.format == format) {
        return Err(ApiError::invalid(text!(
            "core-format-already",
            format = format.extension().to_ascii_uppercase()
        )));
    }
    Ok(())
}

/// The metadata of a book file without the identifiers of the reading services
/// (`service_schemes`, the identifier schemes of the sync services). A book file can
/// name any remote book of a reading service, and the sync would then send the user's
/// reading data to that book. "Add books" keeps no such identifier.
fn without_service_identifiers(
    mut metadata: EmbeddedMetadata,
    service_schemes: &[&str],
) -> EmbeddedMetadata {
    metadata.identifiers.retain(|scheme, _| {
        !service_schemes
            .iter()
            .any(|service| service.eq_ignore_ascii_case(scheme))
    });
    metadata
}

fn conversion_event(book: BookId, source: &BlobRef, conversion: Conversion) -> Event {
    let converter = ryn_convert::CONVERTER_VERSION;
    match conversion {
        Conversion::NotNeeded => Event::ConversionNotNeeded {
            book,
            source: source.clone(),
            converter,
        },
        Conversion::Converted {
            blob, size, notes, ..
        } => Event::ConversionAdded {
            book,
            source: source.clone(),
            blob,
            size,
            converter,
            notes,
        },
        Conversion::Failed(reason) => Event::ConversionFailed {
            book,
            source: source.clone(),
            converter,
            reason,
        },
    }
}

/// The records of a book file after its metadata and its `FormatAdded`. It runs with the
/// store held, so it only builds records: the text work is done in [`derive`].
fn book_events(
    book: BookId,
    source: &BlobRef,
    cover: Option<BlobRef>,
    derived: Derived,
) -> Vec<Event> {
    let mut events = vec![conversion_event(book, source, derived.conversion)];
    if let Some(cover) = cover {
        events.push(Event::CoverSet {
            book,
            cover: Some(cover),
            origin: Some(ryn_api::CoverOrigin::BookFile),
        });
    }
    events.push(voice_for(book, derived.voice));
    if let Some(words) = derived.words {
        events.push(Event::WordCountSet {
            book,
            words: Some(words),
        });
        events.push(Event::PageCountSet {
            book,
            pages: Some(ryn_formats::estimate_pages(words)),
            estimated: true,
        });
    }
    events
}

fn metadata_events(
    book: BookId,
    metadata: &EmbeddedMetadata,
    path: &Path,
    now: ryn_api::Timestamp,
) -> Vec<Event> {
    let (title, authors) = title_and_authors(metadata, path);
    let mut events = vec![Event::BookAdded {
        book,
        title,
        authors,
        added_at: now,
    }];
    let mut languages: Vec<String> = metadata.languages.iter().map(|l| three_letter(l)).collect();
    languages.dedup();
    languages.retain(|l| !l.is_empty());
    if !languages.is_empty() {
        events.push(Event::LanguagesSet { book, languages });
    }
    for (scheme, value) in &metadata.identifiers {
        events.push(Event::IdentifierSet {
            book,
            scheme: scheme.clone(),
            value: Some(value.clone()),
        });
    }
    if metadata.description.is_some() {
        events.push(Event::DescriptionSet {
            book,
            description: metadata.description.clone(),
        });
    }
    if metadata.publisher.is_some() {
        events.push(Event::PublisherSet {
            book,
            publisher: metadata.publisher.clone(),
        });
    }
    if metadata.pubdate.is_some() {
        events.push(Event::PubdateSet {
            book,
            pubdate: metadata.pubdate.clone(),
        });
    }
    if metadata.series.is_some() {
        events.push(Event::SeriesSet {
            book,
            series: metadata.series.clone(),
        });
    }
    // Embedded subjects are often junk. They are kept, but not as tags.
    if !metadata.subjects.is_empty() {
        events.push(Event::ExtraSet {
            book,
            key: "subjects".to_owned(),
            value: Some(metadata.subjects.join(", ")),
        });
    }
    events
}

/// The records of a comic archive after its metadata and its `FormatAdded`. A comic does not
/// convert: its archive is its only file. Its page count comes from the archive, and it
/// has no word count.
fn comic_events(
    book: BookId,
    metadata: &EmbeddedMetadata,
    cover: Option<BlobRef>,
    scan: &ComicScan,
) -> Vec<Event> {
    let mut events = Vec::new();
    if let Some(cover) = cover {
        events.push(Event::CoverSet {
            book,
            cover: Some(cover),
            origin: Some(ryn_api::CoverOrigin::BookFile),
        });
    }
    if let Some(info) = &scan.info {
        // The genres get the clean text rule, as the metadata does.
        let genres: Vec<String> = info
            .genres
            .iter()
            .map(String::as_str)
            .filter_map(clean_value)
            .collect();
        if !genres.is_empty() {
            events.push(Event::GenresSet { book, genres });
        }
        if let Some(volume) = info.volume {
            events.push(Event::ExtraSet {
                book,
                key: "volume".to_owned(),
                value: Some(volume.to_string()),
            });
        }
    }
    events.push(Event::PageCountSet {
        book,
        pages: Some(scan.pages.len() as u32),
        estimated: false,
    });
    events.extend(direction_event(book, scan));
    let language = metadata.languages.first().map(|l| three_letter(l));
    events.push(ryn_host::voice::voice_event(
        book,
        language.as_deref(),
        metadata.identifiers.get("isbn"),
        metadata,
        "",
    ));
    events
}

/// The record of a comic that reads from right to left (`ryn_api::comic::DIRECTION_KEY`).
pub(crate) fn direction_event(book: BookId, scan: &ComicScan) -> Option<Event> {
    (scan.direction == ryn_api::ReadingDirection::RightToLeft).then(|| Event::ExtraSet {
        book,
        key: ryn_api::comic::DIRECTION_KEY.to_owned(),
        value: Some(ryn_api::comic::RIGHT_TO_LEFT.to_owned()),
    })
}

fn comic_reason(error: ryn_formats::FormatError) -> String {
    match error {
        ryn_formats::FormatError::Unsupported(reason) => reason,
        other => other.to_string(),
    }
}

/// Adds files, each in its mode. `store` is the store of the library: the shared store
/// (`&StoreLock`), whose lock each file takes only for its duplicate check, the rows
/// of the match index, and its records, or a store that the caller holds.
/// `service_schemes` are the identifier schemes of the sync services: a file keeps no
/// identifier of these schemes. `spine` reads the spine image of a book file. The files that
/// wait for the review come back beside the report, with the book that each matches.
///
/// `on_progress` gets the progress at the start, at each change of the step, and after each
/// file. A file is done whatever its result: added, already in the library, skipped,
/// failed, waiting for the review, or added to a book.
pub(crate) fn add_files_for<S: StoreAccess>(
    mut store: S,
    files: &[(PathBuf, AddMode)],
    service_schemes: &[&str],
    spine: SpineReader,
    on_comic: OnComic<'_>,
    on_progress: OnProgress<'_>,
) -> (AddReport, Vec<(PathBuf, Review)>) {
    let mut report = AddReport::default();
    let mut reviews = Vec::new();
    let total = u32::try_from(files.len()).unwrap_or(u32::MAX);
    let mut done: u32 = 0;
    on_progress(AddProgress {
        done,
        total,
        step: AddStep::Reading,
    });
    let blobs = match store.with(|store| Ok(store.blobs().clone())) {
        Ok(blobs) => blobs,
        Err(error) => {
            for (file, _) in files {
                report.failed.push((file.clone(), error.message.clone()));
            }
            on_progress(AddProgress {
                done: total,
                total,
                step: AddStep::Reading,
            });
            return (report, reviews);
        }
    };
    let mut matches: Index = None;
    for (file, mode) in files {
        let mut on_step = |step: AddStep| on_progress(AddProgress { done, total, step });
        let mut hooks = Hooks {
            on_comic: &mut *on_comic,
            on_step: &mut on_step,
            spine,
        };
        let added = add_file(
            &mut store,
            &blobs,
            file,
            service_schemes,
            &mut hooks,
            *mode,
            &mut matches,
        );
        match added {
            Ok(Added::New(book)) => report.added.push(book),
            Ok(Added::Existing(existing)) => report.duplicates.push((file.clone(), existing)),
            Ok(Added::Skipped(reason)) => report.skipped.push((file.clone(), reason)),
            Ok(Added::Review(review)) => reviews.push((file.clone(), review)),
            Ok(Added::Joined(book)) => report.added_to.push((file.clone(), book)),
            Err(error) => report.failed.push((file.clone(), error.message)),
        }
        done = done.saturating_add(1);
        on_progress(AddProgress {
            done,
            total,
            step: AddStep::Reading,
        });
    }
    (report, reviews)
}

impl dyn AddHost + '_ {
    /// Adds files in their modes ("Add books", `Backend::add_books`, and the files of
    /// its review). The library lock is held only for the duplicate check, the rows of
    /// the match index, and the records of each file, not while a file is read, parsed,
    /// converted, or checked. A file keeps no identifier of a sync service. The files
    /// that wait for the review come back beside the report.
    ///
    /// While the run goes on, `BookCalls::add_progress` of the core gives its progress
    /// (`crate::add_progress`).
    pub fn add_book_files(
        &self,
        library: &LibraryId,
        files: &[(PathBuf, AddMode)],
    ) -> ApiResult<(AddReport, Vec<(PathBuf, Review)>)> {
        self.add_book_files_seen(library, files, &mut |_| {})
    }

    /// Adds files as `Core::add_book_files` does. `seen` gets each progress of the run
    /// after the record of `BookCalls::add_progress` has it: a test reads the record from
    /// inside the run.
    pub(crate) fn add_book_files_seen(
        &self,
        library: &LibraryId,
        files: &[(PathBuf, AddMode)],
        seen: OnProgress<'_>,
    ) -> ApiResult<(AddReport, Vec<(PathBuf, Review)>)> {
        // The share of this run leaves the record when `run` drops, also by an error or a
        // panic.
        let total = u32::try_from(files.len()).unwrap_or(u32::MAX);
        let run = self.add_fields().add_runs.start(library, total);
        let mut on_progress = |progress: AddProgress| {
            run.report(progress);
            seen(progress);
        };
        let store = self.store(library)?;
        let mut shared: &StoreLock = &store;
        let blobs = shared.with(|store| Ok(store.blobs().clone()))?;
        // The page list and the reading copy of each comic are made after the add.
        let mut comics: Vec<(String, PathBuf, ComicScan)> = Vec::new();
        let mut on_comic = |blob: &BlobRef, scan: &ComicScan| {
            comics.push((blob.hash.clone(), blobs.path(blob), scan.clone()));
        };
        let schemes: Vec<&str> = self.service_schemes();
        let (mut report, reviews) = add_files_for(
            shared,
            files,
            &schemes,
            self.book_file_spine(),
            &mut on_comic,
            &mut on_progress,
        );
        for (hash, archive, scan) in comics {
            // A missing cache file is made again when the comic opens.
            let _ = self.keep_comic(library, &hash, &archive, &scan);
        }
        // SQLite names no cause for a full disk or a missing permission: a failure whose
        // words do not tell the fault gets the fault that a probe of the library folder and
        // the cache folder finds (`fault_probe`).
        if !report.failed.is_empty() {
            for (_, reason) in &mut report.failed {
                let error = ApiError::new(ryn_api::ErrorKind::Io, std::mem::take(reason));
                *reason = self.refine_store_error(library, error).message;
            }
        }
        Ok((report, reviews))
    }
}

/// The format that `add_file` reads each file as. A folder has none.
pub fn check_files(files: &[std::path::PathBuf]) -> Vec<ryn_api::FileCheck> {
    files
        .iter()
        .map(|path| {
            let folder = path.is_dir();
            ryn_api::FileCheck {
                path: path.clone(),
                format: (!folder)
                    .then(|| ryn_formats::detect_format(path))
                    .flatten(),
                folder,
            }
        })
        .collect()
}

/// The file to count: the reading EPUB (the converted EPUB 3 of a file group), then
/// MOBI, then PDF, then OEB.
pub fn text_file(detail: &BookDetail) -> ApiResult<(Format, std::path::PathBuf)> {
    detail
        .reading_epub()
        .or_else(|| {
            Format::ALL
                .iter()
                .filter(|format| !format.is_comic())
                .find_map(|format| detail.files.iter().find(|f| f.format == *format))
        })
        .map(|f| (f.format, f.path.clone()))
        .ok_or_else(|| {
            ApiError::not_found(text!(
                "core-no-book-file",
                title = detail.row.title.as_str()
            ))
        })
}

pub(crate) fn count(format: Format, path: &Path) -> ApiResult<WordCountReport> {
    let words =
        ryn_formats::word_count(path, format).map_err(|e| ApiError::invalid(e.to_string()))?;
    if words == 0 {
        return Err(ApiError::invalid(text!("core-no-text-to-count")));
    }
    Ok(WordCountReport {
        words,
        pages: ryn_formats::estimate_pages(words),
    })
}

impl dyn AddHost + '_ {
    /// Counts the words of `book` in its file to count ([`text_file`]), and stores the count
    /// and the estimate of its pages (`DetailCalls::count_words`).
    pub fn count_words(&self, library: &LibraryId, book: BookId) -> ApiResult<WordCountReport> {
        let detail = self.book(library, book)?;
        let (format, path) = text_file(&detail)?;
        // The count runs without the library lock; it reads only the blob.
        let report = count(format, &path)?;
        self.with_store(library, |store| {
            let current = self.detail(store, book)?;
            let mut events = Vec::new();
            if current.word_count != Some(report.words) {
                events.push(Event::WordCountSet {
                    book,
                    words: Some(report.words),
                });
            }
            // The count gives an estimate of the pages. It replaces only a missing page
            // count or the estimate from an earlier count: a page count that the user
            // typed, or that came from calibre or a fetch, stays.
            let estimate = current.page_count.is_none() || current.page_count_estimated;
            if estimate && current.page_count != Some(report.pages) {
                events.push(Event::PageCountSet {
                    book,
                    pages: Some(report.pages),
                    estimated: true,
                });
            }
            ryn_host::store::append(store, events)?;
            Ok(report)
        })
    }
}

#[cfg(test)]
#[path = "books_tests.rs"]
mod tests;

/// The file that the user adds goes away while the add runs.
#[cfg(test)]
#[path = "books_source_gone_tests.rs"]
mod source_gone_tests;

#[cfg(test)]
#[path = "books_clean_text_tests.rs"]
mod clean_text_tests;

/// "Add books" reports its progress for each file (`BookCalls::add_progress`).
#[cfg(test)]
#[path = "books_progress_tests.rs"]
mod progress_tests;

#[cfg(test)]
#[path = "books_removed_meanwhile_tests.rs"]
mod removed_meanwhile_tests;

/// A new comic keeps its page list (`AddHost::keep_comic`).
#[cfg(test)]
#[path = "books_comic_tests.rs"]
mod comic_tests;
