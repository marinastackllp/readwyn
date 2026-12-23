use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Modifiers, TestAppContext, point, px};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;

fn asked(listens: &common::Shared<ListenRequest>) -> Option<(String, u32)> {
    let listens = listens.lock().unwrap();
    let from = &listens.last()?.from;
    Some((from.chapter.clone(), from.offset))
}

#[test]
fn listen_of_the_book_menu_starts_at_the_reading_position() {
    const PLACE: u32 = 12_000;
    let chapter = chapter(PROSE, 60, vec![]);
    assert!(chapter.length > PLACE, "{}", chapter.length);
    let mut book = reader_book("Middlemarch", &chapter, 0);
    book.position = Some(ReadingPosition {
        chapter: chapter.path.clone(),
        offset: PLACE,
    });
    let mut fake = middlemarch();
    fake.reader = Some((book, chapter));
    let listens = fake.listens.clone();

    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), WIDTH, HEIGHT);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v: &mut LibraryWindow, _, cx| {
        v.toggle_menu(Menu::More, cx)
    });
    let nodes = tree(vcx);
    let (listen, _) = find_with_id(&nodes, Role::MenuItem, "Listen").expect("Listen in the menu");
    a11y_press(vcx, listen);
    settle(vcx);

    assert!(
        view.read_with(vcx, |v, _| v.reader.is_some()),
        "Listen opens the reader"
    );
    assert_eq!(asked(&listens), Some(("c.xhtml".to_owned(), PLACE)));
}

#[test]
fn listen_starts_at_the_top_of_the_view_after_a_click_on_the_next_chapter() {
    let chapter = chapter(PROSE, 2, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 0);
    book.chapters = (0..6).map(|i| format!("c{i}.xhtml")).collect();
    book.chapter_lengths = vec![chapter.length; 6];
    let mut fake = middlemarch();
    fake.reader_settings = scroll_settings();
    let listens = fake.listens.clone();

    let mut cx = TestAppContext::single();
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, WIDTH, HEIGHT);
    let next = read_reader(&view, vcx, |r| {
        r.column_pages()
            .into_iter()
            .find(|(chapter, ..)| *chapter == 1)
    });
    let (_, _, top) = next.expect("the second chapter is in the view");
    vcx.simulate_click(point(px(WIDTH / 2.), px(top + 10.)), Modifiers::none());
    settle(vcx);
    let pressed = read_reader(&view, vcx, |r| r.model.place.pressed_chapter);
    assert_eq!(
        pressed,
        Some(1),
        "the click is on the text of the second chapter"
    );

    update_reader(&view, vcx, |r, _, cx| r.toggle_listen(cx));
    let top = read_reader(&view, vcx, |r| r.current_offset().unwrap());
    assert_eq!(asked(&listens), Some(("c0.xhtml".to_owned(), top)));
}
