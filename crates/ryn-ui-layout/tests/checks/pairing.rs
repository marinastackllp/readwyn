//! The code entry of a pairing in Settings › Other devices: the digits that the user
//! types reach the code field.

use crate::common;

use std::sync::Arc;

use common::*;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use ryn_api::{Appearance, Connection, LinkState, Target};
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

fn needs_pairing(state: LinkState, message: Option<&str>) -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: "192.168.64.1:7314".into(),
        },
        state,
        name: "Mac A".into(),
        level: None,
        message: message.map(str::to_owned),
        asked_for: None,
        headless: false,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
    }
}

fn code_entry(cx: &mut TestAppContext) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    settings_with(cx, needs_pairing(LinkState::NeedsPairing, None))
}

fn settings_with(
    cx: &mut TestAppContext,
    connection: Connection,
) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    let mut backend = Fake::new(vec![]);
    backend.connection = connection;
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(backend);
    let (view, vcx) = cx
        .add_window_view(move |window, cx| SettingsWindow::new(backend, Tab::Devices, window, cx));
    vcx.simulate_resize(size(px(780.), px(900.)));
    settle(vcx);
    (view, vcx)
}

fn typed(view: &Entity<SettingsWindow>, vcx: &mut VisualTestContext) -> String {
    view.read_with(vcx, |v, cx| v.typed_pairing_code(cx))
}

#[test]
fn the_code_field_takes_the_digits_as_soon_as_it_shows() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = code_entry(&mut cx);
    vcx.simulate_input("48");
    settle(vcx);
    assert_eq!(typed(&view, vcx), "48");
}

#[test]
fn a_click_on_the_middle_of_a_box_puts_the_keys_in_the_code_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = code_entry(&mut cx);
    // Another field had the focus.
    vcx.update(|window, _| window.blur());
    settle(vcx);
    let box_ = bounds(vcx, "pairing-code-box 2");
    vcx.simulate_click(box_.center(), Modifiers::none());
    settle(vcx);
    vcx.simulate_input("7");
    settle(vcx);
    assert_eq!(typed(&view, vcx), "7");
}

#[test]
fn a_removed_mac_types_the_code_to_pair_again() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = settings_with(
        &mut cx,
        needs_pairing(
            LinkState::Removed,
            Some("Mac A removed this Mac. Pair again."),
        ),
    );
    bounds(vcx, "pairing-code-box 0");
    vcx.simulate_input("31");
    settle(vcx);
    assert_eq!(typed(&view, vcx), "31");
}

#[test]
fn an_app_that_must_pair_again_opens_settings_at_other_devices() {
    // The app restored a connection without the key of Mac A.
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    backend.connection = needs_pairing(LinkState::NeedsPairing, None);
    let (_, vcx) = open(&mut cx, backend, Appearance::default(), 1280., 800.);
    let tab = vcx.update(|_, cx| {
        ryn_ui::settings::window(cx).map(|handle| handle.read_with(cx, |v, _| v.tab).unwrap())
    });
    assert_eq!(tab, Some(Tab::Devices));
}

#[test]
fn an_app_on_this_mac_opens_no_settings() {
    let mut cx = TestAppContext::single();
    let (_, vcx) = open(
        &mut cx,
        Fake::new(vec![]),
        Appearance::default(),
        1280.,
        800.,
    );
    assert!(vcx.update(|_, cx| ryn_ui::settings::window(cx).is_none()));
}

/// The server of this Mac with one request to pair: Sid’s MacBook Air, with its pairing
/// number (`SettingsMacs.dc.html`).
fn server_with_request(backend: &mut Fake) {
    backend.server = Some(ryn_api::ServerStatus {
        enabled: true,
        running: true,
        name: "Sid’s iMac".into(),
        listen: ryn_api::ListenAddress::Network("192.168.1.20".into()),
        port: 7313,
        addresses: vec!["192.168.1.20:7313".into()],
        requests: 1,
        ..ryn_api::ServerStatus::default()
    });
    backend.macs.lock().unwrap().requests = vec![ryn_api::PairRequest {
        id: "macbook-air".into(),
        name: "Sid’s MacBook Air".into(),
        address: "192.168.1.31".into(),
        number: "731054".into(),
        at: ryn_api::Timestamp(0),
    }];
}

