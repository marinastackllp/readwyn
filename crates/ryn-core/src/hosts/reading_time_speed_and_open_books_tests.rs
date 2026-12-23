use super::*;

use std::sync::Arc;

use std::path::{Path, PathBuf};

use ryn_api::ReadingStatus;
use ryn_api::calls::*;
use ryn_api::reading_time::{
    DEFAULT_PAGES_PER_MINUTE, DEFAULT_WORDS_PER_MINUTE, pages_per_minute, words_per_minute,
};
use ryn_fixtures::books::BookSpec;
use ryn_reading::reading_time::doors;
use ryn_store::StepClock;

fn m27_core() -> (tempfile::TempDir, Arc<StepClock>, Core, LibraryId) {
    let dir = tempfile::tempdir().unwrap();
    let paths = crate::config::Paths::for_home(&dir.path().join("home"));
    let clock = StepClock::at(1_800_000_000_000, 1);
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
    (dir, clock, core, library)
}

fn m27_add_epub(
    core: &Core,
    library: &LibraryId,
    dir: &Path,
    name: &str,
    spec: &BookSpec,
) -> BookId {
    let file: PathBuf = dir.join(format!("{name}.epub"));
    std::fs::write(&file, ryn_fixtures::books::epub(spec)).unwrap();
    let report = core.add_books(library, &[file]).unwrap();
    assert_eq!(report.added.len(), 1, "{name}");
    report.added[0]
}

/// A book of one chapter of 2,000 words.
fn m27_long_book(title: &str) -> BookSpec {
    let mut spec = BookSpec::new(title, "Mira Okafor");
    spec.chapters = vec![ryn_fixtures::books::paragraphs(20, 100, "word")];
    spec
}

/// The comic of 10 pages of the corpus, a private file (`ryn_test_rules::private`). `None`
/// after a skip: the caller returns.
fn m27_add_lantern(core: &Core, library: &LibraryId) -> Option<BookId> {
    let file = ryn_test_rules::private::file("corpus/comics/the-lantern-keeper-1.cbz")?;
    let report = core.add_books(library, &[file]).unwrap();
    assert_eq!(report.added.len(), 1, "the comic of the corpus adds");
    Some(report.added[0])
}

fn m27_time_read(core: &Core, library: &LibraryId, book: BookId) -> u64 {
    core.book(library, book)
        .unwrap()
        .time_spent_seconds
        .unwrap_or(0)
}

/// The words from the start of the book to the end of its last chapter, as the session
/// counts them, and the position of that end.
fn m27_words_to_the_end(
    core: &Core,
    library: &LibraryId,
    book: BookId,
    reader: &ReaderBook,
) -> (u64, ReadingPosition) {
    let last = reader.chapters.len() - 1;
    let end = ReadingPosition {
        chapter: reader.chapters[last].clone(),
        offset: reader.chapter_lengths[last],
    };
    let (doc, hash) = core.as_reading().open_doc(library, book).unwrap();
    let doc = doc.lock();
    let chapter_words =
        doors::chapter_words_of(doors::chapter_words(&core.reading_fields), &hash, &doc);
    let words = doors::words_between(
        &doc,
        &chapter_words,
        (0, 0),
        doors::place_of(&doc, Some(&end)),
    );
    (words, end)
}

#[test]
fn mut_a_skim_through_the_book_does_not_move_the_reading_speed() {
    let (dir, clock, core, library) = m27_core();
    let book = m27_add_epub(&core, &library, dir.path(), "Skim", &m27_long_book("Skim"));
    let reader = core.open_reader(&library, book).unwrap();
    let (words, end) = m27_words_to_the_end(&core, &library, book, &reader);
    assert!((1_500..=2_400).contains(&words), "{words} words");
    // The whole book in 6 seconds: about 20,000 words a minute, a skim. Its product
    // with the minutes (about 200) is in the sample range, its speed is not.
    clock.advance(6);
    core.set_reading_position(&library, book, &end).unwrap();
    assert_eq!(
        core.as_reading().reading_speed(&library).unwrap(),
        DEFAULT_WORDS_PER_MINUTE
    );
    core.close_reader(&library, book).unwrap();
    // The time counts; the speed stays at the default.
    assert_eq!(m27_time_read(&core, &library, book), 6);
    assert_eq!(
        core.as_reading().reading_speed(&library).unwrap(),
        DEFAULT_WORDS_PER_MINUTE
    );
}

#[test]
fn mut_reading_at_a_steady_pace_moves_the_reading_speed() {
    let (dir, clock, core, library) = m27_core();
    let book = m27_add_epub(&core, &library, dir.path(), "Pace", &m27_long_book("Pace"));
    let reader = core.open_reader(&library, book).unwrap();
    let (words, end) = m27_words_to_the_end(&core, &library, book, &reader);
    assert!((1_500..=2_400).contains(&words), "{words} words");
    // 4.5 minutes, under the idle limit: 330 to 540 words a minute. The interval is not
    // a whole number of minutes, so its remainder of a minute is 30,000 ms.
    clock.advance(270);
    core.set_reading_position(&library, book, &end).unwrap();
    let expected = words_per_minute(words, 270);
    assert!(
        (expected - DEFAULT_WORDS_PER_MINUTE).abs() > 20.0,
        "the sample moves the speed: {expected}"
    );
    let speed = core.as_reading().reading_speed(&library).unwrap();
    assert!(
        (speed - expected).abs() < 0.01,
        "speed {speed}, expected {expected}"
    );
    core.close_reader(&library, book).unwrap();
}

