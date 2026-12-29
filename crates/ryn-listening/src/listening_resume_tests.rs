use super::listening_audiobook_folder_tests::names;
use super::*;

#[test]
fn the_start_keeps_the_part_of_an_audiobook_that_a_stopped_run_left() {
    let app = tempfile::tempdir().unwrap();
    let audiobooks = app.path().join("Audiobooks");
    let dir = audiobooks.join("lib").join("1");
    fs::create_dir_all(dir.join("cb")).unwrap();
    fs::create_dir_all(dir.join("26")).unwrap();
    fs::write(dir.join("cb").join("cb00.opus"), b"OggS").unwrap();
    fs::write(dir.join("26").join(".2600.opus.999999999-1.tmp"), b"Og").unwrap();
    sweep_removed(&audiobooks);
    assert_eq!(names(&dir), ["26", "cb"]);
    assert_eq!(names(&dir.join("cb")), ["cb00.opus"]);
    assert!(names(&dir.join("26")).is_empty());
    assert!(audiobook::manifest(&Folder::new(dir)).is_none());
}
