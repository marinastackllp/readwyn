use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{BookDetail, BookQuery, LibraryInfo, ReadOutcome};
use ryn_fixtures::books::{BookSpec, cover_jpeg_sized, epub, paragraphs};
use ryn_make_library::{library_name, make_libraries, prepare_sources};

/// Three source books in EPUB 2: the generator converts them to EPUB 3 first.
fn sources(dir: &Path) -> Vec<PathBuf> {
    ["Walden", "Meditations", "Persuasion"]
        .iter()
        .enumerate()
        .map(|(i, title)| {
            let mut spec = BookSpec::new(title, "Source Author");
            spec.chapters = (0..4)
                .map(|c| paragraphs(30, 40, &format!("word{i}{c}")))
                .collect();
            spec.cover = Some(cover_jpeg_sized([200, 40, 40], [20, 20, 90], 400, 600));
            let path = dir.join(format!("{title}.epub"));
            std::fs::write(&path, epub(&spec)).unwrap();
            path
        })
        .collect()
}

fn core(home: &Path) -> Arc<ryn_core::Core> {
    Arc::new(ryn_make_library::core(home, Arc::new(ryn_make_library::GenClock::default())).unwrap())
}

/// Every book of the library, with paths relative to the home and annotation IDs left
/// out: the core makes a new UUID for each highlight.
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
        let libraries = make_libraries(&home, &prepared, &[6]).unwrap();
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
        // The same files under another spelling of the folder.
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
    let libraries = make_libraries(&home, &prepared, &[10, 20]).unwrap();
    assert_eq!(
        libraries.iter().map(|l| l.name.clone()).collect::<Vec<_>>(),
        vec![library_name(10), library_name(20)]
    );

    for (library, size) in libraries.iter().zip([10, 20]) {
        let details = books(&home, library);
        assert_eq!(details.len(), size);
        let rows: Vec<_> = details.iter().map(|d| &d.row).collect();

        let covers: BTreeSet<_> = rows.iter().map(|r| r.cover_path.clone().unwrap()).collect();
        assert_eq!(covers.len(), size, "one cover for each book");
        for cover in &covers {
            let (width, height) = jpeg_size(&home.join(cover));
            assert!(
                width >= 600 && height * 10 >= width * 14,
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

        // The book that the library shows first (the latest added) is read now and has
        // highlights.
        let first = rows.iter().max_by_key(|r| r.date_added).unwrap();
        assert_eq!(first.status, Some(ryn_api::ReadingStatus::CurrentlyReading));
        assert!(first.highlights > 0);
    }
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

/// `--reading-time` gives a library reading in the reader: about six sessions a week,
/// each of 10 to 50 minutes. Three weeks of it here; the tool makes three years.
#[test]
fn reading_time_fills_the_reading_stats() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let work = dir.path().join("work");
    let prepared = prepare_sources(&sources(dir.path()), &work).unwrap();
    // Size 9: the scratch folder of a size is per process, and other tests make 6, 7, 8, 10,
    // and 20.
    make_libraries(&home, &prepared, &[9]).unwrap();
    let sessions = ryn_make_library::add_reading_time_between(
        &home,
        &ryn_make_library::library_name(9),
        "2026-09-01T00:00:00Z",
        "2026-09-22T00:00:00Z",
    )
    .unwrap();
    assert!((15..=21).contains(&sessions), "{sessions}");
    // The stats of 1 October 2026: the days of September are in all time.
    let clock = Arc::new(ryn_make_library::GenClock::default());
    clock.set(ryn_api::Timestamp::parse_rfc3339("2026-10-01T12:00:00Z").unwrap());
    let core = ryn_make_library::core(&home, clock).unwrap();
    let library = core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| l.name == library_name(9))
        .unwrap();
    let stats = core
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

/// A comic of the library (the home `stats` of the speech checks) has no text to read in the
/// reader: the reading time leaves it out.
#[test]
fn reading_time_leaves_out_a_comic() {
    let Some(comic) = ryn_test_rules::private::file("corpus/comics/the-lantern-keeper-1.cbz")
    else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let work = dir.path().join("work");
    let prepared = prepare_sources(&sources(dir.path()), &work).unwrap();
    // Size 8: the scratch folder of a size is per process.
    make_libraries(&home, &prepared, &[8]).unwrap();
    let core = core(&home);
    let library = core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| l.name == library_name(8))
        .unwrap();
    core.add_books(&library.id, &[comic]).unwrap();
    drop(core);
    let sessions = ryn_make_library::add_reading_time_between(
        &home,
        &library_name(8),
        "2026-09-01T00:00:00Z",
        "2026-09-22T00:00:00Z",
    )
    .unwrap();
    assert!((15..=21).contains(&sessions), "{sessions}");
}

/// `finish_books` gives a book a read that ends at the given time (the home `stats` of the
/// speech checks).
#[test]
fn a_finished_book_has_a_read_that_ends_at_its_time() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let work = dir.path().join("work");
    let prepared = prepare_sources(&sources(dir.path()), &work).unwrap();
    // Size 7: the scratch folder of a size is per process, and each test has its own size.
    make_libraries(&home, &prepared, &[7]).unwrap();
    let before = core(&home);
    let library = before
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| l.name == library_name(7))
        .unwrap();
    let rows = before
        .list_books(&library.id, &BookQuery::default())
        .unwrap();
    let book = rows.iter().find(|r| r.status.is_none()).unwrap().clone();
    drop(before);
    let finishes = [(book.title.clone(), "2025-11-30T20:00:00Z".to_owned())];
    let n = ryn_make_library::finish_books(&home, &library_name(7), &finishes).unwrap();
    assert_eq!(n, 1);
    let core = core(&home);
    let detail = core.book(&library.id, book.id).unwrap();
    let end = ryn_api::Timestamp::parse_rfc3339("2025-11-30T20:00:00Z").unwrap();
    assert_eq!(
        detail.reads.iter().map(|r| r.finished).collect::<Vec<_>>(),
        [Some(end)]
    );
}

#[test]
fn a_finished_book_that_was_being_read_has_a_read_of_12_days() {
    let time = |text: &str| ryn_api::Timestamp::parse_rfc3339(text).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let work = dir.path().join("work");
    let prepared = prepare_sources(&sources(dir.path()), &work).unwrap();
    // Size 5: the scratch folder of a size is per process, and each test has its own size.
    let library = make_libraries(&home, &prepared, &[5]).unwrap().remove(0);
    let start = time("2027-11-18T20:00:00Z");
    let book = books(&home, &library)
        .into_iter()
        .find(|b| {
            b.reads.iter().any(|r| {
                r.outcome == ReadOutcome::InProgress && r.started.is_some_and(|s| s < start)
            })
        })
        .expect("a book that is being read");
    let end = "2027-11-30T20:00:00Z";
    let finishes = [(book.row.title.clone(), end.to_owned())];
    ryn_make_library::finish_books(&home, &library.name, &finishes).unwrap();
    let after = core(&home).book(&library.id, book.row.id).unwrap();
    assert_eq!(after.row.status, Some(ryn_api::ReadingStatus::Read));
    let finished: Vec<_> = after
        .reads
        .iter()
        .filter(|r| r.finished == Some(time(end)))
        .map(|r| (r.outcome, r.started))
        .collect();
    assert_eq!(finished, [(ReadOutcome::Finished, Some(start))]);
}
