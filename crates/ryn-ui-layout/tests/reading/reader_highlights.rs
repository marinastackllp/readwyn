use std::time::Duration;

use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Context, Entity, Modifiers, TestAppContext, VisualTestContext, Window};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::bookmarks::ContentsTab;
use ryn_ui::reader::{ReaderPanel, ReaderView};
use ryn_view::state::{BookTab, Screen};

#[test]
fn the_highlights_key_opens_the_tab_and_return_opens_the_highlight() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_short_highlighted(&mut cx, annotated_middlemarch(two_highlights()));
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
        Some(
            "Up and Down go from highlight to highlight. Return shows the highlight on its page, \
             with its colours, its note, Copy, and Delete."
        )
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

#[test]
fn the_tab_opens_on_the_highlight_at_the_reading_place_and_contents_opens_on_that_tab_again() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_short_highlighted(&mut cx, annotated_middlemarch(two_highlights()));
    update_reader(&view, vcx, |r, _, cx| r.go_to(0, 11000, cx));
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    assert!(
        focused(vcx).is_some_and(|(_, n)| n.starts_with("Pink highlight")),
        "{:?}",
        focused(vcx)
    );
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    assert_eq!(read_reader(&view, vcx, |r| r.panels.panel), None);
    update_reader(&view, vcx, |r, _, cx| r.toggle_contents(cx));
    assert_eq!(
        read_reader(&view, vcx, |r| r.panels.contents_tab),
        ContentsTab::Highlights
    );
    assert!(vcx.debug_bounds("highlight-row 1").is_some());
}

#[test]
fn the_empty_tab_says_how_to_make_a_highlight() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_short_highlighted(&mut cx, annotated_middlemarch(Vec::new()));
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
fn a_tab_whose_highlights_are_not_in_this_copy_says_so_and_keeps_its_buttons() {
    let two = ["kobo", "kindle"].map(|source| highlight(source, "Chapter 1"));
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(two.into());
    let details = backend.details.clone();
    let (view, vcx) = open_short_highlighted(&mut cx, backend);
    for (count, says, export) in [
        (
            2,
            "This copy does not have your 2 highlights",
            "Export 2 highlights",
        ),
        (
            1,
            "This copy does not have your highlight",
            "Export 1 highlight",
        ),
    ] {
        details.lock().unwrap()[0].annotations.truncate(count);
        update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
        settle(vcx);
        let tab = focused_node(vcx).expect("the focus");
        assert_eq!(tab.role(), Role::Tab);
        assert_eq!(tab.description(), Some(says));
        assert!(vcx.debug_bounds("highlight-none").is_none());
        assert!(vcx.debug_bounds("highlights-not-in-copy").is_some());
        assert!(find_node(vcx, Role::Button, export).is_some());
        update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    }
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    click_on(vcx, "reader-highlights-open-in-notebook");
    let screen = view.read_with(vcx, |v, _| v.state.screen);
    assert_eq!(screen, Screen::Notebook);
}

#[test]
fn a_tab_whose_highlights_did_not_load_says_so_and_tries_again() {
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(two_highlights());
    let fails = backend.book_fails.clone();
    let (view, vcx) = open_short_highlighted(&mut cx, backend);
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
    let (view, vcx) = open_short_highlighted(&mut cx, annotated_middlemarch(Vec::new()));
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    assert!(vcx.debug_bounds("highlight-none").is_some());
    update_reader(&view, vcx, |r, _, cx| {
        r.select(5..19, cx);
        r.pick_color(HighlightColor::Green, cx);
    });
    assert_eq!(read_reader(&view, vcx, |r| r.highlight_rows().len()), 1);
    assert!(vcx.debug_bounds("reader-highlights-export").is_some());
}

