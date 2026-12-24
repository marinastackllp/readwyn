use super::*;
use serde_json::json;

#[test]
fn a_click_is_a_left_click_once_by_default() {
    let action = parse("click", &json!({"x": 10, "y": 20})).unwrap();
    assert_eq!(
        action,
        Action::Click {
            x: 10,
            y: 20,
            button: Button::Left,
            count: 1,
            modifiers: vec![],
        }
    );
    assert_eq!(
        script(&action),
        "xdotool mousemove 10 20 click --repeat 1 1"
    );
}

#[test]
fn a_right_double_click_with_ctrl_holds_the_modifier_around_the_click() {
    let action = parse(
        "click",
        &json!({"x": 5, "y": 6, "button": "right", "count": 2, "modifiers": ["ctrl"]}),
    )
    .unwrap();
    assert_eq!(
        script(&action),
        "xdotool mousemove 5 6 sleep 0.3 keydown ctrl sleep 0.1 click --repeat 2 3 sleep 0.1 keyup ctrl sleep 0.3"
    );
}

#[test]
fn a_point_outside_the_screen_is_refused() {
    assert!(parse("click", &json!({"x": WIDTH, "y": 0})).is_err());
    assert!(parse("click", &json!({"x": 0, "y": -1})).is_err());
    assert!(parse("move", &json!({"x": 3})).is_err());
}

#[test]
fn keys_map_symbols_to_their_key_names() {
    let action = parse("key", &json!({"keys": "ctrl+, Tab shift+Tab Return"})).unwrap();
    assert_eq!(
        script(&action),
        "xdotool key ctrl+comma sleep 0.08 key Tab sleep 0.08 key shift+Tab sleep 0.08 key Return sleep 0.08"
    );
}

#[test]
fn a_key_with_a_word_that_is_no_key_name_is_refused() {
    assert!(parse("key", &json!({"keys": "ctrl+f; rm"})).is_err());
    assert!(parse("key", &json!({"keys": ""})).is_err());
}

#[test]
fn a_common_name_of_a_key_presses_that_key() {
    let pressed = |keys: &str| script(&parse("key", &json!({"keys": keys})).unwrap());
    for (name, key) in [
        ("Esc", "Escape"),
        ("escape", "Escape"),
        ("Backspace", "BackSpace"),
        ("tab", "Tab"),
        ("enter", "Return"),
        ("PageUp", "Page_Up"),
        ("ctrl+PageDown", "ctrl+Page_Down"),
        ("Ctrl+Shift+down", "ctrl+shift+Down"),
        ("alt+f4", "alt+F4"),
        ("SPACE", "space"),
        ("Menu", "Menu"),
        ("ctrl+A", "ctrl+A"),
        ("ctrl++", "ctrl+plus"),
    ] {
        assert_eq!(pressed(name), format!("xdotool key {key} sleep 0.08"));
    }
}

#[test]
fn an_unknown_name_of_a_key_is_refused_also_beside_known_keys() {
    for keys in ["Foo", "ctrl+Foo", "Foo+a", "Tab Foo", "F0", "F25"] {
        let refused = parse("key", &json!({"keys": keys})).unwrap_err();
        assert!(refused.ends_with("is not a key"), "{keys}: {refused}");
    }
}

#[test]
fn typed_text_is_quoted_for_the_shell() {
    let action = parse("type", &json!({"text": "it's $home"})).unwrap();
    assert_eq!(
        script(&action),
        r"xdotool type --delay 40 -- 'it'\''s $home'"
    );
}

#[test]
fn a_scroll_down_presses_button_5_the_given_number_of_times() {
    let action = parse(
        "scroll",
        &json!({"x": 100, "y": 200, "direction": "down", "amount": 3}),
    )
    .unwrap();
    assert_eq!(
        script(&action),
        "xdotool mousemove 100 200 click --repeat 3 --delay 60 5"
    );
}

