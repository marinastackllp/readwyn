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

    let asked = fiction;

    let _ = state.choose_library(classics.clone());
    assert_eq!(state.library.current, Some(classics));
    assert_eq!(state.screen, Screen::Health);

    let taller = state.apply_taller_cover(&asked, Some(fetched_cover()));
    let opens_edit =
        matches!(taller, TallerCover::Edit { .. }) && state.apply_edit_for(&asked, false);

    assert!(
        !opens_edit,
        "the cover fetched for book 5 of \"Fiction\" came after the switch to \"Classics\", \
         and Edit details opens anyway, for book 5 of \"Classics\", with that cover as its new \
         cover: Save stores the cover of another book on an unrelated book ({taller:?})"
    );
}
