use ryn_api::calls::*;
use ryn_api::health::BookMerge;

use crate::other_computer::OtherComputer;
use crate::two_computers::small_book;

#[test]
fn a_word_saved_offline_stays_when_its_book_was_deleted_or_merged() {
    let (other, kept) = OtherComputer::with_a_book();
    let (library, core) = (&other.library, &other.core);
    let deleted = other.add(&small_book("A Deleted Book"));
    let merged = other.add(&small_book("A Merged Book"));
    let offline = other.offline();
    let words = ["forlornness", "sesquipedalian"].map(str::to_owned);
    for (word, book) in words.iter().zip([deleted, merged]) {
        offline.queue_word(word, library, book).unwrap();
    }
    assert_eq!(offline.pending().words, 2);

    core.remove_book(library, deleted).unwrap();
    let merge = BookMerge {
        keep: kept,
        others: vec![merged],
        files: Vec::new(),
        progress: None,
    };
    core.merge_duplicates(library, &merge).unwrap();
    offline.flush(&**core).unwrap();

    assert!(offline.queued().is_empty());
    assert_eq!(core.words_saved(&words).unwrap(), [true, true]);
}
