//! Makes the test libraries of the performance measurements.
//!
//! The generator calls the public API of the business logic only: [`ryn_core::Core`] as a
//! [`ryn_api::Backend`]. Each book is a copy of a real source book with its own title,
//! authors, language, series, publication date, and cover. The reading data (statuses,
//! shelves, ratings, progress, last-read dates, and highlights) goes through the same API
//! calls that the UI makes. The core takes a clock that the generator sets before each
//! call, so the same size gives the same library.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Instant;

use ryn_api::calls::*;
use ryn_api::{
    BookId, BookQuery, LibraryInfo, NewHighlight, ReadOutcome, ReadingStatus, Timestamp,
};
use ryn_core::Core;
use ryn_core::config::Paths;

pub mod cover;
pub mod epub;
pub mod plan;

use plan::BookPlan;

#[derive(Default)]
pub struct GenClock(AtomicI64);

impl GenClock {
    pub fn set(&self, at: Timestamp) {
        self.0.store(at.0, Ordering::SeqCst);
    }
}

impl ryn_store::Clock for GenClock {
    fn now(&self) -> Timestamp {
        Timestamp(self.0.load(Ordering::SeqCst))
    }
}

pub fn library_name(size: usize) -> String {
    format!("{size} books")
}

/// A core for the libraries under `home`, with `clock` and without network services.
pub fn core(home: &Path, clock: Arc<GenClock>) -> Result<Core, String> {
    let http: Arc<dyn ryn_http::HttpClient> = Arc::new(ryn_http::FakeHttp::new());
    Core::new(
        Paths::for_home(home),
        ryn_core::Services {
            clock,
            secrets: Arc::new(ryn_core::MemorySecrets::default()),
            http,
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: std::sync::Arc::new(ryn_speech::Silent),
        },
    )
    .map_err(|e| e.message)
}

fn io(path: &Path, error: std::io::Error) -> String {
    format!("{}: {error}", path.display())
}

fn slug(title: &str) -> String {
    let mut out = String::new();
    for c in title.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_owned()
}

fn first_inside<'a>(files: &'a [PathBuf], folder: &Path) -> Result<Option<&'a PathBuf>, String> {
    if !folder.exists() {
        return Ok(None);
    }
    let real = folder.canonicalize().map_err(|e| io(folder, e))?;
    // Each step of the path counts: a link in the folder can lead to a file elsewhere.
    Ok(files.iter().find(|file| {
        std::path::absolute(file).is_ok_and(|file| {
            file.ancestors().any(|step| {
                step.canonicalize()
                    .is_ok_and(|step| step.starts_with(&real))
            })
        })
    }))
}

/// Gives each source book an EPUB 3 in `work/sources`, and returns their paths in the
/// order of the source file names. Each source goes into a scratch library under `work`,
/// which converts a book in an older format. A source that does not convert is left out.
/// A source in a folder that this function clears is an error, and nothing is deleted.
pub fn prepare_sources(files: &[PathBuf], work: &Path) -> Result<Vec<PathBuf>, String> {
    let scratch = work.join("convert-home");
    let out = work.join("sources");
    for folder in [&scratch, &out] {
        if let Some(file) = first_inside(files, folder)? {
            return Err(format!(
                "{}: this tool deletes {}: move the source books to another folder",
                file.display(),
                folder.display()
            ));
        }
    }
    for folder in [&scratch, &out] {
        if folder.exists() {
            std::fs::remove_dir_all(folder).map_err(|e| io(folder, e))?;
        }
    }
    std::fs::create_dir_all(&out).map_err(|e| io(&out, e))?;
    let core = core(&scratch, Arc::new(GenClock::default()))?;
    let library = core.create_library("Sources").map_err(|e| e.message)?;
    let mut files = files.to_vec();
    files.sort();
    let mut prepared = Vec::new();
    for file in &files {
        let report = add_as_new_book(&core, &library.id, file)?;
        let Some(&book) = report.added.first() else {
            eprintln!("{}: left out: {:?}", file.display(), report.failed);
            continue;
        };
        let detail = core.book(&library.id, book).map_err(|e| e.message)?;
        let Some(epub) = detail.reading_epub() else {
            eprintln!("{}: left out: it has no EPUB 3", file.display());
            continue;
        };
        let bytes = std::fs::read(&epub.path).map_err(|e| io(&epub.path, e))?;
        if let Err(error) = epub::Source::read(bytes) {
            eprintln!("{}: left out: {error}", file.display());
            continue;
        }
        let stem = file
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let target = out.join(format!("{:03}-{stem}.epub", prepared.len()));
        std::fs::copy(&epub.path, &target).map_err(|e| io(&target, e))?;
        prepared.push(target);
    }
    drop(core);
    std::fs::remove_dir_all(&scratch).map_err(|e| io(&scratch, e))?;
    Ok(prepared)
}

