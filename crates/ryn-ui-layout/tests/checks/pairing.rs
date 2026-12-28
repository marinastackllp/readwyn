use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::LibraryWindow;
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
        guest_sees: Default::default(),
    }
}

fn settings_of(
    cx: &mut TestAppContext,
    backend: Arc<dyn Backend>,
    tab: Tab,
    (width, height): (f32, f32),
) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (view, vcx) =
        cx.add_window_view(move |window, cx| SettingsWindow::new(backend, tab, window, cx));
    vcx.simulate_resize(size(px(width), px(height)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

fn settings_with(
    cx: &mut TestAppContext,
    connection: Connection,
) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    let mut backend = Fake::new(vec![]);
    backend.connection = connection;
    settings_of(cx, Arc::new(backend), Tab::Devices, (780., 900.))
}

fn settings_over(
    cx: &mut TestAppContext,
    backend: impl Backend + 'static,
) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    settings_of(cx, Arc::new(backend), Tab::Devices, (1280., 1080.))
}

fn typed(vcx: &mut VisualTestContext) -> Option<String> {
    let field = node_named(vcx, Role::TextInput, "Pairing code").expect("the code field");
    field.value().map(str::to_owned)
}

fn shown(vcx: &mut VisualTestContext) -> String {
    let nodes = tree(vcx);
    let words: Vec<String> = nodes.values().map(|n| name(&nodes, n)).collect();
    words.join("\n").replace(['\u{2060}', '\u{200A}'], "")
}

#[test]
fn the_code_field_takes_the_digits_as_soon_as_it_shows() {
    let removed = "Mac A removed this Mac. Pair again.";
    for (state, message) in [
        (LinkState::NeedsPairing, None),
        (LinkState::Removed, Some(removed)),
    ] {
        let mut cx = TestAppContext::single();
        let (_, vcx) = settings_with(&mut cx, needs_pairing(state.clone(), message));
        bounds(vcx, "pairing-code-box 0");
        vcx.simulate_input("48");
        settle(vcx);
        assert_eq!(typed(vcx).as_deref(), Some("48"), "{state:?}");
    }
}

#[test]
fn a_click_on_the_middle_of_a_box_puts_the_keys_in_the_code_field() {
    let mut cx = TestAppContext::single();
    let (_, vcx) = settings_with(&mut cx, needs_pairing(LinkState::NeedsPairing, None));
    vcx.update(|window, _| window.blur());
    settle(vcx);
    let box_ = bounds(vcx, "pairing-code-box 2");
    vcx.simulate_click(box_.center(), Modifiers::none());
    settle(vcx);
    vcx.simulate_input("7");
    settle(vcx);
    assert_eq!(typed(vcx).as_deref(), Some("7"));
}

#[test]
fn only_an_app_that_must_pair_again_opens_settings_at_other_devices() {
    for (connection, opened) in [
        (Connection::this_mac("Sid’s iMac"), None),
        (
            needs_pairing(LinkState::NeedsPairing, None),
            Some(Tab::Devices),
        ),
    ] {
        let state = connection.state.clone();
        let mut cx = TestAppContext::single();
        let mut backend = Fake::new(vec![]);
        backend.connection = connection;
        let (_, vcx) = open_with(&mut cx, backend);
        let tab = vcx.update(|_, cx| {
            ryn_ui::settings::window(cx).map(|handle| handle.read_with(cx, |v, _| v.tab).unwrap())
        });
        assert_eq!(tab, opened, "{state:?}");
    }
}

pub fn server_with_request(backend: &mut Fake) {
    backend.server = Some(ServerStatus {
        enabled: true,
        running: true,
        name: "Sid’s iMac".into(),
        listen: ListenAddress::Network("192.168.1.20".into()),
        port: 7313,
        addresses: vec!["192.168.1.20:7313".into()],
        requests: 1,
        ..ServerStatus::default()
    });
    backend.macs.lock().unwrap().requests = vec![PairRequest {
        id: "macbook-air".into(),
        name: "Sid’s MacBook Air".into(),
        address: "192.168.1.31".into(),
        number: "731054".into(),
        at: Timestamp(0),
    }];
}

struct Asked {
    status: ServerStatus,
    requests: Arc<AtomicU32>,
}

