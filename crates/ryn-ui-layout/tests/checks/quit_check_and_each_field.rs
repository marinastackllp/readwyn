use crate::common;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::{BookId, JobState};
use ryn_ui::LibraryWindow;

use crate::book_page_end_of_app::{Computer, end, show_highlights_tab, type_note, type_review};
use crate::quit_question_and_a_typed_text::TYPED;
use crate::quit_while_importing::{alert_open, import};
use crate::reader_note_end_of_app as reader;

type View = Entity<LibraryWindow>;

const OLD: &str = "Old. ";
const REVIEW: &str = "Calm";

fn quit(view: &View, vcx: &mut VisualTestContext) -> bool {
    vcx.executor().set_block_on_ticks(1000..=1000);
    update(view, vcx, |v, w, cx| v.close_may_go_on(w, cx))
}

fn note_on_both_pages<'a>(
    cx: &'a mut TestAppContext,
    in_reader: Option<&str>,
) -> (View, &'a mut VisualTestContext, reader::Computer) {
    let (view, vcx, computer) = reader::Computer::start(cx);
    computer.set_note(OLD);
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    let text = format!("{OLD}{}", in_reader.unwrap_or_default());
    reader::type_note(&computer, &view, vcx, &text);
    *computer.disk_is_full.lock().unwrap() = true;
    (view, vcx, computer)
}

#[test]
fn an_untouched_field_of_the_reader_replaces_no_text_of_the_book_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx, computer) = note_on_both_pages(&mut cx, None);
    let typed = Some(format!("{OLD}{TYPED}"));
    assert!(quit(&view, vcx));
    assert_eq!(computer.note(), typed);
    assert!(quit(&view, vcx));
    end(true, view, vcx);
    assert_eq!(computer.note(), typed);
    assert_eq!(computer.waiting(), []);
}

#[test]
fn a_text_of_the_reader_that_the_library_refused_joins_the_text_of_the_book_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx, computer) = note_on_both_pages(&mut cx, Some("In the reader"));
    *computer.refused_note.lock().unwrap() = Some("In the reader".into());
    assert!(!quit(&view, vcx));
    assert_eq!(computer.note(), Some(format!("{OLD}{TYPED}")));
    click_on(vcx, "quit-alert-cancel");
    *computer.refused_note.lock().unwrap() = None;
    assert!(quit(&view, vcx));
    end(true, view, vcx);
    let both = format!("{OLD}{TYPED}\n\n{OLD}In the reader");
    assert_eq!(computer.note(), Some(both));
}

/// The library has the text, and the window does not know it yet.
fn quit_until(view: &View, vcx: &mut VisualTestContext, library_has_it: impl Fn() -> bool) {
    vcx.executor().set_block_on_ticks(0..=0);
    view.update_in(vcx, |v, w, cx| {
        assert!(!v.close_may_go_on(w, cx), "the check did not end yet");
    });
    for _ in 0..100_000 {
        if library_has_it() {
            return;
        }
        vcx.executor().tick();
    }
    panic!("the library took no text");
}

#[test]
fn an_earlier_note_that_the_user_puts_back_on_the_page_during_a_late_check_is_the_last_one() {
    for leaves in [false, true] {
        let computer = Computer::new();
        computer.set_note(OLD);
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        show_highlights_tab(&view, vcx);
        type_note(&view, vcx, TYPED);
        *computer.disk_is_full.lock().unwrap() = true;
        quit_until(&view, vcx, || computer.note().as_deref() != Some(OLD));
        view.update_in(vcx, |v, _, cx| {
            let editor = v.annotation_editor(0).expect("the editor is open");
            editor.update(cx, |editor, cx| editor.set_text(OLD, cx));
            if leaves {
                v.select_book(BookId(2), cx);
            }
        });
        settle(vcx);
        assert_eq!(vcx.cx.quits(), 1, "leaves: {leaves}");
        end(true, view, vcx);
        assert_eq!(computer.note().as_deref(), Some(OLD), "leaves: {leaves}");
        assert_eq!(computer.waiting(), [], "leaves: {leaves}");
    }
}

#[test]
fn an_earlier_note_that_the_user_puts_back_in_the_reader_during_a_late_check_is_the_last_one() {
    for leaves in [false, true] {
        let mut cx = TestAppContext::single();
        let (view, vcx, computer) = reader::Computer::start(&mut cx);
        computer.set_note(OLD);
        reader::type_note(&computer, &view, vcx, TYPED);
        *computer.disk_is_full.lock().unwrap() = true;
        quit_until(&view, vcx, || computer.note().as_deref() == Some(TYPED));
        let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
        vcx.update(|_, cx| {
            reader.update(cx, |r, cx| {
                r.set_note_text(OLD, cx);
                if leaves {
                    r.close_book(cx);
                }
            });
        });
        drop(reader);
        settle(vcx);
        assert_eq!(vcx.cx.quits(), 1, "leaves: {leaves}");
        end(true, view, vcx);
        assert_eq!(computer.note().as_deref(), Some(OLD), "leaves: {leaves}");
    }
}

