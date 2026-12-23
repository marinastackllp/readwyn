//! Highlights in the reader: the tab Highlights of the side panel, the highlight dialog
//! with its colours and its note, and the menu of a highlight.

use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Modifiers, TestAppContext};
use ryn_api::*;
use ryn_ui::reader::ReaderPanel;
use ryn_ui::reader::bookmarks::ContentsTab;
use ryn_view::state::Screen;

/// ⇧⌘H opens the contents panel on its tab Highlights, with the focus on the row of the
/// first highlight at or after the reading place. Return shows the highlight and opens its
/// popover with the focus on its colour.
#[test]
fn the_highlights_key_opens_the_tab_and_return_opens_the_highlight() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlighted(&mut cx, annotated_middlemarch(two_highlights()));
    vcx.simulate_keystrokes(&shortcut(ryn_ui::reader::contents::SHOW_HIGHLIGHTS_KEY));
    settle(vcx);
    let (panel, tab) = read_reader(&view, vcx, |r| (r.panels.panel, r.panels.contents_tab));
    assert_eq!(panel, Some(ReaderPanel::Contents));
    assert_eq!(tab, ContentsTab::Highlights);
    assert!(
        find_node(vcx, Role::Group, "Contents, bookmarks, and highlights").is_some(),
        "the panel names its three tabs"
    );
    let chosen = find_node(vcx, Role::Tab, "Highlights").expect("the tab Highlights");
    assert_eq!(chosen.is_selected(), Some(true));
    let row = focused_node(vcx).expect("the focus");
    assert_eq!(row.role(), Role::Button);
    let nodes = tree(vcx);
    let words = name(&nodes, &row);
    assert!(
        words.starts_with("Yellow highlight, Chapter 1") && words.contains("If we had a keen"),
        "{words}"
    );
    assert_eq!(
        row.description(),
        Some(ryn_text::text!("reader-highlight-row-keys"))
    );
    press(vcx, "down");
    assert!(
        focused(vcx).is_some_and(|(_, n)| n.starts_with("Pink highlight, Chapter 1")),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "down");
    assert!(
        focused(vcx).is_some_and(|(_, n)| n.starts_with("Pink highlight")),
        "Down on the last row stays"
    );
    press(vcx, "up");
    press(vcx, "enter");
    let (panel, popover) = read_reader(&view, vcx, |r| {
        (
            r.panels.panel,
            r.model.marks.popover.as_ref().map(|p| p.id.clone()),
        )
    });
    assert_eq!(panel, None, "the panel closes");
    assert_eq!(popover.as_deref(), Some("tea"));
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "Yellow".to_owned())),
        "the focus is on the colour of the highlight"
    );
}

/// The row that takes the focus is the first highlight at or after the reading place.
#[test]
fn the_tab_opens_on_the_highlight_at_the_reading_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlighted(&mut cx, annotated_middlemarch(two_highlights()));
    update_reader(&view, vcx, |r, _, cx| r.go_to(0, 11000, cx));
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    assert!(
        focused(vcx).is_some_and(|(_, n)| n.starts_with("Pink highlight")),
        "{:?}",
        focused(vcx)
    );
    // ⇧⌘H on the tab closes the panel, and the button Contents opens it on its last tab.
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    assert_eq!(read_reader(&view, vcx, |r| r.panels.panel), None);
    update_reader(&view, vcx, |r, _, cx| r.toggle_contents(cx));
    assert_eq!(
        read_reader(&view, vcx, |r| r.panels.contents_tab),
        ContentsTab::Highlights
    );
    assert!(vcx.debug_bounds("highlight-row 1").is_some());
}

/// `ReaderHighlightsEmpty.dc.html`: a book without a highlight shows the empty tab, and
/// the tab, which takes the focus, says it and how to make one.
#[test]
fn the_empty_tab_says_how_to_make_a_highlight() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlighted(&mut cx, annotated_middlemarch(Vec::new()));
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    settle(vcx);
    assert!(vcx.debug_bounds("highlight-none").is_some());
    assert!(vcx.debug_bounds("reader-highlights-export").is_none());
    let tab = focused_node(vcx).expect("the focus");
    assert_eq!(tab.role(), Role::Tab);
    assert_eq!(tab.label(), Some("Highlights"));
    assert_eq!(
        tab.description(),
        Some("No highlights yet. Select words on the page, then choose a colour.")
    );
}

