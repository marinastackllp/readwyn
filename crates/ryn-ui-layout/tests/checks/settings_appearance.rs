//! The Appearance settings: the themes, the accent colours, Larger text, and the look
//! speed, and what a screen reader hears when a choice changes.

use crate::common;

use common::*;
use gpui::accesskit::{NodeId, Role, Toggled};
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_view::settings::state::Tab;

/// The live notes of the tree that say that a change applies at once.
fn applied_notes(vcx: &mut VisualTestContext) -> Vec<NodeId> {
    tree(vcx)
        .into_iter()
        .filter(|(_, n)| {
            n.role() == Role::Status
                && n.live().is_some()
                && n.label().is_some_and(|l| l.contains("applies right away"))
        })
        .map(|(id, _)| id)
        .collect()
}

/// Lets `ms` milliseconds of the clock of the test pass, in steps of 100 ms, so that each
/// timer of the window runs in its turn.
fn wait(vcx: &mut VisualTestContext, ms: u64) {
    for _ in 0..ms.div_ceil(100) {
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(100));
        vcx.run_until_parked();
    }
    settle(vcx);
}

/// The size of Larger text that the focus comes to says the explanation, the next size does
/// not say it again, and a change says the note of the first change: that a change applies
/// at once.
#[test]
fn larger_text_says_what_it_does_and_that_a_change_applies() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Accessibility);
    press(vcx, "tab");
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::RadioButton));
    let first = focused_description_or_empty(vcx);
    assert!(
        first.starts_with("1 of 5. ") && first.contains("Bigger text in the app and in books"),
        "{first:?}"
    );
    assert!(applied_notes(vcx).is_empty());
    press(vcx, "right");
    let next = focused_description_or_empty(vcx);
    assert_eq!(next, "2 of 5");
    wait(vcx, 1100);
    assert_eq!(applied_notes(vcx).len(), 1, "the note of the first change");
}

/// The slider Look speed says its step in words with the way of its scale, and the note of
/// its row, not a bare number ("slider 10").
#[test]
fn look_speed_says_its_step_in_words() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Library3d);
    let nodes = tree(vcx);
    let slider = labeled(&nodes, Role::Slider, "Look speed").expect("the slider Look speed");
    let value = slider.value().unwrap_or_default();
    assert!(
        value.starts_with("Step ") && value.contains(" of 21") && value.contains("slower"),
        "{value:?}"
    );
    assert!(
        slider
            .description()
            .is_some_and(|d| d.contains("view turns")),
        "{:?}",
        slider.description()
    );
    assert!(read_texts(&nodes, "Slower").is_empty());
    assert!(read_texts(&nodes, "view turns").is_empty());
}

/// The themes and the accent colours are choices of one: each says its name and whether
/// it is chosen, and each choice is one tab stop that the arrow keys move.
#[test]
fn the_themes_and_the_accent_colours_are_radio_groups() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Appearance);
    let nodes = tree(vcx);
    for (group, count) in [
        ("Theme", Scheme::ALL.len()),
        ("Accent colour", Accent::ALL.len()),
    ] {
        let items = radios(&nodes, group);
        assert_eq!(items.len(), count, "{group}: {items:?}");
        assert!(
            items.iter().all(|(n, _)| !n.is_empty()),
            "{group}: {items:?}"
        );
        let chosen = items
            .iter()
            .filter(|(_, t)| *t == Some(Toggled::True))
            .count();
        assert_eq!(chosen, 1, "{group}: {items:?}");
    }
    let before = vcx.update(|_, cx| ryn_ui::theme::appearance(cx));
    press(vcx, "tab");
    let theme = focused(vcx);
    assert!(
        theme.as_ref().is_some_and(|(r, _)| *r == Role::RadioButton),
        "{theme:?}"
    );
    press(vcx, "right");
    let after = vcx.update(|_, cx| ryn_ui::theme::appearance(cx));
    assert_ne!(after.scheme, before.scheme, "the arrow chose another theme");
    assert_ne!(focused(vcx), theme, "the focus went with the choice");
    press(vcx, "tab");
    let accent = focused(vcx);
    let accents: Vec<String> = radios(&tree(vcx), "Accent colour")
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    assert!(
        accent
            .as_ref()
            .is_some_and(|(r, n)| *r == Role::RadioButton && accents.contains(n)),
        "Tab goes from the themes to the accent colour: {accent:?}"
    );
}

/// The group Theme says that Dark covers the pages of a book too, so that the reader does
/// not look for another colour of the pages.
#[test]
fn the_theme_says_what_it_colours() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Appearance);
    let nodes = tree(vcx);
    let light = labeled(&nodes, Role::RadioButton, "Light").expect("the theme Light");
    assert!(
        light.description().is_some_and(|d| d.contains("book")),
        "{:?}",
        light.description()
    );
}

/// Nothing on the screen says that a change applies at once, and a reader looks for a Save
/// button after each change. The first change says it once.
///
/// The note shows a moment later, after the screen reader said the new choice: in the frame
/// of the change, Orca said the note before the name of the new choice.
#[test]
fn the_first_change_says_once_after_the_new_choice_that_a_change_applies_at_once() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Appearance);
    assert!(applied_notes(vcx).is_empty(), "no note before a change");
    press(vcx, "tab");
    press(vcx, "right");
    assert!(
        applied_notes(vcx).is_empty(),
        "no note in the frame of the change: the new choice is said first"
    );
    wait(vcx, 1100);
    let first = applied_notes(vcx);
    assert_eq!(first.len(), 1, "one note after the first change");
    press(vcx, "right");
    wait(vcx, 1100);
    assert_eq!(
        applied_notes(vcx),
        first,
        "the note keeps its node, so it is said once"
    );
}

/// Orca never says the description of the group Theme. Each theme says what it colours, and
/// the group, without a description, says its name once.
#[test]
fn each_theme_says_what_it_colours() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Appearance);
    let nodes = tree(vcx);
    let light = description_of(&nodes, Role::RadioButton, "Light");
    assert!(light.contains("page colour"), "{light:?}");
    let theme = labeled(&nodes, Role::RadioGroup, "Theme").expect("the choice Theme");
    assert_eq!(theme.description(), None);
}

/// Each size of Larger text says its place as its description too, so that the reader
/// learns that the arrow keys give more sizes: Orca says the place of a radio button only
/// for Where Am I.
#[test]
fn each_size_of_larger_text_says_its_place() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Accessibility);
    let nodes = tree(vcx);
    let count = LargerText::ALL.len();
    let off = labeled(&nodes, Role::RadioButton, "Off").expect("the size Off");
    assert_eq!(off.position_in_set(), Some(0));
    assert_eq!(off.size_of_set(), Some(count));
    let place = format!("1 of {count}");
    // The place comes first, then what Larger text does.
    let description = off.description().unwrap_or_default();
    assert!(description.starts_with(&place), "{description:?}");
}
