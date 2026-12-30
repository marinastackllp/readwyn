use std::collections::VecDeque;

use x11rb::protocol::{
    xinput,
    xproto::{self, ModMask},
};

use xkbcommon::xkb::{self as xkbc, Keysym};

use crate::{Keystroke, Modifiers, MouseButton, NavigationDirection};

pub(crate) enum ButtonOrScroll {
    Button(MouseButton),
    Scroll(ScrollDirection),
}

pub(crate) enum ScrollDirection {
    Up,
    Down,
    Left,
    Right,
}

pub(crate) fn button_or_scroll_from_event_detail(detail: u32) -> Option<ButtonOrScroll> {
    Some(match detail {
        1 => ButtonOrScroll::Button(MouseButton::Left),
        2 => ButtonOrScroll::Button(MouseButton::Middle),
        3 => ButtonOrScroll::Button(MouseButton::Right),
        4 => ButtonOrScroll::Scroll(ScrollDirection::Up),
        5 => ButtonOrScroll::Scroll(ScrollDirection::Down),
        6 => ButtonOrScroll::Scroll(ScrollDirection::Left),
        7 => ButtonOrScroll::Scroll(ScrollDirection::Right),
        8 => ButtonOrScroll::Button(MouseButton::Navigate(NavigationDirection::Back)),
        9 => ButtonOrScroll::Button(MouseButton::Navigate(NavigationDirection::Forward)),
        _ => return None,
    })
}

pub(crate) fn modifiers_from_state(state: xproto::KeyButMask) -> Modifiers {
    Modifiers {
        control: state.contains(xproto::KeyButMask::CONTROL),
        alt: state.contains(xproto::KeyButMask::MOD1),
        shift: state.contains(xproto::KeyButMask::SHIFT),
        platform: state.contains(xproto::KeyButMask::MOD4),
        function: false,
    }
}

/// Readwyn: the keystroke and the symbol of a key event, with the modifiers, the locks, and
/// the layout that the event itself carries. A key goes through the input method and comes back
/// late, and the state of the client (`XkbStateNotify`) is by then the state of a later moment.
/// Of `xkb`, only the keymap counts.
pub(crate) fn keystroke_of_event(
    xkb: &xkbc::State,
    event: &xproto::KeyPressEvent,
) -> (Keystroke, Keysym) {
    let code = event.detail.into();
    let state = u32::from(u16::from(event.state));
    // The low byte holds the effective modifiers, and bits 13 and 14 the effective layout.
    let mut at_key = xkbc::State::new(&xkb.get_keymap());
    at_key.update_mask(state & 0xff, 0, 0, 0, 0, (state >> 13) & 0b11);
    let keystroke = Keystroke::from_xkb(&at_key, modifiers_from_state(event.state), code);
    (keystroke, at_key.key_get_one_sym(code))
}

pub(crate) fn modifiers_from_xinput_info(modifier_info: xinput::ModifierInfo) -> Modifiers {
    Modifiers {
        control: modifier_info.effective as u16 & ModMask::CONTROL.bits()
            == ModMask::CONTROL.bits(),
        alt: modifier_info.effective as u16 & ModMask::M1.bits() == ModMask::M1.bits(),
        shift: modifier_info.effective as u16 & ModMask::SHIFT.bits() == ModMask::SHIFT.bits(),
        platform: modifier_info.effective as u16 & ModMask::M4.bits() == ModMask::M4.bits(),
        function: false,
    }
}

pub(crate) fn pressed_button_from_mask(button_mask: u32) -> Option<MouseButton> {
    Some(if button_mask & 2 == 2 {
        MouseButton::Left
    } else if button_mask & 4 == 4 {
        MouseButton::Middle
    } else if button_mask & 8 == 8 {
        MouseButton::Right
    } else {
        return None;
    })
}

pub(crate) fn get_valuator_axis_index(
    valuator_mask: &Vec<u32>,
    valuator_number: u16,
) -> Option<usize> {
    // XInput valuator masks have a 1 at the bit indexes corresponding to each
    // valuator present in this event's axisvalues. Axisvalues is ordered from
    // lowest valuator number to highest, so counting bits before the 1 bit for
    // this valuator yields the index in axisvalues.
    if bit_is_set_in_vec(valuator_mask, valuator_number) {
        Some(popcount_upto_bit_index(valuator_mask, valuator_number) as usize)
    } else {
        None
    }
}

