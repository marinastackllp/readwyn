//! The book screen before the detail of its book comes (`BookLoading.dc.html`,
//! `BookLoadingSkeleton.dc.html`): the cover, the title, and the authors of the row show at
//! once where the loaded page draws them, and the skeleton shows only after
//! `ui::SKELETON_DELAY` (`docs/ui/components.md`, "Skeletons").
//!
//! The test platform of GPUI runs each backend call on the thread of the test, so a backend
//! that blocks in `book()` would block the test too. A test holds the reply back with
//! [`hold_reply`] instead, and lets it come with a refresh of the library.
//!
//! `debug_bounds` keeps the bounds of every element that an earlier frame drew
//! (`docs/ui/gpui.md`, "Stale debug bounds"). A selector proves that an element shows only if
//! no earlier frame of the test drew it. That the skeleton went, the tests read from the tree
//! for screen readers: its status "Loading…" comes and goes with it ([`skeleton_shows`]).

use crate::common;

use std::time::Duration;

use common::*;
use gpui::accesskit::Role;
use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::ui::SKELETON_DELAY;

/// The library of Middlemarch alone.
fn middlemarch() -> Fake {
    Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))])
}

/// The library window over `fake` at 1280 × 800, with the tree for screen readers.
fn window(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (gpui::Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

/// Asks the detail of `book` once more: the reply of the load that the selection started is
/// stale and changes nothing, so the page waits as for a slow reply. The reply of a later
/// load (`LibraryWindow::refresh` loads the detail of the selected book) counts.
fn hold_reply(v: &mut LibraryWindow, book: BookId) {
    let _ = v.state.detail_request(book);
}

/// Opens the page of `book`, with its reply held back ([`hold_reply`]).
fn select_held(view: &gpui::Entity<LibraryWindow>, vcx: &mut VisualTestContext, book: BookId) {
    update(view, vcx, |v, _, cx| {
        v.select_book(book, cx);
        hold_reply(v, book);
    });
}

/// Lets the clock of the test run on by `by`, and draws.
fn wait(vcx: &mut VisualTestContext, by: Duration) {
    vcx.executor().advance_clock(by);
    settle(vcx);
}

/// The element `name` was drawn in this frame or in an earlier one.
fn shows(vcx: &mut VisualTestContext, name: &'static str) -> bool {
    vcx.debug_bounds(name).is_some()
}

/// The skeleton shows in this frame: its status says "Loading…" to a screen reader. The
/// bars are hidden from screen readers, and their selector stays after they go.
fn skeleton_shows(vcx: &mut VisualTestContext) -> bool {
    live_statuses(vcx).contains(&ryn_text::message("book-loading").to_owned())
}

/// The cover, the title, and the first author.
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
        // The frame of the selection: the backend call of the detail has not run yet.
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