impl PartialBackend for Asked {
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection::this_mac("Sid’s iMac"))
    }
    fn server_status(&self) -> ApiResult<ServerStatus> {
        Ok(ServerStatus {
            requests: self.requests.load(Ordering::SeqCst),
            ..self.status.clone()
        })
    }
}

#[test]
fn a_mac_that_waits_for_allow_shows_the_pairing_number_and_cancel() {
    let mut cx = TestAppContext::single();
    let mut connection = needs_pairing(LinkState::Waiting, None);
    connection.pairing_number = Some("731054".into());
    let (_, vcx) = settings_with(&mut cx, connection);
    let well = bounds(vcx, "waiting-well");
    let number = bounds(vcx, "waiting-number");
    let cancel = bounds(vcx, "cancel-waiting");
    assert!(well.contains(&number.center()) && well.contains(&cancel.center()));
    assert!(number.bottom() <= cancel.top());
    assert!(vcx.debug_bounds("pairing-code-box 0").is_none());
    let words = shown(vcx);
    assert!(words.contains("731 054"), "{words}");
    let same = "Allow only if Mac A shows the same number.";
    assert!(words.contains(same), "{words}");
}

#[test]
fn a_request_in_settings_shows_its_pairing_number() {
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    server_with_request(&mut backend);
    let (_, vcx) = settings_over(&mut cx, backend);
    let row = bounds(vcx, "request-row 0");
    let number = bounds(vcx, "request-number 0");
    let allow = bounds(vcx, "request-allow 0");
    assert!(row.contains(&number.center()));
    assert!(number.right() <= allow.left());
    let said = description_of_named(vcx, Role::Button, "Allow Sid’s MacBook Air");
    let said = said.unwrap_or_default();
    assert!(said.contains("731 054"), "Allow says {said:?}");
}

#[test]
fn a_server_with_another_key_says_that_nothing_went_to_it() {
    let mut cx = TestAppContext::single();
    let mut connection = needs_pairing(
        LinkState::Denied,
        Some("This is not the Mac A that this Mac paired with."),
    );
    connection.sent_nothing = true;
    let (_, vcx) = settings_with(&mut cx, connection);
    let message = bounds(vcx, "address-message");
    let note = bounds(vcx, "address-note");
    assert!(message.bottom() <= note.top());
    let words = shown(vcx);
    let nothing = "Readwyn closed the connection and sent nothing to it.";
    assert!(words.contains(nothing), "{words}");
    assert!(vcx.debug_bounds("pairing-code-box 0").is_none());
}

#[test]
fn forget_asks_first_and_then_shows_the_code_entry() {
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
    let (_, vcx) = settings_over(&mut cx, backend);
    let note = bounds(vcx, "address-note");
    let forget = bounds(vcx, "forget-server");
    assert!(note.bottom() < forget.top());
    assert!((f(forget.left()) - f(note.left())).abs() < 0.5);

    click_on(vcx, "forget-server");
    let words = shown(vcx);
    assert!(words.contains("Forget “Mac A”?"), "{words}");
    click_on(vcx, "confirm-cancel");
    let words = shown(vcx);
    assert!(!words.contains("Forget “Mac A”?"), "{words}");
    assert!(forgotten.lock().unwrap().is_empty());

    click_on(vcx, "forget-server");
    click_on(vcx, "confirm-go");
    assert_eq!(*forgotten.lock().unwrap(), vec!["a".to_owned()]);
    bounds(vcx, "pairing-code-box 0");
    let words = shown(vcx);
    for gone in ["sent nothing to it", "Forget"] {
        assert!(!words.contains(gone), "{gone:?} still shows: {words}");
    }
}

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
fn a_mac_that_the_other_mac_denied_has_the_code_entry_and_no_note_under_the_message() {
    let mut cx = TestAppContext::single();
    let (_, vcx) = settings_with(
        &mut cx,
        needs_pairing(LinkState::Denied, Some("Mac A did not allow this Mac.")),
    );
    let message = bounds(vcx, "address-message");
    let code = bounds(vcx, "pairing-code-box 0");
    assert!(message.bottom() <= code.top());
    assert!(vcx.debug_bounds("address-note").is_none());
    assert!(vcx.debug_bounds("forget-server").is_none());
}

