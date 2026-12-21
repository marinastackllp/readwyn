//! In the Words view of the Notebook, a late reply of an earlier load never shows the words
//! of another book (or of another search) under the book and the search that the view shows
//! now.
//!
//! The test drives the calls of the desktop adapter `LibraryWindow::select_words_book` and
//! `LibraryWindow::load_words` (`crates/ryn-ui/src/notebook/actions.rs`) in a fixed order,
//! with a fake backend. The adapter runs each load on a thread of the background executor,
//! so the reply of an earlier load can come after the reply of a later one.

use ryn_api::{
    ApiResult, BookId, LibraryId, MyWords, PartialBackend, SavedWord, Timestamp, WordBook,
    WordBookInfo, WordGroup,
};
use ryn_view::notebook::NotebookState;
use ryn_view::notebook::actions::load_words;
use ryn_view::notebook::state::WordsApplied;

fn book(id: u64) -> WordBook {
    WordBook {
        library: LibraryId("a".into()),
        book: BookId(id),
    }
}

const EMMA: u64 = 1;
const DUNE: u64 = 2;

/// My Words: two terms saved in "Emma", two in "Dune".
struct Saved;

impl PartialBackend for Saved {
    fn my_words(&self, only: Option<&WordBook>) -> ApiResult<MyWords> {
        let saved = [
            ("ardent", EMMA, "Emma"),
            ("officious", EMMA, "Emma"),
            ("kanly", DUNE, "Dune"),
            ("spice", DUNE, "Dune"),
        ];
        let groups = saved
            .iter()
            .filter(|(_, id, _)| only.is_none_or(|b| b.book == BookId(*id)))
            .map(|(term, id, title)| WordGroup {
                headword: (*term).into(),
                entry: None,
                terms: vec![SavedWord {
                    term: (*term).into(),
                    book: Some(book(*id)),
                    book_title: Some((*title).into()),
                    saved_at: Timestamp(0),
                }],
            })
            .collect();
        Ok(MyWords {
            groups,
            books: vec![
                WordBookInfo {
                    book: book(DUNE),
                    title: "Dune".into(),
                    thumb_path: None,
                    words: 2,
                },
                WordBookInfo {
                    book: book(EMMA),
                    title: "Emma".into(),
                    thumb_path: None,
                    words: 2,
                },
            ],
            total: 4,
        })
    }
}

fn headwords(state: &NotebookState) -> Vec<String> {
    state
        .words
        .iter()
        .flat_map(|w| &w.groups)
        .map(|g| g.headword.clone())
        .collect()
}

#[test]
fn a_late_reply_of_an_earlier_load_does_not_replace_the_words_of_the_chosen_book() {
    let backend = Saved;
    let mut state = NotebookState::default();

    // The user picks "Emma" in the book list of the Words view: its load is slow.
    let _ = state.select_words_book(Some(book(EMMA)));
    let emma_request = state.words_request();
    let emma = load_words(&backend, &emma_request).expect("the words of Emma");

    // Then the user picks "Dune": its load answers first.
    let _ = state.select_words_book(Some(book(DUNE)));
    let dune_request = state.words_request();
    let dune = load_words(&backend, &dune_request).expect("the words of Dune");
    assert_eq!(
        state.apply_words_reply(&dune_request, dune),
        WordsApplied::Shown
    );
    assert_eq!(headwords(&state), ["kanly", "spice"]);

    // The slow reply of "Emma" comes last.
    assert_eq!(
        state.apply_words_reply(&emma_request, emma),
        WordsApplied::Stale
    );

    assert_eq!(
        state.words_book,
        Some(book(DUNE)),
        "the view still names Dune"
    );
    assert_eq!(
        headwords(&state),
        ["kanly", "spice"],
        "the Words view names \"Dune\" but lists the words of \"Emma\": a reply of an \
         earlier load replaced the words of the book that the view shows"
    );
}
