use std::cell::Cell;
use std::rc::Rc;

use super::*;

/// `kAXErrorCannotComplete`: the app gave no answer in the messaging timeout.
const NO_ANSWER: i32 = -25204;

#[derive(Clone, Default)]
struct Fake {
    texts: Vec<(&'static str, &'static str)>,
    disabled: bool,
    fails: Option<(&'static str, i32)>,
    actions: Vec<&'static str>,
    windows: Vec<Fake>,
    children: Vec<Fake>,
    reads_before_the_tree: Rc<Cell<usize>>,
}

impl Fake {
    fn answer<T>(&self, attribute: &'static str, value: T) -> Result<T, Failure> {
        match self.fails {
            Some((name, status)) if name == attribute => Err(Failure { attribute, status }),
            _ => Ok(value),
        }
    }

    fn failing(mut self, attribute: &'static str, status: i32) -> Fake {
        self.fails = Some((attribute, status));
        self
    }
}

impl Source for Fake {
    fn text(&self, attribute: &'static str) -> Result<String, Failure> {
        let text = self.texts.iter().find(|(name, _)| *name == attribute);
        self.answer(attribute, text.map_or("", |(_, text)| text).to_owned())
    }

    fn flag(&self, attribute: &'static str) -> Result<Option<bool>, Failure> {
        self.answer(
            attribute,
            (attribute == "AXEnabled").then_some(!self.disabled),
        )
    }

    fn bounds(&self) -> Result<Option<Rect>, Failure> {
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: 20.0,
            height: 20.0,
        };
        self.answer("AXPosition", Some(bounds))
    }

    fn elements(&self, attribute: &'static str) -> Result<Vec<Fake>, Failure> {
        let elements = if attribute == "AXWindows" {
            &self.windows
        } else {
            &self.children
        };
        let waits = self.reads_before_the_tree.get();
        self.reads_before_the_tree.set(waits.saturating_sub(1));
        self.answer(
            attribute,
            if waits == 0 {
                elements.clone()
            } else {
                Vec::new()
            },
        )
    }

    fn actions(&self) -> Result<Vec<String>, Failure> {
        let actions = self.actions.iter().map(|&a| a.to_owned()).collect();
        self.answer("AXActionNames", actions)
    }
}

fn dialog() -> Fake {
    Fake {
        texts: vec![
            ("AXRole", "AXWindow"),
            ("AXSubrole", "AXDialog"),
            ("AXTitle", "Smart shelf"),
        ],
        ..Fake::default()
    }
}

fn app_with(windows: Vec<Fake>) -> Fake {
    Fake {
        texts: vec![("AXRole", "AXApplication")],
        windows,
        ..Fake::default()
    }
}

#[test]
fn a_read_with_no_answer_fails_the_snapshot_and_gives_no_empty_text() {
    let tree = read_app(&app_with(vec![dialog()]), &mut Vec::new()).unwrap();
    assert_eq!(tree.children[0].role, "dialog");
    assert_eq!(tree.children[0].name, "Smart shelf");
    for attribute in ["AXSubrole", "AXTitle", "AXValue"] {
        let app = app_with(vec![dialog().failing(attribute, NO_ANSWER)]);
        assert_eq!(
            read_app(&app, &mut Vec::new()),
            Err(format!("{attribute} failed (-25204)"))
        );
    }
    let app = app_with(vec![dialog()]).failing("AXTitle", NO_ANSWER);
    assert_eq!(
        read_app(&app, &mut Vec::new()),
        Err("the app does not answer: AXTitle failed (-25204)".into())
    );
}

#[test]
fn an_element_that_went_away_during_the_walk_is_left_out() {
    for attribute in ["AXRole", "AXTitle", "AXChildren"] {
        let mut window = dialog();
        window.children = vec![dialog().failing(attribute, GONE), dialog()];
        let tree = read_app(&app_with(vec![window]), &mut Vec::new()).unwrap();
        assert_eq!(tree.children[0].children.len(), 1, "{attribute}");
    }
}

#[test]
fn an_attribute_that_the_open_panel_answers_with_a_failure_is_empty() {
    for attribute in ["AXValue", "AXFocused", "AXPosition"] {
        let app = app_with(vec![dialog().failing(attribute, FAILED)]);
        let tree = read_app(&app, &mut Vec::new()).unwrap();
        assert_eq!(tree.children[0].name, "Smart shelf", "{attribute}");
    }
    for attribute in ["AXRole", "AXChildren"] {
        let app = app_with(vec![dialog().failing(attribute, FAILED)]);
        assert!(read_app(&app, &mut Vec::new()).is_err(), "{attribute}");
    }
}

fn control(texts: &[(&'static str, &'static str)]) -> Fake {
    Fake {
        texts: texts.to_vec(),
        ..Fake::default()
    }
}

fn button() -> Fake {
    Fake {
        actions: vec!["AXPress"],
        ..control(&[("AXRole", "AXButton"), ("AXTitle", "Add books")])
    }
}

fn window_of(content: Vec<Fake>) -> Fake {
    let close = control(&[("AXRole", "AXButton"), ("AXSubrole", "AXCloseButton")]);
    Fake {
        children: vec![
            close,
            Fake {
                children: content,
                ..control(&[("AXRole", "AXGroup")])
            },
        ],
        ..control(&[("AXRole", "AXWindow")])
    }
}