#[test]
fn the_sheet_after_too_many_wrong_codes_strikes_the_code_and_makes_a_new_one() {
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    server_with_request(&mut backend);
    backend.macs.lock().unwrap().codes_closed = true;
    let made = backend.codes_made.clone();
    let (view, vcx) = settings_over(&mut cx, backend);
    view.update(vcx, |v, cx| v.open_pairing(Level::Reading, cx));
    settle(vcx);
    let closed = bounds(vcx, "pairing-code-closed");
    let message = bounds(vcx, "pairing-code-message");
    let new_code = bounds(vcx, "pairing-new-code");
    assert!(closed.bottom() <= message.top() && message.bottom() <= new_code.top());
    bounds(vcx, "pairing-foot-closed");
    *made.lock().unwrap() = 0;
    vcx.simulate_click(new_code.center(), Modifiers::none());
    settle(vcx);
    vcx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    settle(vcx);
    assert_eq!(*made.lock().unwrap(), 1);
    assert!(!view.read_with(vcx, |v, _| v.state.macs.codes_closed));
    bounds(vcx, "pairing-code");
}

struct FirstCodeExpired {
    made: AtomicU32,
}

impl PartialBackend for FirstCodeExpired {
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection::this_mac("Sid’s iMac"))
    }
    fn new_pairing_code(&self, level: Level) -> ApiResult<PairingCode> {
        let first = self.made.fetch_add(1, Ordering::SeqCst) == 0;
        Ok(PairingCode {
            code: if first { "482913" } else { "731054" }.into(),
            level,
            expires: Timestamp(if first { 0 } else { i64::MAX }),
            name: "Sid’s iMac".into(),
            addresses: vec!["192.168.1.20:7313".into()],
        })
    }
}

#[test]
fn the_sheet_strikes_a_code_that_expired_and_makes_a_new_one() {
    let mut cx = TestAppContext::single();
    let backend = FirstCodeExpired {
        made: AtomicU32::new(0),
    };
    let (view, vcx) = settings_over(&mut cx, backend);
    view.update(vcx, |v, cx| v.open_pairing(Level::Reading, cx));
    settle(vcx);
    bounds(vcx, "pairing-code-closed");
    bounds(vcx, "pairing-foot-closed");
    let words = shown(vcx);
    let expired = "This code has expired. Make a new code.";
    assert!(words.contains(expired), "{words}");
    click_on(vcx, "pairing-new-code");
    bounds(vcx, "pairing-code");
    let words = shown(vcx);
    assert!(words.contains("731 054"), "{words}");
    assert!(!words.contains(expired), "{words}");
}

#[test]
fn the_tab_other_devices_has_its_dot_while_a_request_waits_and_another_tab_shows() {
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    server_with_request(&mut backend);
    let waiting = backend.server.clone().unwrap();
    let requests = Arc::new(AtomicU32::new(0));
    let backend = Arc::new(Asked {
        status: waiting,
        requests: requests.clone(),
    });
    let (view, vcx) = settings_of(&mut cx, backend, Tab::Reading, (1280., 1080.));
    assert!(vcx.debug_bounds("settings-tab-waiting").is_none());
    let mut after = |count| {
        requests.store(count, Ordering::SeqCst);
        crate::settings_appearance::wait(vcx, 3_000);
        // `debug_bounds` keeps an element that a later frame does not draw.
        let drawn = vcx.debug_bounds("settings-tab-waiting").is_some();
        (drawn, view.read_with(vcx, |v, _| v.state.devices_waiting()))
    };
    assert_eq!(after(1), (true, true), "no dot while a request waits");
    assert!(!after(0).1, "a dot without a request");
}

#[test]
fn the_status_card_shows_the_pairing_number_of_a_request() {
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    server_with_request(&mut backend);
    let (_, vcx) = open_with(&mut cx, backend);
    vcx.executor()
        .advance_clock(std::time::Duration::from_secs(3));
    settle(vcx);
    let card = bounds(vcx, "status-card");
    let number = bounds(vcx, "request-number");
    assert!(card.contains(&number.center()));
    let words = shown(vcx);
    assert!(words.contains("731 054"), "{words}");
}

