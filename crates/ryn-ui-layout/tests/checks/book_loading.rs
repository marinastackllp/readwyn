//! GPUI's test platform runs each backend call on the thread of the test: a backend that blocks
//! would block the test. Hold a reply back with [`hold_reply`], and let it come with a refresh of
//! the library.

use crate::common;

use std::time::Duration;

use common::*;
use gpui::accesskit::Role;
use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::ui::SKELETON_DELAY;
use ryn_view::state::Screen;

fn middlemarch() -> Fake {
    Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))])
}

fn window(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (gpui::Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

/// The new request makes the reply of the running load stale, so the page waits for a later load
/// (`LibraryWindow::refresh`).
fn hold_reply(v: &mut LibraryWindow, book: BookId) {
    let _ = v.state.detail_request(book);
}

fn select_held(view: &gpui::Entity<LibraryWindow>, vcx: &mut VisualTestContext, book: BookId) {
    update(view, vcx, |v, _, cx| {
        v.select_book(book, cx);
        hold_reply(v, book);
    });
}

fn wait(vcx: &mut VisualTestContext, by: Duration) {
    vcx.executor().advance_clock(by);
    settle(vcx);
}

/// Also true if only an earlier frame drew the element.
fn shows(vcx: &mut VisualTestContext, name: &'static str) -> bool {
    vcx.debug_bounds(name).is_some()
}

fn skeleton_shows(vcx: &mut VisualTestContext) -> bool {
    live_statuses(vcx).contains(&ryn_text::message("book-loading").to_owned())
}

fn head(vcx: &mut VisualTestContext) -> [Bounds<Pixels>; 3] {
    ["book-cover", "book-title", "book-author-0"].map(|name| bounds(vcx, name))
}

#[test]
fn the_cover_the_title_and_the_authors_show_at_once_where_the_loaded_page_draws_them() {
    for larger in [
        LargerText::Off,
        LargerText::Percent150,
        LargerText::Percent200,
    ] {
        let mut cx = TestAppContext::single();
        let mut appearance = Appearance::default();
        appearance.accessibility.larger_text = larger;
        let (view, vcx) = open(&mut cx, middlemarch(), appearance, 1280., 800.);
        // The backend call of the detail has not run yet.
        view.update_in(vcx, |v, _, cx| v.select_book(BookId(1), cx));
        assert!(
            shows(vcx, "book-loading"),
            "{larger:?}: the page waits for its detail"
        );
        let loading = head(vcx);
        assert!(
            !shows(vcx, "book-facts") && !shows(vcx, "book-main"),
            "{larger:?}: nothing of the detail shows yet"
        );
        assert!(
            !shows(vcx, "book-skeleton"),
            "{larger:?}: no skeleton before the threshold"
        );
        settle(vcx);
        assert!(shows(vcx, "book-facts"), "{larger:?}: the detail came");
        assert_eq!(
            loading,
            head(vcx),
            "{larger:?}: the cover, the title, and the authors stay where they were"
        );
    }
}

#[test]
fn the_skeleton_shows_only_after_the_threshold_and_goes_when_the_detail_comes() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = window(&mut cx, middlemarch());
    select_held(&view, vcx, BookId(1));
    let loading = head(vcx);
    assert!(!shows(vcx, "book-skeleton"), "no skeleton at once");
    assert!(!skeleton_shows(vcx), "nothing says Loading at once");

    wait(vcx, SKELETON_DELAY - Duration::from_millis(1));
    assert!(
        !shows(vcx, "book-skeleton"),
        "no skeleton before the threshold"
    );

    wait(vcx, Duration::from_millis(1));
    assert!(
        shows(vcx, "book-skeleton"),
        "the skeleton after the threshold"
    );
    assert!(!shows(vcx, "book-facts"), "the detail has not come");
    assert_eq!(loading, head(vcx), "the head stays over the skeleton");
    let said = live_status(vcx, ryn_text::message("book-loading"));
    assert!(said.is_some(), "a screen reader hears Loading");
    wait(vcx, Duration::from_millis(500));
    assert_eq!(
        live_status(vcx, ryn_text::message("book-loading")),
        said,
        "the status of Loading is one node: a screen reader hears it once"
    );

    update(&view, vcx, |v, _, cx| v.refresh(cx));
    assert!(shows(vcx, "book-facts"), "the detail came");
    assert!(first_action(vcx).is_some(), "the loaded page shows");
    assert!(!skeleton_shows(vcx), "the skeleton went");
    assert_eq!(loading, head(vcx), "the head stays where it was");
}

#[test]
fn a_detail_that_comes_before_the_threshold_never_shows_the_skeleton() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = window(&mut cx, middlemarch());
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    assert!(shows(vcx, "book-facts"), "the detail came at once");
    wait(vcx, SKELETON_DELAY * 2);
    assert!(
        !shows(vcx, "book-skeleton"),
        "no skeleton after the threshold"
    );
    assert!(shows(vcx, "book-facts"), "the loaded page stays");
    assert!(!skeleton_shows(vcx), "nothing says Loading");
}

