//! The text panel of the reader: its choices and their places, the page turn, the page
//! colours, the styles and the fonts, and Customize.

use crate::common;

use common::*;
use gpui::accesskit::{Role, Toggled};
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;

/// The page colours of the Text panel say their place in their group ("Sepia, 3 of 5"), as
/// the radio buttons of Settings do.
#[test]
fn the_choices_of_the_text_panel_say_their_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx)
    });
    settle(vcx);
    let nodes = tree(vcx);
    for (colour, place) in [("Light", "2 of 5"), ("Sepia", "3 of 5")] {
        let description = labeled(&nodes, Role::RadioButton, colour).and_then(|n| n.description());
        assert_eq!(description, Some(place), "{colour}");
    }
    // Each radio button of the panel says its place.
    let panel = ryn_text::text!("reader-text-tip");
    let unplaced: Vec<String> = nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::RadioButton)
        .filter(|(id, _)| {
            ancestors(&nodes, **id).into_iter().any(|a| {
                nodes
                    .get(&a)
                    .is_some_and(|n| n.role() == Role::Dialog && n.label() == Some(panel))
            })
        })
        .filter(|(_, n)| !n.description().is_some_and(|d| d.contains(" of ")))
        .map(|(_, n)| name(&nodes, n))
        .collect();
    assert!(unplaced.is_empty(), "{unplaced:?}");
}

/// Presses Tab until the focused node has the role `role` and a name that starts with
/// `start`, at most `most` times. It returns true if the focus got there.
fn tab_to_start(vcx: &mut VisualTestContext, role: Role, start: &str, most: usize) -> bool {
    for _ in 0..most {
        press(vcx, "tab");
        if focused(vcx).is_some_and(|(r, name)| r == role && name.starts_with(start)) {
            return true;
        }
    }
    false
}

/// Return on Text opens the panel as a dialog that takes the focus. Escape closes it and
/// gives the focus back to the page.
#[test]
fn the_text_panel_is_a_dialog_that_takes_the_focus() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    assert!(tab_to_node(vcx, (Role::Button, "Text"), 40));
    press(vcx, "enter");
    let nodes = tree(vcx);
    let focus = vcx
        .update(|window, _| window.a11y_focus())
        .expect("a focus");
    let in_dialog = ancestors(&nodes, focus).into_iter().any(|id| {
        nodes
            .get(&id)
            .is_some_and(|n| n.role() == Role::Dialog && n.label() == Some("Text and layout"))
    });
    assert!(in_dialog, "the focus is in the panel: {:?}", focused(vcx));
    // Its size buttons say what they do, not the letter "A".
    assert!(labeled(&nodes, Role::Button, "Smaller text").is_some());
    assert!(labeled(&nodes, Role::Button, "Larger text").is_some());
    press(vcx, "escape");
    let open = update_reader(&view, vcx, |r, _, _| r.panels.panel.is_some());
    assert!(!open, "Escape closes the panel");
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Document));
}

/// The page turn says its name and its value, and each row of the second level says whether
/// it is open.
#[test]
fn the_page_turn_and_the_rows_of_the_text_panel_say_their_setting() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx);
        r.open_customize(Some(ryn_ui::reader::text::TextRow::Layout), cx);
    });
    let nodes = tree(vcx);
    let turn = nodes.values().find(|n| {
        n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with("Page turn, "))
    });
    assert!(turn.is_some_and(|n| n.is_expanded() == Some(false)));
    let layout = nodes
        .values()
        .find(|n| n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with("Layout, ")));
    assert!(layout.is_some_and(|n| n.is_expanded() == Some(true)));
}

/// In the Text panel the page colours are one Tab stop, and the arrow keys choose a colour
/// at once. ↓, → and Space do not turn the page behind the panel.
#[test]
fn the_page_colours_are_one_tab_stop_and_the_arrow_keys_choose_without_a_turn() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    assert!(tab_to_node(vcx, (Role::Button, "Text"), 40));
    press(vcx, "enter");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Smaller text".to_owned())),
        "the panel opens on its first control"
    );
    let app = PageTheme::App.label();
    assert!(tab_to_node(vcx, (Role::RadioButton, app), 10));
    let colours: Vec<&str> = PageTheme::ALL.iter().map(|p| p.label()).collect();
    let stops = tab_stops(vcx, 40);
    let colour_stops = stops
        .iter()
        .filter(|(role, name)| *role == Role::RadioButton && colours.contains(&name.as_str()))
        .count();
    assert_eq!(colour_stops, 1, "{stops:?}");
    assert!(tab_to_node(vcx, (Role::RadioButton, app), 40));
    press(vcx, "right");
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.doc.settings.page_theme),
        Some(PageTheme::Light)
    );
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, PageTheme::Light.label().to_owned())),
        "the focus goes with the chosen colour"
    );
    press(vcx, "down");
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.doc.settings.page_theme),
        Some(PageTheme::Sepia)
    );
    press(vcx, "space");
    let (after, panel) = read_reader(&view, vcx, |r| (r.model.place.spread, r.panels.panel));
    assert_eq!(after, spread, "no key of the panel turned the page");
    assert_eq!(panel, Some(ryn_ui::reader::ReaderPanel::Settings));
}

