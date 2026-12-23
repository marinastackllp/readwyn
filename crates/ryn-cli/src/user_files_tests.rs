use super::*;

/// Outside the App Sandbox (Linux, Windows, and the tests), no file is refused: a missing
/// file goes on to the add, which reports it.
#[test]
fn outside_the_sandbox_every_file_goes_to_the_add() {
    let dir = tempfile::tempdir().unwrap();
    let there = dir.path().join("book.epub");
    std::fs::write(&there, b"x").unwrap();
    let missing = dir.path().join("missing.epub");
    let (kept, refused) = readable(vec![there.clone(), missing.clone()]);
    assert_eq!(kept, vec![there, missing]);
    assert!(refused.is_empty());
}

#[test]
fn a_file_names_its_folder_and_a_folder_names_itself() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("book.epub");
    std::fs::write(&file, b"x").unwrap();
    assert_eq!(folder_of(&file), dir.path());
    assert_eq!(folder_of(dir.path()), dir.path());
}

#[test]
fn a_relative_file_opens_the_access_of_its_absolute_folder() {
    let mut opened = PathBuf::new();
    let _ = text_after("rules.json", |path| opened = path.to_owned());
    let here = std::env::current_dir().unwrap();
    assert_eq!(opened, here.join("rules.json"));
    assert_eq!(folder_of(&opened), here);
}
