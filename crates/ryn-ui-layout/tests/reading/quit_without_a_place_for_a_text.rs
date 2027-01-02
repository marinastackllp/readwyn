use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, Focusable, TestAppContext, VisualTestContext};
use ryn_api::{BookId, JobState};
use ryn_ui::LibraryWindow;
use ryn_view::long_tasks::LongTask;

use crate::book_page_end_of_app::{
    Computer, end, show_highlights_tab, show_notebook, type_note, type_review,
};
use crate::common::quit_while_importing::import;
use crate::quit_question_and_a_typed_text::TYPED;
use crate::reader_note_end_of_app as reader;
use crate::restart_while_importing::language_settings;

type View = Entity<LibraryWindow>;
type Way = fn(&View, &mut VisualTestContext);

const NOTE: (&str, &str) = (
    "Your note is not saved.",
    "Readwyn can’t save it in the library or on this computer. If you quit now, the note is lost.",
);

fn alert(view: &View, vcx: &mut VisualTestContext) -> Option<(String, String)> {
    let alert = view.read_with(vcx, |v, _| v.state.quit_alert());
    if let Some((title, _)) = &alert {
        vcx.update(|window, _| window.set_a11y_forced(true));
        settle(vcx);
        let nodes = tree(vcx);
        let dialogs = with_role(&nodes, Role::Dialog).into_iter();
        let shown = dialogs.filter(|(_, name)| name.starts_with(title)).count();
        assert_eq!(shown, 1, "{title}");
    }
    alert
}

fn asks_about_the_note(view: &View, vcx: &mut VisualTestContext, way: &str) {
    settle(vcx);
    let (title, text) = alert(view, vcx).unwrap_or_else(|| panic!("{way}: no alert"));
    assert_eq!((title.as_str(), text.as_str()), NOTE, "{way}");
    let quit = bounds(vcx, "quit-alert-lose");
    let cancel = bounds(vcx, "quit-alert-cancel");
    assert!(quit.top() < cancel.top(), "{way}");
    assert_eq!(vcx.cx.quits(), 0, "{way}: the app ended");
}

fn no_place(computer: &Computer, is_so: bool) {
    computer.fail(is_so);
    *computer.disk_is_full.lock().unwrap() = is_so;
}

fn quit(vcx: &mut VisualTestContext) {
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
}

fn editor_text(view: &View, vcx: &mut VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, cx| {
        let editor = v.annotation_editor(0)?;
        Some(editor.read(cx).text())
    })
}

#[test]
fn quit_in_the_notebook_asks_if_no_place_takes_a_typed_note() {
    assert_the_quit_asks(show_notebook, |_, vcx| quit(vcx));
}

#[test]
fn quit_in_the_highlights_asks_if_no_place_takes_a_typed_note() {
    assert_the_quit_asks(show_highlights_tab, |_, vcx| quit(vcx));
}

#[test]
fn the_close_of_the_window_asks_if_no_place_takes_a_typed_note() {
    assert_the_quit_asks(show_notebook, |view, vcx| {
        assert!(!update(view, vcx, |v, w, cx| v.close_may_go_on(w, cx)));
    });
}

#[test]
fn a_quit_by_the_system_asks_if_no_place_takes_a_typed_note() {
    assert_the_quit_asks(show_highlights_tab, |_, vcx| {
        assert!(!vcx.simulate_system_quit());
    });
}

fn assert_the_quit_asks(show: Way, ask: Way) {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show(&view, vcx);
    type_note(&view, vcx, TYPED);
    no_place(&computer, true);
    for _ in 0..2 {
        ask(&view, vcx);
        asks_about_the_note(&view, vcx, "the quit");
    }
    click_on(vcx, "quit-alert-cancel");
    assert_eq!(alert(&view, vcx), None);
    assert_eq!(editor_text(&view, vcx).as_deref(), Some(TYPED));

    no_place(&computer, false);
    quit(vcx);
    assert_eq!(alert(&view, vcx), None);
    assert_eq!(vcx.cx.quits(), 1);
    end(true, view, vcx);
    assert_eq!(computer.note().as_deref(), Some(TYPED));
    assert_eq!(computer.waiting(), []);
}

