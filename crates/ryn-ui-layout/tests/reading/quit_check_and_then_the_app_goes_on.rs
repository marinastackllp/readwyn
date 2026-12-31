use std::time::Duration;

use crate::common;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::{BookId, JobState};
use ryn_ui::LibraryWindow;

use crate::book_page_end_of_app::{
    Computer, end, show_highlights_tab, show_notebook, type_note, type_review,
};
use crate::common::quit_while_importing::import;
use crate::quit_question_and_a_typed_text::TYPED;
use crate::quit_while_importing::alert_open;
use crate::reader_note_end_of_app as reader;

type View = Entity<LibraryWindow>;
type Way = fn(&View, &mut VisualTestContext);

const PAGES: [(&str, Way); 2] = [
    ("Notebook", show_notebook),
    ("Highlights tab", show_highlights_tab),
];

fn fill_disk(computer: &Computer, is_full: bool) {
    *computer.disk_is_full.lock().unwrap() = is_full;
}

fn check_passes(view: &View, vcx: &mut VisualTestContext) {
    vcx.executor().set_block_on_ticks(1000..=1000);
    assert!(update(view, vcx, |v, w, cx| v.close_may_go_on(w, cx)));
}

fn quit_that_loses_the_review(computer: &Computer, view: &View, vcx: &mut VisualTestContext) {
    vcx.executor().set_block_on_ticks(1000..=1000);
    *computer.review_fails.lock().unwrap() = true;
    fill_disk(computer, true);
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    let asked = title(view, vcx);
    assert_eq!(asked.as_deref(), Some("Your review is not saved."));
}

fn cancel_note(view: &View, vcx: &mut VisualTestContext) {
    // `update` lets a check that runs end before the frame that shows the cancel.
    view.update_in(vcx, |v, w, cx| v.cancel_annotation_edit(0, w, cx));
    settle(vcx);
}

fn has_editor(view: &View, vcx: &mut VisualTestContext) -> bool {
    view.read_with(vcx, |v, _| v.annotation_editor(0).is_some())
}

fn shown_note(view: &View, vcx: &mut VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, _| {
        v.state.book.dialog_annotation(0).unwrap().note.clone()
    })
}

fn title(view: &View, vcx: &mut VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, _| v.state.quit_alert())
        .map(|(title, _)| title)
}

#[test]
fn a_note_that_the_user_discards_after_a_check_is_in_no_place() {
    for (page, show) in PAGES {
        let computer = Computer::new();
        computer.set_note("Old. ");
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        show(&view, vcx);
        type_note(&view, vcx, TYPED);
        check_passes(&view, vcx);
        assert_eq!(computer.waiting().len(), 1, "{page}");
        cancel_note(&view, vcx);
        assert_eq!(computer.waiting(), [], "{page}");

        check_passes(&view, vcx);
        end(true, view, vcx);
        assert_eq!(computer.waiting(), [], "{page}");
        assert_eq!(computer.note().as_deref(), Some("Old. "), "{page}");
    }
}

#[test]
fn a_note_of_the_reader_and_a_review_that_the_user_discards_after_a_check_are_in_no_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx, computer) = reader::Computer::start(&mut cx);
    reader::type_note(&computer, &view, vcx, TYPED);
    check_passes(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.cancel_note(cx));
    end(true, view, vcx);
    assert_eq!(computer.waiting(), []);
    assert_eq!(computer.note(), None);

    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    type_review(&view, vcx, "Calm");
    check_passes(&view, vcx);
    press(vcx, "secondary-a");
    press(vcx, "backspace");
    end(true, view, vcx);
    assert_eq!(computer.waiting(), []);
    assert_eq!(computer.review(), None);
}

#[test]
fn a_note_that_the_user_discards_while_the_disk_is_full_goes_at_the_end_of_the_app_or_before() {
    for beside in [None, Some("Calm")] {
        let computer = Computer::new();
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        if let Some(review) = beside {
            *computer.review_fails.lock().unwrap() = true;
            type_review(&view, vcx, review);
        }
        show_highlights_tab(&view, vcx);
        type_note(&view, vcx, TYPED);
        check_passes(&view, vcx);
        fill_disk(&computer, true);
        cancel_note(&view, vcx);
        // The app removes the file if no other text is in it.
        let left = if beside.is_some() { 2 } else { 0 };
        assert_eq!(computer.waiting().len(), left, "beside: {beside:?}");
        fill_disk(&computer, false);
        *computer.review_fails.lock().unwrap() = false;
        end(true, view, vcx);
        assert_eq!(computer.waiting(), []);
        assert_eq!(computer.note(), None);
        assert_eq!(computer.review().as_deref(), beside);
    }
}

#[test]
fn a_note_of_the_notebook_that_only_the_library_took_shows_as_saved() {
    assert_a_note_that_only_the_library_took_shows_as_saved(show_notebook);
}

#[test]
fn a_note_that_only_the_library_took_shows_as_saved() {
    assert_a_note_that_only_the_library_took_shows_as_saved(show_highlights_tab);
}

