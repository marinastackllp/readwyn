use super::*;

#[test]
fn the_keys_are_the_addresses_of_the_app() {
    let layout = Layout::of_the_app().unwrap();
    let hash = FileHash::new(&"a".repeat(64)).unwrap();
    assert_eq!(layout.list_key(), "book-lists/readwyn-classics.json");
    assert_eq!(layout.file_key(&hash), format!("books/{}", hash.as_str()));
    assert_eq!(layout.files_prefix(), "books/");
    assert_eq!(
        layout.list_url(),
        "https://downloads.readwyn.com/book-lists/readwyn-classics.json"
    );
}
