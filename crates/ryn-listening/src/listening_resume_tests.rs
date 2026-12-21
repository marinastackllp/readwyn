//! A creation of an audiobook that stopped (a quit, a kill, a power loss, a fault that
//! kept its folder) resumes: the start keeps its audio files for the next run, and removes
//! only the temporary files of the stopped process (`crates/ryn-tts/src/audiobook.rs`).

use super::*;

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn the_start_keeps_the_part_of_an_audiobook_that_a_stopped_run_left() {
    let app = tempfile::tempdir().unwrap();
    let audiobooks = app.path().join("Audiobooks");
    let dir = audiobooks.join("lib").join("1");
    fs::create_dir_all(dir.join("cb")).unwrap();
    fs::create_dir_all(dir.join("26")).unwrap();
    // One whole audio file, and the temporary file of a write that a kill stopped.
    fs::write(dir.join("cb").join("cb00.opus"), b"OggS").unwrap();
    fs::write(dir.join("26").join(".2600.opus.999999999-1.tmp"), b"Og").unwrap();
    sweep_removed(&audiobooks);
    assert_eq!(names(&dir), ["26", "cb"]);
    assert_eq!(names(&dir.join("cb")), ["cb00.opus"]);
    assert!(names(&dir.join("26")).is_empty());
    // The folder without a manifest is no audiobook yet.
    assert!(audiobook::manifest(&Folder::new(dir)).is_none());
}
