//! The removal of a folder in one durable step, and the sweep of a folder that a stopped
//! removal renamed (`docs/storage.md`, "Faults of the computer").

use super::*;

#[test]
fn a_removed_folder_is_gone_with_its_files() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("Voices").join("pack");
    fs::create_dir_all(folder.join("inner")).unwrap();
    fs::write(folder.join("inner").join("a.bin"), b"a").unwrap();
    remove_folder(&folder).unwrap();
    assert!(!folder.exists());
    // Nothing else is left beside it: the renamed folder went too.
    assert_eq!(fs::read_dir(dir.path().join("Voices")).unwrap().count(), 0);
}

#[test]
fn a_folder_that_is_not_there_is_removed_already() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("Voices")).unwrap();
    assert!(remove_folder(&dir.path().join("Voices").join("pack")).is_ok());
}

#[test]
fn a_folder_whose_folder_above_is_gone_went_away_and_is_not_removed() {
    let dir = tempfile::tempdir().unwrap();
    let error = remove_folder(&dir.path().join("Voices").join("pack")).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
}

#[test]
fn the_sweep_removes_a_renamed_folder_of_a_stopped_process_only() {
    let dir = tempfile::tempdir().unwrap();
    // A process ID that no process has: a removal that a stop left.
    let stopped = dir.path().join(".pack.2147483000-1.tmp");
    fs::create_dir(&stopped).unwrap();
    fs::write(stopped.join("a.bin"), b"a").unwrap();
    // A folder of this process, which runs, and a folder of the user.
    let running = dir.path().join(temporary_name("other"));
    fs::create_dir(&running).unwrap();
    fs::create_dir(dir.path().join("pack")).unwrap();
    assert_eq!(sweep_folders(dir.path()), 1);
    assert!(!stopped.exists());
    assert!(running.exists());
    assert!(dir.path().join("pack").exists());
}