/// Home and End choose the first and the last page colour of the Text panel, and the first
/// and the last view under "Customize" (`ui::choice_move`). Neither goes to the first or the
/// last page of the book.
#[test]
fn home_and_end_choose_in_the_text_panel_without_a_turn() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    assert!(tab_to_node(vcx, (Role::Button, "Text"), 40));
    press(vcx, "enter");
    assert!(tab_to_node(
        vcx,
        (Role::RadioButton, PageTheme::App.label()),
        10
    ));
    let last = PageTheme::ALL[PageTheme::ALL.len() - 1];
    for (key, page) in [("end", last), ("home", PageTheme::ALL[0])] {
        press(vcx, key);
        let chosen = read_reader(&view, vcx, |r| r.model.doc.settings.page_theme);
        assert_eq!(chosen, Some(page), "{key}");
        assert_eq!(
            focused(vcx),
            Some((Role::RadioButton, page.label().to_owned()))
        );
    }
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread), spread);
    assert!(tab_to_start(vcx, Role::Button, "Customize, ", 20));
    press(vcx, "enter");
    assert!(tab_to_start(vcx, Role::Button, "Layout, ", 20));
    press(vcx, "enter");
    let pages = ReadingView::Pages.label();
    assert!(tab_to_node(vcx, (Role::RadioButton, pages), 5));
    for (key, choice) in [("end", ReadingView::Scroll), ("home", ReadingView::Pages)] {
        press(vcx, key);
        let chosen = read_reader(&view, vcx, |r| r.model.doc.settings.view);
        assert_eq!(chosen, choice, "{key}");
        assert_eq!(
            focused(vcx),
            Some((Role::RadioButton, choice.label().to_owned()))
        );
    }
}

/// Return on "Customize" keeps the focus in the panel, and the view is a radio group that
/// says its choice: → on it does not turn the page.
#[test]
fn customize_keeps_the_focus_in_the_panel_and_the_view_is_a_radio_group() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    assert!(tab_to_node(vcx, (Role::Button, "Text"), 40));
    press(vcx, "enter");
    assert!(tab_to_start(vcx, Role::Button, "Customize, ", 20));
    press(vcx, "enter");
    assert!(
        read_reader(&view, vcx, |r| r.panels.customize),
        "the second level shows"
    );
    assert!(
        focus_in_dialog(vcx, "Text and layout"),
        "the focus stays in the panel: {:?}",
        focused(vcx)
    );
    assert!(tab_to_start(vcx, Role::Button, "Layout, ", 20));
    press(vcx, "enter");
    let pages = ReadingView::Pages.label();
    assert!(tab_to_node(vcx, (Role::RadioButton, pages), 5));
    let nodes = tree(vcx);
    let chosen = labeled(&nodes, Role::RadioButton, pages).and_then(|n| n.toggled());
    assert_eq!(chosen, Some(Toggled::True), "the choice says its state");
    press(vcx, "right");
    let (chosen, panel) = read_reader(&view, vcx, |r| (r.model.doc.settings.view, r.panels.panel));
    assert_eq!(chosen, ReadingView::Scroll);
    assert_eq!(panel, Some(ryn_ui::reader::ReaderPanel::Settings));
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, ReadingView::Scroll.label().to_owned()))
    );
}

