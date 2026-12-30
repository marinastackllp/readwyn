use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Context, TestAppContext};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

type Choice = fn(&mut SettingsWindow, &mut Context<SettingsWindow>);

const NOT_SAVED: &str = "The setting was not saved. The disk is full.";

const MARGINS: Choice = |v, cx| {
    let margins = ReaderMargins::Wide;
    let next = ReaderSettings {
        margins,
        ..v.state.reader
    };
    v.set_reader(next, cx);
};
const LARGER_COVERS: Choice = |v, cx| {
    let next = Appearance {
        larger_covers: true,
        ..Appearance::default()
    };
    v.set_appearance(next, cx);
};

/// `closes_after`: the steps between the choice and the close of Settings. If the store ends in
/// them, Settings shows the message.
fn one_window_says_it(
    cx: &mut TestAppContext,
    choice: Choice,
    book_is_open: bool,
    closes_after: Option<usize>,
) {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let chapter = chapter(PROSE, 4, Vec::new());
    fake.reader = Some((reader_book("Middlemarch", &chapter, 1), chapter));
    let fails = fake.saves_fail.clone();
    let (view, vcx) = open(cx, fake, Appearance::default(), WIDTH, HEIGHT);
    vcx.update(|window, _| window.set_a11y_forced(true));
    if book_is_open {
        update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
        update(&view, vcx, |v, _, cx| v.open_reader_as(false, cx));
    }
    assert_eq!(view.read_with(vcx, |v, _| v.reader.is_some()), book_is_open);
    let settings = vcx
        .update(|_, cx| ryn_ui::settings::open(Some(Tab::Reading), cx))
        .expect("the Settings window opens");
    settle(vcx);
    *fails.lock().unwrap() = true;
    settings.update(vcx, |v, _, cx| choice(v, cx)).unwrap();
    for _ in 0..closes_after.unwrap_or_default() {
        vcx.executor().tick();
    }
    if closes_after.is_none() {
        settle(vcx);
    }
    let in_settings = settings
        .read_with(vcx, |v, _| v.state.message.clone())
        .unwrap();
    if closes_after.is_some() {
        settings
            .update(vcx, |_, window, _| window.remove_window())
            .unwrap();
    }
    settle(vcx);
    let in_library = names_of_role(vcx, Role::Alert);
    match in_settings {
        Some(said) => {
            assert_ne!(closes_after, Some(0));
            assert_eq!(said, "The disk is full.");
            assert_eq!(in_library, [""; 0]);
        }
        None => {
            assert!(closes_after.is_some(), "Settings shows its error");
            assert_eq!(in_library, [NOT_SAVED]);
        }
    }
}

macro_rules! failures {
    ($($name:ident: $choice:ident, $book_is_open:literal, $closes_after:expr;)*) => {$(
        #[gpui::test]
        fn $name(cx: &mut TestAppContext) {
            one_window_says_it(cx, $choice, $book_is_open, $closes_after);
        }
    )*};
}

failures! {
    margins_with_a_book_open_and_settings_open: MARGINS, true, None;
    margins_with_a_book_open_and_settings_closed_at_once: MARGINS, true, Some(0);
    margins_with_a_book_open_and_settings_closed_after_1_step: MARGINS, true, Some(1);
    margins_with_a_book_open_and_settings_closed_after_2_steps: MARGINS, true, Some(2);
    margins_without_a_book_and_settings_open: MARGINS, false, None;
    margins_without_a_book_and_settings_closed_at_once: MARGINS, false, Some(0);
    margins_without_a_book_and_settings_closed_after_1_step: MARGINS, false, Some(1);
    margins_without_a_book_and_settings_closed_after_2_steps: MARGINS, false, Some(2);
    larger_covers_with_settings_open: LARGER_COVERS, false, None;
    larger_covers_with_settings_closed_at_once: LARGER_COVERS, false, Some(0);
    larger_covers_with_settings_closed_after_1_step: LARGER_COVERS, false, Some(1);
    larger_covers_with_settings_closed_after_2_steps: LARGER_COVERS, false, Some(2);
}
