//! The merge of books ("Combine copies…" of Clean up). A merge is one append: the records
//! that copy the files, the reading data, and the missing details of the other books to the
//! kept book, the record `books_merged`, and a `book_removed` record for each other book. Every
//! Mac of the server applies the same merge. The kept book has its own records after the merge,
//! so compaction of the removed books loses nothing, and compaction frees their blobs later.
//! The comments of `events` give the rule of each part of a book.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::PathBuf;

use ryn_api::health::{BookMerge, MergeFile, MergeFormat, MergePlan, ReadingData};
use ryn_api::{
    ApiError, ApiResult, BookDetail, BookId, Bookmark, FileInfo, Format, ReadOutcome, ReadRecord,
    ReadingStatus, Timestamp,
};
use ryn_formats::{BookText, FormatError};
use ryn_store::{Event, ReadingState, StatsSession, Store, StoredFormat};

use ryn_host::Host;
use ryn_host::store::reading_state;

use crate::store_error;

struct Part {
    detail: BookDetail,
    state: ReadingState,
    formats: Vec<StoredFormat>,
}

fn part(host: &dyn Host, store: &Store, book: BookId) -> ApiResult<Part> {
    let detail = host.detail(store, book)?;
    let state = reading_state(store, book)?;
    let formats = store.cache().formats_of(book).map_err(store_error)?;
    Ok(Part {
        detail,
        state,
        formats,
    })
}

fn parts(
    host: &dyn Host,
    store: &Store,
    keep: BookId,
    others: &[BookId],
) -> ApiResult<(Part, Vec<Part>)> {
    if others.is_empty() {
        // Not UI text: an error for developers: the app offers the action only with the books it needs.
        return Err(ApiError::invalid("a merge needs two books"));
    }
    let mut seen = HashSet::from([keep]);
    for other in others {
        if !seen.insert(*other) {
            // Not UI text: an error for developers: the app offers the action only with the books it needs.
            return Err(ApiError::invalid("a book is twice in the merge"));
        }
    }
    let kept = part(host, store, keep)?;
    let others = others
        .iter()
        .map(|b| part(host, store, *b))
        .collect::<ApiResult<Vec<_>>>()?;
    Ok((kept, others))
}

/// The original of a book whose reading file the reader opens (`BookDetail::reading_epub`):
/// the place, the bookmarks, and the highlights of the book belong to that file.
fn reading_original(p: &Part) -> Option<&StoredFormat> {
    let reading = p.detail.reading_epub()?;
    let hash = reading
        .converted_from
        .as_deref()
        .unwrap_or(&reading.content_hash);
    p.formats.iter().find(|f| f.blob.hash == hash)
}

/// The kept book with the files that it has after the merge. `moved` names each format whose
/// file it gets from another book. As in the cache, such a file joins the book after each
/// file that is there.
fn after_the_merge(kept: &Part, others: &[Part], moved: &[(Format, BookId)]) -> BookDetail {
    let mut detail = kept.detail.clone();
    for (format, from) in moved {
        let stored = |p: &Part| {
            let file = p.formats.iter().find(|f| f.format == *format)?;
            Some(file.blob.hash.clone())
        };
        // The original with the content hash `hash`, or the file that it converted to.
        let in_group = |f: &FileInfo, hash: &str| match &f.converted_from {
            Some(original) => original == hash,
            None => f.format == *format && f.content_hash == hash,
        };
        if let Some(replaced) = stored(kept) {
            detail.files.retain(|f| !in_group(f, &replaced));
        }
        let latest = detail.files.iter().filter_map(|f| f.added).max();
        let added = Some(latest.map_or(Timestamp(0), just_after));
        let source = others.iter().find(|p| p.detail.row.id == *from);
        if let Some((source, hash)) = source.and_then(|p| Some((p, stored(p)?))) {
            let files = source.detail.files.iter().filter(|f| in_group(f, &hash));
            detail.files.extend(files.cloned().map(|mut f| {
                f.added = added;
                f
            }));
        }
    }
    detail
}

/// Puts the original of `format` before the other originals of `detail`, as the cache does for
/// the field `reads` of `books_merged`.
fn read_first(detail: &mut BookDetail, format: Format) {
    let originals = detail.files.iter().filter(|f| f.converted_from.is_none());
    let earliest = originals.filter_map(|f| f.added).min();
    let before = earliest.map(|at| Timestamp(at.0.saturating_sub(1)));
    for file in &mut detail.files {
        if file.converted_from.is_none() && file.format == format {
            file.added = before;
        }
    }
}