#[test]
fn a_tab_whose_highlights_did_not_load_says_so_and_tries_again() {
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(two_highlights());
    let fails = backend.book_fails.clone();
    let (view, vcx) = open_highlighted(&mut cx, backend);
    *fails.lock().unwrap() = true;
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    assert!(vcx.debug_bounds("highlight-none").is_none());
    let tab = focused_node(vcx).expect("the focus");
    assert_eq!(tab.role(), Role::Tab);
    assert_eq!(
        tab.description(),
        Some("The highlights did not load. The other computer is offline.")
    );
    *fails.lock().unwrap() = false;
    click_on(vcx, "reader-highlights-try-again");
    assert!(vcx.debug_bounds("highlight-row 1").is_some());
    assert!(
        focused(vcx).is_some_and(|(_, n)| n.starts_with("Yellow highlight")),
        "{:?}",
        focused(vcx)
    );
}

#[test]
fn a_new_highlight_comes_into_the_open_tab() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlighted(&mut cx, annotated_middlemarch(Vec::new()));
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    assert!(vcx.debug_bounds("highlight-none").is_some());
    update_reader(&view, vcx, |r, _, cx| {
        r.select(5..19, cx);
        r.pick_color(HighlightColor::Green, cx);
    });
    assert_eq!(read_reader(&view, vcx, |r| r.highlight_rows().len()), 1);
    assert!(vcx.debug_bounds("reader-highlights-export").is_some());
}

/// The library can hold the place of a highlight in another file of the book. The tab goes to
/// the place in this file, also if its chapter is not loaded yet.
#[test]
fn a_row_shows_the_highlight_where_this_file_has_it() {
    const PLACED: u32 = 9000;
    for loaded in [true, false] {
        let mut cx = TestAppContext::single();
        let backend = annotated_middlemarch(vec![anchored("tea", 5, 45, HighlightColor::Yellow)]);
        let placed = PlacedHighlight {
            id: "tea".into(),
            start: PLACED,
            end: PLACED + 40,
            color: HighlightColor::Yellow,
            note: None,
        };
        let chapter = chapter(PROSE, 40, vec![placed]);
        let mut book = reader_book("Middlemarch", &chapter, 3);
        book.chapters.insert(0, "a.xhtml".into());
        book.chapter_lengths.insert(0, chapter.length);
        let (view, vcx) = open_reader(&mut cx, backend, book, chapter, 1280., 800.);
        wait_for_total(&view, vcx);
        update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
        update_reader(&view, vcx, |r, _, cx| {
            let pages = &mut r.model.pages;
            if loaded {
                pages.chapters.insert(1, pages.chapters[&0].clone());
            } else {
                pages.chapters.remove(&1);
                pages.layouts.remove(&1);
            }
            r.show_highlight("tea", cx);
        });
        let (chapter, page, popover) = read_reader(&view, vcx, |r| {
            let spread = r.model.place.spread;
            let layout = r.layout(spread.chapter).expect("the layout");
            let last = (spread.page + r.model.pages.pages_per_spread()).min(layout.pages.len()) - 1;
            (
                spread.chapter,
                layout.pages[spread.page].start..layout.pages[last].end,
                r.model.marks.popover.as_ref().map(|p| p.id.clone()),
            )
        });
        assert_eq!(chapter, 1, "loaded: {loaded}");
        assert!(page.contains(&PLACED), "loaded: {loaded}: {page:?}");
        assert_eq!(popover.as_deref(), Some("tea"), "loaded: {loaded}");
    }
}

/// The arrow keys on the tabs go from tab to tab, also to the third one.
#[test]
fn the_arrow_keys_reach_the_tab_highlights() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlighted(&mut cx, annotated_middlemarch(two_highlights()));
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    assert!(
        key_to(vcx, "shift-tab", "Highlights", 4),
        "Shift+Tab goes from the rows to the tabs"
    );
    assert_eq!(focused(vcx).map(|(r, _)| r), Some(Role::Tab));
    press(vcx, "left");
    assert_eq!(
        read_reader(&view, vcx, |r| r.panels.contents_tab),
        ContentsTab::Bookmarks
    );
    assert!(
        focused(vcx).is_some_and(|(r, n)| r == Role::Tab && n.starts_with("Bookmarks")),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "right");
    assert_eq!(
        read_reader(&view, vcx, |r| r.panels.contents_tab),
        ContentsTab::Highlights
    );
    press(vcx, "right");
    assert_eq!(
        read_reader(&view, vcx, |r| r.panels.contents_tab),
        ContentsTab::Contents,
        "the last tab goes round to the first"
    );
}