fn assert_a_note_that_only_the_library_took_shows_as_saved(show: Way) {
    let computer = Computer::new();
    computer.set_note("Old. ");
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show(&view, vcx);
    type_note(&view, vcx, TYPED);
    fill_disk(&computer, true);
    check_passes(&view, vcx);
    settle(vcx);
    let typed = Some(format!("Old. {TYPED}"));
    assert!(!has_editor(&view, vcx));
    assert_eq!(shown_note(&view, vcx), typed);
    end(true, view, vcx);
    assert_eq!(computer.note(), typed);
}

#[test]
fn a_note_of_the_reader_that_only_the_library_took_shows_as_saved() {
    let mut cx = TestAppContext::single();
    let (view, vcx, computer) = reader::Computer::start(&mut cx);
    reader::type_note(&computer, &view, vcx, TYPED);
    *computer.disk_is_full.lock().unwrap() = true;
    check_passes(&view, vcx);
    settle(vcx);
    let edited = read_reader(&view, vcx, |r| r.model.edited_highlight());
    assert_eq!(edited, None);
    assert_eq!(computer.note().as_deref(), Some(TYPED));
}

#[test]
fn a_review_that_only_the_library_took_shows_as_saved() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    type_review(&view, vcx, "Calm");
    fill_disk(&computer, true);
    check_passes(&view, vcx);
    assert!(view.read_with(vcx, |v, _| {
        v.state.book.review.unsaved_saves("Calm").is_empty()
    }));
}

// Four of the eight cases are sufficient: they have each pair of two values.
#[test]
fn a_note_of_the_notebook_typed_on_after_a_check_is_in_the_library_one_time() {
    assert_the_library_has_the_note_one_time(show_notebook, false, false);
}

#[test]
fn a_note_typed_on_and_saved_after_a_check_is_in_the_library_one_time() {
    assert_the_library_has_the_note_one_time(show_highlights_tab, false, true);
}

#[test]
fn a_note_typed_on_after_a_check_with_a_full_disk_is_in_the_library_one_time() {
    assert_the_library_has_the_note_one_time(show_highlights_tab, true, false);
}

#[test]
fn a_note_of_the_notebook_saved_after_a_check_with_a_full_disk_is_in_the_library_one_time() {
    assert_the_library_has_the_note_one_time(show_notebook, true, true);
}

fn assert_the_library_has_the_note_one_time(show: Way, full: bool, saves: bool) {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show(&view, vcx);
    type_note(&view, vcx, TYPED);
    fill_disk(&computer, full);
    check_passes(&view, vcx);
    let typed = format!("{TYPED}s");
    if full {
        type_note(&view, vcx, "s");
    } else {
        vcx.simulate_input("s");
        assert_eq!(computer.waiting(), [Some(typed.clone())]);
    }
    fill_disk(&computer, false);
    if saves {
        update(&view, vcx, |v, w, cx| v.save_annotation(0, w, cx));
    }
    end(true, view, vcx);
    assert_eq!(computer.note(), Some(typed));
    assert_eq!(computer.waiting(), []);
}

fn cancel_keeps_the_note(old: Option<&str>, saves_first: bool, library_goes: bool) {
    let computer = Computer::new();
    if let Some(old) = old {
        computer.set_note(old);
    }
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    type_review(&view, vcx, "Calm");
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    if saves_first {
        computer.fail(true);
        update(&view, vcx, |v, w, cx| v.save_annotation(0, w, cx));
        computer.fail(false);
    }
    quit_that_loses_the_review(&computer, &view, vcx);
    computer.fail(library_goes);
    click_on(vcx, "quit-alert-cancel");
    let typed = Some(format!("{}{TYPED}", old.unwrap_or_default()));
    assert_eq!(computer.note(), typed);
    assert_eq!(shown_note(&view, vcx), typed);
    assert!(!has_editor(&view, vcx), "nothing is left to discard");

    fill_disk(&computer, false);
    *computer.review_fails.lock().unwrap() = false;
    end(true, view, vcx);
    assert_eq!(computer.note(), typed);
}

#[test]
fn cancel_keeps_the_note_that_the_library_took() {
    cancel_keeps_the_note(None, false, false);
}

#[test]
fn cancel_keeps_the_changed_note_that_the_library_took() {
    cancel_keeps_the_note(Some("Old. "), false, false);
}

#[test]
fn cancel_keeps_a_note_that_the_user_saved() {
    cancel_keeps_the_note(None, true, false);
}

#[test]
fn cancel_keeps_a_changed_note_that_the_user_saved() {
    cancel_keeps_the_note(Some("Old. "), true, false);
}

#[test]
fn no_note_is_left_to_discard_if_the_library_took_it_and_then_refuses_each_change() {
    cancel_keeps_the_note(None, false, true);
}

#[test]
fn no_changed_note_is_left_to_discard_if_the_library_took_it_and_then_refuses_each_change() {
    cancel_keeps_the_note(Some("Old. "), false, true);
}

