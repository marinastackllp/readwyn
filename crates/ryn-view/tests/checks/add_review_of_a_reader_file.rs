use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ryn_api::health::{AddAction, AddChoice, AddMatch, MatchStrength};
use ryn_api::{
    AddReport, ApiResult, BookId, BookRow, Format, LibraryId, LibraryInfo, PartialBackend,
    Timestamp,
};
use ryn_view::health::AddReviewStep;
use ryn_view::open_stores::OpenStores;
use ryn_view::opened::place::PlaceOfAdd;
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

fn library(id: LibraryId, name: &str) -> LibraryInfo {
    LibraryInfo {
        id,
        name: name.into(),
        data_folder: PathBuf::from(name),
    }
}

fn at_home() -> ViewState {
    let mut state = ViewState::default();
    state.library.libraries = vec![library(home(), "Home"), library(classics(), "Classics")];
    state.library.current = Some(home());
    state
}

#[test]
fn a_switch_of_the_library_keeps_the_review_that_waits_and_the_review_that_shows() {
    let backend = TwoLibraries::default();
    let mut state = at_home();
    let file_add = ryn_view::opened::actions::add_reader_file(
        &backend,
        &classics(),
        PathBuf::from(EMMA),
        &OpenStores::default(),
        &PlaceOfAdd::default(),
    )
    .expect("the call works")
    .expect("the add works")
    .report;
    state.apply_file_added(classics(), &file_add, true);
    let home_add =
        ryn_view::import::actions::add_files_then(&backend, &home(), &[PathBuf::from(PERSUASION)])
            .expect("the fake adds");
    state.apply_add_report(&home_add, &home(), 0, false);

    state.select_library(classics());
    press_add(&mut state, &backend);
    state.select_library(home());
    state.select_library(classics());
    press_add(&mut state, &backend);

    let reviewed = backend.reviewed.lock().expect("the lock").clone();
    let went: Vec<(LibraryId, PathBuf)> = reviewed
        .into_iter()
        .map(|(library, choices)| (library, choices[0].path.clone()))
        .collect();
    assert_eq!(
        went,
        [
            (classics(), PathBuf::from(EMMA)),
            (home(), PathBuf::from(PERSUASION)),
        ]
    );
}

#[test]
fn the_reviews_of_a_library_that_is_gone_end() {
    let backend = TwoLibraries::default();
    let mut state = at_home();
    for of in [home(), classics()] {
        let add = ryn_view::import::actions::add_files_then(&backend, &of, &[EMMA.into()])
            .expect("the fake adds");
        state.select_library(of.clone());
        state.apply_add_report(&add, &of, 0, false);
    }
    state.set_libraries(vec![library(classics(), "Classics")]);
    let left = state.health.review.as_ref().map(|r| r.library.clone());
    assert_eq!(left, Some(classics()));
    assert!(state.health.waiting_reviews.is_empty());
}

#[test]
fn the_review_of_add_books_does_not_go_into_the_library_of_the_readers_file() {
    let backend = TwoLibraries::default();
    let mut state = at_home();

    let home_add =
        ryn_view::import::actions::add_files_then(&backend, &home(), &[PathBuf::from(PERSUASION)])
            .expect("the fake adds");

    let start = state.open_file_start(&[PathBuf::from(EMMA)]);
    assert!(
        matches!(start, Some(OpenFileStart::Open { .. })),
        "the file opens: {start:?}"
    );

    let file_add = ryn_view::opened::actions::add_reader_file(
        &backend,
        &classics(),
        PathBuf::from(EMMA),
        &OpenStores::default(),
        &PlaceOfAdd::default(),
    )
    .expect("the call works")
    .expect("the add works")
    .report;
    assert_eq!(
        state.apply_file_added(classics(), &file_add, true),
        FileAdded::Review
    );

    state.apply_add_report(&home_add, &home(), 0, false);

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

fn press_add(state: &mut ViewState, backend: &TwoLibraries) {
    match state.add_review_step() {
        AddReviewStep::File { library, choices } => {
            ryn_view::health::actions::apply_file_review(
                backend,
                &library,
                &choices,
                &OpenStores::default(),
                &PlaceOfAdd::default(),
            )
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
