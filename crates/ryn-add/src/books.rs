use ryn_text::text;
use std::path::{Path, PathBuf};

use ryn_api::author_name::{each_name_once, first_name_first};
use ryn_api::language_code::three_letter;
use ryn_api::{
    AddProgress, AddReport, AddStep, ApiError, ApiResult, BookDetail, BookId, Format, LibraryId,
    WordCountReport,
};
use ryn_formats::comic::ComicScan;
use ryn_formats::{EmbeddedMetadata, Protection};
use ryn_parse::clean::clean_value;
use ryn_store::{BlobRef, BlobStore, Event, Store, UncheckedFile};

pub(crate) use ryn_host::add_files::{AddMode, Review};
use ryn_match::duplicates::{self, Facts, Keys, MatchIndex};
use ryn_match::files;
use ryn_match::print;

use ryn_host::store::{StoreLock, lock_store, store_error};

use crate::AddHost;

pub(crate) type OnComic<'a> = &'a mut dyn FnMut(&BlobRef, &ComicScan);

pub(crate) type OnProgress<'a> = &'a mut dyn FnMut(AddProgress);

pub(crate) type OnPutBack<'a> = &'a mut dyn FnMut(BookId);

pub type SpineReader = fn(&Path, Format) -> Option<ryn_api::SpinePreview>;

struct Hooks<'a> {
    on_comic: OnComic<'a>,
    on_put_back: OnPutBack<'a>,
    on_step: &'a mut dyn FnMut(AddStep),
    spine: SpineReader,
}

pub(crate) enum Added {
    New(BookId),
    Existing(BookId),
    Skipped(ryn_api::SkipReason),
    Review(Review),
    Joined(BookId),
}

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
            path.file_stem()
                .and_then(|s| clean_value(&title_from_file_name(&s.to_string_lossy())))
                // Not UI text: the stored title of a book without a title, a value of the library.
                .unwrap_or_else(|| "Untitled".to_owned())
        });
    let names = metadata.authors.iter().filter(|a| !a.trim().is_empty());
    let mut authors = each_name_once(names.map(|a| first_name_first(a)));
    if authors.is_empty() {
        // Not UI text: a value of the library that `ryn_store::author_sort` compares.
        authors.push("Unknown".to_owned());
    }
    (title, authors)
}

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

pub(crate) type Index = Option<MatchIndex>;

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

/// Read, parse, and convert a file outside `with`: a slow file must not block the other callers of
/// the library, and a parser that panics must not poison its lock.
pub(crate) trait StoreAccess {
    fn with<T>(&mut self, f: impl FnOnce(&mut Store) -> ApiResult<T>) -> ApiResult<T>;
}

impl StoreAccess for &mut Store {
    fn with<T>(&mut self, f: impl FnOnce(&mut Store) -> ApiResult<T>) -> ApiResult<T> {
        f(self)
    }
}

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

enum Conversion {
    NotNeeded,
    Converted {
        blob: BlobRef,
        size: u64,
        epub: Vec<u8>,
        notes: Vec<ryn_api::conversion::ConversionNote>,
    },
    Failed(ryn_api::conversion::ConversionFailure),
}

struct Derived {
    conversion: Conversion,
    voice: Event,
    words: Option<u64>,
    print: Option<String>,
}

const PENDING_BOOK: BookId = BookId(0);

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

