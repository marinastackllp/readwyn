use super::*;

#[test]
fn the_link_of_a_book_names_its_library_and_its_id() {
    let link = BookLink {
        library: LibraryId("b7eb099ec0e14aecbb98bf00c34b766f".to_owned()),
        book: BookId(42),
    };
    let url = link.url();
    assert_eq!(url, "readwyn://book/b7eb099ec0e14aecbb98bf00c34b766f/42");
    assert_eq!(BookLink::parse(&url), Some(link));
    for other in [
        "readwyn://",
        "readwyn://server/pair",
        "readwyn://book/42",
        "readwyn://book//42",
        "readwyn://book/work/",
        "file:///book/work/42",
    ] {
        assert_eq!(BookLink::parse(other), None, "{other}");
    }
}
