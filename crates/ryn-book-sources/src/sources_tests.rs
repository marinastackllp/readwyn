use super::*;

fn hash() -> FileHash {
    FileHash::new(&"ab".repeat(32)).unwrap()
}

#[test]
fn sec_each_address_of_a_source_is_https_on_the_server_of_readwyn() {
    let sources = all_with(None);
    assert_eq!(sources.len(), 1);
    let source = &sources[0];
    assert_eq!(
        source.list_url(),
        "https://downloads.readwyn.com/book-lists/readwyn-classics.json"
    );
    assert_eq!(
        source.file_url(&hash()),
        format!("https://downloads.readwyn.com/books/{}", hash().as_str())
    );
    assert_eq!(
        source.row(),
        BookSource {
            id: "readwyn-classics".to_owned(),
            name: "Readwyn Classics".to_owned(),
            host: "downloads.readwyn.com".to_owned(),
        }
    );
}

#[test]
fn a_test_server_gives_the_list_and_the_files() {
    let sources = all_with(Some("http://127.0.0.1:4711/some/folder/list.json?x=1"));
    let source = &sources[0];
    assert_eq!(source.id(), "readwyn-classics");
    assert_eq!(source.host(), "127.0.0.1");
    assert_eq!(
        source.list_url(),
        "http://127.0.0.1:4711/some/folder/list.json?x=1"
    );
    assert_eq!(
        source.file_url(&hash()),
        format!("http://127.0.0.1:4711/books/{}", hash().as_str())
    );
}

#[test]
fn a_wrong_address_of_a_test_list_leaves_no_source() {
    for wrong in ["", "list.json", "file:///tmp/list.json", "127.0.0.1:80/x"] {
        assert!(all_with(Some(wrong)).is_empty(), "{wrong:?}");
    }
}

#[test]
fn an_unknown_source_is_an_error() {
    assert_eq!(
        find("another").unwrap_err().kind,
        ryn_api::ErrorKind::NotFound
    );
}
