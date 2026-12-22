//! The tabs and the scroll of Settings: each tab opens at the top of its page, not at the
//! place where the last tab was left, Tab scrolls to the focused control, and Page Up and
//! Page Down scroll the page.
//!
//! The window of Settings takes the height of its tab, at most 80 % of the display. At
//! Larger text 200 % the pages are taller than the window, so that they scroll.
//!
//! The keyboard and a screen reader in Settings: the tabs, the radio buttons, and the
//! places of the controls.

use crate::common;

use std::sync::Arc;

use common::*;
use gpui::accesskit::{Node, Role};
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

/// Settings › Accessibility at Larger text 200 %.
fn open_at_200(cx: &mut TestAppContext) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    open_tab_at_200(cx, Tab::Accessibility)
}

/// Settings on `tab` at Larger text 200 %.
fn open_tab_at_200(
    cx: &mut TestAppContext,
    tab: Tab,
) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        let mut appearance = Appearance::default();
        appearance.accessibility.larger_text = LargerText::Percent200;
        ryn_ui::theme::apply(appearance, cx);
    });
    let backend = Arc::new(Fake::new(vec![]));
    let (view, vcx) =
        cx.add_window_view(move |window, cx| SettingsWindow::new(backend, tab, window, cx));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    settle(vcx);
    (view, vcx)
}

#[test]
fn a_tab_opens_at_the_top_of_its_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_at_200(&mut cx);
    let top = bounds(vcx, "larger-text-sizes").top();
    view.update_in(vcx, |view, window, cx| {
        view.show_tab(Tab::Reading, window, cx)
    });
    settle(vcx);
    view.update_in(vcx, |view, _, _| view.scroll_to_end());
    settle(vcx);
    view.update_in(vcx, |view, window, cx| {
        view.show_tab(Tab::Accessibility, window, cx)
    });
    settle(vcx);
    assert_eq!(bounds(vcx, "larger-text-sizes").top(), top);
}

/// The role, the name, and the top and bottom edges of the focused control, and the top
/// and bottom edges of the window.
fn focused_edges(vcx: &mut VisualTestContext) -> Option<(Role, String, f64, f64, f64, f64)> {
    let nodes = tree(vcx);
    let view = nodes
        .values()
        .find(|n| n.role() == Role::Window)
        .and_then(|n| n.bounds())?;
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    let node = nodes.get(&focus)?;
    let b = node.bounds()?;
    let name = node.label().unwrap_or_default().to_owned();
    Some((node.role(), name, b.y0, b.y1, view.y0, view.y1))
}

/// Tab and Shift-Tab scroll the page to the control that takes the focus
/// (`vendor/gpui/READWYN.md`, "Tab reaches every control").
#[test]
fn tab_scrolls_the_focused_control_into_view() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_at_200(&mut cx);
    let mut hidden = Vec::new();
    for key in ["tab"; 30].into_iter().chain(["shift-tab"; 30]) {
        vcx.simulate_keystrokes(key);
        settle(vcx);
        if let Some((role, name, top, bottom, view_top, view_bottom)) = focused_edges(vcx)
            && (top < view_top - 0.5 || bottom > view_bottom + 0.5)
        {
            hidden.push(format!("{key}: {role:?} {name} at {top:.0} to {bottom:.0}"));
        }
    }
    assert!(hidden.is_empty(), "controls outside the window: {hidden:?}");
}

/// Page Down and Page Up scroll the page while the focus is on a control of the form that
/// does not take these keys.
#[test]
fn page_down_and_page_up_scroll_the_page() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_at_200(&mut cx);
    // The height of a Settings window on a small display: the page at 200 % is taller.
    vcx.simulate_resize(gpui::size(gpui::px(760.), gpui::px(560.)));
    settle(vcx);
    for _ in 0..30 {
        let on_size = focused_edges(vcx).is_some_and(|(role, ..)| role == Role::RadioButton);
        if on_size {
            break;
        }
        vcx.simulate_keystrokes("tab");
        settle(vcx);
    }
    // The focus is on the chosen size of Larger text (only the chosen size is a tab stop),
    // at the top of the page: Page Down goes down a page, and Page Up comes back.
    let top = bounds(vcx, "larger-text-sizes").top();
    vcx.simulate_keystrokes("pagedown");
    settle(vcx);
    let down = bounds(vcx, "larger-text-sizes").top();
    assert!(down < top, "Page Down scrolls: {top:?} to {down:?}");
    vcx.simulate_keystrokes("pageup");
    settle(vcx);
    assert_eq!(
        bounds(vcx, "larger-text-sizes").top(),
        top,
        "Page Up scrolls back"
    );
}

