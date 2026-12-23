//! "Fetch details" in the edit sheet of a book, then a switch of the library while the
//! sources answer: the late answer never fills the edit sheet of the book with the same ID
//! in the other library, so Save never writes the details of one book on another.
//!
//! The test drives the calls of the desktop adapters in their order:
//! `LibraryWindow::lookup_metadata` (`crates/ryn-ui/src/edit/sheet.rs`), whose reply runs
//! `EditForm::apply_metadata` on the sheet that shows when it comes, and
//! `LibraryWindow::select_library` (`crates/ryn-ui/src/library/actions.rs`), which closes the
//! sheet.

use std::collections::BTreeMap;

use ryn_api::{
    ApiResult, BookDetail, BookId, BookRow, FetchQuery, Format, LibraryId, MetadataLookup,
    PartialBackend, Timestamp,
};
use ryn_view::edit::actions::lookup_metadata;
use ryn_view::edit::{EditSave, EditTarget};
use ryn_view::state::ViewState;

const BOOK: BookId = BookId(5);

fn library(name: &str) -> LibraryId {
    LibraryId(name.into())
}

fn detail(title: &str, description: &str) -> BookDetail {
    BookDetail {
        row: BookRow {
            id: BOOK,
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
        },
        description: Some(description.into()),
        publisher: None,
        pubdate: None,
        identifiers: BTreeMap::new(),
        genres: vec![],
        tags: vec![],
        page_count: Some(300),
        page_count_estimated: false,
        word_count: None,
        time_spent_seconds: None,
        rest_of_book_estimate_seconds: None,
        review: None,
        reads: vec![],
        annotations: vec![],
        bookmarks: vec![],
        files: vec![],
        extra: BTreeMap::new(),
        voice: Default::default(),
        review_spoilers: false,
        service_reviews: vec![],
        service_progress: Vec::new(),
        word_count_at: None,
        metadata_fetched: None,
        origin: Default::default(),
        time_left_seconds: None,
        section: Default::default(),
        comic: None,
        spine: None,
        file_spine: false,
        narrated: false,
    }
}

/// The metadata sources. Book 5 of "novels" is "Pride and Prejudice"; book 5 of "work" is
/// "Payroll Handbook", which no source knows.
struct Sources;

impl PartialBackend for Sources {
    fn lookup_metadata(
        &self,
        library: &LibraryId,
        book: BookId,
        _query: Option<&FetchQuery>,
    ) -> ApiResult<MetadataLookup> {
        assert_eq!(book, BOOK);
        Ok(match library.0.as_str() {
            "novels" => MetadataLookup {
                sources_used: vec!["openlibrary".into()],
                description: Some("<p>Elizabeth Bennet meets the proud Mr Darcy.</p>".into()),
                genres: vec!["Classics".into(), "Romance".into()],
                field_sources: BTreeMap::from([
                    ("description".into(), "Open Library".into()),
                    ("genres".into(), "Open Library".into()),
                ]),
                ..MetadataLookup::default()
            },
            _ => MetadataLookup::default(),
        })
    }
}

#[test]
fn a_late_fetch_does_not_fill_the_sheet_of_a_book_of_another_library() {
    let backend = Sources;
    let mut state = ViewState::default();
    let _loads = state.choose_library(library("novels"));

    // In "novels", the user opens "Pride and Prejudice" and "Edit details…", then presses
    // "Fetch details". The sources take a few seconds.
    state.open_book(BOOK);
    state.book.detail = Some(detail("Pride and Prejudice", "A novel."));
    let Some(EditTarget::One(shown)) = state.edit_target() else {
        panic!("an Admin on the book screen edits the book");
    };
    let Some(novels_form) = state.edit_form(&shown) else {
        panic!("the form of the sheet");
    };
    let asked = novels_form.edit_book();
    let Some(novels) = state.library.current.clone() else {
        panic!("a library shows");
    };
    let request = novels_form.metadata_request(novels);
    assert_eq!(request.edit_book(), asked);
    let Ok(lookup) = lookup_metadata(&backend, &request) else {
        panic!("the sources answer");
    };

    // Meanwhile the user presses ⌘2: `select_library` closes the sheet (`novels_form` is
    // not used again).
    let _loads = state.choose_library(library("work"));

    // In "work", the user opens book 5, "Payroll Handbook", and "Edit details…".
    state.open_book(BOOK);
    state.book.detail = Some(detail("Payroll Handbook", "Company payroll rules."));
    let Some(EditTarget::One(shown)) = state.edit_target() else {
        panic!("an Admin on the book screen edits the book");
    };
    let Some(mut form) = state.edit_form(&shown) else {
        panic!("the form of the sheet");
    };

    // The answer of the fetch of "novels" comes: the window gives it to the sheet that shows.
    let _filled = form.apply_metadata(&lookup, &asked);

    // The user corrects the title and presses Save.
    form.values.title = "Payroll Handbook 2026".into();
    match form.save() {
        Ok(EditSave::Save(request)) => assert_eq!(
            (
                request.library.clone(),
                request.changes.description.clone(),
                request.changes.genres.clone(),
            ),
            (library("work"), None, None),
            "Save of \"Payroll Handbook\" in \"work\" writes the description and the \
             genres of \"Pride and Prejudice\" of \"novels\": the late answer of \"Fetch \
             metadata\" filled the sheet of book 5 of the other library"
        ),
        other => panic!("Save sends the new title: {other:?}"),
    }
}