/// Returns the number of 1 bits in `bit_vec` for all bits where `i < bit_index`.
fn popcount_upto_bit_index(bit_vec: &Vec<u32>, bit_index: u16) -> u32 {
    let array_index = bit_index as usize / 32;
    let popcount: u32 = bit_vec
        .get(array_index)
        .map_or(0, |bits| keep_bits_upto(*bits, bit_index % 32).count_ones());
    if array_index == 0 {
        popcount
    } else {
        // Valuator numbers over 32 probably never occur for scroll position, but may as well
        // support it.
        let leading_popcount: u32 = bit_vec
            .iter()
            .take(array_index)
            .map(|bits| bits.count_ones())
            .sum();
        popcount + leading_popcount
    }
}

/// True if a FocusIn or FocusOut changes the keyboard focus of the window. A key grab of another
/// client (a screen reader grabs its own keys) sends FocusOut and FocusIn with the modes Grab
/// and Ungrab around each grabbed key, and the pointer detail is not about the keyboard: the
/// window stays active for both, as GTK keeps it.
pub(crate) fn focus_changes_window(mode: xproto::NotifyMode, detail: xproto::NotifyDetail) -> bool {
    !matches!(mode, xproto::NotifyMode::GRAB | xproto::NotifyMode::UNGRAB)
        && detail != xproto::NotifyDetail::POINTER
}

/// Readwyn: the key that is down, and its repeats, in the order of the events of the server. An
/// input method gives a press back later: its key can be up by then, or down for another press.
#[derive(Default)]
pub(crate) struct HeldKey {
    down: Option<xproto::Keycode>,
    repeats: VecDeque<(xproto::Keycode, xproto::Timestamp)>,
}

impl HeldKey {
    pub(crate) fn press(&mut self, event: &xproto::KeyPressEvent) {
        if self.down.replace(event.detail) == Some(event.detail) {
            self.repeats.push_back((event.detail, event.time));
        }
    }

    pub(crate) fn release(&mut self, key: xproto::Keycode) {
        self.down.take_if(|down| *down == key);
    }

    /// Another app can have the release of a key that is not down any more.
    pub(crate) fn keys_down(&mut self, keys: &[u8; 31]) {
        self.down.take_if(|down| !key_is_down(keys, *down));
    }

    /// True if this press is a repeat, one time for each repeat.
    pub(crate) fn take_repeat(&mut self, event: &xproto::KeyPressEvent) -> bool {
        let press = (event.detail, event.time);
        let Some(at) = self.repeats.iter().position(|repeat| *repeat == press) else {
            return false;
        };
        // The presses come back in their order: an earlier one became a text of the input method.
        self.repeats.drain(..=at);
        true
    }
}

/// Readwyn: true if `key` is down in the keys of a KeymapNotify, which begin at the key code 8.
fn key_is_down(keys: &[u8; 31], key: xproto::Keycode) -> bool {
    let byte = usize::from(key / 8).checked_sub(1);
    byte.is_some_and(|byte| keys[byte] & (1 << (key % 8)) != 0)
}

fn bit_is_set_in_vec(bit_vec: &Vec<u32>, bit_index: u16) -> bool {
    let array_index = bit_index as usize / 32;
    bit_vec
        .get(array_index)
        .is_some_and(|bits| bit_is_set(*bits, bit_index % 32))
}

fn bit_is_set(bits: u32, bit_index: u16) -> bool {
    bits & (1 << bit_index) != 0
}