/// The content hash of the EPUB that the reader opens for a book. `None` for a comic: its
/// places name pages, and each archive of the comic has them.
fn reading_hash(detail: &BookDetail) -> Option<&str> {
    if detail.is_comic() {
        return None;
    }
    detail.reading_epub().map(|f| f.content_hash.as_str())
}

/// The first time after `at`.
fn just_after(at: Timestamp) -> Timestamp {
    Timestamp(at.0.saturating_add(1))
}

/// What makes two reads the same read: their start, their finish, and their outcome.
fn read_key(read: &ReadRecord) -> (Option<Timestamp>, Option<Timestamp>, ReadOutcome) {
    (read.started, read.finished, read.outcome)
}

/// The reads of the other books that the kept book does not have. The reads are looked up
/// by their keys in a set, so the time grows with their count, not with its square.
///
/// A book has at most one read in progress, and none while its status is "Read" or "Did not
/// finish": the reads in progress of the books become one read ([`open_read_start`]).
fn new_reads<'a>(kept: &Part, others: &'a [Part]) -> Vec<&'a ReadRecord> {
    let mut seen: HashSet<_> = kept.state.reads.iter().map(read_key).collect();
    let mut reads: Vec<&ReadRecord> = Vec::new();
    let status = std::iter::once(kept)
        .chain(others)
        .find_map(|p| p.state.status);
    let over = matches!(
        status,
        Some(ReadingStatus::Read | ReadingStatus::DidNotFinish)
    );
    let mut has_open = over || kept.state.reads.iter().any(in_progress);
    for other in others {
        for read in &other.state.reads {
            if in_progress(read) && std::mem::replace(&mut has_open, true) {
                continue;
            }
            if seen.insert(read_key(read)) {
                reads.push(read);
            }
        }
    }
    reads
}

fn in_progress(read: &ReadRecord) -> bool {
    read.outcome == ReadOutcome::InProgress
}

/// The start of the read in progress after the merge: the earliest start of the reads in
/// progress of the books.
fn open_read_start(kept: &Part, others: &[Part]) -> Option<Timestamp> {
    std::iter::once(kept)
        .chain(others)
        .flat_map(|p| &p.state.reads)
        .filter(|read| in_progress(read))
        .filter_map(|read| read.started)
        .min()
}

/// The shelves of the other books that the kept book is not on, in their order, each once.
fn new_shelves(kept: &Part, others: &[Part]) -> Vec<String> {
    let mut seen: HashSet<&str> = kept.state.shelves.iter().map(String::as_str).collect();
    let mut shelves: Vec<String> = Vec::new();
    for other in others {
        for shelf in &other.state.shelves {
            if seen.insert(shelf.as_str()) {
                shelves.push(shelf.clone());
            }
        }
    }
    shelves
}

/// The identifiers of the other books whose scheme the kept book does not have, from the
/// first other book that has it. This covers the links to reading services, for example
/// `goodreads`. The kept book keeps its own reading-service review state.
fn new_identifiers(kept: &Part, others: &[Part]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for other in others {
        for (scheme, value) in &other.detail.identifiers {
            if !kept.detail.identifiers.contains_key(scheme)
                && !out.iter().any(|(s, _)| s == scheme)
            {
                out.push((scheme.clone(), value.clone()));
            }
        }
    }
    out
}

/// The extra fields of the other books whose key the kept book does not have, from the first other
/// book that has it: the calibre custom columns (`#<label>`), for example. A key that names one
/// file or one calibre book stays out: `calibre:uuid`, `calibre:id`, and the reading direction of a
/// comic.
fn new_extras(kept: &Part, others: &[Part]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for other in others {
        for (key, value) in &other.detail.extra {
            if key != ryn_importer::CALIBRE_UUID
                && key != ryn_importer::CALIBRE_ID
                && key != ryn_api::comic::DIRECTION_KEY
                && !kept.detail.extra.contains_key(key)
                && !out.iter().any(|(k, _)| k == key)
            {
                out.push((key.clone(), value.clone()));
            }
        }
    }
    out
}

