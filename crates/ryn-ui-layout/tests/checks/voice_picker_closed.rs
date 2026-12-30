use crate::common;
use crate::languages::in_english_for_tamil;
use crate::quit_while_a_change_of_the_library_is_open::click;
use crate::quit_while_a_store_is_open::in_reader;
use crate::setting_not_stored::fake;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::settings::state::Tab;

pub type View = Entity<LibraryWindow>;
pub type Step = fn(&mut VisualTestContext);

pub const CHOICE: (Step, &str) = (
    |vcx| click(vcx, Role::RadioButton, "Emma, British"),
    "The setting was not saved. The disk is full.",
);

const REMOVAL: (Step, &str) = (
    |vcx| {
        click(vcx, Role::Button, "Remove the Natural voices");
        click(vcx, Role::Button, "Remove");
    },
    "The voices were not removed. The disk is full.",
);

pub fn open_book(cx: &mut TestAppContext, fails: bool) -> (View, &mut VisualTestContext) {
    let chapter = chapter("吾輩は猫である。", 4, vec![]);
    let mut book = reader_book("吾輩は猫である", &chapter, 0);
    book.language = Some("ja".into());
    let fake = fake();
    *fake.voice_packs.lock().unwrap() = vec![VoicePack {
        id: "natural".into(),
        quality: VoiceQuality::Natural,
        languages: vec!["ja".into()],
        size: 123_000_000,
        state: DictionaryState::Ready,
        kept: 0,
    }];
    let saves_fail = fake.saves_fail.clone();
    let (view, vcx) = open_reader(cx, fake, book, chapter, 1280., 800.);
    *saves_fail.lock().unwrap() = fails;
    (view, vcx)
}

fn alerts(vcx: &mut VisualTestContext) -> Vec<String> {
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    names_of_role(vcx, Role::Alert)
}

fn after_the_picker_of_the_reader(step: Step, fails: bool, closes_book: bool) -> Vec<String> {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fails);
    in_reader(&view, vcx, |r, cx| r.toggle_listen(cx));
    settle(vcx);
    in_reader(&view, vcx, |r, cx| r.open_voice_picker(cx));
    settle(vcx);
    step(vcx);
    if closes_book {
        in_reader(&view, vcx, |r, cx| r.close_book(cx));
    } else {
        in_reader(&view, vcx, |r, cx| r.close(cx));
    }
    let alerts = alerts(vcx);
    assert!(find_node(vcx, Role::Dialog, "Japanese voices").is_none());
    assert_eq!(view.read_with(vcx, |v, _| v.reader.is_none()), closes_book);
    alerts
}

/// The alerts of the library window, then those of Settings.
fn after_the_picker_of_settings(step: Step, closes_settings: bool) -> [Vec<String>; 2] {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_book(&mut cx, true);
    let settings = vcx
        .update(|_, cx| ryn_ui::settings::open(Some(Tab::Reading), cx))
        .expect("the Settings window opens");
    let in_settings = &mut VisualTestContext::from_window(settings.into(), vcx);
    settle(in_settings);
    let picker = settings
        .update(in_settings, |v, _, cx| v.open_speak_picker("ja".into(), cx))
        .unwrap();
    settle(in_settings);
    step(in_settings);
    picker.update(in_settings, |sheet, cx| sheet.escape(cx));
    drop(picker);
    if closes_settings {
        in_settings.update(|window, _| window.remove_window());
        return [alerts(vcx), Vec::new()];
    }
    let of_settings = alerts(in_settings);
    [alerts(vcx), of_settings]
}

fn only_a_failed_store_gives_an_alert((step, message): (Step, &str), closes_book: bool) {
    in_english_for_tamil();
    let shown = after_the_picker_of_the_reader(step, true, closes_book);
    assert_eq!(shown, [message]);
    let shown = after_the_picker_of_the_reader(step, false, closes_book);
    assert_eq!(shown, [""; 0], "{message}");
}

#[test]
fn a_choice_that_fails_after_the_picker_closed_says_so_in_the_open_book() {
    ryn_test_rules::own_process!();
    only_a_failed_store_gives_an_alert(CHOICE, false);
}

#[test]
fn a_removal_that_fails_after_the_picker_closed_says_so_in_the_open_book() {
    ryn_test_rules::own_process!();
    only_a_failed_store_gives_an_alert(REMOVAL, false);
}

#[test]
fn a_choice_that_fails_after_the_picker_and_the_book_closed_says_so_in_the_window() {
    ryn_test_rules::own_process!();
    only_a_failed_store_gives_an_alert(CHOICE, true);
}

#[test]
fn a_removal_that_fails_after_the_picker_and_the_book_closed_says_so_in_the_window() {
    ryn_test_rules::own_process!();
    only_a_failed_store_gives_an_alert(REMOVAL, true);
}

fn a_failed_store_says_so_in_one_window((step, message): (Step, &str), closes_settings: bool) {
    in_english_for_tamil();
    let mut expected = [Vec::new(), vec![message.to_owned()]];
    if closes_settings {
        expected.reverse();
    }
    let shown = after_the_picker_of_settings(step, closes_settings);
    assert_eq!(shown, expected);
}

#[test]
fn a_choice_that_fails_after_the_picker_of_settings_closed_says_so_in_settings() {
    ryn_test_rules::own_process!();
    a_failed_store_says_so_in_one_window(CHOICE, false);
}

#[test]
fn a_removal_that_fails_after_the_picker_of_settings_closed_says_so_in_settings() {
    ryn_test_rules::own_process!();
    a_failed_store_says_so_in_one_window(REMOVAL, false);
}

#[test]
fn a_choice_that_fails_after_settings_closed_says_so_in_the_window_of_the_library() {
    ryn_test_rules::own_process!();
    a_failed_store_says_so_in_one_window(CHOICE, true);
}

#[test]
fn a_removal_that_fails_after_settings_closed_says_so_in_the_window_of_the_library() {
    ryn_test_rules::own_process!();
    a_failed_store_says_so_in_one_window(REMOVAL, true);
}