#[test]
fn an_earlier_review_that_the_user_puts_back_during_a_late_check_is_the_last_one() {
    for leaves in [false, true] {
        let computer = Computer::new();
        computer.set_review("Old.");
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        type_review(&view, vcx, REVIEW);
        *computer.disk_is_full.lock().unwrap() = true;
        quit_until(&view, vcx, || computer.review().as_deref() != Some("Old."));
        vcx.update(|window, cx| {
            for _ in REVIEW.chars() {
                window.dispatch_keystroke(gpui::Keystroke::parse("backspace").unwrap(), cx);
            }
        });
        let is_dirty = view.read_with(vcx, |v, _| v.state.book.review.dirty);
        assert!(is_dirty, "the library has another text");
        if leaves {
            view.update_in(vcx, |v, _, cx| v.select_book(BookId(2), cx));
        }
        settle(vcx);
        assert_eq!(vcx.cx.quits(), 1, "leaves: {leaves}");
        end(true, view, vcx);
        assert_eq!(
            computer.review().as_deref(),
            Some("Old."),
            "leaves: {leaves}"
        );
        assert_eq!(computer.waiting(), [], "leaves: {leaves}");
    }
}

#[test]
fn a_text_that_the_disk_has_does_not_come_back_below_the_newer_one_that_the_library_took() {
    let typed = format!("{TYPED}s");
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    assert!(quit(&view, vcx));
    assert_eq!(computer.waiting().len(), 1);
    *computer.disk_is_full.lock().unwrap() = true;
    vcx.simulate_input("s");
    assert!(quit(&view, vcx));
    assert_eq!(computer.waiting(), [], "the process can end now");
    end(true, view, vcx);
    assert_eq!(computer.waiting(), []);
    computer.start_again();
    assert_eq!(computer.note(), Some(typed));

    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    type_review(&view, vcx, REVIEW);
    assert!(quit(&view, vcx));
    *computer.disk_is_full.lock().unwrap() = true;
    vcx.simulate_input("er");
    assert!(quit(&view, vcx));
    end(true, view, vcx);
    assert_eq!(computer.waiting(), []);
    assert_eq!(computer.review(), Some(format!("{REVIEW}er")));
}

/// One update for each key: the check must not end before the last one.
fn keys_on_the_alert(vcx: &mut VisualTestContext, keys: &[&str]) {
    vcx.update(|window, cx| {
        for key in keys {
            window.draw(cx).clear();
            window.dispatch_keystroke(gpui::Keystroke::parse(key).unwrap(), cx);
        }
    });
}

#[test]
fn the_question_of_an_import_that_started_during_a_late_check_decides_the_quit() {
    let cases: [(&str, &[&str], bool, usize); 3] = [
        ("Keep importing", &["escape"], false, 0),
        ("Keep importing, and a new quit", &["escape"], true, 1),
        ("Stop and Quit", &["tab", "enter"], false, 1),
    ];
    for (answer, keys, quits_again, quits) in cases {
        let computer = Computer::new();
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        show_highlights_tab(&view, vcx);
        type_note(&view, vcx, TYPED);
        *computer.disk_is_full.lock().unwrap() = true;
        let job = import(&view, vcx, JobState::Running);
        vcx.executor().set_block_on_ticks(0..=0);
        view.update_in(vcx, |v, w, cx| {
            assert!(!v.close_may_go_on(w, cx), "the check did not end yet");
        });
        vcx.executor().set_block_on_ticks(1000..=1000);
        *computer.jobs.lock().unwrap() = vec![job];
        view.update_in(vcx, |v, w, cx| v.request_quit(w, cx));
        assert!(alert_open(&view, vcx), "{answer}");
        computer.jobs.lock().unwrap().clear();
        keys_on_the_alert(vcx, keys);
        assert!(!alert_open(&view, vcx), "{answer}");
        if quits_again {
            view.update_in(vcx, |v, w, cx| v.request_quit(w, cx));
        }
        settle(vcx);
        assert_eq!(vcx.cx.quits(), quits, "{answer}");
        assert!(!alert_open(&view, vcx), "{answer}");
        assert_eq!(computer.note().as_deref(), Some(TYPED), "{answer}");
        let has_editor = view.read_with(vcx, |v, _| v.annotation_editor(0).is_some());
        assert!(!has_editor, "{answer}: the page shows the text as stored");
    }
}

#[test]
fn a_late_check_of_two_pages_loses_no_text_if_the_user_goes_on_with_one_of_them() {
    let first = format!("{OLD}In the reader");
    let cases = [
        ("saves", first.clone(), first.clone()),
        (
            "types more and saves",
            format!("{first} more"),
            format!("{first} more"),
        ),
        ("puts the old text back", "Old.".into(), "Old.".into()),
    ];
    for (act, text, wanted) in cases {
        let mut cx = TestAppContext::single();
        let (view, vcx, computer) = note_on_both_pages(&mut cx, Some("In the reader"));
        quit_until(&view, vcx, || {
            computer
                .note()
                .is_some_and(|note| note.contains("In the reader"))
        });
        let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
        vcx.update(|_, cx| {
            reader.update(cx, |r, cx| {
                r.set_note_text(&text, cx);
                r.save_note(cx);
            });
        });
        drop(reader);
        settle(vcx);
        assert_eq!(vcx.cx.quits(), 1, "{act}");
        end(true, view, vcx);
        let both = format!("{OLD}{TYPED}\n\n{wanted}");
        assert_eq!(computer.note(), Some(both), "{act}");
    }
}