/// The records of the details that the kept book gets. A detail that the kept book has stays; a
/// missing one comes from the first other book that has it. The tags are the union, as the
/// shelves are: the user typed each of them. The title stays, because each book has one. The
/// author "Unknown" is no author. An automatic voice and an automatic section are no choice of
/// the user.
fn new_details(kept: &Part, others: &[Part]) -> Vec<Event> {
    let book = kept.detail.row.id;
    let kept = &kept.detail;
    let first =
        |has: &dyn Fn(&BookDetail) -> bool| others.iter().map(|p| &p.detail).find(|d| has(d));
    let has_author = |d: &BookDetail| {
        let mut authors = d.row.authors.iter();
        authors.any(|a| !ryn_store::is_unknown_author(a))
    };
    let mut events = Vec::new();
    if !has_author(kept)
        && let Some(d) = first(&has_author)
    {
        events.push(Event::AuthorsSet {
            book,
            authors: d.row.authors.clone(),
        });
    }
    if kept.row.series.is_none()
        && let Some(d) = first(&|d| d.row.series.is_some())
    {
        events.push(Event::SeriesSet {
            book,
            series: d.row.series.clone(),
        });
    }
    if kept.row.languages.is_empty()
        && let Some(d) = first(&|d| !d.row.languages.is_empty())
    {
        events.push(Event::LanguagesSet {
            book,
            languages: d.row.languages.clone(),
        });
    }
    if kept.description.is_none()
        && let Some(d) = first(&|d| d.description.is_some())
    {
        events.push(Event::DescriptionSet {
            book,
            description: d.description.clone(),
        });
    }
    if kept.publisher.is_none()
        && let Some(d) = first(&|d| d.publisher.is_some())
    {
        events.push(Event::PublisherSet {
            book,
            publisher: d.publisher.clone(),
        });
    }
    if kept.pubdate.is_none()
        && let Some(d) = first(&|d| d.pubdate.is_some())
    {
        events.push(Event::PubdateSet {
            book,
            pubdate: d.pubdate.clone(),
        });
    }
    if kept.genres.is_empty()
        && let Some(d) = first(&|d| !d.genres.is_empty())
    {
        events.push(Event::GenresSet {
            book,
            genres: d.genres.clone(),
        });
    }
    let mut tags = kept.tags.clone();
    let mut seen: HashSet<&str> = kept.tags.iter().map(String::as_str).collect();
    for tag in others.iter().flat_map(|p| &p.detail.tags) {
        if seen.insert(tag) {
            tags.push(tag.clone());
        }
    }
    if tags.len() > kept.tags.len() {
        events.push(Event::TagsSet { book, tags });
    }
    if kept.voice.chosen.is_none()
        && let Some(d) = first(&|d| d.voice.chosen.is_some())
    {
        events.push(Event::VoiceChosen {
            book,
            voice: d.voice.chosen.clone(),
        });
    }
    if kept.section.chosen.is_none()
        && let Some(d) = first(&|d| d.section.chosen.is_some())
    {
        events.push(Event::SectionChosen {
            book,
            genre: d.section.chosen.map(|g| g.id().to_owned()),
        });
    }
    let words = match kept.word_count {
        Some(_) => None,
        None => first(&|d| d.word_count.is_some()),
    };
    if let Some(d) = words {
        events.push(Event::WordCountSet {
            book,
            words: d.word_count,
        });
    }
    // A page count that the user typed, or that came from calibre or a fetch, takes the place
    // of an estimate. An estimate comes only with the word count that gives it.
    if kept.page_count.is_none() || kept.page_count_estimated {
        let pages = first(&|d| d.page_count.is_some() && !d.page_count_estimated)
            .or(words.filter(|d| kept.page_count.is_none() && d.page_count.is_some()));
        if let Some(d) = pages {
            events.push(Event::PageCountSet {
                book,
                pages: d.page_count,
                estimated: d.page_count_estimated,
            });
        }
    }
    events
}

/// The highlights and notes of the other books, with their IDs, unless the kept book has a
/// highlight with that ID.
fn new_annotations<'a>(kept: &Part, others: &'a [Part]) -> Vec<(BookId, &'a ryn_api::Annotation)> {
    let mut ids: HashSet<&str> = kept
        .detail
        .annotations
        .iter()
        .map(|a| a.id.as_str())
        .collect();
    let mut out = Vec::new();
    for other in others {
        for annotation in &other.detail.annotations {
            if ids.insert(annotation.id.as_str()) {
                out.push((other.detail.row.id, annotation));
            }
        }
    }
    out
}

/// The bookmarks of the other books, each with its book, with their IDs, places, and times,
/// unless the kept book has a bookmark with that ID.
fn new_bookmarks<'a>(kept: &Part, others: &'a [Part]) -> Vec<(&'a Part, &'a Bookmark)> {
    let mut ids: HashSet<&str> = kept
        .detail
        .bookmarks
        .iter()
        .map(|b| b.id.as_str())
        .collect();
    let mut out = Vec::new();
    for other in others {
        for bookmark in &other.detail.bookmarks {
            if ids.insert(bookmark.id.as_str()) {
                out.push((other, bookmark));
            }
        }
    }
    out
}

