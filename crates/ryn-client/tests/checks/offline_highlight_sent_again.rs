use ryn_api::calls::*;
use ryn_api::{ErrorKind, HighlightChange, HighlightColor};
use ryn_client::offline::Queued;

use crate::other_computer::{Calls, Fault, OtherComputer, highlight_with};

#[test]
fn a_highlight_sent_again_keeps_the_note_of_the_other_mac() {
    let (other, book) = OtherComputer::with_a_book();
    let (library, core) = (&other.library, &other.core);
    let offline = other.offline();
    other.keep(&offline, book);
    offline.open_reader(library, book).unwrap();
    let made = offline
        .queue_highlight(library, book, &highlight_with(None))
        .unwrap();
    offline.close_reader(library, book);

    let is_highlight = |change: &Queued| matches!(change, Queued::Highlight { .. });
    let call = offline.queued().iter().position(is_highlight).unwrap();
    let calls = Calls::with(core, call, Fault::AnswerLost);
    assert_eq!(offline.flush(&calls).unwrap_err().kind, ErrorKind::Network);
    let change = HighlightChange {
        note: Some(Some("Written at home".into())),
        color: Some(HighlightColor::Green),
        ..HighlightChange::default()
    };
    core.update_highlight(library, book, &made.id, &change)
        .expect("the other computer has the highlight");

    offline.flush(&Calls::to(core)).unwrap();
    assert!(offline.queued().is_empty());
    let detail = core.book(library, book).unwrap();
    let stored = detail.into_highlight(&made.id).unwrap();
    assert_eq!(
        (stored.note.as_deref(), stored.color),
        (Some("Written at home"), HighlightColor::Green)
    );
}
