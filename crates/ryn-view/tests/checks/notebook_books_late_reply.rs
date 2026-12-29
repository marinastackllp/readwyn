use ryn_api::{
    ApiResult, BookId, BookQuery, BookRow, DeviceOptions, Format, LibraryId, LibraryInfo,
    PartialBackend, Timestamp,
};
use ryn_view::notebook::actions::load_notebook_books;
use ryn_view::state::{Screen, ViewState};

fn library(name: &str) -> LibraryId {
    LibraryId(name.into())
}

fn row(id: u64, title: &str, highlights: u32) -> BookRow {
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
        highlights,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

struct TwoLibraries;

impl PartialBackend for TwoLibraries {
    fn list_books(&self, library: &LibraryId, query: &BookQuery) -> ApiResult<Vec<BookRow>> {
        assert_eq!(
            *query,
            BookQuery::highlighted(),
            "the Notebook lists the books with highlights"
        );
        Ok(match library.0.as_str() {
            "novels" => vec![row(1, "Pride and Prejudice", 12), row(2, "Middlemarch", 4)],
            _ => vec![row(3, "Tax Guide 2025", 3)],
        })
    }
}

fn titles(state: &ViewState) -> Vec<String> {
    state
        .notebook
        .books
        .iter()
        .map(|r| r.title.clone())
        .collect()
}

#[test]
fn a_late_reply_of_the_library_before_does_not_fill_the_notebook() {
    let backend = TwoLibraries;
    let mut state = ViewState::default();
    let _loads = state.choose_library(library("novels"));
    state.go(Screen::Notebook);

    let Some(novels) = state.notebook.books_request(state.library.current.clone()) else {
        panic!("a library shows");
    };
    let Ok(novels_rows) = load_notebook_books(&backend, &novels.library) else {
        panic!("the books of novels");
    };

    let _loads = state.choose_library(library("work"));
    assert_eq!(state.screen, Screen::Notebook);
    let Some(work) = state.notebook.books_request(state.library.current.clone()) else {
        panic!("a library shows");
    };
    let Ok(work_rows) = load_notebook_books(&backend, &work.library) else {
        panic!("the books of work");
    };
    if let Some(book) = state.notebook.apply_books(&work, work_rows) {
        let _select = state
            .notebook
            .begin_select_book(book, state.library.current.clone());
    }
    assert_eq!(titles(&state), ["Tax Guide 2025"]);

    let select = state.notebook.apply_books(&novels, novels_rows);

    assert_eq!(
        titles(&state),
        ["Tax Guide 2025"],
        "the Notebook of \"work\" lists the books of \"novels\": the late reply of the \
         load of the library before the switch replaced the books of the Notebook. A click on \"Pride and Prejudice\" \
         there shows book 1 of \"work\", another book (the window now selects {select:?} \
         in \"work\")"
    );
}

#[test]
fn a_reload_of_the_libraries_empties_the_notebook_only_if_its_library_is_gone() {
    let mut state = ViewState::default();
    let reload = |state: &mut ViewState, libraries| {
        state.apply_libraries(libraries, Ok(Vec::new()), Ok(DeviceOptions::default()))
    };
    let novels = LibraryInfo {
        id: library("novels"),
        name: "Novels".into(),
        data_folder: "/libraries/novels".into(),
    };
    let _loads = reload(&mut state, vec![novels.clone()]);
    let asked = state
        .notebook
        .books_request(state.library.current.clone())
        .expect("a library shows");
    let rows = load_notebook_books(&TwoLibraries, &asked.library).expect("the books of novels");
    let _first = state.notebook.apply_books(&asked, rows);
    assert_eq!(titles(&state), ["Pride and Prejudice", "Middlemarch"]);

    let _loads = reload(&mut state, vec![novels]);
    assert_eq!(titles(&state), ["Pride and Prejudice", "Middlemarch"]);

    let _loads = reload(&mut state, Vec::new());
    assert_eq!(titles(&state), [""; 0], "no library shows");
}
