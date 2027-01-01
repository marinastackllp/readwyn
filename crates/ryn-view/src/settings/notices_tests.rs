use std::collections::BTreeMap;

use super::*;
use crate::settings::state::{SettingsState, Tab};

const DARK: &str = "The theme was not saved.";
const FONT: &str = "The font was not saved.";

fn voice(id: &str) -> Try {
    Setting::Voice(id).of_this_computer()
}

/// A store of a theme and a font size that are stored together.
fn look(before: (&str, &str), now: (&str, &str)) -> Try {
    let fields = |(theme, size): (&str, &str)| {
        BTreeMap::from([
            (".theme".to_owned(), theme.to_owned()),
            (".size".to_owned(), size.to_owned()),
        ])
    };
    Try::of_fields("look", Place::App, &fields(before), fields(now))
}

#[track_caller]
fn shows(notices: &SettingsNotices, message: &str) {
    let message = (!message.is_empty()).then(|| message.to_owned());
    assert_eq!(notices.message(), message);
}

#[test]
fn only_the_saved_setting_ends_its_failure() {
    let notices = SettingsNotices::default();
    notices.begin(voice("en")).refused("English.");
    notices.begin(voice("de")).refused("German.");
    shows(&notices, "English. German.");
    notices.begin(Setting::Language.of_this_computer()).saved();
    shows(&notices, "English. German.");
    notices.begin(voice("en")).saved();
    shows(&notices, "German.");
    notices.begin(voice("de")).saved();
    shows(&notices, "");
}

#[test]
fn a_new_reason_takes_the_place_of_the_last_one_of_the_same_setting() {
    let notices = SettingsNotices::default();
    notices.begin(voice("en")).refused("Full.");
    notices.begin(voice("en")).refused("No access.");
    shows(&notices, "No access.");
}

#[test]
fn a_dismiss_ends_what_it_shows_and_then_shows_the_rest() {
    let notices = SettingsNotices::default();
    for id in ["One.", "Two.", "Three.", "Four."] {
        notices.begin(voice(id)).refused(id);
    }
    assert!(notices.message().unwrap().starts_with("One. Two. Three. "));
    notices.dismiss();
    shows(&notices, "Four.");
    notices.dismiss();
    shows(&notices, "");
}

#[test]
fn a_refusal_after_a_dismiss_shows_again() {
    let notices = SettingsNotices::default();
    notices.begin(voice("en")).refused("Full.");
    let first = notices.given();
    notices.dismiss();
    notices.begin(voice("en")).refused("Full.");
    shows(&notices, "Full.");
    assert_ne!(notices.given(), first);
}

#[test]
fn an_equal_refusal_counts_as_a_new_message() {
    let notices = SettingsNotices::default();
    notices.begin(voice("en")).refused("Full.");
    let first = notices.given();
    notices.begin(voice("en")).refused("Full.");
    shows(&notices, "Full.");
    assert_ne!(notices.given(), first);
}

#[test]
fn another_tab_ends_no_failure() {
    let mut state = SettingsState::default();
    state.notices.begin(voice("en")).refused("Full.");
    state.show_tab(Tab::Appearance, Tab::Reading);
    shows(&state.notices, "Full.");
}

#[test]
fn a_saved_field_ends_no_failure_of_another_field_that_it_reverts() {
    let notices = SettingsNotices::default();
    notices
        .begin(look(("light", "10"), ("dark", "10")))
        .refused(DARK);
    notices
        .begin(look(("light", "10"), ("light", "12")))
        .saved();
    shows(&notices, DARK);
}

#[test]
fn a_saved_field_ends_the_failure_of_another_field_that_it_stores_too() {
    let notices = SettingsNotices::default();
    notices
        .begin(look(("light", "10"), ("dark", "10")))
        .refused(DARK);
    notices.begin(look(("dark", "10"), ("dark", "12"))).saved();
    shows(&notices, "");
}

#[test]
fn another_value_of_the_same_field_ends_its_failure() {
    let notices = SettingsNotices::default();
    notices
        .begin(look(("light", "10"), ("dark", "10")))
        .refused(DARK);
    notices.begin(look(("dark", "10"), ("light", "10"))).saved();
    shows(&notices, "");
}

#[test]
fn two_refused_fields_both_show() {
    let notices = SettingsNotices::default();
    notices
        .begin(look(("light", "10"), ("dark", "10")))
        .refused(DARK);
    notices
        .begin(look(("dark", "10"), ("dark", "12")))
        .refused(FONT);
    shows(&notices, &format!("{DARK} {FONT}"));
}

#[test]
fn the_refused_value_pressed_again_is_a_try_of_it() {
    let again = look(("dark", "10"), ("dark", "10"));
    let notices = SettingsNotices::default();
    notices
        .begin(look(("light", "10"), ("dark", "10")))
        .refused(DARK);
    notices.dismiss();
    notices.begin(again.clone()).refused(DARK);
    shows(&notices, DARK);
    notices.begin(again).saved();
    shows(&notices, "");
}

#[test]
fn a_refused_value_that_is_refused_again_shows_only_the_new_reason() {
    let notices = SettingsNotices::default();
    notices
        .begin(look(("light", "10"), ("dark", "10")))
        .refused(DARK);
    notices
        .begin(look(("dark", "10"), ("dark", "10")))
        .refused("The theme was not saved. No access.");
    shows(&notices, "The theme was not saved. No access.");
}

#[test]
fn a_refused_store_keeps_the_failure_of_a_choice_that_it_replaced() {
    let notices = SettingsNotices::default();
    let first = notices.begin(look(("light", "10"), ("dark", "10")));
    let second = notices.begin(look(("dark", "10"), ("dark", "12")));
    first.replaced();
    second.refused(DARK);
    notices
        .begin(look(("light", "10"), ("light", "12")))
        .saved();
    shows(&notices, DARK);
    notices.begin(look(("light", "12"), ("dark", "12"))).saved();
    shows(&notices, "");
}

#[test]
fn a_choice_after_the_end_of_an_earlier_one_has_only_its_own_fields() {
    let notices = SettingsNotices::default();
    notices
        .begin(look(("light", "12"), ("light", "10")))
        .saved();
    notices
        .begin(look(("light", "10"), ("light", "12")))
        .refused(FONT);
    notices.begin(look(("light", "10"), ("dark", "10"))).saved();
    shows(&notices, FONT);
}

#[test]
fn only_a_setting_that_goes_to_the_connected_computer_keeps_its_failure_there() {
    type Make = fn(&ConfirmCall) -> Setting<'_>;
    let study = Connection {
        target: ryn_api::Target::AnotherMac {
            address: "study:7313".into(),
        },
        ..Connection::this_mac("Study")
    };
    let goodreads = ConfirmCall::DisconnectService("goodreads".into());
    let settings: [(Make, bool); 5] = [
        (|_| Setting::Language, true),
        (|_| Setting::TrayIcon, true),
        (|_| Setting::LibraryOrder, false),
        (|_| Setting::ServiceKey("goodreads"), false),
        (|call| Setting::Confirmed(call), false),
    ];
    for (setting, is_of_the_app) in settings {
        let notices = SettingsNotices::default();
        let here = Connection::this_mac("Mac");
        notices
            .begin(setting(&goodreads).at(&here))
            .refused("Not saved.");
        notices.begin(setting(&goodreads).at(&study)).saved();
        assert_eq!(notices.message().is_none(), is_of_the_app);
        notices.begin(setting(&goodreads).at(&here)).saved();
        assert_eq!(notices.message(), None);
    }
}