/// Orca says the place of a radio button only for Where Am I, so "Dark" would say no "2 of
/// 3". Each radio button of a choice of Settings (Theme, Accent colour, Pages, When an
/// e-reader connects, Show libraries from) says its place first in its description, as
/// Larger text does. Theme says what it colours after the place.
#[test]
fn each_radio_button_of_settings_says_its_place_first() {
    for tab in [Tab::Appearance, Tab::Reading, Tab::Ereaders, Tab::Devices] {
        let mut cx = TestAppContext::single();
        let (_view, vcx) = open_settings(&mut cx, middlemarch(), tab);
        let nodes = tree(vcx);
        let radios: Vec<&Node> = nodes
            .values()
            .filter(|n| n.role() == Role::RadioButton)
            .collect();
        assert!(!radios.is_empty(), "{tab:?}: no radio button");
        for radio in radios {
            let label = radio.label().unwrap_or_default();
            let index = radio.position_in_set().expect("a place");
            let count = radio.size_of_set().expect("a count");
            let place = format!("{} of {count}", index + 1);
            let description = radio.description().unwrap_or_default();
            assert!(
                description == place || description.starts_with(&format!("{place}. ")),
                "{tab:?}, {label}: {description:?}"
            );
        }
    }

    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Appearance);
    let nodes = tree(vcx);
    let light = nodes
        .values()
        .find(|n| n.role() == Role::RadioButton && n.label() == Some("Light"))
        .expect("the theme Light");
    let description = light.description().unwrap_or_default();
    assert!(
        description.starts_with("1 of 3. The colours of the windows."),
        "{description:?}"
    );
}

/// The tabs of Settings say what they hold, so that a reader finds Larger text, "Show
/// progress under covers", and the sound cues of the 3D library without a guess.
#[test]
fn the_tabs_say_what_they_hold() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Appearance);
    let nodes = tree(vcx);
    let appearance = description_of(&nodes, Role::Tab, "Appearance");
    assert!(appearance.contains("progress"), "{appearance:?}");
    let accessibility = description_of(&nodes, Role::Tab, "Accessibility");
    assert!(accessibility.contains("Larger text"), "{accessibility:?}");
    let library3d = Tab::Library3d.spoken().unwrap_or_default();
    assert!(library3d.contains("Sound cues"), "{library3d:?}");
    if let Some(tab) = labeled(&nodes, Role::Tab, Tab::Library3d.label()) {
        assert_eq!(tab.description(), Some(library3d));
    }
}

/// The theme that the focus leaves keeps its description; only the theme that the arrow key
/// chooses says no hint. If the arrow key took the hint from every theme in one frame, Orca
/// would say the changed description of the theme that the focus left before the new one.
#[test]
fn the_item_that_the_focus_leaves_keeps_its_description() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Appearance);
    press(vcx, "tab");
    let (role, first) = focused(vcx).expect("a theme");
    assert_eq!(role, Role::RadioButton);
    let first_description = focused_description_or_empty(vcx);
    assert!(
        first_description.contains("page colour"),
        "{first_description:?}"
    );
    press(vcx, "right");
    let (_, second) = focused(vcx).expect("the next theme");
    assert_ne!(first, second);
    let second_description = focused_description_or_empty(vcx);
    assert!(
        !second_description.contains("page colour"),
        "{second_description:?}"
    );
    let nodes = tree(vcx);
    assert_eq!(
        description_of(&nodes, Role::RadioButton, &first),
        first_description,
        "the theme that the focus left keeps its description"
    );
    press(vcx, "right");
    let nodes = tree(vcx);
    assert_eq!(
        description_of(&nodes, Role::RadioButton, &second),
        second_description,
        "the theme that the focus left keeps its description"
    );
}

