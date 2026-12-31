use crate::common;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::library3d::Library3dEvent;
use ryn_view::state::Screen;

use crate::common::library3d::text_of_the_book;
use crate::library3d::with_two_libraries;

fn with_a_book(mut fake: Fake) -> Fake {
    fake.reader = Some(text_of_the_book(None));
    fake
}

fn delete(deleted: &common::Shared<LibraryId>, id: &str, vcx: &mut VisualTestContext) {
    deleted.lock().unwrap().push(LibraryId(id.into()));
    vcx.update(|_, cx| ryn_ui::shared::publish(ryn_ui::shared::Change::Libraries, cx));
    settle(vcx);
}

fn shows_the_library(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, id: &str) {
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.library.current, Some(LibraryId(id.into())));
        assert!(v.reader.is_none(), "the book of the deleted library shows");
        assert!(v.comic.is_none(), "the comic of the deleted library shows");
        assert!(v.library3d.is_none());
        assert_eq!(v.state.screen, Screen::Library);
    });
}

fn takes_keys(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    press(vcx, &shortcut("cmd-k"));
    type_text(vcx, "dune");
    assert_eq!(
        view.read_with(vcx, |v, cx| v.search_text(cx)),
        "dune",
        "the keys of the window work"
    );
}

#[test]
fn a_deleted_library_closes_its_book_over_its_3d_library() {
    let mut cx = TestAppContext::single();
    let mut fake = with_a_book(with_two_libraries());
    fake.reader_settings.page_turn = PageTurn::None;
    let (deleted, positions) = (fake.deleted_libraries.clone(), fake.positions.clone());
    let (listening, controls) = (fake.listening.clone(), fake.listen_controls.clone());
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, w, cx| v.enter_library_3d(w, cx));
    let l3d = view.read_with(vcx, |v, _| v.library3d.clone().unwrap());
    l3d.update(vcx, |_, cx| {
        cx.emit(Library3dEvent::Read {
            book: BookId(1),
            private: false,
        })
    });
    settle(vcx);
    *listening.lock().unwrap() = Some(ListenState::default());
    update_reader(&view, vcx, |r, _, cx| r.toggle_listen(cx));
    update_reader(&view, vcx, |r, _, cx| r.next_page(cx));
    let stored = positions.lock().unwrap().len();
    assert!(!controls.lock().unwrap().contains(&ListenControl::Stop));
    delete(&deleted, "home", vcx);
    shows_the_library(&view, vcx, "work");
    takes_keys(&view, vcx);
    assert_eq!(positions.lock().unwrap().len(), stored);
    assert!(controls.lock().unwrap().contains(&ListenControl::Stop));
}

#[test]
fn a_deleted_library_closes_its_comic() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![crate::common::comic::comic_detail()]);
    fake.libraries.push(library("work", "Work library"));
    fake.comic = Some(crate::common::comic::comic(ReadingDirection::LeftToRight));
    let deleted = fake.deleted_libraries.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.comic.is_some()));
    delete(&deleted, "home", vcx);
    shows_the_library(&view, vcx, "work");
    takes_keys(&view, vcx);
}

#[test]
fn a_deleted_library_that_does_not_show_closes_its_book() {
    let mut cx = TestAppContext::single();
    let fake = with_a_book(with_two_libraries());
    let deleted = fake.deleted_libraries.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        v.select_library(LibraryId("work".into()), cx)
    });
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.reader.is_some()));
    delete(&deleted, "home", vcx);
    shows_the_library(&view, vcx, "work");
    takes_keys(&view, vcx);
}

#[test]
fn a_book_file_from_the_desktop_stays_open_when_the_library_is_deleted() {
    let mut cx = TestAppContext::single();
    let fake =
        crate::common::reader_opened_file::fake(&[("home", "Home library"), ("work", "Work")]);
    let deleted = fake.deleted_libraries.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    crate::common::reader_opened_file::double_click(&view, vcx);
    delete(&deleted, "home", vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.library.current, Some(LibraryId("work".into())));
        assert!(v.reader.is_some());
    });
}

#[gpui::test(iterations = 8)]
fn a_book_that_opens_while_its_library_is_deleted_does_not_show(cx: &mut TestAppContext) {
    let fake = with_a_book(with_two_libraries());
    let deleted = fake.deleted_libraries.clone();
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.select_book(BookId(1), cx);
        v.open_reader_as(false, cx);
        deleted.lock().unwrap().push(LibraryId("home".into()));
        ryn_ui::shared::publish(ryn_ui::shared::Change::Libraries, cx);
    });
    settle(vcx);
    shows_the_library(&view, vcx, "work");
}
