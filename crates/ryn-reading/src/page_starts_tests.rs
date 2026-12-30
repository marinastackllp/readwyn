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
    let of = |library: &str, book| file(dir.path(), &LibraryId(library.into()), BookId(book));
    let path = of("home", 7);
    assert_eq!(read(&path), None);
    write(&path, &starts()).unwrap();
    assert_eq!(read(&path), Some(starts()));
    let mut later = starts();
    later.chapters[1] = None;
    write(&path, &later).unwrap();
    assert_eq!(read(&path), Some(later));
    assert_eq!(read(&of("home", 8)), None, "another book");
    assert_eq!(read(&of("work", 7)), None, "another library");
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
    let starts_over_the_file = MAX_FILE_BYTES as usize / "4294967295,".len();
    let mut chapters = vec![None; starts_over_the_file];
    chapters[0] = Some(vec![u32::MAX; starts_over_the_file]);
    let long = PageStarts {
        paths: Vec::new(),
        lengths: vec![u32::MAX; starts_over_the_file],
        chapters,
    };
    assert!(long.is_valid());
    assert!(write(&path, &long).is_err(), "a file over its limit");
    let mut unnamed = starts();
    unnamed.paths.pop();
    assert!(write(&path, &unnamed).is_err());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, serde_json::to_vec(&short).unwrap()).unwrap();
    assert_eq!(read(&path), None, "pages without an entry for each chapter");
    std::fs::write(&path, b"not json").unwrap();
    assert_eq!(read(&path), None);
    let mut padded = serde_json::to_vec(&starts()).unwrap();
    padded.resize(MAX_FILE_BYTES as usize + 1, b' ');
    std::fs::write(&path, &padded).unwrap();
    assert_eq!(read(&path), None, "a file over its limit");
}
