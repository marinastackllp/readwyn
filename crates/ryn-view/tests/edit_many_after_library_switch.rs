//! "Edit details…" of many books and a switch of the library while the details load:
//! the sheet never saves into the library switched to.

use ryn_api::{BookId, BookRow, BooksDetails, Format, LibraryId, Shared, Timestamp};
use ryn_view::many::ManyText;
use ryn_view::state::ViewState;

fn row(id: u64, title: &str) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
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

/// The reply of `Backend::books_details` for the two books of "home".
fn shared() -> BooksDetails {
    BooksDetails {
        books: 2,
        authors: Shared::Same(vec!["Jane Austen".into()]),
        series: Shared::Same(None),
        publisher: Shared::Mixed,
        pubdate: Shared::Mixed,
        language: Shared::Same(Some("eng".into())),
        genres: Shared::Mixed,
        tags: Shared::Mixed,
        section: Shared::Mixed,
    }
}

#[test]
fn edit_of_many_books_never_saves_into_the_library_switched_to() {
    let home = LibraryId("home".into());
    let work = LibraryId("work".into());

    let mut state = ViewState::default();
    state.library.current = Some(home.clone());
    state.library.rows = vec![row(1, "Emma"), row(2, "Persuasion"), row(3, "Sanditon")];
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(2));

    // "Edit details…": the window asks the backend for the values that the books share,
    // and the toast says "Reading…".
    let (target, draft) = state
        .open_edit_many_request()
        .expect("an Admin with two selected books opens the sheet");
    assert_eq!(target.library, home);
    assert_eq!(target.books, vec![BookId(1), BookId(2)]);

    // While the reply is on its way, the user presses ⌘2: the window shows "work", whose
    // books 1 and 2 are other books.
    let _loads = state.choose_library(work);
    state.library.rows = vec![row(1, "Dune"), row(2, "Dune Messiah")];

    // The reply of the books of "home" comes: the sheet does not open over "work".
    assert!(
        state
            .apply_open_edit_many(draft.clone(), shared())
            .is_none(),
        "BUG: the reply of \"Edit details…\" of the books of \"home\" opens the sheet over \
         \"work\""
    );

    // A sheet of the books of "home" saves into "home", whatever library the window shows.
    let mut form = draft.apply_open_edit_many(shared());
    form.set_text(ManyText::Series, "Austen novels".into());
    let request = form
        .save()
        .expect("the fields parse")
        .expect("the series changed");
    assert_eq!(
        (request.library.clone(), request.books.clone()),
        (home, vec![BookId(1), BookId(2)]),
        "BUG: the sheet of the books 1 and 2 of library \"home\" saves its series on the \
         books 1 and 2 of library \"work\" (\"Dune\" and \"Dune Messiah\"): the sheet does \
         not know the library of its books"
    );
}
