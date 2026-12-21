//! Group series and the page of a series through the Backend API (`docs/library/view.md`).

#[path = "../support/mod.rs"]
mod support;

use std::path::PathBuf;

use ryn_api::calls::*;
use ryn_api::{
    BookId, BookQuery, BookRow, Filter, Genre, LibraryId, ReadingStatus, SeriesPlace, SeriesRef,
    SeriesStep, SortKey, StatusFilter, Timestamp,
};
use ryn_store::Event;
use support::{Env, START};

const BARSETSHIRE: &str = "Chronicles of Barsetshire";

fn book(events: &mut Vec<Event>, id: u64, title: &str, author: &str, series: Option<f64>) {
    let book = BookId(id);
    events.push(Event::BookAdded {
        book,
        title: title.into(),
        authors: vec![author.into()],
        added_at: Timestamp(id as i64),
    });
    if let Some(index) = series {
        events.push(Event::SeriesSet {
            book,
            series: Some(SeriesRef {
                name: BARSETSHIRE.into(),
                index,
            }),
        });
    }
}

/// The five books of Barsetshire (book 4 is missing), with 1 and 2 read and 3 in progress,
/// and two other books.
fn library() -> (Env, LibraryId) {
    let mut events = Vec::new();
    for (id, title, number) in [
        (1, "The Warden", 1.0),
        (2, "Barchester Towers", 2.0),
        (3, "Doctor Thorne", 3.0),
        (5, "The Small House at Allington", 5.0),
        (6, "The Last Chronicle of Barset", 6.0),
    ] {
        book(&mut events, id, title, "Anthony Trollope", Some(number));
    }
    book(&mut events, 7, "Middlemarch", "George Eliot", None);
    book(&mut events, 8, "Persuasion", "Jane Austen", None);
    for id in [1, 2] {
        events.push(Event::StatusSet {
            book: BookId(id),
            status: Some(ReadingStatus::Read),
        });
    }
    events.push(Event::StatusSet {
        book: BookId(3),
        status: Some(ReadingStatus::CurrentlyReading),
    });
    events.push(Event::ProgressRecorded {
        book: BookId(3),
        percent: 34.0,
        at: Timestamp(START),
        source: None,
    });
    events.push(Event::GenresSet {
        book: BookId(1),
        genres: vec!["Classics".into()],
    });
    events.push(Event::TagsSet {
        book: BookId(2),
        tags: vec!["Reread".into()],
    });
    events.push(Event::TagsSet {
        book: BookId(3),
        tags: vec!["Reread".into()],
    });
    let mut env = Env::new();
    let lib = env.core.create_library("Home library").unwrap();
    support::write_records(&lib.data_folder, Timestamp(START), &events);
    env.restart();
    (env, lib.id)
}

fn grouped(sort: SortKey, descending: bool, filter: Filter) -> BookQuery {
    BookQuery {
        filter,
        sort,
        descending,
        group_series: true,
    }
}

fn names(rows: &[BookRow]) -> Vec<String> {
    rows.iter()
        .map(|r| {
            r.series_group
                .as_ref()
                .map_or(r.title.clone(), |g| format!("[{}]", g.name))
        })
        .collect()
}

#[test]
fn with_group_series_each_series_is_one_row_and_every_sort_still_applies() {
    let (env, lib) = library();
    let list = |sort, descending| {
        names(
            &env.core
                .list_books(&lib, &grouped(sort, descending, Filter::default()))
                .unwrap(),
        )
    };
    let series = format!("[{BARSETSHIRE}]");
    assert_eq!(list(SortKey::LastRead, true)[0], series);
    assert_eq!(
        list(SortKey::Title, false),
        [series.as_str(), "Middlemarch", "Persuasion"]
    );
    assert_eq!(
        list(SortKey::Author, false),
        ["Persuasion", "Middlemarch", series.as_str()]
    );
    assert_eq!(
        list(SortKey::DateAdded, true),
        ["Persuasion", "Middlemarch", series.as_str()]
    );
}

#[test]
fn the_row_of_a_series_says_what_it_counts() {
    let (env, lib) = library();
    let rows = env
        .core
        .list_books(&lib, &grouped(SortKey::Title, false, Filter::default()))
        .unwrap();
    let group = rows[0].series_group.as_ref().unwrap();
    assert_eq!(group.rows.len(), 5);
    assert_eq!(group.size, Some(6));
    assert_eq!(group.read, Some(2));
    assert_eq!(group.stack().len(), 3);
    assert_eq!(group.stack()[0].title, "The Warden");
}

