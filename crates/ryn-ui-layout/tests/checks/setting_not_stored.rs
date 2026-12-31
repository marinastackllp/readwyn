use std::time::Duration;

use crate::common;
use crate::common::quit_while_a_change_of_the_library_is_open::click;
use crate::common::quit_while_a_store_is_open::in_reader;
use crate::languages::{in_english_for_tamil, script_fonts};

use common::*;
use gpui::accesskit::Role;
use gpui::{
    Entity, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, PlatformInput, TestAppContext,
    VisualTestContext,
};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::ReaderPanel;

type View = Entity<LibraryWindow>;
/// It leaves the reply of the store open.
type Change = fn(&View, &mut VisualTestContext);

const NOT_SAVED: &str = "The setting was not saved. The disk is full.";

type Changes = [(&'static str, Change, &'static str); 2];

const OF_THE_TEXT: Changes = [
    (
        "the text size",
        |view, vcx| {
            in_reader(view, vcx, |r, cx| {
                let settings = ReaderSettings {
                    font_size: Some(24.),
                    ..r.model.doc.settings
                };
                r.set_settings(settings, cx);
            });
        },
        NOT_SAVED,
    ),
    (
        "Not now of the offer of a font",
        |_, vcx| click(vcx, Role::Button, "Not now"),
        NOT_SAVED,
    ),
];

const OF_THE_VOICE: Changes = [
    (
        "the speed of the voice",
        |view, vcx| {
            in_reader(view, vcx, |r, cx| r.toggle_listen(cx));
            settle(vcx);
            click_on(vcx, "listen-speed");
            click(vcx, Role::MenuItemRadio, "1.5");
        },
        NOT_SAVED,
    ),
    (
        "the voice of the book",
        |view, vcx| {
            in_reader(view, vcx, |r, cx| r.toggle_listen(cx));
            settle(vcx);
            click_on(vcx, "listen-voice");
            click(vcx, Role::MenuItemRadio, "Emma, British, Natural");
        },
        NOT_SAVED,
    ),
];

const OF_THE_FONTS: Changes = [
    (
        "a new font",
        |view, vcx| {
            in_reader(view, vcx, |r, cx| {
                r.add_font_files(vec!["/fonts/booker.ttf".into()], cx)
            });
        },
        "Could not add “booker.ttf”. The disk is full.",
    ),
    (
        "the remove of a font",
        |view, vcx| {
            let font = AddedFont {
                id: 81,
                family: "Alder".into(),
                faces: vec![vec![0]],
            };
            vcx.update(|_, cx| ryn_ui::fonts::load_added(vec![font], cx))
                .expect("the font loads");
            update_reader(view, vcx, |r, _, cx| {
                r.toggle_panel(ReaderPanel::Settings, cx)
            });
            click_on(vcx, "reader-customize");
            let remove = leak(format!("reader-font-remove {}", ReaderFont::ALL.len()));
            press_without_a_reply(vcx, remove);
        },
        "The font was not removed. The disk is full.",
    ),
];

fn press_without_a_reply(vcx: &mut VisualTestContext, name: &'static str) {
    let position = bounds(vcx, name).center();
    let (button, modifiers, click_count) = (MouseButton::Left, Modifiers::none(), 1);
    vcx.update(|window, cx| {
        let down = MouseDownEvent {
            button,
            position,
            modifiers,
            click_count,
            first_mouse: false,
        };
        window.dispatch_event(PlatformInput::MouseDown(down), cx);
        let up = MouseUpEvent {
            button,
            position,
            modifiers,
            click_count,
        };
        window.dispatch_event(PlatformInput::MouseUp(up), cx);
    });
}

