use crate::common;

use common::*;
use gpui::TestAppContext;

#[test]
fn a_book_that_opens_again_shows_its_page_numbers_at_once() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 30, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 1);
    book.chapters = (0..3).map(|i| format!("c{i}.xhtml")).collect();
    book.chapter_lengths = vec![chapter.length; 3];
    let (view, vcx) = open_reader(&mut cx, two_books(), book, chapter, 1280., 800.);
    let first = read_reader(&view, vcx, |r| r.page_line());
    wait_for_total(&view, vcx);
    let counted = read_reader(&view, vcx, |r| r.page_line());
    assert_ne!(first, counted, "the first opening shows no total at once");

    update_reader(&view, vcx, |r, _, cx| r.close(cx));
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
    update(&view, vcx, |v, window, cx| v.open_reader(window, cx));
    assert_eq!(read_reader(&view, vcx, |r| r.page_line()), counted);
}
