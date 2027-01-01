//! The kept book gets its own record of everything that it takes: compaction drops the records of
//! the removed books and frees their blobs.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use ryn_api::details::{identifier_key, stored_scheme};
use ryn_api::health::{
    BookMerge, BookProgress, MergeFile, MergeFormat, MergePlan, ProgressChoice, ReadingData,
};
use ryn_api::{
    ApiError, ApiResult, BookDetail, BookId, BookKind, Bookmark, FileInfo, Format, ReadOutcome,
    ReadRecord, ReadingStatus, Timestamp,
};
use ryn_formats::{BookText, FormatError};
use ryn_store::{DeviceTime, Event, ReadingState, StatsSession, Store, StoredFormat};

use ryn_host::Host;
use ryn_host::store::reading_state;
use ryn_text::text;

use crate::store_error;

struct Part {
    detail: BookDetail,
    state: ReadingState,
    formats: Vec<StoredFormat>,
    place_at: Option<Timestamp>,
}

fn part(host: &dyn Host, store: &Store, book: BookId) -> ApiResult<Part> {
    let detail = host.detail(store, book)?;
    let state = reading_state(store, book)?;
    let formats = store.cache().formats_of(book).map_err(store_error)?;
    let place = store.cache().reading_position_at(book);
    let place_at = place.map_err(store_error)?.map(|(_, at)| at);
    Ok(Part {
        detail,
        state,
        formats,
        place_at,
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
    let formats: Vec<&[Format]> = std::iter::once(&kept)
        .chain(&others)
        .map(|p| p.detail.row.formats.as_slice())
        .collect();
    let mixed = |(i, one): (usize, &&[Format])| {
        let mut rest = formats[i + 1..].iter();
        rest.any(|other| BookKind::mix(one, other))
    };
    if formats.iter().enumerate().any(mixed) {
        return Err(ApiError::invalid(text!("core-health-merge-comic-and-text"))
            .marked(ryn_api::ErrorMark::SaysWhatFailed));
    }
    Ok((kept, others))
}

fn reading_original(p: &Part) -> Option<&StoredFormat> {
    let reading = p.detail.reading_epub()?;
    let hash = reading
        .converted_from
        .as_deref()
        .unwrap_or(&reading.content_hash);
    p.formats.iter().find(|f| f.blob.hash == hash)
}

/// The order of the files follows the cache, here and in `read_first`: a file that moves joins the
/// book after each file that is there.
fn after_the_merge(kept: &Part, others: &[Part], moved: &[(Format, BookId)]) -> BookDetail {
    let mut detail = kept.detail.clone();
    for (format, from) in moved {
        let stored = |p: &Part| {
            let file = p.formats.iter().find(|f| f.format == *format)?;
            Some(file.blob.hash.clone())
        };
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

fn reading_hash(detail: &BookDetail) -> Option<&str> {
    if detail.is_comic() {
        return None;
    }
    detail.reading_epub().map(|f| f.content_hash.as_str())
}

fn just_after(at: Timestamp) -> Timestamp {
    Timestamp(at.0.saturating_add(1))
}

fn read_key(read: &ReadRecord) -> (Option<Timestamp>, Option<Timestamp>, ReadOutcome) {
    (read.started, read.finished, read.outcome)
}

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

fn open_read_start(kept: &Part, others: &[Part]) -> Option<Timestamp> {
    std::iter::once(kept)
        .chain(others)
        .flat_map(|p| &p.state.reads)
        .filter(|read| in_progress(read))
        .filter_map(|read| read.started)
        .min()
}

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

fn new_identifiers(kept: &Part, others: &[Part]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for other in others {
        // One book can hold two cases of a scheme, each with its own value: both stay.
        let of_earlier_books = out.len();
        for (scheme, value) in &other.detail.identifiers {
            if stored_scheme(&kept.detail.identifiers, scheme).is_none()
                && !out[..of_earlier_books]
                    .iter()
                    .any(|(s, _)| identifier_key(s) == identifier_key(scheme))
            {
                out.push((scheme.clone(), value.clone()));
            }
        }
    }
    out
}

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
    // An estimate comes only with the word count that gives it.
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

/// It selects the first choice of the sheet, and the merge never uses it.
fn seems_started_again(p: &Part) -> bool {
    let (open, closed): (Vec<_>, Vec<_>) = p.state.reads.iter().partition(|r| in_progress(r));
    let last_end = closed.iter().map(|read| read.finished).max();
    last_end.is_some_and(|end| !open.is_empty() || p.state.progress_at > end)
}

fn is_further(p: &&Part) -> bool {
    p.state.percent_read >= Some(1.0)
}

/// A look into the first 1 % of a book stores 0 %, but so does a book that starts again. Only the
/// user knows which of the two it is.
fn progress_choice(kept: &Part, others: &[Part]) -> Option<ProgressChoice> {
    if is_further(&kept) {
        return None;
    }
    let further: Vec<&Part> = others.iter().filter(is_further).collect();
    let first = further.first()?;
    let likely = if seems_started_again(kept) {
        kept
    } else {
        first
    };
    let progress = |p: &Part| {
        Some(BookProgress {
            book: p.detail.row.id,
            percent: p.state.percent_read?,
        })
    };
    let own = progress(kept)?;
    let others = further.iter().filter_map(|p| progress(p));
    Some(ProgressChoice {
        books: std::iter::once(own).chain(others).collect(),
        likely: likely.detail.row.id,
    })
}

fn first_progress<'a>(kept: &Part, others: &'a [Part]) -> Option<&'a Part> {
    let first = first_with(kept, others, |s| s.percent_read.is_some())?;
    Some(others.iter().find(is_further).unwrap_or(first))
}

/// The other book that gives its progress, or None if the progress of the kept book stays.
fn chosen_progress<'a>(
    kept: &Part,
    others: &'a [Part],
    chosen: Option<BookId>,
) -> ApiResult<Option<&'a Part>> {
    match chosen {
        Some(book) if book == kept.detail.row.id => Ok(None),
        Some(book) => {
            let mut with_progress = others.iter().filter(|p| p.state.percent_read.is_some());
            let source = with_progress.find(|p| p.detail.row.id == book);
            // Not UI text: an error for developers: the sheet offers only the books of the plan.
            let error = || ApiError::invalid(format!("book {book} has no progress in the merge"));
            source.map(Some).ok_or_else(error)
        }
        // The progress of a copy can change after the sheet asked for the plan.
        None if progress_choice(kept, others).is_some() => Err(ApiError::invalid(text!(
            "core-health-merge-progress-changed"
        ))),
        None => Ok(first_progress(kept, others)),
    }
}

