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

    let _ = state.choose_library(classics.clone());
    assert_eq!(state.library.current, Some(classics));
    assert_eq!(state.screen, Screen::Health);

    assert_eq!(
        state.apply_taller_cover(&fiction, Some(fetched_cover())),
        TallerCover::Stale
    );
    assert!(
        !state.apply_edit_for(&fiction, false),
        "Save stores the cover of a book of Fiction on the book of Classics with the same number"
    );
}
