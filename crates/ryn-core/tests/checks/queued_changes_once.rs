//! A change of the offline queue of another Mac that goes again after its answer was lost
//! changes nothing: the server keeps the mark of the last queued change that it applied
//! for each Mac. Each kind of queued change keeps what the iMac changed between the two sends.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{
    Annotation, BookId, HighlightChange, HighlightColor, LibraryId, NewHighlight, Queued,
    ReadingPosition, ReadingStatus, Timestamp,
};
use ryn_core::Core;
use ryn_core::reading_time::SessionOwner;

use ryn_store::StepClock;
use support::{Env, START};

const PIRANESI: BookId = BookId(7);

fn macbook() -> SessionOwner {
    SessionOwner::Mac("macbook".to_owned())
}

/// The MacBook sends `change` with `mark`, the iMac makes a change (`meanwhile`), and the
/// MacBook sends `change` again with the same mark: the answer of the first send was lost.
fn sent_twice(core: &Core, mark: &str, change: &Queued, meanwhile: impl FnOnce()) {
    core.send_queued_for(&macbook(), mark, change)
        .expect("the first send");
    meanwhile();
    core.send_queued_for(&macbook(), mark, change)
        .expect("the send again");
}

fn place(core: &Core, lib: &LibraryId, chapter: usize, offset: u32) -> ReadingPosition {
    let reader = core.open_reader(lib, PIRANESI).expect("the reader");
    core.close_reader(lib, PIRANESI).expect("the close");
    let index = chapter.min(reader.chapters.len() - 1);
    ReadingPosition {
        chapter: reader.chapters[index].clone(),
        offset,
    }
}

fn highlight(core: &Core, lib: &LibraryId, note: &str) -> Annotation {
    core.create_highlight(
        lib,
        PIRANESI,
        &NewHighlight {
            chapter: 0,
            start: 0,
            end: 20,
            color: HighlightColor::Yellow,
            note: Some(note.to_owned()),
        },
    )
    .expect("a highlight")
}

fn note_of(core: &Core, lib: &LibraryId, id: &str) -> Option<Option<String>> {
    core.book(lib, PIRANESI)
        .expect("the book")
        .annotations
        .into_iter()
        .find(|a| a.id == id)
        .map(|a| a.note)
}

#[test]
fn a_page_turn_that_goes_again_keeps_the_place_of_the_other_mac() {
    let env = Env::new();
    let lib = env.imported();
    let core = &env.core;
    let early = place(core, &lib, 0, 10);
    let far = place(core, &lib, 99, 10);
    let change = Queued::Position {
        library: lib.clone(),
        book: PIRANESI,
        position: early,
        at: None,
    };
    sent_twice(core, "page", &change, || {
        core.set_reading_position(&lib, PIRANESI, &far).unwrap();
    });
    assert_eq!(core.open_position(&lib, PIRANESI).unwrap(), Some(far));
}

/// A page turn that the MacBook queued offline holds its time. The iMac read further
/// since: the server keeps the newer place of the iMac, and its progress. A page turn that
/// is newer than the place of the server moves it, and the server keeps the time of the
/// page turn. A page turn without a time, as the client sends it online, moves the place.
#[test]
fn a_queued_page_turn_keeps_a_newer_place_of_the_server() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported();
    let core = &env.core;
    let early = place(core, &lib, 0, 10);
    let far = place(core, &lib, 99, 10);
    let middle = place(core, &lib, 0, 400);
    core.set_reading_position(&lib, PIRANESI, &far).unwrap();
    let percent = core.book(&lib, PIRANESI).unwrap().row.percent_read;
    let turn = |position: &ReadingPosition, at| Queued::Position {
        library: lib.clone(),
        book: PIRANESI,
        position: position.clone(),
        at,
    };

    let before = Timestamp(START - 3_600_000);
    core.send_queued_for(&macbook(), "old", &turn(&early, Some(before)))
        .unwrap();
    assert_eq!(
        core.open_position(&lib, PIRANESI).unwrap(),
        Some(far.clone())
    );
    assert_eq!(core.book(&lib, PIRANESI).unwrap().row.percent_read, percent);

    clock.advance(3_600);
    let after = Timestamp(START + 1_800_000);
    core.send_queued_for(&macbook(), "new", &turn(&middle, Some(after)))
        .unwrap();
    assert_eq!(core.open_position(&lib, PIRANESI).unwrap(), Some(middle));
    assert_eq!(
        core.book(&lib, PIRANESI).unwrap().row.last_read,
        Some(after)
    );

    core.send_queued_for(&macbook(), "undated", &turn(&early, None))
        .unwrap();
    assert_eq!(core.open_position(&lib, PIRANESI).unwrap(), Some(early));
}