fn the_note_of_another_computer_stays(during_a_check: bool) {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    type_review(&view, vcx, "Calm");
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    let newer = Some("Newer".to_owned());
    if during_a_check {
        computer.other_note.lock().unwrap().clone_from(&newer);
    } else {
        quit_that_loses_the_review(&computer, &view, vcx);
        computer.set_note("Newer");
    }
    quit_that_loses_the_review(&computer, &view, vcx);
    click_on(vcx, "quit-alert-cancel");
    assert_eq!(computer.note(), newer);
    if has_editor(&view, vcx) {
        cancel_note(&view, vcx);
    }
    fill_disk(&computer, false);
    end(true, view, vcx);
    assert_eq!(computer.note(), newer);
}

#[test]
fn a_note_that_another_computer_writes_between_two_checks_stays() {
    the_note_of_another_computer_stays(false);
}

#[test]
fn a_note_that_another_computer_writes_during_a_check_stays() {
    the_note_of_another_computer_stays(true);
}

#[test]
fn a_typed_note_of_the_notebook_stays_if_the_page_loads_the_book_after_the_check() {
    assert_the_typed_note_stays(show_notebook);
}

#[test]
fn a_typed_note_stays_if_the_page_loads_the_book_after_the_check() {
    assert_the_typed_note_stays(show_highlights_tab);
}

fn assert_the_typed_note_stays(show: Way) {
    let computer = Computer::new();
    *computer.review_fails.lock().unwrap() = true;
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    type_review(&view, vcx, "Calm");
    show(&view, vcx);
    type_note(&view, vcx, TYPED);
    wait_for_the_watch_of_the_library(vcx);
    quit_that_loses_the_review(&computer, &view, vcx);
    let seen = |vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, _| v.state.server.seen_version.clone())
    };
    let before = seen(vcx);
    *computer.version.lock().unwrap() += 1;
    wait_for_the_watch_of_the_library(vcx);
    assert!(seen(vcx) != before, "the window saw the change");
    click_on(vcx, "quit-alert-cancel");
    update(&view, vcx, |v, _, cx| v.select_book(BookId(2), cx));
    fill_disk(&computer, false);
    end(true, view, vcx);
    assert_eq!(computer.note().as_deref(), Some(TYPED));
}

fn wait_for_the_watch_of_the_library(vcx: &mut VisualTestContext) {
    // The watch looks each two seconds.
    vcx.executor().advance_clock(Duration::from_millis(2_100));
    settle(vcx);
}

#[test]
fn a_quit_waits_for_a_slow_library_without_holding_the_window() {
    for lost in [false, true] {
        let computer = Computer::new();
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        show_highlights_tab(&view, vcx);
        type_note(&view, vcx, TYPED);
        computer.fail(lost);
        *computer.disk_is_full.lock().unwrap() = true;
        vcx.executor().set_block_on_ticks(0..=0);
        view.update_in(vcx, |v, w, cx| {
            for _ in 0..2 {
                assert!(!v.close_may_go_on(w, cx), "the check did not end yet");
            }
        });
        assert_eq!(vcx.cx.quits(), 0);
        settle(vcx);
        let asked = title(&view, vcx);
        assert_eq!(asked.as_deref(), lost.then_some("Your note is not saved."));
        assert_eq!(vcx.cx.quits(), usize::from(!lost));
    }
}

#[test]
fn a_quit_asks_about_details_that_the_user_typed_while_the_check_ran() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    vcx.executor().set_block_on_ticks(0..=0);
    view.update_in(vcx, |v, w, cx| {
        assert!(!v.close_may_go_on(w, cx), "the check did not end yet");
        v.open_edit(w, cx);
        v.edit_form_mut().expect("the sheet").values.description = "Typed".into();
        v.edit_changed(cx);
    });
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.discard_open()));
    assert_eq!(vcx.cx.quits(), 0);
}

#[test]
fn a_quit_asks_about_an_import_that_started_while_the_check_ran() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    let job = import(&view, vcx, JobState::Running);
    vcx.executor().set_block_on_ticks(0..=0);
    view.update_in(vcx, |v, w, cx| {
        assert!(!v.close_may_go_on(w, cx), "the check did not end yet");
    });
    vcx.executor().set_block_on_ticks(1000..=1000);
    *computer.jobs.lock().unwrap() = vec![job];
    settle(vcx);
    assert!(alert_open(&view, vcx));
    assert_eq!(vcx.cx.quits(), 0);
}

#[test]
fn a_note_that_the_user_changes_while_the_check_runs_is_stored_as_it_is_at_the_end() {
    let changes: [(Way, Option<&str>); 2] = [
        (cancel_note, None),
        (|_, vcx| vcx.simulate_input("s"), Some("Teas")),
    ];
    for (change, want) in changes {
        let computer = Computer::new();
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        show_highlights_tab(&view, vcx);
        type_note(&view, vcx, TYPED);
        fill_disk(&computer, true);
        vcx.executor().set_block_on_ticks(0..=0);
        view.update_in(vcx, |v, w, cx| {
            assert!(!v.close_may_go_on(w, cx), "the check did not end yet");
        });
        change(&view, vcx);
        settle(vcx);
        assert_eq!(vcx.cx.quits(), 1, "{want:?}");
        end(true, view, vcx);
        assert_eq!(computer.note().as_deref(), want);
    }
}
