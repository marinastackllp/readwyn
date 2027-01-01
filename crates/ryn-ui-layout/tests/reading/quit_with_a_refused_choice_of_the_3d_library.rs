use crate::book_quick_changes::{message, quit_with_check_in};
use crate::common;
use crate::common::library3d::{enter_in, fake, fake_without_materials, view_3d};
use crate::common::quit_while_a_change_of_the_library_is_open::click;
use crate::quit_with_a_refused_change_of_a_list::{View, a_quit_stops_with_the_message_of_each};

use std::sync::{Arc, Mutex};

use common::*;
use gpui::accesskit::Role;
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::{BookId, Library3dSettings};
use ryn_ui::shared::{Change, publish, store_orders};
use ryn_view::library3d::materials::MaterialsView;
use ryn_view::state::Screen;

const NOT_SAVED: &str = "The setting was not saved. The disk is full.";
const NOT_STARTED: &str = "The download did not start. The disk is full.";

fn enter(cx: &mut TestAppContext, fake: Fake) -> (View, &mut VisualTestContext) {
    let (view, _, vcx) = enter_in(cx, fake);
    (view, vcx)
}

fn got_it(view: &View, vcx: &mut VisualTestContext) {
    view_3d(view, vcx).update(vcx, |l, cx| l.close_card(cx));
}

fn alerts(vcx: &mut VisualTestContext) -> Vec<String> {
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    names_of_role(vcx, Role::Alert)
}

fn materials(view: &View, vcx: &mut VisualTestContext) -> MaterialsView {
    view_3d(view, vcx).read_with(vcx, |l, _| l.screen.materials.clone())
}

#[test]
fn a_refused_setting_of_the_3d_library_shows_the_message_and_got_it_stores_it_again() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let (fails, stored) = (fake.saves_fail.clone(), fake.settings_3d.clone());
    let (view, vcx) = enter(&mut cx, fake);
    *fails.lock().unwrap() = true;
    click(vcx, Role::Button, "Got it");
    assert_eq!(alerts(vcx), [NOT_SAVED]);
    assert!(!stored.lock().unwrap().controls_shown);

    *fails.lock().unwrap() = false;
    click_on(vcx, "toast-dismiss");
    assert_eq!(alerts(vcx), [""; 0]);
    view_3d(&view, vcx).update(vcx, |l, cx| l.show_controls(cx));
    settle(vcx);
    click(vcx, Role::Button, "Got it");
    assert_eq!(alerts(vcx), [""; 0]);
    assert!(stored.lock().unwrap().controls_shown);
}

#[test]
fn a_refused_setting_shows_the_message_also_after_the_user_left_the_3d_library() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let fails = fake.saves_fail.clone();
    let (view, vcx) = enter(&mut cx, fake);
    *fails.lock().unwrap() = true;
    got_it(&view, vcx);
    view.update(vcx, |v, cx| v.leave_library_3d(cx));
    assert_eq!(alerts(vcx), [NOT_SAVED]);
}

#[test]
fn a_quit_stops_with_the_message_of_a_setting_of_the_3d_library_that_is_refused() {
    let enters = |view: &View, vcx: &mut VisualTestContext| {
        update(view, vcx, |v, window, cx| v.enter_library_3d(window, cx));
    };
    // The cases take turns with a check in time and a late check.
    a_quit_stops_with_the_message_of_each(&[
        (fake, enters, got_it, NOT_SAVED),
        (fake, enters, got_it, NOT_SAVED),
    ]);
}

/// Settings holds the choice of the 3D library too, and shows how its own store ends.
#[test]
fn a_quit_goes_on_if_a_newer_choice_replaced_the_refused_setting() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let fails = fake.saves_fail.clone();
    let (view, vcx) = enter(&mut cx, fake);
    *fails.lock().unwrap() = true;
    got_it(&view, vcx);
    vcx.update(|_, cx| {
        let _newer = store_orders(cx).library3d.next();
        let chosen = Library3dSettings {
            controls_shown: true,
            look_speed: 0.004,
            ..Library3dSettings::default()
        };
        publish(Change::Library3d(chosen), cx);
    });
    quit_with_check_in(1000, vcx);
    assert_eq!((vcx.cx.quits(), message(&view, vcx)), (1, None));
}

fn asks_for_the_download(
    cx: &mut TestAppContext,
) -> (View, Arc<Mutex<bool>>, &mut VisualTestContext) {
    let fake = fake_without_materials();
    let fails = fake.saves_fail.clone();
    let (view, vcx) = enter(cx, fake);
    *fails.lock().unwrap() = true;
    click(vcx, Role::Button, "Download");
    (view, fails, vcx)
}

fn refused() -> MaterialsView {
    MaterialsView::Failed {
        message: "The disk is full.".into(),
    }
}

#[test]
fn a_refused_download_shows_its_reason_beside_try_again_and_no_second_message() {
    let mut cx = TestAppContext::single();
    let (view, _, vcx) = asks_for_the_download(&mut cx);
    settle(vcx);
    assert_eq!(materials(&view, vcx), refused());
    assert_eq!(message(&view, vcx), None);
}

#[test]
fn a_refused_download_shows_the_message_where_the_3d_library_does_not_show() {
    let leaves: [fn(&View, &mut VisualTestContext); 2] = [
        |view, vcx| view.update(vcx, |v, cx| v.leave_library_3d(cx)),
        |view, vcx| {
            view.update(vcx, |v, cx| {
                v.state.open_book_from_3d(BookId(1));
                cx.notify();
            });
            assert!(view.read_with(vcx, |v, _| v.library3d.is_some()));
            assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
        },
    ];
    for leave in leaves {
        let mut cx = TestAppContext::single();
        let (view, _, vcx) = asks_for_the_download(&mut cx);
        leave(&view, vcx);
        assert_eq!(alerts(vcx), [NOT_STARTED]);
    }
}

#[test]
fn a_quit_stops_with_the_message_of_a_download_that_is_refused() {
    for ticks in [1000, 0] {
        let mut cx = TestAppContext::single();
        let (view, fails, vcx) = asks_for_the_download(&mut cx);
        quit_with_check_in(ticks, vcx);
        assert_eq!(vcx.cx.quits(), 0, "ticks: {ticks}");
        assert_eq!(message(&view, vcx).as_deref(), Some(NOT_STARTED));
        assert_eq!(materials(&view, vcx), refused());
        *fails.lock().unwrap() = false;
        quit_with_check_in(ticks, vcx);
        assert_eq!(vcx.cx.quits(), 1, "ticks: {ticks}");
    }
}

#[test]
fn a_quit_goes_on_if_the_user_stopped_the_refused_download() {
    let mut cx = TestAppContext::single();
    let (view, _, vcx) = asks_for_the_download(&mut cx);
    view_3d(&view, vcx).update(vcx, |l, _| l.screen.stop_materials());
    quit_with_check_in(1000, vcx);
    assert_eq!((vcx.cx.quits(), message(&view, vcx)), (1, None));
}
