use super::*;

/// The variable that makes [`write_in_a_child`] write: the path of the chosen file.
const CHOSEN: &str = "RYN_API_REFUSED_WRITE";

/// Writes 64 KiB to `path` after a refusal of the temporary file, in a child process whose
/// disk is "full" after 4 KiB of a file.
fn write_to_a_full_disk(path: &Path) {
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "fs_temp::refused_tests::write_in_a_child",
            "--nocapture",
        ])
        .env(CHOSEN, path)
        .status()
        .unwrap();
    assert!(status.success(), "the write told no failure: {status}");
}

/// The body of the child process of [`write_to_a_full_disk`]: it fails if the write says that
/// it worked. Without its variable it does nothing.
#[test]
fn write_in_a_child() {
    let Some(path) = std::env::var_os(CHOSEN) else {
        return;
    };
    let limit = libc::rlimit {
        rlim_cur: 4096,
        rlim_max: 4096,
    };
    // SAFETY: the calls change only this process: a write over the limit gives an error, as
    // a write to a full disk does, and not a signal that ends the process.
    unsafe {
        assert_ne!(libc::signal(libc::SIGXFSZ, libc::SIG_IGN), libc::SIG_ERR);
        assert_eq!(libc::setrlimit(libc::RLIMIT_FSIZE, &limit), 0);
    }
    let refused = Err(io::Error::from(io::ErrorKind::PermissionDenied));
    let written = write_if_refused(refused, Path::new(&path), &[7; 1 << 16]);
    assert!(written.is_err(), "the write of a part of the file is Ok");
}

/// Where no temporary file can be beside the chosen file, a disk that gets full in the
/// middle of the write leaves the old file whole.
#[test]
fn a_write_in_place_that_fails_keeps_the_old_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("notes.md");
    fs::write(&file, b"the old notes").unwrap();
    write_to_a_full_disk(&file);
    let left = fs::read(&file).unwrap();
    assert!(
        left == b"the old notes",
        "the old file is gone: {} bytes are at its name",
        left.len()
    );
}

/// The same fault leaves no part of a file under a name that was free.
#[test]
fn a_write_in_place_that_fails_leaves_no_part_of_a_new_file() {
    let dir = tempfile::tempdir().unwrap();
    write_to_a_full_disk(&dir.path().join("notes.md"));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

/// A write in place gives exactly the new contents, over a longer and a shorter old file.
#[test]
fn a_write_in_place_leaves_nothing_of_the_old_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("notes.md");
    for old in ["a long file of old notes", "a", ""] {
        fs::write(&file, old).unwrap();
        let refused = Err(io::Error::from(io::ErrorKind::PermissionDenied));
        write_if_refused(refused, &file, b"new notes").unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"new notes", "over {old:?}");
    }
}
