//! The Other devices settings: the server and its status, the connection fields, Show
//! libraries from, a request to pair, and the access level of each device.

use crate::common;

use std::collections::HashMap;

use common::*;
use gpui::accesskit::{Node, NodeId, Role};
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::settings::SettingsMenu;
use ryn_view::settings::state::{Confirm, Tab};

/// The server of this computer with one request to pair (`SettingsMacs.dc.html`).
fn with_request() -> Fake {
    let mut backend = middlemarch();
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
    backend
}

/// The access menu opens on Read, and Read says a sentence that stands alone, not "Also
/// keep progress, …".
#[test]
fn the_level_read_says_a_sentence_that_stands_alone() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, with_request(), Tab::Devices);
    view.update_in(vcx, |v, _, cx| {
        v.toggle_menu(
            SettingsMenu::RequestLevel {
                id: "macbook-air".into(),
                at: Timestamp(0),
            },
            cx,
        )
    });
    settle(vcx);
    let nodes = tree(vcx);
    let read = nodes
        .values()
        .find(|n| {
            matches!(n.role(), Role::MenuItem | Role::MenuItemRadio)
                && n.label() == Some(Level::Reading.label())
        })
        .expect("the item Read");
    let description = read.description().unwrap_or_default();
    assert!(
        !description.starts_with("Also") && description.contains("keep progress"),
        "{description:?}"
    );
}

/// A screen reader hears the status line of the server in sentences, with the device that
/// asks. The drawn "1 asks to connect" has no noun.
#[test]
fn the_status_of_the_server_names_the_device_that_asks() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, with_request(), Tab::Devices);
    let nodes = tree(vcx);
    let status = read_texts(&nodes, "1 device asks to connect");
    assert_eq!(
        status,
        ["Running. No devices connected. 1 device asks to connect."],
        "{status:?}"
    );
    assert_eq!(times_said(&nodes, "1 asks to connect"), 0);
}

/// The value of the network menu is said once, in the name of the button ("Network: …").
/// The drawn value is no text of the panel: Orca would say it before the name of the button.
#[test]
fn the_value_of_listen_on_is_said_once() {
    let mut backend = middlemarch();
    let status = ServerStatus {
        enabled: true,
        running: true,
        name: "Sid’s iMac".into(),
        listen: ListenAddress::ThisMac,
        port: 7313,
        ..ServerStatus::default()
    };
    let value = status.listen_label();
    backend.server = Some(status);
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    let nodes = tree(vcx);
    let button = format!("Network: {value}");
    assert!(
        labeled(&nodes, Role::Button, &button).is_some(),
        "the button {button:?}"
    );
    let texts = read_texts(&nodes, &value);
    assert!(texts.is_empty(), "{texts:?}");
    assert_eq!(times_said(&nodes, &value), 1);
}

/// The two items of "Show libraries from": this computer, then Another device.
fn libraries_from(vcx: &mut VisualTestContext) -> Vec<String> {
    radios(&tree(vcx), "Show libraries from")
        .into_iter()
        .map(|(n, _)| n)
        .collect()
}

/// The switch of the server says the name of the server, a row of a paired device says the
/// device on its buttons, and the menu of its access opens on the chosen level.
#[test]
fn other_devices_say_the_server_and_the_device_of_each_button() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.server = Some(ServerStatus {
        enabled: true,
        running: true,
        name: "Sid’s iMac".into(),
        port: 7313,
        ..ServerStatus::default()
    });
    backend.macs.lock().unwrap().macs = vec![PairedMac {
        id: "ipad".into(),
        name: "Sid’s iPad".into(),
        level: Level::Reading,
        connected: false,
        last_connected: None,
        paired_at: Timestamp(0),
    }];
    let (view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    let nodes = tree(vcx);
    assert!(
        labeled(&nodes, Role::Switch, "Readwyn server").is_some(),
        "{:?}",
        names_of(&nodes, Role::Switch)
    );
    let buttons = names_of(&nodes, Role::Button);
    let level = format!("Access of Sid’s iPad: {}", Level::Reading.label());
    for wanted in ["Remove Sid’s iPad…", level.as_str()] {
        assert!(
            buttons.iter().any(|b| b == wanted),
            "no {wanted} in {buttons:?}"
        );
    }
    view.update_in(vcx, |v, _, cx| {
        v.toggle_menu(SettingsMenu::MacLevel("ipad".into()), cx)
    });
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::MenuItemRadio, Level::Reading.label().to_owned()))
    );
}

