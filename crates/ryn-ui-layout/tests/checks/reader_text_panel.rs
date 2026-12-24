use crate::common;

use common::*;
use gpui::accesskit::{Role, Toggled};
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;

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

fn tab_to_start(vcx: &mut VisualTestContext, role: Role, start: &str, most: usize) -> bool {
    for _ in 0..most {
        press(vcx, "tab");
        if focused(vcx).is_some_and(|(r, name)| r == role && name.starts_with(start)) {
            return true;
        }
    }
    false
}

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
    assert!(labeled(&nodes, Role::Button, "Smaller text").is_some());
    assert!(labeled(&nodes, Role::Button, "Larger text").is_some());
    press(vcx, "escape");
    let open = update_reader(&view, vcx, |r, _, _| r.panels.panel.is_some());
    assert!(!open, "Escape closes the panel");
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Document));
}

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
    let first = read_reader(&view, vcx, |r| r.model.doc.settings.selected_style());
    let chosen = first
        .map(|s| s.label())
        .unwrap_or(ReaderStyle::Classic.label());
    assert!(tab_to_node(vcx, (Role::RadioButton, chosen), 40));
    press(vcx, "right");
    let after = read_reader(&view, vcx, |r| r.model.doc.settings.selected_style());
    assert_ne!(after, first, "→ chose another style");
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
    let sepia = labeled(&nodes, Role::RadioButton, "Sepia").and_then(|n| n.description());
    assert_eq!(sepia, Some("3 of 5"));
}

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

#[test]
fn the_menu_of_the_page_turns_stays_in_a_small_window() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let mut fake = middlemarch();
    fake.reader = Some((reader_book("Middlemarch", &chapter, 3), chapter));
    let mut appearance = Appearance::default();
    appearance.accessibility.larger_text = LargerText::Percent200;
    let (view, vcx) = open(&mut cx, fake, appearance, 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx);
        r.open_customize(Some(ryn_ui::reader::text::TextRow::Layout), cx);
    });
    let click = |vcx: &mut VisualTestContext, name| {
        let zoom = vcx.update(|window, _| window.zoom());
        let at = bounds(vcx, name).center();
        vcx.simulate_click(gpui::point(at.x * zoom, at.y * zoom), Default::default());
        settle(vcx);
    };
    click(vcx, "reader-turn");
    let room = vcx.update(|window, _| window.viewport_size());
    assert_eq!(room, gpui::size(gpui::px(640.), gpui::px(400.)));
    let menu = bounds(vcx, "reader-turn-menu");
    assert!(
        f(menu.top()) >= 8. && menu.bottom() <= room.height - gpui::px(8.),
        "{menu:?} in {room:?}"
    );
    let select = bounds(vcx, "reader-turn");
    assert_eq!(menu.left(), select.left());
    assert_eq!(menu.right(), select.right());
    let none = format!("reader-choice Page turn {}", PageTurn::None as usize);
    click(vcx, leak(none));
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.doc.settings.page_turn),
        PageTurn::None
    );
}

#[test]
fn the_text_panel_says_that_pages_fade_only_if_the_page_turn_fades() {
    for (page_turn, fades) in [(PageTurn::Curl, true), (PageTurn::None, false)] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_laid_out(&mut cx);
        let less_motion = Appearance {
            accessibility: Accessibility {
                less_motion: Some(true),
                ..Accessibility::default()
            },
            ..Appearance::default()
        };
        vcx.update(|_, cx| ryn_ui::theme::apply(less_motion, cx));
        update_reader(&view, vcx, |r, _, cx| {
            r.model.doc.settings.page_turn = page_turn;
            r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx);
            r.open_customize(Some(ryn_ui::reader::text::TextRow::Layout), cx)
        });
        settle(vcx);
        assert!(shows_words(vcx, ryn_text::text!("reader-text-page-turn")));
        assert_eq!(shows_words(vcx, "pages fade"), fades, "{page_turn:?}");
    }
}
