use crate::book_quick_changes::{message, quit_with_check_in};
use crate::common;
use crate::common::health::{checks_of, found_details, panel, small_cover};
use crate::common::health_run_of_each_library::found_covers;
use crate::common::quit_while_a_change_of_the_library_is_open::click;
use crate::common::quit_while_importing::importing;
use crate::quit_while_importing::alert_open;

use std::time::Duration;

use common::*;
use gpui::accesskit::Role;
use gpui::{Context, Entity, TestAppContext, VisualTestContext};
use ryn_api::health::Check;
use ryn_api::{AddReport, ApiError, ApiResult, BookId, HighlightColor, LibraryId, ReadingStatus};
use ryn_ui::LibraryWindow;
use ryn_view::state::Screen;

type View = Entity<LibraryWindow>;
type Act = fn(&View, &mut VisualTestContext);

fn open_merge(view: &View, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        v.state.selection.select_all(&[BookId(1), BookId(2)]);
        v.open_merge(cx);
    });
    let form = view.read_with(vcx, |v, _| v.merge_form().cloned());
    let mut form = form.expect("the sheet is open");
    form.title = "The two novels".into();
    update(view, vcx, |v, _, cx| v.open_merge_with(form, cx));
}

fn merge(view: &View, vcx: &mut VisualTestContext) {
    open_merge(view, vcx);
    view.update(vcx, |v, cx| v.merge_now(cx));
}

fn replace_covers(view: &View, vcx: &mut VisualTestContext) {
    checks_of(view, vcx, Check::SmallCover);
    update(view, vcx, |v, window, cx| {
        let mut run = found_covers();
        run.reviewing = true;
        v.set_find_covers(run, window, cx);
    });
    click(vcx, Role::Button, "Replace 1 cover");
}

fn save_details(view: &View, vcx: &mut VisualTestContext) {
    checks_of(view, vcx, Check::MissingDetails);
    view.update_in(vcx, |v, window, cx| {
        let mut run = found_details();
        run.reviewing = true;
        v.set_fetch_details(run, window, cx);
        v.apply_details(window, cx);
    });
}

fn remove_book(view: &View, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| v.hold_book_removal(BookId(1), cx));
}

fn remove_books(view: &View, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, window, cx| {
        v.state.selection.select_all(&[BookId(1), BookId(2)]);
        v.ask_remove_selection(window, cx);
    });
    click(vcx, Role::Button, "Remove 2 books");
}

fn count_stored(fake: &Fake) -> impl Fn() -> usize + use<> {
    let merges = fake.merges.clone();
    let changes = fake.stored_changes.clone();
    let removals = fake.removals.clone();
    move || {
        merges.lock().unwrap().len()
            + changes.lock().unwrap().len()
            + removals.lock().unwrap().len()
    }
}

fn listed(view: &View, vcx: &mut VisualTestContext) -> Vec<u64> {
    view.read_with(vcx, |v, _| {
        v.state.library.rows.iter().map(|row| row.id.0).collect()
    })
}

fn a_quit_stops_with_the_message(
    fake: fn() -> Fake,
    act: Act,
    words: &str,
    is_as_before: fn(&View, &mut VisualTestContext) -> bool,
) {
    for ticks in [1000, 0] {
        let mut cx = TestAppContext::single();
        let fake = fake();
        let (stored, saves_fail) = (count_stored(&fake), fake.saves_fail.clone());
        let fails = |fails| *saves_fail.lock().unwrap() = fails;
        let (view, vcx) = open_with(&mut cx, fake);
        fails(true);
        act(&view, vcx);
        assert_ne!(message(&view, vcx).as_deref(), Some(words), "{ticks}");
        quit_with_check_in(ticks, vcx);
        assert_eq!(vcx.cx.quits(), 0, "{words} {ticks}");
        assert_eq!(message(&view, vcx).as_deref(), Some(words), "{ticks}");
        assert!(is_as_before(&view, vcx), "{words} {ticks}");
        fails(false);
        let tries_again = ticks == 0;
        if tries_again {
            act(&view, vcx);
        }
        quit_with_check_in(ticks, vcx);
        // A quit asks about a merge that does not end in its check, and about no other change here.
        let alert = view.read_with(vcx, |v, _| v.state.quit_alert());
        let is_slow_merge = tries_again && words.starts_with("The books were not merged.");
        let title = is_slow_merge.then_some("Stop the merge and quit?");
        assert_eq!(alert.as_ref().map(|(title, _)| title.as_str()), title);
        if is_slow_merge {
            assert_eq!(vcx.cx.quits(), 0);
            press_button(vcx, "Stop and quit");
            settle(vcx);
        }
        assert_eq!(vcx.cx.quits(), 1, "{words} {ticks}");
        assert_eq!(stored(), usize::from(tries_again), "{words}");
    }
}

