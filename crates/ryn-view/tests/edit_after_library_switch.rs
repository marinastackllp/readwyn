//! The "Edit details" sheet of one book and a switch of the library while the sheet is
//! open: Save never writes on the book with the same ID in the other library.

use std::collections::BTreeMap;

use ryn_api::{BookDetail, BookId, BookRow, BookVoice, LibraryId, Timestamp, VoiceSource};
use ryn_view::edit::{EditSave, EditTarget};
use ryn_view::state::{Screen, ViewState};

fn middlemarch() -> BookDetail {
    BookDetail {
        spine: None,
        file_spine: false,
        narrated: false,
        row: BookRow {
            id: BookId(1),
            title: "Middlemarch (Penguin Classics)".into(),
            authors: vec!["George Eliot".into()],
            series: None,
            status: None,
            shelves: vec![],
            rating: None,
            percent_read: None,
            last_read: None,
            date_added: Timestamp(0),
            languages: vec!["eng".into()],
            formats: vec![],
            readable: true,
            cover_path: None,
            thumb_path: None,
            highlights: 0,
            notes: 0,
            reviewed: false,
            series_group: None,
        },
        description: Some("<p>A provincial town.</p>".into()),
        publisher: Some("Penguin Classics".into()),
        pubdate: Some("2003-04-29".into()),
        identifiers: BTreeMap::new(),
        genres: vec!["Classics".into()],
        tags: vec![],
        page_count: Some(880),
        page_count_estimated: false,
        word_count: Some(220_000),
        time_spent_seconds: None,
        rest_of_book_estimate_seconds: None,
        review: None,
        reads: vec![],
        annotations: vec![],
        bookmarks: vec![],
        files: vec![],
        extra: BTreeMap::new(),
        voice: BookVoice {
            automatic: Some("en-GB".into()),
            source: Some(VoiceSource::Spelling),
            chosen: None,
        },
        review_spoilers: false,
        service_reviews: Vec::new(),
        service_progress: Vec::new(),
        word_count_at: None,
        metadata_fetched: None,
        origin: Default::default(),
        time_left_seconds: None,
        comic: None,
        section: Default::default(),
    }
}

#[test]
fn edit_sheet_never_saves_into_the_library_switched_to() {
    let home = LibraryId("home".into());
    let work = LibraryId("work".into());

    // The book screen of book 1 of "home" shows.
    let mut state = ViewState::default();
    state.library.current = Some(home.clone());
    state.screen = Screen::Book;
    state.book.selected = Some(BookId(1));
    state.book.detail = Some(middlemarch());

    // ⌘E opens "Edit details" of the book.
    let Some(EditTarget::One(detail)) = state.edit_target() else {
        panic!("an Admin on the book screen edits the book");
    };
    let mut form = state
        .edit_form(&detail)
        .expect("an Admin gets the form of the sheet");

    // With the sheet open, the user presses ⌘2 (or picks "work" in File › Libraries). The
    // window shows "work"; the sheet stays.
    let _loads = state.choose_library(work);
    assert_eq!(state.screen, Screen::Library);

    // The user shortens the title and presses Save.
    form.values.title = "Middlemarch".into();
    match form.save() {
        Ok(EditSave::Save(request)) => assert_eq!(
            (request.library.clone(), request.book),
            (home, BookId(1)),
            "BUG: the edit sheet of book 1 of library \"home\" saves its title on book 1 of \
             library \"work\", another book: the sheet stayed open over the switch of the \
             library, and it does not know the library of its book"
        ),
        // A sheet that saves nothing after the switch is fine too.
        Ok(EditSave::Close) | Err(_) => {}
    }
}