#[test]
fn mut_a_jump_through_a_comic_does_not_move_the_comic_speed() {
    let (_dir, clock, core, library) = m27_core();
    let Some(book) = m27_add_lantern(&core, &library) else {
        return;
    };
    let comic = core.open_comic(&library, book).unwrap();
    assert_eq!(comic.pages.len(), 10);
    // Nine pages in one second: 540 pages a minute, a jump.
    clock.advance(1);
    core.set_reading_position(&library, book, &comic.position_of(9))
        .unwrap();
    assert_eq!(
        core.as_reading().comic_speed(&library).unwrap(),
        DEFAULT_PAGES_PER_MINUTE
    );
    core.close_reader(&library, book).unwrap();
    assert_eq!(
        core.as_reading().comic_speed(&library).unwrap(),
        DEFAULT_PAGES_PER_MINUTE
    );
}

#[test]
fn mut_the_comic_speed_counts_the_pages_of_the_open_session() {
    let (_dir, clock, core, library) = m27_core();
    let Some(book) = m27_add_lantern(&core, &library) else {
        return;
    };
    let comic = core.open_comic(&library, book).unwrap();
    // One page in 20 seconds: 3 pages a minute, a sample.
    clock.advance(20);
    core.set_reading_position(&library, book, &comic.position_of(1))
        .unwrap();
    // The session is still open: its sample is not written yet, and it counts.
    assert_eq!(m27_time_read(&core, &library, book), 0);
    assert_eq!(
        core.as_reading().comic_speed(&library).unwrap(),
        pages_per_minute(1, 20)
    );
    core.close_reader(&library, book).unwrap();
    assert_eq!(
        core.as_reading().comic_speed(&library).unwrap(),
        pages_per_minute(1, 20)
    );
}

#[test]
fn mut_a_comic_page_turn_under_ten_minutes_writes_no_time_yet() {
    let (_dir, clock, core, library) = m27_core();
    let Some(book) = m27_add_lantern(&core, &library) else {
        return;
    };
    let before = m27_time_read(&core, &library, book);
    let comic = core.open_comic(&library, book).unwrap();
    clock.advance(30);
    core.set_reading_position(&library, book, &comic.position_of(5))
        .unwrap();
    assert_eq!(m27_time_read(&core, &library, book), before);
    clock.advance(40);
    core.close_reader(&library, book).unwrap();
    assert_eq!(m27_time_read(&core, &library, book), before + 70);
}

#[test]
fn mut_a_book_stays_open_while_another_reader_has_it() {
    let (dir, _clock, core, library) = m27_core();
    let spec = BookSpec::new("Piranesi", "Susanna Clarke");
    let book = m27_add_epub(&core, &library, dir.path(), "Piranesi", &spec);
    let mac = SessionOwner::Mac("mac-a".into());
    core.open_reader_for(&mac, &library, book, false).unwrap();
    core.open_reader(&library, book).unwrap();
    core.close_reader(&library, book).unwrap();
    assert!(ryn_reading::reader::doors::reader_has_open(
        core.as_reading(),
        &library,
        book
    ));
    core.close_reader_for(&mac, &library, book).unwrap();
    assert!(!ryn_reading::reader::doors::reader_has_open(
        core.as_reading(),
        &library,
        book
    ));
}

#[test]
fn mut_a_closed_book_is_released_while_another_book_of_the_library_is_open() {
    let (dir, _clock, core, library) = m27_core();
    let first = BookSpec::new("Piranesi", "Susanna Clarke");
    let first = m27_add_epub(&core, &library, dir.path(), "Piranesi", &first);
    let second = BookSpec::new("The Ladies of Grace Adieu", "Susanna Clarke");
    let second = m27_add_epub(&core, &library, dir.path(), "Ladies", &second);
    let mac = SessionOwner::Mac("mac-a".into());
    core.open_reader_for(&mac, &library, second, false).unwrap();
    core.open_reader(&library, first).unwrap();
    assert!(ryn_reading::reader::doors::reader_has_open(
        core.as_reading(),
        &library,
        first
    ));
    core.close_reader(&library, first).unwrap();
    assert!(!ryn_reading::reader::doors::reader_has_open(
        core.as_reading(),
        &library,
        first
    ));
    core.close_reader_for(&mac, &library, second).unwrap();
}

#[test]
fn mut_the_cover_of_a_comic_is_not_a_start_of_reading() {
    let (_dir, clock, core, library) = m27_core();
    let Some(book) = m27_add_lantern(&core, &library) else {
        return;
    };
    let comic = core.open_comic(&library, book).unwrap();
    let before = core.book(&library, book).unwrap().row.status;
    assert!(
        matches!(
            before,
            None | Some(ReadingStatus::ToRead) | Some(ReadingStatus::NextUp)
        ),
        "{before:?}"
    );
    clock.advance(10);
    core.set_reading_position(&library, book, &comic.position_of(0))
        .unwrap();
    assert_eq!(core.book(&library, book).unwrap().row.status, before);
    // A page after the cover starts the reading.
    clock.advance(10);
    core.set_reading_position(&library, book, &comic.position_of(3))
        .unwrap();
    assert_eq!(
        core.book(&library, book).unwrap().row.status,
        Some(ReadingStatus::CurrentlyReading)
    );
    core.close_reader(&library, book).unwrap();
}
