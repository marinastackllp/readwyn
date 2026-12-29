use ryn_api::calls::*;
use ryn_api::{
    Annotation, BookId, HighlightChange, HighlightColor, LibraryId, NewHighlight, Queued,
    ReadingPosition, ReadingStatus, Timestamp,
};
use ryn_core::Core;
use ryn_core::reading_time::SessionOwner;

use crate::support::{Env, START};
use ryn_store::StepClock;

const PIRANESI: BookId = BookId(7);

fn macbook() -> SessionOwner {
    SessionOwner::Mac("macbook".to_owned())
}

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
    let lib = env.imported_books(&[PIRANESI]);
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

#[test]
fn a_queued_page_turn_keeps_a_newer_place_of_the_server() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported_books(&[PIRANESI]);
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

#[test]
fn a_queued_progress_keeps_a_newer_progress_of_the_server() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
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

fn status_at(lib: &LibraryId, status: ReadingStatus, at: i64) -> Queued {
    Queued::Status {
        library: lib.clone(),
        book: PIRANESI,
        status: Some(status),
        at: Some(Timestamp(at)),
    }
}

#[test]
fn the_pages_read_offline_after_a_queued_status_keep_their_place() {
    for (before, queued) in [
        (ReadingStatus::Read, ReadingStatus::CurrentlyReading),
        (ReadingStatus::CurrentlyReading, ReadingStatus::Read),
    ] {
        let clock = StepClock::at(START, 1);
        let env = Env::with_clock(clock.clone());
        let lib = env.imported_books(&[PIRANESI]);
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

#[test]
fn a_queued_status_keeps_a_newer_progress_of_the_server() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported_books(&[PIRANESI]);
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

#[test]
fn a_queued_status_dates_the_read_with_the_time_of_the_change() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported_books(&[PIRANESI]);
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
    let lib = env.imported_books(&[PIRANESI]);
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
    let lib = env.imported_books(&[PIRANESI]);
    let core = &env.core;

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

    let other = highlight(core, &lib, "First thoughts.");
    let update = Queued::Update {
        library: lib.clone(),
        book: PIRANESI,
        id: other.id.clone(),
        change: HighlightChange::note(Some("Written on the train.".into()))
            .over(Some("First thoughts.")),
    };
    sent_twice(core, "update", &update, || {
        core.update_highlight(
            &lib,
            PIRANESI,
            &other.id,
            &HighlightChange::note(Some("Finished on the iMac.".into()))
                .over(Some("Written on the train.")),
        )
        .unwrap();
    });
    assert_eq!(
        note_of(core, &lib, &other.id),
        Some(Some("Finished on the iMac.".to_owned()))
    );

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
    let lib = env.imported_books(&[PIRANESI]);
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
    let lib = env.imported_books(&[PIRANESI]);
    let core = &env.core;
    let word = Queued::Word {
        term: "forlornness".to_owned(),
        library: lib.clone(),
        book: PIRANESI,
        at: None,
    };
    sent_twice(core, "word", &word, || {
        core.remove_words(&["forlornness".to_owned()]).unwrap();
    });
    assert_eq!(
        core.words_saved(&["forlornness".to_owned()]).unwrap(),
        [false]
    );
}

fn progress(lib: &LibraryId, percent: f32) -> Queued {
    Queued::Progress {
        library: lib.clone(),
        book: PIRANESI,
        percent,
        at: None,
    }
}

fn percent(core: &Core, lib: &LibraryId) -> Option<f32> {
    core.book(lib, PIRANESI).unwrap().row.percent_read
}

fn the_file_of_the_marks(env: &Env) -> std::path::PathBuf {
    let mut files = std::fs::read_dir(env.paths.queue_marks_folder()).unwrap();
    let file = files.next().expect("one Mac sent a change").unwrap().path();
    assert!(files.next().is_none());
    file
}

#[test]
fn a_change_after_a_mark_that_a_crash_cut_is_not_made_twice() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let core = &env.core;
    let send = |mark, value| core.send_queued_for(&macbook(), mark, &progress(&lib, value));
    send("first", 10.0).unwrap();
    let file = the_file_of_the_marks(&env);
    std::fs::write(&file, "first\nsec").unwrap();

    for mark in ["third", "fourth"] {
        send(mark, 30.0).unwrap();
        core.record_progress(&lib, PIRANESI, 70.0).unwrap();
    }
    for mark in ["first", "third", "fourth"] {
        send(mark, 30.0).unwrap();
        assert_eq!(percent(core, &lib), Some(70.0), "{mark} went again");
    }
}