#[test]
fn a_quit_asks_about_a_note_of_the_reader_and_cancel_keeps_it() {
    assert_cancel_keeps_the_note_of_the_reader(false);
}

#[test]
fn a_quit_asks_about_a_note_of_the_closed_reader_and_cancel_keeps_it() {
    assert_cancel_keeps_the_note_of_the_reader(true);
}

fn assert_cancel_keeps_the_note_of_the_reader(closed: bool) {
    let mut cx = TestAppContext::single();
    let (view, vcx, computer) = reader::Computer::start(&mut cx);
    computer.fail(true);
    *computer.disk_is_full.lock().unwrap() = true;
    reader::type_note(&computer, &view, vcx, TYPED);
    if closed {
        update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    }
    quit(vcx);
    asks_about_the_note(&view, vcx, "the reader");
    press(vcx, "escape");
    assert_eq!(alert(&view, vcx), None);
    if !closed {
        let typed = update_reader(&view, vcx, |r, _, cx| {
            assert!(r.model.edited_highlight().is_some(), "the editor closed");
            r.note_text(cx)
        });
        assert_eq!(typed, TYPED);
    }
    computer.fail(false);
    if !closed {
        update_reader(&view, vcx, |r, _, cx| r.save_note(cx));
        assert_eq!(computer.note().as_deref(), Some(TYPED), "a later save");
    }
    quit(vcx);
    assert_eq!(alert(&view, vcx), None);
    assert_eq!(vcx.cx.quits(), 1);
    end(true, view, vcx);
    assert_eq!(computer.note().as_deref(), Some(TYPED));
}

#[test]
fn quit_anyway_ends_the_app_without_a_second_question() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    no_place(&computer, true);
    quit(vcx);
    asks_about_the_note(&view, vcx, "Quit");
    click_on(vcx, "quit-alert-lose");
    assert_eq!(alert(&view, vcx), None);
    assert_eq!(vcx.cx.quits(), 1);
    end(true, view, vcx);
    assert_eq!(computer.note(), None);
}

#[test]
fn a_quit_does_not_ask_if_one_place_takes_the_note() {
    for (library, disk) in [(true, false), (false, true)] {
        let computer = Computer::new();
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        show_highlights_tab(&view, vcx);
        type_note(&view, vcx, TYPED);
        computer.fail(!library);
        *computer.disk_is_full.lock().unwrap() = !disk;
        quit(vcx);
        assert_eq!(alert(&view, vcx), None, "library: {library}");
        assert_eq!(vcx.cx.quits(), 1, "library: {library}");
        end(true, view, vcx);
        let has_it = (computer.note().is_some(), computer.waiting().len());
        assert_eq!(has_it, (library, usize::from(disk)), "library: {library}");
    }
}

#[test]
fn a_quit_asks_about_a_review_that_no_place_takes() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    no_place(&computer, true);
    type_review(&view, vcx, "Calm");
    quit(vcx);
    let (title, _) = alert(&view, vcx).expect("the alert");
    assert_eq!(title, "Your review is not saved.");
    click_on(vcx, "quit-alert-cancel");

    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    quit(vcx);
    let (title, _) = alert(&view, vcx).expect("the alert");
    assert_eq!(title, "Your notes and reviews are not saved.");
    click_on(vcx, "quit-alert-cancel");

    no_place(&computer, false);
    end(true, view, vcx);
    assert_eq!(computer.review().as_deref(), Some("Calm"));
    assert_eq!(computer.note().as_deref(), Some(TYPED));
}

