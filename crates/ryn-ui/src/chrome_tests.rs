use super::*;

fn tiled(top: bool, left: bool, right: bool, bottom: bool) -> Tiling {
    Tiling {
        top,
        left,
        right,
        bottom,
    }
}

#[test]
fn linux_asks_for_client_decorations_and_macos_keeps_the_default() {
    if cfg!(target_os = "linux") {
        assert_eq!(decorations(), Some(WindowDecorations::Client));
    } else {
        assert_eq!(decorations(), None);
    }
}

#[test]
fn the_windows_of_linux_carry_the_id_of_the_menu_entry() {
    if cfg!(target_os = "linux") {
        assert_eq!(app_id().as_deref(), Some("com.readwyn.Readwyn"));
    } else {
        assert_eq!(app_id(), None);
    }
}

#[test]
fn with_server_decorations_no_control_shows() {
    let server = Chrome::default();
    assert!(server.shown(Set::All).is_empty());
    assert!(server.shown(Set::CloseOnly).is_empty());
}

#[test]
fn with_client_decorations_minimize_maximize_and_close_show_in_order() {
    let chrome = Chrome::client(Tiling::default());
    assert_eq!(
        chrome.shown(Set::All),
        [Control::Minimize, Control::Maximize, Control::Close]
    );
    assert_eq!(chrome.shown(Set::CloseOnly), [Control::Close]);
}

#[test]
fn a_control_that_the_system_cannot_do_does_not_show() {
    let chrome = Chrome {
        maximize: false,
        ..Chrome::client(Tiling::default())
    };
    assert_eq!(chrome.shown(Set::All), [Control::Minimize, Control::Close]);
}

#[test]
fn a_press_on_an_empty_part_of_a_top_bar_moves_and_a_double_click_maximizes() {
    let chrome = Chrome::client(Tiling::default());
    assert_eq!(press(chrome, MouseButton::Left, 1, false), Press::Arm);
    assert_eq!(press(chrome, MouseButton::Left, 2, false), Press::Zoom);
    assert_eq!(press(chrome, MouseButton::Right, 1, false), Press::Menu);
    assert_eq!(press(chrome, MouseButton::Middle, 1, false), Press::Nothing);
    let no_menu = Chrome {
        window_menu: false,
        ..chrome
    };
    assert_eq!(press(no_menu, MouseButton::Right, 1, false), Press::Nothing);
}

#[test]
fn the_window_moves_only_after_the_pointer_moves_4_px() {
    let start = point(px(100.), px(20.));
    assert!(!moved_enough(start, point(px(101.), px(21.))));
    assert!(!moved_enough(start, point(px(103.), px(20.))));
    assert!(moved_enough(start, point(px(104.), px(20.))));
    assert!(moved_enough(start, point(px(97.), px(17.))));
}

#[test]
fn a_press_on_an_item_of_a_top_bar_stays_with_the_item() {
    let chrome = Chrome::client(Tiling::default());
    assert_eq!(press(chrome, MouseButton::Left, 1, true), Press::Nothing);
    assert_eq!(press(chrome, MouseButton::Left, 2, true), Press::Nothing);
    assert_eq!(press(chrome, MouseButton::Right, 1, true), Press::Nothing);
}

#[test]
fn with_server_decorations_a_press_in_a_top_bar_does_nothing() {
    let server = Chrome::default();
    assert_eq!(press(server, MouseButton::Left, 1, false), Press::Nothing);
    assert_eq!(press(server, MouseButton::Left, 2, false), Press::Nothing);
}

#[test]
fn the_edges_and_the_corners_resize_and_the_inside_does_not() {
    let size = gpui::size(px(1000.), px(700.));
    let at = |x: f32, y: f32| resize_edge_at(point(px(x), px(y)), size, Tiling::default());
    assert_eq!(at(500., 350.), None);
    assert_eq!(at(500., 1.), Some(ResizeEdge::Top));
    assert_eq!(at(500., 698.), Some(ResizeEdge::Bottom));
    assert_eq!(at(1., 350.), Some(ResizeEdge::Left));
    assert_eq!(at(998., 350.), Some(ResizeEdge::Right));
    assert_eq!(at(1., 1.), Some(ResizeEdge::TopLeft));
    assert_eq!(at(12., 2.), Some(ResizeEdge::TopLeft));
    assert_eq!(at(2., 12.), Some(ResizeEdge::TopLeft));
    assert_eq!(at(990., 3.), Some(ResizeEdge::TopRight));
    assert_eq!(at(3., 690.), Some(ResizeEdge::BottomLeft));
    assert_eq!(at(998., 698.), Some(ResizeEdge::BottomRight));
    assert_eq!(at(500., EDGE + 0.5), None);
    assert_eq!(at(20., 2.), Some(ResizeEdge::Top));
}

#[test]
fn a_tiled_edge_does_not_resize() {
    let size = gpui::size(px(1000.), px(700.));
    assert!(resize_regions(size, Tiling::tiled()).is_empty());
    let top = tiled(true, false, false, false);
    let at = |x: f32, y: f32| resize_edge_at(point(px(x), px(y)), size, top);
    assert_eq!(at(500., 1.), None);
    assert_eq!(at(1., 1.), Some(ResizeEdge::Left));
    assert_eq!(at(998., 698.), Some(ResizeEdge::BottomRight));
}

/// The window controls take their width at the end of a top bar: the caption buttons of
/// Windows, the round controls of Linux, nothing without client decorations.
#[test]
fn the_window_controls_take_their_width_at_the_end_of_a_bar() {
    assert_eq!(Chrome::windows(false).end_width(), 3.0 * CAPTION_WIDTH);
    assert_eq!(Chrome::client(Tiling::default()).end_width(), 96.0);
    assert_eq!(Chrome::default().end_width(), 0.0);
}

/// With the window controls at the end of the bar, the back button starts 20 px in; without
/// them, the start of the bar keeps the room of the system (macOS: its controls).
#[test]
fn the_start_of_a_bar_leaves_room_only_for_controls_of_the_system() {
    assert_eq!(Chrome::windows(false).bar_lead(1.0), 4.0);
    assert_eq!(Chrome::client(Tiling::default()).bar_lead(2.0), 4.0);
    assert_eq!(
        Chrome::default().bar_lead(1.25),
        crate::window::bar_lead(1.25)
    );
}

/// Windows draws its caption buttons at their size whatever the text size of an app:
/// under the zoom of Larger text they keep 46 × 32 px on the screen, and take less room
/// in the units of the layout, as the controls of macOS do (`window::bar_lead`).
#[test]
fn the_caption_buttons_keep_their_size_under_larger_text() {
    let normal = Chrome::windows(false);
    assert_eq!(normal.caption_size(), (CAPTION_WIDTH, CAPTION_HEIGHT));
    let larger = Chrome {
        zoom: 2.0,
        ..Chrome::windows(false)
    };
    assert_eq!(
        larger.caption_size(),
        (CAPTION_WIDTH / 2.0, CAPTION_HEIGHT / 2.0)
    );
    assert_eq!(larger.end_width(), 3.0 * CAPTION_WIDTH / 2.0);
    // A zoom below 1 does not make the buttons larger than their size.
    let smaller = Chrome {
        zoom: 0.5,
        ..Chrome::windows(false)
    };
    assert_eq!(smaller.caption_size(), (CAPTION_WIDTH, CAPTION_HEIGHT));
}
