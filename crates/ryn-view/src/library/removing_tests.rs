use ryn_api::{
    Day, FinishedBook, Format, ReadingStatus, SeriesGroup, SeriesNext, SeriesStep, StatsQuery,
    StatsRange, StatsScope, Timestamp,
};

use super::*;
use crate::library::actions::RefreshReply;
use crate::state::Screen;

fn home() -> LibraryId {
    LibraryId("home".into())
}

fn work() -> LibraryId {
    LibraryId("work".into())
}

fn row(id: u64) -> BookRow {
    BookRow {
        id: BookId(id),
        title: format!("Book {id}"),
        authors: vec![],
        series: None,
        status: None,
        shelves: vec![],
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(0),
        languages: vec![],
        formats: vec![Format::Epub],
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

fn series_row(books: &[u64]) -> BookRow {
    let mut head = row(books[0]);
    head.series_group = Some(Box::new(SeriesGroup {
        name: "Barsetshire".into(),
        rows: books.iter().map(|b| row(*b)).collect(),
        size: None,
        read: Some(0),
    }));
    head
}

fn facets(total: u32) -> Facets {
    Facets {
        total,
        ..Facets::default()
    }
}

fn state() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(home());
    state.set_rows(vec![row(1), row(2), row(3)], facets(3));
    state
}

fn ids(state: &ViewState) -> Vec<u64> {
    state.library.rows.iter().map(|r| r.id.0).collect()
}

fn book_place(id: u64, finished: bool) -> SeriesPlace {
    SeriesPlace::Book {
        number: id as f64,
        row: row(id),
        finished,
    }
}

fn series_page() -> SeriesPage {
    SeriesPage {
        name: "Barsetshire".into(),
        authors: vec![],
        books: 2,
        size: Some(3),
        read: Some(1),
        next: Some(SeriesNext {
            step: SeriesStep::Start,
            book: BookId(1),
            title: "Book 1".into(),
        }),
        places: vec![
            book_place(1, true),
            book_place(2, false),
            SeriesPlace::Missing { from: 3, to: 3 },
        ],
    }
}

fn page_books(state: &ViewState) -> Vec<u64> {
    state
        .series
        .page
        .iter()
        .flat_map(|page| &page.places)
        .filter_map(|place| match place {
            SeriesPlace::Book { row, .. } => Some(row.id.0),
            SeriesPlace::Missing { .. } => None,
        })
        .collect()
}

#[test]
fn a_pending_removal_hides_its_books_and_their_selection_at_once() {
    let mut state = state();
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(2));
    let version = state.library.rows_version;
    state.pend_removal(home(), vec![BookId(1)]);
    assert_eq!(ids(&state), [2, 3]);
    assert!(state.library.rows_version > version, "a new version");
    assert!(!state.selection.contains(BookId(1)));
    assert!(state.selection.contains(BookId(2)));
    assert_eq!(state.library.library_total(), 2);
    assert_eq!(state.library.removing.pending().len(), 1);
}

#[test]
fn a_pending_removal_takes_its_books_out_of_the_row_of_a_series() {
    let mut state = ViewState::default();
    state.library.current = Some(home());
    state.set_rows(vec![series_row(&[10, 11, 12]), row(4)], facets(4));
    state.pend_removal(home(), vec![BookId(10)]);
    let head = &state.library.rows[0];
    assert_eq!(head.id, BookId(11));
    assert_eq!(head.book_ids(), [BookId(11), BookId(12)]);
    state.pend_removal(home(), vec![BookId(11)]);
    assert_eq!(ids(&state), [12, 4]);
    assert!(state.library.rows[0].series_group.is_none());
    state.pend_removal(home(), vec![BookId(12)]);
    assert_eq!(ids(&state), [4]);
}

#[test]
fn the_read_count_of_a_series_row_leaves_out_a_removed_book() {
    let mut state = ViewState::default();
    state.library.current = Some(home());
    let mut series = series_row(&[10, 11, 12]);
    if let Some(group) = series.series_group.as_mut() {
        for book in &mut group.rows {
            book.status = Some(ReadingStatus::Read);
        }
        group.rows[0].status = Some(ReadingStatus::CurrentlyReading);
        group.rows[0].percent_read = Some(100.0);
        group.read = Some(3);
    }
    state.set_rows(vec![series], facets(3));
    state.pend_removal(home(), vec![BookId(11)]);
    let head = &state.library.rows[0];
    let group = head.series_group.as_ref().expect("a series");
    assert_eq!(group.read, Some(2));
}