/// Home and End on the tabs of the contents panel show the first and the last tab
/// (`ui::choice_move`).
#[test]
fn home_and_end_show_the_first_and_the_last_tab_of_the_contents() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlighted(&mut cx, annotated_middlemarch(two_highlights()));
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    assert!(
        key_to(vcx, "shift-tab", "Highlights", 4),
        "Shift+Tab goes from the rows to the tabs"
    );
    for (key, tab, name) in [
        ("home", ContentsTab::Contents, "Contents"),
        ("end", ContentsTab::Highlights, "Highlights"),
    ] {
        press(vcx, key);
        assert_eq!(
            read_reader(&view, vcx, |r| r.panels.contents_tab),
            tab,
            "{key}"
        );
        assert!(
            focused(vcx).is_some_and(|(r, n)| r == Role::Tab && n.starts_with(name)),
            "{:?}",
            focused(vcx)
        );
    }
}

/// The foot of the tab: Export opens the menu of the formats over it, and Escape gives the
/// focus back to Export.
#[test]
fn export_of_the_tab_opens_the_menu_of_the_formats() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlighted(&mut cx, annotated_middlemarch(two_highlights()));
    vcx.simulate_keystrokes(&shortcut(ryn_ui::reader::contents::SHOW_HIGHLIGHTS_KEY));
    settle(vcx);
    assert!(key_to(vcx, "tab", "Export", 6), "Tab reaches Export");
    press(vcx, "enter");
    assert!(read_reader(&view, vcx, |r| r.panels.highlights.export_menu));
    assert!(find_node(vcx, Role::Menu, "Export 2 highlights").is_some());
    assert!(
        focused(vcx).is_some_and(|(r, n)| r == Role::MenuItem
            && n.starts_with("Markdown…")
            && n.contains("Middlemarch - Highlights.md")),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "escape");
    assert!(!read_reader(&view, vcx, |r| r
        .panels
        .highlights
        .export_menu));
    assert_eq!(
        read_reader(&view, vcx, |r| r.panels.panel),
        Some(ReaderPanel::Contents),
        "Escape closes only the menu"
    );
    assert!(
        focused(vcx).is_some_and(|(r, n)| r == Role::Button && n.starts_with("Export")),
        "{:?}",
        focused(vcx)
    );
}

#[test]
fn export_of_the_tab_counts_the_highlights_that_it_writes() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlighted(
        &mut cx,
        annotated_middlemarch(vec![
            anchored("tea", 200, 260, HighlightColor::Yellow),
            highlight("kobo", "Chapter 1"),
            highlight("kindle", "Chapter 1"),
        ]),
    );
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    assert_eq!(read_reader(&view, vcx, |r| r.highlight_rows().len()), 1);
    assert!(find_node(vcx, Role::Button, "Export 3 highlights").is_some());
    click_on(vcx, "reader-highlights-export");
    assert!(find_node(vcx, Role::Menu, "Export 3 highlights").is_some());
}

/// "Open in Notebook" of the tab closes the book and shows its highlights in the Notebook.
#[test]
fn open_in_notebook_of_the_tab_shows_the_book_in_the_notebook() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlighted(&mut cx, annotated_middlemarch(two_highlights()));
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    let at = bounds(vcx, "reader-highlights-open-in-notebook").center();
    vcx.simulate_click(at, Modifiers::none());
    settle(vcx);
    let (screen, reader, book) = view.read_with(vcx, |v, _| {
        (v.state.screen, v.reader.is_some(), v.state.notebook.book)
    });
    assert_eq!(screen, Screen::Notebook);
    assert!(!reader, "the book closes");
    assert_eq!(book, Some(BookId(1)));
}

/// The note editor opens with the focus in the note, after the colours. Its description
/// says where the colours are.
#[test]
fn the_note_editor_says_that_the_colours_are_before_the_note() {
    let mut cx = TestAppContext::single();
    let highlight = PlacedHighlight {
        id: "h".into(),
        start: 5,
        end: 19,
        color: HighlightColor::Yellow,
        note: None,
    };
    let (view, vcx) = open_with_highlights(&mut cx, two_books(), vec![highlight.clone()]);
    update_reader(&view, vcx, |r, window, cx| {
        r.open_highlight(&highlight, cx);
        r.edit_note(window, cx);
    });
    settle(vcx);
    let nodes = tree(vcx);
    let description = labeled(&nodes, Role::Dialog, "Highlight").and_then(|n| n.description());
    assert!(
        description.is_some_and(|d| d.contains("for a new line")
            && d.contains("colour")
            && d.contains("twice")),
        "{description:?}"
    );
}

