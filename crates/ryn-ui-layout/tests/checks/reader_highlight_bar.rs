use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::{ReaderPanel, ReaderView};

fn right_page_text() -> std::ops::Range<u32> {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlighted(&mut cx, annotated_middlemarch(vec![]));
    assert_eq!(read_reader(&view, vcx, |r| r.pages_per_spread()), 2);
    let end = read_reader(&view, vcx, |r| r.layout(0).expect("a layout").pages[1].end);
    end - 60..end - 20
}

fn open_spread(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let right = right_page_text();
    open_highlighted(
        cx,
        annotated_middlemarch(vec![
            anchored("left", 5, 19, HighlightColor::Yellow),
            anchored("right", right.start, right.end, HighlightColor::Pink),
        ]),
    )
}

fn open_bar(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, id: &str) {
    let highlight = read_reader(view, vcx, |r| {
        r.model.pages.placed_highlight(0, id).cloned()
    })
    .expect("the highlight");
    update_reader(view, vcx, |r, _, cx| r.open_highlight(&highlight, cx));
    assert!(bar_drawn(vcx));
}

fn bar_drawn(vcx: &mut VisualTestContext) -> bool {
    find_node(vcx, Role::Dialog, "Highlight").is_some()
}

fn selection_bar(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    let open = read_reader(view, vcx, |r| r.popovers.selection_open);
    assert_eq!(open, find_node(vcx, Role::RadioGroup, "").is_some());
    open
}

fn bar(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    settle(vcx);
    let open = read_reader(view, vcx, |r| {
        r.model.marks.popover.as_ref().map(|p| p.id.clone())
    });
    assert_eq!(open.is_some(), bar_drawn(vcx));
    open
}

type Step = fn(&mut ReaderView, &mut gpui::Window, &mut gpui::Context<ReaderView>);

#[test]
fn a_panel_that_opens_closes_the_bar() {
    let ways: [(&str, Step); 3] = [
        ("Highlights", |r, _, cx| r.toggle_highlights(cx)),
        ("Contents", |r, _, cx| r.toggle_contents(cx)),
        ("Text", |r, _, cx| r.toggle_panel(ReaderPanel::Settings, cx)),
    ];
    for (panel, open) in ways {
        for id in ["left", "right"] {
            let mut cx = TestAppContext::single();
            let (view, vcx) = open_spread(&mut cx);
            open_bar(&view, vcx, id);
            update_reader(&view, vcx, open);
            assert!(read_reader(&view, vcx, |r| r.panels.panel.is_some()));
            assert_eq!(bar(&view, vcx), None, "{panel} over {id}");
        }
    }
}

#[test]
fn the_highlights_key_over_the_bar_gives_the_focus_to_the_panel() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_spread(&mut cx);
    open_bar(&view, vcx, "right");
    vcx.simulate_keystrokes(&shortcut(ryn_ui::reader::contents::SHOW_HIGHLIGHTS_KEY));
    settle(vcx);
    assert_eq!(bar(&view, vcx), None);
    assert!(
        focused(vcx).is_some_and(
            |(role, name)| role == Role::Button && name.starts_with("Yellow highlight")
        ),
        "{:?}",
        focused(vcx)
    );
}

#[test]
fn a_panel_that_opens_closes_the_bar_of_a_selection() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_spread(&mut cx);
    let right = right_page_text();
    update_reader(&view, vcx, |r, _, cx| r.select(right, cx));
    assert!(selection_bar(&view, vcx));
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    settle(vcx);
    assert!(!selection_bar(&view, vcx));
}