/// A merge never lowers the time read of the kept book. Without this rule, a short time of an
/// e-reader would replace a longer time that calibre kept.
fn new_device_times(kept: &Part, others: &[Part]) -> Vec<DeviceTime> {
    let own = &kept.state.device_time;
    let mut times = own.clone();
    for time in others.iter().flat_map(|p| &p.state.device_time) {
        let same = times.iter().find(|t| t.device == time.device);
        if same.is_none_or(|t| t.seconds < time.seconds) {
            DeviceTime::put(&mut times, time.clone());
        }
    }
    if DeviceTime::total(&times) <= DeviceTime::total(own) {
        return Vec::new();
    }
    times.retain(|t| !own.contains(t));
    times
}

fn new_sessions(store: &Store, others: &[Part]) -> ApiResult<Vec<StatsSession>> {
    let mut new = Vec::new();
    for p in others {
        let sessions = store.cache().reading_time_of(p.detail.row.id);
        new.extend(sessions.map_err(store_error)?);
    }
    Ok(new)
}

fn new_reading(store: &Store, kept: &Part, others: &[Part]) -> ApiResult<Vec<ReadingData>> {
    let gets = |has: fn(&ReadingState) -> bool| first_with(kept, others, has).is_some();
    let kinds = [
        (ReadingData::Status, gets(|s| s.status.is_some())),
        (
            ReadingData::Progress,
            first_progress(kept, others).is_some() || progress_choice(kept, others).is_some(),
        ),
        (ReadingData::Rating, gets(|s| s.rating.is_some())),
        (ReadingData::Review, gets(|s| s.review.is_some())),
        (
            ReadingData::Bookmarks,
            !new_bookmarks(kept, others).is_empty(),
        ),
        (
            ReadingData::TimeRead,
            !new_device_times(kept, others).is_empty() || !new_sessions(store, others)?.is_empty(),
        ),
    ];
    let new = kinds.into_iter().filter(|(_, new)| *new);
    Ok(new.map(|(kind, _)| kind).collect())
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Carry {
    file: PathBuf,
    bookmarks: Vec<Bookmark>,
    /// The file of each bookmark before the merge.
    old_files: Vec<PathBuf>,
}

pub(crate) struct Carried {
    of: Carry,
    bookmarks: Vec<Bookmark>,
}

impl Carry {
    fn carry_without_text(&self, new: &BookText, bookmarks: &mut [Bookmark]) {
        let mut opened: HashMap<&Path, Option<BookText>> = HashMap::new();
        for (bookmark, file) in bookmarks.iter_mut().zip(&self.old_files) {
            let position = &mut bookmark.position;
            if !bookmark.text.trim().is_empty() || new.chapter(&position.chapter).is_some() {
                continue;
            }
            let old = opened.entry(file);
            let old = old.or_insert_with(|| BookText::open_for_reading(file).ok());
            if let Some(old) = old {
                ryn_formats::carry_by_chapter_number(old, new, position);
            }
        }
    }

    /// It reads and parses the file, so it runs without the lock of the library.
    pub(crate) fn find(self) -> ApiResult<Carried> {
        let found = ryn_host::contained(|| {
            let text = BookText::open_for_reading(&self.file)?;
            let mut bookmarks = self.bookmarks.clone();
            ryn_formats::carry_bookmarks(&text, &mut bookmarks);
            self.carry_without_text(&text, &mut bookmarks);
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

pub(crate) enum Step {
    Append(Vec<Event>),
    Find(Carry),
}

fn bookmarks_to_carry(kept: &Part, others: &[Part], after: &BookDetail) -> Option<Carry> {
    let hash = reading_hash(after)?;
    let own = kept.detail.bookmarks.iter().map(|b| (kept, b));
    let file = |detail: &BookDetail| {
        let file = detail.reading_epub().map(|f| f.path.clone());
        file.unwrap_or_default()
    };
    let (bookmarks, old_files): (Vec<Bookmark>, Vec<PathBuf>) = own
        .chain(new_bookmarks(kept, others))
        .filter(|(p, _)| reading_hash(&p.detail) != Some(hash))
        .map(|(p, b)| (b.clone(), file(&p.detail)))
        .unzip();
    (!bookmarks.is_empty()).then(|| Carry {
        file: file(after),
        bookmarks,
        old_files,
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
        progress: progress_choice(&kept, &others),
    })
}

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

pub(crate) fn events(
    host: &dyn Host,
    store: &Store,
    merge: &BookMerge,
    carried: Option<&Carried>,
) -> ApiResult<Step> {
    let keep = merge.keep;
    let (kept, others) = parts(host, store, keep, &merge.others)?;
    // The merge removes the other books, so a choice of a file that the kept book does not have
    // would lose their file.
    for (format, from) in &merge.files {
        file_of(&kept, &others, *format, *from)?;
    }
    let now = store.now();
    let mut events = Vec::new();
    let mut formats: BTreeSet<Format> = BTreeSet::new();
    for p in &others {
        formats.extend(p.formats.iter().map(|f| f.format));
    }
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
    if store.cache().cover_of(keep).map_err(store_error)?.is_none() {
        for p in &others {
            if let Some(cover) = store
                .cache()
                .cover_of(p.detail.row.id)
                .map_err(store_error)?
            {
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
    if let Some(p) = first_with(&kept, &others, |s| s.status.is_some()) {
        events.push(Event::StatusSet {
            book: keep,
            status: p.state.status,
        });
    }
    // A place belongs to the reading file of its book, so it comes only with the original of that
    // file (`reads`), and only at the progress of the kept book in whole percent.
    // The reader opens at the later of the place and the progress, so the progress comes after a
    // place that it was not stored with.
    let mut reads = None;
    let own_place = kept.place_at;
    let mut after = after_the_merge(&kept, &others, &moved);
    let own_file_goes = reading_hash(&after) != reading_hash(&kept.detail);
    let from_other = chosen_progress(&kept, &others, merge.progress)?;
    let source = from_other.unwrap_or(&kept);
    let percent = source.state.percent_read;
    let mut taken = None;
    if own_place.is_none() || from_other.is_some() || (own_file_goes && percent.is_some()) {
        let epub_from = merge
            .files
            .iter()
            .find(|(format, _)| *format == Format::Epub)
            .map(|(_, book)| *book);
        let mut from: Vec<&Part> = others.iter().collect();
        from.sort_by_key(|p| Some(p.detail.row.id) != epub_from);
        for p in from {
            if p.state.percent_read.map(f32::floor) != percent.map(f32::floor) {
                continue;
            }
            // The place of a comic names a page, and the reader finds the page in each archive of
            // the comic.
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
                    block: position.block,
                    at,
                });
                reads = format;
                taken = Some(at);
                break;
            }
        }
        if let Some(percent) = percent {
            let recorded = source.state.progress_at;
            let mut at = recorded.unwrap_or(now);
            if let Some(place) = taken.or(own_place)
                && (place > at || (place == at && taken.is_none()))
            {
                at = just_after(place);
            }
            if from_other.is_some() || Some(at) != recorded {
                events.push(Event::ProgressRecorded {
                    book: keep,
                    percent,
                    at,
                    source: source.state.progress_source.clone(),
                    undated: source.state.last_read.is_none() || Some(at) <= kept.state.last_read,
                });
            }
        }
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
    for time in new_device_times(&kept, &others) {
        events.push(Event::TimeSpentRecorded {
            book: keep,
            seconds: time.seconds,
            at: time.at,
            device: time.device,
        });
    }
    for session in new_sessions(store, &others)? {
        events.push(Event::ReadingTimeRecorded {
            book: keep,
            started: session.started,
            seconds: session.seconds,
            sample_words: session.sample_words,
            sample_seconds: session.sample_seconds,
            sample_pages: session.sample_pages,
        });
    }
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
            block: b.position.block,
            title: b.title.clone(),
            text: b.text.clone(),
            created: b.created,
        });
    }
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