#[test]
fn a_quit_stops_with_the_message_of_a_merge_that_the_library_refuses() {
    a_quit_stops_with_the_message(
        || Fake::new(numbered_books(2)),
        merge,
        "The books were not merged. The disk is full.",
        |view, vcx| {
            let title = |v: &LibraryWindow| v.merge_form().map(|form| form.title.clone());
            view.read_with(vcx, |v, _| title(v)).as_deref() == Some("The two novels")
        },
    );
}

#[test]
fn a_quit_stops_with_the_message_of_found_covers_that_the_library_refuses() {
    a_quit_stops_with_the_message(
        small_cover,
        replace_covers,
        "The covers were not replaced. The disk is full.",
        |view, vcx| {
            let run = |v: &LibraryWindow| v.state.covers_here().map(|run| run.found.is_some());
            view.read_with(vcx, |v, _| run(v)) == Some(true)
        },
    );
}

#[test]
fn a_quit_stops_with_the_message_of_found_details_that_the_library_refuses() {
    a_quit_stops_with_the_message(
        panel,
        save_details,
        "The details were not saved. The disk is full.",
        |view, vcx| {
            let run = |v: &LibraryWindow| v.state.details_here().map(|run| run.found.is_some());
            view.read_with(vcx, |v, _| run(v)) == Some(true)
        },
    );
}

#[test]
fn a_quit_stops_with_the_message_of_a_removal_that_the_library_refuses() {
    a_quit_stops_with_the_message(
        || Fake::new(numbered_books(2)),
        remove_book,
        "The book was not removed. The disk is full.",
        |view, vcx| listed(view, vcx) == [1, 2],
    );
}

#[test]
fn a_quit_stops_with_the_message_of_a_removal_of_many_books_that_the_library_refuses() {
    a_quit_stops_with_the_message(
        || Fake::new(numbered_books(2)),
        remove_books,
        "The books were not removed. The disk is full.",
        |view, vcx| listed(view, vcx) == [1, 2],
    );
}

#[test]
fn stop_and_quit_keeps_the_app_open_with_the_sheet_of_a_merge_that_the_library_refuses() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(2));
    let (stored, saves_fail) = (count_stored(&fake), fake.saves_fail.clone());
    let jobs = fake.jobs.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    importing(&view, vcx, &jobs);
    *saves_fail.lock().unwrap() = true;
    merge(&view, vcx);
    vcx.executor().set_block_on_ticks(1000..=1000);
    // No `settle` before the question: it lets the merge run.
    view.update_in(vcx, |v, window, cx| v.request_quit(window, cx));
    assert!(alert_open(&view, vcx));
    settle(vcx);
    assert!(!alert_open(&view, vcx), "the refusal ends the quit");
    assert_eq!(vcx.cx.quits(), 0);
    let words = "The books were not merged. The disk is full.";
    assert_eq!(message(&view, vcx).as_deref(), Some(words));
    assert!(view.read_with(vcx, |v, _| v.merge_form().is_some()));
    press(vcx, "escape");
    assert!(
        view.read_with(vcx, |v, _| v.merge_form().is_none()),
        "the sheet has the keys: {:?}",
        focused(vcx)
    );
    assert_eq!(stored(), 0);
}

#[test]
fn a_cancelled_quit_leaves_undo_to_a_removed_book() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(2));
    let (stored, jobs) = (count_stored(&fake), fake.jobs.clone());
    let (view, vcx) = open_with(&mut cx, fake);
    importing(&view, vcx, &jobs);
    remove_book(&view, vcx);
    quit_with_check_in(1000, vcx);
    assert!(alert_open(&view, vcx));
    press(vcx, "escape");
    assert!(!alert_open(&view, vcx));
    assert_eq!(stored(), 0);
    let at = bounds(vcx, "held-toast-undo 0").center();
    vcx.simulate_click(at, gpui::Modifiers::none());
    settle(vcx);
    assert_eq!(listed(&view, vcx), [1, 2]);
}

#[test]
fn a_merge_refused_at_a_quit_ends_its_failure_if_the_second_try_works() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(2));
    let saves_fail = fake.saves_fail.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    *saves_fail.lock().unwrap() = true;
    merge(&view, vcx);
    quit_with_check_in(1000, vcx);
    let refused = "The books were not merged. The disk is full.";
    assert_eq!(message(&view, vcx).as_deref(), Some(refused));
    *saves_fail.lock().unwrap() = false;
    merge(&view, vcx);
    vcx.executor().advance_clock(Duration::from_secs(20));
    settle(vcx);
    assert_eq!(message(&view, vcx), None);
}