#[test]
fn escape_closes_what_opened_over_the_page_before_the_docked_contents() {
    type Open = fn(&Entity<LibraryWindow>, &mut VisualTestContext);
    let ways: [(&str, Open); 3] = [
        ("selection", |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.select(5..19, cx))
        }),
        ("selection with the keys", |_, vcx| {
            press(vcx, "shift-right")
        }),
        ("highlight", |view, vcx| open_bar(view, vcx, "left")),
    ];
    for (way, open) in ways {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_spread(&mut cx);
        update_reader(&view, vcx, |r, _, cx| r.toggle_contents(cx));
        lay_out(&view, vcx);
        open(&view, vcx);
        let shown = |r: &ReaderView| {
            (
                r.model.marks.selection.is_some() || r.model.marks.popover.is_some(),
                r.panels.panel,
            )
        };
        let contents = Some(ReaderPanel::Contents);
        assert_eq!(read_reader(&view, vcx, shown), (true, contents), "{way}");
        press(vcx, "escape");
        assert_eq!(read_reader(&view, vcx, shown), (false, contents), "{way}");
        assert!(!selection_bar(&view, vcx), "{way}");
        press(vcx, "escape");
        assert_eq!(read_reader(&view, vcx, shown), (false, None), "{way}");
    }
}

#[test]
fn escape_closes_a_panel_that_opened_after_a_selection_with_the_keys() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_spread(&mut cx);
    press(vcx, "shift-right");
    assert!(read_reader(&view, vcx, |r| r
        .model
        .marks
        .selection
        .is_some()));
    update_reader(&view, vcx, |r, _, cx| r.toggle_contents(cx));
    press(vcx, "escape");
    assert_eq!(read_reader(&view, vcx, |r| r.panels.panel), None);
}

#[test]
fn the_bar_goes_with_the_page_of_its_highlight() {
    let ways: [(&str, Step); 6] = [
        ("one page", |r, _, cx| {
            let settings = ReaderSettings {
                always_one_page: true,
                ..r.model.doc.settings
            };
            r.set_settings(settings, cx)
        }),
        ("text size", |r, _, cx| {
            let settings = ReaderSettings {
                font_size: Some(
                    r.model
                        .doc
                        .settings
                        .font_size
                        .unwrap_or(ReaderSettings::DEFAULT_FONT_SIZE)
                        + 6.0,
                ),
                ..r.model.doc.settings
            };
            r.set_settings(settings, cx)
        }),
        ("page turn", |r, _, cx| r.next_page(cx)),
        ("jump", |r, _, cx| r.go_to(0, 11000, cx)),
        ("find", |r, _, cx| {
            r.start_find("keen", Some((0, 11000)), true, cx)
        }),
        ("scroll", |r, _, cx| {
            let settings = ReaderSettings {
                view: ReadingView::Scroll,
                ..r.model.doc.settings
            };
            r.set_settings(settings, cx)
        }),
    ];
    for (way, change) in ways {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_spread(&mut cx);
        open_bar(&view, vcx, "right");
        update_reader(&view, vcx, change);
        lay_out(&view, vcx);
        assert_eq!(bar(&view, vcx), None, "{way}");
    }
}

#[test]
fn a_resize_keeps_the_bar_only_with_its_highlight() {
    for (id, stays) in [("left", true), ("right", false)] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_spread(&mut cx);
        open_bar(&view, vcx, id);
        vcx.simulate_resize(size(px(900.), px(700.)));
        settle(vcx);
        lay_out(&view, vcx);
        assert_eq!(read_reader(&view, vcx, |r| r.pages_per_spread()), 1);
        assert_eq!(bar(&view, vcx).is_some(), stays, "{id}");
    }
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_spread(&mut cx);
    let right = right_page_text();
    update_reader(&view, vcx, |r, _, cx| r.select(right, cx));
    vcx.simulate_resize(size(px(900.), px(700.)));
    settle(vcx);
    lay_out(&view, vcx);
    settle(vcx);
    assert!(!selection_bar(&view, vcx));
}