#[test]
fn a_pending_removal_leaves_the_page_of_a_series() {
    let mut state = state();
    state.series.page = Some(series_page());
    state.pend_removal(home(), vec![BookId(1)]);
    assert_eq!(page_books(&state), [2]);
    let page = state.series.page.as_ref().expect("the page");
    assert_eq!(page.books, 1);
    assert_eq!(page.read, Some(0));
    assert_eq!(page.next, None);
}

#[test]
fn the_removal_of_the_last_book_of_a_series_page_goes_back_to_the_library() {
    let mut state = state();
    state.screen = Screen::Series;
    state.series.page = Some(series_page());
    state.pend_removal(home(), vec![BookId(1)]);
    assert_eq!(state.screen_after_removal(), Screen::Series);
    state.pend_removal(home(), vec![BookId(2)]);
    assert_eq!(state.screen_after_removal(), Screen::Library);
}

#[test]
fn a_page_of_a_series_that_loads_during_the_removal_leaves_the_book_out() {
    let mut state = state();
    state.pend_removal(home(), vec![BookId(1)]);
    state.series.name = Some("Barsetshire".into());
    let asked = state
        .series
        .load_request(state.library.current.clone())
        .expect("a request");
    state.apply_series_page(&asked, series_page());
    assert_eq!(page_books(&state), [2]);
}

#[test]
fn a_list_reply_during_the_removal_leaves_the_book_out() {
    let mut state = state();
    state.pend_removal(home(), vec![BookId(1)]);
    state.set_rows(vec![row(1), row(2), row(3)], facets(3));
    assert_eq!(ids(&state), [2, 3]);
    assert_eq!(state.library.library_total(), 2);
    state.set_rows(vec![series_row(&[1, 2, 3])], facets(3));
    assert_eq!(state.library.rows[0].book_ids(), [BookId(2), BookId(3)]);
}

#[test]
fn a_refresh_during_the_removal_counts_the_status_tabs_without_the_book() {
    let mut state = state();
    state.pend_removal(home(), vec![BookId(1)]);
    let request = state.refresh_request().expect("a library");
    let mut read = row(1);
    read.status = Some(ReadingStatus::Read);
    let mut counted = facets(3);
    counted.statuses = vec![(ReadingStatus::Read, 2)];
    state.apply_refresh(
        RefreshReply {
            tab_books: None,
            rows: vec![read, row(2), row(3)],
            facets: counted.clone(),
            query_facets: counted,
            notebook_counts: None,
            offline: vec![],
        },
        request.generation,
    );
    assert_eq!(ids(&state), [2, 3]);
    assert_eq!(state.status_tab_count(None), 2);
    let read = Some(ryn_api::StatusFilter::Is(ReadingStatus::Read));
    assert_eq!(state.status_tab_count(read), 1);
}

#[test]
fn undo_of_one_removal_keeps_the_other_removals() {
    let mut state = state();
    let first = state.pend_removal(home(), vec![BookId(1)]);
    let second = state.pend_removal(home(), vec![BookId(2)]);
    assert_ne!(first, second);
    state.undo_removal(first);
    state.set_rows(vec![row(1), row(2), row(3)], facets(3));
    assert_eq!(ids(&state), [1, 3]);
    assert_eq!(state.library.library_total(), 2);

    state.undo_removal(second);
    assert!(state.library.removing.pending().is_empty());
    state.set_rows(vec![row(1), row(2), row(3)], facets(3));
    assert_eq!(ids(&state), [1, 2, 3]);
    assert_eq!(state.library.library_total(), 3);
}

