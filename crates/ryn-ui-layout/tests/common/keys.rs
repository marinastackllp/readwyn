use super::*;
use gpui::Keystroke;
use gpui::accesskit::{NodeId, Role};
use ryn_view::state::Screen;

pub fn click_on(vcx: &mut VisualTestContext, name: &'static str) {
    let at = bounds(vcx, name).center();
    vcx.simulate_click(at, gpui::Modifiers::none());
    settle(vcx);
}

/// The pointer moves by one pixel between the clicks: only a move puts it over a row that comes
/// under it.
pub fn double_click_at(vcx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    let (button, modifiers) = (gpui::MouseButton::Left, gpui::Modifiers::none());
    vcx.simulate_mouse_move(at, None, modifiers);
    settle(vcx);
    for click_count in 1..=2 {
        let position = at + point(px((click_count - 1) as f32), px(0.));
        vcx.simulate_mouse_move(position, None, modifiers);
        settle(vcx);
        vcx.simulate_event(gpui::MouseDownEvent {
            button,
            position,
            modifiers,
            click_count,
            first_mouse: false,
        });
        vcx.simulate_event(gpui::MouseUpEvent {
            button,
            position,
            modifiers,
            click_count,
        });
        settle(vcx);
    }
}

pub fn key_in_one_frame(vcx: &mut VisualTestContext, key: &str) {
    vcx.update(|window, cx| {
        window.dispatch_keystroke(Keystroke::parse(key).expect("a key"), cx);
    });
}

pub fn key_to(vcx: &mut VisualTestContext, key: &str, start: &str, most: usize) -> bool {
    for _ in 0..most {
        if focused(vcx).is_some_and(|(_, n)| n.starts_with(start)) {
            return true;
        }
        press(vcx, key);
    }
    focused(vcx).is_some_and(|(_, n)| n.starts_with(start))
}

pub fn move_to(
    vcx: &mut VisualTestContext,
    key: &str,
    most: usize,
    want: impl Fn(Role, &str) -> bool,
) -> bool {
    for _ in 0..most {
        if focused(vcx).is_some_and(|(role, name)| want(role, &name)) {
            return true;
        }
        press(vcx, key);
    }
    focused(vcx).is_some_and(|(role, name)| want(role, &name))
}

pub fn press(vcx: &mut VisualTestContext, key: &str) {
    vcx.simulate_keystrokes(key);
    settle(vcx);
}

pub fn press_place(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, place: &str) {
    assert!(
        move_to(vcx, "shift-tab", 80, |role, n| role == Role::Button
            && n.starts_with(place)),
        "Shift-Tab reaches {place}: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    settle(vcx);
    settle(vcx);
    let screen = view.read_with(vcx, |v, _| v.state.screen);
    assert_ne!(screen, Screen::Library, "{place} shows its screen");
}

pub fn press_to(
    vcx: &mut VisualTestContext,
    key: &str,
    times: usize,
    role: Role,
    start: &str,
) -> bool {
    for _ in 0..=times {
        if focused(vcx).is_some_and(|(r, said)| r == role && said.starts_with(start)) {
            return true;
        }
        press(vcx, key);
    }
    false
}

pub fn press_to_node(
    vcx: &mut VisualTestContext,
    key: &str,
    role: Role,
    start: &str,
    most: usize,
) -> bool {
    for _ in 0..most {
        press(vcx, key);
        if focused_label_described(vcx)
            .is_some_and(|(r, name, _)| r == role && name.starts_with(start))
        {
            return true;
        }
    }
    false
}

pub fn press_until(
    vcx: &mut VisualTestContext,
    key: &str,
    most: usize,
    want: impl Fn(Role, &str) -> bool,
) -> bool {
    for _ in 0..most {
        press(vcx, key);
        if focused(vcx).is_some_and(|(role, name)| want(role, &name)) {
            return true;
        }
    }
    false
}

/// The walk ends on the node of the first stop, not on its name: on Windows, Close of the panel
/// Contents and Close of the caption buttons have one name.
pub fn tab_stops(vcx: &mut VisualTestContext, most: usize) -> Vec<(Role, String)> {
    let mut first: Option<NodeId> = None;
    let mut stops: Vec<(Role, String)> = Vec::new();
    for _ in 0..most {
        press(vcx, "tab");
        let Some(node) = vcx.update(|window, _| window.a11y_focus()) else {
            continue;
        };
        let Some(stop) = focused(vcx) else {
            continue;
        };
        if first == Some(node) {
            break;
        }
        first.get_or_insert(node);
        stops.push(stop);
    }
    stops
}

pub fn tab_to(vcx: &mut VisualTestContext, start: &str, most: usize) -> bool {
    for _ in 0..most {
        if focused(vcx).is_some_and(|(_, n)| n.starts_with(start)) {
            return true;
        }
        press(vcx, "tab");
    }
    focused(vcx).is_some_and(|(_, n)| n.starts_with(start))
}

pub fn tab_to_highlight(vcx: &mut VisualTestContext, start: &str) {
    assert!(
        press_until(vcx, "tab", 80, |r, n| r == Role::ListItem
            && n.starts_with(start)),
        "Tab reaches the highlight {start:?}"
    );
}

pub fn tab_to_named(vcx: &mut VisualTestContext, name: &str, most: usize) -> bool {
    for _ in 0..most {
        if focused(vcx).is_some_and(|(_, n)| n == name) {
            return true;
        }
        press(vcx, "tab");
    }
    false
}

pub fn tab_to_node(vcx: &mut VisualTestContext, wanted: (Role, &str), most: usize) -> bool {
    for _ in 0..most {
        press(vcx, "tab");
        if focused(vcx).is_some_and(|(role, name)| role == wanted.0 && name == wanted.1) {
            return true;
        }
    }
    false
}

pub fn tab_to_one_of(vcx: &mut VisualTestContext, role: Role, wanted: &[&str]) -> Option<String> {
    for _ in 0..40 {
        press(vcx, "tab");
        if let Some((r, name)) = focused(vcx)
            && r == role
            && wanted.contains(&name.as_str())
        {
            return Some(name);
        }
    }
    None
}

pub fn tab_to_role_named(vcx: &mut VisualTestContext, role: Role, wanted: &str) -> bool {
    for _ in 0..40 {
        press(vcx, "tab");
        if focused(vcx).is_some_and(|(r, n)| r == role && n == wanted) {
            return true;
        }
    }
    false
}

pub fn tab_until(
    vcx: &mut VisualTestContext,
    most: usize,
    want: impl Fn(Role, &str) -> bool,
) -> bool {
    for _ in 0..most {
        press(vcx, "tab");
        if focused(vcx).is_some_and(|(role, name)| want(role, &name)) {
            return true;
        }
    }
    false
}
