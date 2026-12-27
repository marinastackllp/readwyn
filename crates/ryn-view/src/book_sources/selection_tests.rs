use ryn_api::BookQueueState;

use super::super::fixtures::*;
use super::*;

fn select(state: &mut ViewState, ids: &[&str]) -> SelectionBar {
    state.book_sources.selection.clear();
    for id in ids {
        state.book_sources.selection.toggle((*id).to_owned());
    }
    state.source_selection_bar().expect("a selection")
}

#[test]
fn the_bar_names_the_books_that_are_left_to_download() {
    let mut state = page();
    assert_eq!(state.source_selection_bar(), None);
    let bar = select(&mut state, &[CLOCKS]);
    assert_eq!(bar.words, "1 book selected");
    assert_eq!(bar.download.as_deref(), Some("Download · 1.8 MB"));

    own(&mut state, &[(3, 9), (4, 10)]);
    let bar = select(&mut state, &[CLOCKS, HARBOUR, ORCHARDS]);
    assert_eq!(bar.words, "3 books selected");
    assert_eq!(bar.download.as_deref(), Some("Download 2 books · 3.8 MB"));
    let bar = select(&mut state, &[ORCHARDS, RIVERS]);
    assert_eq!(bar.words, "2 books selected, all in Home library");
    assert_eq!(bar.download, None);
    look(&mut state, queue(BookQueueState::Running));
    let bar = select(&mut state, &[ORCHARDS, HARBOUR]);
    assert_eq!(bar.words, "2 books selected, nothing left to download");
    assert_eq!(bar.download, None);
}

#[test]
fn the_question_counts_only_the_books_that_download() {
    let mut state = page();
    let question = state.download_question().expect("four books");
    assert_eq!(question.title, "Download 4 books?");
    assert_eq!(
        question.line,
        "The download is 7.4 MB. Each book goes into Home library when it arrives."
    );
    own(&mut state, &[(3, 9), (4, 10)]);
    let question = state.download_question().expect("two books");
    assert_eq!(question.download, "Download 2 books");
    assert_eq!(
        question.line,
        "The download is 3.8 MB. Each book goes into Home library when it arrives. The 2 books that you have stay as they are."
    );
    own(&mut state, &[(1, 1), (2, 2), (3, 3), (4, 4)]);
    assert_eq!(state.download_question(), None);
    assert_eq!(state.download_shown_label(), None);
}

#[test]
fn the_button_of_a_genre_names_the_number_of_its_books() {
    let mut state = page();
    assert_eq!(
        state.download_shown_label().as_deref(),
        Some("Download all…")
    );
    state.book_sources.choose_genre(Some("Mystery".to_owned()));
    assert_eq!(
        state.download_shown_label().as_deref(),
        Some("Download 2 books…")
    );
    own(&mut state, &[(3, 9)]);
    assert_eq!(
        state.download_shown_label().as_deref(),
        Some("Download 1 book…")
    );
}
