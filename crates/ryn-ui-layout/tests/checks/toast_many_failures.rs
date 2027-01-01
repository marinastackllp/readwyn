use crate::common::*;

use std::time::Duration;

use gpui::accesskit::{Live, Role};
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::{Appearance, HighlightColor};
use ryn_ui::LibraryWindow;
use ryn_view::state::Screen;

fn opened(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    open(cx, fake, Appearance::default(), 640., 400.)
}

/// 640 × 400 is a window of 1280 × 800 with Larger text at 200 %.
fn four_failures_fit_in_the_small_window(language: &str) {
    in_language(language);
    let mut cx = TestAppContext::single();
    let (view, vcx) = opened(&mut cx);
    let title = "Middlemarch: A Study of Provincial Life";
    let reason = ryn_text::text!("fault-disk-full");
    let shelf = "Victorian novels";
    let failures = [
        ryn_text::text!("book-rating-not-saved", title = title, reason = reason),
        ryn_text::text!("book-status-not-saved", title = title, reason = reason),
        ryn_text::text!("book-progress-not-saved", title = title, reason = reason),
        ryn_text::text!(
            "book-shelf-on-not-saved",
            title = title,
            shelf = shelf,
            reason = reason
        ),
    ];
    update(&view, vcx, |v, _, cx| {
        for failure in &failures {
            v.state.notices.error(failure.as_str());
        }
        cx.notify();
    });
    let message = view.read_with(vcx, |v, _| v.state.notices.message.clone());
    let message = message.expect("the failures show");
    for failure in &failures[..3] {
        assert!(message.contains(failure.as_str()), "{message}");
    }
    let toast = bounds(vcx, "toast");
    assert!(f(toast.top()) >= 0., "{toast:?}");
    assert!(f(toast.bottom()) <= 400., "{toast:?}");
    for part in ["toast-text", "toast-dismiss"] {
        let part = bounds(vcx, part);
        assert!(
            part.top() >= toast.top() && part.bottom() <= toast.bottom(),
            "{part:?} in {toast:?}"
        );
    }
}

#[test]
fn four_failures_fit_in_the_small_window_in_german() {
    ryn_test_rules::own_process!();
    four_failures_fit_in_the_small_window("de");
}

#[test]
fn four_failures_fit_in_the_small_window_in_tamil() {
    ryn_test_rules::own_process!();
    four_failures_fit_in_the_small_window("ta");
}

#[test]
fn two_failures_show_again_after_an_information_until_one_dismiss_ends_both() {
    for takes_undo in [false, true] {
        let mut cx = TestAppContext::single();
        let fake = annotated_middlemarch(vec![anchored("tea", 5, 19, HighlightColor::Pink)]);
        let (view, vcx) = open_a11y(&mut cx, fake, Appearance::default(), 1280., 800.);
        update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
        let both = "The rating was not saved. The status was not saved.";
        let alert = |vcx: &mut VisualTestContext| {
            let alert = find_node(vcx, Role::Alert, "The rating")?;
            let words = alert.label().or(alert.value())?;
            Some((words.to_owned(), alert.live()?))
        };
        update(&view, vcx, |v, _, cx| {
            v.state.notices.error("The rating was not saved.");
            v.state.notices.error("The status was not saved.");
            cx.notify();
        });
        let spoken = Some((both.to_owned(), Live::Assertive));
        assert_eq!(alert(vcx), spoken);

        update(&view, vcx, |v, _, cx| v.delete_annotation(0, cx));
        assert_eq!(alert(vcx), None, "the information shows for its time");
        if takes_undo {
            click_on(vcx, "undo-delete");
        } else {
            vcx.executor().advance_clock(Duration::from_secs(6));
        }
        settle(vcx);
        assert_eq!(alert(vcx), spoken, "after the Undo: {takes_undo}");

        click_on(vcx, "toast-dismiss");
        assert_eq!(view.read_with(vcx, |v, _| v.state.toast()), None);
    }
}
