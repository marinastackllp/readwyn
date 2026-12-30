use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use super::quit_stores_a_choice_tests::{
    CONNECTIONS, Choice, NAMES, REMOVALS, SERVER, SERVICES, SETTINGS, ThisMac, opened,
};
use super::*;
use ryn_api::{ApiError, DeviceBackup, DeviceInfo, DeviceKind, LanguageSetting};
use ryn_text::text;

const NOT_SAVED: &str = "The setting was not saved. The disk is full.";
const FULL: &str = "The disk is full.";

fn not_done(what: &str) -> String {
    let what = match what {
        "voices of de" => "The language was not added.",
        "no font Tamil" => "The font was not removed.",
        "new library Comics" => "The library was not created.",
        "library home is Novels" => "The name of the library was not saved.",
        "e-reader kobo is Some(\"Libra\")" => "The name of the device was not saved.",
        "no computer mac" => "The device was not removed.",
        "no reader app app" => "The reader app was not removed.",
        "no e-reader kobo" => "The e-reader was not forgotten.",
        "no dictionary a" => "The dictionary was not removed.",
        "no pack pack" => "The voices were not removed.",
        "no service goodreads" => "The service was not disconnected.",
        "no offline books" => "The offline books were not removed.",
        "no 3D materials" => "The materials were not removed.",
        "no library kids" => "The library was not deleted.",
        "new file ReaderApps" => "The file was not reset.",
        "service goodreads" => "The service was not connected.",
        "key of goodreads: typed" => "The key was not saved.",
        "no key of goodreads" => "The key was not removed.",
        "level of mac: Reading" => "The request was not answered.",
        "ask for Admin" => "The request was not sent.",
        "connect to study.local" | "this computer" | "no server study" | "ask to pair" => {
            "The connection was not changed."
        }
        "backup" => "The backup was not restored.",
        "compact" => "The space was not freed.",
        "download" => "The download did not start.",
        "new reader app" => "The reader app was not added.",
        _ => "The setting was not saved.",
    };
    format!("{what} {FULL}")
}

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
        assert_eq!(said.unwrap(), [not_done(what)], "{what}");
    }
    assert_eq!(in_library.take(), [""; 0]);
}

#[track_caller]
fn the_library_shows_each_failure(choices: &[(Choice, &str)]) {
    let mut cx = gpui::TestAppContext::single();
    let (_, settings, in_library) = opened_with(&mut cx, ApiError::other(FULL));
    for (choice, _) in choices {
        settings.update(&mut cx, choice).unwrap();
    }
    close(&settings, &mut cx);
    cx.run_until_parked();
    let mut said = in_library.take();
    said.sort_unstable();
    let mut expected: Vec<_> = choices.iter().map(|(_, what)| not_done(what)).collect();
    expected.sort_unstable();
    assert_eq!(said, expected);
}

#[test]
fn a_setting_that_is_not_stored_after_settings_closed_says_so_in_the_library() {
    the_library_shows_each_failure(SETTINGS);
}

#[test]
fn a_name_that_is_not_stored_after_settings_closed_says_so_in_the_library() {
    the_library_shows_each_failure(NAMES);
}

#[test]
fn a_removal_that_fails_after_settings_closed_says_so_in_the_library() {
    the_library_shows_each_failure(REMOVALS);
}

#[test]
fn a_change_of_a_service_that_fails_after_settings_closed_says_so_in_the_library() {
    the_library_shows_each_failure(SERVICES);
}

#[test]
fn a_change_of_the_server_that_fails_after_settings_closed_says_so_in_the_library() {
    the_library_shows_each_failure(SERVER);
}

#[test]
fn a_change_of_the_connection_that_fails_after_settings_closed_says_so_in_the_library() {
    the_library_shows_each_failure(CONNECTIONS);
}

fn restore_a_backup(
    view: &mut SettingsWindow,
    window: &mut Window,
    cx: &mut Context<SettingsWindow>,
) {
    let name = "2026-12-03T20-19-47Z";
    let backup = DeviceBackup {
        name: name.into(),
        kind: DeviceKind::Kobo,
        device: None,
        time: name.into(),
        files: Vec::new(),
    };
    let connected = [DeviceInfo {
        kind: DeviceKind::Kobo,
        ..DeviceInfo::default()
    }];
    assert_eq!(view.state.backups.apply_list(Ok(vec![backup])), None);
    assert!(view.state.backups.ask_restore(name, &[], &connected));
    view.restore(false, window, cx);
}