#[test]
fn filters_the_status_and_the_search_apply_first() {
    let (env, lib) = library();
    let rows = |filter: Filter| {
        env.core
            .list_books(&lib, &grouped(SortKey::Title, false, filter))
            .unwrap()
    };
    let read = rows(Filter {
        status: Some(StatusFilter::Is(ReadingStatus::Read)),
        ..Filter::default()
    });
    assert_eq!(read.len(), 1);
    let group = read[0].series_group.as_ref().unwrap();
    assert_eq!(read[0].book_ids(), [BookId(1), BookId(2)]);
    assert_eq!((group.size, group.read), (Some(6), Some(2)));
    let tagged = rows(Filter {
        tags: vec!["Reread".into()],
        ..Filter::default()
    });
    let group = tagged[0].series_group.as_ref().unwrap();
    assert_eq!(tagged[0].book_ids(), [BookId(2), BookId(3)]);
    assert_eq!(group.read, Some(1));
    let one = rows(Filter {
        text: Some("warden".into()),
        ..Filter::default()
    });
    assert_eq!(names(&one), ["The Warden"]);
    let all = rows(Filter {
        text: Some("barsetshire".into()),
        ..Filter::default()
    });
    assert_eq!(names(&all), [format!("[{BARSETSHIRE}]")]);
    let genre = rows(Filter {
        genre: Some(Genre::LiteraryFiction.id().to_owned()),
        ..Filter::default()
    });
    assert_eq!(names(&genre), ["The Warden"]);
}

#[test]
fn the_counts_of_the_status_tabs_count_books_with_the_switch_on() {
    let (env, lib) = library();
    env.core
        .list_books(&lib, &grouped(SortKey::LastRead, true, Filter::default()))
        .unwrap();
    let facets = env.core.facets(&lib).unwrap();
    assert_eq!(facets.total, 7);
    let read = facets
        .statuses
        .iter()
        .find(|(s, _)| *s == ReadingStatus::Read);
    assert_eq!(read.map(|(_, n)| *n), Some(2));
}

#[test]
fn a_filter_of_one_series_lists_its_books() {
    let (env, lib) = library();
    let rows = env
        .core
        .list_books(
            &lib,
            &grouped(
                SortKey::Title,
                false,
                Filter {
                    series: Some(BARSETSHIRE.into()),
                    ..Filter::default()
                },
            ),
        )
        .unwrap();
    assert_eq!(rows.len(), 5);
    assert!(rows.iter().all(|r| r.series_group.is_none()));
}

#[test]
fn the_stack_has_the_thumbnails_of_its_books() {
    let (env, lib) = library();
    let jpeg = ryn_fixtures::books::cover_jpeg_sized([10, 20, 30], [40, 50, 60], 800, 1200);
    let file = env.file("cover.jpg", &jpeg);
    let image = env
        .core
        .cover_image(&lib, BookId(1), &ryn_api::CoverSource::File(file))
        .unwrap();
    env.core
        .edit_details(
            &lib,
            BookId(1),
            &ryn_api::BookEdit {
                cover: Some(Some(image)),
                ..ryn_api::BookEdit::default()
            },
        )
        .unwrap();
    let rows = env
        .core
        .list_books(&lib, &grouped(SortKey::Title, false, Filter::default()))
        .unwrap();
    let front = &rows[0].series_group.as_ref().unwrap().stack()[0];
    let thumb: &PathBuf = front.thumb_path.as_ref().expect("a thumbnail");
    assert!(thumb.exists(), "{thumb:?}");
}

#[test]
fn the_page_of_a_series_shows_every_book_with_its_place() {
    let (env, lib) = library();
    let page = env.core.series_page(&lib, BARSETSHIRE).unwrap();
    assert_eq!(page.authors, ["Anthony Trollope"]);
    assert_eq!(page.books, 5);
    assert_eq!(page.size, Some(6));
    assert_eq!(page.read, Some(2));
    let next = page.next.as_ref().unwrap();
    assert_eq!(next.step, SeriesStep::Continue);
    assert_eq!(next.title, "Doctor Thorne");
    assert_eq!(page.places.len(), 6);
    assert_eq!(page.places[3], SeriesPlace::Missing { from: 4, to: 4 });
    let SeriesPlace::Book {
        number,
        row,
        finished,
    } = &page.places[0]
    else {
        panic!("{:?}", page.places[0]);
    };
    assert_eq!(
        (*number, row.title.as_str(), *finished),
        (1.0, "The Warden", true)
    );
    let SeriesPlace::Book { row, finished, .. } = &page.places[2] else {
        panic!("{:?}", page.places[2]);
    };
    assert!(!finished);
    assert_eq!(row.percent_read, Some(34.0));
}

#[test]
fn a_series_that_the_library_does_not_have_has_an_empty_page() {
    let (env, lib) = library();
    let page = env.core.series_page(&lib, "No such series").unwrap();
    assert_eq!(page.books, 0);
    assert!(page.places.is_empty());
    assert_eq!(page.next, None);
}