#[test]
fn full_screen_keeps_the_bar_only_with_its_highlight() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_spread(&mut cx);
    open_bar(&view, vcx, "right");
    vcx.update(|window, _| window.toggle_fullscreen());
    settle(vcx);
    lay_out(&view, vcx);
    let open = bar(&view, vcx).is_some();
    let shown = read_reader(&view, vcx, |r| {
        let end = r.model.place.spread.page + r.pages_per_spread();
        let right = r.model.pages.placed_highlight(0, "right").expect("it");
        r.layout(0).expect("a layout").pages[..end]
            .last()
            .is_some_and(|page| right.start < page.end)
    });
    assert!(shown, "the larger pages hold the highlight");
    assert!(open);
    vcx.update(|window, _| window.toggle_fullscreen());
    settle(vcx);
    lay_out(&view, vcx);
    assert_eq!(bar(&view, vcx).as_deref(), Some("right"));
}

#[test]
fn a_note_that_the_user_writes_is_kept_when_its_bar_goes() {
    let right = right_page_text();
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(vec![anchored(
        "right",
        right.start,
        right.end,
        HighlightColor::Pink,
    )]);
    let details = backend.details.clone();
    let (view, vcx) = open_highlighted(&mut cx, backend);
    open_bar(&view, vcx, "right");
    update_reader(&view, vcx, |r, window, cx| {
        r.edit_note(window, cx);
        r.set_note_text("Read this again", cx);
    });
    vcx.simulate_resize(size(px(900.), px(700.)));
    settle(vcx);
    lay_out(&view, vcx);
    assert_eq!(bar(&view, vcx), None);
    let note = details.lock().unwrap()[0].annotations[0].note.clone();
    assert_eq!(note.as_deref(), Some("Read this again"));

    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlighted(&mut cx, annotated_middlemarch(vec![]));
    update_reader(&view, vcx, |r, window, cx| {
        r.select(5..19, cx);
        r.edit_note(window, cx);
    });
    update_reader(&view, vcx, |r, _, cx| r.toggle_contents(cx));
    assert_eq!(bar(&view, vcx), None);
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.pages.chapters[&0].highlights.len()),
        1,
        "the highlight stays"
    );
}

fn type_a_note(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, new: bool, text: &str) {
    if new {
        update_reader(view, vcx, |r, _, cx| r.select(5..19, cx));
    } else {
        open_bar(view, vcx, "left");
    }
    update_reader(view, vcx, |r, window, cx| r.edit_note(window, cx));
    update_reader(view, vcx, |r, _, cx| r.set_note_text(text, cx));
}

fn open_another_file(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        v.open_book_files(vec!["/Downloads/Frankenstein.epub".into()], cx)
    });
    settle(vcx);
    assert!(read_reader(view, vcx, |r| r.model.doc.file.is_some()));
}

fn another_file() -> ApiResult<FileOpening> {
    let book = reader_book("Frankenstein", &chapter(PROSE, 40, vec![]), 1);
    Ok(FileOpening::Outside(Box::new(OpenFile {
        id: FileId(9),
        copy: "/cache/opened-files/9/Frankenstein.epub".into(),
        content: FileContent::Book(book),
    })))
}

