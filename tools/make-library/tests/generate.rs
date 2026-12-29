use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{BookDetail, BookQuery, LibraryInfo, ReadOutcome, ReadingStatus, Timestamp};
use ryn_fixtures::books::{BookSpec, cbz_sized, cover_jpeg_sized, epub, paragraphs};
use ryn_make_library::{GenClock, Options, library_name, make_libraries_with, prepare_sources};

fn sources(dir: &Path) -> Vec<PathBuf> {
    ["Walden", "Meditations", "Persuasion"]
        .iter()
        .enumerate()
        .map(|(i, title)| {
            let mut spec = BookSpec::new(title, "Source Author");
            spec.chapters = (0..2)
                .map(|c| paragraphs(10, 40, &format!("word{i}{c}")))
                .collect();
            spec.cover = Some(cover_jpeg_sized([200, 40, 40], [20, 20, 90], 40, 60));
            let path = dir.join(format!("{title}.epub"));
            std::fs::write(&path, epub(&spec)).unwrap();
            path
        })
        .collect()
}

/// The width of the plan makes each cover slow to encode and to read.
const COVER_WIDTH: u32 = 60;

fn make(home: &Path, prepared: &[PathBuf], sizes: &[usize]) -> Vec<LibraryInfo> {
    let options = Options {
        cover_width: Some(COVER_WIDTH),
        ..Options::default()
    };
    make_libraries_with(home, prepared, sizes, options).unwrap()
}

fn time(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(text).unwrap()
}

fn core_at(home: &Path, at: &str) -> Arc<ryn_core::Core> {
    let clock = Arc::new(GenClock::default());
    clock.set(time(at));
    Arc::new(ryn_make_library::core(home, clock).unwrap())
}

fn core(home: &Path) -> Arc<ryn_core::Core> {
    Arc::new(ryn_make_library::core(home, Arc::default()).unwrap())
}

fn books(home: &Path, library: &LibraryInfo) -> Vec<BookDetail> {
    let core = core(home);
    let rows = core.list_books(&library.id, &BookQuery::default()).unwrap();
    rows.iter()
        .map(|row| {
            let mut detail = core.book(&library.id, row.id).unwrap();
            let relative = |p: &mut Option<PathBuf>| {
                if let Some(path) = p {
                    *path = path.strip_prefix(home).unwrap().to_owned();
                }
            };
            relative(&mut detail.row.cover_path);
            detail.row.thumb_path = None;
            for file in &mut detail.files {
                file.path = file.path.strip_prefix(home).unwrap().to_owned();
            }
            for annotation in &mut detail.annotations {
                annotation.id.clear();
            }
            detail
        })
        .collect()
}

#[test]
fn the_same_size_gives_the_same_library() {
    let dir = tempfile::tempdir().unwrap();
    let files = sources(dir.path());
    let prepared = prepare_sources(&files, &dir.path().join("work")).unwrap();
    assert_eq!(prepared.len(), 3, "every source has an EPUB 3");

    let mut made = Vec::new();
    for run in ["a", "b"] {
        let home = dir.path().join(run);
        let libraries = make(&home, &prepared, &[6]);
        assert_eq!(libraries.len(), 1);
        assert_eq!(libraries[0].name, library_name(6));
        made.push(books(&home, &libraries[0]));
    }
    assert_eq!(made[0].len(), 6);
    assert_eq!(made[0], made[1]);
}

#[test]
fn source_books_in_the_work_folder_are_not_deleted() {
    let dir = tempfile::tempdir().unwrap();
    let work = dir.path().join("work");
    for cleared in ["sources", "convert-home"] {
        let folder = work.join(cleared);
        std::fs::create_dir_all(&folder).unwrap();
        let files = sources(&folder);
        let before: Vec<_> = files.iter().map(|f| std::fs::read(f).unwrap()).collect();
        let respelled = work.join("..").join("work").join(cleared);
        let other: Vec<_> = files
            .iter()
            .map(|f| respelled.join(f.file_name().unwrap()))
            .collect();
        for given in [&files, &other] {
            let result = prepare_sources(given, &work);
            for (file, bytes) in files.iter().zip(&before) {
                assert_eq!(
                    std::fs::read(file).ok().as_ref(),
                    Some(bytes),
                    "{}",
                    file.display()
                );
            }
            let error = result.unwrap_err();
            assert!(error.contains(&given[0].display().to_string()), "{error}");
        }
    }
}

