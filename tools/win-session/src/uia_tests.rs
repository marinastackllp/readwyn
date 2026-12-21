use super::*;

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| (*w).to_string()).collect()
}

#[test]
fn the_title_is_readwyn_without_a_word() {
    assert_eq!(parse(&[]), Ok("Readwyn".to_string()));
    assert_eq!(parse(&words(&["Settings"])), Ok("Settings".to_string()));
    assert!(parse(&words(&["a", "b"])).is_err());
    assert!(parse(&words(&[""])).is_err());
}

#[test]
fn a_title_matches_without_regard_to_case() {
    assert!(title_matches("Readwyn — Library", "readwyn"));
    assert!(!title_matches("Notepad", "Readwyn"));
}

#[test]
fn a_control_type_has_its_name() {
    assert_eq!(control_type_name(50000), "Button");
    assert_eq!(control_type_name(50020), "Text");
    assert_eq!(control_type_name(50032), "Window");
    assert_eq!(control_type_name(50040), "AppBar");
    assert_eq!(control_type_name(50041), "ControlType(50041)");
    assert_eq!(control_type_name(-1), "ControlType(-1)");
}

#[test]
fn a_heading_has_its_level() {
    assert_eq!(heading_level(80050), None);
    assert_eq!(heading_level(80051), Some(1));
    assert_eq!(heading_level(80059), Some(9));
    assert_eq!(heading_level(80060), None);
}

#[test]
fn a_line_shows_the_parts_that_apply() {
    let button = Element {
        control_type: 50000,
        name: "Add books".into(),
        focusable: true,
        ..Element::default()
    };
    assert_eq!(line(2, &button), "    Button \"Add books\" focusable");

    let field = Element {
        control_type: 50004,
        name: "Search".into(),
        value: Some("moby \"dick\"".into()),
        focused: true,
        focusable: true,
        ..Element::default()
    };
    assert_eq!(
        line(1, &field),
        "  Edit \"Search\" value=\"moby \\\"dick\\\"\" focused focusable"
    );

    let heading = Element {
        control_type: 50020,
        name: "Recent\nbooks".into(),
        heading_level: Some(80052),
        live: 1,
        ..Element::default()
    };
    assert_eq!(
        line(0, &heading),
        "Text \"Recent\\nbooks\" level=2 live=polite"
    );
}
