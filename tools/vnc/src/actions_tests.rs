use super::*;
use crate::keys::SHIFT;

#[test]
fn the_words_become_actions() {
    let actions = parse(&[
        "move",
        "10",
        "20",
        "click",
        "1",
        "mousedown",
        "3",
        "mouseup",
        "3",
        "key",
        "enter",
        "type",
        "Hi:",
        "pause",
        "0.5",
        "capture",
        "shot.png",
    ])
    .unwrap();
    assert_eq!(
        actions,
        [
            Action::Move(10, 20),
            Action::Click(1),
            Action::MouseDown(3),
            Action::MouseUp(3),
            Action::Key(keys::parse("enter").unwrap()),
            Action::Type(vec![
                Stroke {
                    modifiers: vec![SHIFT],
                    keysym: 0x48
                },
                Stroke {
                    modifiers: vec![],
                    keysym: 0x69
                },
                Stroke {
                    modifiers: vec![SHIFT],
                    keysym: 0x3a
                },
            ]),
            Action::Pause(Duration::from_millis(500)),
            Action::Capture(PathBuf::from("shot.png")),
        ]
    );
}

#[test]
fn a_relative_capture_path_becomes_absolute_and_nothing_else_changes() {
    let words = [
        "type",
        "capture",
        "capture",
        "out/shot.png",
        "move",
        "1",
        "2",
        "capture",
        "/tmp/a.png",
    ];
    assert_eq!(
        absolute_paths(&words, Path::new("/work")).unwrap(),
        [
            "type",
            "capture",
            "capture",
            "/work/out/shot.png",
            "move",
            "1",
            "2",
            "capture",
            "/tmp/a.png"
        ]
    );
    assert!(absolute_paths(&["capture"], Path::new("/work")).is_err());
}

#[test]
fn a_missing_or_wrong_argument_is_an_error() {
    assert!(parse(&["move", "10"]).is_err());
    assert!(parse(&["move", "x", "1"]).is_err());
    assert!(parse(&["click"]).is_err());
    assert!(parse(&["click", "0"]).is_err());
    assert!(parse(&["pause", "-1"]).is_err());
    assert!(parse(&["key", "entr"]).is_err());
    assert!(parse(&["jump"]).is_err());
}
