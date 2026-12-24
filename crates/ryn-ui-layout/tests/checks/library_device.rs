use crate::common;

use std::path::PathBuf;

use common::*;
use gpui::accesskit::Role;
use gpui::{Modifiers, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_view::state::{Layout, Screen};
use ryn_view::sync::direction_title;

fn kobo_without_counts() -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from("/Volumes/KOBOeReader"),
        model: Some("Kobo Clara 2E".into()),
        key: Some("kobo:1".into()),
        ..Default::default()
    }
}

fn device_fake() -> Fake {
    let mut fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    fake.devices = vec![kobo_without_counts()];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: vec![],
        registered: None,
        not_yet_added: 0,
    });
    fake
}

fn drawn(vcx: &mut VisualTestContext, name: &'static str) -> Option<gpui::Bounds<gpui::Pixels>> {
    vcx.debug_bounds(name)
}

fn hover(vcx: &mut VisualTestContext, name: &'static str) {
    let at = drawn(vcx, name)
        .unwrap_or_else(|| panic!("no element `{name}` was drawn"))
        .center();
    vcx.simulate_mouse_move(at, None, Modifiers::none());
    settle(vcx);
}

#[test]
fn a_book_on_the_device_has_the_mark_of_the_device_on_its_cover() {
    let mut cx = TestAppContext::single();
    let (_, vcx) = open(&mut cx, device_fake(), Appearance::default(), 1280., 800.);
    let tile = drawn(vcx, "tile 1").expect("tile 1");
    let badge = drawn(vcx, "device-badge 1").expect("the mark of Middlemarch");
    assert_eq!(f(badge.size.width), 22.);
    assert_eq!(f(tile.right() - badge.right()), 6., "{badge:?} in {tile:?}");
    assert!(drawn(vcx, "device-badge 2").is_none());
}

#[test]
fn a_book_without_the_contents_of_a_device_has_no_mark() {
    let mut cx = TestAppContext::single();
    let mut fake = device_fake();
    fake.contents = None;
    let (_, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    assert!(drawn(vcx, "device-badge 1").is_none());
    hover(vcx, "tile 2");
    assert!(drawn(vcx, "tile-send 2").is_none());
}

#[test]
fn the_pointer_on_a_book_off_the_device_shows_its_send_button() {
    let mut cx = TestAppContext::single();
    let fake = device_fake();
    let sent = fake.sent.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    assert!(drawn(vcx, "tile-send 2").is_none());

    hover(vcx, "tile 2");
    let tile = drawn(vcx, "tile 2").expect("tile 2");
    let send = drawn(vcx, "tile-send 2").expect("the send button of Persuasion");
    assert_eq!(f(send.left() - tile.left()), 8., "{send:?} in {tile:?}");
    assert_eq!(f(tile.right() - send.right()), 8., "{send:?} in {tile:?}");

    hover(vcx, "tile 1");
    assert!(drawn(vcx, "tile-send 1").is_none());
    assert_eq!(
        view.read_with(vcx, |v, _| v.desk.hovered_book),
        Some(BookId(1))
    );

    hover(vcx, "tile 2");
    let send = drawn(vcx, "tile-send 2").expect("the send button");
    vcx.simulate_click(send.center(), Modifiers::none());
    settle(vcx);
    assert_eq!(*sent.lock().unwrap(), [BookId(2)]);
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.screen),
        ryn_view::state::Screen::Library
    );
}

#[test]
fn the_list_has_the_column_of_the_device() {
    let mut cx = TestAppContext::single();
    let fake = device_fake();
    let sent = fake.sent.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.set_layout(Layout::List, cx));
    let title = drawn(vcx, "th-title").expect("the title column");
    let column = drawn(vcx, "th-device").expect("the column of the device");
    assert_eq!(f(column.size.width), 96.);
    assert_eq!(column.left(), title.right(), "after the title");
    assert!(drawn(vcx, "row-on-device 1").is_some());
    assert!(drawn(vcx, "row-on-device 2").is_none());

    assert!(drawn(vcx, "row-send 2").is_none());
    hover(vcx, "list-title 2");
    let send = drawn(vcx, "row-send 2").expect("the send button of the row");
    assert!(send.left() >= column.left() && send.right() <= column.right());
    vcx.simulate_click(send.center(), Modifiers::none());
    settle(vcx);
    assert_eq!(*sent.lock().unwrap(), [BookId(2)]);
}