/// The first other book whose reading state has a value, if the kept book has none.
fn first_with<'a>(
    kept: &Part,
    others: &'a [Part],
    has: impl Fn(&ReadingState) -> bool,
) -> Option<&'a Part> {
    if has(&kept.state) {
        return None;
    }
    others.iter().find(|p| has(&p.state))
}

/// The time read that a device recorded and its date, and the times in the reader, that the
/// kept book gets.
type NewTime = (Option<(u64, Option<Timestamp>)>, Vec<StatsSession>);

fn new_time(store: &Store, kept: &Part, others: &[Part]) -> ApiResult<NewTime> {
    let sessions_of = |p: &Part| {
        let sessions = store.cache().reading_time_of(p.detail.row.id);
        sessions.map_err(store_error)
    };
    let device_time = |p: &Part, sessions: &[StatsSession]| {
        let reader = sessions
            .iter()
            .fold(0u64, |sum, s| sum.saturating_add(s.seconds));
        p.state.time_spent.unwrap_or(0).saturating_sub(reader)
    };
    let wants_device = device_time(kept, &sessions_of(kept)?) == 0;
    let mut device = None;
    let mut new = Vec::new();
    for p in others {
        let sessions = sessions_of(p)?;
        let seconds = device_time(p, &sessions);
        if wants_device && device.is_none() && seconds > 0 {
            device = Some((seconds, p.state.time_spent_at));
        }
        new.extend(sessions);
    }
    Ok((device, new))
}

/// The kinds of reading data, beside the shelves, the reads, and the highlights, that the
/// kept book gets.
fn new_reading(store: &Store, kept: &Part, others: &[Part]) -> ApiResult<Vec<ReadingData>> {
    let gets = |has: fn(&ReadingState) -> bool| first_with(kept, others, has).is_some();
    let (device, sessions) = new_time(store, kept, others)?;
    let kinds = [
        (ReadingData::Status, gets(|s| s.status.is_some())),
        (ReadingData::Progress, gets(|s| s.percent_read.is_some())),
        (ReadingData::Rating, gets(|s| s.rating.is_some())),
        (ReadingData::Review, gets(|s| s.review.is_some())),
        (
            ReadingData::Bookmarks,
            !new_bookmarks(kept, others).is_empty(),
        ),
        (
            ReadingData::TimeRead,
            device.is_some() || !sessions.is_empty(),
        ),
    ];
    let new = kinds.into_iter().filter(|(_, new)| *new);
    Ok(new.map(|(kind, _)| kind).collect())
}

/// Bookmarks that belong to another file than the EPUB `file`, which the kept book reads
/// after the merge.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Carry {
    file: PathBuf,
    bookmarks: Vec<Bookmark>,
}

/// A [`Carry`] and its bookmarks at the places of their texts in its file.
pub(crate) struct Carried {
    of: Carry,
    bookmarks: Vec<Bookmark>,
}

impl Carry {
    /// Finds the places. It reads and parses the file, so it runs without the lock of the
    /// library. The reader cannot open a damaged file: its bookmarks keep their places.
    pub(crate) fn find(self) -> ApiResult<Carried> {
        let found = ryn_host::contained(|| {
            let text = BookText::open_for_reading(&self.file)?;
            let mut bookmarks = self.bookmarks.clone();
            ryn_formats::carry_bookmarks(&text, &mut bookmarks);
            Ok(bookmarks)
        });
        let bookmarks = match found {
            Some(Ok(bookmarks)) => bookmarks,
            Some(Err(FormatError::Io(error))) => {
                return Err(ryn_host::config::io_error(&self.file, error));
            }
            Some(Err(_)) | None => self.bookmarks.clone(),
        };
        Ok(Carried {
            of: self,
            bookmarks,
        })
    }
}

/// The records of a merge, or the bookmarks whose places they need first.
pub(crate) enum Step {
    Append(Vec<Event>),
    Find(Carry),
}

