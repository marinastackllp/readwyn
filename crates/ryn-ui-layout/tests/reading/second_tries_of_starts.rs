use crate::book_quick_changes::message;
use crate::common;
use crate::common::quit_while_a_change_of_the_library_is_open::click;
use crate::listen::apply_audiobook;
use crate::quit_with_a_refused_change_of_a_list::{Act, OPEN_THE_CLASSICS};

use common::*;
use gpui::TestAppContext;
use gpui::accesskit::Role;
use ryn_api::{Appearance, AudiobookState, BookId, Scheme};

/// The library refuses the first try, and then stores another change and the second try.
fn only_a_second_try_ends_the_failure(
    fake: Fake,
    before: Act,
    (start, other): (Act, Act),
    says: &str,
) {
    let mut cx = TestAppContext::single();
    let fails = fake.saves_fail.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    before(&view, vcx);
    *fails.lock().unwrap() = true;
    start(&view, vcx);
    settle(vcx);
    assert_eq!(message(&view, vcx).as_deref(), Some(says));
    *fails.lock().unwrap() = false;
    other(&view, vcx);
    settle(vcx);
    let has_failures = |vcx: &mut gpui::VisualTestContext| {
        view.read_with(vcx, |v, _| v.state.notices.has_failures())
    };
    assert!(has_failures(vcx), "after another change: {says}");
    start(&view, vcx);
    settle(vcx);
    assert!(!has_failures(vcx), "after the second try: {says}");
}

fn make_audiobook(book: u64, view: &View, vcx: &mut gpui::VisualTestContext) {
    update(view, vcx, |v, _, cx| v.select_book(BookId(book), cx));
    let heart = natural_voice("natural-heart", "Heart", "American");
    let none = AudiobookState::None {
        voice: Some(heart.clone()),
        voices: vec![heart],
        automatic: true,
        kept: Some(12),
    };
    apply_audiobook(view, vcx, none);
    click(vcx, Role::Button, "Continue");
}

type View = gpui::Entity<ryn_ui::LibraryWindow>;

#[test]
fn only_a_second_try_of_an_audiobook_ends_its_failure() {
    for (narrated, says) in [
        (false, "The audiobook was not made. The disk is full."),
        (true, "The setting was not saved. The disk is full."),
    ] {
        let fake = two_books();
        for detail in fake.details.lock().unwrap().iter_mut() {
            detail.narrated = narrated;
        }
        only_a_second_try_ends_the_failure(
            fake,
            |_, _| {},
            (
                |view, vcx| make_audiobook(2, view, vcx),
                |view, vcx| make_audiobook(1, view, vcx),
            ),
            says,
        );
    }
}

#[test]
fn only_a_second_try_of_a_download_of_classics_ends_its_failure() {
    only_a_second_try_ends_the_failure(
        with_source(two_books(), source_entries()),
        OPEN_THE_CLASSICS,
        (
            |view, vcx| {
                update(view, vcx, |v, w, cx| v.ask_download_shown(w, cx));
                settle(vcx);
                click(vcx, Role::Button, "Download 11 books");
            },
            |view, vcx| {
                let dark = Appearance {
                    scheme: Scheme::Dark,
                    ..Appearance::default()
                };
                update(view, vcx, |v, _, cx| v.set_appearance(dark, cx));
            },
        ),
        "The downloads were not changed. The disk is full.",
    );
}
