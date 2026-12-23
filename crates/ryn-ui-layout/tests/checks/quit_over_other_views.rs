//! The alert of a quit while an import from calibre runs in the app
//! (`quit_while_importing.rs`), over the views that fill the window: a book, a comic, the
//! 3D library, and the story of year in review. There Quit ended the app at once, in the
//! middle of the import, and the next start removed the new library. The close of the
//! window did nothing, and showed nothing.

use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, Focusable, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

use crate::quit_while_importing::{alert_open, importing, open_with_jobs};

type Opened<'a> = (Entity<LibraryWindow>, &'a mut VisualTestContext);

/// The window over `fake` while an import runs.
fn open_importing(cx: &mut TestAppContext, fake: Fake) -> Opened<'_> {
    let (view, vcx, jobs) = open_with_jobs(cx, fake);
    importing(&view, vcx, &jobs);
    (view, vcx)
}

fn open_first_book(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(view, vcx, |v, window, cx| v.open_reader(window, cx));
}

fn in_a_book(cx: &mut TestAppContext) -> Opened<'_> {
    let chapter = chapter(PROSE, 4, vec![]);
    let mut fake = victorian_shelf();
    fake.reader = Some((reader_book("Middlemarch", &chapter, 3), chapter));
    let (view, vcx) = open_importing(cx, fake);
    open_first_book(&view, vcx);
    assert!(view.read_with(vcx, |v, _| v.reader.is_some()), "the book");
    (view, vcx)
}

fn in_a_comic(cx: &mut TestAppContext) -> Opened<'_> {
    let mut book = row(1, "The Lantern Keeper", &["Mira Okafor"]);
    book.formats = vec![Format::Cbz];
    let mut fake = Fake::new(vec![detail(book)]);
    fake.comic = Some(ComicBook {
        book: BookId(1),
        title: "The Lantern Keeper".into(),
        pages: (1..=4)
            .map(|n| ComicPage {
                name: format!("p{n}.jpg"),
                width: 1000,
                height: 1500,
                spread: false,
            })
            .collect(),
        direction: ReadingDirection::LeftToRight,
        position: None,
        series: None,
        bookmarks: Vec::new(),
    });
    let (view, vcx) = open_importing(cx, fake);
    open_first_book(&view, vcx);
    assert!(view.read_with(vcx, |v, _| v.comic.is_some()), "the comic");
    (view, vcx)
}

fn in_the_3d_library(cx: &mut TestAppContext) -> Opened<'_> {
    let (view, vcx) = open_importing(cx, fake_3d());
    update(&view, vcx, |v, window, cx| v.enter_library_3d(window, cx));
    assert!(view.read_with(vcx, |v, _| v.library3d.is_some()), "3D");
    (view, vcx)
}

fn in_the_story(cx: &mut TestAppContext) -> Opened<'_> {
    let mut fake = victorian_shelf();
    fake.review = Some(herbert_review());
    let (view, vcx) = open_importing(cx, fake);
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    assert!(story_shows(&view, vcx), "the story");
    (view, vcx)
}

fn story_shows(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    view.read_with(vcx, |v, _| v.state.stats.story.is_some())
}

/// The alert shows, and its default button has the focus and keeps it in the next frames.
fn asks(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    assert!(alert_open(view, vcx), "the quit did not ask");
    for _ in 0..3 {
        settle(vcx);
        assert_eq!(
            focused(vcx),
            Some((Role::Button, "Keep importing".to_owned())),
            "the alert has the focus"
        );
    }
}

/// Quit asks over the view, and Escape gives the view and its control back. The close of
/// the window asks in the same way.
fn quit_and_close_ask(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    let before = focused(vcx);
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    asks(view, vcx);
    press(vcx, "escape");
    assert!(!alert_open(view, vcx), "Escape closes the alert");
    assert_eq!(focused(vcx), before, "the focus goes back");

    let goes_on = update(view, vcx, |v, window, cx| v.close_may_go_on(window, cx));
    assert!(!goes_on, "the window closed in the middle of the import");
    asks(view, vcx);
    press(vcx, "escape");
    assert!(!alert_open(view, vcx), "Escape closes the alert");
    assert_eq!(focused(vcx), before, "the focus goes back");
}

#[test]
fn a_quit_asks_over_a_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = in_a_book(&mut cx);
    quit_and_close_ask(&view, vcx);
    let reader = view.read_with(vcx, |v, _| v.reader.clone());
    let reader = reader.expect("the book stays open");
    assert!(
        reader.update_in(vcx, |r, window, cx| r.focus_handle(cx).is_focused(window)),
        "the pages have the keys again"
    );
}

#[test]
fn a_quit_asks_over_a_comic() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = in_a_comic(&mut cx);
    quit_and_close_ask(&view, vcx);
    assert!(
        view.read_with(vcx, |v, _| v.comic.is_some()),
        "the comic stays open"
    );
}

#[test]
fn a_quit_asks_over_the_story() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = in_the_story(&mut cx);
    quit_and_close_ask(&view, vcx);
    assert!(story_shows(&view, vcx), "the story stays open");
}

/// The mouse look of the 3D library hides the pointer: the alert frees it.
#[test]
fn a_quit_asks_over_the_3d_library_and_frees_the_pointer() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = in_the_3d_library(&mut cx);
    quit_and_close_ask(&view, vcx);
    let l3d = view.read_with(vcx, |v, _| v.library3d.clone());
    let l3d = l3d.expect("the 3D library stays open");
    l3d.update(vcx, |l, cx| l.lock_pointer(cx));
    settle(vcx);
    assert!(
        l3d.read_with(vcx, |l, _| l.pointer_locked()),
        "the mouse look"
    );
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    asks(&view, vcx);
    assert!(
        !l3d.read_with(vcx, |l, _| l.pointer_locked()),
        "no pointer for the buttons of the alert"
    );
}

/// "Stop and Quit" waits for the import: the window over a book says so meanwhile.
#[test]
fn the_wait_of_stop_and_quit_shows_over_a_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = in_a_book(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.state.quit.stopping = true;
        v.state.begin_call(Some("Stopping the import"));
        cx.notify();
    });
    let nodes = tree(vcx);
    assert!(
        with_role(&nodes, Role::Status)
            .iter()
            .any(|(_, name)| name == "Stopping the import…"),
        "the busy line"
    );
}