#[test]
fn a_book_that_no_list_has_shows_nothing_then_the_skeleton_with_its_head() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    fake.rows = vec![row(1, "Middlemarch", &["George Eliot"])];
    let (view, vcx) = window(&mut cx, fake);
    select_held(&view, vcx, BookId(2));
    assert!(shows(vcx, "book-loading"), "the page waits for its detail");
    for name in [
        "book-title",
        "book-cover",
        "book-skeleton",
        "book-skeleton-head",
    ] {
        assert!(
            !shows(vcx, name),
            "`{name}` does not show before the threshold"
        );
    }

    wait(vcx, SKELETON_DELAY);
    assert!(
        shows(vcx, "book-skeleton"),
        "the skeleton after the threshold"
    );
    assert!(
        shows(vcx, "book-skeleton-head"),
        "bars stand for the title and the authors"
    );
    assert!(!shows(vcx, "book-title"), "no title without a row");
    assert!(skeleton_shows(vcx), "a screen reader hears Loading");

    update(&view, vcx, |v, _, cx| v.refresh(cx));
    assert!(shows(vcx, "book-facts"), "the detail came");
    assert!(shows(vcx, "book-title"), "the title of the detail");
    assert!(!skeleton_shows(vcx), "the skeleton went with the detail");
}

#[test]
fn a_new_book_waits_its_own_threshold() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    let (view, vcx) = window(&mut cx, fake);
    select_held(&view, vcx, BookId(1));
    wait(vcx, SKELETON_DELAY);
    assert!(skeleton_shows(vcx), "the skeleton of Middlemarch");

    select_held(&view, vcx, BookId(2));
    assert!(
        find_node(vcx, Role::Label, "Persuasion").is_some(),
        "the title of Persuasion at once"
    );
    assert!(
        !skeleton_shows(vcx),
        "the skeleton of Middlemarch does not show for Persuasion"
    );
    wait(vcx, SKELETON_DELAY - Duration::from_millis(1));
    assert!(!skeleton_shows(vcx), "Persuasion waits its own threshold");
    wait(vcx, Duration::from_millis(1));
    assert!(skeleton_shows(vcx), "the skeleton of Persuasion");
}

#[test]
fn a_book_that_does_not_load_goes_back_to_the_list_with_the_reason() {
    let mut cx = TestAppContext::single();
    let fake = middlemarch();
    let fails = fake.book_fails.clone();
    let (view, vcx) = window(&mut cx, fake);
    *fails.lock().unwrap() = true;
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    wait(vcx, SKELETON_DELAY);
    assert!(!skeleton_shows(vcx), "nothing loads");
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.screen, Screen::Library);
        assert!(v.state.notices.is_error);
        assert_eq!(
            v.state.notices.message.as_deref(),
            Some("The other computer is offline.")
        );
    });
    let tile = focused(vcx);
    assert!(
        tile.as_ref()
            .is_some_and(|(_, name)| name.starts_with("Middlemarch")),
        "{tile:?}"
    );

    *fails.lock().unwrap() = false;
    select_held(&view, vcx, BookId(1));
    assert!(!skeleton_shows(vcx), "the next load waits its threshold");
    update(&view, vcx, |v, _, cx| v.refresh(cx));
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
    assert!(first_action(vcx).is_some(), "the page shows");
}

#[test]
fn a_page_that_does_not_load_again_keeps_its_book() {
    let mut cx = TestAppContext::single();
    let fake = middlemarch();
    let fails = fake.book_fails.clone();
    let (view, vcx) = window(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    *fails.lock().unwrap() = true;
    update(&view, vcx, |v, _, cx| v.refresh(cx));
    wait(vcx, SKELETON_DELAY);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.screen, Screen::Book);
        assert!(v.state.notices.is_error);
    });
    assert!(first_action(vcx).is_some(), "the page shows");
}
