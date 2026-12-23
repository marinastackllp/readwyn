//! While the review of the add of a file that the reader shows is open, an earlier "Add
//! books" into another library ends with its own review. That review waits after the review
//! of the file and keeps its library: "Add" never puts a file of one add into the library of
//! the other, where the same book number names an unrelated book.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ryn_api::health::{AddAction, AddChoice, AddMatch, MatchStrength};
use ryn_api::{
    AddReport, ApiResult, BookId, BookRow, Format, LibraryId, LibraryInfo, PartialBackend,
    Timestamp,
};
use ryn_view::health::AddReviewStep;
use ryn_view::opened::{FileAdded, OpenFileStart};
use ryn_view::state::ViewState;

const PERSUASION: &str = "/Users/anne/Downloads/Persuasion.epub";
const EMMA: &str = "/Users/anne/Downloads/Emma.epub";

fn home() -> LibraryId {
    LibraryId("home".into())
}

fn classics() -> LibraryId {
    LibraryId("classics".into())
}

fn row(id: u64, title: &str) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        authors: vec!["Jane Austen".into()],
        series: None,
        status: None,
        shelves: Vec::new(),
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(0),
        languages: Vec::new(),
        formats: vec![Format::Pdf],
        readable: false,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

/// A file that looks like a book of the library, and that can join it ("Add to that book").
fn a_match(path: &str, title: &str, book: u64) -> AddMatch {
    AddMatch {
        path: PathBuf::from(path),
        title: title.into(),
        authors: vec!["Jane Austen".into()],
        format: Format::Epub,
        book: row(book, title),
        strength: MatchStrength::SameText,
        can_add_to: true,
    }
}

/// Two libraries. In "Home", Persuasion.epub looks like book 4 ("Persuasion"); in
/// "Classics", the copy of Emma.epub looks like book 9 ("Emma"). `add_reviewed` records
/// each call.
#[derive(Default)]
struct TwoLibraries {
    reviewed: Mutex<Vec<(LibraryId, Vec<AddChoice>)>>,
}

impl PartialBackend for TwoLibraries {
    fn add_books(&self, library: &LibraryId, files: &[PathBuf]) -> ApiResult<AddReport> {
        let review = files
            .iter()
            .map(|file| {
                if *library == home() {
                    a_match(&file.to_string_lossy(), "Persuasion", 4)
                } else {
                    a_match(&file.to_string_lossy(), "Emma", 9)
                }
            })
            .collect();
        Ok(AddReport {
            review,
            ..AddReport::default()
        })
    }

    fn add_reviewed(&self, library: &LibraryId, choices: &[AddChoice]) -> ApiResult<AddReport> {
        self.reviewed
            .lock()
            .expect("the lock")
            .push((library.clone(), choices.to_vec()));
        let added_to = choices
            .iter()
            .filter_map(|c| match c.action {
                AddAction::AddTo { book } => Some((c.path.clone(), book)),
                _ => None,
            })
            .collect();
        Ok(AddReport {
            added_to,
            ..AddReport::default()
        })
    }
}

#[test]
fn the_review_of_add_books_does_not_go_into_the_library_of_the_readers_file() {
    let backend = TwoLibraries::default();
    let mut state = ViewState::default();
    state.library.libraries = vec![
        LibraryInfo {
            id: home(),
            name: "Home".into(),
            data_folder: PathBuf::from("home"),
        },
        LibraryInfo {
            id: classics(),
            name: "Classics".into(),
            data_folder: PathBuf::from("classics"),
        },
    ];
    state.library.current = Some(home());

    // 1. "Add books" in Home with Persuasion.epub. The add runs on its thread
    //    (`LibraryWindow::add_files_then`); its reply comes in step 4.
    let home_add =
        ryn_view::import::actions::add_files_then(&backend, &home(), &[PathBuf::from(PERSUASION)])
            .expect("the fake adds");

    // 2. Meanwhile the user double-clicks Emma.epub in the Finder. No review is open yet, so
    //    the file opens in the reader (`ViewState::open_file_start`).
    let start = state.open_file_start(&[PathBuf::from(EMMA)]);
    assert!(
        matches!(start, Some(OpenFileStart::Open { .. })),
        "the file opens: {start:?}"
    );

    // 3. In the bar of the reader, "Add to Classics" (`LibraryWindow::add_reader_file`). The
    //    file looks like a book of Classics: the review of the file opens
    //    (`LibraryWindow::reader_file_added`, `ViewState::apply_file_added`).
    let file_add =
        ryn_view::opened::actions::add_reader_file(&backend, &classics(), PathBuf::from(EMMA))
            .expect("the call works")
            .expect("the add works");
    assert_eq!(
        state.apply_file_added(classics(), &file_add),
        FileAdded::Review
    );

    // 4. The reply of "Add books" of step 1 comes (`LibraryWindow::add_files_then`).
    state.apply_add_report(&home_add, &home(), 0, false);

    // 5. The user presses "Add" in the review sheet over the reader
    //    (`LibraryWindow::apply_add_review`), and again in the review that shows next.
    press_add(&mut state, &backend);
    press_add(&mut state, &backend);
    assert_eq!(state.health.review, None, "no review is left");

    let reviewed = backend.reviewed.lock().expect("the lock").clone();
    let persuasion = Path::new(PERSUASION);
    for (library, choices) in &reviewed {
        let wrong = choices
            .iter()
            .find(|c| c.path.as_path() == persuasion && c.action != AddAction::Skip);
        assert!(
            *library == home() || wrong.is_none(),
            "the review of \"Add books\" in Home replaced the review of the file of the \
             reader, and \"Add\" sent Persuasion.epub to the library of the reader's file \
             ({library:?}) with the action {:?}: the file joins book 4 of Classics, an \
             unrelated book. All calls: {reviewed:?}",
            wrong.map(|c| c.action)
        );
    }
    let calls: Vec<(LibraryId, Vec<PathBuf>)> = reviewed
        .iter()
        .map(|(library, choices)| {
            (
                library.clone(),
                choices.iter().map(|c| c.path.clone()).collect(),
            )
        })
        .collect();
    assert_eq!(
        calls,
        vec![
            (classics(), vec![PathBuf::from(EMMA)]),
            (home(), vec![PathBuf::from(PERSUASION)]),
        ],
        "each review goes to the library of its own add, the review of the file first"
    );
}

/// "Add" of the review that shows (`LibraryWindow::apply_add_review`).
fn press_add(state: &mut ViewState, backend: &TwoLibraries) {
    match state.add_review_step() {
        AddReviewStep::File { library, choices } => {
            ryn_view::health::actions::apply_file_review(backend, &library, &choices)
                .expect("the call works")
                .expect("the add works");
        }
        AddReviewStep::Books { library, choices } => {
            ryn_view::health::actions::apply_add_review(backend, &library, &choices)
                .expect("the add works");
        }
        AddReviewStep::Nothing | AddReviewStep::Skipped { .. } => {}
    }
}
