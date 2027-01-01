use crate::book_quick_changes::{message, quit_with_check_in};
use crate::common;
use crate::common::health::panel;
use crate::common::pairing::server_with_request;
use crate::common::quit_while_a_change_of_the_library_is_open::click;
use crate::common::quit_while_importing::{importing, open_with_jobs};
use crate::common::updates::notice;
use crate::quit_with_a_refused_change_of_a_list::{
    Act, View, a_quit_stops_with_the_message_of_each, open_health,
};
use crate::stats::season_card;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::*;
use gpui::accesskit::Role;
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::health::DetailField;
use ryn_api::*;
use ryn_ui::shared::{StoreOrders, store_orders};
use ryn_ui::window::Menu;
use ryn_view::intro::Intro;
use ryn_view::state::Screen;
use ryn_view::store_order::StoreOrder;

const NOT_SAVED: &str = "The setting was not saved. The disk is full.";
const NOTHING: Act = |_, _| {};

fn one_library() -> Fake {
    let mut fake = Fake::new(numbered_books(2));
    fake.libraries = vec![library("home", "Home library")];
    fake
}

const SYNC: Act = |view, vcx| update(view, vcx, |v, _, cx| v.go(Screen::Sync, cx));

const KEEP_FINISHED: Act = |view, vcx| view.update(vcx, |v, cx| v.toggle_skip_finished(cx));

const DARK: Act = |view, vcx| {
    let dark = Appearance {
        scheme: Scheme::Dark,
        ..Appearance::default()
    };
    view.update(vcx, |v, cx| v.set_appearance(dark, cx));
};

#[test]
fn a_quit_stops_with_the_message_of_a_setting_that_this_computer_refuses() {
    a_quit_stops_with_the_message_of_each(&[
        (
            panel,
            open_health,
            |view, vcx| {
                view.update(vcx, |v, cx| {
                    v.toggle_health_field(DetailField::Publisher, cx)
                });
            },
            NOT_SAVED,
        ),
        (one_library, SYNC, KEEP_FINISHED, NOT_SAVED),
        (one_library, NOTHING, DARK, NOT_SAVED),
        (
            one_library,
            NOTHING,
            |_, vcx| {
                vcx.update(|_, cx| {
                    ryn_ui::a11y::change(cx, |a| a.larger_text = LargerText::Percent150);
                });
            },
            NOT_SAVED,
        ),
        (
            one_library,
            |view, vcx| {
                update(view, vcx, |v, _, cx| v.open_intro(Intro::first_run(), cx));
            },
            |_, vcx| click(vcx, Role::Switch, "Easy-to-read books"),
            NOT_SAVED,
        ),
    ]);
}

/// The message is in the library window, which the quit brings to the front, also over Settings.
#[test]
fn a_quit_stops_with_the_message_of_a_refused_setting_with_settings_open() {
    a_quit_stops_with_the_message_of_each(&[(
        one_library,
        |_, vcx| {
            let settings = vcx.update(|_, cx| ryn_ui::settings::open(None, cx));
            assert!(settings.is_some(), "the Settings window opens");
            settle(vcx);
        },
        DARK,
        NOT_SAVED,
    )]);
}

#[test]
fn a_quit_stops_with_the_message_of_a_closed_card_that_this_computer_refuses() {
    a_quit_stops_with_the_message_of_each(&[
        (
            || {
                let fake = one_library();
                *fake.card.lock().unwrap() = Some(season_card(2026, false));
                fake
            },
            NOTHING,
            |view, vcx| view.update(vcx, |v, cx| v.close_review_card(cx)),
            NOT_SAVED,
        ),
        (
            || {
                let fake = one_library();
                *fake.updates.lock().unwrap() = vec![notice(UpdateKind::App)];
                fake
            },
            NOTHING,
            |view, vcx| view.update(vcx, |v, cx| v.later_update(cx)),
            NOT_SAVED,
        ),
        (
            one_library,
            |view, vcx| {
                update(view, vcx, |v, _, _| {
                    let path = "/crashes/one.txt".into();
                    v.state.crash.apply_report(Some(CrashReport { path }));
                });
            },
            |view, vcx| view.update(vcx, |v, cx| v.dismiss_crash_report(cx)),
            NOT_SAVED,
        ),
    ]);
}