#[test]
fn a_row_shows_the_highlight_where_this_file_has_it() {
    const PLACED: u32 = 4000;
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
        let chapter = chapter(PROSE, PARAGRAPHS, vec![placed]);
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

#[test]
fn the_arrow_keys_and_home_and_end_go_from_tab_to_tab_of_the_contents() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_short_highlighted(&mut cx, annotated_middlemarch(two_highlights()));
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    assert!(
        key_to(vcx, "shift-tab", "Highlights", 4),
        "Shift+Tab goes from the rows to the tabs"
    );
    assert_eq!(focused(vcx).map(|(r, _)| r), Some(Role::Tab));
    for (key, tab, name) in [
        ("left", ContentsTab::Bookmarks, "Bookmarks"),
        ("right", ContentsTab::Highlights, "Highlights"),
        ("right", ContentsTab::Contents, "Contents"),
        ("end", ContentsTab::Highlights, "Highlights"),
        ("home", ContentsTab::Contents, "Contents"),
    ] {
        press(vcx, key);
        assert_eq!(
            read_reader(&view, vcx, |r| r.panels.contents_tab),
            tab,
            "{key}"
        );
        assert!(
            focused(vcx).is_some_and(|(r, n)| r == Role::Tab && n.starts_with(name)),
            "{key}: {:?}",
            focused(vcx)
        );
    }
}

#[test]
fn export_of_the_tab_opens_the_menu_of_the_formats() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_short_highlighted(&mut cx, annotated_middlemarch(two_highlights()));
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
    let (view, vcx) = open_short_highlighted(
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

#[test]
fn open_in_notebook_of_the_tab_shows_the_book_in_the_notebook() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_short_highlighted(&mut cx, annotated_middlemarch(two_highlights()));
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
    let (view, vcx) = open_short_with_highlights(&mut cx, two_books(), vec![highlight.clone()]);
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
    let chapter = chapter(PROSE, 10, vec![placed.clone()]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader_a11y(&mut cx, two_books(), book, chapter, 1280., 800.);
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
    assert_eq!(seen, ["Yellow"]);
}

#[test]
fn a_new_highlight_and_a_saved_note_are_said() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 10, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = two_books();
    backend.stored_highlights = true;
    let (view, vcx) = open_reader_a11y(&mut cx, backend, book, chapter, 1280., 800.);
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
    let chapter = chapter(PROSE, 10, vec![placed.clone()]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = two_books();
    backend.stored_highlights = true;
    let (view, vcx) = open_reader_a11y(&mut cx, backend, book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, 5));
        cx.notify();
    });
    press(vcx, "shift-f10");
    let nodes = tree(vcx);
    let menu = nodes.values().find(|n| n.role() == Role::Menu);
    let label = menu.and_then(|n| n.label()).unwrap_or_default().to_owned();
    assert!(
        label.starts_with("Yellow highlight, no note: “discouragement")
            && !label.ends_with("no note"),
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

#[test]
fn a_click_in_the_margin_beside_a_highlight_turns_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_short_with_highlights(&mut cx, middlemarch(), Vec::new());
    let (between_words, margin) = update_reader(&view, vcx, |r, _, cx| {
        let page = r.layout(0).expect("a layout").pages[1].clone();
        let (first, line, last) = (&page.lines[0], &page.lines[1], &page.lines[2]);
        r.model.pages.add_highlight(
            0,
            PlacedHighlight {
                start: first.fragments[0].start,
                end: last.fragments.last().expect("a word").end(),
                ..placed(None)
            },
        );
        cx.notify();
        let (left, top) = r.text_origin(1280., 1).expect("the right page");
        let y = top + line.top + line.height / 2.;
        let gap = line
            .fragments
            .windows(2)
            .map(|pair| (pair[0].x + pair[0].width, pair[1].x))
            .find(|(end, start)| start - end > 2.)
            .expect("a space between two words");
        let width = r.geometry().expect("the geometry").text_width();
        (
            gpui::point(gpui::px(left + (gap.0 + gap.1) / 2.), gpui::px(y)),
            gpui::point(gpui::px(left + width + 20.), gpui::px(y)),
        )
    });
    let shown = |vcx: &mut _| {
        read_reader(&view, vcx, |r| {
            (
                r.model.place.spread.page,
                r.model.marks.popover.as_ref().map(|p| p.id.clone()),
            )
        })
    };
    vcx.simulate_click(between_words, Modifiers::none());
    settle(vcx);
    assert_eq!(shown(vcx), (0, Some("h".to_owned())));
    press(vcx, "escape");
    vcx.simulate_click(margin, Modifiers::none());
    settle(vcx);
    assert_eq!(shown(vcx), (2, None));
}