fn parse(path: &Path) -> ApiResult<Parsed> {
    let format = ryn_formats::detect_format_checked(path)
        .map_err(|e| ryn_host::config::io_error(path, e))?
        .ok_or_else(|| ApiError::invalid(text!("core-not-a-book-file")))?;
    // `detect_format` can name a PDF from the extension only, for example for a JPEG image named
    // `.pdf`.
    if format == Format::Pdf && matches!(ryn_formats::pdf::file_has_header(path), Ok(false)) {
        return Err(ApiError::invalid(text!("core-not-a-book-file")));
    }
    if format.is_comic() {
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
    match ryn_formats::protection(path, format) {
        Ok(Some(Protection::Drm)) => ApiError::invalid(text!("core-file-protected")),
        Ok(Some(Protection::Password)) => ApiError::invalid(text!("core-file-needs-password")),
        _ => ApiError::invalid(reason(error)),
    }
}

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

/// A MOBI book that the converter finds damaged is refused: the reader reads a MOBI book only
/// through its conversion.
fn convert_file(
    path: &Path,
    format: Format,
    blobs: &BlobStore,
) -> ApiResult<(Conversion, Option<PathBuf>)> {
    // A file that the disk does not read stops the add: the book must not keep the record of a
    // failed conversion.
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

fn derive(
    path: &Path,
    format: Format,
    metadata: &EmbeddedMetadata,
    blobs: &BlobStore,
    on_step: &mut dyn FnMut(AddStep),
) -> ApiResult<Derived> {
    let (conversion, converted) =
        converting(on_step, format, || convert_file(path, format, blobs))?;
    let read = || match &converted {
        Some(epub) => ryn_formats::extract_text(epub, Format::Epub),
        None => ryn_formats::extract_text(path, format),
    };
    // A read that the disk failed is not a file without text: the book would keep a missing count.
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
    let print = contained(|| text.as_deref().and_then(print::fingerprint)).flatten();
    Ok(Derived {
        conversion,
        voice,
        words,
        print,
    })
}

fn health_read(file: UncheckedFile, path: &Path) -> Option<files::Read> {
    contained(|| files::read(file, path))
}

fn epub_read(format: Format, blob: &BlobRef, path: &Path) -> Option<files::Read> {
    if format != Format::Epub {
        return None;
    }
    health_read(UncheckedFile::Epub { blob: blob.clone() }, path)
}

/// The file is read and converted without the store. Meanwhile compaction can delete a blob that
/// only removed books used, so put each missing blob again before the records name it.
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

/// The book has the file of `path` as `source`. If the stored file is gone or damaged, the good one
/// goes in its place: the errors of a damaged file tell the user to add the book again.
fn put_back<S: StoreAccess>(
    store: &mut S,
    blobs: &BlobStore,
    path: &Path,
    format: Format,
    book: BookId,
    source: &BlobRef,
    on_step: &mut dyn FnMut(AddStep),
) -> ApiResult<bool> {
    let length = std::fs::metadata(path)
        .map_err(|e| ryn_host::config::io_error(path, e))?
        .len();
    let source_put = !blobs.is_whole(source, length).map_err(store_error)?;
    if source_put {
        if blobs
            .put_file(path, format.extension())
            .map_err(store_error)?
            != *source
        {
            return Err(ApiError::other(text!("core-file-changed-while-added")));
        }
        let reads = epub_read(format, source, path).into_iter().collect();
        store.with(|store| {
            let _ = files::keep(store, reads);
            Ok(())
        })?;
    }
    // The reader reads a converted book only through its conversion.
    let conversions =
        store.with(|store| store.cache().conversions_of(book).map_err(store_error))?;
    let Some(stored) = conversions.into_iter().find(|c| c.source == *source) else {
        return Ok(source_put);
    };
    let is_whole = || match &stored.converted {
        Some((blob, size)) => blobs.is_whole(blob, *size).map_err(store_error),
        None => Ok(!source_put || stored.failure.is_none()),
    };
    let version = || match &stored.converted {
        Some((blob, _)) => blobs.version(blob).map_err(store_error),
        None => Ok(None),
    };
    let mut hashed = version()?;
    if is_whole()? {
        return Ok(source_put);
    }
    let (made, _) = converting(on_step, format, || convert_file(path, format, blobs))?;
    let lost = stored.converted.as_ref().map(|(blob, _)| blob);
    if !matches!(&made, Conversion::Converted { blob, .. } if lost != Some(blob)) {
        return Ok(true);
    }
    let mut made = Some(made);
    for _ in 0..2 {
        let done = store.with(|store| {
            let converter = ryn_convert::CONVERTER_VERSION;
            let cache = store.cache();
            let still = cache.needs_conversion_again(book, source, converter, lost);
            if !still.map_err(store_error)? {
                return Ok(true);
            }
            // A hash here would hold the lock while it reads a large file.
            if version()? != hashed {
                return Ok(false);
            }
            if let Some(made) = made.take() {
                restore_blobs(store.blobs(), path, format, source, Some(&made), None)?;
                let event = conversion_event(book, source, made);
                store.append(vec![event]).map_err(store_error)?;
            }
            Ok(true)
        })?;
        if done {
            return Ok(true);
        }
        hashed = version()?;
        if is_whole()? {
            return Ok(true);
        }
    }
    Err(ApiError::other(text!("core-file-changed-while-added")))
}

/// The size of the blob, not of the file that the user added: that file can be gone.
fn stored_size(blobs: &BlobStore, blob: &BlobRef) -> ApiResult<u64> {
    let path = blobs.path(blob);
    std::fs::metadata(&path)
        .map(|m| m.len())
        .map_err(|e| ryn_host::config::io_error(&path, e))
}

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
    let hashed = blobs
        .hash_file(path, format.extension())
        .map_err(store_error)?;
    let existing =
        store.with(|store| store.cache().book_with_blob(&hashed).map_err(store_error))?;
    if let Some(existing) = existing {
        if put_back(store, blobs, path, format, existing, &hashed, hooks.on_step)? {
            (hooks.on_put_back)(existing);
        }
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
    let reads: Vec<files::Read> = epub_read(format, &blob, path).into_iter().collect();
    store.with(|store| {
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

fn can_add_format(store: &Store, book: BookId, format: Format) -> ApiResult<()> {
    let formats = store.cache().formats_of(book).map_err(store_error)?;
    if !store.cache().book_exists(book).map_err(store_error)? {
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

/// A book file can name any remote book of a reading service, and the sync would then send the
/// user's reading data to that book.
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

pub(crate) fn add_files_for<S: StoreAccess>(
    mut store: S,
    files: &[(PathBuf, AddMode)],
    service_schemes: &[&str],
    spine: SpineReader,
    on_comic: OnComic<'_>,
    on_put_back: OnPutBack<'_>,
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
                report.failed.push((file.clone(), error.clone()));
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
            on_put_back: &mut *on_put_back,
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
            Err(error) => report.failed.push((file.clone(), error)),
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
    pub fn add_book_files(
        &self,
        library: &LibraryId,
        files: &[(PathBuf, AddMode)],
    ) -> ApiResult<(AddReport, Vec<(PathBuf, Review)>)> {
        self.add_book_files_seen(library, files, &mut |_| {})
    }

    pub(crate) fn add_book_files_seen(
        &self,
        library: &LibraryId,
        files: &[(PathBuf, AddMode)],
        seen: OnProgress<'_>,
    ) -> ApiResult<(AddReport, Vec<(PathBuf, Review)>)> {
        let total = u32::try_from(files.len()).unwrap_or(u32::MAX);
        let run = self.add_fields().add_runs.start(library, total);
        let mut on_progress = |progress: AddProgress| {
            run.report(progress);
            seen(progress);
        };
        let store = self.store(library)?;
        let mut shared: &StoreLock = &store;
        let blobs = shared.with(|store| Ok(store.blobs().clone()))?;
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
            &mut |book| self.file_put_back(library, book),
            &mut on_progress,
        );
        for (hash, archive, scan) in comics {
            // A missing cache file is made again when the comic opens.
            let _ = self.keep_comic(library, &hash, &archive, &scan);
        }
        // SQLite names no cause for a full disk or a missing permission: a probe of the folders
        // finds it.
        if !report.failed.is_empty() {
            for (_, error) in &mut report.failed {
                *error = self.refine_store_error(library, error.clone());
            }
        }
        Ok((report, reviews))
    }
}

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
    let words = ryn_formats::word_count(path, format).map_err(|e| e.into_error(path))?;
    if words == 0 {
        return Err(ApiError::invalid(text!("core-no-text-to-count")));
    }
    Ok(WordCountReport {
        words,
        pages: ryn_formats::estimate_pages(words),
    })
}

impl dyn AddHost + '_ {
    pub fn count_words(&self, library: &LibraryId, book: BookId) -> ApiResult<WordCountReport> {
        let detail = self.book(library, book)?;
        let (format, path) = text_file(&detail)?;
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

#[cfg(test)]
#[path = "books_source_gone_tests.rs"]
mod source_gone_tests;

#[cfg(test)]
#[path = "books_clean_text_tests.rs"]
mod clean_text_tests;

#[cfg(test)]
#[path = "books_progress_tests.rs"]
mod progress_tests;

#[cfg(test)]
#[path = "books_removed_meanwhile_tests.rs"]
mod removed_meanwhile_tests;

#[cfg(test)]
#[path = "books_comic_tests.rs"]
mod comic_tests;

#[cfg(test)]
#[path = "books_pipes_and_faults_of_the_source_tests.rs"]
mod pipes_and_faults_of_the_source_tests;

#[cfg(test)]
#[path = "books_put_back_tests.rs"]
mod put_back_tests;
