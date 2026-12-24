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

/// `UIA_E_ELEMENTNOTAVAILABLE`.
const GONE: i32 = 0x8004_0201_u32.cast_signed();

struct Fake {
    no_child: &'static str,
    no_sibling: &'static str,
}

impl Tree for Fake {
    type Node = &'static str;

    fn first_child(&self, node: &&'static str) -> Result<&'static str, i32> {
        match *node {
            node if node == self.no_child => Err(GONE),
            "window" => Ok("first"),
            "first" => Ok("a"),
            "second" => Ok("d"),
            _ => Err(0),
        }
    }

    fn next_sibling(&self, node: &&'static str) -> Result<&'static str, i32> {
        match *node {
            node if node == self.no_sibling => Err(GONE),
            "first" => Ok("second"),
            "a" => Ok("b"),
            "b" => Ok("c"),
            "d" => Ok("e"),
            "e" => Ok("f"),
            _ => Err(0),
        }
    }

    fn read(&self, node: &&'static str) -> Element {
        Element {
            name: (*node).to_owned(),
            ..Element::default()
        }
    }
}

fn walked(no_child: &'static str, no_sibling: &'static str) -> (Vec<String>, Result<(), String>) {
    let mut names = Vec::new();
    let tree = Fake {
        no_child,
        no_sibling,
    };
    let result = walk(&tree, &"window", |line| {
        names.push(line.split('"').nth(1).unwrap().to_owned());
    });
    (names, result)
}

#[test]
fn a_dump_of_a_whole_tree_ends_without_an_error() {
    let all = ["window", "first", "a", "b", "c", "second", "d", "e", "f"];
    assert_eq!(walked("", ""), (words(&all), Ok(())));
}

#[test]
fn a_dump_that_lost_a_part_of_the_tree_shows_the_rest_and_fails() {
    let (names, result) = walked("", "b");
    let rest = ["window", "first", "a", "b", "second", "d", "e", "f"];
    assert_eq!(names, words(&rest));
    assert_eq!(
        result,
        Err("the tree is not complete: failed reads: 1, the first with 0x80040201".to_owned())
    );

    let (names, result) = walked("first", "d");
    assert_eq!(names, words(&["window", "first", "second", "d"]));
    assert_eq!(
        result,
        Err("the tree is not complete: failed reads: 2, the first with 0x80040201".to_owned())
    );
}
