//! The time of a session whose write at the close failed: the next write of the time of
//! the book saves it.

use super::*;

use ryn_reading::reading_time::doors;
use ryn_store::StepClock;
use std::sync::Arc;

#[test]
fn a_failed_write_at_the_close_keeps_the_time_for_the_next_write_of_the_book() {
    use ryn_api::calls::*;
    let dir = tempfile::tempdir().unwrap();
    let paths = crate::config::Paths::for_home(&dir.path().join("home"));
    let clock = StepClock::at(1_800_000_000_000, 0);
    let core = Core::new(
        paths,
        crate::Services {
            clock: clock.clone(),
            secrets: Arc::new(crate::MemorySecrets::default()),
            http: Arc::new(ryn_http::FakeHttp::new()),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap();
    core.ensure_a_library().unwrap();
    let library = core.libraries().unwrap()[0].id.clone();
    let file = dir.path().join("Piranesi.epub");
    let spec = ryn_fixtures::books::BookSpec::new("Piranesi", "Susanna Clarke");
    std::fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
    let book = core.add_books(&library, &[file]).unwrap().added[0];
    let time_read = || {
        core.book(&library, book)
            .unwrap()
            .time_spent_seconds
            .unwrap_or(0)
    };
    let before = time_read();
    let owner = SessionOwner::ThisMac;
    let reader = core.open_reader_for(&owner, &library, book, false).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 5,
    };
    clock.advance(60);
    core.set_reading_position_for(&owner, &library, book, &position)
        .unwrap();
    clock.advance(30);

    // The library folder goes away during the close: the write of the time fails.
    let folder = core.library(&library).unwrap().data_folder;
    let away = dir.path().join("away");
    core.stores.lock().remove(&library);
    std::fs::rename(&folder, &away).unwrap();
    assert!(core.close_reader_for(&owner, &library, book).is_err());
    std::fs::rename(&away, &folder).unwrap();
    assert_eq!(time_read(), before);

    // The next session of the book writes the 90 s of the first one with its first page.
    core.open_reader_for(&owner, &library, book, false).unwrap();
    clock.advance(10);
    core.set_reading_position_for(&owner, &library, book, &position)
        .unwrap();
    assert_eq!(time_read(), before + 90);
    clock.advance(5);
    core.close_reader_for(&owner, &library, book).unwrap();
    assert_eq!(time_read(), before + 105);
    assert!(
        doors::unsaved(doors::sessions(&core.reading_fields))
            .lock()
            .is_empty()
    );
}

#[test]
fn a_failed_write_at_the_close_is_saved_by_the_next_close() {
    use ryn_api::calls::*;
    let dir = tempfile::tempdir().unwrap();
    let paths = crate::config::Paths::for_home(&dir.path().join("home"));
    let clock = StepClock::at(1_800_000_000_000, 0);
    let core = Core::new(
        paths,
        crate::Services {
            clock: clock.clone(),
            secrets: Arc::new(crate::MemorySecrets::default()),
            http: Arc::new(ryn_http::FakeHttp::new()),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap();
    core.ensure_a_library().unwrap();
    let library = core.libraries().unwrap()[0].id.clone();
    let file = dir.path().join("Piranesi.epub");
    let spec = ryn_fixtures::books::BookSpec::new("Piranesi", "Susanna Clarke");
    std::fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
    let book = core.add_books(&library, &[file]).unwrap().added[0];
    let time_read = || {
        core.book(&library, book)
            .unwrap()
            .time_spent_seconds
            .unwrap_or(0)
    };
    let before = time_read();
    let owner = SessionOwner::ThisMac;
    let reader = core.open_reader_for(&owner, &library, book, false).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 5,
    };
    clock.advance(20);
    core.set_reading_position_for(&owner, &library, book, &position)
        .unwrap();
    clock.advance(20);
    let folder = core.library(&library).unwrap().data_folder;
    let away = dir.path().join("away");
    core.stores.lock().remove(&library);
    std::fs::rename(&folder, &away).unwrap();
    assert!(core.close_reader_for(&owner, &library, book).is_err());
    std::fs::rename(&away, &folder).unwrap();

    // A session without a page writes no time of its own, but its close saves the
    // time that waits.
    core.open_reader_for(&owner, &library, book, false).unwrap();
    core.close_reader_for(&owner, &library, book).unwrap();
    assert_eq!(time_read(), before + 40);
    assert!(
        doors::unsaved(doors::sessions(&core.reading_fields))
            .lock()
            .is_empty()
    );
}
