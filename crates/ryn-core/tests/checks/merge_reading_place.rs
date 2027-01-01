use crate::support::Env;
use crate::support::copies::paragraphs;
use ryn_api::calls::*;
use ryn_api::health::{BookMerge, ReadingData};
use ryn_api::reading_place::share_at;
use ryn_api::{BookId, Format, LibraryId, ReadingPosition, ReadingStatus};

fn opened(env: &Env, lib: &LibraryId, book: BookId) -> (Option<ReadingPosition>, f32) {
    let reader = env.core.open_reader(lib, book).unwrap();
    env.core.close_reader(lib, book).unwrap();
    let percent = reader.position.as_ref().map_or(0.0, |place| {
        let chapter = reader.chapter_index(&place.chapter).unwrap() as u32;
        share_at(&reader.chapter_lengths, chapter, place.offset) * 100.0
    });
    (reader.position, percent)
}

fn two_books(env: &Env) -> (LibraryId, BookId, BookId) {
    let lib = env.home_library();
    let kept = env.added_text(&lib, "Persuasion", &paragraphs("lighthouse", 12), 3);
    let other = env.added_text(
        &lib,
        "Persuasion (1818)",
        &paragraphs("mountain hut", 12),
        3,
    );
    (lib, kept, other)
}

fn two_cuts(env: &Env) -> (LibraryId, BookId, BookId) {
    let lib = env.home_library();
    let text = paragraphs("lighthouse", 80);
    let kept = env.added_text(&lib, "Persuasion", &text, 8);
    let other = env.added_text(&lib, "Persuasion (1818)", &text, 2);
    (lib, kept, other)
}

#[test]
fn a_merge_keeps_the_reading_place_of_the_removed_book() {
    let env = Env::new();
    let (lib, kept, other) = two_books(&env);

    let place = env.read_to(&lib, other, 1, 100);
    let stored = env.core.open_reader(&lib, other).unwrap().position;
    env.core.close_reader(&lib, other).unwrap();
    assert_eq!(
        stored,
        Some(place.clone()),
        "the place of the other copy is stored"
    );
    let percent = env.core.book(&lib, other).unwrap().row.percent_read;

    env.merge(&lib, kept, other, Some((Format::Epub, other)));

    let detail = env.core.book(&lib, kept).unwrap();
    assert_eq!(
        detail.row.percent_read, percent,
        "the progress of the other copy came over"
    );
    let opened = env.core.open_reader(&lib, kept).unwrap();
    env.core.close_reader(&lib, kept).unwrap();
    assert_eq!(
        opened.position,
        Some(place),
        "the merge copies the progress of the removed book but not its \
         `reading_position_set`, so the kept book opens at its start and compaction \
         deletes the place for good"
    );
}

#[test]
fn a_look_at_the_first_page_of_the_kept_book_is_no_reading_place() {
    let env = Env::new();
    let (lib, kept, other) = two_books(&env);
    let place = env.read_to(&lib, other, 3, 100);
    env.read_to(&lib, kept, 0, 0);

    env.merge(&lib, kept, other, Some((Format::Epub, other)));

    assert_eq!(opened(&env, &lib, kept).0, Some(place));
}

#[test]
fn a_look_at_the_first_page_does_not_hide_the_progress_of_the_other_copy() {
    let env = Env::new();
    let (lib, kept, other) = two_books(&env);
    env.read_to(&lib, other, 3, 100);
    env.read_to(&lib, kept, 0, 0);

    env.merge(&lib, kept, other, Some((Format::Epub, kept)));

    let shown = env.core.book(&lib, kept).unwrap().row.percent_read.unwrap();
    let (_, percent) = opened(&env, &lib, kept);
    assert!(
        (percent - shown).abs() <= 1.0,
        "the book shows {shown} % and opens at {percent} %"
    );
}

#[test]
fn a_kept_book_at_0_percent_goes_on_where_the_other_copy_is() {
    for file_of_the_other in [false, true] {
        let env = Env::new();
        let (lib, kept, other) = two_books(&env);
        let row = |book| env.core.book(&lib, book).unwrap().row;
        let place = env.read_to(&lib, other, 2, 100);
        env.read_to(&lib, kept, 0, 5);
        assert_eq!(row(kept).percent_read, Some(0.0), "setup");
        let percent = row(other).percent_read.unwrap();
        assert!(percent >= 50.0, "setup: the other copy is at {percent} %");
        let last_read = row(kept).last_read;
        let plan = env.core.merge_plan(&lib, kept, &[other]).unwrap();
        assert!(plan.reading.contains(&ReadingData::Progress), "{plan:?}");

        let file = if file_of_the_other { other } else { kept };
        env.merge(&lib, kept, other, Some((Format::Epub, file)));

        assert_eq!(row(kept).percent_read, Some(percent));
        assert!(row(kept).last_read >= last_read, "the later day stays");
        let (position, at) = opened(&env, &lib, kept);
        if file_of_the_other {
            assert_eq!(position, Some(place));
        } else {
            assert!(
                (at - percent).abs() <= 1.0,
                "the book shows {percent} % and opens at {at} %"
            );
        }
    }
}