#[test]
fn the_list_without_a_device_has_no_column_of_the_device() {
    let mut cx = TestAppContext::single();
    let mut fake = device_fake();
    fake.devices = vec![];
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.set_layout(Layout::List, cx));
    assert!(drawn(vcx, "th-title").is_some());
    assert!(drawn(vcx, "th-device").is_none());
}

#[test]
fn the_device_card_ejects_the_device() {
    let mut cx = TestAppContext::single();
    let fake = device_fake();
    let ejected = fake.ejected.clone();
    let (_, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let eject = drawn(vcx, "device-eject").expect("the eject button");
    assert!(f(eject.right()) <= 236., "{eject:?}");
    assert_eq!(f(eject.size.width), 28.);
    vcx.simulate_click(eject.center(), Modifiers::none());
    settle(vcx);
    assert_eq!(
        *ejected.lock().unwrap(),
        [PathBuf::from("/Volumes/KOBOeReader")]
    );
}

#[test]
fn the_device_card_without_a_device_has_no_eject_button() {
    let mut cx = TestAppContext::single();
    let mut fake = device_fake();
    fake.devices = vec![];
    let (_, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    assert!(drawn(vcx, "device-eject").is_none());
}

#[test]
fn the_device_card_shows_and_says_its_hints() {
    let mut cx = TestAppContext::single();
    let (_, vcx) = open(&mut cx, device_fake(), Appearance::default(), 1280., 800.);
    assert!(drawn(vcx, "device-hints").is_none(), "nothing to say");

    let mut cx = TestAppContext::single();
    let mut fake = device_fake();
    fake.devices.push(DeviceInfo {
        name: "Kindle".into(),
        mount_point: PathBuf::from("/media/second"),
        model: Some("Kindle".into()),
        kind: DeviceKind::Kindle,
        ..Default::default()
    });
    fake.contents.as_mut().expect("the contents").not_yet_added = 1;
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |_, _, cx| cx.notify());
    let hints = drawn(vcx, "device-hints").expect("the hints");
    let head = drawn(vcx, "device-card-head").expect("the head of the card");
    assert!(hints.top() > head.top(), "{hints:?} {head:?}");
    assert!(f(hints.size.height) >= 34., "{hints:?}");
    let said = find_node(vcx, Role::Button, "Review changes")
        .and_then(|button| button.description().map(str::to_owned))
        .expect("the words of the button");
    assert!(
        said.contains("Eject to add 1 book. 1 more e-reader is connected"),
        "{said:?}"
    );
}

#[test]
fn the_device_card_has_a_more_button_after_review_changes() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_devices(&mut cx, Devices::new(vec![kobo_with_id()]));
    assert!(
        press_to(vcx, "shift-tab", 12, Role::Button, "More for Kobo Clara 2E"),
        "Shift+Tab reaches the … of the card: {:?}",
        names_of_role(vcx, Role::Button)
    );
    let more = focused_node(vcx).expect("the focus");
    assert_eq!(more.is_expanded(), Some(false));
    press(vcx, "shift-tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Review changes".to_owned())),
        "… is the tab stop right after Review changes"
    );
}

#[test]
fn return_on_more_opens_the_menu_of_the_device_and_escape_closes_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_devices(&mut cx, Devices::new(vec![kobo_with_id()]));
    assert!(press_to(
        vcx,
        "shift-tab",
        12,
        Role::Button,
        "More for Kobo Clara 2E"
    ));
    press(vcx, "enter");
    let menu = find_node(vcx, Role::Menu, "Kobo Clara 2E");
    assert!(menu.is_some(), "the menu is named by the device");
    assert_eq!(
        focused(vcx),
        Some((
            Role::MenuItem,
            "Sync, Choose what to sync\u{a0}\u{2060}· 13 changes".to_owned()
        ))
    );
    assert_eq!(
        find_node(vcx, Role::Button, "More for Kobo Clara 2E").and_then(|n| n.is_expanded()),
        Some(true)
    );
    assert!(
        find_node(vcx, Role::MenuItem, "Eject device").is_none(),
        "the menu of the device has no Eject device"
    );
    press(vcx, "escape");
    assert!(find_node(vcx, Role::Menu, "Kobo Clara 2E").is_none());
    assert!(
        focused(vcx).is_some_and(|(_, said)| said == "More for Kobo Clara 2E"),
        "{:?}",
        focused(vcx)
    );
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
}