#[cfg(unix)]
#[test]
fn links_to_source_books_in_the_work_folder_are_not_deleted() {
    let dir = tempfile::tempdir().unwrap();
    let books = dir.path().join("books");
    let folder = dir.path().join("work/sources");
    std::fs::create_dir_all(&books).unwrap();
    std::fs::create_dir_all(&folder).unwrap();
    let book = sources(&books).remove(0);
    let name = book.file_name().unwrap();
    std::os::unix::fs::symlink(&book, folder.join(name)).unwrap();
    std::os::unix::fs::symlink(&books, folder.join("shelf")).unwrap();
    let respelled = dir.path().join("work/../work");
    for given in [
        folder.join(name),
        folder.join("shelf").join(name),
        respelled.join("sources").join(name),
        respelled.join("sources/shelf").join(name),
    ] {
        let result = prepare_sources(std::slice::from_ref(&given), &dir.path().join("work"));
        assert!(given.exists(), "{}", given.display());
        assert!(result.is_err(), "{}", given.display());
    }
}

#[test]
fn each_book_has_its_own_cover_and_realistic_data() {
    let dir = tempfile::tempdir().unwrap();
    let files = sources(dir.path());
    let prepared = prepare_sources(&files, &dir.path().join("work")).unwrap();
    let home = dir.path().join("home");
    let size = 10;
    let libraries = make(&home, &prepared, &[1, size]);
    let names: Vec<_> = libraries.iter().map(|l| l.name.clone()).collect();
    assert_eq!(names, [library_name(1), library_name(size)]);
    assert_eq!(books(&home, &libraries[0]).len(), 1);

    let details = books(&home, &libraries[1]);
    assert_eq!(details.len(), size);
    let rows: Vec<_> = details.iter().map(|d| &d.row).collect();

    let covers: BTreeSet<_> = rows.iter().map(|r| r.cover_path.clone().unwrap()).collect();
    assert_eq!(covers.len(), size, "one cover for each book");
    for cover in &covers {
        let (width, height) = jpeg_size(&home.join(cover));
        assert!(
            width == COVER_WIDTH && height * 10 >= width * 14,
            "{width} x {height}"
        );
    }

    let titles: BTreeSet<_> = rows.iter().map(|r| r.title.clone()).collect();
    assert!(titles.len() >= size * 9 / 10, "{} titles", titles.len());
    let authors: BTreeSet<_> = rows.iter().flat_map(|r| r.authors.clone()).collect();
    assert!(authors.len() >= 3);
    let added: BTreeSet<_> = rows.iter().map(|r| r.date_added).collect();
    assert_eq!(added.len(), size);

    let statuses: BTreeSet<_> = rows.iter().filter_map(|r| r.status).collect();
    assert_eq!(statuses.len(), 5, "{statuses:?}");
    assert!(rows.iter().any(|r| r.status.is_none()));
    assert!(rows.iter().any(|r| !r.shelves.is_empty()));
    assert!(rows.iter().any(|r| r.rating.is_some()));
    assert!(
        rows.iter()
            .any(|r| r.percent_read.is_some_and(|p| p > 0. && p < 100.))
    );
    assert!(rows.iter().any(|r| r.last_read.is_some()));
    assert!(rows.iter().any(|r| r.series.is_some()));
    let languages: BTreeSet<_> = rows.iter().flat_map(|r| r.languages.clone()).collect();
    assert!(languages.len() >= 2, "{languages:?}");
    let highlighted = rows.iter().filter(|r| r.highlights > 0).count();
    assert!(
        highlighted >= 1 && highlighted < size,
        "{highlighted} highlighted"
    );
    assert!(rows.iter().all(|r| r.readable));

    let first = rows.iter().max_by_key(|r| r.date_added).unwrap();
    assert_eq!(first.status, Some(ReadingStatus::CurrentlyReading));
    assert!(first.highlights > 0);
}