/// The empty address field does not say its sample address as if it were its text, and it
/// says that a pairing code comes after Connect. The code field says that the pairing
/// starts by itself after the sixth digit.
#[test]
fn the_fields_of_a_connection_say_what_they_hold_and_what_comes_next() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Devices);
    view.update_in(vcx, |v, _, cx| v.type_address("", cx));
    settle(vcx);
    let nodes = tree(vcx);
    let address = labeled(&nodes, Role::TextInput, "Address").expect("the field Address");
    assert_eq!(
        address.placeholder(),
        Some("Empty. For example, 192.168.1.20:7313")
    );
    let connect = labeled(&nodes, Role::Button, "Connect").expect("the button Connect");
    assert!(
        connect
            .description()
            .is_some_and(|d| d.contains("pairing code")),
        "{:?}",
        connect.description()
    );

    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.connection = waiting_for_code(LinkState::NeedsPairing);
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    let nodes = tree(vcx);
    let code = labeled(&nodes, Role::TextInput, "Pairing code").expect("the field Pairing code");
    assert!(
        code.placeholder()
            .is_some_and(|p| p.contains("sixth digit")),
        "{:?}",
        code.placeholder()
    );
}

/// "Show libraries from" is one tab stop, and the arrow keys choose the other item and take
/// the focus with them.
#[test]
fn show_libraries_from_is_one_tab_stop_that_the_arrows_choose() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Devices);
    let items = libraries_from(vcx);
    assert_eq!(items.len(), 2, "{items:?}");
    let (this, another) = (items[0].clone(), items[1].clone());
    tab_to_one_of(vcx, Role::RadioButton, &[this.as_str()]).expect("Tab reaches this computer");
    press(vcx, "down");
    assert!(view.read_with(vcx, |v, _| v.state.another_chosen()));
    assert_eq!(focused(vcx), Some((Role::RadioButton, another.clone())));
    press(vcx, "up");
    assert!(!view.read_with(vcx, |v, _| v.state.another_chosen()));
    assert_eq!(focused(vcx), Some((Role::RadioButton, this)));
}

/// The address field does not say the sample address as its name, and the code field does
/// not say the command beside it ("ryn-server code").
#[test]
fn the_address_and_the_code_fields_say_their_names() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Devices);
    view.update_in(vcx, |v, _, cx| v.type_address("", cx));
    settle(vcx);
    let inputs = names_of(&tree(vcx), Role::TextInput);
    assert!(
        inputs.iter().any(|n| n == "Address"),
        "no field Address in {inputs:?}"
    );

    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.connection = waiting_for_code(LinkState::NeedsPairing);
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    assert_eq!(
        focused(vcx),
        Some((Role::TextInput, "Pairing code".to_owned()))
    );
}

/// After the code, the code field goes away, and the focus goes to "Disconnect…" of the
/// card, which says the device and its state. The focus does not go to the frame of the
/// window. The state of the button says only the state, not the address again after the
/// line of the card.
#[test]
fn the_end_of_a_pairing_takes_the_focus_to_the_card_of_the_device() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.connection = waiting_for_code(LinkState::NeedsPairing);
    let next = backend.next_connection.clone();
    let (view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    assert_eq!(
        focused(vcx),
        Some((Role::TextInput, "Pairing code".to_owned()))
    );
    *next.lock().unwrap() = Some(waiting_for_code(LinkState::Connected));
    view.update_in(vcx, |v, _, cx| v.reload(cx));
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Disconnect from Mac A…".to_owned()))
    );
    let nodes = tree(vcx);
    let disconnect =
        labeled(&nodes, Role::Button, "Disconnect from Mac A…").expect("the button Disconnect");
    assert_eq!(disconnect.description(), Some("Connected"));
}