fn settings_over(
    cx: &mut TestAppContext,
    backend: Fake,
) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(backend);
    let (view, vcx) = cx
        .add_window_view(move |window, cx| SettingsWindow::new(backend, Tab::Devices, window, cx));
    vcx.simulate_resize(size(px(1280.), px(1080.)));
    settle(vcx);
    (view, vcx)
}

#[test]
fn a_mac_that_waits_for_allow_shows_the_pairing_number_and_cancel() {
    // `PairWaiting.dc.html`.
    let mut cx = TestAppContext::single();
    let mut connection = needs_pairing(LinkState::Waiting, None);
    connection.pairing_number = Some("731054".into());
    let (view, vcx) = settings_with(&mut cx, connection);
    let well = bounds(vcx, "waiting-well");
    let number = bounds(vcx, "waiting-number");
    let cancel = bounds(vcx, "cancel-waiting");
    assert!(well.contains(&number.center()) && well.contains(&cancel.center()));
    assert!(number.bottom() <= cancel.top());
    assert!(vcx.debug_bounds("pairing-code-box 0").is_none());
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.connection.waiting_number()),
        Some((
            "731 054".to_owned(),
            "Allow only if Mac A shows the same number.".to_owned()
        ))
    );
}

#[test]
fn a_request_in_settings_shows_its_pairing_number() {
    // `SettingsMacs.dc.html`: the number under "Just now", in the text of the row.
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    server_with_request(&mut backend);
    let (_, vcx) = settings_over(&mut cx, backend);
    let row = bounds(vcx, "request-row 0");
    let number = bounds(vcx, "request-number 0");
    let allow = bounds(vcx, "request-allow 0");
    assert!(row.contains(&number.center()));
    assert!(number.right() <= allow.left());
}

#[test]
fn a_server_with_another_key_says_that_nothing_went_to_it() {
    // `PairWrongServer.dc.html`: the red message, and the grey line under it.
    let mut cx = TestAppContext::single();
    let mut connection = needs_pairing(
        LinkState::Denied,
        Some("This is not the Mac A that this Mac paired with."),
    );
    connection.sent_nothing = true;
    let (view, vcx) = settings_with(&mut cx, connection);
    let message = bounds(vcx, "address-message");
    let note = bounds(vcx, "address-note");
    assert!(message.bottom() <= note.top());
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.connection.message_note()),
        Some("Readwyn closed the connection and sent nothing to it.")
    );
    assert!(vcx.debug_bounds("pairing-code-box 0").is_none());
}

#[test]
fn forget_asks_first_and_then_shows_the_code_entry() {
    // `PairWrongServer.dc.html`: "Forget Mac A…" under the two lines;
    // `PairForgetServer.dc.html`: the alert, with Forget and Cancel.
    let mut cx = TestAppContext::single();
    let mut connection = needs_pairing(
        LinkState::Denied,
        Some("This is not the Mac A that this Mac paired with."),
    );
    connection.sent_nothing = true;
    connection.refused_pin = Some("a".into());
    let mut backend = Fake::new(vec![]);
    backend.connection = connection;
    let forgotten = backend.forgotten.clone();
    let (view, vcx) = settings_over(&mut cx, backend);
    let note = bounds(vcx, "address-note");
    let forget = bounds(vcx, "forget-server");
    assert!(note.bottom() < forget.top());
    assert!((f(forget.left()) - f(note.left())).abs() < 0.5);
    vcx.simulate_click(forget.center(), Modifiers::none());
    settle(vcx);
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.confirm.clone()),
        Some(ryn_view::settings::state::Confirm::ForgetServer {
            id: "a".into(),
            name: "Mac A".into()
        })
    );
    let cancel = bounds(vcx, "confirm-cancel");
    vcx.simulate_click(cancel.center(), Modifiers::none());
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.state.confirm.is_none()));
    assert!(forgotten.lock().unwrap().is_empty());
    let forget = bounds(vcx, "forget-server");
    vcx.simulate_click(forget.center(), Modifiers::none());
    settle(vcx);
    let go = bounds(vcx, "confirm-go");
    vcx.simulate_click(go.center(), Modifiers::none());
    settle(vcx);
    assert_eq!(*forgotten.lock().unwrap(), vec!["a".to_owned()]);
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.connection.state.clone()),
        LinkState::NeedsPairing
    );
    bounds(vcx, "pairing-code-box 0");
    // `debug_bounds` can keep the bounds of an earlier frame: the view state proves that
    // the action and the note are gone.
    let (pin, note) = view.read_with(vcx, |v, _| {
        (
            v.state.connection.refused_pin.clone(),
            v.state.connection.message_note(),
        )
    });
    assert_eq!((pin, note), (None, None));
}

