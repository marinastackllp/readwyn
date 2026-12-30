use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use super::quit_stores_a_choice_tests::{
    CONNECTIONS, Choice, NAMES, REMOVALS, SERVER, SERVICES, SETTINGS, ThisMac, opened,
};
use super::*;
use ryn_api::ApiError;
use ryn_text::text;

const NOT_SAVED: &str = "The setting was not saved. The disk is full.";
const FULL: &str = "The disk is full.";
const NOT_ADDED: &str = "The language was not added. The disk is full.";

type InLibrary = Rc<RefCell<Vec<String>>>;

fn opened_with(
    cx: &mut gpui::TestAppContext,
    refusal: ApiError,
) -> (Arc<ThisMac>, WindowHandle<SettingsWindow>, InLibrary) {
    let (backend, settings, _library) = opened(cx);
    *backend.refusal.lock().unwrap() = Some(refusal);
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
    (backend, settings, in_library)
}

fn close(settings: &WindowHandle<SettingsWindow>, cx: &mut gpui::TestAppContext) {
    settings
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
}

fn said_after_the_close(choice: Choice, refusal: ApiError) -> Vec<String> {
    let mut cx = gpui::TestAppContext::single();
    let (_, settings, in_library) = opened_with(&mut cx, refusal);
    settings.update(&mut cx, choice).unwrap();
    close(&settings, &mut cx);
    cx.run_until_parked();
    in_library.take()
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
    let (_, settings, in_library) = opened_with(&mut cx, ApiError::other(FULL));
    for (choice, what) in choices {
        settings.update(&mut cx, choice).unwrap();
        cx.run_until_parked();
        let said = settings.update(&mut cx, |view, _, _| in_settings(view));
        let words = match *what {
            "voices of de" => NOT_ADDED,
            _ => FULL,
        };
        assert_eq!(said.unwrap(), [words], "{what}");
    }
    assert_eq!(in_library.take(), [""; 0]);
}

#[track_caller]
fn the_library_shows_each_failure(choices: &[(Choice, &str)], words: fn(&str) -> &'static str) {
    let mut cx = gpui::TestAppContext::single();
    let (_, settings, in_library) = opened_with(&mut cx, ApiError::other(FULL));
    for (choice, _) in choices {
        settings.update(&mut cx, choice).unwrap();
    }
    close(&settings, &mut cx);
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
        "voices of de" => NOT_ADDED,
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

fn said_of_two_sizes(is_full_for_the_second: bool) -> Vec<String> {
    let mut cx = gpui::TestAppContext::single();
    let (backend, settings, in_library) = opened_with(&mut cx, ApiError::other(FULL));
    let reader = cx.update(|cx| shared::store_orders(cx).reader.clone());
    choose_size(&settings, &mut cx, 24.);
    while !reader.last_store_failed() {
        assert!(cx.executor().tick(), "the first store runs");
    }
    if !is_full_for_the_second {
        *backend.refusal.lock().unwrap() = None;
    }
    choose_size(&settings, &mut cx, 26.);
    close(&settings, &mut cx);
    assert_eq!(in_library.take(), [""; 0], "the first reply waits");
    cx.run_until_parked();
    in_library.take()
}

fn choose_size(settings: &WindowHandle<SettingsWindow>, cx: &mut gpui::TestAppContext, size: f32) {
    let choose = |v: &mut SettingsWindow, _: &mut _, cx: &mut Context<SettingsWindow>| {
        let next = ReaderSettings {
            font_size: Some(size),
            ..v.state.reader
        };
        v.set_reader(next, cx);
    };
    settings.update(cx, choose).unwrap();
}

#[test]
fn a_failed_setting_that_the_next_one_stores_shows_no_message() {
    assert_eq!(said_of_two_sizes(false), [""; 0]);
}

#[test]
fn of_two_settings_that_are_not_stored_only_the_newest_one_says_so() {
    assert_eq!(said_of_two_sizes(true), [NOT_SAVED]);
}

/// The words of the real errors: a test error does not show what an error already says.
#[test]
fn a_failure_after_settings_closed_says_only_once_what_was_not_done() {
    let full = ryn_api::fault::Fault::DiskFull.error();
    let not_added = text!("listen-language-not-added", reason = full.message.as_str());
    let add: Choice = |v, _, cx| v.add_speak_language("de".into(), cx);
    assert_eq!(said_after_the_close(add, full), [not_added]);

    let not_started = text!("client-server-did-not-start");
    let error = ApiError::other(not_started).marked(ryn_api::ErrorMark::SaysWhatFailed);
    let switch: Choice = |v, _, cx| v.switch_server(true, cx);
    assert_eq!(said_after_the_close(switch, error), [not_started]);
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
