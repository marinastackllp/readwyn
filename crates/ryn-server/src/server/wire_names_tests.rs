use super::*;

fn names() -> WireNames {
    WireNames::new(vec![
        (
            PathBuf::from("/srv/a/uploads/macs/1"),
            UPLOADS.to_owned(),
            true,
        ),
        (
            PathBuf::from("/srv/a/Libraries/Home"),
            "library/h".to_owned(),
            true,
        ),
        (PathBuf::from("/srv/a"), "app".to_owned(), false),
    ])
}

#[cfg(unix)]
#[test]
fn a_path_under_a_root_gets_the_name_of_the_nearest_root() {
    let value = serde_json::value::RawValue::from_string(
        r#"{"cover":"/srv/a/Libraries/Home/blobs/c.jpg","backup":"/srv/a/log.txt"}"#.to_owned(),
    )
    .unwrap();
    assert_eq!(
        names().value_to_wire(value).get(),
        r#"{"cover":"library/h/blobs/c.jpg","backup":"app/log.txt"}"#
    );
}

#[cfg(unix)]
#[test]
fn a_path_in_the_text_of_a_message_gets_its_wire_name_and_other_text_stays() {
    let value = serde_json::value::RawValue::from_string(
        r#"{"note":"/srv/a/x","runs":[{"text":"a \"b\" /srv/a/x"},"/srv/a"],"failed":[["/srv/a/b.epub","/srv/a/b.epub: no access"]],"path":"/srv/a.b/x","warnings":["in /srv/a/x"],"text":"/srv/a"}"#
            .to_owned(),
    )
    .unwrap();
    assert_eq!(
        names().value_to_wire(value).get(),
        r#"{"note":"/srv/a/x","runs":[{"text":"a \"b\" /srv/a/x"},"/srv/a"],"failed":[["app/b.epub","app/b.epub: no access"]],"path":"/srv/a.b/x","warnings":["in app/x"],"text":"/srv/a"}"#
    );
}

#[cfg(unix)]
#[test]
fn a_path_in_the_message_of_an_error_gets_its_wire_name() {
    let error = ApiError::other("/srv/a/Libraries/Home/blobs/c.jpg: no access");
    assert_eq!(
        names().error_to_wire(error).message,
        "library/h/blobs/c.jpg: no access"
    );
}

#[cfg(unix)]
#[test]
fn a_path_that_only_starts_with_the_text_of_a_root_is_not_under_it() {
    let error = ApiError::other("/srv/a/Libraries/Homework/x and /srv/ab");
    assert_eq!(
        names().error_to_wire(error).message,
        "app/Libraries/Homework/x and /srv/ab"
    );
}

#[cfg(unix)]
#[test]
fn a_path_in_json_gets_its_wire_name_with_its_escapes() {
    let names = WireNames::new(vec![(
        PathBuf::from(r#"/srv/"a"\b"#),
        "app".to_owned(),
        false,
    )]);
    let value =
        serde_json::value::RawValue::from_string(r#"["/srv/\"a\"\\b/x"]"#.to_owned()).unwrap();
    assert_eq!(names.value_to_wire(value).get(), r#"["app/x"]"#);
}

#[cfg(windows)]
#[test]
fn a_path_of_windows_gets_its_wire_name() {
    let names = WireNames::new(vec![
        (
            PathBuf::from(r"C:\srv\a\Libraries\Home"),
            "library/h".to_owned(),
            true,
        ),
        (PathBuf::from(r"C:\srv\a"), "app".to_owned(), false),
    ]);
    let value = serde_json::value::RawValue::from_string(
        r#"{"cover":"C:\\srv\\a\\Libraries\\Home\\blobs\\c.jpg","note":"C:\\srv\\a","warnings":["in C:\\srv\\a\\x"]}"#
            .to_owned(),
    )
    .unwrap();
    assert_eq!(
        names.value_to_wire(value).get(),
        r#"{"cover":"library/h\\blobs\\c.jpg","note":"C:\\srv\\a","warnings":["in app\\x"]}"#
    );
    let error = ApiError::other(r"C:\srv\a\Libraries\Homework\x and C:\srv\ab");
    assert_eq!(
        names.error_to_wire(error).message,
        r"app\Libraries\Homework\x and C:\srv\ab"
    );
    assert_eq!(
        names.resolve(Path::new(r"library/h\blobs\c.jpg")),
        Path::new(r"C:\srv\a\Libraries\Home\blobs\c.jpg")
    );
}

#[test]
fn a_wire_name_resolves_under_its_root() {
    let names = names();
    assert_eq!(
        names.resolve(Path::new("library/h/blobs/c.jpg")),
        Path::new("/srv/a/Libraries/Home/blobs/c.jpg")
    );
    assert_eq!(
        names.resolve(Path::new("uploads/d/book.epub")),
        Path::new("/srv/a/uploads/macs/1/d/book.epub")
    );
}

#[test]
fn sec_a_name_outside_the_roots_resolves_to_no_file() {
    let names = names();
    for wire in [
        "library/h/../../x",
        "uploads/../2/book.epub",
        "/srv/a/Libraries/Home/blobs/c.jpg",
        "app/log.txt",
        "library/other/x",
        "",
    ] {
        assert_eq!(names.resolve(Path::new(wire)), PathBuf::new(), "{wire}");
    }
}
