use ryn_api::calls::*;
use ryn_api::{BookId, SavedWord, Timestamp};
use ryn_client::offline::Offline;

use crate::other_computer::OtherComputer;
use crate::two_computers::small_book;

const DAY: i64 = 24 * 60 * 60 * 1000;
const WORD: &str = "forlornness";

fn send(other: &OtherComputer, offline: &Offline) -> SavedWord {
    offline.flush(&*other.core).unwrap();
    assert!(offline.queued().is_empty());
    only_word(other)
}

fn only_word(other: &OtherComputer) -> SavedWord {
    let words = other.core.my_words(None).unwrap();
    let mut words: Vec<_> = words.groups.into_iter().flat_map(|g| g.terms).collect();
    assert_eq!(words.len(), 1, "{words:?}");
    words.remove(0)
}

/// The app takes the time of an offline save from the clock of the computer.
#[test]
fn a_word_saved_offline_keeps_the_date_of_its_save() {
    let (other, book) = OtherComputer::with_a_book();
    let offline = other.offline();
    let before = Timestamp::now();
    offline.queue_word(WORD, &other.library, book).unwrap();
    let after = Timestamp::now();

    other.clock.set(after.0 + 4 * DAY);
    let saved_at = send(&other, &offline).saved_at;
    assert!(
        before <= saved_at && saved_at <= after,
        "saved between {before:?} and {after:?}, shown as {saved_at:?}"
    );
}

#[test]
fn the_earlier_of_two_saves_of_a_word_stays_after_the_send_of_an_offline_save() {
    for (days_after, offline_wins) in [(2, true), (-2, false)] {
        let (other, there) = OtherComputer::with_a_book();
        let here = other.add(&small_book("Another Road"));
        let offline = other.offline();
        offline.queue_word(WORD, &other.library, here).unwrap();
        let now = Timestamp::now().0;
        other.clock.set(now + days_after * DAY);
        other.core.save_word(WORD, &other.library, there).unwrap();
        let on_the_server = only_word(&other);

        other.clock.set(now + 4 * DAY);
        let word = send(&other, &offline);
        let of_book = |word: &SavedWord| -> BookId { word.book.as_ref().unwrap().book };
        if offline_wins {
            assert_eq!(of_book(&word), here);
            assert!(word.saved_at.0 <= now, "{word:?}");
        } else {
            assert_eq!(word, on_the_server);
        }
    }
}