/// Every tab says what it holds as its description, so that the reader need not walk every
/// tab. Language, Libraries, E-readers, Reading services, and Other devices say more than
/// their names.
#[test]
fn every_tab_of_settings_says_what_it_holds() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Appearance);
    let nodes = tree(vcx);
    for (tab, words) in [
        (Tab::Language, "fonts"),
        (Tab::Libraries, "Rename"),
        (Tab::Ereaders, "e-reader"),
        (Tab::Services, "Goodreads"),
        (Tab::Devices, "another computer"),
    ] {
        let holds = description_of(&nodes, Role::Tab, tab.label());
        assert!(holds.contains(words), "{tab:?}: {holds:?}");
    }
}

/// The name of the window, as a screen reader says it when the window opens.
fn window_name(vcx: &mut VisualTestContext) -> String {
    tree(vcx)
        .values()
        .find(|n| n.role() == Role::Window)
        .and_then(|n| n.label())
        .unwrap_or_default()
        .to_owned()
}

/// Presses Tab until the focus is on a control of `role`, at most 40 times.
fn tab_to_role(vcx: &mut VisualTestContext, role: Role) -> Option<String> {
    for _ in 0..40 {
        press(vcx, "tab");
        if let Some((r, name)) = focused(vcx)
            && r == role
        {
            return Some(name);
        }
    }
    None
}

/// The window says "Settings", not only the name of its tab ("Appearance frame"). Its title
/// stays when the tab changes: a title with the tab ("Settings – Language") would change at
/// each arrow key in the tabs, and Orca would say the name of the tab twice, the new title
/// and then the tab.
#[test]
fn the_window_says_settings_and_its_title_stays_when_the_tab_changes() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Appearance);
    assert_eq!(window_name(vcx), "Settings");
    view.update_in(vcx, |v, window, cx| v.show_tab(Tab::Reading, window, cx));
    settle(vcx);
    assert_eq!(window_name(vcx), "Settings");
}

/// Each tab keeps its node while the tabs change. At the end of a pairing the tab Libraries
/// goes away, and the tab Other devices takes another place in the row: with another node,
/// Orca would move from "Disconnect…" to the tab.
#[test]
fn the_tab_of_other_devices_keeps_its_node_when_the_tabs_change() {
    let tab_of = |vcx: &mut VisualTestContext| {
        tree(vcx)
            .into_iter()
            .find(|(_, n)| n.role() == Role::Tab && n.label() == Some("Other devices"))
            .map(|(id, _)| id)
    };
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.connection = waiting_for_code(LinkState::NeedsPairing);
    let next = backend.next_connection.clone();
    let (view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    let before = tab_of(vcx).expect("the tab Other devices");
    let tabs_before = names_of(&tree(vcx), Role::Tab).len();
    *next.lock().unwrap() = Some(waiting_for_code(LinkState::Connected));
    view.update_in(vcx, |v, _, cx| v.reload(cx));
    settle(vcx);
    assert!(
        names_of(&tree(vcx), Role::Tab).len() < tabs_before,
        "the tab Libraries goes away at the level Read"
    );
    assert_eq!(tab_of(vcx), Some(before));
}

/// Escape on a check box or a slider of a page closes Settings.
#[test]
fn escape_closes_settings_from_a_control_of_a_page() {
    for (tab, role) in [
        (Tab::Ereaders, Role::CheckBox),
        (Tab::Reading, Role::Slider),
    ] {
        let mut cx = TestAppContext::single();
        let (_view, vcx) = open_settings(&mut cx, middlemarch(), tab);
        tab_to_role(vcx, role).unwrap_or_else(|| panic!("Tab reaches a {role:?} on {tab:?}"));
        let before = vcx.update(|_, cx| cx.windows().len());
        vcx.simulate_keystrokes("escape");
        vcx.run_until_parked();
        assert_eq!(
            cx.update(|cx| cx.windows().len()),
            before - 1,
            "Escape on a {role:?} of {tab:?}"
        );
    }
}

/// The hint of a choice of one is said when the focus comes into the choice, and again when
/// the focus comes back, but not on each arrow key.
#[test]
fn an_arrow_key_in_a_choice_says_no_hint_of_the_group() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    assert!(tab_to_role_named(
        vcx,
        Role::RadioButton,
        "Two pages when the window is wide"
    ));
    let first = focused_description_or_empty(vcx);
    assert!(first.contains("Scroll"), "{first:?}");
    press(vcx, "down");
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "Always one page".to_owned()))
    );
    let next = focused_description_or_empty(vcx);
    assert!(!next.contains("Scroll"), "{next:?}");
    press(vcx, "tab");
    press(vcx, "shift-tab");
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "Always one page".to_owned()))
    );
    let back = focused_description_or_empty(vcx);
    assert!(back.contains("Scroll"), "{back:?}");

    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Appearance);
    press(vcx, "tab");
    let theme = focused_description_or_empty(vcx);
    assert!(theme.contains("page colour"), "{theme:?}");
    press(vcx, "right");
    let next = focused_description_or_empty(vcx);
    assert!(!next.contains("page colour"), "{next:?}");
}