#[test]
fn down_on_more_and_the_menu_key_on_review_changes_open_the_menu() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_devices(&mut cx, Devices::new(vec![kobo_with_id()]));
    assert!(press_to(
        vcx,
        "shift-tab",
        12,
        Role::Button,
        "More for Kobo Clara 2E"
    ));
    press(vcx, "down");
    assert!(
        focused(vcx).is_some_and(|(role, said)| role == Role::MenuItem && said.starts_with("Sync")),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "escape");
    press(vcx, "shift-tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Review changes".to_owned()))
    );
    press(vcx, "shift-f10");
    assert!(
        focused(vcx).is_some_and(|(role, said)| role == Role::MenuItem && said.starts_with("Sync")),
        "{:?}",
        focused(vcx)
    );
}

#[test]
fn sync_of_the_menu_opens_the_sync_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_devices(&mut cx, Devices::new(vec![kobo_with_id()]));
    assert!(press_to(
        vcx,
        "shift-tab",
        12,
        Role::Button,
        "More for Kobo Clara 2E"
    ));
    press(vcx, "enter");
    press(vcx, "enter");
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Sync);
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Eject device".to_owned()))
    );
}

#[test]
fn the_menu_of_the_device_holds_only_sync() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_devices(&mut cx, Devices::new(vec![kobo_with_id()]));
    assert!(press_to(
        vcx,
        "shift-tab",
        12,
        Role::Button,
        "More for Kobo Clara 2E"
    ));
    press(vcx, "enter");
    let items: Vec<String> = names_of_role(vcx, Role::MenuItem);
    assert_eq!(items.len(), 1, "{items:?}");
    assert!(items[0].starts_with("Sync"), "{items:?}");
}

#[test]
fn the_eject_button_of_the_card_ejects_and_gives_the_focus_to_sync() {
    let mut cx = TestAppContext::single();
    let backend = Devices::new(vec![kobo_with_id()]);
    let ejected = backend.ejected.clone();
    let (_view, vcx) = open_devices(&mut cx, backend);
    assert!(press_to(
        vcx,
        "shift-tab",
        12,
        Role::Button,
        "Eject Kobo Clara 2E"
    ));
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(*ejected.lock().unwrap(), 1);
    assert!(find_node(vcx, Role::Button, "Review changes").is_none());
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(role, said)| *role == Role::Button && said.starts_with("Sync")),
        "{now:?}"
    );
}

#[test]
fn a_device_connected_at_the_start_is_said() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_library_with_kobo(&mut cx, sync_fake_with_highlight());
    let first = live_status(vcx, "Kobo Clara 2E, Connected");
    assert!(first.is_some(), "the status of the device");
    let nodes = tree(vcx);
    let words = first
        .and_then(|id| nodes.get(&id))
        .and_then(|n| n.label())
        .unwrap_or_default()
        .to_owned();
    assert!(words.contains("8 changes from the Kobo"), "{words:?}");
    settle(vcx);
    assert_eq!(live_status(vcx, "Kobo Clara 2E, Connected"), first);
}

#[test]
fn the_status_of_a_device_names_review_changes_and_its_place() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with_kobo(&mut cx);
    let (_, said) = live_status_words(vcx, "Kobo Clara 2E, Connected")
        .unwrap_or_else(|| panic!("no status of the device in {:?}", statuses(vcx)));
    assert!(said.contains("8 changes from the Kobo"), "{said:?}");
    assert!(
        said.contains("Review changes is in the sidebar"),
        "{said:?}"
    );
    let back = ryn_ui::keys::label("⇧Tab");
    assert!(
        said.contains(&format!("{back} three times from the search")),
        "{said:?}"
    );
}

