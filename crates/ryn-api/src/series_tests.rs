use crate::{BookId, GuestSees, SeriesRef, Timestamp};

use super::*;

fn book(id: u64, number: f64) -> BookRow {
    BookRow {
        id: BookId(id),
        title: format!("Book {id}"),
        authors: vec!["Anthony Trollope".into()],
        series: Some(SeriesRef {
            name: "Barsetshire".into(),
            index: number,
        }),
        status: None,
        shelves: Vec::new(),
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(id as i64),
        languages: Vec::new(),
        formats: Vec::new(),
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

fn with_status(mut row: BookRow, status: ReadingStatus) -> BookRow {
    row.status = Some(status);
    row
}

fn alone(id: u64, title: &str) -> BookRow {
    let mut row = book(id, 1.0);
    row.series = None;
    row.title = title.into();
    row
}

pub(super) fn shown(numbers: &[f64]) -> Vec<String> {
    let rows = numbers
        .iter()
        .enumerate()
        .map(|(i, n)| book(i as u64 + 1, *n))
        .collect();
    page("Barsetshire", rows)
        .places
        .into_iter()
        .map(|place| match place {
            SeriesPlace::Book { number, .. } => number.to_string(),
            SeriesPlace::Missing { from, to } if from == to => format!("-{from}"),
            SeriesPlace::Missing { from, to } => format!("-{from}..{to}"),
        })
        .collect()
}

#[test]
fn a_number_that_the_library_does_not_have_is_an_empty_place() {
    assert_eq!(
        shown(&[1.0, 2.0, 3.0, 5.0, 6.0]),
        ["1", "2", "3", "-4", "5", "6"]
    );
    assert_eq!(shown(&[2.0, 3.0]), ["-1", "2", "3"]);
}

#[test]
fn a_number_such_as_one_and_a_half_is_a_book_and_leaves_no_gap() {
    assert_eq!(shown(&[1.0, 1.5, 2.0]), ["1", "1.5", "2"]);
    assert_eq!(shown(&[1.0, 2.5, 3.0]), ["1", "-2", "2.5", "3"]);
    assert_eq!(series_size(&[1.0, 1.5, 2.0]), Some(3));
    assert_eq!(series_size(&[1.0, 2.5, 3.0]), Some(4));
}

#[test]
fn a_number_under_one_comes_first_and_makes_no_place() {
    assert_eq!(shown(&[0.0, 1.0, 2.0]), ["0", "1", "2"]);
    assert_eq!(shown(&[0.5, 2.0]), ["0.5", "-1", "2"]);
    assert_eq!(series_size(&[0.0, 1.0, 2.0]), Some(3));
}

#[test]
fn a_long_run_of_missing_numbers_is_one_place() {
    assert_eq!(shown(&[1.0, 5.0]), ["1", "-2", "-3", "-4", "5"]);
    assert_eq!(shown(&[1.0, 30.0]), ["1", "-2..29", "30"]);
    assert_eq!(series_size(&[1.0, 30.0]), Some(30));
}

#[test]
fn a_very_high_first_number_shows_no_place_before_it_and_says_no_size() {
    assert_eq!(shown(&[732.0, 733.0]), ["732", "733"]);
    assert_eq!(shown(&[2019.0, 2021.0]), ["2019", "-2020", "2021"]);
    assert_eq!(shown(&[5.5, 7.0]), ["5.5", "-6", "7"]);
    assert_eq!(series_size(&[732.0, 733.0]), None);
    assert_eq!(shown(&[4.0]), ["-1", "-2", "-3", "4"]);
    assert_eq!(series_size(&[4.0]), Some(4));
}

#[test]
fn a_huge_number_says_no_size_and_makes_no_empty_place() {
    assert_eq!(series_size(&[1.0, 1e300]), None);
    assert_eq!(
        shown(&[1.0, 1e300]),
        ["1".to_string(), 1e300_f64.to_string()]
    );
}

#[test]
fn a_page_never_fills_with_empty_places() {
    let numbers: Vec<f64> = (0..200).map(|i| (i * 4 + 1) as f64).collect();
    let rows: Vec<BookRow> = numbers
        .iter()
        .enumerate()
        .map(|(i, n)| book(i as u64 + 1, *n))
        .collect();
    let empty = page("Barsetshire", rows)
        .places
        .iter()
        .filter(|p| matches!(p, SeriesPlace::Missing { .. }))
        .count();
    assert!(empty <= 12 + 199, "{empty}");
    assert_eq!(shown(&[1.0, 10_000.0]).len(), 3);
}

#[test]
fn two_books_of_one_number_keep_both_and_count_both() {
    assert_eq!(shown(&[1.0, 1.0, 2.0]), ["1", "1", "2"]);
    assert_eq!(series_size(&[1.0, 1.0, 2.0]), Some(3));
}

#[test]
fn the_size_counts_the_books_here_and_the_missing_numbers() {
    assert_eq!(series_size(&[1.0, 2.0, 3.0, 5.0, 6.0]), Some(6));
    assert_eq!(series_size(&[]), None);
}

#[test]
fn the_button_continues_the_book_in_progress() {
    let rows = vec![
        with_status(book(1, 1.0), ReadingStatus::Read),
        with_status(book(2, 2.0), ReadingStatus::Read),
        with_status(book(3, 3.0), ReadingStatus::CurrentlyReading),
        book(4, 4.0),
    ];
    let next = page("Barsetshire", rows).next.unwrap();
    assert_eq!(next.step, SeriesStep::Continue);
    assert_eq!(next.book, BookId(3));
}

#[test]
fn of_two_books_in_progress_the_button_takes_the_one_read_last() {
    let mut first = with_status(book(1, 1.0), ReadingStatus::CurrentlyReading);
    first.last_read = Some(Timestamp(10));
    let mut second = with_status(book(2, 2.0), ReadingStatus::CurrentlyReading);
    second.last_read = Some(Timestamp(20));
    let next = page("Barsetshire", vec![first, second]).next.unwrap();
    assert_eq!(next.book, BookId(2));
}

#[test]
fn a_series_that_the_reader_did_not_start_starts_with_its_first_book() {
    let next = page("Barsetshire", vec![book(2, 2.0), book(1, 1.0)])
        .next
        .unwrap();
    assert_eq!(next.step, SeriesStep::Start);
    assert_eq!(next.book, BookId(1));
}

#[test]
fn after_a_finished_book_the_button_starts_the_next_book() {
    let rows = vec![
        with_status(book(1, 1.0), ReadingStatus::Read),
        with_status(book(2, 2.0), ReadingStatus::Read),
        book(5, 5.0),
    ];
    let next = page("Barsetshire", rows).next.unwrap();
    assert_eq!(next.step, SeriesStep::Start);
    assert_eq!(next.book, BookId(5));
    let rows = vec![book(1, 1.0), with_status(book(2, 2.0), ReadingStatus::Read)];
    assert_eq!(page("Barsetshire", rows).next.unwrap().book, BookId(1));
}

#[test]
fn a_series_with_every_book_finished_reads_again_from_its_first_book() {
    let rows = vec![
        with_status(book(1, 1.0), ReadingStatus::Read),
        with_status(book(2, 2.0), ReadingStatus::Read),
    ];
    let next = page("Barsetshire", rows).next.unwrap();
    assert_eq!(next.step, SeriesStep::ReadAgain);
    assert_eq!(next.book, BookId(1));
    let rows = vec![
        with_status(book(1, 1.0), ReadingStatus::Read),
        with_status(book(2, 2.0), ReadingStatus::DidNotFinish),
    ];
    assert_eq!(
        page("Barsetshire", rows).next.unwrap().step,
        SeriesStep::ReadAgain
    );
}

fn at(mut row: BookRow, percent: f32, last_read: i64) -> BookRow {
    row.percent_read = Some(percent);
    row.last_read = Some(Timestamp(last_read));
    row
}

fn next_of(rows: Vec<BookRow>) -> (SeriesStep, BookId) {
    let next = page("Barsetshire", rows).next.unwrap();
    (next.step, next.book)
}

#[test]
fn a_book_read_to_its_end_is_finished_also_without_the_status_read() {
    let to_end = |id| {
        let row = with_status(book(id, id as f64), ReadingStatus::CurrentlyReading);
        at(row, 100.0, 20)
    };
    assert_eq!(
        next_of(vec![to_end(1), book(2, 2.0)]),
        (SeriesStep::Start, BookId(2))
    );
    assert_eq!(
        next_of(vec![at(book(1, 1.0), 100.0, 20), book(2, 2.0)]),
        (SeriesStep::Start, BookId(2))
    );
    let half = with_status(book(2, 2.0), ReadingStatus::CurrentlyReading);
    assert_eq!(
        next_of(vec![to_end(1), at(half, 40.0, 10)]),
        (SeriesStep::Continue, BookId(2))
    );
    assert_eq!(
        next_of(vec![to_end(1), to_end(2)]),
        (SeriesStep::ReadAgain, BookId(1))
    );
}

#[test]
fn a_book_read_to_its_end_counts_as_read_on_the_page_and_on_the_stack() {
    let row = with_status(book(1, 1.0), ReadingStatus::CurrentlyReading);
    let rows = vec![at(row, 100.0, 20), book(2, 2.0)];
    let page = page("Barsetshire", rows.clone());
    assert_eq!(page.read, Some(1));
    let marks: Vec<bool> = page
        .places
        .iter()
        .map(|place| matches!(place, SeriesPlace::Book { finished: true, .. }))
        .collect();
    assert_eq!(marks, [true, false]);
    let query = BookQuery {
        group_series: true,
        ..BookQuery::default()
    };
    let list = grouped(rows, &query);
    assert_eq!(list[0].series_group.as_ref().unwrap().read, Some(1));
}

#[test]
fn a_finished_book_with_a_later_plan_is_not_finished_again() {
    for status in [
        ReadingStatus::ToRead,
        ReadingStatus::NextUp,
        ReadingStatus::DidNotFinish,
    ] {
        let row = with_status(book(1, 1.0), status);
        let page = page("Barsetshire", vec![at(row, 100.0, 20)]);
        assert_eq!(page.read, Some(0), "{status:?}");
    }
}

#[test]
fn a_half_read_book_continues_also_without_the_status_reading() {
    let read = || with_status(book(1, 1.0), ReadingStatus::Read);
    for status in [
        None,
        Some(ReadingStatus::ToRead),
        Some(ReadingStatus::NextUp),
    ] {
        let mut half = at(book(3, 3.0), 40.0, 20);
        half.status = status;
        assert_eq!(
            next_of(vec![read(), book(2, 2.0), half]),
            (SeriesStep::Continue, BookId(3)),
            "{status:?}"
        );
    }
    let stopped = with_status(book(3, 3.0), ReadingStatus::DidNotFinish);
    assert_eq!(
        next_of(vec![read(), book(2, 2.0), at(stopped, 40.0, 20)]),
        (SeriesStep::Start, BookId(2))
    );
}

#[test]
fn the_page_names_one_or_two_authors_and_no_more() {
    let by = |id, author: &str| {
        let mut row = book(id, id as f64);
        row.authors = vec![author.into()];
        row
    };
    let rows = vec![by(1, "A"), by(2, "B"), by(3, "A")];
    assert_eq!(page("S", rows).authors, ["A", "B"]);
    let rows = vec![by(1, "A"), by(2, "B"), by(3, "C")];
    assert!(page("S", rows).authors.is_empty());
}

#[test]
fn a_guest_gets_the_page_without_reading_values() {
    let mut rows = vec![
        with_status(book(1, 1.0), ReadingStatus::Read),
        with_status(book(2, 2.0), ReadingStatus::CurrentlyReading),
    ];
    rows[0].reviewed = true;
    let guest = GuestSees::default().series_page(page("Barsetshire", rows));
    assert_eq!(guest.read, None);
    let next = guest.next.as_ref().unwrap();
    assert_eq!((next.step, next.book), (SeriesStep::Start, BookId(1)));
    for place in &guest.places {
        let SeriesPlace::Book { row, finished, .. } = place else {
            panic!("{place:?}");
        };
        assert!(!finished);
        assert_eq!(row.status, None);
        assert_eq!(row.percent_read, None);
        assert!(!row.reviewed);
    }
}

fn grouped(rows: Vec<BookRow>, query: &BookQuery) -> Vec<BookRow> {
    group_kept_rows(rows, query)
}

fn titles(rows: &[BookRow]) -> Vec<String> {
    rows.iter()
        .map(|r| {
            r.series_group
                .as_ref()
                .map_or(r.title.clone(), |g| format!("[{}]", g.name))
        })
        .collect()
}

#[test]
fn a_series_takes_the_place_of_its_first_book_in_the_order_of_the_query() {
    let rows = vec![
        alone(10, "Top"),
        book(3, 3.0),
        alone(11, "Middle"),
        book(1, 1.0),
        alone(12, "End"),
        book(2, 2.0),
    ];
    let query = BookQuery {
        sort: SortKey::LastRead,
        descending: true,
        group_series: true,
        ..BookQuery::default()
    };
    let list = grouped(rows, &query);
    assert_eq!(titles(&list), ["Top", "[Barsetshire]", "Middle", "End"]);
    let row = &list[1];
    assert_eq!(row.id, BookId(3));
    let group = row.series_group.as_ref().unwrap();
    assert_eq!(row.book_ids(), [BookId(1), BookId(2), BookId(3)]);
    assert_eq!(group.stack()[0].id, BookId(1));
    assert_eq!(group.size, Some(3));
}

#[test]
fn with_the_sort_by_title_a_series_takes_the_place_of_its_name() {
    let rows = vec![
        alone(10, "Adam Bede"),
        book(1, 1.0),
        book(2, 2.0),
        alone(11, "Zuleika Dobson"),
    ];
    let query = BookQuery {
        sort: SortKey::Title,
        descending: false,
        group_series: true,
        ..BookQuery::default()
    };
    let mut rows = rows;
    rows[1].title = "The Warden".into();
    rows[2].title = "Barchester Towers".into();
    let mut series = book(3, 3.0);
    series.title = "A Book".into();
    rows.insert(0, series);
    let list = grouped(rows.clone(), &query);
    assert_eq!(
        titles(&list),
        ["Adam Bede", "[Barsetshire]", "Zuleika Dobson"]
    );
    assert_eq!(list[1].id, BookId(1), "the row shows book 1");
    let down = grouped(
        rows,
        &BookQuery {
            descending: true,
            ..query
        },
    );
    assert_eq!(
        titles(&down),
        ["Zuleika Dobson", "[Barsetshire]", "Adam Bede"]
    );
}

#[test]
fn a_series_of_one_matching_book_stays_a_normal_row() {
    let query = BookQuery {
        group_series: true,
        ..BookQuery::default()
    };
    let list = grouped(vec![book(1, 1.0), alone(2, "Emma")], &query);
    assert_eq!(titles(&list), ["Book 1", "Emma"]);
}

#[test]
fn the_stack_holds_the_first_three_books_and_two_books_show_two() {
    let query = BookQuery {
        group_series: true,
        ..BookQuery::default()
    };
    let rows = (1..=5).rev().map(|i| book(i, i as f64)).collect();
    let list = grouped(rows, &query);
    let stack: Vec<BookId> = list[0]
        .series_group
        .as_ref()
        .unwrap()
        .stack()
        .iter()
        .map(|r| r.id)
        .collect();
    assert_eq!(stack, [BookId(1), BookId(2), BookId(3)]);
    let list = grouped(vec![book(1, 1.0), book(2, 2.0)], &query);
    assert_eq!(list[0].series_group.as_ref().unwrap().stack().len(), 2);
}

#[test]
fn a_group_counts_only_the_books_that_match_and_its_size_the_whole_series() {
    let query = BookQuery {
        group_series: true,
        ..BookQuery::default()
    };
    let matching = vec![
        with_status(book(1, 1.0), ReadingStatus::Read),
        with_status(book(2, 2.0), ReadingStatus::Read),
    ];
    let numbers = HashMap::from([("Barsetshire".to_owned(), vec![1.0, 2.0, 3.0, 5.0, 6.0])]);
    let list = group_rows(matching, &query, &numbers);
    let group = list[0].series_group.as_ref().unwrap();
    assert_eq!(group.rows.len(), 2);
    assert_eq!(group.read, Some(2));
    assert_eq!(group.size, Some(6));
    assert_eq!(list[0].book_count(), 2);
}

#[test]
fn a_filter_of_one_series_does_not_group() {
    let mut query = BookQuery {
        group_series: true,
        ..BookQuery::default()
    };
    assert!(groups(&query));
    query.filter.series = Some("Barsetshire".into());
    assert!(!groups(&query));
}
