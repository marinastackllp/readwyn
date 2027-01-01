use ryn_api::calls::*;
use ryn_api::health::BookMerge;

use crate::other_computer::{OtherComputer, highlight_with, take_refused};
use crate::two_computers::small_book;

#[test]
fn a_note_made_offline_reaches_the_kept_book_of_a_merge() {
    const NOTE: &str = "My note from the train";
    let (other, merged) = OtherComputer::with_a_book();
    let (library, core) = (&other.library, &other.core);
    let kept = other.add(&small_book("Another Road"));
    let offline = other.offline();
    other.keep(&offline, merged);
    offline.open_reader(library, merged).unwrap();
    offline
        .queue_highlight(library, merged, &highlight_with(Some(NOTE)))
        .unwrap();
    offline.close_reader(library, merged);
    assert_eq!(offline.pending().highlights, 1);

    let merge = BookMerge {
        keep: kept,
        others: vec![merged],
        files: Vec::new(),
        progress: None,
    };
    core.merge_duplicates(library, &merge).unwrap();
    offline.flush(&**core).unwrap();

    assert!(offline.queued().is_empty());
    assert_eq!(take_refused(&offline), []);
    let notes = core.book(library, kept).unwrap().annotations;
    let notes: Vec<_> = notes.iter().map(|a| a.note.as_deref()).collect();
    assert_eq!(notes, [Some(NOTE)]);
}
