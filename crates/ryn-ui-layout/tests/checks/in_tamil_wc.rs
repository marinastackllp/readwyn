use crate::common::*;
use gpui::TestAppContext;
use ryn_api::*;
use ryn_text::text;

fn tamil() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ta".to_owned(),
        wanted: "ta".to_owned(),
    });
    assert_eq!(
        ryn_text::language(),
        "ta",
        "the texts of this process are Tamil"
    );
}

fn drawn(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}

#[test]
fn the_footer_of_a_file_says_its_whole_sentence() {
    ryn_test_rules::own_process!();
    tamil();
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, Vec::new());
    let book = reader_book("Frankenstein", &chapter, 1);
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.libraries = vec![library("home", "Home library")];
    *fake.opening.lock().unwrap() = Some(Ok(FileOpening::Outside(Box::new(OpenFile {
        id: FileId(7),
        copy: std::path::PathBuf::from("/cache/opened-files/1/Frankenstein.epub"),
        content: FileContent::Book(ReaderBook {
            opened_from_device: None,
            book: BookId(0),
            ..book.clone()
        }),
    }))));
    fake.reader = Some((book, chapter));
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.open_book_files(
            vec![std::path::PathBuf::from("/Downloads/Frankenstein.epub")],
            cx,
        )
    });
    settle(vcx);
    update_reader(&view, vcx, |_, _, cx| cx.notify());
    settle(vcx);
    let sentence = text!("reader-file-place-not-saved-until-add");
    let line = bounds(vcx, "reader-footer");
    let end = bounds(vcx, "reader-time-left");
    assert!(
        drawn(sentence, 12.5) > 0.4 * f(line.size.width),
        "the sentence is wider than 40 % of the line {line:?}"
    );
    assert!(
        f(end.size.width) >= drawn(sentence, 12.5) - 0.5,
        "the sentence is whole: {end:?}, {} px",
        drawn(sentence, 12.5)
    );
    assert!(
        f(end.right()) <= f(line.right()) + 0.5,
        "{end:?} in {line:?}"
    );
}

#[test]
fn the_find_bar_gives_the_room_of_find_to_the_book_title() {
    ryn_test_rules::own_process!();
    tamil();
    let mut cx = TestAppContext::single();
    cx.update(ryn_ui::chrome::simulate_windows);
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, window, cx| r.open_find(window, cx));
    settle(vcx);
    let title = bounds(vcx, "reader-title");
    let bar = bounds(vcx, "find-bar");
    let contents = bounds(vcx, "reader-contents");
    assert!(
        f(title.size.width) >= drawn("Middlemarch", 13.5) - 0.5,
        "the title is whole: {title:?}"
    );
    assert!(
        f(bar.left()) >= f(title.right()) && f(bar.right()) <= f(contents.left()),
        "the find bar {bar:?} between {title:?} and {contents:?}"
    );
}