#[test]
fn a_pending_removal_of_another_library_hides_nothing() {
    let mut state = state();
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(2));
    state.pend_removal(work(), vec![BookId(1)]);
    assert_eq!(ids(&state), [1, 2, 3]);
    assert!(state.selection.contains(BookId(1)));
    assert_eq!(state.library.library_total(), 3);
    state.set_rows(vec![row(1), row(2), row(3)], facets(3));
    assert_eq!(ids(&state), [1, 2, 3]);
    state.library.current = Some(work());
    state.set_rows(vec![row(1), row(2), row(3)], facets(3));
    assert_eq!(ids(&state), [2, 3]);
}

#[test]
fn end_of_a_removal_drops_its_entry() {
    let mut state = state();
    let key = state.pend_removal(home(), vec![BookId(1)]);
    state.end_removal(key);
    assert!(state.library.removing.pending().is_empty());
    state.set_rows(vec![row(1), row(2)], facets(2));
    assert_eq!(ids(&state), [1, 2]);
}

fn empty_year() -> ReadingStats {
    ReadingStats {
        range: StatsRange::Year,
        first: Day::new(2026, 1, 1),
        last: Day::new(2026, 12, 31),
        previous: None,
        next: None,
        today: Day::new(2026, 10, 22),
        elapsed_days: 295,
        seconds: 0,
        undated_seconds: 0,
        bars: Vec::new(),
        finished: Vec::new(),
        finished_count: 0,
        finished_libraries: Vec::new(),
        finished_before: None,
        pages: 0,
        paged_books: 0,
        words: 0,
        counted_books: 0,
        current_streak: 0,
        longest_streak: None,
        words_per_minute: None,
        by_hour: Vec::new(),
        by_weekday: Vec::new(),
        total_seconds: 0,
        average_seconds: None,
        busiest_hour: None,
        busiest_weekday: None,
        authors: Default::default(),
        genres: Default::default(),
        series: Default::default(),
        average_rating: None,
        rated_books: 0,
        review_years: Vec::new(),
    }
}

#[test]
fn the_stats_leave_a_removed_book_out_for_good() {
    let finished = |library: LibraryId, id: u64, pages: Option<u32>| FinishedBook {
        library,
        row: row(id),
        finished: Day::new(2026, 5, 4),
        rating: None,
        pages,
    };
    let stats = ReadingStats {
        finished: vec![
            finished(home(), 1, Some(300)),
            finished(work(), 1, Some(200)),
            finished(home(), 2, None),
        ],
        finished_count: 3,
        paged_books: 2,
        pages: 500,
        counted_books: 3,
        ..empty_year()
    };
    let year = StatsQuery {
        scope: StatsScope::Library(home()),
        range: StatsRange::Year,
        day: None,
        zone: None,
        years_of: None,
    };
    let left = |stats: &ReadingStats| {
        let books = stats.finished.iter().map(|b| (b.library.clone(), b.row.id));
        assert_eq!(
            books.collect::<Vec<_>>(),
            [(work(), BookId(1)), (home(), BookId(2))]
        );
        assert_eq!(stats.finished_count, 2);
        assert_eq!((stats.paged_books, stats.pages), (1, 200));
        assert_eq!(stats.counted_books, 2, "no more than the finished books");
    };
    let mut state = state();
    state.stats.kept = vec![(year, stats.clone())];
    state.stats.stats = Some(stats.clone());

    let key = state.pend_removal(home(), vec![BookId(1)]);
    left(&state.stats_without_removed().expect("the stats show"));
    assert_eq!(state.stats.stats, Some(stats), "Undo brings the book back");

    state.end_removal(key);
    left(&state.stats_without_removed().expect("the stats show"));
    left(&state.stats.kept[0].1);
}

#[test]
fn the_toast_of_a_removal_names_the_book_of_the_window() {
    let mut state = state();
    state.library.rows = vec![row(1)];
    state.series.page = Some(series_page());
    let mut open = crate::book::tests::middlemarch();
    open.row.id = BookId(9);
    state.book.detail = Some(open);
    for (book, shown_in, toast) in [
        (1, "the list", "Removed “Book 1”."),
        (2, "the page of a series", "Removed “Book 2”."),
        (9, "the page of the book", "Removed “Middlemarch”."),
    ] {
        assert_eq!(state.removed_book_text(BookId(book)), toast, "{shown_in}");
    }
}
