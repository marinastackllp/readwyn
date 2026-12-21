use std::cell::Cell;
use std::io;
use std::time::Duration;

use super::*;

fn busy() -> io::Error {
    io::Error::other("busy")
}

#[test]
fn a_busy_file_gets_more_tries_until_the_call_works() {
    let calls = Cell::new(0);
    let result = with_retries(
        Duration::from_secs(1),
        Duration::ZERO,
        |e| e.to_string() == "busy",
        || {
            calls.set(calls.get() + 1);
            if calls.get() < 3 { Err(busy()) } else { Ok(7) }
        },
    );
    assert_eq!(result.unwrap(), 7);
    assert_eq!(calls.get(), 3);
}

#[test]
fn an_error_that_is_not_busy_returns_at_once() {
    let calls = Cell::new(0);
    let result: io::Result<()> = with_retries(
        Duration::from_secs(1),
        Duration::ZERO,
        |e| e.to_string() == "busy",
        || {
            calls.set(calls.get() + 1);
            Err(io::Error::from(io::ErrorKind::NotFound))
        },
    );
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::NotFound);
    assert_eq!(calls.get(), 1);
}

#[test]
fn a_file_that_stays_busy_gives_its_error_after_the_limit() {
    let calls = Cell::new(0);
    let result: io::Result<()> = with_retries(
        Duration::from_millis(30),
        Duration::from_millis(5),
        |_| true,
        || {
            calls.set(calls.get() + 1);
            Err(busy())
        },
    );
    assert_eq!(result.unwrap_err().to_string(), "busy");
    assert!(calls.get() >= 2, "{} calls", calls.get());
}

#[test]
fn a_rename_and_a_delete_work_on_a_free_file() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a");
    let b = dir.path().join("b");
    std::fs::write(&a, b"x").unwrap();
    rename(&a, &b).unwrap();
    assert!(!a.exists() && b.exists());
    remove_file(&b).unwrap();
    assert!(!b.exists());
    std::fs::create_dir_all(dir.path().join("d/e")).unwrap();
    remove_dir_all(&dir.path().join("d")).unwrap();
    assert!(!dir.path().join("d").exists());
}

/// A rename onto a name that is taken, also by an empty folder, fails with
/// `AlreadyExists` and changes nothing; a rename onto a free name works.
#[test]
fn a_new_rename_never_replaces_an_entry() {
    let root = tempfile::tempdir().unwrap();
    let from = root.path().join("staging");
    std::fs::create_dir(&from).unwrap();
    std::fs::write(from.join("a"), b"a").unwrap();
    let empty = root.path().join("taken");
    std::fs::create_dir(&empty).unwrap();
    let error = rename_new(&from, &empty).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
    assert!(from.join("a").is_file());
    assert!(empty.is_dir() && std::fs::read_dir(&empty).unwrap().next().is_none());
    let free = root.path().join("free");
    rename_new(&from, &free).unwrap();
    assert!(free.join("a").is_file() && !from.exists());
}

/// The call of the system itself (not the check before it) never replaces a folder or a
/// file at `to`, and a taken name gives `AlreadyExists`.
#[test]
fn the_rename_of_the_system_never_replaces_a_folder_or_a_file() {
    let root = tempfile::tempdir().unwrap();
    let from = root.path().join("staging");
    std::fs::create_dir(&from).unwrap();
    std::fs::write(from.join("a"), b"a").unwrap();
    let folder = root.path().join("folder");
    std::fs::create_dir(&folder).unwrap();
    let file = root.path().join("file");
    std::fs::write(&file, b"f").unwrap();
    for taken in [&folder, &file] {
        let error = rename_no_replace(&from, taken).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists, "{taken:?}");
        assert!(from.join("a").is_file());
    }
    assert!(std::fs::read_dir(&folder).unwrap().next().is_none());
    assert_eq!(std::fs::read(&file).unwrap(), b"f");
}

/// A rename to a path longer than `MAX_PATH` works on Windows, also where long paths are off.
#[cfg(windows)]
#[test]
fn a_new_rename_takes_a_long_path() {
    let root = tempfile::tempdir().unwrap();
    let deep = root.path().join("d".repeat(120)).join("e".repeat(120));
    std::fs::create_dir_all(&deep).unwrap();
    let from = deep.join("staging");
    std::fs::create_dir(&from).unwrap();
    let to = deep.join("f".repeat(60));
    rename_new(&from, &to).unwrap();
    assert!(to.is_dir() && !from.exists());
}

/// The prefix of a long path for a call of Win32, as `std::fs` gives it: none below 247
/// characters, `\\?\` from 247 on, `\\?\UNC\` for a UNC path, `\\?\` in place of `\\.\`,
/// and no second prefix.
#[cfg(windows)]
#[test]
fn a_long_path_gets_the_prefix_of_its_form() {
    use std::path::PathBuf;
    let text = |path: PathBuf| path.to_string_lossy().into_owned();
    let short = format!(r"C:\{}", "a".repeat(243));
    assert_eq!(short.len(), 246);
    assert_eq!(text(long_path(Path::new(&short)).unwrap()), short);
    let edge = format!(r"C:\{}", "a".repeat(244));
    assert_eq!(
        text(long_path(Path::new(&edge)).unwrap()),
        format!(r"\\?\{edge}")
    );
    let unc = format!(r"\\server\share\{}", "a".repeat(250));
    assert_eq!(
        text(long_path(Path::new(&unc)).unwrap()),
        format!(r"\\?\UNC\server\share\{}", "a".repeat(250))
    );
    let device = format!(r"\\.\C:\{}", "a".repeat(250));
    assert_eq!(
        text(long_path(Path::new(&device)).unwrap()),
        format!(r"\\?\C:\{}", "a".repeat(250))
    );
    let prefixed = format!(r"\\?\C:\{}", "a".repeat(250));
    assert_eq!(text(long_path(Path::new(&prefixed)).unwrap()), prefixed);
}