#[test]
fn a_kept_book_at_0_percent_gets_the_progress_of_a_finished_copy() {
    let env = Env::new();
    let (lib, kept, other) = two_books(&env);
    let core = &env.core;
    core.set_status(&lib, other, Some(ReadingStatus::Read))
        .unwrap();
    core.record_progress(&lib, kept, 0.0).unwrap();

    env.merge(&lib, kept, other, None);

    let row = core.book(&lib, kept).unwrap().row;
    assert_eq!(row.percent_read, Some(100.0));
}

#[test]
fn a_copy_at_0_percent_does_not_hide_a_copy_that_was_read_further() {
    let env = Env::new();
    let (lib, kept, other) = two_books(&env);
    let started = env.added_text(&lib, "Emma", &paragraphs("harbour wall", 12), 3);
    env.read_to(&lib, other, 2, 100);
    env.read_to(&lib, started, 0, 5);
    let percent = env.core.book(&lib, other).unwrap().row.percent_read;

    let merge = BookMerge {
        keep: kept,
        others: vec![started, other],
        files: vec![(Format::Epub, started)],
    };
    env.core.merge_duplicates(&lib, &merge).unwrap();

    let row = env.core.book(&lib, kept).unwrap().row;
    assert_eq!(row.percent_read, percent);
    let (_, at) = opened(&env, &lib, kept);
    let shown = percent.unwrap();
    assert!(
        (at - shown).abs() <= 1.0,
        "the book shows {shown} % and opens at {at} %"
    );
}

#[test]
fn another_copy_that_was_started_again_gives_way_to_a_copy_that_is_further() {
    let env = Env::new();
    let (lib, kept, other) = two_books(&env);
    let again = env.added_text(&lib, "Emma", &paragraphs("harbour wall", 12), 3);
    let percent = |book| env.core.book(&lib, book).unwrap().row.percent_read;
    for status in [ReadingStatus::Read, ReadingStatus::CurrentlyReading] {
        env.core.set_status(&lib, again, Some(status)).unwrap();
    }
    env.core.record_progress(&lib, kept, 0.0).unwrap();
    env.read_to(&lib, other, 2, 100);
    let further = percent(other);
    assert_eq!((percent(kept), percent(again)), (Some(0.0), Some(0.0)));
    let plan = env.core.merge_plan(&lib, kept, &[again]).unwrap();
    assert!(!plan.reading.contains(&ReadingData::Progress), "{plan:?}");

    let merge = BookMerge {
        keep: kept,
        others: vec![again, other],
        files: Vec::new(),
    };
    env.core.merge_duplicates(&lib, &merge).unwrap();

    assert_eq!(percent(kept), further);
}

#[test]
fn a_merge_of_three_copies_takes_the_progress_and_the_place_of_one_copy() {
    let env = Env::new();
    let (lib, kept, first) = two_books(&env);
    let second = env.added_text(&lib, "Emma", &paragraphs("harbour wall", 12), 3);
    env.read_to(&lib, first, 2, 100);
    env.read_to(&lib, second, 3, 100);
    let percent = |book| env.core.book(&lib, book).unwrap().row.percent_read;
    let of_first = percent(first).unwrap();
    assert!(percent(second).unwrap() > of_first + 10.0, "setup");

    let merge = BookMerge {
        keep: kept,
        others: vec![first, second],
        files: vec![(Format::Epub, second)],
    };
    env.core.merge_duplicates(&lib, &merge).unwrap();

    assert_eq!(percent(kept), Some(of_first));
    let (_, at) = opened(&env, &lib, kept);
    assert!(
        (at - of_first).abs() <= 1.0,
        "the book shows {of_first} % and opens at {at} %"
    );
}

#[test]
fn a_kept_book_with_a_progress_and_no_place_opens_at_its_own_progress() {
    let env = Env::new();
    let (lib, kept, other) = two_books(&env);
    env.core.record_progress(&lib, kept, 99.0).unwrap();
    env.read_to(&lib, other, 2, 100);

    env.merge(&lib, kept, other, Some((Format::Epub, other)));

    let shown = env.core.book(&lib, kept).unwrap().row.percent_read;
    assert_eq!(shown, Some(99.0));
    let (_, at) = opened(&env, &lib, kept);
    assert!(
        (at - 99.0).abs() <= 1.0,
        "the book shows 99 % and opens at {at} %"
    );
}