/// The styles and the fonts are one Tab stop each, and each choice says its true place (for
/// example Compact, the fourth style, is "4 of 4").
#[test]
fn the_styles_and_the_fonts_are_one_tab_stop_each_with_their_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    assert!(tab_to_node(vcx, (Role::Button, "Text"), 40));
    press(vcx, "enter");
    let styles: Vec<&str> = ReaderStyle::ALL.iter().map(|s| s.label()).collect();
    let stops = tab_stops(vcx, 40);
    let style_stops = stops
        .iter()
        .filter(|(role, name)| *role == Role::RadioButton && styles.contains(&name.as_str()))
        .count();
    assert_eq!(style_stops, 1, "{stops:?}");
    let nodes = tree(vcx);
    let compact = labeled(&nodes, Role::RadioButton, ReaderStyle::Compact.label());
    assert_eq!(
        compact.map(|n| (n.position_in_set(), n.size_of_set())),
        Some((Some(3), Some(4)))
    );
    // The arrow keys of the styles choose the next style.
    let first = read_reader(&view, vcx, |r| r.model.doc.settings.selected_style());
    let chosen = first
        .map(|s| s.label())
        .unwrap_or(ReaderStyle::Classic.label());
    assert!(tab_to_node(vcx, (Role::RadioButton, chosen), 40));
    press(vcx, "right");
    let after = read_reader(&view, vcx, |r| r.model.doc.settings.selected_style());
    assert_ne!(after, first, "→ chose another style");
    // The fonts of the second level are one Tab stop too.
    update_reader(&view, vcx, |r, _, cx| {
        r.open_customize(Some(ryn_ui::reader::text::TextRow::Font), cx)
    });
    let fonts: Vec<&str> = ReaderFont::ALL.iter().map(|f| f.label()).collect();
    let stops = tab_stops(vcx, 40);
    let font_stops = stops
        .iter()
        .filter(|(role, name)| *role == Role::RadioButton && fonts.contains(&name.as_str()))
        .count();
    assert_eq!(font_stops, 1, "{stops:?}");
}

/// The button Customize names each value ("Literata · Pages" alone gives values without
/// their names) and says what it holds.
#[test]
fn customize_names_each_value_and_says_what_it_holds() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx)
    });
    settle(vcx);
    let nodes = tree(vcx);
    let customize = starting(&nodes, Role::Button, "Customize, ");
    let label = customize.and_then(|n| n.label()).unwrap_or_default();
    assert!(
        label.contains(", font ") && label.contains(", view ") && !label.contains('·'),
        "{label:?}"
    );
    let description = customize.and_then(|n| n.description());
    assert!(
        description
            .is_some_and(|d| d.contains("font") && d.contains("spacing") && d.contains("layout")),
        "{description:?}"
    );
}

/// The first page colour, "App", says that it follows the theme of the app, before its
/// place.
#[test]
fn the_page_colour_app_says_that_it_follows_the_theme_of_the_app() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx)
    });
    settle(vcx);
    let nodes = tree(vcx);
    let description = labeled(&nodes, Role::RadioButton, "App").and_then(|n| n.description());
    assert!(
        description.is_some_and(|d| d.contains("theme of the app") && d.ends_with("1 of 5")),
        "{description:?}"
    );
    // The other colours say only their place.
    let sepia = labeled(&nodes, Role::RadioButton, "Sepia").and_then(|n| n.description());
    assert_eq!(sepia, Some("3 of 5"));
}

/// The note under the fonts is hidden, so that Orca does not read it as the description of
/// the dialog when Customize opens. Atkinson and Lexend say the note, and the level has a
/// description.
#[test]
fn customize_says_its_level_and_the_fonts_say_the_note() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx);
        r.open_customize(Some(ryn_ui::reader::text::TextRow::Font), cx);
    });
    settle(vcx);
    let nodes = tree(vcx);
    let panel = ryn_text::text!("reader-text-tip");
    let dialog = labeled(&nodes, Role::Dialog, panel).and_then(|n| n.description());
    assert!(
        dialog.is_some_and(|d| d.starts_with("Customize: the font, the spacing, and the layout")),
        "{dialog:?}"
    );
    let note = ryn_text::text!("reader-text-fonts-note");
    let loose: Vec<String> = nodes
        .values()
        .filter(|n| n.label() == Some(note) || n.value() == Some(note))
        .map(|n| name(&nodes, n))
        .collect();
    assert!(loose.is_empty(), "the note is hidden: {loose:?}");
    let atkinson = labeled(&nodes, Role::RadioButton, ReaderFont::Atkinson.label())
        .and_then(|n| n.description());
    assert!(
        atkinson.is_some_and(|d| d.starts_with("Made for low vision, ")),
        "{atkinson:?}"
    );
    let lexend = labeled(&nodes, Role::RadioButton, ReaderFont::Lexend.label())
        .and_then(|n| n.description());
    assert!(
        lexend.is_some_and(|d| d.starts_with("Made for easier reading, ")),
        "{lexend:?}"
    );
    let literata = labeled(&nodes, Role::RadioButton, ReaderFont::Literata.label())
        .and_then(|n| n.description());
    assert_eq!(literata, Some("1 of 8"));
}
