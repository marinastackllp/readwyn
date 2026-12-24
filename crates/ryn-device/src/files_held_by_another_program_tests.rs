use std::io::Write as _;

use ryn_api::fs_retry::test_holds::hold;

use super::*;

#[test]
fn a_write_waits_for_another_program_that_holds_the_file() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("collections.json");
    let temp = root.path().join(".collections.json.partial");
    fs::write(&target, b"old").unwrap();
    fs::write(&temp, b"of a stopped write").unwrap();
    let holds = [hold(&target, 2), hold(&temp, 2)];
    write_through(&temp, &target, |file| file.write_all(b"new")).unwrap();
    assert!(holds.iter().all(|hold| hold.has_ended()));
    assert_eq!(fs::read(&target).unwrap(), b"new");
    assert!(!temp.exists());
}

#[test]
fn a_new_file_that_another_program_holds_reaches_the_disk() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("collections.json");
    let temp = root.path().join(".collections.json.partial");
    // Without the file, the commit ends at the open: the rename cannot use the hold.
    let hold_of_temp = hold(&temp, 2);
    assert!(commit(&temp, &target).is_err());
    assert!(hold_of_temp.has_ended());
    fs::write(&target, b"new").unwrap();
    let hold_of_target = hold(&target, 2);
    sync_renamed(&target).unwrap();
    assert!(hold_of_target.has_ended());
}

#[test]
fn a_failed_write_and_a_sweep_remove_a_temporary_file_that_another_program_holds() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("collections.json");
    let temp = root.path().join(".collections.json.partial");
    let mut hold_of_temp = None;
    let written = write_through(&temp, &target, |_| {
        hold_of_temp = Some(hold(&temp, 2));
        Err(io::Error::other("the e-reader is full"))
    });
    assert!(written.is_err());
    assert!(hold_of_temp.unwrap().has_ended());
    let stopped = root.path().join(".a.99999999-1a.tmp");
    for sweep in [sweep_temps, sweep_device] {
        fs::write(&stopped, b"x").unwrap();
        let hold_of_stopped = hold(&stopped, 2);
        assert_eq!(sweep(root.path()), 1);
        assert!(hold_of_stopped.has_ended());
    }
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
}

#[cfg(windows)]
#[test]
fn a_write_replaces_a_file_that_windows_shares_only_for_a_read() {
    use std::os::windows::fs::OpenOptionsExt as _;
    const SHARE_READ: u32 = 1;
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("collections.json");
    fs::write(&target, b"old").unwrap();
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ)
        .open(&target)
        .unwrap();
    let release = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(200));
        drop(held);
    });
    write_through(&temp_file_of(&target), &target, |file| {
        file.write_all(b"new")
    })
    .unwrap();
    release.join().unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"new");
}