fn library_with_requests<'a>(
    cx: &'a mut TestAppContext,
    mut backend: Fake,
    requests: &[&str],
    larger: LargerText,
    (width, height): (f32, f32),
) -> (Entity<LibraryWindow>, &'a mut VisualTestContext) {
    server_with_request(&mut backend);
    {
        let mut macs = backend.macs.lock().unwrap();
        let request = macs.requests[0].clone();
        macs.requests = requests
            .iter()
            .map(|id| PairRequest {
                id: (*id).into(),
                ..request.clone()
            })
            .collect();
    }
    let mut appearance = Appearance::default();
    appearance.accessibility.larger_text = larger;
    let (view, vcx) = open(cx, backend, appearance, width, height);
    vcx.update(|window, _| window.set_a11y_forced(true));
    vcx.executor()
        .advance_clock(std::time::Duration::from_secs(3));
    settle(vcx);
    (view, vcx)
}

fn in_window(vcx: &mut VisualTestContext, name: &'static str) -> gpui::Point<gpui::Pixels> {
    let zoom = vcx.update(|window, _| window.zoom());
    let at = bounds(vcx, name).center();
    gpui::point(at.x * zoom, at.y * zoom)
}

fn scroll_sidebar_to_its_end(vcx: &mut VisualTestContext) {
    let position = in_window(vcx, "library-switcher");
    vcx.simulate_event(gpui::ScrollWheelEvent {
        position,
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-2000.))),
        modifiers: Modifiers::none(),
        touch_phase: gpui::TouchPhase::Moved,
    });
    settle(vcx);
}

#[test]
fn a_click_on_allow_answers_the_last_request_in_a_low_window() {
    let least = (960., 640.);
    for (requests, larger, window, allow) in [
        (
            ["laptop"].as_slice(),
            LargerText::Percent150,
            (1280., 800.),
            "allow-laptop",
        ),
        (&["laptop", "phone"], LargerText::Off, least, "allow-phone"),
    ] {
        let mut cx = TestAppContext::single();
        let backend = Fake::new(vec![]);
        let answered = backend.requests_answered.clone();
        let (_, vcx) = library_with_requests(&mut cx, backend, requests, larger, window);
        scroll_sidebar_to_its_end(vcx);
        let at = in_window(vcx, allow);
        vcx.simulate_click(at, Modifiers::none());
        settle(vcx);
        let last = requests[requests.len() - 1].to_owned();
        assert_eq!(
            *answered.lock().unwrap(),
            [(last, true, Level::Reading)],
            "{allow} at {window:?} with {larger:?}"
        );
    }
}

#[test]
fn the_menu_of_the_device_opens_under_two_requests() {
    let mut cx = TestAppContext::single();
    let (_, vcx) = library_with_requests(
        &mut cx,
        kobo_fake(),
        &["laptop", "phone"],
        LargerText::Off,
        (1280., 800.),
    );
    scroll_sidebar_to_its_end(vcx);
    click_on(vcx, "device-more");
    assert_eq!(names_of_role(vcx, Role::Menu), ["Kobo Clara 2E"]);
}

#[test]
fn two_requests_that_come_together_are_both_said() {
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    server_with_request(&mut backend);
    let macs = backend.macs.clone();
    let requests = {
        let mut macs = macs.lock().unwrap();
        let mut second = macs.requests[0].clone();
        second.id = "phone".into();
        second.name = "Sid’s phone".into();
        second.number = "482913".into();
        macs.requests.push(second);
        std::mem::take(&mut macs.requests)
    };
    let (_, vcx) = open_with(&mut cx, backend);
    let said = |vcx: &mut VisualTestContext| {
        statuses(vcx)
            .into_iter()
            .filter(|s| s.contains("asks to connect"))
            .collect::<Vec<_>>()
    };
    assert_eq!(said(vcx), Vec::<String>::new());
    macs.lock().unwrap().requests = requests;
    vcx.executor()
        .advance_clock(std::time::Duration::from_secs(3));
    settle(vcx);
    let words = said(vcx).concat();
    let first = words.find("731 054");
    let second = words.find("482 913");
    assert!(first.is_some() && first < second, "{words:?}");
}

#[test]
fn another_device_touches_this_mac_and_stands_6_px_under_it_while_it_is_chosen() {
    let mut waiting = needs_pairing(LinkState::Waiting, None);
    waiting.pairing_number = Some("731054".into());
    for (connection, gap) in [(Connection::this_mac("Sid’s iMac"), 0.), (waiting, 6.)] {
        let state = connection.state.clone();
        let mut cx = TestAppContext::single();
        let mut backend = Fake::new(vec![]);
        server_with_request(&mut backend);
        backend.connection = connection;
        let (_, vcx) = settings_over(&mut cx, backend);
        let this_mac = bounds(vcx, "from-this-mac");
        let another = bounds(vcx, "from-another");
        assert_eq!(
            f(another.top()) - f(this_mac.bottom()),
            gap,
            "{state:?}: {this_mac:?} {another:?}"
        );
    }
}

