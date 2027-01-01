use std::time::{Duration, Instant};

use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::health::{BookMerge, Check};
use ryn_api::{
    BookDetail, BookId, BookOrigin, BookQuery, ErrorMark, Format, ImportInto, JobState, LibraryId,
    NewHighlight, ReadingStatus,
};
use ryn_fixtures::books::{self, BookSpec};
use ryn_fixtures::calibre::{self, CustomValue, FileFormat};

const TITLE: &str = "Persepolis";
const AUTHOR: &str = "Marjane Satrapi";
const PAGE: usize = 4;

fn write_calibre(env: &Env, formats: &[FileFormat]) {
    let mut books = calibre::standard_books();
    books.truncate(1);
    let book = &mut books[0];
    book.id = 5;
    book.spec.title = TITLE.into();
    book.spec.authors = vec![AUTHOR.into()];
    book.formats = formats.to_vec();
    book.identifiers
        .push(("comicvine".into(), "4050-18216".into()));
    book.custom = vec![
        (
            "goodreads_shelves".into(),
            CustomValue::Texts(vec!["read".into(), "iran".into()]),
        ),
        ("kobo_percent_read".into(), CustomValue::Int(100)),
        ("word_count".into(), CustomValue::Int(41_000)),
    ];
    calibre::write_library(
        &env.home().join("Calibre Library"),
        &calibre::standard_columns(),
        &books,
    );
}

fn all(env: &Env, library: &LibraryId) -> Vec<BookDetail> {
    let mut books: Vec<BookDetail> = env
        .core
        .list_books(library, &BookQuery::default())
        .unwrap()
        .into_iter()
        .map(|row| env.core.book(library, row.id).unwrap())
        .collect();
    books.sort_by_key(|book| book.row.id);
    books
}