/// A progress that the MacBook queued offline holds its time: the server keeps a newer
/// progress of the iMac.
#[test]
fn a_queued_progress_keeps_a_newer_progress_of_the_server() {
    let env = Env::new();
    let lib = env.imported();
    let core = &env.core;
    core.record_progress(&lib, PIRANESI, 70.0).unwrap();
    let progress = |percent, at| Queued::Progress {
        library: lib.clone(),
        book: PIRANESI,
        percent,
        at,
    };
    let before = Timestamp(START - 3_600_000);
    core.send_queued_for(&macbook(), "old", &progress(20.0, Some(before)))
        .unwrap();
    assert_eq!(
        core.book(&lib, PIRANESI).unwrap().row.percent_read,
        Some(70.0)
    );
    let after = Timestamp(START + 3_600_000);
    core.send_queued_for(&macbook(), "new", &progress(80.0, Some(after)))
        .unwrap();
    assert_eq!(
        core.book(&lib, PIRANESI).unwrap().row.percent_read,
        Some(80.0)
    );
}

/// A status that the MacBook queued at `at`.
fn status_at(lib: &LibraryId, status: ReadingStatus, at: i64) -> Queued {
    Queued::Status {
        library: lib.clone(),
        book: PIRANESI,
        status: Some(status),
        at: Some(Timestamp(at)),
    }
}

/// The user sets a status on the MacBook offline, and then reads pages there. The iMac gets
/// both hours later: the page turn came after the status, so its place and its progress
/// stay. The status holds for a finished book that starts again at 0 %, and for a book that
/// the user finished by hand.
#[test]
fn the_pages_read_offline_after_a_queued_status_keep_their_place() {
    for (before, queued) in [
        (ReadingStatus::Read, ReadingStatus::CurrentlyReading),
        (ReadingStatus::CurrentlyReading, ReadingStatus::Read),
    ] {
        let clock = StepClock::at(START, 1);
        let env = Env::with_clock(clock.clone());
        let lib = env.imported();
        let core = &env.core;
        let read_to = place(core, &lib, 0, 400);
        core.record_progress(&lib, PIRANESI, 50.0).unwrap();
        core.set_status(&lib, PIRANESI, Some(before)).unwrap();

        clock.advance(5 * 3_600);
        let changed = START + 2 * 3_600_000;
        core.send_queued_for(&macbook(), "status", &status_at(&lib, queued, changed))
            .unwrap();
        let turned = Timestamp(START + 3 * 3_600_000);
        let turn = Queued::Position {
            library: lib.clone(),
            book: PIRANESI,
            position: read_to.clone(),
            at: Some(turned),
        };
        core.send_queued_for(&macbook(), "page", &turn).unwrap();

        assert_eq!(
            core.open_position(&lib, PIRANESI).unwrap(),
            Some(read_to),
            "the place after {queued:?}"
        );
        let row = core.book(&lib, PIRANESI).unwrap().row;
        assert_eq!(row.status, Some(queued));
        assert_eq!(row.last_read, Some(turned), "{queued:?}");
        assert!(
            row.percent_read.is_some_and(|p| p > 0.0 && p < 100.0),
            "{:?} after {queued:?}",
            row.percent_read
        );
    }
}