#[test]
fn a_text_of_the_book_page_is_no_text_of_the_reader() {
    let mut cx = TestAppContext::single();
    let (view, vcx, computer) = note_on_both_pages(&mut cx, Some("In the reader"));
    *computer.refused_note.lock().unwrap() = Some("In the reader".into());
    let typed = format!("{OLD}{TYPED}");
    quit_until(&view, vcx, || computer.note().as_ref() == Some(&typed));
    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    vcx.update(|_, cx| reader.update(cx, |r, cx| r.set_note_text(OLD, cx)));
    drop(reader);
    settle(vcx);
    assert_eq!(vcx.cx.quits(), 1);
    end(true, view, vcx);
    assert_eq!(computer.note(), Some(typed));
}

#[test]
fn an_old_text_put_back_after_a_late_check_that_gave_the_library_nothing_is_no_change() {
    let quits_late = |view: &View, vcx: &mut VisualTestContext| {
        vcx.executor().set_block_on_ticks(0..=0);
        view.update_in(vcx, |v, w, cx| {
            assert!(!v.close_may_go_on(w, cx), "the check did not end yet");
        });
        settle(vcx);
        assert_eq!(vcx.cx.quits(), 1);
    };
    let computer = Computer::new();
    computer.set_note(OLD);
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    quits_late(&view, vcx);
    computer.set_note("Newer");
    let editor = view.read_with(vcx, |v, _| v.annotation_editor(0));
    let editor = editor.expect("only the disk has the text");
    vcx.update(|_, cx| editor.update(cx, |editor, cx| editor.set_text(OLD, cx)));
    drop(editor);
    assert!(quit(&view, vcx));
    end(true, view, vcx);
    assert_eq!(computer.note().as_deref(), Some("Newer"));

    let mut cx = TestAppContext::single();
    let (view, vcx, computer) = reader::Computer::start(&mut cx);
    computer.set_note(OLD);
    reader::type_note(&computer, &view, vcx, TYPED);
    quits_late(&view, vcx);
    computer.set_note("Newer");
    update_reader(&view, vcx, |r, _, cx| r.set_note_text(OLD, cx));
    assert!(quit(&view, vcx));
    end(true, view, vcx);
    assert_eq!(computer.note().as_deref(), Some("Newer"));
}

#[test]
fn a_question_about_typed_details_ends_the_quit_that_waits_for_a_late_check() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    vcx.executor().set_block_on_ticks(0..=0);
    view.update_in(vcx, |v, w, cx| {
        assert!(!v.close_may_go_on(w, cx), "the check did not end yet");
        v.open_edit(w, cx);
        let form = v.edit_form_mut().expect("the sheet");
        let before = std::mem::replace(&mut form.values.description, "Typed".into());
        v.edit_changed(cx);
        v.request_quit(w, cx);
        // The user takes the change back, so no question is left.
        v.edit_form_mut().expect("the sheet").values.description = before;
        v.edit_changed(cx);
    });
    settle(vcx);
    assert_eq!(vcx.cx.quits(), 0);
}

#[test]
fn a_text_that_the_user_shortens_or_removes_during_a_late_check_of_two_pages_does_not_come_back() {
    for (text, wanted) in [("In the reader", Some("In the reader")), ("", None)] {
        let mut cx = TestAppContext::single();
        let (view, vcx, computer) = note_on_both_pages(&mut cx, Some("In the reader\n\nMore"));
        quit_until(&view, vcx, || {
            computer.note().is_some_and(|note| note.contains("More"))
        });
        let text = if text.is_empty() {
            String::new()
        } else {
            format!("{OLD}{text}")
        };
        let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
        vcx.update(|_, cx| {
            reader.update(cx, |r, cx| {
                r.set_note_text(&text, cx);
                r.save_note(cx);
            });
        });
        drop(reader);
        settle(vcx);
        end(true, view, vcx);
        let mut both = format!("{OLD}{TYPED}");
        if let Some(wanted) = wanted {
            both.push_str(&format!("\n\n{OLD}{wanted}"));
        }
        assert_eq!(computer.note(), Some(both), "the user left {text:?}");
    }
}

#[test]
fn a_text_that_the_user_removes_in_the_reader_stays_if_the_book_page_has_the_same_words() {
    let mut cx = TestAppContext::single();
    let (view, vcx, computer) = note_on_both_pages(&mut cx, Some(TYPED));
    computer.set_note("Newer");
    let both = Some(format!("Newer\n\n{OLD}{TYPED}"));
    quit_until(&view, vcx, || computer.note() == both);
    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    vcx.update(|_, cx| {
        reader.update(cx, |r, cx| {
            r.set_note_text("", cx);
            r.save_note(cx);
        });
    });
    drop(reader);
    settle(vcx);
    end(true, view, vcx);
    assert_eq!(computer.note(), both);
}
