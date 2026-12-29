use crate::support::Env;
use crate::support::copies::paragraphs;
use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, ReadOutcome, ReadRecord, ReadingStatus};

fn two_books(env: &Env) -> (LibraryId, BookId, BookId) {
    let lib = env.home_library();
    let kept = env.added_text(&lib, "Persuasion", &paragraphs("lighthouse", 1), 1);
    let other = env.added_text(&lib, "Emma", &paragraphs("mountain hut", 1), 1);
    (lib, kept, other)
}

#[test]
fn after_a_merge_the_open_read_of_the_kept_book_stays_its_current_read() {
    let env = Env::new();
    let (lib, kept, other) = two_books(&env);

    env.core
        .set_status(&lib, other, Some(ReadingStatus::Read))
        .unwrap();
    env.core.set_rating(&lib, other, Some(8)).unwrap();
    let old_read = env.core.book(&lib, other).unwrap().reads[0].clone();
    assert_eq!(old_read.rating, Some(8));

    env.core
        .set_status(&lib, kept, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    let open = env.core.book(&lib, kept).unwrap().reads[0].clone();
    assert_eq!(open.outcome, ReadOutcome::InProgress);
    assert!(open.started.is_some());

    env.merge(&lib, kept, other, None);

    env.core.set_rating(&lib, kept, Some(4)).unwrap();
    let reads = env.core.book(&lib, kept).unwrap().reads;
    let earlier = reads
        .iter()
        .find(|r| r.finished == old_read.finished && r.started == old_read.started)
        .expect("the merge copies the earlier read");
    assert_eq!(
        earlier.rating,
        Some(8),
        "the earlier read keeps its rating, and the new one goes to the current read: {reads:?}"
    );

    env.core
        .set_status(&lib, kept, Some(ReadingStatus::Read))
        .unwrap();
    let reads = env.core.book(&lib, kept).unwrap().reads;
    assert_eq!(
        reads.len(),
        2,
        "\"Read\" finishes the open read and makes no third one: {reads:?}"
    );
    let current = reads
        .iter()
        .find(|r| r.started == open.started)
        .expect("the open read stays");
    assert_eq!(
        current.outcome,
        ReadOutcome::Finished,
        "the read that was open at the merge is finished: {reads:?}"
    );
}

fn open_reads(reads: &[ReadRecord]) -> usize {
    let open = |r: &&ReadRecord| r.outcome == ReadOutcome::InProgress;
    reads.iter().filter(open).count()
}

fn combine_rate_and_read_again(
    env: &Env,
    lib: &LibraryId,
    kept: BookId,
    other: BookId,
) -> Vec<ReadRecord> {
    let set = |status| env.core.set_status(lib, kept, Some(status)).unwrap();
    let reads = || env.core.book(lib, kept).unwrap().reads;
    let had = reads().len();
    let plan = env.core.merge_plan(lib, kept, &[other]).unwrap();
    env.merge(lib, kept, other, None);
    let merged = reads();
    assert_eq!(merged.len(), had + plan.reads as usize, "the sheet says it");

    set(ReadingStatus::Read);
    env.core.set_rating(lib, kept, Some(16)).unwrap();
    let finished = reads();
    assert_eq!(open_reads(&finished), 0, "{finished:?}");
    let last = finished.iter().max_by_key(|r| r.finished).unwrap();
    assert_eq!(last.rating, Some(16), "{finished:?}");

    set(ReadingStatus::CurrentlyReading);
    let again = reads();
    assert_eq!(again.len(), finished.len() + 1, "{again:?}");
    assert_eq!(open_reads(&again), 1, "{again:?}");
    let new = again.iter().max_by_key(|r| r.number).unwrap();
    assert!(new.started > last.finished, "{again:?}");
    merged
}

#[test]
fn a_merge_of_two_books_in_progress_leaves_one_read_with_the_earlier_start() {
    for other_first in [false, true] {
        let env = Env::new();
        let (lib, kept, other) = two_books(&env);
        let order = if other_first {
            [other, kept]
        } else {
            [kept, other]
        };
        for book in order {
            env.core
                .set_status(&lib, book, Some(ReadingStatus::CurrentlyReading))
                .unwrap();
        }
        let first = env.core.book(&lib, order[0]).unwrap().reads[0].started;
        let merged = combine_rate_and_read_again(&env, &lib, kept, other);
        assert_eq!(open_reads(&merged), 1, "{merged:?}");
        assert_eq!(merged[0].started, first);
    }
}

#[test]
fn a_finished_book_gets_no_read_in_progress_from_a_merge() {
    let env = Env::new();
    let (lib, kept, other) = two_books(&env);
    env.core
        .set_status(&lib, other, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    env.core
        .set_status(&lib, kept, Some(ReadingStatus::Read))
        .unwrap();
    combine_rate_and_read_again(&env, &lib, kept, other);
}
