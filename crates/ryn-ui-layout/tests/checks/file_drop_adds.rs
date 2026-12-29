use crate::common;

use std::path::PathBuf;

use common::*;
use gpui::{
    Entity, ExternalPaths, FileDropEvent, Pixels, Point, TestAppContext, VisualTestContext, px,
};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::state::Screen;

const AT: Point<Pixels> = Point {
    x: px(640.),
    y: px(400.),
};

fn drag_over(vcx: &mut VisualTestContext, names: &[&str]) {
    let files = names.iter().map(|name| PathBuf::from("/books").join(name));
    vcx.simulate_event(FileDropEvent::Entered {
        position: AT,
        paths: ExternalPaths::for_test(files.collect::<Vec<_>>()),
    });
    settle(vcx);
}

fn drop_there(vcx: &mut VisualTestContext) {
    vcx.simulate_event(FileDropEvent::Submit { position: AT });
    vcx.simulate_event(FileDropEvent::Exited);
    settle(vcx);
}

fn overlay(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    assert_eq!(
        vcx.debug_bounds("drop-card").is_some(),
        view.read_with(vcx, |v, _| v.drop_open())
    );
    view.read_with(vcx, |v, cx| v.drop_view(cx).map(|shown| shown.title))
}

fn many_books_and_one_to_add() -> Fake {
    let fake = Fake::new(numbered_books(200));
    *fake.add_answer.lock().unwrap() = Some(Ok(AddReport {
        added: vec![BookId(200)],
        ..AddReport::default()
    }));
    fake
}

#[test]
fn a_drop_adds_the_books_but_no_other_file_ends_the_search_and_shows_the_new_book() {
    let mut cx = TestAppContext::single();
    let fake = many_books_and_one_to_add();
    let added = fake.added.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| {
        v.type_search("Persuasion", cx);
        v.go(Screen::Notebook, cx);
    });
    drag_over(vcx, &["Persuasion.epub", "Reading notes.docx", "Emma.mobi"]);
    assert_eq!(
        overlay(&view, vcx).as_deref(),
        Some("Drop to add 2 books to Home library")
    );

    drop_there(vcx);
    assert_eq!(overlay(&view, vcx), None);
    let files = ["/books/Persuasion.epub", "/books/Emma.mobi"].map(PathBuf::from);
    assert_eq!(
        *added.lock().unwrap(),
        [(LibraryId("home".into()), files.to_vec())]
    );
    view.read_with(vcx, |v, cx| {
        assert_eq!(v.state.screen, Screen::Library);
        assert_eq!(v.pulsing(), [BookId(200)]);
        assert_eq!(v.search_text(cx), "");
        assert_eq!(v.state.library.query.filter.text, None);
        let message = v.state.notices.message.clone().unwrap_or_default();
        assert!(message.contains("1 file skipped"), "{message}");
    });
    for _ in 0..4 {
        vcx.simulate_next_frame();
        settle(vcx);
    }
    assert!(
        vcx.debug_bounds("tile 200").is_some(),
        "the new book is not in view"
    );
}

#[test]
fn files_that_leave_the_window_take_the_overlay_with_them() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books());
    drag_over(vcx, &["Emma.epub"]);
    assert!(overlay(&view, vcx).is_some());
    vcx.simulate_event(FileDropEvent::Exited);
    settle(vcx);
    assert_eq!(overlay(&view, vcx), None);
}

#[test]
fn a_drop_closes_the_book_and_the_sheet_that_cover_the_library() {
    let answer = || {
        Some(Ok(AddReport {
            added: vec![BookId(2)],
            ..AddReport::default()
        }))
    };
    let mut cx = TestAppContext::single();
    let fake = two_books();
    *fake.add_answer.lock().unwrap() = answer();
    let (view, vcx) = open_short_with_highlights(&mut cx, fake, Vec::new());
    drag_over(vcx, &["Emma.epub"]);
    drop_there(vcx);
    view.read_with(vcx, |v, _| {
        assert!(v.reader.is_none());
        assert_eq!(v.state.screen, Screen::Library);
    });

    let mut cx = TestAppContext::single();
    let fake = two_books();
    *fake.add_answer.lock().unwrap() = answer();
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    view.read_with(vcx, |v, _| assert!(v.edit_form().is_some()));
    drag_over(vcx, &["Emma.epub"]);
    drop_there(vcx);
    view.read_with(vcx, |v, _| assert!(v.edit_form().is_none()));

    let mut cx = TestAppContext::single();
    let fake = sync_fake();
    *fake.add_answer.lock().unwrap() = answer();
    let (view, vcx) = open_sync(&mut cx, fake);
    update(&view, vcx, |v, window, cx| {
        v.preview_sync(MOUNT.into(), SyncDirection::FromDevice, window, cx)
    });
    view.read_with(vcx, |v, _| assert!(v.state.sync.dialog.is_some()));
    drag_over(vcx, &["Emma.epub"]);
    drop_there(vcx);
    view.read_with(vcx, |v, _| assert!(v.state.sync.dialog.is_none()));
}