#[test]
fn a_drag_moves_in_steps_between_press_and_release() {
    let action = parse(
        "drag",
        &json!({"from_x": 0, "from_y": 0, "to_x": 100, "to_y": 50}),
    )
    .unwrap();
    let text = script(&action);
    assert!(text.starts_with("xdotool mousemove 0 0 mousedown 1"));
    assert!(text.contains("mousemove 50 25"));
    assert!(text.ends_with("mousemove 100 50 sleep 0.2 mouseup 1"));
}

#[test]
fn a_wait_is_between_1_and_30_seconds() {
    assert_eq!(
        parse("wait", &json!({"seconds": 5})).unwrap(),
        Action::Wait { seconds: 5 }
    );
    assert!(parse("wait", &json!({"seconds": 0})).is_err());
    assert!(parse("wait", &json!({"seconds": 31})).is_err());
    assert_eq!(script(&Action::Wait { seconds: 5 }), "sleep 5");
}

#[test]
fn a_look_sends_no_input() {
    assert_eq!(parse("look", &json!({})).unwrap(), Action::Look);
    assert_eq!(script(&Action::Look), "true");
}

#[test]
fn an_unknown_tool_is_no_action() {
    assert!(parse("shell", &json!({})).is_err());
}

/// A pause around Shift would hide a key that takes the Shift of a later moment
/// (`vendor/gpui/READWYN.md`, "The change: the state of a key on X11").
#[test]
fn a_typed_capital_has_no_pause_around_its_shift() {
    let action = parse("type", &json!({"text": "Hi: A"})).unwrap();
    assert_eq!(script(&action), "xdotool type --delay 40 -- 'Hi: A'");
}

#[test]
fn a_line_break_in_typed_text_is_the_return_key() {
    let action = parse("type", &json!({"text": "ab\ncd"})).unwrap();
    assert_eq!(
        script(&action),
        "xdotool type --delay 40 -- ab; xdotool key Return; xdotool type --delay 40 -- cd"
    );
}

fn win(action: &Action) -> String {
    windows_words(action).unwrap().join(" ")
}

#[test]
fn on_windows_a_click_moves_clicks_and_waits_before_the_screenshot() {
    let action = parse("click", &json!({"x": 10, "y": 20})).unwrap();
    assert_eq!(win(&action), "move 10 20 click 1 pause 1.2");
}

#[test]
fn on_windows_the_modifiers_of_a_click_are_held_around_the_clicks() {
    let action = parse(
        "click",
        &json!({"x": 5, "y": 6, "button": "right", "count": 2, "modifiers": ["ctrl", "super"]}),
    )
    .unwrap();
    assert_eq!(
        win(&action),
        "move 5 6 pause 0.3 keydown ctrl keydown win pause 0.1 doubleclick 3 pause 0.1 keyup win keyup ctrl pause 0.3 pause 1.2"
    );
    let triple = parse("click", &json!({"x": 5, "y": 6, "count": 3})).unwrap();
    assert_eq!(win(&triple), "move 5 6 doubleclick 1 click 1 pause 1.2");
}

#[test]
fn on_windows_a_move_waits_for_a_tooltip() {
    let action = parse("move", &json!({"x": 3, "y": 4})).unwrap();
    assert_eq!(win(&action), "move 3 4 pause 2");
}

#[test]
fn on_windows_a_drag_moves_in_steps_between_mousedown_and_mouseup() {
    let action = parse(
        "drag",
        &json!({"from_x": 0, "from_y": 0, "to_x": 100, "to_y": 50}),
    )
    .unwrap();
    let text = win(&action);
    assert!(
        text.starts_with("move 0 0 mousedown 1 pause 0.05 move 10 5"),
        "{text}"
    );
    assert!(text.contains("pause 0.05 move 50 25"), "{text}");
    assert!(
        text.ends_with("move 100 50 pause 0.2 mouseup 1 pause 1.2"),
        "{text}"
    );
}