/// The iMac read on after the user finished the book on the MacBook offline: the status
/// goes in, and the newer progress of the iMac stays.
#[test]
fn a_queued_status_keeps_a_newer_progress_of_the_server() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported();
    let core = &env.core;
    clock.advance(5 * 3_600);
    core.record_progress(&lib, PIRANESI, 60.0).unwrap();
    core.set_status(&lib, PIRANESI, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    let changed = START + 2 * 3_600_000;
    let finished = status_at(&lib, ReadingStatus::Read, changed);
    core.send_queued_for(&macbook(), "status", &finished)
        .unwrap();
    let row = core.book(&lib, PIRANESI).unwrap().row;
    assert_eq!(row.status, Some(ReadingStatus::Read));
    assert_eq!(row.percent_read, Some(60.0));
}

/// The dates of a read are those of the changes on the MacBook, not of the send. A read
/// that the iMac started after the MacBook finished the book does not end before its start.
#[test]
fn a_queued_status_dates_the_read_with_the_time_of_the_change() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported();
    let core = &env.core;
    let last_read = || {
        let reads = core.book(&lib, PIRANESI).unwrap().reads;
        reads.into_iter().max_by_key(|r| r.number).expect("a read")
    };
    core.set_status(&lib, PIRANESI, Some(ReadingStatus::Read))
        .unwrap();
    clock.advance(5 * 3_600);
    let started = START + 2 * 3_600_000;
    let start = status_at(&lib, ReadingStatus::CurrentlyReading, started);
    core.send_queued_for(&macbook(), "start", &start).unwrap();
    assert_eq!(last_read().started, Some(Timestamp(started)));
    let end = status_at(&lib, ReadingStatus::Read, started - 3_600_000);
    core.send_queued_for(&macbook(), "end", &end).unwrap();
    assert_eq!(last_read().finished, Some(Timestamp(started)));
}

#[test]
fn a_progress_and_a_status_that_go_again_keep_those_of_the_other_mac() {
    let env = Env::new();
    let lib = env.imported();
    let core = &env.core;
    let progress = Queued::Progress {
        library: lib.clone(),
        book: PIRANESI,
        percent: 20.0,
        at: None,
    };
    sent_twice(core, "progress", &progress, || {
        core.record_progress(&lib, PIRANESI, 70.0).unwrap();
    });
    assert_eq!(
        core.book(&lib, PIRANESI).unwrap().row.percent_read,
        Some(70.0)
    );
    let status = Queued::Status {
        library: lib.clone(),
        book: PIRANESI,
        status: Some(ReadingStatus::CurrentlyReading),
        at: None,
    };
    sent_twice(core, "status", &status, || {
        core.set_status(&lib, PIRANESI, Some(ReadingStatus::Read))
            .unwrap();
    });
    assert_eq!(
        core.book(&lib, PIRANESI).unwrap().row.status,
        Some(ReadingStatus::Read)
    );
}

#[test]
fn a_highlight_change_and_a_delete_that_go_again_keep_the_highlight_of_the_other_mac() {
    let env = Env::new();
    let lib = env.imported();
    let core = &env.core;

    // A new highlight of the MacBook that the iMac deleted since stays deleted.
    let made = highlight(core, &lib, "From the train.");
    core.delete_highlight(&lib, PIRANESI, &made.id).unwrap();
    let new = Queued::Highlight {
        library: lib.clone(),
        book: PIRANESI,
        local_id: made.id.clone(),
        highlight: NewHighlight {
            chapter: 0,
            start: 0,
            end: 20,
            color: HighlightColor::Yellow,
            note: None,
        },
        annotation: Box::new(made.clone()),
    };
    sent_twice(core, "new", &new, || {
        core.delete_highlight(&lib, PIRANESI, &made.id).unwrap();
    });
    assert_eq!(
        note_of(core, &lib, &made.id),
        None,
        "the highlight came back"
    );

    // A change of the note keeps the note that the iMac wrote since.
    let other = highlight(core, &lib, "First thoughts.");
    let update = Queued::Update {
        library: lib.clone(),
        book: PIRANESI,
        id: other.id.clone(),
        change: HighlightChange::note(Some("Written on the train.".into())),
    };
    sent_twice(core, "update", &update, || {
        core.update_highlight(
            &lib,
            PIRANESI,
            &other.id,
            &HighlightChange::note(Some("Finished on the iMac.".into())),
        )
        .unwrap();
    });
    assert_eq!(
        note_of(core, &lib, &other.id),
        Some(Some("Finished on the iMac.".to_owned()))
    );

    // A delete keeps the highlight that the iMac put back since (Undo).
    let delete = Queued::Delete {
        library: lib.clone(),
        book: PIRANESI,
        id: other.id.clone(),
    };
    let kept = core
        .book(&lib, PIRANESI)
        .unwrap()
        .annotations
        .into_iter()
        .find(|a| a.id == other.id)
        .unwrap();
    sent_twice(core, "delete", &delete, || {
        core.restore_highlight(&lib, PIRANESI, &kept).unwrap();
    });
    assert!(
        note_of(core, &lib, &other.id).is_some(),
        "the highlight is gone"
    );
}

