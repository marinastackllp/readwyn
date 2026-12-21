//! The late reply of "Fetch a cover" of Library health after a switch of the library opens
//! no Edit details: the book with the same number in the other library is another book, and
//! Save would store the cover of the first book on it.

use super::*;

fn fetched_cover() -> CoverImage {
    CoverImage {
        bytes: vec![1, 2, 3],
        extension: "jpg".into(),
        width: 600,
        height: 900,
        origin: CoverOrigin::Fetched("openlibrary".into()),
        replaces: None,
    }
}

#[test]
fn a_cover_fetched_for_one_library_does_not_open_edit_in_another() {
    let fiction = LibraryId("fiction".into());
    let classics = LibraryId("classics".into());
    let mut state = ViewState::default();
    state.library.current = Some(fiction.clone());
    state.screen = Screen::Health;

    // "Fetch a cover" on the Small cover finding of book 5 of "Fiction": the adapter
    // (`LibraryWindow::fetch_taller_cover`) asks with the library "Fiction". "Fetching a
    // cover" shows while Open Library and Google Books answer.
    let asked = fiction;

    // ⌘2 while the cover is fetched: the window shows Library health of "Classics".
    let _ = state.choose_library(classics.clone());
    assert_eq!(state.library.current, Some(classics));
    assert_eq!(state.screen, Screen::Health);

    // The taller cover of book 5 of "Fiction" comes back.
    let taller = state.apply_taller_cover(&asked, Some(fetched_cover()));
    // The adapter then reads book 5 and opens Edit details for it if `apply_edit_for`
    // says so (no edit sheet is open).
    let opens_edit =
        matches!(taller, TallerCover::Edit { .. }) && state.apply_edit_for(&asked, false);

    assert!(
        !opens_edit,
        "the cover fetched for book 5 of \"Fiction\" came after the switch to \"Classics\", \
         and Edit details opens anyway, for book 5 of \"Classics\", with that cover as its new \
         cover: Save stores the cover of another book on an unrelated book ({taller:?})"
    );
}