/// Makes one library of each size under `home`, from the EPUB 3 `sources` that
/// [`prepare_sources`] made. The libraries fill at the same time, each with its own core
/// and clock.
pub fn make_libraries(
    home: &Path,
    sources: &[PathBuf],
    sizes: &[usize],
) -> Result<Vec<LibraryInfo>, String> {
    make_libraries_with(home, sources, sizes, Options::default())
}

/// The options of the libraries of the 3D library (`tools/readwyn-vm 3d-libraries`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Options {
    /// Each book gets a tag from the genres of the 3D library (`plan::with_genres`), so
    /// that the books fill its sections.
    pub genres: bool,
    /// The widest cover in pixels: a library of 60,000 books with covers of real size
    /// does not fit on the disk of the VM.
    pub cover_width: Option<u32>,
}

pub fn make_libraries_with(
    home: &Path,
    sources: &[PathBuf],
    sizes: &[usize],
    options: Options,
) -> Result<Vec<LibraryInfo>, String> {
    if sources.is_empty() {
        return Err("no source books".to_owned());
    }
    let libraries = {
        let core = core(home, Arc::new(GenClock::default()))?;
        let existing = core.libraries().map_err(|e| e.message)?;
        let mut made = Vec::new();
        for &size in sizes {
            let name = library_name(size);
            if existing.iter().any(|l| l.name == name) {
                return Err(format!(
                    "{} already has the library “{name}”",
                    home.display()
                ));
            }
            made.push(core.create_library(&name).map_err(|e| e.message)?);
        }
        made
    };
    let sources: Vec<epub::Source> = sources
        .iter()
        .map(|path| {
            let bytes = std::fs::read(path).map_err(|e| io(path, e))?;
            epub::Source::read(bytes).map_err(|e| format!("{}: {e}", path.display()))
        })
        .collect::<Result<_, _>>()?;
    std::thread::scope(|scope| {
        let workers: Vec<_> = libraries
            .iter()
            .zip(sizes)
            .map(|(library, &size)| {
                let sources = &sources;
                scope.spawn(move || fill(home, library, size, sources, options))
            })
            .collect();
        workers
            .into_iter()
            .map(|w| {
                w.join()
                    .unwrap_or_else(|_| Err("a worker panicked".to_owned()))
            })
            .collect::<Result<Vec<()>, String>>()
    })?;
    Ok(libraries)
}

