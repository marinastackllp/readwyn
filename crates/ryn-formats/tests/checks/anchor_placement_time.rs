use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ryn_formats::{ChapterText, Placement, make_anchor, place};

fn within_ten_seconds<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(work());
    });
    receiver.recv_timeout(Duration::from_secs(10)).ok()
}

fn repeated(unit: &str, count: usize) -> ChapterText {
    ChapterText::parse(&format!(
        "<html><body><p>{}</p></body></html>",
        unit.repeat(count)
    ))
}

#[test]
fn fuzz_place_with_many_matches_of_a_short_anchor_finishes_in_time() {
    // A one-character highlight at the start of a chapter of another edition: the text
    // before is empty, the text after is 32 times "a".
    let edition = repeated("a", 100);
    let anchor = make_anchor("OEBPS/ch1.xhtml", &edition, 0..1, "first");
    assert_eq!(anchor.before, "");
    let placed = within_ten_seconds(move || {
        // The new edition (another hash) is 200,000 times "a": every position matches,
        // and each new match is compared with every match before it.
        let chapter = repeated("a", 200_000);
        place(&chapter, "new", &anchor, "a")
    });
    assert_eq!(
        placed,
        Some(Placement::Found(0..1)),
        "place took more than 10 s on a chapter with many matches"
    );
}

#[test]
fn fuzz_place_with_a_long_highlight_in_a_repetitive_chapter_finishes_in_time() {
    // A highlight of 50,000 characters, searched in a chapter of 150,000 characters
    // where each window matches: the search compares each window in full.
    let old = repeated("a", 60_000);
    let anchor = make_anchor("OEBPS/ch1.xhtml", &old, 100..50_100, "old");
    let text = "a".repeat(50_000);
    let placed = within_ten_seconds(move || {
        let chapter = repeated("a", 150_000);
        place(&chapter, "new", &anchor, &text)
    });
    assert_eq!(
        placed,
        Some(Placement::Found(100..50_100)),
        "place took more than 10 s on a long highlight"
    );
}

#[test]
fn fuzz_make_anchor_with_an_end_at_the_limit_does_not_panic() {
    let chapter = repeated("word ", 10);
    let result = catch_unwind(AssertUnwindSafe(|| {
        make_anchor("OEBPS/ch1.xhtml", &chapter, 0..usize::MAX, "aaaa")
    }));
    let anchor = result.expect("make_anchor panicked on a range that ends at usize::MAX");
    assert_eq!(anchor.after, "");
}