pub(crate) fn with_goodreads() -> Fake {
    let mut fake = one_library();
    fake.services = vec![ServiceInfo {
        id: "goodreads".into(),
        name: "Goodreads".into(),
        connected: true,
        unreadable: false,
        last_synced: None,
        developer_key: DeveloperKeyState::Configured,
    }];
    fake
}

#[test]
fn a_quit_stops_with_the_message_of_a_service_or_a_folder_that_is_refused() {
    a_quit_stops_with_the_message_of_each(&[
        (
            with_goodreads,
            |view, vcx| {
                SYNC(view, vcx);
                click(vcx, Role::Button, "Disconnect");
                settle(vcx);
            },
            |_, vcx| click(vcx, Role::Button, "Disconnect"),
            "The service was not disconnected. The disk is full.",
        ),
        (
            one_library,
            NOTHING,
            |view, vcx| {
                view.update_in(vcx, |v, window, cx| {
                    v.state.apply_connect_begun("goodreads".into());
                    v.service_action("goodreads".into(), window, cx);
                });
            },
            "The service was not connected. The disk is full.",
        ),
        (
            || {
                let mut fake = one_library();
                fake.devices = vec![DeviceInfo {
                    name: "Reader".into(),
                    mount_point: "/reader".into(),
                    needs_access: true,
                    ..Default::default()
                }];
                fake
            },
            |_, vcx| {
                click(vcx, Role::Button, "Give access…");
                settle(vcx);
            },
            |_, vcx| {
                vcx.simulate_paths_answer(Ok(Some(vec!["/reader".into()])));
                vcx.executor().tick();
            },
            "The access to the folder was not saved. The disk is full.",
        ),
    ]);
}

fn asked_by_a_computer() -> Fake {
    let mut fake = Fake::new(vec![finished_middlemarch()]);
    server_with_request(&mut fake);
    fake
}

fn asked_for_access() -> Fake {
    let fake = asked_by_a_computer();
    let mut macs = fake.macs.lock().unwrap();
    macs.requests.clear();
    macs.access_requests = vec![AccessRequest {
        id: "macbook-air".into(),
        name: "MacBook Air".into(),
        current: Level::Reading,
        level: Level::Admin,
        at: Timestamp(0),
    }];
    drop(macs);
    fake
}

const NOT_ANSWERED: &str = "The request was not answered. The disk is full.";

const WAIT_FOR_THE_CARD: Act = |_, vcx| {
    vcx.executor().advance_clock(Duration::from_secs(3));
    settle(vcx);
};

const ALLOW: Act = |_, vcx| click(vcx, Role::Button, "Allow");

#[test]
fn a_quit_stops_with_the_message_of_a_change_of_a_connection_that_is_refused() {
    a_quit_stops_with_the_message_of_each(&[
        (asked_by_a_computer, WAIT_FOR_THE_CARD, ALLOW, NOT_ANSWERED),
        (asked_for_access, WAIT_FOR_THE_CARD, ALLOW, NOT_ANSWERED),
        (
            middlemarch,
            |view, vcx| update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx)),
            |view, vcx| view.update(vcx, |v, cx| v.set_available_offline(false, cx)),
            "The offline copy of the book was not removed. The disk is full.",
        ),
        (
            || {
                let mut fake = middlemarch();
                fake.connection = Connection {
                    target: Target::AnotherMac {
                        address: "192.168.1.20:7313".into(),
                    },
                    level: Some(Level::Admin),
                    ..Connection::this_mac("Sid's iMac")
                };
                fake
            },
            |view, vcx| update(view, vcx, |v, _, cx| v.toggle_menu(Menu::Libraries, cx)),
            |_, vcx| click(vcx, Role::MenuItem, "Use the libraries on this"),
            "The connection was not changed. The disk is full.",
        ),
    ]);
}

/// The first choice fails. The second one waits for it, and `second_fails` gives how it ends.
fn two_choices_of_the_fields(second_fails: bool, ticks: usize) -> (usize, Option<String>) {
    let mut cx = TestAppContext::single();
    let mut fake = panel();
    fake.health.as_mut().unwrap().fields = vec![DetailField::Cover];
    let fails = fake.saves_fail.clone();
    *fake.on_health_fields.lock().unwrap() = Some(Arc::new(move |fields: &[DetailField]| {
        let is_second = fields.contains(&DetailField::Isbn);
        *fails.lock().unwrap() = !is_second || second_fails;
    }));
    let asked = fake.health_fields.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    open_health(&view, vcx);
    view.update(vcx, |v, cx| {
        v.toggle_health_field(DetailField::Publisher, cx);
        v.toggle_health_field(DetailField::Isbn, cx);
    });
    quit_with_check_in(ticks, vcx);
    assert_eq!(asked.lock().unwrap().len(), 2);
    (vcx.cx.quits(), message(&view, vcx))
}