#[test]
fn a_failed_change_of_the_colour_can_be_made_again_in_the_same_popover() {
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(two_highlights());
    let (details, fails) = (backend.details.clone(), backend.update_fails.clone());
    let (view, vcx) = open_short_highlighted(&mut cx, backend);
    let tea = read_reader(&view, vcx, |r| {
        r.model.pages.placed_highlight(0, "tea").cloned()
    })
    .expect("the highlight");
    let colour = |vcx: &mut _| {
        read_reader(&view, vcx, |r| {
            r.model.marks.popover.as_ref().map(|p| p.color)
        })
    };
    update_reader(&view, vcx, |r, _, cx| r.open_highlight(&tea, cx));
    *fails.lock().unwrap() = true;
    update_reader(&view, vcx, |r, _, cx| {
        r.pick_color(HighlightColor::Pink, cx);
        r.pick_color(HighlightColor::Green, cx);
    });
    assert_eq!(colour(vcx), Some(HighlightColor::Yellow));
    assert_eq!(
        names_of_role(vcx, Role::Alert),
        ["The colour of the highlight was not saved. The other computer is offline."]
    );
    *fails.lock().unwrap() = false;
    update_reader(&view, vcx, |r, _, cx| {
        r.pick_color(HighlightColor::Green, cx)
    });
    assert_eq!(colour(vcx), Some(HighlightColor::Green));
    let stored = details.lock().unwrap()[0].annotations[0].color;
    assert_eq!(stored, HighlightColor::Green);
}

#[test]
fn the_popover_of_a_new_highlight_stays_closed_over_what_opened_before_its_store_answered() {
    let ways: [(&str, Act); 4] = [
        ("the menu of another highlight", |r, _, cx| {
            r.open_word_menu_at(210, (300., 300.), cx)
        }),
        ("a footnote", |r, _, cx| {
            let link = LinkTarget {
                chapter: 0,
                offset: 0,
                footnote: Some("The note.".into()),
                web: None,
                ..LinkTarget::default()
            };
            r.follow_link(&link, cx)
        }),
        ("the Text panel", |r, _, cx| {
            r.toggle_panel(ReaderPanel::Settings, cx)
        }),
        ("the find bar", |r, window, cx| r.open_find(window, cx)),
    ];
    let mut beside = Vec::new();
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(two_highlights());
    let made = backend.new_highlights.clone();
    let (view, vcx) = open_short_highlighted(&mut cx, backend);
    for (count, (way, open)) in (1..).zip(ways) {
        update_reader(&view, vcx, |r, window, cx| {
            if r.panels.panel.is_some() {
                r.toggle_panel(ReaderPanel::Settings, cx);
            }
            let start = 20 * count as u32;
            r.select(start..start + 14, cx);
            r.pick_color(HighlightColor::Green, cx);
            open(r, window, cx);
        });
        assert_eq!(made.lock().unwrap().len(), count, "{way}");
        read_reader(&view, vcx, |r| {
            let other = r.popovers.word_menu.is_some()
                || r.popovers.footnote.is_some()
                || r.panels.panel.is_some()
                || r.model.find.is_some();
            assert!(other, "{way} stays open");
            if r.model.marks.popover.is_some() {
                beside.push(way);
            }
        });
    }
    assert!(beside.is_empty(), "the popover opened beside {beside:?}");
}

fn placed(note: Option<&str>) -> PlacedHighlight {
    PlacedHighlight {
        id: "h".into(),
        start: 5,
        end: 19,
        color: HighlightColor::Green,
        note: note.map(str::to_owned),
    }
}