fn fill(
    home: &Path,
    library: &LibraryInfo,
    size: usize,
    sources: &[epub::Source],
    options: Options,
) -> Result<(), String> {
    let started = Instant::now();
    let clock = Arc::new(GenClock::default());
    let core = core(home, clock.clone())?;
    let id = &library.id;
    let mut plans = plan::plan(size, sources.len());
    if options.genres {
        plan::with_genres(&mut plans);
    }
    if let Some(max) = options.cover_width {
        for book in &mut plans {
            if book.cover.width > max {
                book.cover.height = book.cover.height * max / book.cover.width;
                book.cover.width = max;
            }
        }
    }
    let scratch =
        std::env::temp_dir().join(format!("ryn-make-library-{}-{size}", std::process::id()));
    std::fs::create_dir_all(&scratch).map_err(|e| io(&scratch, e))?;

    let mut books: Vec<BookId> = Vec::with_capacity(size);
    for book in &plans {
        clock.set(book.added);
        let cover = cover::jpeg(&book.cover);
        let bytes = sources[book.source].copy(book, &format!("{size}:{}", book.index), &cover)?;
        let file = scratch.join(format!("{}.epub", slug(&book.title)));
        std::fs::write(&file, bytes).map_err(|e| io(&file, e))?;
        let report = add_as_new_book(&core, id, &file)?;
        std::fs::remove_file(&file).map_err(|e| io(&file, e))?;
        let added = report.added.first().copied().ok_or_else(|| {
            format!(
                "book {} was not added: {:?} {:?}",
                book.index, report.failed, report.duplicates
            )
        })?;
        books.push(added);
        if (book.index + 1) % 500 == 0 {
            eprintln!(
                "{}: {} added, {:.0?}",
                library.name,
                book.index + 1,
                started.elapsed()
            );
        }
    }
    std::fs::remove_dir_all(&scratch).map_err(|e| io(&scratch, e))?;

    for (book, &added) in plans.iter().zip(&books) {
        reading(&core, &clock, id, added, book).map_err(|e| format!("book {}: {e}", book.index))?;
    }

    let mut unplaced = 0;
    for (book, &added) in plans.iter().zip(&books) {
        if book.highlights.is_empty() {
            continue;
        }
        let reader = core.open_reader(id, added).map_err(|e| e.message)?;
        let lengths = &reader.chapter_lengths;
        let mut long: Vec<u32> = (0..lengths.len() as u32)
            .filter(|&c| lengths[c as usize] >= 2000)
            .collect();
        if long.is_empty() {
            long = (0..lengths.len() as u32)
                .filter(|&c| lengths[c as usize] >= 400)
                .collect();
        }
        for highlight in &book.highlights {
            let Some(&chapter) = long.get((highlight.chapter * long.len() as f64) as usize) else {
                unplaced += 1;
                continue;
            };
            let length = lengths[chapter as usize];
            let span = highlight.length.min(length / 2);
            let start = (highlight.start * (length - span - 1) as f64) as u32;
            clock.set(highlight.at);
            let made = core.create_highlight(
                id,
                added,
                &NewHighlight {
                    chapter,
                    start,
                    end: start + span,
                    color: highlight.color,
                    note: highlight.note.clone(),
                },
            );
            if made.is_err() {
                unplaced += 1;
            }
        }
        core.close_reader(id, added).map_err(|e| e.message)?;
    }

    // The thumbnails belong to the library before the measurements: the grid's from the
    // first list, the book screen's from the first look at each book.
    core.list_books(id, &BookQuery::default())
        .map_err(|e| e.message)?;
    for &book in &books {
        core.book(id, book).map_err(|e| e.message)?;
    }
    eprintln!(
        "{}: done in {:.0?}; {unplaced} highlights left out",
        library.name,
        started.elapsed()
    );
    Ok(())
}

/// Gives the books of the library "<size> books" under `home` the tags and the page
/// counts of `plan::with_genres` (a library made before `--genres` set them). Book `n` of the
/// library is book `n - 1` of the plan, as `fill` adds them; a removed book is left out.
/// Returns the number of books that changed.
pub fn retag(home: &Path, size: usize) -> Result<usize, String> {
    let core = core(home, Arc::new(GenClock::default()))?;
    let name = library_name(size);
    let library = core
        .libraries()
        .map_err(|e| e.message)?
        .into_iter()
        .find(|l| l.name == name)
        .ok_or_else(|| format!("{} has no library “{name}”", home.display()))?;
    let mut plans = plan::plan(size, 1);
    plan::with_genres(&mut plans);
    let rows = core
        .list_books(&library.id, &BookQuery::default())
        .map_err(|e| e.message)?;
    let mut changed = 0;
    for row in rows {
        let Some(book) = plans.get((row.id.0 as usize).wrapping_sub(1)) else {
            continue;
        };
        let edit = ryn_api::BookEdit {
            tags: Some(book.tags.clone()),
            page_count: book.pages.map(Some),
            ..Default::default()
        };
        core.edit_details(&library.id, row.id, &edit)
            .map_err(|e| format!("book {}: {}", row.id.0, e.message))?;
        changed += 1;
    }
    Ok(changed)
}