#[test]
fn review_changes_of_the_sidebar_names_the_device() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sync(&mut cx, sync_fake());
    let nodes = tree(vcx);
    let (_, review) = find_with_id(&nodes, Role::Button, "Review changes")
        .unwrap_or_else(|| panic!("no Review changes in {:?}", names_of(&nodes, Role::Button)));
    let said = review.description().unwrap_or_default();
    assert!(
        said.contains("Kobo Clara 2E"),
        "Review changes says {said:?}"
    );
}

#[test]
fn review_changes_of_the_sidebar_opens_the_review_with_its_focus() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library_with_review(&mut cx);
    update(&view, vcx, |v, window, cx| {
        v.review_device_changes(window, cx)
    });
    let screen = view.read_with(vcx, |v, _| v.state.screen);
    assert_eq!(screen, Screen::Sync);
    let from = direction_title(SyncDirection::FromDevice);
    assert_eq!(
        focused(vcx),
        Some((Role::Tab, format!("{from}, 8 changes"))),
        "the review has the focus"
    );
}

#[test]
fn return_on_review_changes_of_the_sidebar_opens_the_review() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_library_with_review(&mut cx);
    assert!(
        press_until(vcx, "shift-tab", 12, |role, name| role == Role::Button
            && name == "Review changes"),
        "shift-Tab reaches Review changes"
    );
    press(vcx, "enter");
    let now = focused(vcx);
    assert_eq!(
        now.as_ref().map(|(role, _)| *role),
        Some(Role::Tab),
        "the review has the focus: {now:?}"
    );
    press(vcx, "escape");
    let back = focused(vcx);
    assert_eq!(
        back,
        Some((Role::Button, "Review changes".to_owned())),
        "the focus is back on the button of the review"
    );
}

#[test]
fn apply_in_the_review_of_the_sidebar_gives_the_focus_to_its_direction() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library_with_review(&mut cx);
    update(&view, vcx, |v, window, cx| {
        v.review_device_changes(window, cx)
    });
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Tab));
    update(&view, vcx, |v, window, cx| v.apply_sync(window, cx));
    let now = focused(vcx);
    let card = direction_title(SyncDirection::FromDevice);
    assert!(
        now.as_ref()
            .is_some_and(|(role, name)| *role == Role::Group && name == card),
        "the focus is on {now:?}"
    );
}

#[test]
fn review_changes_of_the_sidebar_counts_each_direction() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_two_books_with_review(&mut cx);
    let nodes = tree(vcx);
    let button = nodes
        .values()
        .find(|n| n.role() == Role::Button && n.label() == Some("Review changes"))
        .expect("Review changes");
    let said = button.description().unwrap_or_default().to_owned();
    assert!(
        said.contains("8 changes from the Kobo, 5 changes to the Kobo"),
        "{said:?}"
    );
    assert!(!said.contains("13 changes"), "{said:?}");
}

#[test]
fn apply_after_review_changes_gives_the_focus_to_its_direction_in_every_timing() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books_with_review(&mut cx);
    update(&view, vcx, |v, window, cx| {
        v.review_device_changes(window, cx);
        // The focus that the trap of the sheet remembers must not be the card of the direction.
        window.blur();
    });
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Tab));
    update(&view, vcx, |v, window, cx| v.apply_sync(window, cx));
    let now = focused(vcx);
    let card = ryn_view::sync::direction_title(SyncDirection::FromDevice);
    assert!(
        now.as_ref()
            .is_some_and(|(role, name)| *role == Role::Group && name == card),
        "the focus is on {now:?}"
    );
}

#[test]
fn the_head_of_the_device_card_gives_its_focus_to_the_sync_screen() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library_with_kobo(&mut cx, sync_fake());
    let head = vcx
        .debug_bounds("device-card-head")
        .expect("the head of the device card");
    let at = gpui::point(head.left() + gpui::px(12.), head.center().y);
    vcx.simulate_click(at, gpui::Modifiers::none());
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Sync);
    let node = focused_node(vcx).expect("a node has the focus");
    let nodes = tree(vcx);
    assert!(
        name(&nodes, &node).starts_with("Eject device"),
        "the focus is on {:?}",
        name(&nodes, &node)
    );
}