/// Tab from the last button of the Highlight dialog stays in the dialog, and the colours
/// are one tab stop.
#[test]
fn the_highlight_dialog_keeps_tab_and_its_colours_are_one_stop() {
    let mut cx = TestAppContext::single();
    let placed = PlacedHighlight {
        id: "h".into(),
        start: 5,
        end: 19,
        color: HighlightColor::Yellow,
        note: None,
    };
    let chapter = chapter(PROSE, 40, vec![placed.clone()]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader(&mut cx, two_books(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update_reader(&view, vcx, |r, _, cx| r.open_highlight(&placed, cx));
    settle(vcx);
    assert!(focus_in_dialog(vcx, "Highlight"), "{:?}", focused(vcx));
    let colours: Vec<&str> = HighlightColor::ALL.iter().map(|c| c.label()).collect();
    let mut seen: Vec<String> = Vec::new();
    for _ in 0..12 {
        press(vcx, "tab");
        assert!(
            focus_in_dialog(vcx, "Highlight"),
            "Tab stays in the dialog: {:?}",
            focused(vcx)
        );
        if let Some((Role::RadioButton, name)) = focused(vcx)
            && colours.contains(&name.as_str())
            && !seen.contains(&name)
        {
            seen.push(name);
        }
    }
    assert_eq!(seen, vec![HighlightColor::Yellow.label().to_owned()]);
}

/// DELETE
#[test]
fn a_new_highlight_and_a_saved_note_are_said() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = two_books();
    backend.stored_highlights = true;
    let (view, vcx) = open_reader(&mut cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update_reader(&view, vcx, |r, _, cx| {
        r.select(5..19, cx);
        r.pick_color(HighlightColor::Green, cx);
    });
    settle(vcx);
    let said = live_statuses(vcx);
    assert!(
        said.iter()
            .any(|s| s.contains("highlight made") && s.contains("discouragement")),
        "{said:?}"
    );
    update_reader(&view, vcx, |r, window, cx| {
        r.edit_note(window, cx);
        r.set_note_text("Ask about the tea", cx);
        r.save_note(cx);
    });
    settle(vcx);
    assert!(
        live_statuses(vcx).iter().any(|s| s == "Note saved"),
        "{:?}",
        live_statuses(vcx)
    );
}

/// A highlight says its colour in its menu, the item of the dialog of its note says that
/// the dialog has the colour, and a new colour is said, not only the state of its radio
/// button.
#[test]
fn a_highlight_says_its_colour_in_its_menu_and_after_a_change() {
    let mut cx = TestAppContext::single();
    let placed = PlacedHighlight {
        id: "h".into(),
        start: 5,
        end: 19,
        color: HighlightColor::Yellow,
        note: None,
    };
    let chapter = chapter(PROSE, 40, vec![placed.clone()]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = two_books();
    backend.stored_highlights = true;
    let (view, vcx) = open_reader(&mut cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, 5));
        cx.notify();
    });
    press(vcx, "shift-f10");
    let nodes = tree(vcx);
    let menu = nodes.values().find(|n| n.role() == Role::Menu);
    let label = menu.and_then(|n| n.label()).unwrap_or_default().to_owned();
    // "no note" comes before the words.
    assert!(
        label.starts_with("Yellow highlight, no note: “discouragement"),
        "{label:?}"
    );
    assert!(labeled(&nodes, Role::MenuItem, "Add note or change the colour").is_some());
    press(vcx, "escape");
    update_reader(&view, vcx, |r, _, cx| {
        r.open_highlight(&placed, cx);
        r.pick_color(HighlightColor::Pink, cx);
    });
    settle(vcx);
    assert!(
        live_statuses(vcx)
            .iter()
            .any(|s| s == "The highlight is now Pink"),
        "{:?}",
        live_statuses(vcx)
    );
}

/// A highlight over "discouragement" (offsets 5 to 19 of the first paragraph).
fn placed(note: Option<&str>) -> PlacedHighlight {
    PlacedHighlight {
        id: "h".into(),
        start: 5,
        end: 19,
        color: HighlightColor::Green,
        note: note.map(str::to_owned),
    }
}

/// The Highlight dialog has no Done button: it says that Escape leaves it and keeps the
/// highlight.
#[test]
fn the_highlight_dialog_says_that_escape_keeps_the_highlight() {
    let mut cx = TestAppContext::single();
    let highlight = placed(None);
    let (view, vcx) = open_with_highlights(&mut cx, two_books(), vec![highlight.clone()]);
    update_reader(&view, vcx, |r, _, cx| r.open_highlight(&highlight, cx));
    settle(vcx);
    let nodes = tree(vcx);
    let dialog = nodes
        .values()
        .find(|n| n.role() == Role::Dialog && n.label() == Some("Highlight"));
    let description = dialog.and_then(|n| n.description());
    assert!(
        description.is_some_and(|d| d.contains("Escape") && d.contains("highlight stays")),
        "{description:?}"
    );
}

/// The colour of the dialog is stored at once: Cancel and "Save note" say that they act
/// only on the note.
#[test]
fn cancel_and_save_note_say_that_the_colour_is_kept_already() {
    let mut cx = TestAppContext::single();
    let highlight = placed(None);
    let (view, vcx) = open_with_highlights(&mut cx, two_books(), vec![highlight.clone()]);
    update_reader(&view, vcx, |r, window, cx| {
        r.open_highlight(&highlight, cx);
        r.edit_note(window, cx);
    });
    settle(vcx);
    let nodes = tree(vcx);
    for button in ["Cancel", "Save note"] {
        let description = nodes
            .values()
            .find(|n| n.role() == Role::Button && n.label() == Some(button))
            .and_then(|n| n.description());
        assert!(
            description.is_some_and(|d| d.contains("colour") && d.contains("note")),
            "{button}: {description:?}"
        );
    }
}

/// Highlight in the menu of the text gives the focus from the menu to the Highlight dialog.
/// If the menu closes before the highlight is stored, the page takes the focus in between,
/// and Orca reads the page before the dialog.
#[test]
fn highlight_in_the_menu_gives_the_focus_to_the_dialog_without_the_page_between() {
    let mut cx = TestAppContext::single();
    let mut backend = two_books();
    backend.stored_highlights = true;
    let (view, vcx) = open_with_highlights(&mut cx, backend, Vec::new());
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, 5));
        cx.notify();
    });
    let page = vcx
        .update(|window, _| window.a11y_focus())
        .expect("the focus on the page");
    press(vcx, "shift-f10");
    assert!(
        read_reader(&view, vcx, |r| r.popovers.word_menu.is_some()),
        "the menu of the word opens"
    );
    vcx.update(|window, _| window.a11y_take_focus_moves());
    update_reader(&view, vcx, |r, window, cx| {
        r.choose_menu_item(ryn_ui::reader::MenuItem::Highlight, window, cx)
    });
    settle(vcx);
    let moves = vcx.update(|window, _| window.a11y_take_focus_moves());
    let nodes = tree(vcx);
    assert!(
        !moves.contains(&page),
        "the page took the focus on the way: {moves:?}"
    );
    assert!(
        !moves
            .iter()
            .any(|id| nodes.get(id).is_some_and(|n| n.role() == Role::Document)),
        "the page took the focus on the way: {moves:?}"
    );
    assert!(focus_in_dialog(vcx, "Highlight"), "{:?}", focused(vcx));
    assert!(
        read_reader(&view, vcx, |r| r.popovers.word_menu.is_none()),
        "the menu closed"
    );
}