/// The end of the app does not wait for these.
const STEPS: &[(Choice, &str)] = &[
    (restore_a_backup, "backup"),
    (
        |v, _, cx| v.compact(LibraryId("home".into()), cx),
        "compact",
    ),
    (
        |v, _, cx| v.download_dictionary("a".into(), false, cx),
        "download",
    ),
];

const NEW_READER_APP: Choice = |v, window, cx| {
    v.open_add_reader_app(window, cx);
    v.type_reader_app_name("KOReader", cx);
    v.add_reader_app(cx);
};

#[test]
fn a_restore_a_compaction_or_a_download_that_fails_after_settings_closed_says_so_in_the_library() {
    the_library_shows_each_failure(STEPS);
}

#[test]
fn a_restore_a_compaction_or_a_download_that_fails_says_so_only_in_the_open_settings() {
    settings_shows_each_failure(STEPS);
}

#[test]
fn a_reader_app_that_is_not_added_after_settings_closed_says_so_in_the_library() {
    the_library_shows_each_failure(&[(NEW_READER_APP, "new reader app")]);
}

fn told_after_the_close(choice: Choice) -> Vec<Change> {
    told(choice, true).0
}

fn told(choice: Choice, closes: bool) -> (Vec<Change>, Option<String>) {
    let mut cx = gpui::TestAppContext::single();
    let (_, settings, _library) = opened(&mut cx);
    let told: Rc<RefCell<Vec<Change>>> = Rc::default();
    let hub = cx.update(shared::hub);
    let heard = told.clone();
    cx.update(|cx| {
        cx.subscribe(&hub, move |_, change, _| {
            heard.borrow_mut().push(change.clone())
        })
    })
    .detach();
    settings.update(&mut cx, choice).unwrap();
    if closes {
        close(&settings, &mut cx);
    }
    told.take();
    cx.run_until_parked();
    let message = settings.read_with(&cx, |view, _| view.state.message.clone());
    let mut told = told.take();
    // The library window sends it as it loads the libraries again.
    told.retain(|change| !matches!(change, Change::CurrentLibrary(_)));
    (told, message.ok().flatten())
}

#[track_caller]
fn the_library_hears(changes: &[(&str, Change)]) {
    for (what, change) in changes {
        let mut all = SETTINGS.iter().chain(NAMES).chain(REMOVALS).chain(SERVICES);
        let choice = all.find(|(_, stored)| stored == what).expect(what).0;
        assert_eq!(
            told_after_the_close(choice),
            std::slice::from_ref(change),
            "{what}"
        );
    }
}

#[test]
fn a_change_of_the_language_that_is_stored_after_settings_closed_reaches_the_library() {
    the_library_hears(&[("language Some(\"en\")", Change::Languages)]);
}

#[test]
fn a_change_of_the_libraries_that_is_stored_after_settings_closed_reaches_the_library() {
    the_library_hears(&[
        ("library home is Novels", Change::Libraries),
        ("new library Comics", Change::Libraries),
        ("libraries kids home", Change::Libraries),
        ("no library kids", Change::Libraries),
    ]);
}

#[test]
fn a_change_of_an_ereader_that_is_stored_after_settings_closed_reaches_the_library() {
    the_library_hears(&[
        ("e-reader kobo is Some(\"Libra\")", Change::Ereaders),
        ("no e-reader kobo", Change::Ereaders),
        ("merge true", Change::EreaderOptions),
    ]);
}

#[test]
fn a_change_of_a_service_that_is_stored_after_settings_closed_reaches_the_library() {
    let key = Change::ServiceKey("goodreads".into());
    the_library_hears(&[
        ("service goodreads", Change::Services),
        ("no service goodreads", Change::Services),
        ("key of goodreads: typed", key),
    ]);
}

#[test]
fn a_stored_language_reaches_the_windows_if_its_font_does_not_download() {
    let tamil: Choice = |v, _, cx| {
        let counter = v.state.languages.load();
        let nothing_chosen = (LanguageSetting::default(), Vec::new());
        v.state.languages.apply_load(counter, nothing_chosen);
        v.choose_language(Some("ta".into()), cx);
    };
    let no_font = format!("The font of the language was not downloaded. {FULL}");
    let (told_open, message) = told(tamil, false);
    assert_eq!(told_open, [Change::Languages]);
    assert_eq!(message.as_deref(), Some(no_font.as_str()));

    let not_downloaded = Change::SettingNotStored(no_font);
    assert_eq!(
        told_after_the_close(tamil),
        [Change::Languages, not_downloaded]
    );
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