fn wait_for_the_import(env: &Env) {
    let deadline = Instant::now() + Duration::from_secs(60);
    while let Some(job) = env
        .core
        .jobs()
        .unwrap()
        .into_iter()
        .find(|job| job.state != JobState::Done)
    {
        assert_eq!(job.state, JobState::Running, "{job:?}");
        assert!(Instant::now() < deadline, "{job:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_calibre_book_with_a_text_and_a_comic_makes_two_books() {
    for formats in [
        [FileFormat::Epub, FileFormat::Cbz],
        [FileFormat::Cbz, FileFormat::Epub],
    ] {
        let env = Env::new();
        write_calibre(&env, &formats);
        let library = env.core.import_calibre(None).unwrap().library.id;
        let books = all(&env, &library);
        let shown: Vec<_> = books.iter().map(|b| b.row.formats.clone()).collect();
        assert_eq!(shown, [[Format::Epub], [Format::Cbz]]);
        let (text, comic) = (&books[0], &books[1]);
        assert_eq!(text.row.id, BookId(5));
        for book in [text, comic] {
            assert_eq!(book.row.title, TITLE);
            assert_eq!(book.row.authors, [AUTHOR]);
            assert!(book.row.cover_path.is_some());
            assert_eq!(book.row.series.as_ref().unwrap().name, "Dune");
            assert_eq!(book.tags, ["Science Fiction", "Novela"]);
            assert_eq!(book.description.as_deref(), Some("<p>A desert planet.</p>"));
            assert_eq!(book.pubdate.as_deref(), Some("1965-08-01"));
            assert_eq!(book.row.shelves, ["iran"]);
            assert_eq!(book.origin, BookOrigin::Calibre { book: 5 });
            assert_eq!(book.identifiers["comicvine"], "4050-18216");
        }
        assert_eq!(text.identifiers["goodreads"], "234225");
        assert_eq!(text.identifiers["isbn"], "9780441013593");
        assert!(!comic.identifiers.contains_key("goodreads"));
        assert!(!comic.identifiers.contains_key("isbn"));
        assert_eq!(text.row.status, Some(ReadingStatus::Read));
        assert_eq!(text.word_count, Some(41_000));
        assert_eq!((comic.row.status, comic.row.percent_read), (None, None));
        assert_eq!((comic.row.rating, comic.word_count), (None, None));
        assert_eq!(comic.page_count, Some(12));
        assert!(comic.reads.is_empty());

        let health = env.core.library_health(&library).unwrap();
        assert_eq!(health.duplicate_count, 0);
        assert_eq!(health.count(Check::SeriesSameNumber), 0);
    }
}

#[test]
fn each_of_the_two_books_keeps_its_own_place_and_highlights() {
    let env = Env::new();
    write_calibre(&env, &[FileFormat::Epub, FileFormat::Cbz]);
    let library = env.core.import_calibre(None).unwrap().library.id;
    let books = all(&env, &library);
    let (text, comic) = (books[0].row.id, books[1].row.id);

    env.core.open_reader(&library, text).unwrap();
    env.core
        .create_highlight(
            &library,
            text,
            &NewHighlight {
                chapter: 0,
                start: 0,
                end: 12,
                color: Default::default(),
                note: None,
            },
        )
        .unwrap();
    env.core.close_reader(&library, text).unwrap();
    let before = env.core.book(&library, text).unwrap();

    let pages = env.core.open_comic(&library, comic).unwrap();
    env.core
        .set_reading_position(&library, comic, &pages.position_of(PAGE))
        .unwrap();
    env.core.close_reader(&library, comic).unwrap();

    let after = env.core.book(&library, text).unwrap();
    assert_eq!(after.annotations.len(), 1);
    assert_eq!(after.row.percent_read, before.row.percent_read);
    let pages = env.core.open_comic(&library, comic).unwrap();
    assert_eq!(pages.page_of(pages.position.as_ref()), PAGE);
    assert!(
        env.core
            .book(&library, comic)
            .unwrap()
            .annotations
            .is_empty()
    );
}

#[test]
fn a_second_import_does_not_double_the_two_books() {
    let env = Env::new();
    write_calibre(&env, &[FileFormat::Epub, FileFormat::Cbz]);
    let library = env.core.import_calibre(None).unwrap().library.id;
    let scan = env.core.scan_calibre(None).unwrap();
    let have = env.core.calibre_matches(&library, &scan.list).unwrap();
    assert_eq!(have, [true]);
    let skip: Vec<BookId> = scan.list.iter().map(|book| book.id).collect();
    env.core
        .start_import(None, &ImportInto::Library(library.clone()), &skip)
        .unwrap();
    wait_for_the_import(&env);
    assert_eq!(all(&env, &library).len(), 2);

    env.core.remove_book(&library, BookId(5)).unwrap();
    let have = env.core.calibre_matches(&library, &scan.list).unwrap();
    assert_eq!(have, [true], "the comic is still a book of that import");
}

#[test]
fn a_merge_of_a_comic_and_a_text_is_refused_and_changes_nothing() {
    let env = Env::new();
    let library = env.core.create_library("Home").unwrap().id;
    let epub = env.file("p.epub", &books::epub(&BookSpec::new(TITLE, AUTHOR)));
    let cbz = env.file("p.cbz", &books::cbz(TITLE, AUTHOR, 12));
    let text = env.core.add_books(&library, &[epub]).unwrap().added[0];
    let comic = env.core.add_books(&library, &[cbz]).unwrap().added[0];
    let before = all(&env, &library);
    for (keep, other) in [(text, comic), (comic, text)] {
        let plan = env.core.merge_plan(&library, keep, &[other]);
        let merge = BookMerge {
            keep,
            others: vec![other],
            files: Vec::new(),
            progress: None,
        };
        let merged = env.core.merge_duplicates(&library, &merge);
        for refused in [plan.map(|_| ()), merged] {
            let error = refused.expect_err("two kinds");
            assert!(error.message.contains("comic"), "{error}");
            assert_eq!(error.mark, Some(ErrorMark::SaysWhatFailed), "{error}");
        }
    }
    assert_eq!(all(&env, &library), before);
}