#[test]
fn your_access_at_the_admin_level_wraps_in_the_column_of_the_form() {
    let mut cx = TestAppContext::single();
    let mut connection = needs_pairing(LinkState::Connected, None);
    connection.level = Some(Level::Admin);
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
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    server_with_request(&mut backend);
    let (view, vcx) = settings_over(&mut cx, backend);
    view.update(vcx, |v, cx| {
        v.open_pairing(Level::Reading, cx);
        v.toggle_menu(ryn_ui::settings::SettingsMenu::PairLevel, cx);
    });
    settle(vcx);
    let menu = bounds(vcx, "level-menu");
    let caution = bounds(vcx, "level-caution");
    assert!(
        f(caution.right()) <= f(menu.right()),
        "{caution:?} {menu:?}"
    );
    assert!(f(caution.size.height) >= 32., "{caution:?}");
}

#[test]
fn the_open_menu_of_it_can_ends_near_the_foot_of_the_sheet() {
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    server_with_request(&mut backend);
    let (view, vcx) = settings_over(&mut cx, backend);
    view.update(vcx, |v, cx| v.open_pairing(Level::Reading, cx));
    settle(vcx);
    let closed = bounds(vcx, "pairing-sheet");
    view.update(vcx, |v, cx| {
        v.toggle_menu(ryn_ui::settings::SettingsMenu::PairLevel, cx)
    });
    settle(vcx);
    let sheet = bounds(vcx, "pairing-sheet");
    let menu = bounds(vcx, "level-menu");
    assert_eq!(
        f(sheet.size.height) - f(closed.size.height),
        // The empty block of the board and its gap (`design/quire/PairCode.dc.html`).
        120. + 18.,
        "{closed:?} {sheet:?}"
    );
    // The font of the tests is wider than the font of the app, so the menu is taller than on the
    // board.
    assert!(
        f(menu.bottom()) - f(sheet.bottom()) <= 60.,
        "{menu:?} {sheet:?}"
    );
}

#[test]
fn the_level_button_of_the_pairing_sheet_says_that_its_menu_is_open() {
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    server_with_request(&mut backend);
    let (view, vcx) = settings_over(&mut cx, backend);
    view.update(vcx, |v, cx| v.open_pairing(Level::Reading, cx));
    settle(vcx);
    let level = Level::Reading.label();
    assert_eq!(button_expanded(vcx, level), Some(false));
    view.update(vcx, |v, cx| {
        v.toggle_menu(ryn_ui::settings::SettingsMenu::PairLevel, cx)
    });
    settle(vcx);
    assert_eq!(button_expanded(vcx, level), Some(true));
}

struct RefusesCodes {
    codes: Arc<std::sync::Mutex<Vec<String>>>,
}

impl PartialBackend for RefusesCodes {
    fn connection(&self) -> ApiResult<Connection> {
        Ok(needs_pairing(LinkState::NeedsPairing, None))
    }
    fn pair_with_code(&self, code: &str) -> ApiResult<Connection> {
        self.codes.lock().unwrap().push(code.to_owned());
        Err(ApiError::other("The code is not right."))
    }
}

#[test]
fn return_after_the_sixth_digit_starts_no_second_pairing() {
    let mut cx = TestAppContext::single();
    let codes = Arc::new(std::sync::Mutex::new(Vec::new()));
    let backend = RefusesCodes {
        codes: codes.clone(),
    };
    let (_view, vcx) = settings_over(&mut cx, backend);
    // The test runs the call of the backend only after the last key of one `simulate_keystrokes`.
    vcx.simulate_keystrokes("4 8 2 9 1 3 enter");
    settle(vcx);
    assert_eq!(*codes.lock().unwrap(), ["482913"]);
    vcx.simulate_keystrokes("enter 4 8 enter");
    settle(vcx);
    assert_eq!(
        *codes.lock().unwrap(),
        ["482913"],
        "a code without 6 digits"
    );
    vcx.simulate_keystrokes("2 9 1 4");
    settle(vcx);
    assert_eq!(*codes.lock().unwrap(), ["482913", "482914"]);
}