#[test]
fn a_note_that_the_user_emptied_does_not_stop_the_quit() {
    let computer = Computer::new();
    computer.set_note("Old");
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    update(&view, vcx, |v, window, cx| v.edit_annotation(0, window, cx));
    press(vcx, "secondary-a");
    press(vcx, "backspace");
    no_place(&computer, true);
    view.update_in(vcx, |v, window, cx| {
        v.save_annotation(0, window, cx);
        assert!(v.close_may_go_on(window, cx));
    });
}

#[test]
fn a_restart_asks_about_the_note_and_cancel_keeps_the_app() {
    assert_the_restart_asks("quit-alert-cancel", 0);
}

#[test]
fn a_restart_asks_about_the_note_and_quit_anyway_starts_the_app_again() {
    assert_the_restart_asks("quit-alert-lose", 1);
}

fn assert_the_restart_asks(button: &'static str, starts: usize) {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let settings_cx = cx.clone();
    let (view, vcx) = computer.start(&mut cx);
    let restarts = count_restarts(vcx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    no_place(&computer, true);
    press_button(language_settings(settings_cx), "Restart now");
    asks_about_the_note(&view, vcx, "Restart now");
    assert_eq!(restarts.lock().unwrap().len(), 0);
    click_on(vcx, button);
    assert_eq!(restarts.lock().unwrap().len(), starts);
    assert_eq!(vcx.cx.quits(), 0);
    quit(vcx);
    asks_about_the_note(&view, vcx, "a quit after the restart did not come");
}

#[test]
fn stop_and_quit_of_an_import_asks_about_the_note_after_the_stop() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    vcx.executor().set_block_on_ticks(1000..=1000);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    no_place(&computer, true);
    let job = import(&view, vcx, JobState::Running);
    *computer.jobs.lock().unwrap() = vec![job];
    quit(vcx);
    let (title, _) = alert(&view, vcx).expect("the alert");
    assert_eq!(title, "Stop the import from calibre and quit?");
    computer.jobs.lock().unwrap().clear();
    click_on(vcx, "quit-alert-quit");
    asks_about_the_note(&view, vcx, "Stop and Quit");
    let in_front = vcx.update(|window, _| window.is_window_active());
    assert!(in_front, "the window with the question is in front");
    click_on(vcx, "quit-alert-cancel");
    assert_eq!(editor_text(&view, vcx).as_deref(), Some(TYPED));

    quit(vcx);
    asks_about_the_note(&view, vcx, "a later quit");
    click_on(vcx, "quit-alert-lose");
    assert_eq!(vcx.cx.quits(), 1);
}

#[test]
fn the_field_of_the_note_takes_text_after_cancel() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    no_place(&computer, true);
    quit(vcx);
    click_on(vcx, "quit-alert-cancel");
    update(&view, vcx, |v, window, cx| {
        let editor = v.annotation_editor(0).expect("the editor");
        window.focus(&editor.read(cx).focus_handle(cx));
    });
    vcx.simulate_input("!");
    no_place(&computer, false);
    update(&view, vcx, |v, window, cx| v.save_annotation(0, window, cx));
    let typed = format!("{TYPED}!");
    assert_eq!(computer.note(), Some(typed));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(2), cx));
    quit(vcx);
    assert_eq!(vcx.cx.quits(), 1);
}

#[test]
fn quit_anyway_asks_about_a_task_that_began_while_the_question_showed() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    no_place(&computer, true);
    quit(vcx);
    asks_about_the_note(&view, vcx, "Quit");
    let tasks = vcx.update(|_, cx| ryn_ui::shared::long_tasks(cx));
    let _work = tasks.during(LongTask::CountWords, ryn_api::Computer::default(), |_| ());
    click_on(vcx, "quit-alert-lose");
    let (title, _) = alert(&view, vcx).expect("the count ends without a word");
    assert_eq!(title, "Stop counting words and quit?");
    assert_eq!(vcx.cx.quits(), 0);
    click_on(vcx, "quit-alert-quit");
    settle(vcx);
    assert_eq!(
        alert(&view, vcx),
        None,
        "the quit asks about the note again"
    );
    assert_eq!(vcx.cx.quits(), 1);
}