/// DELETE
#[test]
fn the_menu_of_a_highlight_says_its_note() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with_highlights(
        &mut cx,
        two_books(),
        vec![placed(Some("Ask about the tea"))],
    );
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, 5));
        cx.notify();
    });
    press(vcx, "shift-f10");
    let nodes = tree(vcx);
    let menu = nodes
        .values()
        .find(|n| n.role() == Role::Menu)
        .and_then(|n| n.label())
        .unwrap_or_default()
        .to_owned();
    assert!(
        menu.starts_with("Green highlight: “discouragement")
            && menu.ends_with("with the note “Ask about the tea”"),
        "{menu:?}"
    );
}

/// "No note" goes before the words of the name of the menu of a highlight: a name that ends
/// with ", no note" makes Orca say "no note menu".
#[test]
fn the_menu_of_a_highlight_without_a_note_does_not_end_with_no_note() {
    let mut cx = TestAppContext::single();
    let highlight = PlacedHighlight {
        id: "h".into(),
        start: 5,
        end: 19,
        color: HighlightColor::Green,
        note: None,
    };
    let (view, vcx) = open_with_highlights(&mut cx, two_books(), vec![highlight]);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, 5));
        cx.notify();
    });
    press(vcx, "shift-f10");
    let nodes = tree(vcx);
    let menu = nodes
        .values()
        .find(|n| n.role() == Role::Menu)
        .and_then(|n| n.label())
        .unwrap_or_default()
        .to_owned();
    assert!(
        menu.starts_with("Green highlight, no note: “discouragement") && !menu.ends_with("no note"),
        "{menu:?}"
    );
}
