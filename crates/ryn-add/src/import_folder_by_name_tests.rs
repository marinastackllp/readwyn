use super::*;

#[test]
fn a_folder_that_is_not_a_calibre_library_shows_by_its_name() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("My Books");
    std::fs::create_dir(&folder).unwrap();
    let message = open_calibre(&folder).err().unwrap().message;
    assert!(message.contains("My Books"), "{message}");
    let parent = home.path().to_str().unwrap();
    assert!(!message.contains(parent), "{message}");
}