/// The first and the last day of the reading time that [`add_reading_time`] records.
pub const READING_FROM: &str = "2023-10-01T00:00:00Z";
pub const READING_TO: &str = "2026-10-20T00:00:00Z";

/// Gives the library "<size> books" under `home` reading time in the reader, as a reader of
/// reading stats has it: one session on most days from
/// [`READING_FROM`] to [`READING_TO`], each of 10 to 50 pages a minute apart, in the
/// evening. Book `n` of a day is deterministic. The sessions go through the calls of the
/// reader (`open_reader`, `set_reading_position`, `close_reader`). Returns the number of
/// sessions.
pub fn add_reading_time(home: &Path, size: usize) -> Result<usize, String> {
    add_reading_time_between(home, &library_name(size), READING_FROM, READING_TO)
}

/// [`add_reading_time`] for the library `name` under `home`, from the day of `from` to the day
/// before `to` (RFC 3339).
pub fn add_reading_time_between(
    home: &Path,
    name: &str,
    from: &str,
    to: &str,
) -> Result<usize, String> {
    let clock = Arc::new(GenClock::default());
    let core = core(home, clock.clone())?;
    let name = name.to_owned();
    let library = core
        .libraries()
        .map_err(|e| e.message)?
        .into_iter()
        .find(|l| l.name == name)
        .ok_or_else(|| format!("{} has no library “{name}”", home.display()))?;
    let rows = core
        .list_books(&library.id, &BookQuery::default())
        .map_err(|e| e.message)?;
    // A comic is readable, but the reader of text cannot open it: it gets no reading time.
    let books: Vec<BookId> = rows
        .iter()
        .filter(|r| r.readable)
        .filter(|r| {
            let opened = core.open_reader(&library.id, r.id).is_ok();
            if opened {
                let _ = core.close_reader(&library.id, r.id);
            }
            opened
        })
        .map(|r| r.id)
        .collect();
    if books.is_empty() {
        return Err(format!("“{name}” has no book to read"));
    }
    let from = Timestamp::parse_rfc3339(from).ok_or("a start date")?.0;
    let to = Timestamp::parse_rfc3339(to).ok_or("an end date")?.0;
    const DAY: i64 = 86_400_000;
    let mut sessions = 0;
    let mut day = 0i64;
    while from + day * DAY < to {
        let n = day as usize;
        day += 1;
        // About one day in seven has no reading.
        if (n * 2_654_435_761) % 7 == 3 {
            continue;
        }
        // A book is read on 10 days in a row.
        let book = books[(n / 10 * 7919) % books.len()];
        let pages = 10 + (n * 37) % 41;
        // 19:00 to 22:59 UTC.
        let start = from + (day - 1) * DAY + (19 * 3600 + ((n * 997) % (4 * 3600)) as i64) * 1000;
        clock.set(Timestamp(start));
        let reader = core.open_reader(&library.id, book).map_err(|e| e.message)?;
        let Some(chapter) = reader.chapters.iter().max_by_key(|c| c.len()).cloned() else {
            continue;
        };
        for page in 1..=pages {
            clock.set(Timestamp(start + page as i64 * 60_000));
            core.set_reading_position(
                &library.id,
                book,
                &ryn_api::ReadingPosition {
                    chapter: chapter.clone(),
                    offset: page as u32 * 30,
                },
            )
            .map_err(|e| e.message)?;
        }
        clock.set(Timestamp(start + (pages as i64 + 1) * 60_000));
        core.close_reader(&library.id, book)
            .map_err(|e| e.message)?;
        sessions += 1;
        if sessions % 200 == 0 {
            eprintln!("{name}: {sessions} sessions");
        }
    }
    Ok(sessions)
}

