use super::*;

#[test]
fn only_the_first_folder_of_a_disk_is_its_top() {
    let dir = tempfile::tempdir().unwrap();
    assert!(!is_top_of_a_disk(dir.path()));
    assert!(is_top_of_a_disk(Path::new("/proc")));
    assert!(is_top_of_a_disk(Path::new("/")));
}
