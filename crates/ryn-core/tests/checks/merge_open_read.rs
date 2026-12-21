//! After a merge of duplicates, the read that the kept book has open stays its current
//! read: a new rating does not overwrite the rating of an earlier read, and "Read" closes
//! the open read with its start date (`docs/features.md` row 2, `docs/library/health.md`,
//! "Merge", "Reads").

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::health::BookMerge;
use ryn_api::{BookId, LibraryId, ReadOutcome, ReadingStatus};
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

/// A text of `count` words that does not repeat in runs.
fn prose(seed: u64, count: usize) -> Vec<String> {
    const WORDS: [&str; 24] = [
        "river", "lamp", "stone", "quiet", "window", "harbour", "letter", "winter", "garden",
        "violin", "orchard", "silver", "candle", "meadow", "anchor", "thread", "mirror", "lantern",
        "valley", "feather", "copper", "willow", "ember", "compass",
    ];
    let mut state = seed;
    let words: Vec<&str> = (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            WORDS[(state >> 33) as usize % WORDS.len()]
        })
        .collect();
    words.chunks(100).map(|c| c.join(" ")).collect()
}

fn spec(title: &str, author: &str, seed: u64) -> BookSpec {
    let mut spec = BookSpec::new(title, author);
    let body = prose(seed, 6_000);
    spec.chapters = body.chunks(10).map(<[String]>::to_vec).collect();
    spec
}

fn added(env: &Env, lib: &LibraryId, name: &str, spec: &BookSpec) -> BookId {
    let path = env.file(name, &books::epub(spec));
    let report = env.core.add_books(lib, &[path]).unwrap();
    assert!(report.review.is_empty(), "{report:?}");
    report.added[0]
}

#[test]
fn after_a_merge_the_open_read_of_the_kept_book_stays_its_current_read() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let kept = added(
        &env,
        &lib,
        "kept.epub",
        &spec("Persuasion", "Jane Austen", 21),
    );
    let other = added(
        &env,
        &lib,
        "other.epub",
        &spec("Northanger Abbey", "Catherine Morland", 22),
    );

    // The other edition was read and rated 4 stars long ago.
    env.core
        .set_status(&lib, other, Some(ReadingStatus::Read))
        .unwrap();
    env.core.set_rating(&lib, other, Some(8)).unwrap();
    let old_read = env.core.book(&lib, other).unwrap().reads[0].clone();
    assert_eq!(old_read.rating, Some(8));

    // The reader reads the kept edition now.
    env.core
        .set_status(&lib, kept, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    let open = env.core.book(&lib, kept).unwrap().reads[0].clone();
    assert_eq!(open.outcome, ReadOutcome::InProgress);
    assert!(open.started.is_some());

    env.core
        .merge_duplicates(
            &lib,
            &BookMerge {
                keep: kept,
                others: vec![other],
                files: Vec::new(),
            },
        )
        .unwrap();

    // During the new read, a new rating waits for the end of that read: the earlier
    // read keeps its rating (`docs/features.md` row 2).
    env.core.set_rating(&lib, kept, Some(4)).unwrap();
    let reads = env.core.book(&lib, kept).unwrap().reads;
    let earlier = reads
        .iter()
        .find(|r| r.finished == old_read.finished && r.started == old_read.started)
        .expect("the merge copies the earlier read");
    assert_eq!(
        earlier.rating,
        Some(8),
        "bug: a rating given during the current read overwrites the rating of the earlier \
         read that the merge copied, because that read now has the highest number"
    );

    // Finishing the book closes the open read, with its start date.
    env.core
        .set_status(&lib, kept, Some(ReadingStatus::Read))
        .unwrap();
    let reads = env.core.book(&lib, kept).unwrap().reads;
    assert_eq!(
        reads.len(),
        2,
        "bug: \"Read\" records a third read without a start date: {reads:?}"
    );
    let current = reads
        .iter()
        .find(|r| r.started == open.started)
        .expect("the open read stays");
    assert_eq!(
        current.outcome,
        ReadOutcome::Finished,
        "bug: the read that was open at the merge stays in progress for ever: {reads:?}"
    );
}