pub fn fake() -> Fake {
    let mut fake = middlemarch();
    *fake.script_fonts.lock().unwrap() = script_fonts(false);
    let voices = vec![
        natural_voice("natural-heart", "Heart", "American"),
        natural_voice("natural-emma", "Emma", "British"),
    ];
    let japanese = SpeakLanguage {
        language: "ja".into(),
        voice: voices.first().cloned(),
        chosen: false,
        voices,
        offer: None,
    };
    fake.speak_languages = [("ja".to_owned(), japanese)].into();
    *fake.listening.lock().unwrap() = Some(ListenState {
        status: ListenStatus::Playing,
        end: 10,
        narration: true,
        narrated: true,
        ..ListenState::default()
    });
    fake
}

fn alerts(change: Change, fails: bool, close: bool) -> Vec<String> {
    let mut cx = TestAppContext::single();
    let chapter = chapter("吾輩は猫である。", 4, vec![]);
    let mut book = reader_book("吾輩は猫である", &chapter, 0);
    book.language = Some("ja".into());
    let fake = fake();
    let saves_fail = fake.saves_fail.clone();
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    *saves_fail.lock().unwrap() = fails;
    change(&view, vcx);
    if close {
        in_reader(&view, vcx, |r, cx| r.close_book(cx));
    }
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    // An open book looks at the voice each 100 ms, so its time is short.
    let time = if close { 20 } else { 1 };
    vcx.executor().advance_clock(Duration::from_secs(time));
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.reader.is_none()), close);
    names_of_role(vcx, Role::Alert)
}

fn closed_book_says_what_fails(changes: Changes) {
    in_english_for_tamil();
    for (what, change, message) in changes {
        assert_eq!(alerts(change, true, true), [message], "{what}");
    }
}

fn closed_book_says_nothing_of_what_is_stored(changes: Changes) {
    in_english_for_tamil();
    for (what, change, _) in changes {
        assert_eq!(alerts(change, false, true), [""; 0], "{what}");
    }
}

#[test]
fn a_setting_of_the_text_whose_store_fails_after_the_book_closed_says_so_in_the_window() {
    ryn_test_rules::own_process!();
    closed_book_says_what_fails(OF_THE_TEXT);
}

#[test]
fn a_setting_of_the_voice_whose_store_fails_after_the_book_closed_says_so_in_the_window() {
    ryn_test_rules::own_process!();
    closed_book_says_what_fails(OF_THE_VOICE);
}

#[test]
fn a_font_whose_store_fails_after_the_book_closed_says_so_in_the_window() {
    ryn_test_rules::own_process!();
    closed_book_says_what_fails(OF_THE_FONTS);
}

#[test]
fn a_setting_of_the_text_that_is_stored_after_the_book_closed_shows_no_message() {
    ryn_test_rules::own_process!();
    closed_book_says_nothing_of_what_is_stored(OF_THE_TEXT);
}

#[test]
fn a_setting_of_the_voice_that_is_stored_after_the_book_closed_shows_no_message() {
    ryn_test_rules::own_process!();
    closed_book_says_nothing_of_what_is_stored(OF_THE_VOICE);
}

#[test]
fn a_font_that_is_stored_after_the_book_closed_shows_no_message() {
    ryn_test_rules::own_process!();
    closed_book_says_nothing_of_what_is_stored(OF_THE_FONTS);
}

fn open_book_says_what_fails(changes: &[(&str, Change, &str)]) {
    in_english_for_tamil();
    for (what, change, message) in changes {
        assert_eq!(alerts(*change, true, false), [*message], "{what}");
    }
}

#[test]
fn a_setting_of_the_text_whose_store_fails_in_the_open_book_says_so_in_the_book() {
    ryn_test_rules::own_process!();
    open_book_says_what_fails(&OF_THE_TEXT);
}

#[test]
fn a_setting_of_the_voice_whose_store_fails_in_the_open_book_says_so_in_the_book() {
    ryn_test_rules::own_process!();
    open_book_says_what_fails(&OF_THE_VOICE);
}

#[test]
fn a_font_whose_remove_fails_in_the_open_book_says_so_in_the_book() {
    ryn_test_rules::own_process!();
    // The panel Text shows the error of a new font.
    open_book_says_what_fails(&OF_THE_FONTS[1..]);
}
