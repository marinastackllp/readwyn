//! The KRDS reader on real files of a Kindle of firmware 5 or later (`tests/real/`,
//! `docs/devices/kindle.md`): a KFX book's first file (`.yjf`) and second file (`.yjr`), and
//! two first files (`.azw3f`) of an AZW3 book.

use std::path::Path;

use ryn_kindle::krds;

fn real(name: &str) -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/real")
            .join(name),
    )
    .unwrap()
}

#[test]
fn the_first_file_gives_the_last_read_position_and_its_time() {
    let entries = krds::parse(&real("the-tempest.yjf")).expect("a KRDS file");
    assert_eq!(entries.len(), 6);
    let (position, time) = krds::last_read(&entries).unwrap();
    assert_eq!(position, "AdYDAAAAAAAA:2082");
    assert_eq!(time, Some(ryn_api::Timestamp(1_702_540_644_132)));
    // A KFX position counts characters of a KFX book: no byte offset.
    assert_eq!(krds::byte_offset(&position), None);
}

#[test]
fn the_second_file_gives_every_highlight_and_note() {
    let entries = krds::parse(&real("the-tempest.yjr")).expect("a KRDS file");
    let found = krds::annotations(&entries);
    let highlights: Vec<_> = found.iter().filter(|a| a.kind == 1).collect();
    let notes: Vec<_> = found.iter().filter(|a| a.kind == 2).collect();
    assert_eq!(highlights.len(), 28);
    assert_eq!(notes.len(), 23);
    // Each note has its text and its times, and ends where a highlight ends.
    for note in &notes {
        assert!(
            note.note.as_deref().is_some_and(|n| !n.is_empty()),
            "{note:?}"
        );
        assert!(note.created.is_some() && note.modified.is_some());
        assert!(highlights.iter().any(|h| h.end == note.end), "{note:?}");
    }
    assert!(highlights.iter().all(|h| h.note.is_none()));
}

#[test]
fn a_kfx_book_gives_no_annotations_and_no_progress() {
    // Readwyn cannot read a KFX book, so its positions have no text (`docs/devices/kindle.md`).
    let root = tempfile::tempdir().unwrap();
    let book = root.path().join("The Tempest.kfx");
    std::fs::write(&book, b"not a MOBI book").unwrap();
    let sdr = root.path().join("The Tempest.sdr");
    std::fs::create_dir_all(&sdr).unwrap();
    std::fs::write(sdr.join("The Tempest.yjf"), real("the-tempest.yjf")).unwrap();
    std::fs::write(sdr.join("The Tempest.yjr"), real("the-tempest.yjr")).unwrap();
    let state = krds::book_state(&book, "documents/The Tempest.kfx").unwrap();
    assert_eq!(state.last_read, None);
    assert!(state.annotations.is_empty());
    assert_eq!(state.at, Some(ryn_api::Timestamp(1_702_540_644_132)));
}

#[test]
fn the_first_file_of_an_azw3_book_gives_the_position_after_each_sleep() {
    // Firmware 5.17.1 wrote the file when the book opened and again when the Kindle went to
    // sleep after some pages (`tests/real/README.md`).
    let start = krds::parse(&real("red-rising-start.azw3f")).expect("a KRDS file");
    let slept = krds::parse(&real("red-rising-after-sleep.azw3f")).expect("a KRDS file");
    assert_eq!(
        krds::last_read(&start),
        Some(("22929".into(), Some(ryn_api::Timestamp(1_790_568_696_314))))
    );
    let (position, time) = krds::last_read(&slept).unwrap();
    assert_eq!(position, "50343");
    assert_eq!(time, Some(ryn_api::Timestamp(1_790_568_745_881)));
    assert_eq!(krds::byte_offset(&position), Some(50_343));
}

#[test]
fn an_azw3_book_gives_its_progress_from_the_real_file() {
    let root = tempfile::tempdir().unwrap();
    let book = root.path().join("Red Rising.azw3");
    let spec = ryn_fixtures::books::BookSpec::new("Red Rising", "Pierce Brown");
    std::fs::write(&book, ryn_fixtures::kindle::kindle_mobi(&spec, 0x0000_BEEF)).unwrap();
    let sdr = root.path().join("Red Rising.sdr");
    std::fs::create_dir_all(&sdr).unwrap();
    std::fs::write(
        sdr.join("Red Rising.azw3f"),
        real("red-rising-after-sleep.azw3f"),
    )
    .unwrap();
    let state = krds::book_state(&book, "documents/Red Rising.azw3").unwrap();
    assert_eq!(state.last_read, Some(50_343));
    assert_eq!(state.at, Some(ryn_api::Timestamp(1_790_568_745_881)));
    assert!(state.annotations.is_empty());
}