/// The row of a request is one text with the name, and Allow says the number with what to
/// check. With the name and the number as short loose texts, Orca reads " asks to connect"
/// alone.
#[test]
fn the_row_of_a_request_to_pair_is_one_text_and_allow_says_the_number() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, with_request(), Tab::Devices);
    let nodes = tree(vcx);
    // The status line of the server also counts the requests ("1 asks to connect").
    let read = read_texts(&nodes, "MacBook Air asks to connect");
    assert_eq!(read.len(), 1, "{read:?}");
    assert!(
        read[0].starts_with("Sid’s MacBook Air asks to connect. "),
        "{read:?}"
    );
    assert!(read_texts(&nodes, "same number").is_empty());
    let allow = description_of(&nodes, Role::Button, "Allow Sid’s MacBook Air");
    assert_eq!(
        allow,
        "Pairing number 731 054. Allow only if Sid’s MacBook Air shows the same number."
    );
}

/// The access menu has the name of its button, and Admin says the caution. Without a name,
/// Orca names the menu by the caution under Admin.
#[test]
fn the_access_menu_has_the_name_of_its_button() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, with_request(), Tab::Devices);
    view.update_in(vcx, |v, _, cx| {
        v.toggle_menu(
            SettingsMenu::RequestLevel {
                id: "macbook-air".into(),
                at: Timestamp(0),
            },
            cx,
        )
    });
    settle(vcx);
    let nodes = tree(vcx);
    assert!(
        labeled(&nodes, Role::Menu, "Access of Sid’s MacBook Air").is_some(),
        "the menu has the name of its button"
    );
    let admin = nodes
        .values()
        .find(|n| {
            matches!(n.role(), Role::MenuItem | Role::MenuItemRadio)
                && n.label() == Some(Level::Admin.label())
        })
        .expect("the item Admin");
    let caution = Level::Admin.caution().expect("the caution of Admin");
    assert!(
        admin.description().is_some_and(|d| d.ends_with(caution)),
        "{:?}",
        admin.description()
    );
    assert!(read_texts(&nodes, caution).is_empty());
}

/// The port field has a name. Without it, Orca says its sample port as its name.
#[test]
fn the_port_field_says_its_name() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, with_request(), Tab::Devices);
    let nodes = tree(vcx);
    // The label of the boards: "Port for devices" (`SettingsMacsOff.dc.html`).
    let port = ryn_text::text!("settings-devices-port");
    assert!(
        labeled(&nodes, Role::TextInput, port).is_some(),
        "the field {port}"
    );
    assert!(
        !nodes
            .values()
            .any(|n| n.role() == Role::Label && n.value().or(n.label()) == Some(port)),
        "the drawn label is not read"
    );
}

/// Allow removes its own row, and the focus goes to the access button of the paired device.
/// The focus does not fall to the window ("Settings frame").
#[test]
fn allow_gives_the_focus_to_the_access_button_of_the_device() {
    let mut cx = TestAppContext::single();
    let backend = with_request();
    let macs = backend.macs.clone();
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    assert!(tab_to_role_named(
        vcx,
        Role::Button,
        "Allow Sid’s MacBook Air"
    ));
    // The server pairs the device: the next load of the list shows it, without the request.
    {
        let mut macs = macs.lock().unwrap();
        macs.requests.clear();
        macs.macs = vec![PairedMac {
            id: "macbook-air".into(),
            name: "Sid’s MacBook Air".into(),
            level: Level::Reading,
            connected: false,
            last_connected: None,
            paired_at: Timestamp(0),
        }];
    }
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((
            Role::Button,
            format!("Access of Sid’s MacBook Air: {}", Level::Reading.label())
        ))
    );
}

