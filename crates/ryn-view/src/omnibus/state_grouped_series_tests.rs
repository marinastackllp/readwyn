use super::*;
use crate::book::tests::middlemarch;
use ryn_api::{SeriesGroup, SeriesRef};

fn book(id: u64, index: f64) -> BookRow {
    BookRow {
        id: BookId(id),
        title: format!("The Expanse {id}"),
        series: Some(SeriesRef {
            name: "The Expanse".into(),
            index,
        }),
        ..middlemarch().row
    }
}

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
fn a_series_tile_and_a_book_merge_all_selected_books() {
    let tile = series_tile();
    let other = BookRow {
        series: None,
        title: "Persepolis Rising".into(),
        ..book(4, 0.0)
    };
    let mut state = grouped_library(vec![tile.clone(), other]);
    state.toggle_series_selection(&tile);
    for (selected, books) in [("the tile", 3), ("the tile and a book", 4)] {
        assert_eq!(state.selection_bar_count(), Some(books), "{selected}");
        assert!(state.selection_merges(), "{selected}");
        let (target, rows) = state.open_merge_request().expect(selected);
        let ids: Vec<BookId> = (1..=books as u64).map(BookId).collect();
        assert_eq!(target.books, ids, "{selected}");
        assert_eq!(rows.len(), ids.len(), "{selected}");
        state.selection.toggle(BookId(4));
    }
}
