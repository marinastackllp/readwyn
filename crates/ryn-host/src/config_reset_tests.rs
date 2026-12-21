//! A reset of a file of the app that does not parse: the file goes aside byte for byte, and
//! the fresh file takes its place (`docs/storage.md`, "A reset of a file that does not
//! parse").

use super::*;

fn at() -> ryn_api::Timestamp {
    ryn_api::Timestamp::parse_rfc3339("2027-01-15T08:00:00Z").unwrap()
}

fn parses(bytes: &[u8]) -> bool {
    serde_json::from_slice::<serde_json::Value>(bytes).is_ok()
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

const DAMAGED: &[u8] = br#"{"enabled": true, "listen": {"tunnel""#;

#[test]
fn the_name_of_a_damaged_file_holds_the_time_of_the_reset() {
    assert_eq!(
        damaged_name("server.json", at()),
        "server.json.damaged-2027-01-15T08-00-00Z"
    );
}

#[test]
fn a_reset_moves_the_file_aside_byte_for_byte_and_writes_the_fresh_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("server.json");
    fs::write(&file, DAMAGED).unwrap();

    let aside = reset_unparsed_file(&file, parses, b"{}", at()).unwrap();

    assert_eq!(
        aside,
        dir.path().join("server.json.damaged-2027-01-15T08-00-00Z")
    );
    assert_eq!(fs::read(&aside).unwrap(), DAMAGED);
    assert_eq!(fs::read(&file).unwrap(), b"{}");
    assert_eq!(
        names(dir.path()),
        ["server.json", "server.json.damaged-2027-01-15T08-00-00Z"]
    );
}

#[test]
fn a_second_reset_in_the_same_second_keeps_the_first_damaged_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    fs::write(&file, DAMAGED).unwrap();
    let first = reset_unparsed_file(&file, parses, b"{}", at()).unwrap();
    fs::write(&file, b"also damaged").unwrap();

    let second = reset_unparsed_file(&file, parses, b"{}", at()).unwrap();

    assert_ne!(first, second);
    assert_eq!(fs::read(&first).unwrap(), DAMAGED);
    assert_eq!(fs::read(&second).unwrap(), b"also damaged");
    assert_eq!(
        second,
        dir.path().join("access.json.damaged-2027-01-15T08-00-01Z")
    );
}

#[test]
fn a_file_that_parses_or_is_missing_is_not_reset() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("server.json");
    let missing = reset_unparsed_file(&file, parses, b"{}", at()).unwrap_err();
    assert_eq!(missing.kind, ryn_api::ErrorKind::Invalid);
    assert_eq!(
        missing.message,
        ryn_text::text!("core-reset-file-reads", what = "server")
    );
    assert!(names(dir.path()).is_empty());

    fs::write(&file, br#"{"enabled": true}"#).unwrap();
    let good = reset_unparsed_file(&file, parses, b"{}", at()).unwrap_err();
    assert_eq!(good, missing);
    assert_eq!(fs::read(&file).unwrap(), br#"{"enabled": true}"#);
    assert_eq!(names(dir.path()), ["server.json"]);
}

/// A failure in the middle of a reset (the write of the fresh file) leaves the damaged file
/// at its place. Its copy beside it stays too: a reset never deletes the bytes of the user.
#[test]
fn a_failure_in_the_middle_of_a_reset_leaves_the_file_in_place() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("server.json");
    fs::write(&file, DAMAGED).unwrap();

    let error = reset_unparsed_file_with(&file, parses, b"{}", at(), |_, _| {
        Err(io::Error::other("the disk is full"))
    })
    .unwrap_err();

    assert_eq!(error.kind, ryn_api::ErrorKind::Io);
    assert_eq!(fs::read(&file).unwrap(), DAMAGED);
    let aside = dir.path().join("server.json.damaged-2027-01-15T08-00-00Z");
    assert_eq!(fs::read(aside).unwrap(), DAMAGED);
}

/// The error of a file that does not parse carries its mark, so a front end can offer the
/// reset without a look at the text, which depends on the language.
#[test]
fn the_error_of_a_file_that_does_not_parse_has_its_mark() {
    let error = unreadable_file_error(Path::new("/x/access.json"));
    assert_eq!(error.mark, Some(ryn_api::ErrorMark::FileDoesNotParse));
}

/// The file aside keeps the permissions of the file that did not parse: a file that only
/// its owner reads stays so.
#[cfg(unix)]
#[test]
fn the_file_aside_keeps_the_permissions_of_the_file() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("server.json");
    fs::write(&file, DAMAGED).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();

    let aside = reset_unparsed_file(&file, parses, b"{}", at()).unwrap();

    let mode = fs::metadata(&aside).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600, "{mode:o}");
}
