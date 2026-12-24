use super::*;

fn written(importing: bool) -> String {
    let folder = tempfile::tempdir().unwrap();
    write_library_file(folder.path(), &LibraryId("lib-1".into()), importing).unwrap();
    std::fs::read_to_string(folder.path().join(LIBRARY_FILE)).unwrap()
}

#[test]
fn the_identity_file_without_the_mark_has_only_the_id_and_the_format() {
    assert_eq!(
        written(false),
        "{\n  \"id\": \"lib-1\",\n  \"format\": 1\n}"
    );
}

#[test]
fn the_identity_file_with_the_mark_names_the_process_that_imports() {
    let expected = format!(
        "{{\n  \"id\": \"lib-1\",\n  \"format\": 1,\n  \"importing\": true,\n  \"importer\": {}\n}}",
        std::process::id()
    );
    assert_eq!(written(true), expected);
}

#[cfg(unix)]
#[test]
fn sec_an_identity_file_that_is_a_named_pipe_does_not_hang() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().to_owned();
    let made = std::process::Command::new("mkfifo")
        .arg(folder.join(LIBRARY_FILE))
        .status();
    assert!(made.unwrap().success());
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send((
            check_library_format(&folder).is_err(),
            library_id(&folder).is_err(),
        ));
    });
    let refused = rx.recv_timeout(std::time::Duration::from_secs(20));
    assert_eq!(refused.expect("the read ends"), (true, true));
}