/// After a failed Connect, the app still shows the libraries of this Mac: Other devices
/// keeps the parts of its server, the switch "Readwyn server" and the paired devices with
/// their requests (`PairEnter.dc.html`).
#[test]
fn a_failed_connect_keeps_the_server_of_this_mac() {
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    server_with_request(&mut backend);
    backend.connection = needs_pairing(LinkState::NoAnswer, Some("Can’t reach 192.168.64.1:7314."));
    let (_, vcx) = settings_over(&mut cx, backend);
    bounds(vcx, "address-message");
    let switch = bounds(vcx, "server-switch");
    let from = bounds(vcx, "from-this-mac");
    let request = bounds(vcx, "request-row 0");
    assert!(switch.bottom() <= from.top(), "{switch:?} over {from:?}");
    assert!(from.bottom() <= request.top(), "{from:?} over {request:?}");
}

#[test]
fn a_mac_that_the_other_mac_denied_has_no_note_under_the_message() {
    let mut cx = TestAppContext::single();
    let (_, vcx) = settings_with(
        &mut cx,
        needs_pairing(LinkState::Denied, Some("Mac A did not allow this Mac.")),
    );
    bounds(vcx, "address-message");
    assert!(vcx.debug_bounds("address-note").is_none());
    assert!(vcx.debug_bounds("forget-server").is_none());
}

#[test]
fn the_sheet_after_too_many_wrong_codes_strikes_the_code_and_makes_a_new_one() {
    // `PairCodeLocked.dc.html`.
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    server_with_request(&mut backend);
    backend.macs.lock().unwrap().codes_closed = true;
    let made = backend.codes_made.clone();
    let (view, vcx) = settings_over(&mut cx, backend);
    view.update(vcx, |v, cx| v.open_pairing(ryn_api::Level::Reading, cx));
    settle(vcx);
    let closed = bounds(vcx, "pairing-code-closed");
    let message = bounds(vcx, "pairing-code-message");
    let new_code = bounds(vcx, "pairing-new-code");
    assert!(closed.bottom() <= message.top() && message.bottom() <= new_code.top());
    bounds(vcx, "pairing-foot-closed");
    // The server closed the code after the sheet opened: the owner makes a new code.
    *made.lock().unwrap() = 0;
    vcx.simulate_click(new_code.center(), Modifiers::none());
    settle(vcx);
    // The poll of the tab loads the requests again.
    vcx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    settle(vcx);
    assert_eq!(*made.lock().unwrap(), 1);
    assert!(!view.read_with(vcx, |v, _| v.state.macs.codes_closed));
    bounds(vcx, "pairing-code");
}

#[test]
fn the_status_card_shows_the_pairing_number_of_a_request() {
    // `LibraryPairRequest.dc.html`.
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    server_with_request(&mut backend);
    let (_, vcx) = open(&mut cx, backend, Appearance::default(), 1280., 800.);
    // The window checks the requests every 2 s.
    vcx.executor()
        .advance_clock(std::time::Duration::from_secs(3));
    settle(vcx);
    let card = bounds(vcx, "status-card");
    let number = bounds(vcx, "request-number");
    assert!(card.contains(&number.center()));
}

#[test]
fn the_two_options_of_show_libraries_from_touch_while_this_mac_is_chosen() {
    // `SettingsMacs.dc.html`: the radio group has no gap; each `.opt` has 7 px above and
    // below.
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    server_with_request(&mut backend);
    let (_, vcx) = settings_over(&mut cx, backend);
    let this_mac = bounds(vcx, "from-this-mac");
    let another = bounds(vcx, "from-another");
    assert_eq!(
        f(another.top()),
        f(this_mac.bottom()),
        "{this_mac:?} {another:?}"
    );
}