fn jpeg_size(path: &Path) -> (u32, u32) {
    let bytes = std::fs::read(path).unwrap();
    let mut i = 2;
    while i + 9 < bytes.len() {
        let marker = bytes[i + 1];
        let length = u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
        if (0xc0..=0xc2).contains(&marker) {
            let height = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]) as u32;
            let width = u16::from_be_bytes([bytes[i + 7], bytes[i + 8]]) as u32;
            return (width, height);
        }
        i += 2 + length;
    }
    panic!("{} has no SOF marker", path.display());
}

const LIBRARY: &str = "Books";

fn library_of(home: &Path, files: &[PathBuf]) -> LibraryInfo {
    let core = core(home);
    let library = core.create_library(LIBRARY).unwrap();
    let report = core.add_books(&library.id, files).unwrap();
    assert_eq!(report.added.len(), files.len(), "{report:?}");
    library
}

#[test]
fn reading_time_fills_the_reading_stats() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let library = library_of(&home, &sources(dir.path())[..1]);
    let sessions = ryn_make_library::add_reading_time_between(
        &home,
        LIBRARY,
        "2026-09-01T00:00:00Z",
        "2026-09-08T00:00:00Z",
    )
    .unwrap();
    assert!((4..7).contains(&sessions), "most of 7 days: {sessions}");
    let stats = core_at(&home, "2026-10-01T12:00:00Z")
        .reading_stats(&ryn_api::StatsQuery {
            scope: ryn_api::StatsScope::Library(library.id),
            range: ryn_api::StatsRange::AllTime,
            day: None,
            zone: Some("UTC".into()),
            years_of: None,
        })
        .unwrap();
    assert!(
        stats.seconds > sessions as u64 * 10 * 60,
        "{} in {sessions} sessions",
        stats.seconds
    );
    assert!(stats.longest_streak.is_some_and(|s| s.days >= 2));
}

#[test]
fn reading_time_leaves_out_a_comic() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let comic = dir.path().join("comic.cbz");
    std::fs::write(&comic, cbz_sized("A Comic", "Ada Sample", 1, 40, 60)).unwrap();
    library_of(&home, &[comic]);
    let left = ryn_make_library::add_reading_time_between(
        &home,
        LIBRARY,
        "2026-09-01T00:00:00Z",
        "2026-09-02T00:00:00Z",
    );
    assert_eq!(left, Err(format!("“{LIBRARY}” has no book to read")));
}

const END: &str = "2027-11-30T20:00:00Z";

fn finished(home: &Path, library: &LibraryInfo) -> BookDetail {
    let title = books(home, library)[0].row.title.clone();
    let finishes = [(title, END.to_owned())];
    let finished = ryn_make_library::finish_books(home, LIBRARY, &finishes);
    assert_eq!(finished, Ok(1));
    books(home, library).remove(0)
}

#[test]
fn a_finished_book_has_a_read_that_ends_at_its_time() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let library = library_of(&home, &sources(dir.path())[..1]);
    let book = finished(&home, &library);
    assert_eq!(book.row.status, Some(ReadingStatus::Read));
    let ends: Vec<_> = book.reads.iter().map(|read| read.finished).collect();
    assert_eq!(ends, [Some(time(END))]);
}

#[test]
fn a_finished_book_that_was_being_read_has_a_read_of_12_days() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let library = library_of(&home, &sources(dir.path())[..1]);
    let id = books(&home, &library)[0].row.id;
    core_at(&home, "2027-10-01T20:00:00Z")
        .set_status(&library.id, id, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    let book = finished(&home, &library);
    assert_eq!(book.row.status, Some(ReadingStatus::Read));
    let of_the_end: Vec<_> = book
        .reads
        .iter()
        .filter(|read| read.finished == Some(time(END)))
        .map(|read| (read.outcome, read.started))
        .collect();
    let start = time("2027-11-18T20:00:00Z");
    assert_eq!(of_the_end, [(ReadOutcome::Finished, Some(start))]);
}