/// The bookmarks of the kept book and the new ones (`new_bookmarks`) that belong to another
/// file than the one that the book reads after the merge. `None` if there are none.
fn bookmarks_to_carry(kept: &Part, others: &[Part], after: &BookDetail) -> Option<Carry> {
    let hash = reading_hash(after)?;
    let own = kept.detail.bookmarks.iter().map(|b| (kept, b));
    let bookmarks: Vec<Bookmark> = own
        .chain(new_bookmarks(kept, others))
        .filter(|(p, _)| reading_hash(&p.detail) != Some(hash))
        .map(|(_, b)| b.clone())
        .collect();
    (!bookmarks.is_empty()).then(|| Carry {
        file: after
            .reading_epub()
            .map(|f| f.path.clone())
            .unwrap_or_default(),
        bookmarks,
    })
}

pub(crate) fn plan(
    host: &dyn Host,
    store: &Store,
    keep: BookId,
    others: &[BookId],
) -> ApiResult<MergePlan> {
    let (kept, others) = parts(host, store, keep, others)?;
    let mut formats: BTreeSet<Format> = BTreeSet::new();
    for p in std::iter::once(&kept).chain(&others) {
        formats.extend(p.formats.iter().map(|f| f.format));
    }
    let formats = formats
        .into_iter()
        .map(|format| MergeFormat {
            format,
            files: std::iter::once(&kept)
                .chain(&others)
                .filter_map(|p| {
                    let file = p.formats.iter().find(|f| f.format == format)?;
                    let added = p
                        .detail
                        .files
                        .iter()
                        .find(|f| f.content_hash == file.blob.hash)
                        .and_then(|f| f.added);
                    Some(MergeFile {
                        book: p.detail.row.id,
                        size: file.size,
                        added,
                    })
                })
                .collect(),
        })
        .collect();
    Ok(MergePlan {
        keep,
        formats,
        shelves: new_shelves(&kept, &others),
        reads: new_reads(&kept, &others).len() as u32,
        highlights: new_annotations(&kept, &others).len() as u32,
        identifiers: new_identifiers(&kept, &others)
            .into_iter()
            .map(|(s, _)| s)
            .collect(),
        reading: new_reading(store, &kept, &others)?,
    })
}

/// The file of `format` that the book `from` of the merge has.
fn file_of<'a>(
    kept: &'a Part,
    others: &'a [Part],
    format: Format,
    from: BookId,
) -> ApiResult<&'a StoredFormat> {
    std::iter::once(kept)
        .chain(others)
        .find(|p| p.detail.row.id == from)
        // Not UI text: an error for developers: the app offers the action only with the books it needs.
        .ok_or_else(|| ApiError::invalid(format!("book {from} is not in the merge")))?
        .formats
        .iter()
        .find(|f| f.format == format)
        // Not UI text: an error for developers: the app offers the action only with the books it needs.
        .ok_or_else(|| ApiError::invalid(format!("book {from} has no {format} file")))
}