#[test]
fn the_highlight_dialog_says_that_escape_keeps_the_highlight() {
    let mut cx = TestAppContext::single();
    let highlight = placed(None);
    let (view, vcx) = open_short_with_highlights(&mut cx, two_books(), vec![highlight.clone()]);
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

#[test]
fn cancel_and_save_note_say_that_the_colour_is_kept_already() {
    let mut cx = TestAppContext::single();
    let highlight = placed(None);
    let (view, vcx) = open_short_with_highlights(&mut cx, two_books(), vec![highlight.clone()]);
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

#[test]
fn highlight_in_the_menu_gives_the_focus_to_the_dialog_without_the_page_between() {
    let mut cx = TestAppContext::single();
    let mut backend = two_books();
    backend.stored_highlights = true;
    let (view, vcx) = open_short_with_highlights(&mut cx, backend, Vec::new());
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

#[test]
fn the_menu_of_a_highlight_says_its_note() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_short_with_highlights(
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

type Act = fn(&mut ReaderView, &mut Window, &mut Context<ReaderView>);

const STORES: [(&str, Act, &str); 3] = [
    (
        "a new highlight",
        |r, _, cx| {
            r.select(100..120, cx);
            r.pick_color(HighlightColor::Green, cx);
        },
        "The highlight was not saved. The other computer is offline.",
    ),
    (
        "a new highlight for a note",
        |r, window, cx| {
            r.select(100..120, cx);
            r.edit_note(window, cx);
        },
        "The highlight was not saved. The other computer is offline.",
    ),
    (
        "a new colour",
        |r, _, cx| {
            let highlight = r.model.pages.chapters[&0].highlights[0].clone();
            r.open_highlight(&highlight, cx);
            r.pick_color(HighlightColor::Green, cx);
        },
        "The colour of the highlight was not saved. The other computer is offline.",
    ),
];

type Shown = (&'static str, Option<String>, bool);

fn store_and_close_before_the_reply(fails: bool) -> [Shown; 3] {
    let mut cx = TestAppContext::single();
    let mut backend = annotated_middlemarch(two_highlights());
    backend.places_details = true;
    *backend.create_fails.lock().unwrap() = fails;
    *backend.update_fails.lock().unwrap() = fails;
    let details = backend.details.clone();
    let stored = || details.lock().unwrap()[0].annotations.clone();
    let (view, vcx) = open_short_highlighted(&mut cx, backend);
    STORES.map(|(what, store, _)| {
        let before = stored();
        if view.read_with(vcx, |v, _| v.reader.is_none()) {
            update(&view, vcx, |v, window, cx| v.open_reader(window, cx));
        }
        update_reader(&view, vcx, |r, window, cx| {
            store(r, window, cx);
            r.close_book(cx);
        });
        vcx.executor().advance_clock(Duration::from_secs(20));
        settle(vcx);
        assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
        let alert = find_node(vcx, Role::Alert, "").and_then(|n| n.label().map(str::to_owned));
        if alert.is_some() {
            click_on(vcx, "toast-dismiss");
        }
        (what, alert, stored() != before)
    })
}

#[test]
fn a_highlight_whose_store_fails_after_the_book_closed_says_so_in_the_window() {
    let expected = STORES.map(|(what, _, message)| (what, Some(message.to_owned()), false));
    assert_eq!(store_and_close_before_the_reply(true), expected);
}

#[test]
fn a_highlight_that_is_stored_after_the_book_closed_shows_no_message() {
    let expected = STORES.map(|(what, _, _)| (what, None, true));
    assert_eq!(store_and_close_before_the_reply(false), expected);
}

type Listed = Vec<(HighlightColor, Option<String>)>;

fn first_bar(r: &mut ReaderView, cx: &mut Context<ReaderView>) {
    let highlight = r.model.pages.chapters[&0].highlights[0].clone();
    r.open_highlight(&highlight, cx);
}

const DELETE: Act = |r, _, cx| {
    first_bar(r, cx);
    r.delete_highlight(cx);
};

const TYPE_NOTE: Act = |r, window, cx| {
    first_bar(r, cx);
    r.edit_note(window, cx);
    r.set_note_text("Read it again.", cx);
};

const SAVE_NOTE: Act = |r, window, cx| {
    TYPE_NOTE(r, window, cx);
    r.save_note(cx);
};

/// What the user does before the slow store, the change with the slow store, and the list after it.
type Change = (Option<Act>, Act, Listed);

fn noted() -> Listed {
    vec![
        (HighlightColor::Yellow, Some("Read it again.".to_owned())),
        (HighlightColor::Pink, None),
    ]
}

fn new_highlight() -> Change {
    use HighlightColor::{Green, Pink, Yellow};
    let listed = vec![(Yellow, None), (Pink, None), (Green, None)];
    (None, STORES[0].1, listed)
}

fn new_colour() -> Change {
    use HighlightColor::{Green, Pink};
    (None, STORES[2].1, vec![(Green, None), (Pink, None)])
}

fn saved_note() -> Change {
    (None, SAVE_NOTE, noted())
}

fn typed_note() -> Change {
    (None, TYPE_NOTE, noted())
}

fn delete() -> Change {
    (None, DELETE, vec![(HighlightColor::Pink, None)])
}

fn undo() -> Change {
    use HighlightColor::{Pink, Yellow};
    let undo: Act = |r, _, cx| r.undo_delete(cx);
    (Some(DELETE), undo, vec![(Pink, None), (Yellow, None)])
}

type Place = fn(&Entity<LibraryWindow>, &mut VisualTestContext);

/// `place` is where the window is below the reader.
fn assert_the_list_has_the_late_change(place: Place, (before, change, expected): Change) {
    let mut cx = TestAppContext::single();
    let mut other = detail(row(2, "Emma", &["Jane Austen"]));
    other.row.highlights = 1;
    other.annotations = vec![anchored("emma", 5, 19, HighlightColor::Blue)];
    let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
    book.row.highlights = 2;
    book.annotations = two_highlights();
    let mut backend = Fake::new(vec![book, other]);
    backend.stored_highlights = true;
    let slow = [
        backend.slow_highlight.clone(),
        backend.slow_delete.clone(),
        backend.slow_restore.clone(),
    ];
    let (view, vcx) = open_short_highlighted(&mut cx, backend);
    place(&view, vcx);
    if let Some(before) = before {
        update_reader(&view, vcx, before);
    }
    for slow in slow {
        *slow.lock().unwrap() = Some(vcx.executor());
    }
    update_reader(&view, vcx, |r, window, cx| {
        change(r, window, cx);
        r.close_book(cx);
    });
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
    update(&view, vcx, |v, window, cx| {
        if v.state.screen == Screen::Book && v.state.book.book_tab != BookTab::Highlights {
            v.set_book_tab(BookTab::Highlights, window, cx);
        }
    });
    let listed: Listed = view.read_with(vcx, |v, _| {
        let shown = v.state.shown_highlights().expect("the highlights show");
        assert_eq!(shown.book, BookId(1));
        let listed = shown.annotations.iter();
        listed.map(|a| (a.color, a.note.clone())).collect()
    });
    assert_eq!(listed, expected);
}

const OPEN_TAB: Place = |view, vcx| {
    update(view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Highlights, window, cx)
    });
};

#[test]
fn the_open_highlights_tab_shows_a_new_highlight_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(OPEN_TAB, new_highlight());
}

#[test]
fn the_open_highlights_tab_shows_a_new_colour_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(OPEN_TAB, new_colour());
}

#[test]
fn the_open_highlights_tab_shows_a_saved_note_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(OPEN_TAB, saved_note());
}

