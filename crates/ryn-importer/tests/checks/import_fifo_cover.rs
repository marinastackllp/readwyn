#![cfg(unix)]

use std::time::Duration;

use ryn_fixtures::calibre;

use crate::support::open_store;

#[test]
fn sec_import_does_not_hang_on_a_fifo_cover() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    calibre::write_standard_books(&source, &[1]);
    let cover = source.join("Frank Herbert/Dune (1)/cover.jpg");
    std::fs::remove_file(&cover).unwrap();
    let made = std::process::Command::new("mkfifo").arg(&cover).status();
    assert!(made.expect("mkfifo runs").success(), "mkfifo failed");
    let mut store = open_store(dir.path());

    let summary = ryn_test_rules::cpu::within(
        Duration::from_secs(1),
        "the import of a library whose cover is a FIFO",
        move || ryn_importer::import_library(&source, &mut store).unwrap(),
    );
    assert_eq!(summary.books, 1);
    assert!(
        summary.warnings.iter().any(|w| w.contains("cover.jpg")),
        "{:?}",
        summary.warnings
    );
}
