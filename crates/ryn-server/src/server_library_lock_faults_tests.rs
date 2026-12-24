use super::*;

fn answer(result: Result<(), TryLockError>) -> ApiResult<Option<LibraryLock>> {
    let dir = tempfile::tempdir().unwrap();
    let path = lock_path(dir.path());
    let file = File::create(&path).unwrap();
    LibraryLock::of_try_lock(&path, file, result)
}

#[test]
fn a_file_system_without_locks_is_not_another_process_with_the_libraries() {
    let no_locks = std::io::Error::other("No locks available");
    let error = answer(Err(TryLockError::Error(no_locks))).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Io);
    assert!(
        error.message.contains("server.lock") && error.message.contains("No locks available"),
        "{}",
        error.message
    );
}

#[test]
fn only_a_lock_that_another_process_holds_is_no_lock_yet() {
    assert!(
        answer(Err(TryLockError::WouldBlock)).unwrap().is_none(),
        "the caller waits for the other process"
    );
    assert!(answer(Ok(())).unwrap().is_some());
}
