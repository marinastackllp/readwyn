//! "Merge into one book…" for two books, then a switch of the library while the books are
//! read: the merge sheet does not open over the other library, and no merge goes to it.

use std::collections::BTreeMap;
use std::sync::Mutex;

use ryn_api::{
    ApiResult, BookDetail, BookId, BookRow, Format, LibraryId, MergeReport, MergeRequest,
    PartialBackend, Timestamp,
};
use ryn_view::omnibus::actions::{merge_now, open_merge};
use ryn_view::state::ViewState;

fn library(name: &str) -> LibraryId {
    LibraryId(name.into())
}

fn row(id: u64, title: &str) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        authors: vec!["Kazuo Ishiguro".into()],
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

fn detail(row: BookRow) -> BookDetail {
    BookDetail {
        row,
        description: None,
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

/// Two libraries. Book IDs belong to one library: book 1 of "novels" is "Klara and the
/// Sun", book 1 of "cooking" is "Salt, Fat, Acid, Heat".
#[derive(Default)]
struct TwoLibraries {
    merges: Mutex<Vec<(LibraryId, Vec<BookId>, bool)>>,
}

impl PartialBackend for TwoLibraries {
    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        let title = match (library.0.as_str(), book.0) {
            ("novels", 1) => "Klara and the Sun",
            ("novels", 2) => "Never Let Me Go",
            ("cooking", 1) => "Salt, Fat, Acid, Heat",
            ("cooking", 2) => "The Food Lab",
            _ => return Err(ryn_api::ApiError::not_found("no such book")),
        };
        Ok(detail(row(book.0, title)))
    }

    fn merge_books(&self, library: &LibraryId, request: &MergeRequest) -> ApiResult<MergeReport> {
        self.merges.lock().expect("the lock of the merges").push((
            library.clone(),
            request.books.clone(),
            request.remove_books,
        ));
        Ok(MergeReport { book: BookId(3) })
    }
}

#[test]
fn the_merge_sheet_does_not_open_over_another_library() {
    let backend = TwoLibraries::default();
    let mut state = ViewState::default();
    state.library.current = Some(library("novels"));
    state.library.rows = vec![row(1, "Klara and the Sun"), row(2, "Never Let Me Go")];
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(2));

    // "…" › "Merge into one book…": the window reads the page count of each book.
    let (target, rows) = state
        .open_merge_request()
        .expect("an Admin merges two readable books");
    let pages = open_merge(&backend, &target).expect("the books read");

    // While the busy line shows, the user presses ⌘2: `LibraryWindow::select_library`.
    state.selection.clear();
    state.choose_library(library("cooking"));

    // The reply comes: `LibraryWindow::open_merge` opens the sheet with the form of
    // `apply_open_merge`, if it gives one. The user ticks "Remove the 2 books" and presses
    // "Merge": `LibraryWindow::merge_now` sends the request to the library of the form.
    if let Some(mut form) = state.apply_open_merge(&target, rows, pages) {
        form.remove_books = true;
        let request = form.request().expect("the form has a title");
        state.begin_merge_now(&request);
        merge_now(&backend, &form.library, &request).expect("the merge");
    }

    let merges = backend
        .merges
        .lock()
        .expect("the lock of the merges")
        .clone();
    assert!(
        merges
            .iter()
            .all(|(merged_in, _, _)| *merged_in != library("cooking")),
        "the merge sheet of two books of \"novels\" opened after the switch to \"cooking\", \
         and its Merge merged and removed books 1 and 2 of \"cooking\" (\"Salt, Fat, Acid, \
         Heat\" and \"The Food Lab\"): {merges:?}"
    );
}

#[test]
fn without_a_switch_the_merge_goes_to_the_library_of_the_books() {
    let backend = TwoLibraries::default();
    let mut state = ViewState::default();
    state.library.current = Some(library("novels"));
    state.library.rows = vec![row(1, "Klara and the Sun"), row(2, "Never Let Me Go")];
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(2));

    let (target, rows) = state
        .open_merge_request()
        .expect("an Admin merges two readable books");
    let pages = open_merge(&backend, &target).expect("the books read");
    let form = state
        .apply_open_merge(&target, rows, pages)
        .expect("the sheet opens");
    let request = form.request().expect("the form has a title");
    merge_now(&backend, &form.library, &request).expect("the merge");

    let merges = backend
        .merges
        .lock()
        .expect("the lock of the merges")
        .clone();
    assert_eq!(
        merges,
        [(library("novels"), vec![BookId(1), BookId(2)], false)]
    );
}