#[test]
fn a_bookmark_and_its_removal_that_go_again_keep_what_the_other_mac_did() {
    let env = Env::new();
    let lib = env.imported();
    let core = &env.core;
    let at = place(core, &lib, 0, 40);
    let made = core.add_bookmark(&lib, PIRANESI, &at).unwrap();
    let put = Queued::Bookmark {
        library: lib.clone(),
        book: PIRANESI,
        bookmark: made.clone(),
    };
    sent_twice(core, "put", &put, || {
        core.remove_bookmark(&lib, PIRANESI, &made.id).unwrap();
    });
    assert!(
        core.book(&lib, PIRANESI).unwrap().bookmarks.is_empty(),
        "the bookmark came back"
    );
    let removed = Queued::BookmarkRemoved {
        library: lib.clone(),
        book: PIRANESI,
        id: made.id.clone(),
    };
    sent_twice(core, "removed", &removed, || {
        core.put_bookmark(&lib, PIRANESI, &made).unwrap();
    });
    assert_eq!(core.book(&lib, PIRANESI).unwrap().bookmarks, [made]);
}

#[test]
fn a_word_that_goes_again_stays_out_of_my_words_after_its_removal() {
    let env = Env::new();
    let lib = env.imported();
    let core = &env.core;
    let word = Queued::Word {
        term: "forlornness".to_owned(),
        library: lib.clone(),
        book: PIRANESI,
    };
    sent_twice(core, "word", &word, || {
        core.remove_words(&["forlornness".to_owned()]).unwrap();
    });
    assert_eq!(
        core.words_saved(&["forlornness".to_owned()]).unwrap(),
        [false]
    );
}

#[test]
fn the_mark_belongs_to_one_mac_and_stays_after_a_restart() {
    let mut env = Env::new();
    let lib = env.imported();
    let progress = |percent| Queued::Progress {
        library: lib.clone(),
        book: PIRANESI,
        percent,
        at: None,
    };
    env.core
        .send_queued_for(&macbook(), "m", &progress(20.0))
        .unwrap();
    env.core.record_progress(&lib, PIRANESI, 70.0).unwrap();
    env.restart();
    let percent = |env: &Env| env.core.book(&lib, PIRANESI).unwrap().row.percent_read;

    // The MacBook sends the change again after a restart of the server: nothing changes.
    env.core
        .send_queued_for(&macbook(), "m", &progress(20.0))
        .unwrap();
    assert_eq!(percent(&env), Some(70.0));

    // Another Mac, or the next change of the MacBook, applies.
    env.core
        .send_queued_for(&SessionOwner::Mac("air".to_owned()), "m", &progress(30.0))
        .unwrap();
    assert_eq!(percent(&env), Some(30.0));
    env.core
        .send_queued_for(&macbook(), "n", &progress(40.0))
        .unwrap();
    assert_eq!(percent(&env), Some(40.0));
}