fn app_and_menu(windows: Vec<Fake>) -> Fake {
    let menu_bar = Fake {
        children: vec![control(&[("AXRole", "AXMenuItem"), ("AXTitle", "Open")])],
        ..control(&[("AXRole", "AXMenuBar")])
    };
    let mut app = app_with(windows.clone());
    app.children = windows;
    app.children.push(menu_bar);
    app
}

type Command = fn(&Fake, Duration) -> Result<Check<Fake>, String>;
const CHECKS: [Command; 2] = [unnamed, actionless];

fn has_no_name(element: &Fake) -> bool {
    let app = app_and_menu(vec![window_of(vec![button(), element.clone()])]);
    let check = unnamed(&app, Duration::ZERO).unwrap();
    !check.faults.is_empty()
}

#[test]
fn a_control_that_gives_only_its_state_has_no_name() {
    for (role, subrole, state) in [
        ("AXCheckBox", "", "true"),
        ("AXCheckBox", "AXSwitch", "false"),
        ("AXCheckBox", "AXToggle", "false"),
        ("AXRadioButton", "", "false"),
        ("AXRadioButton", "AXTabButton", "true"),
        ("AXMenuItem", "", "true"),
        ("AXSlider", "", "50"),
    ] {
        let texts = [("AXRole", role), ("AXSubrole", subrole), ("AXValue", state)];
        let mut element = control(&texts);
        assert!(has_no_name(&element), "{role} {subrole}");
        element.texts.push(("AXTitle", "Page numbers"));
        assert!(!has_no_name(&element), "{role} {subrole}");
    }
}

#[test]
fn a_text_of_a_field_and_a_part_of_the_system_need_no_name() {
    for texts in [
        [("AXRole", "AXTextField"), ("AXValue", "Emma")],
        [("AXRole", "AXTextField"), ("AXPlaceholderValue", "Search")],
        [("AXRole", "AXPopUpButton"), ("AXValue", "Documents")],
        [("AXRole", "AXButton"), ("AXSubrole", "AXCloseButton")],
        [("AXRole", "AXButton"), ("AXSubrole", "AXFullScreenButton")],
        [("AXRole", "AXGroup"), ("AXSubrole", "")],
    ] {
        assert!(!has_no_name(&control(&texts)), "{texts:?}");
    }
    let mut item = control(&[("AXRole", "AXMenuItem")]);
    assert!(has_no_name(&item));
    item.disabled = true;
    assert!(!has_no_name(&item));
}

#[test]
fn a_check_of_an_app_that_does_not_answer_fails() {
    for check in CHECKS {
        let good = || window_of(vec![button()]);
        assert!(check(&app_and_menu(vec![good()]), Duration::ZERO).is_ok());

        for attribute in ["AXRole", "AXChildren"] {
            let app = app_and_menu(vec![good(), good().failing(attribute, NO_ANSWER)]);
            assert!(check(&app, Duration::ZERO).is_err(), "{attribute}");
        }
    }
    for (check, attribute) in [(CHECKS[0], "AXChildren"), (CHECKS[1], "AXWindows")] {
        let app = app_and_menu(vec![window_of(vec![button()])]).failing(attribute, NO_ANSWER);
        assert!(check(&app, Duration::ZERO).is_err(), "{attribute}");
    }
    for (check, attribute) in [
        (CHECKS[0], "AXTitle"),
        (CHECKS[1], "AXPosition"),
        (CHECKS[1], "AXActionNames"),
    ] {
        let silent = button().failing(attribute, NO_ANSWER);
        let app = app_and_menu(vec![window_of(vec![button(), silent])]);
        assert!(check(&app, Duration::ZERO).is_err(), "{attribute}");
    }
}

#[test]
fn a_check_that_reads_no_control_of_the_windows_fails() {
    for check in CHECKS {
        for windows in [vec![], vec![window_of(vec![])]] {
            assert!(check(&app_and_menu(windows), Duration::ZERO).is_err());
        }
    }
}

#[test]
fn a_check_waits_for_the_tree_of_each_window() {
    for check in CHECKS {
        let faulty = control(&[("AXRole", "AXButton")]);
        let late = window_of(vec![faulty]);
        late.reads_before_the_tree.set(2);
        let app = app_and_menu(vec![window_of(vec![button()]), late]);
        let check = check(&app, Duration::from_secs(60)).unwrap();
        assert_eq!(check.faults.len(), 1);
    }
}

#[test]
fn a_check_leaves_out_a_control_that_went_away_but_fails_if_the_app_went_away() {
    for check in CHECKS {
        for attribute in ["AXRole", "AXSubrole", "AXTitle", "AXPosition", "AXChildren"] {
            let gone = button().failing(attribute, GONE);
            let app = app_and_menu(vec![window_of(vec![button(), gone])]);
            let check = check(&app, Duration::ZERO).unwrap();
            assert!(check.faults.is_empty(), "{attribute}");
        }
        let app = app_and_menu(vec![window_of(vec![button()])]).failing("AXRole", GONE);
        assert!(check(&app, Duration::ZERO).is_err());
    }
}
