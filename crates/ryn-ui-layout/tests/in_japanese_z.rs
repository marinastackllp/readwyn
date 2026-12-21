//! The Sync screen in Japanese: the fault Z1 of the first review of the other languages
//! (`docs/ui/text.md`, "The check of the screens in each language"). The language of a
//! process is set once, before its first text, so these tests have a binary of their own.
//! Each test sets Japanese at its start: the call is a no-op after the first.

mod common;

use common::*;
use gpui::TestAppContext;
use ryn_api::*;

fn in_japanese() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ja".to_owned(),
        wanted: "ja".to_owned(),
    });
    assert_eq!(
        ryn_text::language(),
        "ja",
        "the texts of this process are Japanese"
    );
}

/// Z1: the line of the books that only the device has is one sentence: the count, in bold,
/// and its particle with no space between them ("3冊がKobo Clara 2Eにあり…"). The words
/// give the space, not a gap of the layout.
#[test]
fn the_count_of_the_books_only_on_the_device_has_no_space_before_its_particle() {
    in_japanese();
    let books = ryn_text::text!("sync-books", count = 3);
    let (line, bold) = ryn_view::sync::device_only_head(3, "Kobo Clara 2E", "Home library");
    assert_eq!(line, "3冊がKobo Clara 2Eにあり、Home libraryにはありません");
    assert_eq!(&line[bold], books);
}

/// Z1: the Sync screen draws the line as one text, not as the count and the rest of the line
/// side by side with a gap between them.
#[test]
fn the_sync_screen_draws_the_line_of_the_books_only_on_the_device_as_one_text() {
    in_japanese();
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.devices = vec![kobo()];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: ["a", "b", "c"]
            .map(|name| device_book(name, "Rakuten Kobo", &format!("{name}.epub")))
            .to_vec(),
        registered: None,
        not_yet_added: 0,
    });
    let (_view, vcx) = open_sync(&mut cx, fake);
    settle(vcx);
    let books = ryn_text::text!("sync-books", count = 3);
    let texts = read_texts(&tree(vcx), "がKobo Clara 2Eにあり");
    assert!(!texts.is_empty(), "the line shows");
    for text in &texts {
        assert!(text.starts_with(&books), "“{text}” starts with “{books}”");
    }
}
