use crate::book_page_end_of_app::{Computer, show_notebook, type_note};
use crate::book_quick_changes::{message, quit_with_check_in};
use crate::common;
use crate::quit_question_and_a_typed_text::TYPED;

use std::sync::{Arc, Mutex};

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::{ApiError, BookId};
use ryn_ui::LibraryWindow;

type View = Entity<LibraryWindow>;

const FULL: &str = "The disk is full.";

/// A removal of the library window is such a held change.
#[derive(Default)]
struct Held {
    refuses: Arc<Mutex<bool>>,
    runs: Arc<Mutex<usize>>,
}

impl Held {
    fn hold(&self, view: &View, vcx: &mut VisualTestContext) {
        let (refuses, runs) = (self.refuses.clone(), self.runs.clone());
        let run = move |_: &dyn ryn_api::Backend| {
            *runs.lock().unwrap() += 1;
            match *refuses.lock().unwrap() {
                true => Err(ApiError::other(FULL)),
                false => Ok(()),
            }
        };
        update(view, vcx, |v, _, cx| {
            v.hold_change("Held".into(), run, |_, _, _| {}, |_, _| {}, cx);
        });
    }

    fn refuse(&self, refuses: bool) {
        *self.refuses.lock().unwrap() = refuses;
    }

    fn runs(&self) -> usize {
        *self.runs.lock().unwrap()
    }
}

fn asks_about_the_note(view: &View, vcx: &mut VisualTestContext) -> bool {
    let alert = view.read_with(vcx, |v, _| v.state.quit_alert());
    alert.is_some_and(|(title, _)| title == "Your note is not saved.")
}

fn undo_shows(vcx: &mut VisualTestContext) -> bool {
    settle(vcx);
    vcx.debug_bounds("held-toast-undo 0").is_some()
}

fn wait_for_the_end_of_undo(vcx: &mut VisualTestContext) {
    vcx.executor()
        .advance_clock(std::time::Duration::from_secs(6));
    settle(vcx);
}

fn type_a_note_without_a_place(cx: &mut TestAppContext) -> (View, &mut VisualTestContext) {
    let computer = Computer::new();
    let (view, vcx) = computer.start(cx);
    show_notebook(&view, vcx);
    type_note(&view, vcx, TYPED);
    computer.fail(true);
    *computer.disk_is_full.lock().unwrap() = true;
    (view, vcx)
}

#[test]
fn cancel_of_the_question_about_a_lost_note_leaves_undo_to_a_removal() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = type_a_note_without_a_place(&mut cx);
    let held = Held::default();
    held.hold(&view, vcx);
    quit_with_check_in(1000, vcx);
    assert!(asks_about_the_note(&view, vcx));
    click_on(vcx, "quit-alert-cancel");
    assert!(undo_shows(vcx));
    assert_eq!((held.runs(), vcx.cx.quits()), (0, 0));
    wait_for_the_end_of_undo(vcx);
    assert!(!undo_shows(vcx), "only the rest of its time");
    assert_eq!(held.runs(), 1);
}

#[test]
fn a_refused_rating_that_stops_the_quit_leaves_undo_to_a_removal() {
    for ticks in [1000, 0] {
        let mut cx = TestAppContext::single();
        let fake = Fake::new(numbered_books(3));
        let (fails, removals) = (fake.saves_fail.clone(), fake.removals.clone());
        let (view, vcx) = open_with(&mut cx, fake);
        update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
        update(&view, vcx, |v, _, cx| v.hold_book_removal(BookId(3), cx));
        *fails.lock().unwrap() = true;
        view.update(vcx, |v, cx| v.set_rating(Some(4), cx));
        quit_with_check_in(ticks, vcx);
        let words = "The rating of Book 1 was not saved. The disk is full.";
        assert_eq!(message(&view, vcx).as_deref(), Some(words), "{ticks}");
        assert!(undo_shows(vcx), "{ticks}");
        *fails.lock().unwrap() = false;
        assert_eq!(removals.lock().unwrap().len(), 0, "{ticks}");
        quit_with_check_in(ticks, vcx);
        assert_eq!(vcx.cx.quits(), 1, "{ticks}");
        assert_eq!(removals.lock().unwrap().len(), 1, "{ticks}");
    }
}

fn assert_quit_anyway_waits_for_a_removal(ticks: usize) {
    let mut cx = TestAppContext::single();
    let (view, vcx) = type_a_note_without_a_place(&mut cx);
    let held = Held::default();
    held.refuse(true);
    held.hold(&view, vcx);
    quit_with_check_in(1000, vcx);
    vcx.executor().set_block_on_ticks(ticks..=ticks);
    click_on(vcx, "quit-alert-lose");
    settle(vcx);
    assert_eq!((held.runs(), vcx.cx.quits()), (1, 0), "{ticks}");
    assert_eq!(message(&view, vcx).as_deref(), Some(FULL), "{ticks}");

    held.refuse(false);
    held.hold(&view, vcx);
    quit_with_check_in(1000, vcx);
    assert!(
        asks_about_the_note(&view, vcx),
        "a new quit asks again: {ticks}"
    );
    vcx.executor().set_block_on_ticks(ticks..=ticks);
    click_on(vcx, "quit-alert-lose");
    settle(vcx);
    assert!(!asks_about_the_note(&view, vcx), "one question: {ticks}");
    assert_eq!((held.runs(), vcx.cx.quits()), (2, 1), "{ticks}");
}

#[test]
fn quit_anyway_stops_with_the_message_of_a_removal_that_the_library_refuses() {
    assert_quit_anyway_waits_for_a_removal(1000);
}

#[test]
fn quit_anyway_stops_with_the_message_of_a_removal_that_the_library_refuses_late() {
    assert_quit_anyway_waits_for_a_removal(0);
}

#[test]
fn a_refused_removal_that_stops_the_quit_leaves_undo_to_the_next_one() {
    for ticks in [1000, 0] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_with(&mut cx, Fake::new(numbered_books(2)));
        let (refused, next) = (Held::default(), Held::default());
        refused.refuse(true);
        refused.hold(&view, vcx);
        next.hold(&view, vcx);
        quit_with_check_in(ticks, vcx);
        assert_eq!(message(&view, vcx).as_deref(), Some(FULL), "{ticks}");
        assert!(undo_shows(vcx), "{ticks}");
        assert_eq!((refused.runs(), next.runs()), (1, 0), "{ticks}");
        quit_with_check_in(ticks, vcx);
        assert_eq!((next.runs(), vcx.cx.quits()), (1, 1), "{ticks}");
    }
}

#[test]
fn a_removal_whose_time_ends_under_the_question_about_a_lost_note_is_stored_one_time() {
    for refuses in [false, true] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = type_a_note_without_a_place(&mut cx);
        let held = Held::default();
        held.refuse(refuses);
        held.hold(&view, vcx);
        quit_with_check_in(1000, vcx);
        assert_eq!(held.runs(), 0);
        wait_for_the_end_of_undo(vcx);
        assert_eq!(
            asks_about_the_note(&view, vcx),
            !refuses,
            "a refusal ends the quit"
        );
        let said = message(&view, vcx).is_some_and(|said| said == FULL);
        assert_eq!(said, refuses);
        if !refuses {
            click_on(vcx, "quit-alert-lose");
        }
        assert_eq!((held.runs(), vcx.cx.quits()), (1, usize::from(!refuses)));
    }
}
