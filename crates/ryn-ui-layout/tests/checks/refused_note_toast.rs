use crate::common;
use crate::toast_many_failures::four_failures;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

const TYPED: &str = "She sees the town before the town sees her.";

type Kept = Arc<Mutex<Vec<RefusedNote>>>;

fn refused(text: &str) -> RefusedNote {
    RefusedNote {
        id: text.to_owned(),
        server_id: "imac".to_owned(),
        server_name: "Studio iMac".to_owned(),
        library: LibraryId("main".to_owned()),
        book: BookId(1),
        title: Some("Middlemarch".to_owned()),
        text: text.to_owned(),
        highlight: Some(Annotation {
            note: Some(text.to_owned()),
            ..highlight("h", "Prelude")
        }),
    }
}

fn open_refused<'a>(
    cx: &'a mut TestAppContext,
    text: &str,
    size: (f32, f32),
    saves_fail: bool,
) -> (Entity<LibraryWindow>, &'a mut VisualTestContext, Kept) {
    let fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Walden", &["Henry David Thoreau"])),
    ]);
    let kept = fake.refused_notes.clone();
    kept.lock().unwrap().push(refused(text));
    *fake.saves_fail.lock().unwrap() = saves_fail;
    let (view, vcx) = open_a11y(cx, fake, Appearance::default(), size.0, size.1);
    poll(vcx);
    assert!(shows(vcx), "the message shows after the first check");
    (view, vcx, kept)
}

fn poll(vcx: &mut VisualTestContext) {
    vcx.executor().advance_clock(Duration::from_secs(3));
    settle(vcx);
}

fn shows(vcx: &mut VisualTestContext) -> bool {
    vcx.debug_bounds("refused-note").is_some()
}

#[test]
fn copy_gives_the_quote_and_the_note_and_ends_the_note() {
    let mut cx = TestAppContext::single();
    let (view, vcx, kept) = open_refused(&mut cx, TYPED, (1280., 800.), false);
    click_on(vcx, "refused-note-copy");
    settle(vcx);
    let copied = vcx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(
        copied.as_deref(),
        Some(
            "“If we had a keen vision and feeling of all ordinary human life.”\n\n\
             She sees the town before the town sees her."
        )
    );
    assert_eq!(*kept.lock().unwrap(), []);
    poll(vcx);
    assert!(!shows(vcx));
    let message = view.read_with(vcx, |v, _| v.state.notices.message.clone());
    assert_eq!(message.as_deref(), Some("Copied."));
}

#[test]
fn only_its_buttons_end_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx, kept) = open_refused(&mut cx, TYPED, (1280., 800.), false);
    click_on(vcx, "refused-note-text");
    press(vcx, "escape");
    update(&view, vcx, |v, _, cx| {
        v.state.notices.error("The disk is full.");
        cx.notify();
    });
    for _ in 0..20 {
        poll(vcx);
    }
    let note = bounds(vcx, "refused-note");
    let message = bounds(vcx, "toast");
    assert!(note.bottom() <= message.top(), "{note:?} over {message:?}");
    assert_eq!(kept.lock().unwrap().len(), 1);
    click_on(vcx, "refused-note-dismiss");
    settle(vcx);
    assert_eq!(*kept.lock().unwrap(), []);
    poll(vcx);
    assert!(!shows(vcx));
    assert!(
        vcx.debug_bounds("toast").is_some(),
        "the other message stays"
    );
}

#[test]
fn a_note_that_the_disk_keeps_comes_back_after_a_dismiss() {
    let mut cx = TestAppContext::single();
    let (_view, vcx, kept) = open_refused(&mut cx, TYPED, (1280., 800.), true);
    click_on(vcx, "refused-note-dismiss");
    settle(vcx);
    poll(vcx);
    assert_eq!(kept.lock().unwrap().len(), 1);
    assert!(shows(vcx));
}

#[test]
fn the_keyboard_and_a_screen_reader_reach_the_note_and_its_buttons() {
    let mut cx = TestAppContext::single();
    let (_view, vcx, kept) = open_refused(&mut cx, TYPED, (1280., 800.), false);
    let alerts = names_of_role(vcx, Role::Alert);
    assert!(
        alerts
            .iter()
            .any(|name| name.contains("Studio iMac did not take")
                && name.contains("Middlemarch")
                && name.contains(TYPED)),
        "{alerts:?}"
    );
    assert!(tab_to_named(vcx, "Copy", 80));
    press(vcx, "tab");
    assert_eq!(focused(vcx), Some((Role::Button, "Dismiss".to_owned())));
    press(vcx, "shift-tab");
    assert_eq!(focused(vcx), Some((Role::Button, "Copy".to_owned())));
    press(vcx, "enter");
    assert_eq!(*kept.lock().unwrap(), []);
    assert!(!shows(vcx));
    let search = (Role::TextInput, "Search titles, authors, series".to_owned());
    assert_eq!(
        focused(vcx),
        Some(search),
        "the library has the focus again"
    );
}

#[test]
fn the_3d_library_has_the_focus_again_after_a_button_of_the_note() {
    for button in ["Copy", "Dismiss"] {
        let mut cx = TestAppContext::single();
        let fake = common::library3d::fake();
        fake.refused_notes.lock().unwrap().push(refused(TYPED));
        let (view, vcx) = open_with(&mut cx, fake);
        update(&view, vcx, |v, window, cx| v.enter_library_3d(window, cx));
        poll(vcx);
        let scene = focused(vcx);
        assert!(scene.is_some() && shows(vcx));
        assert!(tab_to_named(vcx, button, 80));
        press(vcx, "enter");
        assert!(!shows(vcx));
        assert_eq!(focused(vcx), scene, "{button}");
    }
}

