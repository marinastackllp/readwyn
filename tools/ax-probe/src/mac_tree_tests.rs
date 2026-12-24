use super::*;

/// `kAXErrorCannotComplete`: the app gave no answer in the messaging timeout.
const NO_ANSWER: i32 = -25204;

#[derive(Clone, Default)]
struct Fake {
    texts: Vec<(&'static str, &'static str)>,
    disabled: bool,
    fails: Option<(&'static str, i32)>,
    windows: Vec<Fake>,
    children: Vec<Fake>,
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
        self.answer("AXPosition", None)
    }

    fn elements(&self, attribute: &'static str) -> Result<Vec<Fake>, Failure> {
        self.answer(
            attribute,
            if attribute == "AXWindows" {
                self.windows.clone()
            } else {
                self.children.clone()
            },
        )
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
        assert_eq!(without_a_name(&element), Ok(true), "{role} {subrole}");
        element.texts.push(("AXTitle", "Page numbers"));
        assert_eq!(without_a_name(&element), Ok(false), "{role} {subrole}");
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
        assert_eq!(without_a_name(&control(&texts)), Ok(false), "{texts:?}");
    }
    let mut item = control(&[("AXRole", "AXMenuItem")]);
    assert_eq!(without_a_name(&item), Ok(true));
    item.disabled = true;
    assert_eq!(without_a_name(&item), Ok(false));
}
