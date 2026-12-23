//! With "Group series" on, "Merge into one book…" acts on the selected books, not on the
//! rows of the list: a selected series tile stands for each book of its series.

use super::*;
use ryn_api::{Format, SeriesGroup, SeriesRef, Timestamp};

fn book(id: u64, index: f64) -> BookRow {
    BookRow {
        id: BookId(id),
        title: format!("The Expanse {id}"),
        authors: vec!["James S. A. Corey".into()],
        series: Some(SeriesRef {
            name: "The Expanse".into(),
            index,
        }),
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

/// The tile of the series "The Expanse" (books 1, 2, 3), as `group_rows` makes it: the row
/// of the first book, with the books of the series in its group.
fn series_tile() -> BookRow {
    let books = vec![book(1, 1.0), book(2, 2.0), book(3, 3.0)];
    let mut tile = books[0].clone();
    tile.series_group = Some(Box::new(SeriesGroup {
        name: "The Expanse".into(),
        rows: books,
        size: Some(3),
        read: Some(0),
    }));
    tile
}

fn grouped_library(rows: Vec<BookRow>) -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("home".into()));
    state.appearance.group_series = true;
    state.library.rows = rows;
    state
}

#[test]
fn a_selected_series_tile_can_merge_its_books() {
    let tile = series_tile();
    let mut state = grouped_library(vec![tile.clone()]);
    // Cmd-click on the series tile selects its three books.
    state.toggle_series_selection(&tile);
    assert_eq!(
        state.selection_bar_count(),
        Some(3),
        "the selection bar counts the three books of the series"
    );
    assert!(
        state.selection_merges(),
        "three selected EPUB books of a series tile cannot merge: \
         \"Merge into one book…\" is off and says \"Each book needs an EPUB\""
    );
    let (target, rows) = state
        .open_merge_request()
        .expect("\"Merge into one book…\" opens no sheet for the selected series");
    assert_eq!(target.books, vec![BookId(1), BookId(2), BookId(3)]);
    assert_eq!(rows.len(), 3);
}

#[test]
fn a_series_tile_and_a_book_merge_all_selected_books() {
    let tile = series_tile();
    let mut other = book(4, 0.0);
    other.series = None;
    other.title = "Persepolis Rising".into();
    let mut state = grouped_library(vec![tile.clone(), other]);
    state.toggle_series_selection(&tile);
    state.selection.toggle(BookId(4));
    assert_eq!(state.selection_bar_count(), Some(4));
    let (target, rows) = state
        .open_merge_request()
        .expect("four selected EPUB books can merge");
    assert_eq!(
        target.books,
        vec![BookId(1), BookId(2), BookId(3), BookId(4)],
        "the merge of four selected books takes only the first book of the series \
         and the other book"
    );
    assert_eq!(rows.len(), 4);
}