#[test]
fn a_kept_book_that_the_user_started_again_stays_at_0_percent() {
    use ReadingStatus::{CurrentlyReading, DidNotFinish, Read};
    let cases: [&[ReadingStatus]; 3] = [
        &[Read, CurrentlyReading],
        &[DidNotFinish, CurrentlyReading],
        // The page that opens after the finish starts the book again. The status stays "Read".
        &[Read],
    ];
    for statuses in cases {
        let env = Env::new();
        let (lib, kept, other) = two_books(&env);
        env.read_to(&lib, other, 2, 100);
        for status in statuses {
            env.core.set_status(&lib, kept, Some(*status)).unwrap();
        }
        env.read_to(&lib, kept, 0, 5);

        env.merge(&lib, kept, other, None);

        let row = env.core.book(&lib, kept).unwrap().row;
        assert_eq!(row.percent_read, Some(0.0), "{statuses:?}");
    }
}

#[test]
fn a_kept_book_that_the_user_stopped_at_0_percent_gives_way() {
    use ReadingStatus::{DidNotFinish, ToRead};
    let cases: [&[ReadingStatus]; 3] = [
        &[DidNotFinish],
        &[DidNotFinish, ToRead],
        &[DidNotFinish, ToRead, DidNotFinish],
    ];
    for statuses in cases {
        for file_of_the_other in [false, true] {
            let env = Env::new();
            let (lib, kept, other) = two_books(&env);
            let percent = |book| env.core.book(&lib, book).unwrap().row.percent_read;
            env.read_to(&lib, other, 2, 100);
            env.read_to(&lib, kept, 0, 5);
            for status in statuses {
                env.core.set_status(&lib, kept, Some(*status)).unwrap();
            }
            let further = percent(other).unwrap();
            assert_eq!(percent(kept), Some(0.0), "setup");
            let plan = env.core.merge_plan(&lib, kept, &[other]).unwrap();
            assert!(plan.reading.contains(&ReadingData::Progress), "{plan:?}");

            let file = if file_of_the_other { other } else { kept };
            env.merge(&lib, kept, other, Some((Format::Epub, file)));

            assert_eq!(percent(kept), Some(further), "{statuses:?}");
            let (_, at) = opened(&env, &lib, kept);
            assert!(
                (at - further).abs() <= 1.0,
                "the book shows {further} % and opens at {at} %"
            );
        }
    }
}

#[test]
fn the_place_of_a_replaced_file_is_not_used_in_the_new_file() {
    let env = Env::new();
    let (lib, kept, other) = two_cuts(&env);
    env.read_to(&lib, kept, 8, 550);

    env.merge(&lib, kept, other, Some((Format::Epub, other)));

    let shown = env.core.book(&lib, kept).unwrap().row.percent_read.unwrap();
    assert!(shown > 80.0, "setup: the kept book was read to {shown} %");
    let (_, percent) = opened(&env, &lib, kept);
    assert!(
        (percent - shown).abs() <= 1.0,
        "the book shows {shown} % and opens at {percent} %"
    );
}

#[test]
fn the_kept_book_stays_at_its_progress_in_the_file_of_a_copy_that_was_read_less() {
    let env = Env::new();
    let (lib, kept, other) = two_cuts(&env);
    env.read_to(&lib, kept, 8, 550);
    env.read_to(&lib, other, 4, 100);

    env.merge(&lib, kept, other, Some((Format::Epub, other)));

    let shown = env.core.book(&lib, kept).unwrap().row.percent_read.unwrap();
    assert!(shown > 80.0, "the kept book keeps its progress: {shown} %");
    let (_, percent) = opened(&env, &lib, kept);
    assert!(
        (percent - shown).abs() <= 1.0,
        "the book shows {shown} % and opens at {percent} %"
    );
}

#[test]
fn the_kept_book_takes_the_place_of_the_copy_whose_file_it_gets_at_the_same_progress() {
    let env = Env::new();
    let (lib, kept, other) = two_cuts(&env);
    let place = env.read_to(&lib, other, 32, 30);
    env.read_to(&lib, kept, 8, 30);
    let progress = |book| env.core.book(&lib, book).unwrap().row.percent_read;
    assert_eq!(progress(kept), progress(other), "setup: one progress");

    env.merge(&lib, kept, other, Some((Format::Epub, other)));

    assert_eq!(opened(&env, &lib, kept).0, Some(place));
}

#[test]
fn a_merge_keeps_the_picture_of_the_place_and_of_a_bookmark() {
    let env = Env::new();
    let (lib, kept, other) = two_books(&env);
    let at_a_picture = ReadingPosition {
        block: 3,
        ..env.read_to(&lib, other, 1, 100)
    };
    let core = &env.core;
    core.set_reading_position(&lib, other, &at_a_picture)
        .unwrap();
    let mark = core.add_bookmark(&lib, other, &at_a_picture).unwrap();

    env.merge(&lib, kept, other, Some((Format::Epub, other)));

    assert_eq!(opened(&env, &lib, kept).0, Some(at_a_picture));
    let bookmarks = env.core.book(&lib, kept).unwrap().bookmarks;
    assert_eq!(bookmarks, [mark]);
}
