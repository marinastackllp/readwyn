use ryn_api::ApiError;

use super::not_stored_after_close_tests::{FULL, STEPS, close, in_settings, not_done};
use super::quit_stores_a_choice_tests::{
    CONNECTIONS, Choice, NAMES, REMOVALS, SERVER, SERVICES, SETTINGS, ThisMac, opened,
};
use super::*;
use crate::LibraryWindow;

/// A check in no tick is late: the quit goes on or stops after it.
fn quit_with_check_in(ticks: usize, cx: &mut gpui::TestAppContext) -> usize {
    cx.executor().set_block_on_ticks(ticks..=ticks);
    cx.update(|cx| cx.dispatch_action(&crate::Quit));
    cx.run_until_parked();
    cx.quits()
}

type Library = WindowHandle<LibraryWindow>;
type Opened = (Arc<ThisMac>, WindowHandle<SettingsWindow>, Library);

fn opened_with_a_full_disk(cx: &mut gpui::TestAppContext) -> Opened {
    let (backend, settings, library) = opened(cx);
    cx.update(|cx| cx.set_global(SettingsHandle(settings)));
    // The messages of the loads that the test library does not answer.
    let forget = |view: &mut LibraryWindow, _: &mut Window, _: &mut Context<LibraryWindow>| {
        view.state.notices = Default::default();
    };
    library.update(cx, forget).unwrap();
    *backend.refusal.lock().unwrap() = Some(ApiError::other(FULL));
    (backend, settings, library)
}

fn in_library(library: &Library, cx: &gpui::TestAppContext) -> Option<String> {
    let message = library.read_with(cx, |view, _| view.state.notices.message.clone());
    message.expect("the library window stays open")
}

fn is_in_front(window: gpui::WindowId, cx: &mut gpui::TestAppContext) -> bool {
    let front = cx.update(|cx| cx.active_window());
    front.is_some_and(|front| front.window_id() == window)
}

#[track_caller]
fn a_quit_stops_with_the_message_of_each(choices: &[(Choice, &str)]) {
    let mut cx = gpui::TestAppContext::single();
    let (backend, settings, library) = opened_with_a_full_disk(&mut cx);
    let mut wrong = Vec::new();
    for (turn, (choice, what)) in choices.iter().enumerate() {
        let activate = |_: &mut LibraryWindow, window: &mut Window, _: &mut Context<_>| {
            window.activate_window();
        };
        library.update(&mut cx, activate).unwrap();
        settings.update(&mut cx, choice).unwrap();
        let quits = quit_with_check_in(if turn % 2 == 0 { 1000 } else { 0 }, &mut cx);
        let said = settings.update(&mut cx, |view, _, _| {
            let said = in_settings(view);
            view.state.notices.dismiss();
            said
        });
        let said = said.expect("Settings stays open");
        let front = is_in_front(settings.window_id(), &mut cx);
        let ended = (quits, said, front, in_library(&library, &cx));
        if ended != (0, vec![not_done(what)], true, None) {
            wrong.push((*what, ended));
        }
    }
    assert_eq!(wrong, []);
    *backend.refusal.lock().unwrap() = None;
    assert_eq!(quit_with_check_in(0, &mut cx), 1, "the quit without them");
}

#[test]
fn a_quit_stops_with_the_message_of_a_refused_setting() {
    a_quit_stops_with_the_message_of_each(SETTINGS);
}

#[test]
fn a_quit_stops_with_the_message_of_a_refused_name() {
    a_quit_stops_with_the_message_of_each(NAMES);
}

#[test]
fn a_quit_stops_with_the_message_of_a_refused_removal() {
    a_quit_stops_with_the_message_of_each(REMOVALS);
}

#[test]
fn a_quit_stops_with_the_message_of_a_refused_change_of_a_service() {
    a_quit_stops_with_the_message_of_each(SERVICES);
}

#[test]
fn a_quit_stops_with_the_message_of_a_refused_change_of_the_server() {
    a_quit_stops_with_the_message_of_each(SERVER);
}

#[test]
fn a_quit_stops_with_the_message_of_a_refused_change_of_the_connection() {
    a_quit_stops_with_the_message_of_each(CONNECTIONS);
}

/// Each step but the restore of a backup answers at its start. A restore answers at its end (#13).
#[test]
fn a_quit_stops_with_the_message_of_a_job_that_does_not_start() {
    let (restore, starts) = STEPS.split_first().unwrap();
    assert_eq!(restore.1, "backup");
    a_quit_stops_with_the_message_of_each(starts);
}