/// The first choice has failed, and the window does not know it yet.
fn two_choices_in_turn(
    choose: Act,
    order: fn(&StoreOrders) -> StoreOrder,
    second_fails: bool,
    ticks: usize,
) -> (usize, Option<String>) {
    let mut cx = TestAppContext::single();
    let fake = one_library();
    let fails = fake.saves_fail.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    SYNC(&view, vcx);
    *fails.lock().unwrap() = true;
    choose(&view, vcx);
    let order = vcx.update(|_, cx| order(store_orders(cx)));
    while !order.last_store_failed() {
        assert!(vcx.executor().tick());
    }
    *fails.lock().unwrap() = second_fails;
    choose(&view, vcx);
    quit_with_check_in(ticks, vcx);
    (vcx.cx.quits(), message(&view, vcx))
}

fn a_quit_stops_only_if_the_last_choice_is_refused(
    two_choices: impl Fn(bool, usize) -> (usize, Option<String>),
) {
    let refused = (0, Some(NOT_SAVED.to_owned()));
    for ticks in [1000, 0] {
        let ended = [false, true].map(|second_fails| two_choices(second_fails, ticks));
        assert_eq!(ended, [(1, None), refused.clone()], "ticks: {ticks}");
    }
}

#[test]
fn a_quit_stops_only_if_the_last_choice_of_the_fields_that_count_is_refused() {
    a_quit_stops_only_if_the_last_choice_is_refused(two_choices_of_the_fields);
}

#[test]
fn a_quit_stops_only_if_the_last_choice_of_an_ereader_is_refused() {
    a_quit_stops_only_if_the_last_choice_is_refused(|second_fails, ticks| {
        let order = |all: &StoreOrders| all.device_options.defaults.clone();
        two_choices_in_turn(KEEP_FINISHED, order, second_fails, ticks)
    });
}

#[test]
fn a_quit_stops_only_if_the_last_appearance_is_refused() {
    a_quit_stops_only_if_the_last_choice_is_refused(|second_fails, ticks| {
        two_choices_in_turn(DARK, |all| all.appearance.clone(), second_fails, ticks)
    });
}

/// The change of the status gives its own message: "Started a new read of Middlemarch."
fn allow_and_read_again(view: &View, vcx: &mut VisualTestContext, fails: &Mutex<bool>) {
    update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    WAIT_FOR_THE_CARD(view, vcx);
    *fails.lock().unwrap() = true;
    ALLOW(view, vcx);
    view.update(vcx, |v, cx| {
        v.set_status(Some(ReadingStatus::CurrentlyReading), cx);
    });
}

#[test]
fn a_stored_change_does_not_hide_an_answer_that_is_refused_at_the_same_quit() {
    let mut said = Vec::new();
    for asked in [asked_by_a_computer, asked_for_access] {
        for ticks in [1000, 0] {
            let mut cx = TestAppContext::single();
            let fake = asked();
            let fails = fake.saves_fail.clone();
            let (view, vcx) = open_with(&mut cx, fake);
            allow_and_read_again(&view, vcx, &fails);
            quit_with_check_in(ticks, vcx);
            // An error stays until the user closes it.
            vcx.executor().advance_clock(Duration::from_secs(20));
            settle(vcx);
            said.push((vcx.cx.quits(), message(&view, vcx)));
        }
    }
    assert_eq!(said, vec![(0, Some(NOT_ANSWERED.to_owned())); 4]);
}

#[test]
fn a_stored_change_does_not_hide_an_answer_that_is_refused_during_the_question_of_an_import() {
    let mut cx = TestAppContext::single();
    let fake = asked_by_a_computer();
    let fails = fake.saves_fail.clone();
    let (view, vcx, jobs) = open_with_jobs(&mut cx, fake);
    importing(&view, vcx, &jobs);
    allow_and_read_again(&view, vcx, &fails);
    view.update_in(vcx, |v, window, cx| v.request_quit(window, cx));
    assert!(view.read_with(vcx, |v, _| v.state.quit_alert()).is_some());
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.quit_alert()), None);
    assert_eq!(message(&view, vcx).as_deref(), Some(NOT_ANSWERED));
}
