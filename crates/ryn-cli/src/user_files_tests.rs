use super::*;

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

#[test]
fn a_path_with_parent_folders_opens_the_access_of_the_folder_that_holds_the_file() {
    let here = std::env::current_dir().unwrap();
    let name = here.file_name().unwrap().to_str().unwrap();
    for (file, folder) in [
        (format!("../{name}/novel.epub"), here.clone()),
        (format!("missing/../../{name}/novel.epub"), here.clone()),
        ("src/../tests/./novel.epub".to_owned(), here.join("tests")),
    ] {
        let mut opened = PathBuf::new();
        let _ = text_after(&file, |path| opened = path.to_owned());
        assert_eq!(opened, folder.join("novel.epub"), "{file}");
    }
}

#[cfg(unix)]
#[test]
fn the_parent_folder_of_a_link_is_the_parent_of_its_target() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    std::fs::create_dir_all(root.join("disk/Comics")).unwrap();
    std::fs::create_dir_all(root.join("disk/Books")).unwrap();
    std::os::unix::fs::symlink(root.join("disk/Comics"), root.join("link")).unwrap();
    std::fs::write(root.join("disk/Books/rules.json"), "text").unwrap();
    let file = root.join("link/../Books/rules.json");
    let mut opened = PathBuf::new();
    let text = text_after(file.to_str().unwrap(), |path| opened = path.to_owned());
    assert_eq!(opened, root.join("disk/Books/rules.json"));
    assert_eq!(text.unwrap(), "text");
}

#[cfg(unix)]
#[test]
fn a_named_pipe_goes_to_the_add_and_stops_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let pipe = dir.path().join("book.epub");
    let status = std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .unwrap();
    assert!(status.success());
    let (sender, receiver) = std::sync::mpsc::channel();
    let files = vec![pipe.clone()];
    std::thread::spawn(move || sender.send(readable(files)));
    let (kept, refused) = receiver
        .recv_timeout(std::time::Duration::from_secs(20))
        .expect("the call waits for a writer of the pipe");
    assert_eq!(kept, [pipe]);
    assert!(refused.is_empty());
}