#[test]
fn on_windows_a_scroll_turns_the_wheel_and_shift_turns_it_sideways() {
    let scroll = |direction: &str, amount: u64| {
        let action = parse(
            "scroll",
            &json!({"x": 100, "y": 200, "direction": direction, "amount": amount}),
        )
        .unwrap();
        win(&action)
    };
    assert_eq!(scroll("down", 3), "move 100 200 scroll -3 pause 1.2");
    assert_eq!(scroll("up", 2), "move 100 200 scroll 2 pause 1.2");
    assert_eq!(
        scroll("right", 4),
        "move 100 200 keydown shift scroll -4 keyup shift pause 1.2"
    );
    assert_eq!(
        scroll("left", 1),
        "move 100 200 keydown shift scroll 1 keyup shift pause 1.2"
    );
}

#[test]
fn on_windows_the_key_names_of_a_stranger_become_the_key_names_of_do() {
    let action = parse(
        "key",
        &json!({"keys": "ctrl+, Tab shift+Tab Return Page_Down super ctrl+minus ctrl++ A F5 alt+F4 BackSpace"}),
    )
    .unwrap();
    assert_eq!(
        win(&action),
        "key ctrl-, pause 0.08 key tab pause 0.08 key shift-tab pause 0.08 key enter pause 0.08 \
         key pagedown pause 0.08 key win pause 0.08 key ctrl-- pause 0.08 key ctrl-shift-= pause 0.08 \
         key shift-a pause 0.08 key f5 pause 0.08 key alt-f4 pause 0.08 key backspace pause 0.08 pause 1.2"
    );
}

#[test]
fn on_windows_a_key_that_the_keyboard_of_do_has_not_is_refused() {
    let action = parse("key", &json!({"keys": "Menu"})).unwrap();
    assert!(windows_words(&action).is_err());
}

#[test]
fn on_windows_plain_text_is_typed_as_it_is_and_other_text_as_hex() {
    let words =
        |text: &str| windows_words(&parse("type", &json!({"text": text})).unwrap()).unwrap();
    assert_eq!(words("Hi there"), ["type", "Hi there", "pause", "1.2"]);
    assert_eq!(
        words("ab\ncd"),
        ["type", "ab", "key", "enter", "type", "cd", "pause", "1.2"]
    );
    assert_eq!(
        words("Brontë 100%"),
        ["typehex", "42726f6e74c3ab2031303025", "pause", "1.2"]
    );
    assert_eq!(
        words("say \"hi\""),
        ["typehex", "7361792022686922", "pause", "1.2"]
    );
    assert_eq!(words("C:\\a b\\")[0], "typehex");
}

#[test]
fn on_windows_a_wait_pauses_and_a_look_sends_nothing() {
    assert_eq!(win(&Action::Wait { seconds: 5 }), "pause 5 pause 0.5");
    assert!(windows_words(&Action::Look).unwrap().is_empty());
}

#[cfg(unix)]
#[test]
fn a_capture_that_fails_gives_no_picture_of_an_earlier_action() {
    let dir = std::env::temp_dir().join(format!("ryn-stranger-shot-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = std::env::var("PATH").unwrap();
    let act = |import: &str| {
        ryn_test_rules::script::write(&dir.join("import"), import);
        std::process::Command::new("bash")
            .args(["-c", &session_script("true", 0)])
            .env("PATH", format!("{}:{path}", dir.display()))
            .env("TMPDIR", &dir)
            .output()
            .unwrap()
    };
    let first = act("#!/bin/sh\nfor to; do :; done\nprintf picture >\"${to#png:}\"\n");
    assert!(first.status.success(), "{first:?}");
    assert_eq!(first.stdout, b"picture");
    let second = act("#!/bin/sh\nexit 1\n");
    assert!(!second.status.success(), "{second:?}");
    assert!(second.stdout.is_empty(), "{second:?}");
    std::fs::remove_dir_all(&dir).unwrap();
}