/// The records of the merge. `carried` holds the places that an earlier call asked for
/// ([`Step::Find`]).
pub(crate) fn events(
    host: &dyn Host,
    store: &Store,
    merge: &BookMerge,
    carried: Option<&Carried>,
) -> ApiResult<Step> {
    let keep = merge.keep;
    let (kept, others) = parts(host, store, keep, &merge.others)?;
    // Each chosen file exists, also a file of the kept book. The merge removes the other
    // books, so a choice of a file that the kept book does not have would lose their file.
    for (format, from) in &merge.files {
        file_of(&kept, &others, *format, *from)?;
    }
    let now = store.now();
    let mut events = Vec::new();
    // Formats: the kept book keeps its own file of a format unless the user chose the
    // file of another book in the sheet; it gets each format that it does not have. A
    // chosen file replaces the file of the kept book (`format_removed`, then
    // `format_added`). A file comes with its conversion record: the converted EPUB 3, the
    // failure, or "not needed".
    let mut formats: BTreeSet<Format> = BTreeSet::new();
    for p in &others {
        formats.extend(p.formats.iter().map(|f| f.format));
    }
    // Each format whose file the kept book gets from another book, with that book.
    let mut moved: Vec<(Format, BookId)> = Vec::new();
    for format in formats {
        let chosen = merge
            .files
            .iter()
            .find(|(f, _)| *f == format)
            .map(|(_, b)| *b);
        let from = match chosen {
            Some(book) => book,
            None if kept.formats.iter().any(|f| f.format == format) => keep,
            None => others
                .iter()
                .find(|p| p.formats.iter().any(|f| f.format == format))
                .map(|p| p.detail.row.id)
                .expect("`formats` holds only the formats of `others`"),
        };
        if from == keep {
            continue;
        }
        moved.push((format, from));
        let file = file_of(&kept, &others, format, from)?;
        if kept.formats.iter().any(|f| f.format == format) {
            events.push(Event::FormatRemoved { book: keep, format });
        }
        events.push(Event::FormatAdded {
            book: keep,
            format,
            blob: file.blob.clone(),
            size: file.size,
            original_name: file.original_name.clone(),
        });
        let conversions = store.cache().conversions_of(from).map_err(store_error)?;
        if let Some(c) = conversions.into_iter().find(|c| c.source == file.blob) {
            events.push(match (c.converted, c.failure) {
                (Some((blob, size)), _) => Event::ConversionAdded {
                    book: keep,
                    source: c.source,
                    blob,
                    size,
                    converter: c.converter,
                    notes: c.notes,
                },
                (None, Some(reason)) => Event::ConversionFailed {
                    book: keep,
                    source: c.source,
                    converter: c.converter,
                    reason,
                },
                (None, None) => Event::ConversionNotNeeded {
                    book: keep,
                    source: c.source,
                    converter: c.converter,
                },
            });
        }
    }
    // The cover, if the kept book has none: the cover of the first other book that has one.
    if store.cache().cover_of(keep).map_err(store_error)?.is_none() {
        for p in &others {
            if let Some(cover) = store
                .cache()
                .cover_of(p.detail.row.id)
                .map_err(store_error)?
            {
                // The cover keeps its origin: a cover that the user chose stays chosen.
                let origin = store
                    .cache()
                    .cover_origin(p.detail.row.id)
                    .map_err(store_error)?;
                events.push(Event::CoverSet {
                    book: keep,
                    cover: Some(cover),
                    origin,
                });
                break;
            }
        }
    }
    // The spine image, if the kept book has none: of the first other book that has one. It
    // keeps its origin, as the cover does.
    let spine_of = |book: BookId| store.cache().spine_info(book, store.blobs());
    if spine_of(keep).map_err(store_error)?.is_none() {
        for p in &others {
            let Some(spine) = spine_of(p.detail.row.id).map_err(store_error)? else {
                continue;
            };
            let blob = spine
                .thumb_path
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| name.parse::<ryn_store::BlobRef>().ok());
            if let Some(blob) = blob {
                events.push(Event::SpineSet {
                    book: keep,
                    spine: Some(blob),
                    origin: Some(spine.origin),
                    width: spine.width,
                    height: spine.height,
                });
                break;
            }
        }
    }
    for shelf in new_shelves(&kept, &others) {
        events.push(Event::ShelfAdded { book: keep, shelf });
    }
    // Status, progress, rating, and review (with "Contains spoilers"): the values of the kept
    // book; a missing one comes from the first other book that has it.
    if let Some(p) = first_with(&kept, &others, |s| s.status.is_some()) {
        events.push(Event::StatusSet {
            book: keep,
            status: p.state.status,
        });
    }
    // The reading place: the place of the kept book. Without one, the place of the book
    // whose EPUB the kept book now reads, else of the first other book that has one, with
    // the time of its record. A place without progress gives way to a place with progress,
    // also the place of the kept book: it is the start of a book that the user only looked
    // at, or a place in a book without text. The place belongs to the reading file of its
    // book: the kept book takes it only if it gets the original of that file (the file moves
    // to it, or the kept book has the same file). The kept book then reads that file, also if
    // it has an older original: `books_merged` names the format of that original (`reads`).
    // So the place, the bookmarks, and the highlights of the copy that the user read stay in
    // the file that the kept book opens.
    // If the kept book reads another file after the merge, its place belongs to the file that
    // goes. The kept book then takes the place of another book only at its own progress, and
    // its progress comes after the place that it has: the reader opens at the progress if the
    // place is not there.
    let mut reads = None;
    let own_place = store
        .cache()
        .reading_position_at(keep)
        .map_err(store_error)?
        .map(|(_, at)| at);
    let mut after = after_the_merge(&kept, &others, &moved);
    let own_file_goes = reading_hash(&after) != reading_hash(&kept.detail);
    let replaced = kept
        .state
        .percent_read
        .filter(|_| own_place.is_some() && own_file_goes);
    let mut taken = None;
    if own_place.is_none() || kept.state.percent_read.is_none() || replaced.is_some() {
        let epub_from = merge
            .files
            .iter()
            .find(|(format, _)| *format == Format::Epub)
            .map(|(_, book)| *book);
        let mut from: Vec<&Part> = others.iter().collect();
        from.sort_by_key(|p| {
            let has_progress = p.state.percent_read.is_some();
            (!has_progress, Some(p.detail.row.id) != epub_from)
        });
        for p in from {
            // Without progress on both sides, the kept book keeps its place.
            if own_place.is_some() && p.state.percent_read.is_none() {
                break;
            }
            // The progress of a place is in whole percent (`open_place` of `ryn-api`).
            if replaced.is_some_and(|own| p.state.percent_read.map(f32::floor) != Some(own.floor()))
            {
                continue;
            }
            // The place of a comic is the name and the index of a page. The reader finds the
            // page in each archive of the comic, and opens at the progress if the page is not
            // at that progress (`ryn_api::comic::place_page`).
            let format = if p.detail.is_comic() {
                None
            } else {
                let Some(original) = reading_original(p) else {
                    continue;
                };
                let kept_gets_it = match moved.iter().find(|(f, _)| *f == original.format) {
                    Some((_, from)) => *from == p.detail.row.id,
                    None => kept.formats.iter().any(|f| f.blob == original.blob),
                };
                if !kept_gets_it {
                    continue;
                }
                Some(original.format)
            };
            if let Some((position, at)) = store
                .cache()
                .reading_position_at(p.detail.row.id)
                .map_err(store_error)?
            {
                events.push(Event::ReadingPositionSet {
                    book: keep,
                    chapter: position.chapter,
                    offset: position.offset,
                    at,
                });
                reads = format;
                taken = Some(at);
                break;
            }
        }
    }
    // The progress. If the kept book gets the progress of another book but not its place, the
    // progress comes after the place that the kept book has: the reader opens at the later of
    // the two.
    if let Some(p) = first_with(&kept, &others, |s| s.percent_read.is_some()) {
        let at = p.state.progress_at.unwrap_or(now);
        events.push(Event::ProgressRecorded {
            book: keep,
            percent: p.state.percent_read.unwrap_or_default(),
            at: own_place
                .filter(|_| taken.is_none())
                .map_or(at, |place| at.max(just_after(place))),
            source: p.state.progress_source.clone(),
        });
    }
    if let Some(percent) = replaced
        && let Some(place) = taken.or(own_place)
        && kept.state.progress_at <= Some(place)
    {
        events.push(Event::ProgressRecorded {
            book: keep,
            percent,
            at: just_after(place),
            source: kept.state.progress_source.clone(),
        });
    }
    if let Some(p) = first_with(&kept, &others, |s| s.rating.is_some()) {
        events.push(Event::RatingSet {
            book: keep,
            rating: p.state.rating,
            at: p.state.rating_at.unwrap_or(now),
        });
    }
    if let Some(p) = first_with(&kept, &others, |s| s.review.is_some()) {
        events.push(Event::ReviewSet {
            book: keep,
            review: p.state.review.clone(),
            at: p.state.review_at.unwrap_or(now),
        });
        if p.state.review_spoilers {
            events.push(Event::ReviewSpoilersSet {
                book: keep,
                spoilers: true,
                at: p.state.review_at.unwrap_or(now),
            });
        }
    }
    // Reads, dates, and time read: the union, with one read in progress. The new reads get the numbers after the last
    // read of the kept book. So a read of the kept book that is in progress can have a lower
    // number than a finished read: the reading model finds the read in progress by its
    // outcome, not by its number, and the last finished read by its finish date
    // (`crates/ryn-host/src/reading.rs`).
    let open_start = open_read_start(&kept, &others);
    if let Some(open) = kept.state.reads.iter().rfind(|r| in_progress(r))
        && open.started != open_start
    {
        events.push(Event::ReadSet {
            book: keep,
            read: open.number,
            started: open_start,
            finished: open.finished,
            outcome: open.outcome,
            rating: open.rating,
        });
    }
    let mut number = kept.state.reads.iter().map(|r| r.number).max().unwrap_or(0);
    for read in new_reads(&kept, &others) {
        // A read of a hostile log can have the largest number: the merge then has no
        // number for the next read.
        number = number
            .checked_add(1)
            // Not UI text: an error for developers: a merge keeps the read numbers.
            .ok_or_else(|| ApiError::invalid("the kept book has no read number left"))?;
        events.push(Event::ReadSet {
            book: keep,
            read: number,
            started: if in_progress(read) {
                open_start
            } else {
                read.started
            },
            finished: read.finished,
            outcome: read.outcome,
            rating: read.rating,
        });
    }
    // The time read of the device: the time read of a book less its time in the reader,
    // which each `reading_time_recorded` record already added to it. It comes over only
    // if the kept book has none, from the first other book where it is above 0. So the time
    // in the reader of the kept book does not stop it. The record replaces the time read of
    // the kept book, so it holds the time in the reader of the kept book too; the copies of
    // the records below add the time in the reader of the other books.
    let (device, sessions) = new_time(store, &kept, &others)?;
    if let Some((seconds, at)) = device {
        events.push(Event::TimeSpentRecorded {
            book: keep,
            seconds: kept.state.time_spent.unwrap_or(0).saturating_add(seconds),
            at: at.unwrap_or(now),
        });
    }
    for session in sessions {
        events.push(Event::ReadingTimeRecorded {
            book: keep,
            started: session.started,
            seconds: session.seconds,
            sample_words: session.sample_words,
            sample_seconds: session.sample_seconds,
            sample_pages: session.sample_pages,
        });
    }
    // Highlights and notes: all of them move, with their anchors and their device
    // positions. The placement rules place them in the kept book when it opens.
    // A highlight that does not place shows under "Not found in this copy".
    for (from, a) in new_annotations(&kept, &others) {
        let position = store
            .cache()
            .annotation_position(from, &a.id)
            .map_err(store_error)?
            .unwrap_or_default();
        events.push(Event::AnnotationSet {
            book: keep,
            id: a.id.clone(),
            kind: a.kind,
            text: a.text.clone(),
            note: a.note.clone(),
            chapter_title: a.chapter_title.clone(),
            chapter_index: a.chapter_index,
            chapter_progress: a.chapter_progress,
            position,
            created: a.created,
            modified: a.modified,
            source: a.source.clone(),
            color: a.color,
            context: a.context.clone(),
            anchor: a.anchor.clone(),
            location: a.location.clone(),
        });
    }
    // Bookmarks move too. A place belongs to the reading file of its book, so a bookmark of
    // another file goes to the place of its text in the file that the kept book reads now,
    // also a bookmark of the kept book whose file goes. A bookmark whose text is not there
    // stays in the list, without a page.
    if let Some(format) = reads {
        read_first(&mut after, format);
    }
    let carry = bookmarks_to_carry(&kept, &others, &after);
    let mut places: HashMap<&str, &Bookmark> = HashMap::new();
    if let Some(carry) = carry {
        match carried {
            Some(carried) if carried.of == carry => {
                places.extend(carried.bookmarks.iter().map(|b| (b.id.as_str(), b)));
            }
            _ => return Ok(Step::Find(carry)),
        }
    }
    let own = kept.detail.bookmarks.iter().filter_map(|b| {
        let moved = places.get(b.id.as_str())?;
        (moved.position != b.position).then_some(*moved)
    });
    let new = new_bookmarks(&kept, &others);
    let new = new
        .iter()
        .map(|(_, b)| *places.get(b.id.as_str()).unwrap_or(b));
    for b in own.chain(new) {
        events.push(Event::BookmarkSet {
            book: keep,
            id: b.id.clone(),
            chapter: b.position.chapter.clone(),
            offset: b.position.offset,
            title: b.title.clone(),
            text: b.text.clone(),
            created: b.created,
        });
    }
    // The details: those that the kept book does not have, and each tag of the other books.
    events.extend(new_details(&kept, &others));
    for (scheme, value) in new_identifiers(&kept, &others) {
        events.push(Event::IdentifierSet {
            book: keep,
            scheme,
            value: Some(value),
        });
    }
    for (key, value) in new_extras(&kept, &others) {
        events.push(Event::ExtraSet {
            book: keep,
            key,
            value: Some(value),
        });
    }
    // Device paths: a path of a removed book moves to the kept book on each device where
    // the kept book has none. Otherwise the copy stays on the device as a file without a
    // library book. The removed book loses each path.
    let mut devices: HashSet<String> = store
        .cache()
        .book_device_paths(keep)
        .map_err(store_error)?
        .into_iter()
        .map(|(device, _)| device)
        .collect();
    for p in &others {
        let id = p.detail.row.id;
        for (device, path) in store.cache().book_device_paths(id).map_err(store_error)? {
            if devices.insert(device.clone()) {
                events.push(Event::DevicePathSet {
                    book: keep,
                    device: device.clone(),
                    path: Some(path),
                });
            }
            events.push(Event::DevicePathSet {
                book: id,
                device,
                path: None,
            });
        }
    }
    let removed: Vec<BookId> = others.iter().map(|p| p.detail.row.id).collect();
    events.push(Event::BooksMerged {
        kept: keep,
        removed: removed.clone(),
        reads,
    });
    events.extend(removed.into_iter().map(|book| Event::BookRemoved { book }));
    Ok(Step::Append(events))
}
