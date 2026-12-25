use crate::common;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_ui::LibraryWindow;

use crate::book_page_end_of_app::{
    Computer, TYPED, end, show_highlights_tab, show_notebook, type_note, type_review,
};
use crate::reader_note_end_of_app as reader;

type View = Entity<LibraryWindow>;
type Way = fn(&View, &mut VisualTestContext);

const PAGES: [(&str, Way); 2] = [
    ("Notebook", show_notebook),
    ("Highlights tab", show_highlights_tab),
];

/// The disk takes the text of the check, or only the library does.
const DISK_IS_FULL: [bool; 2] = [false, true];

fn check_passes(view: &View, vcx: &mut VisualTestContext) {
    vcx.executor().set_block_on_ticks(1000..=1000);
    assert!(update(view, vcx, |v, w, cx| v.close_may_go_on(w, cx)));
}

fn cancel_note(view: &View, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, w, cx| v.cancel_annotation_edit(0, w, cx));
}

fn title(view: &View, vcx: &mut VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, _| v.state.quit_alert())
        .map(|(title, _)| title)
}

#[test]
fn a_note_that_the_user_discards_after_a_check_is_in_no_place() {
    for (page, show) in PAGES {
        for full in DISK_IS_FULL {
            let way = format!("{page}, full disk: {full}");
            let computer = Computer::new();
            computer.set_note("Old. ");
            let mut cx = TestAppContext::single();
            let (view, vcx) = computer.start(&mut cx);
            show(&view, vcx);
            type_note(&view, vcx, TYPED);
            *computer.disk_is_full.lock().unwrap() = full;
            check_passes(&view, vcx);
            assert_eq!(computer.waiting().len(), usize::from(!full), "{way}");
            *computer.disk_is_full.lock().unwrap() = false;
            cancel_note(&view, vcx);
            assert_eq!(computer.waiting(), [], "{way}");
            assert_eq!(computer.note().as_deref(), Some("Old. "), "{way}");

            check_passes(&view, vcx);
            end(true, view, vcx);
            assert_eq!(computer.waiting(), [], "{way}");
            assert_eq!(computer.note().as_deref(), Some("Old. "), "{way}");
        }
    }
}

#[test]
fn a_note_of_the_reader_and_a_review_that_the_user_discards_after_a_check_are_in_no_place() {
    for full in DISK_IS_FULL {
        let mut cx = TestAppContext::single();
        let (view, vcx, computer) = reader::Computer::start(&mut cx);
        reader::type_note(&computer, &view, vcx, TYPED);
        *computer.disk_is_full.lock().unwrap() = full;
        check_passes(&view, vcx);
        *computer.disk_is_full.lock().unwrap() = false;
        update_reader(&view, vcx, |r, _, cx| r.cancel_note(cx));
        end(true, view, vcx);
        assert_eq!(computer.waiting(), [], "full disk: {full}");
        assert_eq!(computer.note(), None, "full disk: {full}");

        let computer = Computer::new();
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        type_review(&view, vcx, "A calm book.");
        *computer.disk_is_full.lock().unwrap() = full;
        check_passes(&view, vcx);
        *computer.disk_is_full.lock().unwrap() = false;
        press(vcx, "secondary-a");
        press(vcx, "backspace");
        end(true, view, vcx);
        assert_eq!(computer.waiting(), [], "full disk: {full}");
        assert_eq!(computer.review(), None, "full disk: {full}");
    }
}

#[test]
fn a_note_that_the_user_types_on_after_a_check_is_in_the_library_one_time() {
    for (page, show) in PAGES {
        for full in DISK_IS_FULL {
            for saves in [false, true] {
                let way = format!("{page}, full disk: {full}, saves: {saves}");
                let computer = Computer::new();
                let mut cx = TestAppContext::single();
                let (view, vcx) = computer.start(&mut cx);
                show(&view, vcx);
                type_note(&view, vcx, TYPED);
                *computer.disk_is_full.lock().unwrap() = full;
                check_passes(&view, vcx);
                vcx.simulate_input(" more");
                *computer.disk_is_full.lock().unwrap() = false;
                if saves {
                    update(&view, vcx, |v, w, cx| v.save_annotation(0, w, cx));
                }
                end(true, view, vcx);
                let typed = format!("{TYPED} more");
                assert_eq!(computer.note(), Some(typed), "{way}");
                assert_eq!(computer.waiting(), [], "{way}");
            }
        }
    }
}

#[test]
fn cancel_takes_back_the_note_that_the_library_took() {
    for old in [None, Some("Old. ")] {
        for saves in [false, true] {
            let way = format!("{old:?}, saves: {saves}");
            let computer = Computer::new();
            if let Some(old) = old {
                computer.set_note(old);
            }
            let mut cx = TestAppContext::single();
            let (view, vcx) = computer.start(&mut cx);
            vcx.executor().set_block_on_ticks(1000..=1000);
            *computer.review_fails.lock().unwrap() = true;
            type_review(&view, vcx, "A calm book.");
            show_highlights_tab(&view, vcx);
            type_note(&view, vcx, TYPED);
            *computer.disk_is_full.lock().unwrap() = true;
            vcx.dispatch_action(ryn_ui::Quit);
            settle(vcx);
            let asked = title(&view, vcx);
            assert_eq!(asked.as_deref(), Some("Your review is not saved."), "{way}");
            click_on(vcx, "quit-alert-cancel");
            assert_eq!(computer.note().as_deref(), old, "{way}");
            assert_eq!(computer.waiting(), [], "{way}");

            let want = if saves {
                update(&view, vcx, |v, w, cx| v.save_annotation(0, w, cx));
                Some(format!("{}{TYPED}", old.unwrap_or_default()))
            } else {
                cancel_note(&view, vcx);
                old.map(str::to_owned)
            };
            *computer.disk_is_full.lock().unwrap() = false;
            *computer.review_fails.lock().unwrap() = false;
            end(true, view, vcx);
            assert_eq!(computer.note(), want, "{way}");
            assert_eq!(computer.review().as_deref(), Some("A calm book."), "{way}");
        }
    }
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
