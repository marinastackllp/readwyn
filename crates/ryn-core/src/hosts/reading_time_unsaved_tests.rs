use super::*;

use ryn_reading::reading_time::doors;
use ryn_store::StepClock;
use std::path::Path;
use std::sync::Arc;

/// Windows does not move the folder of a library while its reader holds the file of a book open.
fn take_the_log_away(folder: &Path, away: &Path) {
    std::fs::rename(folder.join("log"), away).unwrap();
    std::fs::write(folder.join("log"), "").unwrap();
}

fn put_the_log_back(folder: &Path, away: &Path) {
    std::fs::remove_file(folder.join("log")).unwrap();
    std::fs::rename(away, folder.join("log")).unwrap();
}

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

    let folder = core.library(&library).unwrap().data_folder;
    let away = dir.path().join("away");
    core.stores.lock().remove(&library);
    take_the_log_away(&folder, &away);
    assert!(core.close_reader_for(&owner, &library, book).is_err());
    put_the_log_back(&folder, &away);
    assert_eq!(time_read(), before);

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
    take_the_log_away(&folder, &away);
    assert!(core.close_reader_for(&owner, &library, book).is_err());
    put_the_log_back(&folder, &away);

    core.open_reader_for(&owner, &library, book, false).unwrap();
    core.close_reader_for(&owner, &library, book).unwrap();
    assert_eq!(time_read(), before + 40);
    assert!(
        doors::unsaved(doors::sessions(&core.reading_fields))
            .lock()
            .is_empty()
    );
}

fn a_close_overtakes_a_page_turn_whose_write_fails(
    then: fn(&Core, &LibraryId, BookId),
    at_the_end: fn(&Core, &LibraryId, BookId),
) {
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
    let core = Arc::new(core);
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
    let turn = || core.set_reading_position_for(&owner, &library, book, &position);
    clock.advance(60);
    turn().unwrap();
    clock.advance(240);
    turn().unwrap();
    assert_eq!(time_read(), before, "the 300 s wait in the session");
    clock.advance(301);

    let folder = core.library(&library).unwrap().data_folder;
    let away = dir.path().join("away");
    let pauses = &doors::sessions(&core.reading_fields).pauses;
    *pauses.page_turn_writes.lock() = Some(Box::new({
        let (core, library, owner) = (core.clone(), library.clone(), owner.clone());
        let (folder, away) = (folder.clone(), away.clone());
        move || {
            core.close_reader_for(&owner, &library, book).unwrap();
            then(&core, &library, book);
            core.stores.lock().remove(&library);
            take_the_log_away(&folder, &away);
        }
    }));
    assert!(turn().is_err(), "the write of the page turn fails");
    *pauses.page_turn_writes.lock() = None;
    put_the_log_back(&folder, &away);
    assert_eq!(time_read(), before);

    at_the_end(&core, &library, book);
    assert_eq!(time_read(), before + 300);
    assert!(
        doors::unsaved(doors::sessions(&core.reading_fields))
            .lock()
            .is_empty()
    );
}

fn open_the_reader(core: &Core, library: &LibraryId, book: BookId) {
    core.open_reader_for(&SessionOwner::ThisMac, library, book, false)
        .unwrap();
}

fn close_the_reader(core: &Core, library: &LibraryId, book: BookId) {
    core.close_reader_for(&SessionOwner::ThisMac, library, book)
        .unwrap();
}

#[test]
fn a_failed_write_of_a_page_turn_after_the_close_keeps_the_time_for_the_next_close() {
    a_close_overtakes_a_page_turn_whose_write_fails(
        |_, _, _| {},
        |core, library, book| {
            open_the_reader(core, library, book);
            close_the_reader(core, library, book);
        },
    );
}

#[test]
fn a_failed_write_of_a_page_turn_after_a_new_open_keeps_the_time_for_the_next_close() {
    a_close_overtakes_a_page_turn_whose_write_fails(open_the_reader, close_the_reader);
}