#[test]
fn a_long_note_and_many_notes_fit_a_small_window() {
    ryn_test_rules::own_process!();
    long_notes_fit_a_small_window("en");
}

#[test]
fn a_long_note_and_many_notes_fit_a_small_window_in_german() {
    ryn_test_rules::own_process!();
    long_notes_fit_a_small_window("de");
}

#[test]
fn a_long_note_and_many_notes_fit_a_small_window_in_tamil() {
    ryn_test_rules::own_process!();
    long_notes_fit_a_small_window("ta");
}

#[test]
fn a_note_of_any_shape_stays_in_the_message_and_keeps_its_whole_text() {
    let mut cx = TestAppContext::single();
    let (_view, vcx, kept) = open_refused(&mut cx, "Short.", (640., 400.), false);
    let line = the_toast_and_its_parts_are_in_the_window(vcx);
    for text in [
        "First line.\n\nSecond line.\r\nThird line.\n".repeat(20),
        "averyverylongwordwithoutaspace".repeat(40),
        "היא רואה את העיר לפני שהעיר רואה אותה.\n".repeat(20),
    ] {
        *kept.lock().unwrap() = vec![refused(&text)];
        poll(vcx);
        let height = the_toast_and_its_parts_are_in_the_window(vcx);
        assert!((height - 3. * line).abs() < 0.5, "{height} of {text:?}");
        let spoken = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let alerts = names_of_role(vcx, Role::Alert);
        assert!(
            alerts.iter().any(|name| name.contains(&spoken)),
            "{alerts:?}"
        );
        click_on(vcx, "refused-note-copy");
        settle(vcx);
        let copied = vcx.read_from_clipboard().and_then(|item| item.text());
        assert!(
            copied
                .as_deref()
                .is_some_and(|all| all.contains(text.trim_end())),
            "{copied:?}"
        );
        assert!(!shows(vcx));
    }
}

fn long_notes_fit_a_small_window(language: &str) {
    in_language(language);
    let long = "A word and averyveryverylongwordwithoutaspace.\n".repeat(60);
    let mut cx = TestAppContext::single();
    let (_view, vcx, kept) = open_refused(&mut cx, &long, (640., 400.), false);
    let one = the_toast_and_its_parts_are_in_the_window(vcx);
    let more = (0..9).map(|number| refused(&format!("{number} {long}")));
    kept.lock().unwrap().extend(more);
    poll(vcx);
    let ten = the_toast_and_its_parts_are_in_the_window(vcx);
    assert!(ten <= one + 0.5, "three lines at most: {ten} after {one}");
}

fn the_toast_and_its_parts_are_in_the_window(vcx: &mut VisualTestContext) -> f32 {
    let toast = bounds(vcx, "refused-note");
    assert!(
        f(toast.left()) >= 0. && f(toast.right()) <= 640.,
        "{toast:?}"
    );
    assert!(
        f(toast.top()) >= 0. && f(toast.bottom()) <= 400.,
        "{toast:?}"
    );
    for name in [
        "refused-note-message",
        "refused-note-text",
        "refused-note-copy",
        "refused-note-dismiss",
    ] {
        let part = bounds(vcx, name);
        assert!(
            part.is_contained_within(&toast),
            "{name} {part:?} in {toast:?}"
        );
    }
    f(bounds(vcx, "refused-note-text").size.height)
}

/// The note has its most lines, and the message has three failures and the number of the others.
fn a_note_and_a_message_fit_a_small_window_together(language: &str) {
    in_language(language);
    let long = "A word and averyveryverylongwordwithoutaspace.\n".repeat(60);
    let mut cx = TestAppContext::single();
    let (view, vcx, kept) = open_refused(&mut cx, &long, (640., 400.), false);
    update(&view, vcx, |v, _, cx| {
        for failure in four_failures() {
            v.state.notices.error(failure);
        }
        cx.notify();
    });
    both_rows_are_in_the_window(vcx);
    let more = (0..9).map(|number| refused(&format!("{number} {long}")));
    kept.lock().unwrap().extend(more);
    poll(vcx);
    both_rows_are_in_the_window(vcx);
}

fn both_rows_are_in_the_window(vcx: &mut VisualTestContext) {
    the_toast_and_its_parts_are_in_the_window(vcx);
    let (note, message) = (bounds(vcx, "refused-note"), bounds(vcx, "toast"));
    assert!(note.bottom() <= message.top(), "{note:?} over {message:?}");
    assert!(f(message.bottom()) <= 400., "{message:?}");
    for part in ["toast-text", "toast-dismiss"] {
        let part = bounds(vcx, part);
        assert!(
            part.is_contained_within(&message),
            "{part:?} in {message:?}"
        );
    }
}

#[test]
fn a_note_and_a_message_fit_a_small_window_together_in_english() {
    ryn_test_rules::own_process!();
    a_note_and_a_message_fit_a_small_window_together("en");
}

#[test]
fn a_note_and_a_message_fit_a_small_window_together_in_german() {
    ryn_test_rules::own_process!();
    a_note_and_a_message_fit_a_small_window_together("de");
}

#[test]
fn a_note_and_a_message_fit_a_small_window_together_in_tamil() {
    ryn_test_rules::own_process!();
    a_note_and_a_message_fit_a_small_window_together("ta");
}

#[test]
fn a_message_takes_no_line_from_the_note_in_a_window_of_the_least_size() {
    let long = "A word and another word.\n".repeat(60);
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_refused(&mut cx, &long, (960., 640.), false);
    let alone = bounds(vcx, "refused-note-text").size;
    update(&view, vcx, |v, _, cx| {
        v.state.notices.error("The disk is full.");
        cx.notify();
    });
    settle(vcx);
    assert!(vcx.debug_bounds("toast").is_some());
    assert_eq!(bounds(vcx, "refused-note-text").size, alone);
}