/// Finishes books of the library `name` under `home` on given days, as a reader does: each
/// book of `finishes` (a title and an RFC 3339 time) becomes "Currently reading" 12 days
/// before its time, has half its progress 5 days before, and is "Read" at its time. A read
/// that is open 12 days before is abandoned then, so that the finished read is a new one (the
/// home `stats` of the speech checks). Returns the number of books.
pub fn finish_books(
    home: &Path,
    name: &str,
    finishes: &[(String, String)],
) -> Result<usize, String> {
    const DAY: i64 = 86_400_000;
    let clock = Arc::new(GenClock::default());
    let core = core(home, clock.clone())?;
    let e = |e: ryn_api::ApiError| e.message;
    let library = core
        .libraries()
        .map_err(e)?
        .into_iter()
        .find(|l| l.name == name)
        .ok_or_else(|| format!("{} has no library “{name}”", home.display()))?;
    let rows = core
        .list_books(&library.id, &BookQuery::default())
        .map_err(e)?;
    for (title, at) in finishes {
        let book = rows
            .iter()
            .find(|r| &r.title == title)
            .ok_or_else(|| format!("“{name}” has no book “{title}”"))?
            .id;
        let at = Timestamp::parse_rfc3339(at)
            .ok_or_else(|| format!("no time in {at}"))?
            .0;
        clock.set(Timestamp(at - 12 * DAY));
        let reads = core.book(&library.id, book).map_err(e)?.reads;
        if reads.iter().any(|r| r.outcome == ReadOutcome::InProgress) {
            core.set_status(&library.id, book, Some(ReadingStatus::DidNotFinish))
                .map_err(e)?;
        }
        core.set_status(&library.id, book, Some(ReadingStatus::CurrentlyReading))
            .map_err(e)?;
        clock.set(Timestamp(at - 5 * DAY));
        core.record_progress(&library.id, book, 50.).map_err(e)?;
        clock.set(Timestamp(at));
        core.set_status(&library.id, book, Some(ReadingStatus::Read))
            .map_err(e)?;
    }
    Ok(finishes.len())
}

fn reading(
    core: &Core,
    clock: &GenClock,
    id: &ryn_api::LibraryId,
    book: BookId,
    plan: &BookPlan,
) -> Result<(), String> {
    let e = |e: ryn_api::ApiError| e.message;
    if !plan.tags.is_empty() {
        let edit = ryn_api::BookEdit {
            tags: Some(plan.tags.clone()),
            page_count: plan.pages.map(Some),
            ..Default::default()
        };
        core.edit_details(id, book, &edit).map_err(e)?;
    }
    match plan.status {
        None => {}
        Some(status @ (ReadingStatus::ToRead | ReadingStatus::NextUp)) => {
            clock.set(Timestamp(plan.added.0 + 3_600_000));
            core.set_status(id, book, Some(status)).map_err(e)?;
        }
        Some(status) => {
            let started = plan.started.expect("a started book has a start");
            let last = plan.last_read.expect("a started book has a last read");
            let progress = plan.progress.expect("a started book has progress");
            clock.set(started);
            core.set_status(id, book, Some(ReadingStatus::CurrentlyReading))
                .map_err(e)?;
            clock.set(Timestamp((started.0 + last.0) / 2));
            core.record_progress(id, book, progress).map_err(e)?;
            clock.set(last);
            match status {
                ReadingStatus::CurrentlyReading => {
                    core.record_progress(id, book, (progress + 3.).min(99.))
                        .map_err(e)?;
                }
                _ => core.set_status(id, book, Some(status)).map_err(e)?,
            }
        }
    }
    for shelf in &plan.shelves {
        core.set_shelf(id, book, shelf, true).map_err(e)?;
    }
    if plan.rating.is_some() {
        core.set_rating(id, book, plan.rating).map_err(e)?;
    }
    Ok(())
}

/// Adds one file as a book of its own. A file that looks like a book of the library waits
/// for the review of "Add books"; a generated book is always a
/// book of its own, so the review takes it as "Add as a new book".
fn add_as_new_book(
    core: &ryn_core::Core,
    library: &ryn_api::LibraryId,
    file: &std::path::Path,
) -> Result<ryn_api::AddReport, String> {
    let report = core
        .add_books(library, &[file.to_path_buf()])
        .map_err(|e| e.message)?;
    if report.review.is_empty() {
        return Ok(report);
    }
    let choices: Vec<ryn_api::health::AddChoice> = report
        .review
        .iter()
        .map(|m| ryn_api::health::AddChoice {
            path: m.path.clone(),
            action: ryn_api::health::AddAction::NewBook,
        })
        .collect();
    core.add_reviewed(library, &choices).map_err(|e| e.message)
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