#[test]
fn another_device_stands_6_px_under_this_mac_while_it_is_chosen() {
    // `PairWaiting.dc.html`, `PairEnter.dc.html`, `PairWrongServer.dc.html`: the radio
    // group has a gap of 6 px.
    let mut cx = TestAppContext::single();
    let mut connection = needs_pairing(LinkState::Waiting, None);
    connection.pairing_number = Some("731054".into());
    let (_, vcx) = settings_with(&mut cx, connection);
    let this_mac = bounds(vcx, "from-this-mac");
    let another = bounds(vcx, "from-another");
    assert_eq!(
        f(another.top()) - f(this_mac.bottom()),
        6.,
        "{this_mac:?} {another:?}"
    );
}

#[test]
fn your_access_at_the_admin_level_wraps_in_the_column_of_the_form() {
    // `SettingsRemoteAdmin.dc.html`: the text of the level wraps beside its pill, inside
    // the column of the form. Without a width of its own, the long text of the Admin
    // level ran past the right edge of the window.
    let mut cx = TestAppContext::single();
    let mut connection = needs_pairing(LinkState::Connected, None);
    connection.level = Some(ryn_api::Level::Admin);
    let (_, vcx) = settings_with(&mut cx, connection);
    let column = bounds(vcx, "your-access");
    let text = bounds(vcx, "your-access-text");
    let pill = bounds(vcx, "your-access-pill");
    assert!(f(column.right()) <= 780., "{column:?}");
    assert!(f(text.right()) <= f(column.right()), "{text:?} {column:?}");
    assert!(f(pill.right()) < f(text.left()), "{pill:?} {text:?}");
    assert!(
        f(text.size.height) > f(pill.size.height),
        "{text:?} {pill:?}"
    );
}

#[test]
fn the_caution_of_the_admin_level_wraps_inside_the_menu() {
    // `PairCode.dc.html`: the warning under Admin wraps to two lines inside the menu of
    // "It can". Without a width of its own, it ran on one line past the right edge of
    // the menu.
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    server_with_request(&mut backend);
    let (view, vcx) = settings_over(&mut cx, backend);
    view.update(vcx, |v, cx| {
        v.open_pairing(ryn_api::Level::Reading, cx);
        v.toggle_menu(ryn_ui::settings::SettingsMenu::PairLevel, cx);
    });
    settle(vcx);
    let menu = bounds(vcx, "level-menu");
    let caution = bounds(vcx, "level-caution");
    assert!(
        f(caution.right()) <= f(menu.right()),
        "{caution:?} {menu:?}"
    );
    // Two lines of 16 px.
    assert!(f(caution.size.height) >= 32., "{caution:?}");
}

#[test]
fn the_open_menu_of_it_can_ends_near_the_foot_of_the_sheet() {
    // `PairCode.dc.html`: while the menu of "It can" is open, the body keeps a space of
    // 120 px under the row (18 px under the gap of the body), so the menu ends about
    // 12 px below the foot of the sheet. Without the space, the menu hung about 150 px
    // below the sheet, over the page of Settings.
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    server_with_request(&mut backend);
    let (view, vcx) = settings_over(&mut cx, backend);
    view.update(vcx, |v, cx| v.open_pairing(ryn_api::Level::Reading, cx));
    settle(vcx);
    let closed = bounds(vcx, "pairing-sheet");
    view.update(vcx, |v, cx| {
        v.toggle_menu(ryn_ui::settings::SettingsMenu::PairLevel, cx)
    });
    settle(vcx);
    let sheet = bounds(vcx, "pairing-sheet");
    let menu = bounds(vcx, "level-menu");
    // 18 px of gap and 120 px of space.
    assert_eq!(
        f(sheet.size.height) - f(closed.size.height),
        138.,
        "{closed:?} {sheet:?}"
    );
    // The font of the tests is wider than the font of the app, so the caution of Admin
    // wraps onto more lines and the menu is taller than on the board: 60 px of room,
    // against the 150 px of the menu without the space.
    assert!(
        f(menu.bottom()) - f(sheet.bottom()) <= 60.,
        "{menu:?} {sheet:?}"
    );
}