/// "Your access" says the level, a text of one word, with what the access allows: the level
/// and its words are one text.
#[test]
fn your_access_says_its_level() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.64.1:7314".into(),
        },
        state: LinkState::Connected,
        name: "Mac A".into(),
        level: Some(Level::Reading),
        message: None,
        asked_for: None,
        headless: false,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
    };
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    let nodes = tree(vcx);
    let read = read_texts(&nodes, Level::Reading.your_access());
    assert_eq!(read.len(), 1, "{read:?}");
    assert_eq!(
        read[0],
        format!(
            "Your access: {}. {}",
            Level::Reading.label(),
            Level::Reading.your_access()
        )
    );
}

/// The labels of the tree that have a label but no value. AT-SPI gives the value of a
/// label as its name (`label_comes_from_value` of AccessKit): Orca reads such a label as a
/// text without words.
fn labels_without_words(nodes: &HashMap<NodeId, Node>) -> Vec<String> {
    nodes
        .values()
        .filter(|n| n.role() == Role::Label && n.value().is_none())
        .filter_map(|n| n.label())
        .map(str::to_owned)
        .collect()
}

/// "Your access" is one label with the level and what it allows, and its words are its
/// value, not only its label. Otherwise Orca reads nothing of it as the focus goes into the
/// panel "Your access", and the reader never hears the level ("access: Read").
#[test]
fn your_access_gives_its_words_as_the_value_of_its_label() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.64.1:7314".into(),
        },
        state: LinkState::Connected,
        name: "Mac A".into(),
        level: Some(Level::Reading),
        message: None,
        asked_for: None,
        headless: false,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
    };
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    let nodes = tree(vcx);
    let spoken = format!(
        "Your access: {}. {}",
        Level::Reading.label(),
        Level::Reading.your_access()
    );
    assert!(
        nodes
            .values()
            .any(|n| n.role() == Role::Label && n.value() == Some(spoken.as_str())),
        "no label gives {spoken:?} as its value"
    );
    let without = labels_without_words(&nodes);
    assert!(without.is_empty(), "{without:?}");
}

/// The row of a request to pair is one label with the name of the device, and its words are
/// its value, not only its label. Otherwise Orca reads nothing of it as the focus goes into
/// the panel "Paired devices", and the reader never hears which device asks to connect.
#[test]
fn the_row_of_a_request_to_pair_gives_its_words_as_the_value_of_its_label() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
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
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    let nodes = tree(vcx);
    assert!(
        nodes.values().any(|n| n.role() == Role::Label
            && n.value()
                .is_some_and(|v| v.starts_with("Sid’s MacBook Air asks to connect. "))),
        "no label gives the request as its value"
    );
    let without = labels_without_words(&nodes);
    assert!(without.is_empty(), "{without:?}");
}

/// The server of this computer on a network that devices can reach, with the icon in the
/// menu bar or the tray (`SettingsMacs.dc.html`).
fn on_a_network() -> Fake {
    let mut backend = middlemarch();
    backend.server = Some(ServerStatus {
        enabled: true,
        running: true,
        name: "Sid’s iMac".into(),
        listen: ListenAddress::Network("192.168.1.20".into()),
        port: 7313,
        addresses: vec!["192.168.1.20:7313".into()],
        menu_bar_icon: true,
        ..ServerStatus::default()
    });
    backend
}

/// The id of the group of the form with the label `label`.
fn group_id(nodes: &HashMap<NodeId, Node>, label: &str) -> NodeId {
    nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Group && n.label() == Some(label))
        .map(|(id, _)| *id)
        .unwrap_or_else(|| panic!("no group {label} in {:?}", names_of(nodes, Role::Group)))
}

/// The names of the nodes of `role` in the node `id`.
fn names_in(nodes: &HashMap<NodeId, Node>, id: NodeId, role: Role) -> Vec<String> {
    subtree(nodes, id)
        .iter()
        .filter_map(|c| nodes.get(c))
        .filter(|n| n.role() == role)
        .map(|n| name(nodes, n))
        .collect()
}