#[test]
fn a_change_waits_while_the_marks_do_not_read() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let core = &env.core;
    let send = |mark, value| core.send_queued_for(&macbook(), mark, &progress(&lib, value));
    send("first", 30.0).unwrap();
    core.record_progress(&lib, PIRANESI, 70.0).unwrap();
    let file = the_file_of_the_marks(&env);
    let away = file.with_extension("away");
    std::fs::rename(&file, &away).unwrap();
    std::fs::create_dir(&file).unwrap();

    send("first", 30.0).unwrap_err();
    assert_eq!(percent(core, &lib), Some(70.0));

    std::fs::remove_dir(&file).unwrap();
    std::fs::rename(&away, &file).unwrap();
    send("first", 30.0).unwrap();
    assert_eq!(percent(core, &lib), Some(70.0));
}

#[test]
fn the_marks_stay_few_and_the_last_64_changes_are_not_made_twice() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let core = &env.core;
    let send = |mark: &str, value| core.send_queued_for(&macbook(), mark, &progress(&lib, value));
    send("first", 10.0).unwrap();
    let file = the_file_of_the_marks(&env);
    let old: Vec<String> = (0..5_000).map(|n| format!("old-{n}")).collect();
    std::fs::write(&file, old.join("\n") + "\n").unwrap();

    send("new", 70.0).unwrap();
    let kept = std::fs::read_to_string(&file).unwrap().lines().count();
    assert!(kept < 2_000, "{kept} marks stay for ever");
    for mark in ["old-4937", "old-4999", "new"] {
        send(mark, 30.0).unwrap();
        assert_eq!(percent(core, &lib), Some(70.0), "{mark} went again");
    }
}

#[test]
fn the_mark_belongs_to_one_mac_and_stays_after_a_restart() {
    let mut env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    env.core
        .send_queued_for(&macbook(), "m", &progress(&lib, 20.0))
        .unwrap();
    env.core.record_progress(&lib, PIRANESI, 70.0).unwrap();
    env.restart();

    env.core
        .send_queued_for(&macbook(), "m", &progress(&lib, 20.0))
        .unwrap();
    assert_eq!(percent(&env.core, &lib), Some(70.0));

    env.core
        .send_queued_for(
            &SessionOwner::Mac("air".to_owned()),
            "m",
            &progress(&lib, 30.0),
        )
        .unwrap();
    assert_eq!(percent(&env.core, &lib), Some(30.0));
    env.core
        .send_queued_for(&macbook(), "n", &progress(&lib, 40.0))
        .unwrap();
    assert_eq!(percent(&env.core, &lib), Some(40.0));
}

#[test]
fn a_note_that_the_user_did_not_see_stays_above_a_later_save() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let core = &env.core;
    let made = highlight(core, &lib, "First thoughts.");
    let shown = Some("First thoughts.");
    let over = |note: &str| HighlightChange::note(Some(note.into())).over(shown);
    let changed = core.update_highlight(&lib, PIRANESI, &made.id, &over("On the iMac."));
    assert_eq!(changed.unwrap().before.as_deref(), shown);

    let update = Queued::Update {
        library: lib.clone(),
        book: PIRANESI,
        id: made.id.clone(),
        change: over("On the train."),
    };
    let changed = core.send_queued_for(&macbook(), "update", &update).unwrap();
    assert_eq!(changed.before.as_deref(), Some("On the iMac."));
    let both = Some(Some("On the iMac.\n\nOn the train.".to_owned()));
    assert_eq!(note_of(core, &lib, &made.id), both);
    assert_eq!(Some(&changed.now), both.as_ref());
    let again = core.send_queued_for(&macbook(), "update", &update).unwrap();
    assert_eq!(
        again.before, changed.now,
        "the library has the change already"
    );
    assert_eq!(again.now, changed.now);
    assert_eq!(note_of(core, &lib, &made.id), both);

    // The user removes a note that is not the one of the library.
    let removal = HighlightChange::note(None).over(shown);
    core.update_highlight(&lib, PIRANESI, &made.id, &removal)
        .unwrap();
    assert_eq!(note_of(core, &lib, &made.id), both);
}