/// Home and End scroll the tab while the focus is on a choice of one of Settings, and the
/// choice stays: the choice takes only the arrow keys (`ui::choice_arrow_move`), as the
/// manual says (`site/content/help/use-readwyn-with-the-keyboard-alone.md`).
#[test]
fn home_and_end_scroll_the_tab_and_keep_the_choice() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_tab_at_200(&mut cx, Tab::Reading);
    // The height of a Settings window on a small display: the page at 200 % is taller.
    vcx.simulate_resize(gpui::size(gpui::px(760.), gpui::px(560.)));
    settle(vcx);
    let two_pages = "Two pages when the window is wide";
    assert!(tab_to_role_named(vcx, Role::RadioButton, two_pages));
    let top = |vcx: &mut VisualTestContext| focused_edges(vcx).map(|(_, _, top, ..)| top);
    let mut tops = Vec::new();
    for key in ["home", "end", "home"] {
        press(vcx, key);
        assert_eq!(
            focused(vcx),
            Some((Role::RadioButton, two_pages.to_owned())),
            "{key} keeps the choice"
        );
        tops.push(top(vcx).expect("the focused choice"));
    }
    assert!(tops[1] < tops[0], "End scrolls the tab down: {tops:?}");
    assert_eq!(
        tops[2], tops[0],
        "Home scrolls the tab back to its top: {tops:?}"
    );
}

/// The tab Reading says that it holds the voices of read-aloud.
#[test]
fn the_tab_reading_says_the_voices() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Appearance);
    let nodes = tree(vcx);
    let reading = description_of(&nodes, Role::Tab, "Reading");
    assert!(reading.contains("voices"), "{reading:?}");
}

/// Each tab of Settings says its place in the row of tabs, from 0 in AccessKit.
#[test]
fn each_tab_of_settings_says_its_place() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Appearance);
    let nodes = tree(vcx);
    let count = nodes.values().filter(|n| n.role() == Role::Tab).count();
    assert!(count > 1, "{count} tabs");
    let appearance = labeled(&nodes, Role::Tab, "Appearance").expect("the tab Appearance");
    assert_eq!(appearance.position_in_set(), Some(0));
    assert_eq!(appearance.size_of_set(), Some(count));
}

#[test]
fn home_and_end_show_the_first_and_the_last_tab_of_settings() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, tagged_library(), Tab::Reading);
    assert_eq!(
        focused(vcx),
        Some((Role::Tab, Tab::Reading.label().to_owned())),
        "the window opens on its tab"
    );
    press(vcx, "end");
    assert_eq!(view.read_with(vcx, |v, _| v.tab), Tab::Devices);
    assert_eq!(
        focused(vcx),
        Some((Role::Tab, Tab::Devices.label().to_owned())),
        "End shows the last tab and keeps the focus on the tab row"
    );
    press(vcx, "home");
    assert_eq!(view.read_with(vcx, |v, _| v.tab), Tab::Appearance);
    assert_eq!(
        focused(vcx),
        Some((Role::Tab, Tab::Appearance.label().to_owned())),
        "Home shows the first tab and keeps the focus on the tab row"
    );
}

/// Each row of "Fonts for languages" is 58 px high (`SettingsLanguage.dc.html`, `.row.fo`).
#[test]
fn a_row_of_the_fonts_for_languages_is_58_px_high() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![]);
    fake.script_fonts = Script::ALL
        .into_iter()
        .map(|script| ScriptFont {
            script,
            size: 800_000,
            ready: false,
            download: DictionaryState::NotDownloaded,
            used: None,
            families: vec![],
            serif_families: vec![],
        })
        .collect();
    let (_view, vcx) = open_settings(&mut cx, fake, Tab::Language);
    let row = bounds(vcx, "font-row tamil");
    assert_eq!(f(row.size.height), 58., "{row:?}");
}