/// Sets every bit with `i >= bit_index` to 0.
fn keep_bits_upto(bits: u32, bit_index: u16) -> u32 {
    if bit_index == 0 {
        0
    } else if bit_index >= 32 {
        u32::MAX
    } else {
        bits & ((1 << bit_index) - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A key grab of another client (Orca grabs its own keys) sends the focused window
    /// FocusOut and FocusIn with the modes Grab and Ungrab: the window stays active.
    #[test]
    fn a_focus_event_of_a_key_grab_does_not_change_the_active_window() {
        use xproto::{NotifyDetail, NotifyMode};
        assert!(focus_changes_window(NotifyMode::NORMAL, NotifyDetail::NONLINEAR));
        assert!(focus_changes_window(NotifyMode::WHILE_GRABBED, NotifyDetail::NONLINEAR));
        assert!(!focus_changes_window(NotifyMode::GRAB, NotifyDetail::NONLINEAR));
        assert!(!focus_changes_window(NotifyMode::UNGRAB, NotifyDetail::NONLINEAR));
        // A FocusIn or FocusOut for the pointer is not about the keyboard focus.
        assert!(!focus_changes_window(NotifyMode::NORMAL, NotifyDetail::POINTER));
    }

    const RETURN: xproto::Keycode = 36;

    fn press(time: xproto::Timestamp) -> xproto::KeyPressEvent {
        xproto::KeyPressEvent {
            response_type: xproto::KEY_PRESS_EVENT,
            detail: RETURN,
            sequence: 0,
            time,
            root: 0,
            event: 0,
            child: 0,
            root_x: 0,
            root_y: 0,
            event_x: 0,
            event_y: 0,
            state: Default::default(),
            same_screen: true,
        }
    }

    #[test]
    fn a_press_that_the_input_method_gives_back_after_a_key_grab_does_not_make_the_next_a_repeat() {
        let mut held = HeldKey::default();
        held.press(&press(1));
        held.keys_down(&[0; 31]);
        assert!(!held.take_repeat(&press(1)));
        held.press(&press(2));
        assert!(!held.take_repeat(&press(2)));
    }

    #[test]
    fn a_repeat_that_the_input_method_gives_back_after_the_release_stays_a_repeat() {
        let mut held = HeldKey::default();
        for time in 1..=3 {
            held.press(&press(time));
        }
        held.release(RETURN);
        held.press(&press(4));
        let repeats = [1, 3, 4].map(|time| held.take_repeat(&press(time)));
        assert_eq!(repeats, [false, true, false]);
        assert!(held.repeats.is_empty());
    }

    #[test]
    fn a_keymap_notify_gives_the_keys_that_are_down() {
        let mut keys = [0; 31];
        assert!(!key_is_down(&keys, RETURN));
        keys[3] = 1 << 4;
        assert!(key_is_down(&keys, RETURN));
        assert!(!key_is_down(&keys, RETURN + 8) && !key_is_down(&keys, RETURN + 1));
    }

    #[test]
    fn test_get_valuator_axis_index() {
        assert!(get_valuator_axis_index(&vec![0b11], 0) == Some(0));
        assert!(get_valuator_axis_index(&vec![0b11], 1) == Some(1));
        assert!(get_valuator_axis_index(&vec![0b11], 2) == None);

        assert!(get_valuator_axis_index(&vec![0b100], 0) == None);
        assert!(get_valuator_axis_index(&vec![0b100], 1) == None);
        assert!(get_valuator_axis_index(&vec![0b100], 2) == Some(0));
        assert!(get_valuator_axis_index(&vec![0b100], 3) == None);

        assert!(get_valuator_axis_index(&vec![0b1010, 0], 0) == None);
        assert!(get_valuator_axis_index(&vec![0b1010, 0], 1) == Some(0));
        assert!(get_valuator_axis_index(&vec![0b1010, 0], 2) == None);
        assert!(get_valuator_axis_index(&vec![0b1010, 0], 3) == Some(1));

        assert!(get_valuator_axis_index(&vec![0b1010, 0b1], 0) == None);
        assert!(get_valuator_axis_index(&vec![0b1010, 0b1], 1) == Some(0));
        assert!(get_valuator_axis_index(&vec![0b1010, 0b1], 2) == None);
        assert!(get_valuator_axis_index(&vec![0b1010, 0b1], 3) == Some(1));
        assert!(get_valuator_axis_index(&vec![0b1010, 0b1], 32) == Some(2));
        assert!(get_valuator_axis_index(&vec![0b1010, 0b1], 33) == None);

        assert!(get_valuator_axis_index(&vec![0b1010, 0b101], 34) == Some(3));
    }
}

/// Readwyn: the text of a key is the text at the time of the key (`READWYN.md`, "The change:
/// the state of a key on X11").
#[cfg(test)]
mod readwyn_late_key_tests {
    use super::*;

    const SHIFT: u16 = 1 << 0;
    const LOCK: u16 = 1 << 1;
    const CONTROL: u16 = 1 << 2;
    const ALT: u16 = 1 << 3;
    const NUM_LOCK: u16 = 1 << 4;
    const ALT_GR: u16 = 1 << 7;
    /// The second layout, in the two bits of the group of a core event.
    const GROUP_2: u16 = 1 << 13;

    /// The codes of X11 of some keys, with their places on a US keyboard.
    const KEY_E: u8 = 26;
    const KEY_M: u8 = 58;
    const KEY_Z: u8 = 52;
    const KEY_PERIOD: u8 = 60;
    const KEY_SLASH: u8 = 61;
    const KEY_EQUAL: u8 = 21;
    const KEYPAD_7: u8 = 79;

    /// The shared state of the client, with the layouts "us" and "de".
    fn us_and_de() -> xkbc::State {
        let context = xkbc::Context::new(xkbc::CONTEXT_NO_FLAGS);
        let keymap = xkbc::Keymap::new_from_names(
            &context,
            "evdev",
            "pc105",
            "us,de",
            "",
            None,
            xkbc::KEYMAP_COMPILE_NO_FLAGS,
        )
        .expect("the keymap of us and de (xkb-data)");
        xkbc::State::new(&keymap)
    }

    /// An `XkbStateNotify`: the shared state takes the state of the keyboard of now.
    fn notify(xkb: &mut xkbc::State, held: u16, locked: u16, group: u32) {
        xkb.update_mask(held.into(), 0, locked.into(), 0, 0, group);
    }

    /// The keystroke of a key press that the input method gives back.
    fn key(xkb: &xkbc::State, code: u8, state: u16) -> Keystroke {
        let event = xproto::KeyPressEvent {
            response_type: xproto::KEY_PRESS_EVENT,
            detail: code,
            sequence: 0,
            time: 0,
            root: 0,
            event: 0,
            child: 0,
            root_x: 0,
            root_y: 0,
            event_x: 0,
            event_y: 0,
            state: state.into(),
            same_screen: true,
        };
        keystroke_of_event(xkb, &event).0
    }

    fn text(xkb: &xkbc::State, code: u8, state: u16) -> String {
        key(xkb, code, state).key_char.unwrap_or_default()
    }

    /// "m." then Shift down: the keys come back after the `XkbStateNotify` of Shift. The
    /// app wrote "M>".
    #[test]
    fn a_key_before_shift_that_comes_back_late_is_no_capital() {
        let mut xkb = us_and_de();
        notify(&mut xkb, SHIFT, 0, 0);
        assert_eq!(text(&xkb, KEY_M, 0), "m");
        assert_eq!(text(&xkb, KEY_PERIOD, 0), ".");
    }

    /// Shift, "M?", then Shift up: the keys come back after the `XkbStateNotify` of the
    /// release. The app wrote "m/".
    #[test]
    fn a_key_with_shift_that_comes_back_after_the_release_is_a_capital() {
        let mut xkb = us_and_de();
        notify(&mut xkb, 0, 0, 0);
        assert_eq!(text(&xkb, KEY_M, SHIFT), "M");
        assert_eq!(text(&xkb, KEY_SLASH, SHIFT), "?");
    }

    #[test]
    fn a_late_key_keeps_its_caps_lock_and_its_num_lock() {
        let mut xkb = us_and_de();
        notify(&mut xkb, 0, 0, 0);
        assert_eq!(text(&xkb, KEY_M, LOCK), "M");
        assert_eq!(text(&xkb, KEY_M, LOCK | SHIFT), "m");
        assert_eq!(text(&xkb, KEY_PERIOD, LOCK), ".");
        assert_eq!(text(&xkb, KEYPAD_7, NUM_LOCK), "7");
        notify(&mut xkb, 0, LOCK | NUM_LOCK, 0);
        assert_eq!(text(&xkb, KEY_M, 0), "m");
        assert_eq!(key(&xkb, KEYPAD_7, 0).key, "home");
    }

    #[test]
    fn a_late_key_keeps_its_layout_and_its_alt_gr() {
        let mut xkb = us_and_de();
        notify(&mut xkb, 0, 0, 0);
        assert_eq!(text(&xkb, KEY_Z, GROUP_2), "y");
        assert_eq!(text(&xkb, KEY_E, GROUP_2 | ALT_GR), "€");
        notify(&mut xkb, ALT_GR, 0, 1);
        assert_eq!(text(&xkb, KEY_Z, 0), "z");
        assert_eq!(text(&xkb, KEY_E, GROUP_2), "e");
    }

    /// The dead keys of the German layout: the acute accent, and the grave accent with
    /// Shift. The compose table takes the symbol.
    #[test]
    fn a_late_dead_key_keeps_its_accent() {
        let mut xkb = us_and_de();
        let symbol = |xkb: &xkbc::State, state: u16| {
            let mut event = xproto::KeyPressEvent::default();
            event.detail = KEY_EQUAL;
            event.state = state.into();
            keystroke_of_event(xkb, &event).1
        };
        notify(&mut xkb, SHIFT, 0, 1);
        assert_eq!(symbol(&xkb, GROUP_2), Keysym::dead_acute);
        notify(&mut xkb, 0, 0, 1);
        assert_eq!(symbol(&xkb, GROUP_2 | SHIFT), Keysym::dead_grave);
    }

    /// Ctrl+Shift+/ and Ctrl+Alt+M: the key and the modifiers of a shortcut.
    #[test]
    fn a_late_shortcut_keeps_its_key_and_its_modifiers() {
        let mut xkb = us_and_de();
        notify(&mut xkb, 0, 0, 0);
        let help = key(&xkb, KEY_SLASH, CONTROL | SHIFT);
        assert_eq!(help.key, "?");
        assert!(help.modifiers.control && !help.modifiers.shift);
        notify(&mut xkb, SHIFT, 0, 0);
        let plain = key(&xkb, KEY_SLASH, CONTROL);
        assert_eq!(plain.key, "/");
        let two = key(&xkb, KEY_M, CONTROL | ALT);
        assert_eq!(two.key, "m");
        assert!(two.modifiers.control && two.modifiers.alt && !two.modifiers.shift);
    }
}
