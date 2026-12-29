use super::*;
use crate::book::tests::middlemarch;
use crate::state::Screen;
use ryn_api::{BookDetail, SplitEntry};

fn row(id: u64, title: &str) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        ..middlemarch().row
    }
}

fn omnibus_outline() -> SplitOutline {
    let entry = |label: &str, words_before: u64| SplitEntry {
        label: label.into(),
        depth: 0,
        words_before,
        splittable: true,
        front_page: false,
    };
    SplitOutline {
        entries: vec![
            entry("The Fellowship of the Ring", 0),
            entry("The Two Towers", 180_000),
            entry("The Return of the King", 330_000),
        ],
        words: 480_000,
        words_per_page: 250,
    }
}

#[test]
fn the_split_sheet_does_not_open_over_another_library() {
    let fiction = LibraryId("fiction".into());
    let classics = LibraryId("classics".into());
    let mut state = ViewState::default();
    state.library.current = Some(fiction.clone());
    state.screen = Screen::Book;
    state.book.selected = Some(BookId(5));
    state.book.detail = Some(BookDetail {
        row: row(5, "The Lord of the Rings"),
        ..middlemarch()
    });

    let asked = state
        .open_split_request()
        .expect("an Admin can split a readable EPUB");
    assert_eq!(asked.library, fiction);
    assert_eq!(asked.book, BookId(5));

    let _ = state.choose_library(classics.clone());
    assert_eq!(state.library.current, Some(classics));
    assert_eq!(state.screen, Screen::Library);

    let form = state.apply_open_split(omnibus_outline(), &asked);

    let request = form.as_ref().and_then(|f| f.request().ok());
    assert!(
        form.is_none(),
        "the reply of \"Split into books…\" for book 5 of \"Fiction\" came after the switch \
         to \"Classics\", and the split sheet opened over \"Classics\" anyway: \"Split\" sends \
         {request:?} for a book of \"Fiction\", which the window no longer shows"
    );
}
