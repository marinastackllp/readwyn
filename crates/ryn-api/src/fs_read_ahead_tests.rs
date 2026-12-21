use super::*;

#[test]
fn a_read_ahead_leaves_the_file_as_it_was() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("index.db");
    let bytes: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
    std::fs::write(&path, &bytes).unwrap();
    for max in [u64::MAX, 4096] {
        if let Some(thread) = read_ahead(&path, max) {
            thread.join().unwrap();
        }
    }
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}

#[test]
fn a_file_that_is_not_there_is_no_error() {
    let dir = tempfile::tempdir().unwrap();
    assert!(read_ahead(&dir.path().join("gone.db"), u64::MAX).is_none());
    assert!(!dir.path().join("gone.db").exists());
}