#[test]
fn the_open_highlights_tab_shows_a_typed_note_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(OPEN_TAB, typed_note());
}

#[test]
fn the_open_highlights_tab_shows_a_delete_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(OPEN_TAB, delete());
}

#[test]
fn the_open_highlights_tab_shows_an_undo_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(OPEN_TAB, undo());
}

const NOTEBOOK: Place = |view, vcx| {
    update(view, vcx, |v, window, cx| {
        v.open_in_notebook(BookId(1), window, cx)
    });
};

#[test]
fn the_notebook_shows_a_new_highlight_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(NOTEBOOK, new_highlight());
}

#[test]
fn the_notebook_shows_a_new_colour_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(NOTEBOOK, new_colour());
}

#[test]
fn the_notebook_shows_a_saved_note_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(NOTEBOOK, saved_note());
}

#[test]
fn the_notebook_shows_a_typed_note_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(NOTEBOOK, typed_note());
}

#[test]
fn the_notebook_shows_a_delete_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(NOTEBOOK, delete());
}

#[test]
fn the_notebook_shows_an_undo_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(NOTEBOOK, undo());
}

const LATER_TAB: Place = |view, vcx| {
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.screen, Screen::Book);
        assert_eq!(v.state.book.book_tab, BookTab::Overview);
        assert!(v.state.book.highlights.is_none(), "the list never opened");
    });
};

#[test]
fn a_highlights_tab_that_opens_later_shows_a_new_highlight_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(LATER_TAB, new_highlight());
}

#[test]
fn a_highlights_tab_that_opens_later_shows_a_new_colour_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(LATER_TAB, new_colour());
}

#[test]
fn a_highlights_tab_that_opens_later_shows_a_saved_note_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(LATER_TAB, saved_note());
}

#[test]
fn a_highlights_tab_that_opens_later_shows_a_typed_note_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(LATER_TAB, typed_note());
}

#[test]
fn a_highlights_tab_that_opens_later_shows_a_delete_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(LATER_TAB, delete());
}

