use ryn_api::calls::*;
use ryn_api::{BookId, ErrorKind, HighlightChange, ReadingPosition};
use ryn_client::offline::{Offline, OpenReading, Queued};

use crate::other_computer::{Calls, Fault, OtherComputer, highlight_with};

fn lose_the_answer(other: &OtherComputer, offline: &Offline) {
    let calls = Calls::with(&other.core, 0, Fault::AnswerLost);
    assert_eq!(offline.flush(&calls).unwrap_err().kind, ErrorKind::Network);
    assert_eq!(offline.queued().len(), 1, "the change waits");
}

fn send_again(other: &OtherComputer, offline: &Offline) {
    offline.flush(&Calls::to(&other.core)).unwrap();
    assert!(offline.queued().is_empty());
}

#[test]
fn a_note_change_that_goes_again_keeps_a_newer_note() {
    let (other, book) = OtherComputer::with_a_book();
    let new = highlight_with(Some("First thoughts."));
    let made = other.core.create_highlight(&other.library, book, &new);
    let id = made.unwrap().id;
    let note = || {
        let detail = other.core.book(&other.library, book).unwrap();
        detail.into_highlight(&id).unwrap().note.unwrap()
    };
    let change = |old: &str, new: &str| HighlightChange::note(Some(new.into())).over(Some(old));
    let on_the_train = "Written on the train.";
    let at_home = "Written on the train. Finished at home.";

    let offline = other.offline();
    offline
        .queue_update(
            &other.library,
            book,
            &id,
            &change("First thoughts.", on_the_train),
        )
        .unwrap();
    lose_the_answer(&other, &offline);
    assert_eq!(note(), on_the_train);
    other
        .core
        .update_highlight(&other.library, book, &id, &change(on_the_train, at_home))
        .unwrap();

    send_again(&other, &offline);
    assert_eq!(note(), at_home);
}

#[test]
fn a_progress_that_goes_again_keeps_the_progress_of_the_other_mac() {
    let (other, book) = OtherComputer::with_a_book();
    let percent = || {
        let detail = other.core.book(&other.library, book).unwrap();
        detail.row.percent_read
    };
    let offline = other.offline();
    offline.queue_progress(&other.library, book, 20.0).unwrap();
    lose_the_answer(&other, &offline);
    assert_eq!(percent(), Some(20.0));
    other
        .core
        .record_progress(&other.library, book, 70.0)
        .unwrap();

    send_again(&other, &offline);
    assert_eq!(percent(), Some(70.0));
}

#[test]
fn a_word_saved_online_whose_answer_was_lost_is_not_saved_again_after_its_removal() {
    let other = OtherComputer::new();
    let (library, book) = (&other.library, BookId(1));
    let offline = other.offline();
    let term = "forlornness";
    let change = Queued::Word {
        term: term.to_owned(),
        library: library.clone(),
        book,
        at: None,
    };
    let is_saved = || other.core.words_saved(&[term.to_owned()]).unwrap() == [true];

    let mark = Offline::new_mark();
    other.core.send_queued(&mark, &change).unwrap();
    assert!(is_saved());
    offline
        .queue_lost(&change, &mark, || offline.queue_word(term, library, book))
        .unwrap();
    assert_eq!(offline.pending().words, 1);
    other.core.remove_words(&[term.to_owned()]).unwrap();

    send_again(&other, &offline);
    assert!(!is_saved(), "the removed word came back");
}

#[test]
fn a_page_turn_sent_online_whose_answer_was_lost_does_not_move_the_place_back() {
    let (other, book) = OtherComputer::with_a_book();
    let (library, core) = (&other.library, &other.core);
    let chapters = core.reader_book(library, book).unwrap().chapters;
    let place = |chapter: usize, offset| ReadingPosition {
        chapter: chapters[chapter].clone(),
        offset,
    };
    let (here, there) = (place(0, 10), place(1, 1));
    let offline = other.offline();
    let ebook = OpenReading {
        comic: false,
        private: false,
        chapter_lengths: Vec::new(),
    };
    offline.opened_on_server(library, book, ebook, None);

    let change = Queued::Position {
        library: library.clone(),
        book,
        position: here.clone(),
        at: None,
    };
    let mark = Offline::new_mark();
    core.send_queued(&mark, &change).unwrap();
    offline
        .queue_lost(&change, &mark, || {
            offline.queue_position(library, book, &here)
        })
        .unwrap();
    let is_page_turn = |change: &Queued| matches!(change, Queued::Position { .. });
    assert!(offline.queued().iter().any(is_page_turn));

    core.set_reading_position(library, book, &there).unwrap();
    let state = || {
        let percent = core.book(library, book).unwrap().row.percent_read;
        (core.open_position(library, book).unwrap(), percent)
    };
    let before = state();
    assert_eq!(before.0, Some(there));

    send_again(&other, &offline);
    assert_eq!(state(), before);
}
