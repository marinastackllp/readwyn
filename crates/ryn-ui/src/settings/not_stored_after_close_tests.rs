use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::Ordering;

use super::quit_stores_a_choice_tests::{
    CONNECTIONS, Choice, NAMES, REMOVALS, SERVER, SERVICES, SETTINGS, opened,
};
use super::*;

const NOT_SAVED: &str = "The setting was not saved. The disk is full.";
const FULL: &str = "The disk is full.";

type InLibrary = Rc<RefCell<Vec<String>>>;

fn opened_on_a_full_disk(
    cx: &mut gpui::TestAppContext,
) -> (WindowHandle<SettingsWindow>, InLibrary) {
    let (backend, settings, _library) = opened(cx);
    backend.is_full.store(true, Ordering::SeqCst);
    let in_library = InLibrary::default();
    let said = in_library.clone();
    let hub = cx.update(shared::hub);
    cx.update(|cx| {
        cx.subscribe(&hub, move |_, change, _| {
            if let Change::SettingNotStored(why) = change {
                said.borrow_mut().push(why.clone());
            }
        })
    })
    .detach();
    (settings, in_library)
}

fn in_settings(view: &SettingsWindow) -> Vec<String> {
    let sheet = view.state.service_key.sheet.as_ref();
    let of_a_key = sheet.and_then(|sheet| sheet.error.clone());
    view.state
        .message
        .clone()
        .into_iter()
        .chain(of_a_key)
        .collect()
}

#[track_caller]
fn settings_shows_each_failure(choices: &[(Choice, &str)]) {
    let mut cx = gpui::TestAppContext::single();
    let (settings, in_library) = opened_on_a_full_disk(&mut cx);
    for (choice, what) in choices {
        settings.update(&mut cx, choice).unwrap();
        cx.run_until_parked();
        let said = settings.update(&mut cx, |view, _, _| in_settings(view));
        assert_eq!(said.unwrap(), [FULL], "{what}");
    }
    assert_eq!(in_library.take(), [""; 0]);
}

/// Settings closes before the stores begin.
#[track_caller]
fn the_library_shows_each_failure(choices: &[(Choice, &str)], words: fn(&str) -> &'static str) {
    let mut cx = gpui::TestAppContext::single();
    let (settings, in_library) = opened_on_a_full_disk(&mut cx);
    for (choice, _) in choices {
        settings.update(&mut cx, choice).unwrap();
    }
    settings
        .update(&mut cx, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();
    let mut said = in_library.take();
    said.sort_unstable();
    let mut expected: Vec<_> = choices.iter().map(|(_, what)| words(what)).collect();
    expected.sort_unstable();
    assert_eq!(said, expected);
}

#[test]
fn a_setting_that_is_not_stored_after_settings_closed_says_so_in_the_library() {
    the_library_shows_each_failure(SETTINGS, |what| match what {
        "no font Tamil" => FULL,
        _ => NOT_SAVED,
    });
}

#[test]
fn a_name_that_is_not_stored_after_settings_closed_says_so_in_the_library() {
    the_library_shows_each_failure(NAMES, |_| FULL);
}

#[test]
fn a_removal_that_fails_after_settings_closed_says_so_in_the_library() {
    the_library_shows_each_failure(REMOVALS, |_| FULL);
}

#[test]
fn a_change_of_a_service_that_fails_after_settings_closed_says_so_in_the_library() {
    the_library_shows_each_failure(SERVICES, |_| FULL);
}

#[test]
fn a_change_of_the_server_that_fails_after_settings_closed_says_so_in_the_library() {
    the_library_shows_each_failure(SERVER, |what| match what {
        "level of mac: Reading" | "ask for Admin" => FULL,
        _ => NOT_SAVED,
    });
}

#[test]
fn a_change_of_the_connection_that_fails_after_settings_closed_says_so_in_the_library() {
    the_library_shows_each_failure(CONNECTIONS, |_| FULL);
}

#[test]
fn of_two_settings_that_are_not_stored_only_the_newest_one_says_so() {
    let two: Choice = |v, _, cx| {
        for larger in [true, false] {
            let next = ReaderSettings {
                font_size: larger.then_some(24.),
                ..v.state.reader
            };
            v.set_reader(next, cx);
        }
    };
    the_library_shows_each_failure(&[(two, "two sizes")], |_| NOT_SAVED);
}

#[test]
fn a_setting_that_is_not_stored_says_so_only_in_the_open_settings() {
    settings_shows_each_failure(SETTINGS);
}

#[test]
fn a_name_that_is_not_stored_says_so_only_in_the_open_settings() {
    settings_shows_each_failure(NAMES);
}

#[test]
fn a_removal_that_fails_says_so_only_in_the_open_settings() {
    settings_shows_each_failure(REMOVALS);
}

#[test]
fn a_change_of_a_service_that_fails_says_so_only_in_the_open_settings() {
    settings_shows_each_failure(SERVICES);
}

#[test]
fn a_change_of_the_server_that_fails_says_so_only_in_the_open_settings() {
    settings_shows_each_failure(SERVER);
}

#[test]
fn a_change_of_the_connection_that_fails_says_so_only_in_the_open_settings() {
    settings_shows_each_failure(CONNECTIONS);
}