#[test]
fn a_highlights_tab_that_opens_later_shows_an_undo_that_is_stored_after_the_book_closed() {
    assert_the_list_has_the_late_change(LATER_TAB, undo());
}

const AFTER_ANOTHER_BOOK: Place = |view, vcx| {
    update(view, vcx, |v, window, cx| {
        v.open_in_notebook(BookId(2), window, cx)
    });
    update(view, vcx, |v, _, cx| {
        v.go(Screen::Book, cx);
        assert_eq!(v.state.book.selected, Some(BookId(1)));
        assert_eq!(v.state.book.highlights_book(), Some(BookId(2)));
    });
};

#[test]
fn a_new_highlight_shows_late_also_if_the_list_of_another_book_was_open_last() {
    assert_the_list_has_the_late_change(AFTER_ANOTHER_BOOK, new_highlight());
}

#[test]
fn a_new_colour_shows_late_also_if_the_list_of_another_book_was_open_last() {
    assert_the_list_has_the_late_change(AFTER_ANOTHER_BOOK, new_colour());
}

#[test]
fn a_saved_note_shows_late_also_if_the_list_of_another_book_was_open_last() {
    assert_the_list_has_the_late_change(AFTER_ANOTHER_BOOK, saved_note());
}

#[test]
fn a_typed_note_shows_late_also_if_the_list_of_another_book_was_open_last() {
    assert_the_list_has_the_late_change(AFTER_ANOTHER_BOOK, typed_note());
}

#[test]
fn a_delete_shows_late_also_if_the_list_of_another_book_was_open_last() {
    assert_the_list_has_the_late_change(AFTER_ANOTHER_BOOK, delete());
}

#[test]
fn an_undo_shows_late_also_if_the_list_of_another_book_was_open_last() {
    assert_the_list_has_the_late_change(AFTER_ANOTHER_BOOK, undo());
}

#[test]
fn a_reader_that_opens_the_book_again_shows_a_new_highlight_that_is_stored_after_it_opened() {
    assert_the_reopened_page_has_the_late_change(new_highlight());
}

#[test]
fn a_reader_that_opens_the_book_again_shows_a_new_colour_that_is_stored_after_it_opened() {
    assert_the_reopened_page_has_the_late_change(new_colour());
}

#[test]
fn a_reader_that_opens_the_book_again_shows_a_saved_note_that_is_stored_after_it_opened() {
    assert_the_reopened_page_has_the_late_change(saved_note());
}

#[test]
fn a_reader_that_opens_the_book_again_shows_a_typed_note_that_is_stored_after_it_opened() {
    assert_the_reopened_page_has_the_late_change(typed_note());
}

#[test]
fn a_reader_that_opens_the_book_again_shows_a_delete_that_is_stored_after_it_opened() {
    assert_the_reopened_page_has_the_late_change(delete());
}

#[test]
fn a_reader_that_opens_the_book_again_shows_an_undo_that_is_stored_after_it_opened() {
    assert_the_reopened_page_has_the_late_change(undo());
}

fn assert_the_reopened_page_has_the_late_change((before, change, mut expected): Change) {
    let mut cx = TestAppContext::single();
    let mut backend = annotated_middlemarch(two_highlights());
    backend.places_details = true;
    let slow = [
        backend.slow_highlight.clone(),
        backend.slow_delete.clone(),
        backend.slow_restore.clone(),
    ];
    let (view, vcx) = open_short_highlighted(&mut cx, backend);
    if let Some(before) = before {
        update_reader(&view, vcx, before);
    }
    for slow in slow {
        *slow.lock().unwrap() = Some(vcx.executor());
    }
    // Without a `settle` between the close and the open: the store runs all other work first.
    view.update_in(vcx, |v, window, cx| {
        let reader = v.reader.clone().expect("the reader is open");
        reader.update(cx, |r, cx| {
            change(r, window, cx);
            r.close_book(cx);
        });
    });
    view.update_in(vcx, |v, window, cx| v.open_reader(window, cx));
    settle(vcx);
    let mut drawn: Listed = read_reader(&view, vcx, |r| {
        let drawn = r.model.pages.chapters[&0].highlights.iter();
        drawn.map(|h| (h.color, h.note.clone())).collect()
    });
    drawn.sort_by_key(|(color, _)| *color as usize);
    expected.sort_by_key(|(color, _)| *color as usize);
    assert_eq!(drawn, expected);
}
