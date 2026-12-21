use super::*;

#[test]
fn a_temporary_name_holds_the_process() {
    let name = temporary_name("settings.json");
    assert!(name.starts_with(".settings.json."));
    assert_eq!(temporary_process(&name), Some(std::process::id()));
    assert_eq!(temporary_process(".tmp-4321-7"), Some(4321));
    assert_eq!(temporary_process("settings.json"), None);
    assert_eq!(temporary_process(".settings.json.tmp"), None);
    assert_eq!(temporary_process("download.part"), None);
}

#[test]
fn a_replace_leaves_only_the_new_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.json");
    replace(&file, b"one").unwrap();
    replace(&file, b"two").unwrap();
    assert_eq!(fs::read(&file).unwrap(), b"two");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn a_new_file_never_replaces_an_entry_and_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("server.json.damaged");
    write_new(&path, b"first").unwrap();
    let error = write_new(&path, b"second").unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read(&path).unwrap(), b"first");
    let names: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, vec![std::ffi::OsString::from("server.json.damaged")]);
}

#[test]
fn a_replace_in_a_missing_folder_fails_and_makes_no_folder() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("gone/a.json");
    assert!(replace(&file, b"one").is_err());
    assert!(!dir.path().join("gone").exists());
}

/// A temporary file of a process that stopped goes at the next start; the files of a
/// process that runs, and the other files, stay.
#[cfg(unix)]
#[test]
fn a_sweep_removes_only_the_files_of_stopped_processes() {
    let dir = tempfile::tempdir().unwrap();
    // A process ID that no process has: above the limit of Linux and macOS.
    let stopped = ".settings.json.99999999-1a.tmp";
    let blob = ".tmp-99999999-3";
    let running = temporary_name("settings.json");
    for name in [stopped, blob, running.as_str(), "settings.json"] {
        fs::write(dir.path().join(name), b"x").unwrap();
    }
    assert_eq!(sweep(dir.path()), 2);
    assert!(!dir.path().join(stopped).exists());
    assert!(!dir.path().join(blob).exists());
    assert!(dir.path().join(&running).exists());
    assert!(dir.path().join("settings.json").exists());
}

#[test]
fn make_folders_makes_at_most_its_levels() {
    let dir = tempfile::tempdir().unwrap();
    let deep = dir.path().join("a/b/c");
    // Three folders are missing: with two levels, nothing is made.
    assert_eq!(
        make_folders(&deep, 2).unwrap_err().kind(),
        io::ErrorKind::NotFound
    );
    assert!(!dir.path().join("a").exists());
    make_folders(&deep, 3).unwrap();
    assert!(deep.is_dir());
    // A folder that is there is fine.
    make_folders(&deep, 0).unwrap();
}

#[test]
fn a_removal_syncs_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.json");
    fs::write(&file, b"one").unwrap();
    remove(&file).unwrap();
    assert!(!file.exists());
    sync_folder_checked(dir.path()).unwrap();
}

#[test]
fn a_process_that_ended_no_longer_runs() {
    assert!(process_runs(std::process::id()));
    // A short process of the system: it ends, and the wait reaps it.
    let mut child = if cfg!(windows) {
        std::process::Command::new("cmd")
            .args(["/C", "exit"])
            .spawn()
            .unwrap()
    } else {
        std::process::Command::new("true").spawn().unwrap()
    };
    let pid = child.id();
    child.wait().unwrap();
    assert!(!process_runs(pid));
}

/// The temporary file of a copy that only its owner reads has those permissions from its
/// creation, before a byte of the contents goes in: no other user can open it while it is
/// written (`ryn_core::config::set_aside`).
#[cfg(unix)]
#[test]
fn a_temporary_file_has_its_permissions_before_the_write() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let temp = dir.path().join(".a.json.tmp");
    let file = create_temporary(&temp, Some(&fs::Permissions::from_mode(0o600))).unwrap();
    let mode = file.metadata().unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    assert_eq!(file.metadata().unwrap().len(), 0);
    let file = dir.path().join("a.json");
    write_new_with_permissions(&file, b"secret", fs::Permissions::from_mode(0o600)).unwrap();
    let mode = fs::metadata(&file).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    assert_eq!(fs::read(&file).unwrap(), b"secret");
}

/// The App Sandbox lets the app write the file that the user chose, not a temporary file
/// beside it: after the refusal of [`replace`], the chosen file is written all the same.
/// The refusal comes from the test: a read-only folder refuses nothing to root.
#[test]
fn a_chosen_file_is_written_after_the_refusal_of_a_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("notes.md");
    fs::write(&file, b"old").unwrap();
    let refused = Err(io::Error::from(io::ErrorKind::PermissionDenied));
    write_if_refused(refused, &file, b"new").unwrap();
    assert_eq!(fs::read(&file).unwrap(), b"new");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    // Another error of the replace stays the error, and the file stays as it was.
    let other = Err(io::Error::from(io::ErrorKind::StorageFull));
    let result = write_if_refused(other, &file, b"newer");
    assert_eq!(
        result.map_err(|e| e.kind()),
        Err(io::ErrorKind::StorageFull)
    );
    assert_eq!(fs::read(&file).unwrap(), b"new");
    // Where the replace can write, the chosen file goes in one step.
    replace_chosen(&file, b"newest").unwrap();
    assert_eq!(fs::read(&file).unwrap(), b"newest");
}