fn books_with_a_send_button(vcx: &mut VisualTestContext) -> Vec<String> {
    let nodes = tree(vcx);
    let mut books: Vec<String> = nodes
        .iter()
        .filter(|(_, n)| n.label().is_some_and(|l| l.starts_with("Book ")))
        .filter(|(id, _)| {
            nodes_inside(&nodes, **id)
                .iter()
                .any(|n| name(&nodes, n).starts_with("Send"))
        })
        .filter_map(|(_, n)| n.label().map(|l| l[..6].to_owned()))
        .collect();
    books.sort();
    books
}

#[test]
fn the_send_button_follows_the_keyboard_between_the_books() {
    for (layout, next, back) in [
        (Layout::Grid, "right", "left"),
        (Layout::List, "down", "up"),
    ] {
        let mut cx = TestAppContext::single();
        let mut fake = Fake::new(numbered_books(3));
        fake.devices = vec![kobo_without_counts()];
        fake.contents = Some(DeviceContents::default());
        let (view, vcx) = open_with(&mut cx, fake);
        update(&view, vcx, |v, _, cx| v.set_layout(layout, cx));
        assert!(tab_to(vcx, "Book 1", 60), "{layout:?}: Tab reaches it");
        settle(vcx);
        assert_eq!(books_with_a_send_button(vcx), ["Book 1"], "{layout:?}");
        press(vcx, next);
        settle(vcx);
        assert_eq!(books_with_a_send_button(vcx), ["Book 2"], "{layout:?}");
        press(vcx, back);
        settle(vcx);
        assert_eq!(books_with_a_send_button(vcx), ["Book 1"], "{layout:?}");
        press(vcx, "tab");
        settle(vcx);
        let send = focused(vcx);
        assert!(
            send.as_ref().is_some_and(|(_, n)| n.starts_with("Send")),
            "{layout:?}: {send:?}"
        );
        assert_eq!(books_with_a_send_button(vcx), ["Book 1"], "{layout:?}");
        press(vcx, "tab");
        settle(vcx);
        assert!(books_with_a_send_button(vcx).is_empty(), "{layout:?}");
    }
}

#[test]
fn a_send_from_a_book_of_the_library_offers_to_eject_the_device() {
    for (layout, book, send) in [
        (Layout::Grid, "tile 2", "tile-send 2"),
        (Layout::List, "list-title 2", "row-send 2"),
    ] {
        let mut cx = TestAppContext::single();
        let fake = device_fake();
        let ejected = fake.ejected.clone();
        let (view, vcx) = open_with(&mut cx, fake);
        update(&view, vcx, |v, _, cx| v.set_layout(layout, cx));
        hover(vcx, book);
        let at = bounds(vcx, send).center();
        vcx.simulate_click(at, Modifiers::none());
        settle(vcx);
        assert_eq!(
            focused(vcx),
            Some((Role::Button, "Eject device".to_owned())),
            "{layout:?}"
        );
        press(vcx, "enter");
        settle(vcx);
        assert_eq!(ejected.lock().unwrap().len(), 1, "{layout:?}");
    }
}

#[test]
fn the_focus_goes_back_to_the_book_whose_send_button_is_gone() {
    for layout in [Layout::Grid, Layout::List] {
        let mut cx = TestAppContext::single();
        let mut fake = device_fake();
        fake.contents = Some(DeviceContents::default());
        let (view, vcx) = open_with(&mut cx, fake);
        update(&view, vcx, |v, _, cx| v.set_layout(layout, cx));
        assert!(tab_to(vcx, "Middlemarch", 60), "{layout:?}");
        press(vcx, "tab");
        let send = focused(vcx);
        assert!(
            send.as_ref().is_some_and(|(_, n)| n.starts_with("Send")),
            "{layout:?}: {send:?}"
        );
        press(vcx, "enter");
        settle(vcx);
        assert_eq!(
            focused(vcx),
            Some((Role::Button, "Eject device".to_owned())),
            "{layout:?}"
        );
        assert!(books_with_a_send_button(vcx).is_empty(), "{layout:?}");
        press(vcx, "escape");
        settle(vcx);
        let back = focused(vcx);
        assert!(
            back.as_ref()
                .is_some_and(|(_, n)| n.starts_with("Middlemarch")),
            "{layout:?}: {back:?}"
        );
    }
}