fn hold(v: &mut LibraryWindow, result: ApiResult<()>, cx: &mut Context<LibraryWindow>) {
    v.hold_change("Held".into(), |_| result, |_, _, _| {}, |_, _| {}, cx);
}

#[test]
fn a_stored_change_does_not_hide_the_change_that_the_library_refuses_at_the_same_quit() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(numbered_books(2)));
    open_merge(&view, vcx);
    view.update(vcx, |v, cx| {
        hold(v, Err(ApiError::other("The disk is full.")), cx);
        // The fourth one sends the first one before the merge.
        for _ in 0..3 {
            hold(v, Ok(()), cx);
        }
        v.merge_now(cx);
    });
    vcx.executor().set_block_on_ticks(1000..=1000);
    // No `settle` before the quit: it lets the calls run.
    view.update_in(vcx, |v, window, cx| v.request_quit(window, cx));
    assert_eq!(message(&view, vcx).as_deref(), Some("The disk is full."));
    assert_eq!(vcx.cx.quits(), 0);
}

#[test]
fn two_refused_changes_show_one_time_each_beside_a_stored_change_at_the_same_quit() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(numbered_books(2)));
    open_merge(&view, vcx);
    view.update(vcx, |v, cx| {
        hold(v, Err(ApiError::other("The disk is full.")), cx);
        hold(v, Err(ApiError::other("The file is locked.")), cx);
        // The last two send the first two before the merge.
        for _ in 0..3 {
            hold(v, Ok(()), cx);
        }
        v.merge_now(cx);
    });
    vcx.executor().set_block_on_ticks(1000..=1000);
    view.update_in(vcx, |v, window, cx| v.request_quit(window, cx));
    let both = "The disk is full. The file is locked.";
    assert_eq!(message(&view, vcx).as_deref(), Some(both));
    assert_eq!(vcx.cx.quits(), 0);
}

#[test]
fn the_time_of_an_older_message_does_not_end_the_message_of_a_refused_change() {
    let mut cx = TestAppContext::single();
    let noted = anchored("tea", 5, 19, HighlightColor::Pink);
    let (view, vcx) = open_with(&mut cx, annotated_middlemarch(vec![noted]));
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    vcx.executor().set_block_on_ticks(1000..=1000);
    view.update_in(vcx, |v, window, cx| {
        v.delete_annotation_in(0, window, cx);
        hold(v, Err(ApiError::other("The disk is full.")), cx);
        // The fourth one sends the first one.
        for _ in 0..3 {
            hold(v, Ok(()), cx);
        }
        v.request_quit(window, cx);
    });
    vcx.executor().advance_clock(Duration::from_secs(20));
    settle(vcx);
    assert_eq!(message(&view, vcx).as_deref(), Some("The disk is full."));
    assert_eq!(vcx.cx.quits(), 0);
}

#[test]
fn the_message_of_a_second_read_does_not_hide_a_removal_refused_at_the_same_quit() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![
        finished_middlemarch(),
        detail(row(2, "Walden", &["Henry David Thoreau"])),
    ]);
    *fake.saves_fail.lock().unwrap() = true;
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    vcx.executor().set_block_on_ticks(1000..=1000);
    view.update_in(vcx, |v, window, cx| {
        v.set_status(Some(ReadingStatus::CurrentlyReading), cx);
        v.hold_book_removal(BookId(2), cx);
        v.request_quit(window, cx);
    });
    let words = "The book was not removed. The disk is full.";
    assert_eq!(message(&view, vcx).as_deref(), Some(words));
    assert_eq!(vcx.cx.quits(), 0);
}

#[test]
fn a_quit_stops_for_a_refused_removal_that_an_add_of_books_began() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(2));
    *fake.add_answer.lock().unwrap() = Some(Ok(AddReport::default()));
    *fake.saves_fail.lock().unwrap() = true;
    let (view, vcx) = open_with(&mut cx, fake);
    remove_book(&view, vcx);
    vcx.executor().set_block_on_ticks(1000..=1000);
    view.update_in(vcx, |v, window, cx| {
        v.add_files(LibraryId("home".into()), vec!["/books/a.epub".into()], cx);
        v.request_quit(window, cx);
    });
    // The add did not end, so the quit asks. The refusal then takes the place of the question.
    let alert = |v: &LibraryWindow| v.state.quit_alert().map(|(title, _)| title);
    let asks = view.read_with(vcx, |v, _| alert(v));
    assert_eq!(asks.as_deref(), Some("Stop adding books and quit?"));
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| alert(v)), None);
    let words = "The book was not removed. The disk is full. \
                 The books were not added. The disk is full.";
    assert_eq!(message(&view, vcx).as_deref(), Some(words));
    settle(vcx);
    assert_eq!(vcx.cx.quits(), 0);
    assert_eq!(listed(&view, vcx), [1, 2]);
}