#[test]
fn only_cancel_and_escape_drop_a_typed_note() {
    type Way = fn(&Entity<LibraryWindow>, &mut VisualTestContext);
    let ways: [(&str, bool, Way); 16] = [
        ("press beside", true, |_, vcx| {
            let spread = bounds(vcx, "reader-spread");
            let at = gpui::point(spread.right() - px(4.), spread.bottom() - px(4.));
            vcx.simulate_click(at, gpui::Modifiers::none());
        }),
        ("right-click beside", true, |_, vcx| {
            let spread = bounds(vcx, "reader-spread");
            let at = gpui::point(spread.right() - px(4.), spread.bottom() - px(4.));
            vcx.simulate_mouse_down(at, gpui::MouseButton::Right, gpui::Modifiers::none());
        }),
        ("button of the next page", true, |_, vcx| {
            click_on(vcx, "reader-next")
        }),
        ("page turn", true, |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.next_page(cx))
        }),
        ("jump", true, |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.go_to(0, 11000, cx))
        }),
        ("find", true, |view, vcx| {
            update_reader(view, vcx, |r, window, cx| r.open_find(window, cx))
        }),
        ("back button", true, |_, vcx| click_on(vcx, "reader-close")),
        ("Go > Back", true, |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.back(cx))
        }),
        ("Close the Book of the menu", true, |_, vcx| {
            vcx.dispatch_action(ryn_ui::reader::CloseReader)
        }),
        ("Edit Details", true, |view, vcx| {
            press(vcx, &shortcut("cmd-e"));
            assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
        }),
        ("Open in Notebook", true, |view, vcx| {
            vcx.dispatch_action(ryn_ui::reader::contents::OpenInNotebook);
            assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
        }),
        ("dropped files", true, |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.drag_files(vec!["/Downloads/Emma.epub".into()], cx)
            });
            settle(vcx);
            update(view, vcx, |v, window, cx| v.drop_files(window, cx));
            assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
        }),
        ("another file", true, open_another_file),
        ("close of the book", true, |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.close_book(cx))
        }),
        ("Cancel", false, |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.cancel_note(cx))
        }),
        ("Escape", false, |_, vcx| press(vcx, "escape")),
    ];
    let mut faults = Vec::new();
    for (way, keeps, end) in ways {
        for new in [false, true] {
            let mut cx = TestAppContext::single();
            let backend = annotated_middlemarch(if new {
                vec![]
            } else {
                vec![anchored("left", 5, 19, HighlightColor::Yellow)]
            });
            *backend.opening.lock().unwrap() = Some(another_file());
            let details = backend.details.clone();
            let (view, vcx) = open_highlighted(&mut cx, backend);
            type_a_note(&view, vcx, new, "Read this again");
            assert!(bar_drawn(vcx), "{way}, new: {new}");
            end(&view, vcx);
            settle(vcx);
            let editing = view.read_with(vcx, |v, cx| {
                let popover = |r: &Entity<ReaderView>| r.read(cx).model.marks.popover.clone();
                v.reader
                    .as_ref()
                    .and_then(popover)
                    .is_some_and(|p| p.editing)
            });
            assert!(!editing, "{way}, new: {new}: the editor closes");
            let notes: Vec<_> = details.lock().unwrap()[0]
                .annotations
                .iter()
                .map(|a| a.note.clone())
                .collect();
            let expected = match (keeps, new) {
                (true, _) => vec![Some("Read this again".to_owned())],
                (false, false) => vec![None],
                (false, true) => vec![],
            };
            if notes != expected {
                faults.push(format!("{way}, new: {new}: {notes:?}"));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn the_end_of_the_app_stores_the_typed_note() {
    let mut faults = Vec::new();
    for quit in [true, false] {
        for (new, escape) in [(false, false), (true, false), (false, true)] {
            let mut cx = TestAppContext::single();
            let backend = annotated_middlemarch(if new {
                vec![]
            } else {
                vec![anchored("left", 5, 19, HighlightColor::Yellow)]
            });
            let details = backend.details.clone();
            let (view, vcx) = open_highlighted(&mut cx, backend);
            type_a_note(&view, vcx, new, "Read this again");
            if escape {
                press(vcx, "escape");
            }
            drop(view);
            if quit {
                // The app context, not `vcx`: the quit frees the test context of the window.
                cx.quit();
            } else {
                vcx.update(|window, _| window.remove_window());
                vcx.run_until_parked();
            }
            let notes: Vec<_> = details.lock().unwrap()[0]
                .annotations
                .iter()
                .map(|a| a.note.clone())
                .collect();
            let expected = (!escape).then(|| "Read this again".to_owned());
            if notes != [expected] {
                faults.push(format!(
                    "quit: {quit}, new: {new}, escape: {escape}: {notes:?}"
                ));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn the_notebook_that_opens_over_the_note_editor_shows_the_typed_note() {
    let mut cx = TestAppContext::single();
    let highlight = anchored("left", 5, 19, HighlightColor::Yellow);
    let (view, vcx) = open_highlighted(&mut cx, annotated_middlemarch(vec![highlight]));
    type_a_note(&view, vcx, false, "Read this again");
    vcx.dispatch_action(ryn_ui::reader::contents::OpenInNotebook);
    settle(vcx);
    let note = view.read_with(vcx, |v, _| {
        let detail = v.state.notebook.detail.as_ref().expect("the book");
        detail.annotations[0].note.clone()
    });
    assert_eq!(note.as_deref(), Some("Read this again"));
}

#[test]
fn a_press_beside_the_controls_of_the_bars_and_the_contents_ends_the_selection() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_spread(&mut cx);
    update_reader(&view, vcx, |r, _, cx| r.toggle_contents(cx));
    lay_out(&view, vcx);
    let bar = bounds(vcx, "reader-chapter");
    let panel = bounds(vcx, "reader-panel");
    let places = [
        ("the chapter title", bar.center()),
        (
            "the empty top bar",
            gpui::point(bar.right() + px(12.), bar.center().y),
        ),
        ("the percent", bounds(vcx, "reader-percent").center()),
        ("the time left", bounds(vcx, "reader-time-left").center()),
        (
            "the empty end of the contents",
            gpui::point(panel.center().x, panel.bottom() - px(12.)),
        ),
    ];
    type Open = fn(&Entity<LibraryWindow>, &mut VisualTestContext);
    let ways: [(&str, Open); 2] = [
        ("selection", |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.select(5..19, cx))
        }),
        ("highlight", |view, vcx| open_bar(view, vcx, "left")),
    ];
    for (way, open) in ways {
        for (place, at) in places {
            open(&view, vcx);
            vcx.simulate_click(at, gpui::Modifiers::none());
            settle(vcx);
            assert!(!selection_bar(&view, vcx), "{way}: {place}");
            assert_eq!(self::bar(&view, vcx), None, "{way}: {place}");
            let (selected, panel) = read_reader(&view, vcx, |r| {
                (r.model.marks.selection.is_some(), r.panels.panel)
            });
            assert!(!selected, "{way}: {place}");
            assert_eq!(panel, Some(ReaderPanel::Contents), "{way}: {place}");
        }
    }
}

#[test]
fn a_click_on_a_control_beside_the_pages_closes_the_card_and_does_its_action() {
    type Open = fn(&Entity<LibraryWindow>, &mut VisualTestContext);
    type Done = fn(&ReaderView) -> bool;
    let cards: [(&str, Open); 4] = [
        ("selection", |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.select(5..19, cx))
        }),
        ("highlight", |view, vcx| open_bar(view, vcx, "left")),
        ("footnote", |view, vcx| {
            let link = LinkTarget {
                offset: 40,
                footnote: Some("The note.".into()),
                ..LinkTarget::default()
            };
            update_reader(view, vcx, |r, _, cx| r.follow_link(&link, cx));
        }),
        ("Go to page", |view, vcx| {
            press(vcx, &shortcut("alt-cmd-g"));
            assert!(read_reader(view, vcx, |r| r.go_to_page_open()));
        }),
    ];
    let controls: [(&str, bool, Done); 5] = [
        ("reader-bookmark", false, |r| {
            r.model.doc.book.bookmarks.len() == 1
        }),
        ("reader-track", false, |r| r.model.place.spread.page > 0),
        ("reader-next", false, |r| {
            r.model.place.turn.is_some() || r.model.place.spread.page > 0
        }),
        ("reader-listen", false, |r| r.model.listen.open),
        ("contents-row 2", true, |r| {
            r.panels.panel.is_none() && r.model.place.spread.page > 0
        }),
    ];
    let mut faults = Vec::new();
    for (card, open) in cards {
        for (control, contents, done) in controls {
            let mut cx = TestAppContext::single();
            let (view, vcx) = open_spread(&mut cx);
            update_reader(&view, vcx, |r, _, cx| {
                r.model.doc.book.toc[2].offset = 9000;
                if contents {
                    r.toggle_contents(cx);
                }
            });
            lay_out(&view, vcx);
            open(&view, vcx);
            settle(vcx);
            click_on(vcx, control);
            let (closed, acted) = read_reader(&view, vcx, |r| {
                let marks = &r.model.marks;
                let open = marks.selection.is_some()
                    || marks.popover.is_some()
                    || r.popovers.selection_open
                    || r.popovers.footnote.is_some()
                    || r.go_to_page_open();
                (!open, done(r))
            });
            if !(closed && acted) {
                faults.push(format!(
                    "{control} over {card}: closed {closed}, acted {acted}"
                ));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn a_click_on_the_control_of_an_open_card_only_closes_that_card() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_spread(&mut cx);
    click_on(vcx, "reader-go-to-page");
    assert!(read_reader(&view, vcx, |r| r.go_to_page_open()));
    click_on(vcx, "reader-go-to-page");
    assert!(!read_reader(&view, vcx, |r| r.go_to_page_open()));
    click_on(vcx, "reader-settings");
    let panel = |view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext| {
        read_reader(view, vcx, |r| r.panels.panel)
    };
    assert_eq!(panel(&view, vcx), Some(ReaderPanel::Settings));
    click_on(vcx, "reader-settings");
    assert_eq!(panel(&view, vcx), None);
    click_on(vcx, "reader-settings");
    click_on(vcx, "reader-bookmark");
    assert_eq!(panel(&view, vcx), None);
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.doc.book.bookmarks.len()),
        1
    );
}

#[test]
fn a_click_on_the_control_of_a_card_closes_the_other_card() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_spread(&mut cx);
    let open = |view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext| {
        read_reader(view, vcx, |r| (r.panels.panel, r.go_to_page_open()))
    };
    click_on(vcx, "reader-go-to-page");
    click_on(vcx, "reader-settings");
    assert_eq!(open(&view, vcx), (Some(ReaderPanel::Settings), false));
    click_on(vcx, "reader-go-to-page");
    assert_eq!(open(&view, vcx), (None, true));
}

#[test]
fn a_click_on_a_button_of_a_message_closes_the_card_and_does_its_action() {
    for button in ["reader-toast-dismiss", "undo-delete"] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_spread(&mut cx);
        open_bar(&view, vcx, "left");
        click_on(vcx, "delete-highlight");
        update_reader(&view, vcx, |r, _, cx| r.select(25..40, cx));
        settle(vcx);
        assert!(selection_bar(&view, vcx));
        click_on(vcx, button);
        assert!(!selection_bar(&view, vcx), "{button}");
        let (message, left) = read_reader(&view, vcx, |r| {
            (
                r.model.doc.notices.shown().is_some(),
                r.model.pages.placed_highlight(0, "left").is_some(),
            )
        });
        assert_eq!((message, left), (false, button == "undo-delete"));
    }
}

#[test]
fn a_click_on_a_row_of_find_closes_the_card_and_goes_to_the_match() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_spread(&mut cx);
    update_reader(&view, vcx, |r, w, cx| r.open_find(w, cx));
    update_reader(&view, vcx, |r, _, cx| {
        let find = r.model.find.as_mut().expect("the find bar is open");
        find.query = "heart".into();
        find.matches = vec![BookMatch {
            chapter: 0,
            start: 9000,
            end: 9005,
        }];
        find.asked.insert(0);
        find.current = Some(0);
        find.list_open = true;
        cx.notify();
    });
    settle(vcx);
    click_on(vcx, "reader-go-to-page");
    assert!(read_reader(&view, vcx, |r| r.go_to_page_open()));
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread.page), 0);
    click_on(vcx, "find-row 0");
    let (card, page) = read_reader(&view, vcx, |r| {
        (r.go_to_page_open(), r.model.place.spread.page)
    });
    assert!(!card && page > 0, "card {card}, page {page}");
}
