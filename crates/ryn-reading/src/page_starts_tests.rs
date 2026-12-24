use super::*;

fn starts() -> PageStarts {
    PageStarts {
        paths: vec!["c0.xhtml".into(), "c1.xhtml".into()],
        lengths: vec![100, 1000],
        chapters: vec![Some(vec![0]), Some(vec![0, 400, 800])],
    }
}

#[test]
fn the_kept_pages_read_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = file(dir.path(), &LibraryId("home".into()), BookId(7));
    assert!(path.ends_with("home/page-starts/7.json"));
    assert_eq!(read(&path), None);
    write(&path, &starts()).unwrap();
    assert_eq!(read(&path), Some(starts()));
    let mut later = starts();
    later.chapters[1] = None;
    write(&path, &later).unwrap();
    assert_eq!(read(&path), Some(later));
}

#[test]
fn the_pages_of_an_app_that_sends_no_paths_are_kept() {
    let dir = tempfile::tempdir().unwrap();
    let path = file(dir.path(), &LibraryId("home".into()), BookId(7));
    let sent = r#"{"lengths":[100,1000],"chapters":[[0],null]}"#;
    let pages: PageStarts = serde_json::from_str(sent).unwrap();
    write(&path, &pages).unwrap();
    assert_eq!(read(&path), Some(pages));
}

#[test]
fn pages_out_of_their_limits_are_refused_and_not_read() {
    let dir = tempfile::tempdir().unwrap();
    let path = file(dir.path(), &LibraryId("home".into()), BookId(7));
    let mut short = starts();
    short.chapters.pop();
    assert!(write(&path, &short).is_err());
    let many = PageStarts {
        paths: vec!["c0.xhtml".into()],
        lengths: vec![1],
        chapters: vec![Some(vec![0; ryn_api::MAX_PAGE_STARTS + 1])],
    };
    assert!(write(&path, &many).is_err());
    let long = PageStarts {
        paths: vec!["c".repeat(MAX_FILE_BYTES as usize)],
        lengths: vec![1],
        chapters: vec![Some(vec![0])],
    };
    assert!(write(&path, &long).is_err());
    let mut unnamed = starts();
    unnamed.paths.pop();
    assert!(write(&path, &unnamed).is_err());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, serde_json::to_vec(&short).unwrap()).unwrap();
    assert_eq!(read(&path), None, "pages without an entry for each chapter");
    std::fs::write(&path, b"not json").unwrap();
    assert_eq!(read(&path), None);
}