/// Other devices has four groups: "Readwyn server", "Show libraries from", "Paired
/// devices", and "Reader apps". The network menu, the port field, and the checkbox of the
/// icon are in the group "Readwyn server", and the drawn label "Network" is not read: the
/// menu says it ("Network: …").
#[test]
fn other_devices_has_four_groups_and_the_server_group_holds_the_network_and_the_icon() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, on_a_network(), Tab::Devices);
    let nodes = tree(vcx);
    let mut groups: Vec<String> = nodes
        .values()
        .filter(|n| matches!(n.role(), Role::Group | Role::RadioGroup))
        .filter_map(|n| n.label().map(str::to_owned))
        .collect();
    groups.sort();
    assert_eq!(
        groups,
        [
            "Paired devices",
            "Reader apps",
            "Readwyn server",
            "Show libraries from"
        ],
        "{groups:?}"
    );
    let server = group_id(&nodes, "Readwyn server");
    assert_eq!(names_in(&nodes, server, Role::Switch), ["Readwyn server"]);
    assert_eq!(
        names_in(&nodes, server, Role::Button),
        ["Network: 192.168.1.20"]
    );
    assert_eq!(
        names_in(&nodes, server, Role::TextInput),
        [ryn_text::text!("settings-devices-port")]
    );
    let icon = ryn_view::settings::state::tray_option(ryn_api::system::NAME);
    assert_eq!(names_in(&nodes, server, Role::CheckBox), [icon]);
    let label = ryn_text::text!("settings-devices-listen-on");
    assert!(
        !nodes
            .values()
            .any(|n| n.role() == Role::Label && n.value().or(n.label()) == Some(label)),
        "the drawn label {label} is not read"
    );
}

/// The focus goes through the group "Readwyn server" in the drawn order: the switch, the
/// network menu, the port field, the checkbox of the icon, then "Show libraries from".
#[test]
fn the_focus_goes_through_the_server_group_in_the_drawn_order() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, on_a_network(), Tab::Devices);
    assert!(tab_to_role_named(vcx, Role::Switch, "Readwyn server"));
    let this = libraries_from(vcx)
        .first()
        .cloned()
        .expect("the item of this computer");
    let icon = ryn_view::settings::state::tray_option(ryn_api::system::NAME);
    let wanted = [
        (Role::Button, "Network: 192.168.1.20".to_owned()),
        (
            Role::TextInput,
            ryn_text::text!("settings-devices-port").to_owned(),
        ),
        (Role::CheckBox, icon),
        (Role::RadioButton, this),
    ];
    for stop in wanted {
        press(vcx, "tab");
        assert_eq!(focused(vcx), Some(stop));
    }
}

/// While the server is off, the group "Readwyn server" keeps the line "Network", without
/// the checkbox of the icon (`SettingsMacsOff.dc.html`).
#[test]
fn the_server_group_keeps_the_network_line_while_the_server_is_off() {
    let mut backend = middlemarch();
    let status = ServerStatus {
        name: "Sid’s iMac".into(),
        port: 7313,
        menu_bar_icon: true,
        ..ServerStatus::default()
    };
    let menu = format!("Network: {}", status.listen_label());
    backend.server = Some(status);
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    let nodes = tree(vcx);
    let server = group_id(&nodes, "Readwyn server");
    assert_eq!(names_in(&nodes, server, Role::Button), [menu]);
    assert!(names_of(&nodes, Role::CheckBox).is_empty());
}

/// While sharing pauses on another network, the group "Readwyn server" says the note of the
/// pause in place of the warning, and its button "Share on this network" comes after the
/// port field in the focus order (`SettingsMacsPaused.dc.html`).
#[test]
fn sharing_paused_says_the_note_and_its_button_comes_after_the_port() {
    let mut backend = on_a_network();
    let warning = backend
        .server
        .as_ref()
        .and_then(ServerStatus::listen_warning)
        .expect("the warning of the network");
    if let Some(status) = backend.server.as_mut() {
        status.network_paused = true;
        status.addresses.clear();
    }
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    let nodes = tree(vcx);
    let server = group_id(&nodes, "Readwyn server");
    let share = ryn_text::text!("settings-devices-share-here");
    // A small button (`SettingsMacsPaused.dc.html`, `.btn-sm`).
    assert_eq!(f(bounds(vcx, "share-here").size.height), 28.);
    assert_eq!(
        names_in(&nodes, server, Role::Button),
        ["Network: 192.168.1.20", share]
    );
    assert_eq!(
        times_said(&nodes, ryn_text::text!("settings-state-sharing-paused")),
        1
    );
    assert_eq!(times_said(&nodes, &warning), 0);
    assert!(tab_to_role_named(vcx, Role::Switch, "Readwyn server"));
    let wanted = [
        (Role::Button, "Network: 192.168.1.20".to_owned()),
        (
            Role::TextInput,
            ryn_text::text!("settings-devices-port").to_owned(),
        ),
        (Role::Button, share.to_owned()),
    ];
    for stop in wanted {
        press(vcx, "tab");
        assert_eq!(focused(vcx), Some(stop));
    }
}

