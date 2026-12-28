use crate::common::*;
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

#[test]
fn the_count_of_the_books_only_on_the_device_has_no_space_before_its_particle() {
    ryn_test_rules::own_process!();
    in_japanese();
    let books = ryn_text::text!("sync-books", count = 3);
    let (line, bold) = ryn_view::sync::device_only_head(3, "Kobo Clara 2E", "Home library");
    assert_eq!(line, "3冊がKobo Clara 2Eにあり、Home libraryにはありません");
    assert_eq!(&line[bold], books);
}

#[test]
fn the_sync_screen_draws_the_line_of_the_books_only_on_the_device_as_one_text() {
    ryn_test_rules::own_process!();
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