#[test]
fn a_quit_stops_with_the_message_of_a_font_that_the_library_window_does_not_download() {
    for ticks in [1000, 0] {
        let mut cx = gpui::TestAppContext::single();
        let (_, _, library) = opened_with_a_full_disk(&mut cx);
        let download = |view: &mut LibraryWindow, _: &mut Window, cx: &mut Context<_>| {
            view.download_script_font(ryn_api::Script::Tamil, cx);
        };
        library.update(&mut cx, download).unwrap();
        assert_eq!(quit_with_check_in(ticks, &mut cx), 0);
        assert_eq!(in_library(&library, &cx), Some(not_done("download")));
        assert_eq!(quit_with_check_in(ticks, &mut cx), 1);
    }
}

#[test]
fn an_older_message_of_the_library_does_not_bring_it_before_the_refusal_in_settings() {
    for is_refusal in [false, true] {
        for ticks in [1000, 0] {
            for order in 0..8 {
                let mut cx = gpui::TestAppContext::single();
                // Another order of the tasks each time.
                for _ in 0..order {
                    cx.executor().spawn(async {}).detach();
                    cx.run_until_parked();
                }
                let (_, settings, library) = opened_with_a_full_disk(&mut cx);
                let older = |view: &mut LibraryWindow, _: &mut Window, cx: &mut Context<_>| {
                    view.error("An older failure.", cx);
                    view.change_refused(is_refusal, cx);
                };
                library.update(&mut cx, older).unwrap();
                settings.update(&mut cx, SETTINGS[0].0).unwrap();
                assert_eq!(quit_with_check_in(ticks, &mut cx), 0);
                assert!(
                    is_in_front(settings.window_id(), &mut cx),
                    "a refusal before: {is_refusal}, ticks: {ticks}, order: {order}"
                );
            }
        }
    }
}

#[test]
fn a_quit_after_settings_closed_stops_with_the_message_in_the_library() {
    let choices = [SETTINGS[0], NAMES[0], SERVICES[1], CONNECTIONS[1]];
    for (turn, (choice, what)) in choices.into_iter().enumerate() {
        let ticks = if turn % 2 == 0 { 1000 } else { 0 };
        let mut cx = gpui::TestAppContext::single();
        let (_, settings, library) = opened_with_a_full_disk(&mut cx);
        settings.update(&mut cx, choice).unwrap();
        close(&settings, &mut cx);
        assert_eq!(quit_with_check_in(ticks, &mut cx), 0, "{what}");
        assert_eq!(in_library(&library, &cx), Some(not_done(what)));
        assert!(is_in_front(library.window_id(), &mut cx), "{what}");
        assert_eq!(quit_with_check_in(ticks, &mut cx), 1, "{what}");
    }
}

#[test]
fn a_quit_after_the_sheet_of_a_key_closed_stops_with_the_message_in_settings() {
    for (ticks, (choice, what)) in [(1000, SERVICES[1]), (0, SERVICES[2])] {
        let mut cx = gpui::TestAppContext::single();
        let (_, settings, _) = opened_with_a_full_disk(&mut cx);
        let cancelled = settings.update(&mut cx, |view, window, cx| {
            choice(view, window, cx);
            view.close_service_key(cx);
        });
        cancelled.unwrap();
        assert_eq!(quit_with_check_in(ticks, &mut cx), 0, "{what}");
        let said = settings
            .read_with(&cx, |view, _| in_settings(view))
            .unwrap();
        assert_eq!(said, [not_done(what)]);
    }
}

type End = fn(&Library, &mut gpui::TestAppContext) -> bool;

const ENDS: [(&str, End); 4] = [
    ("the quit", |_, cx| quit_with_check_in(0, cx) > 0),
    ("the close of the window", |library, cx| {
        let goes_on = |view: &mut LibraryWindow, window: &mut Window, cx: &mut Context<_>| {
            view.close_may_go_on(window, cx)
        };
        library.update(cx, goes_on).unwrap()
    }),
    ("the quit of the system", |_, cx| cx.simulate_system_quit()),
    ("the restart", |_, cx| {
        let restarts = Rc::new(Cell::new(0));
        let seen = restarts.clone();
        cx.update(|cx| {
            cx.on_app_restart(move |_| seen.set(seen.get() + 1))
                .detach()
        });
        cx.update(crate::restart);
        cx.run_until_parked();
        restarts.get() > 0
    }),
];

#[test]
fn each_end_of_the_app_stops_with_the_message_of_a_refused_setting() {
    for (what, end) in ENDS {
        let mut cx = gpui::TestAppContext::single();
        let (backend, settings, library) = opened_with_a_full_disk(&mut cx);
        settings.update(&mut cx, SETTINGS[0].0).unwrap();
        cx.executor().set_block_on_ticks(0..=0);
        let ended = end(&library, &mut cx);
        cx.run_until_parked();
        assert_eq!((ended, cx.quits()), (false, 0), "{what}");
        let said = settings
            .read_with(&cx, |view, _| in_settings(view))
            .unwrap();
        assert_eq!(said, [not_done("accent")], "{what}");
        *backend.refusal.lock().unwrap() = None;
        assert!(end(&library, &mut cx), "{what}: the second time");
    }
}