/// The server of this computer while `file` does not parse: the status says the message of
/// the file and names the file (`SettingsMacsDamaged.dc.html`,
/// `SettingsMacsKeyDamaged.dc.html`).
fn with_damaged(file: DamagedFile) -> (Fake, String) {
    let mut backend = match file {
        DamagedFile::ServerKey => on_a_network(),
        _ => middlemarch(),
    };
    let message = match file {
        DamagedFile::ServerKey => ryn_text::text!("server-key-unreadable").to_owned(),
        _ => ryn_text::text!("core-file-unreadable", what = "server"),
    };
    let status = backend.server.get_or_insert_with(|| ServerStatus {
        name: "Sid’s iMac".into(),
        port: 7313,
        ..ServerStatus::default()
    });
    status.listen_error = Some(message.clone());
    status.damaged = Some(file);
    (backend, message)
}

/// Settings that do not parse: the group "Readwyn server" says the message once, and
/// "Reset…" comes after the port field in the focus order (`SettingsMacsDamaged.dc.html`).
#[test]
fn settings_that_do_not_parse_say_the_message_and_reset_comes_after_the_port() {
    let (backend, message) = with_damaged(DamagedFile::ServerSettings);
    let menu = format!(
        "Network: {}",
        backend.server.as_ref().unwrap().listen_label()
    );
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    let nodes = tree(vcx);
    let server = group_id(&nodes, "Readwyn server");
    let reset = ryn_text::text!("settings-reset");
    assert_eq!(
        names_in(&nodes, server, Role::Button),
        [menu.as_str(), reset]
    );
    assert_eq!(times_said(&nodes, &message), 1);
    assert!(tab_to_role_named(vcx, Role::Switch, "Readwyn server"));
    let wanted = [
        (Role::Button, menu),
        (
            Role::TextInput,
            ryn_text::text!("settings-devices-port").to_owned(),
        ),
        (Role::Button, reset.to_owned()),
    ];
    for stop in wanted {
        press(vcx, "tab");
        assert_eq!(focused(vcx), Some(stop));
    }
}

/// "Reset…" of a stored key that does not parse asks first: the alert says that each
/// paired device must pair again (`SettingsMacsResetKey.dc.html`).
#[test]
fn reset_of_the_key_asks_first_and_the_alert_says_what_goes() {
    let (backend, _) = with_damaged(DamagedFile::ServerKey);
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    click_on(vcx, "reset-damaged-file");
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.confirm.clone()),
        Some(Confirm::ResetFile {
            file: DamagedFile::ServerKey
        })
    );
    let nodes = tree(vcx);
    let title = ryn_text::text!("settings-state-reset-server-key-title");
    assert!(times_said(&nodes, title) > 0, "the alert says its title");
    let text = ryn_text::text!("settings-state-reset-server-key");
    assert!(times_said(&nodes, text) > 0, "the alert says what goes");
    bounds(vcx, "confirm-go");
}

/// Another failure to listen (a port in use) offers no "Reset…".
#[test]
fn another_failure_to_listen_offers_no_reset() {
    let (mut backend, _) = with_damaged(DamagedFile::ServerSettings);
    if let Some(status) = backend.server.as_mut() {
        status.damaged = None;
    }
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    let reset = vcx.debug_bounds("reset-damaged-file");
    assert!(reset.is_none(), "{reset:?}");
}
