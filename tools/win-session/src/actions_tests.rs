use super::*;

#[test]
fn the_words_of_ryn_vnc_parse() {
    let actions = parse(&[
        "move",
        "10",
        "20",
        "click",
        "1",
        "key",
        "ctrl-o",
        "type",
        "Moby",
        "pause",
        "0.5",
        "shot",
        "s.png",
        "doubleclick",
        "1",
        "scroll",
        "-3",
    ])
    .unwrap();
    assert_eq!(actions[0], Action::Move(10, 20));
    assert_eq!(actions[1], Action::Click(1));
    assert_eq!(
        actions[2],
        Action::Key(Stroke {
            modifiers: vec![VK_CONTROL],
            key: u16::from(b'O'),
        })
    );
    assert_eq!(actions[3], Action::Type("Moby".into()));
    assert_eq!(actions[4], Action::Pause(Duration::from_millis(500)));
    assert_eq!(actions[5], Action::Shot(PathBuf::from("s.png")));
    assert_eq!(actions[6], Action::DoubleClick(1));
    assert_eq!(actions[7], Action::Scroll(-3));
}

#[test]
fn a_bad_word_fails_before_any_action() {
    assert!(parse(&["click", "9"]).is_err());
    assert!(parse(&["key", "hyper-x"]).is_err());
    assert!(parse(&["move", "1"]).is_err());
    assert!(parse(&["fly"]).is_err());
    assert!(parse(&["pause", "-1"]).is_err());
}

#[test]
fn key_names_give_their_virtual_keys() {
    assert_eq!(key_code("enter"), Some(0x0D));
    assert_eq!(key_code("F5"), Some(0x74));
    assert_eq!(key_code("7"), Some(u16::from(b'7')));
    assert_eq!(key_code("f25"), None);
    assert_eq!(stroke("alt-left").unwrap().modifiers, vec![VK_MENU]);
    assert_eq!(stroke("ctrl--").unwrap().key, 0xBD);
    assert_eq!(stroke("cmd-,").unwrap().modifiers, vec![VK_CONTROL]);
}

#[test]
fn the_last_content_line_gives_the_bounds() {
    let out = "x\nCONTENT 10 20 1280 800\nlog\nCONTENT 50.4 60 640.6 480\n";
    assert_eq!(content_bounds(out), Some((50, 60, 641, 480)));
    assert_eq!(content_bounds("CONTENT 1 2 0 3"), None);
    assert_eq!(content_bounds("nothing"), None);
}

/// The arrow keys and the keys above them are extended keys: without the flag, Windows
/// reports them as keys of the numeric keypad, and NVDA reads "NVDA+numpad2" for NVDA+Down.
#[test]
fn the_navigation_keys_are_extended_keys() {
    for name in [
        "up", "down", "left", "right", "home", "end", "pageup", "pagedown", "insert", "delete",
    ] {
        let code = key_code(name).unwrap();
        assert!(is_extended(code), "{name}");
    }
    for name in ["enter", "tab", "a", "escape"] {
        let code = key_code(name).unwrap();
        assert!(!is_extended(code), "{name}");
    }
}

/// `nudge DX DY` moves the mouse by a relative amount, as a mouse does: a locked pointer
/// (the 3D library) reads only such moves, not a jump of the cursor (`move`).
#[test]
fn a_nudge_is_a_relative_move_of_the_mouse() {
    let actions = parse(&["nudge", "120", "-8"]).unwrap();
    assert!(matches!(actions[..], [Action::Nudge(120, -8)]));
    assert!(parse(&["nudge", "1"]).is_err());
}

/// `display WIDTH HEIGHT` sets the resolution of the screen: a capture of a window of
/// 1920 × 1000 needs a screen larger than the 1280 × 800 of a new Windows VM.
#[test]
fn a_display_sets_the_resolution_of_the_screen() {
    let actions = parse(&["display", "1920", "1200"]).unwrap();
    assert!(matches!(actions[..], [Action::Display(1920, 1200)]));
    assert!(parse(&["display", "1920"]).is_err());
    assert!(parse(&["display", "0", "1200"]).is_err());
}

/// A text that a line of `cmd.exe` would change (`%`, `"`, or a letter outside ASCII) goes
/// as its UTF-8 bytes in hex.
#[test]
fn typehex_types_the_utf8_text_of_its_hex() {
    let actions = parse(&["typehex", "42726f6e74c3ab2031303025"]).unwrap();
    assert_eq!(actions, [Action::Type("Brontë 100%".into())]);
    assert!(parse(&["typehex", "4g"]).is_err());
    assert!(parse(&["typehex", "c3"]).is_err());
    assert!(parse(&["typehex"]).is_err());
}
