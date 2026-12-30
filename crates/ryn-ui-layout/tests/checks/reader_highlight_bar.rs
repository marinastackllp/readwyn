use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::{ReaderPanel, ReaderView};

use crate::reader_note_end_of_app::end;
use crate::reader_note_unsaved::beside_the_editor;

/// On the last lines of the right page. The smaller window and the larger text move it to the next
/// page.
const RIGHT: std::ops::Range<u32> = 1140..1180;

fn open_spread(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_short_highlighted(
        cx,
        annotated_middlemarch(vec![
            anchored("left", 5, 19, HighlightColor::Yellow),
            anchored("right", RIGHT.start, RIGHT.end, HighlightColor::Pink),
        ]),
    );
    let right = read_reader(&view, vcx, |r| {
        assert_eq!(r.pages_per_spread(), 2);
        let pages = &r.layout(0).expect("a layout").pages;
        pages[0].end..pages[1].end
    });
    assert!(right.start <= RIGHT.start && RIGHT.end <= right.end);
    (view, vcx)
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
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_spread(&mut cx);
    for (panel, open) in ways {
        for id in ["left", "right"] {
            open_bar(&view, vcx, id);
            update_reader(&view, vcx, open);
            assert!(read_reader(&view, vcx, |r| r.panels.panel.is_some()));
            assert_eq!(bar(&view, vcx), None, "{panel} over {id}");
            press(vcx, "escape");
            assert!(read_reader(&view, vcx, |r| r.panels.panel.is_none()));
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
    update_reader(&view, vcx, |r, _, cx| r.select(RIGHT, cx));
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
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_spread(&mut cx);
    for (way, open) in ways {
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
fn the_bar_goes_with_the_page_of_its_highlight_after_a_change_of_the_layout() {
    assert_the_bar_goes(&[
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
    ]);
}

#[test]
fn the_bar_goes_with_the_page_of_its_highlight_after_a_move() {
    assert_the_bar_goes(&[
        ("page turn", |r, _, cx| r.next_page(cx)),
        ("jump", |r, _, cx| r.go_to(0, 2200, cx)),
        ("find", |r, _, cx| {
            r.start_find("keen", Some((0, 2200)), true, cx)
        }),
        ("scroll", |r, _, cx| {
            let settings = ReaderSettings {
                view: ReadingView::Scroll,
                ..r.model.doc.settings
            };
            r.set_settings(settings, cx)
        }),
    ]);
}

fn assert_the_bar_goes(ways: &[(&str, Step)]) {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_spread(&mut cx);
    let settings = read_reader(&view, vcx, |r| r.model.doc.settings);
    for &(way, change) in ways {
        open_bar(&view, vcx, "right");
        update_reader(&view, vcx, change);
        lay_out(&view, vcx);
        assert_eq!(bar(&view, vcx), None, "{way}");
        update_reader(&view, vcx, |r, _, cx| {
            r.close_find(cx);
            r.set_settings(settings, cx);
            r.go_to(0, 0, cx);
        });
        lay_out(&view, vcx);
    }
}

#[test]
fn a_new_size_or_full_screen_keeps_the_bar_only_with_its_highlight() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_spread(&mut cx);
    let resize = |vcx: &mut VisualTestContext, width, height| {
        vcx.simulate_resize(size(px(width), px(height)));
        settle(vcx);
        lay_out(&view, vcx);
    };
    for (id, stays) in [("left", true), ("right", false)] {
        open_bar(&view, vcx, id);
        resize(vcx, 900., 700.);
        assert_eq!(read_reader(&view, vcx, |r| r.pages_per_spread()), 1);
        assert_eq!(bar(&view, vcx).is_some(), stays, "{id}");
        resize(vcx, 1280., 800.);
    }
    update_reader(&view, vcx, |r, _, cx| r.select(RIGHT, cx));
    assert!(selection_bar(&view, vcx));
    resize(vcx, 900., 700.);
    assert!(!selection_bar(&view, vcx));

    resize(vcx, 1280., 800.);
    open_bar(&view, vcx, "right");
    for full_screen in [true, false] {
        vcx.update(|window, _| window.toggle_fullscreen());
        redraw(vcx);
        lay_out(&view, vcx);
        assert_eq!(
            bar(&view, vcx).as_deref(),
            Some("right"),
            "full screen: {full_screen}"
        );
    }
}

#[test]
fn a_note_that_the_user_writes_is_kept_when_its_bar_goes() {
    let mut cx = TestAppContext::single();
    let right = anchored("right", RIGHT.start, RIGHT.end, HighlightColor::Pink);
    let backend = annotated_middlemarch(vec![right]);
    let details = backend.details.clone();
    let (view, vcx) = open_short_highlighted(&mut cx, backend);
    open_bar(&view, vcx, "right");
    update_reader(&view, vcx, |r, window, cx| {
        r.edit_note(window, cx);
        r.set_note_text("Read this again", cx);
    });
    vcx.simulate_resize(size(px(900.), px(700.)));
    settle(vcx);
    lay_out(&view, vcx);
    assert_eq!(bar(&view, vcx), None);
    let notes = || {
        let details = details.lock().unwrap();
        let notes = details[0].annotations.iter().map(|a| a.note.clone());
        notes.collect::<Vec<_>>()
    };
    let typed = Some("Read this again".to_owned());
    assert_eq!(notes(), std::slice::from_ref(&typed));

    update_reader(&view, vcx, |r, window, cx| {
        r.select(5..19, cx);
        r.edit_note(window, cx);
    });
    update_reader(&view, vcx, |r, _, cx| r.toggle_contents(cx));
    assert_eq!(bar(&view, vcx), None);
    assert_eq!(
        notes(),
        [typed, None],
        "a new highlight without a note stays"
    );
}

fn type_a_note(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, text: &str) {
    update_reader(view, vcx, |r, window, cx| {
        r.edit_note(window, cx);
        r.set_note_text(text, cx);
    });
}

fn open_another_file(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        v.open_book_files(vec!["/Downloads/Frankenstein.epub".into()], cx)
    });
    settle(vcx);
    assert!(read_reader(view, vcx, |r| r.model.doc.file.is_some()));
}

fn another_file() -> ApiResult<FileOpening> {
    let book = reader_book("Frankenstein", &chapter(PROSE, PARAGRAPHS, vec![]), 1);
    Ok(FileOpening::Outside(Box::new(OpenFile {
        id: FileId(9),
        copy: "/cache/opened-files/9/Frankenstein.epub".into(),
        content: FileContent::Book(book),
    })))
}

type Way = fn(&Entity<LibraryWindow>, &mut VisualTestContext);

#[test]
fn a_press_or_a_move_on_the_page_keeps_a_typed_note() {
    assert_the_end_of_a_typed_note(&[
        ("press beside", true, |_, vcx| {
            let at = beside_the_editor(vcx);
            vcx.simulate_click(at, gpui::Modifiers::none());
        }),
        ("right-click beside", true, |_, vcx| {
            let at = beside_the_editor(vcx);
            vcx.simulate_mouse_down(at, gpui::MouseButton::Right, gpui::Modifiers::none());
        }),
        ("button of the next page", true, |_, vcx| {
            click_on(vcx, "reader-next")
        }),
        ("jump", true, |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.go_to(0, 2200, cx))
        }),
        ("page slider", true, |view, vcx| {
            click_on(vcx, "reader-track");
            let page = read_reader(view, vcx, |r| r.model.place.spread.page);
            assert!(page > 0, "the slider turns the page");
        }),
        ("find", true, |view, vcx| {
            update_reader(view, vcx, |r, window, cx| r.open_find(window, cx))
        }),
    ]);
}

#[test]
fn each_way_out_of_the_book_keeps_a_typed_note() {
    assert_the_end_of_a_typed_note(&[
        ("back button", true, |_, vcx| click_on(vcx, "reader-close")),
        ("Go > Back", true, |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.back(cx))
        }),
        ("Close the Book of the menu", true, |_, vcx| {
            vcx.dispatch_action(ryn_ui::reader::CloseReader)
        }),
    ]);
}

#[test]
fn edit_details_and_open_in_notebook_keep_a_typed_note() {
    assert_the_end_of_a_typed_note(&[
        ("Edit Details", true, |view, vcx| {
            press(vcx, &shortcut("cmd-e"));
            assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
        }),
        ("Open in Notebook", true, |view, vcx| {
            vcx.dispatch_action(ryn_ui::reader::contents::OpenInNotebook);
            assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
        }),
    ]);
}

#[test]
fn another_file_keeps_a_typed_note() {
    assert_the_end_of_a_typed_note(&[
        ("dropped files", true, |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.drag_files(vec!["/Downloads/Emma.epub".into()], cx)
            });
            settle(vcx);
            update(view, vcx, |v, window, cx| v.drop_files(window, cx));
            assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
        }),
        ("another file", true, open_another_file),
    ]);
}

#[test]
fn cancel_and_escape_drop_a_typed_note() {
    assert_the_end_of_a_typed_note(&[
        ("Cancel", false, |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.cancel_note(cx))
        }),
        ("Escape", false, |_, vcx| press(vcx, "escape")),
    ]);
}

fn assert_the_end_of_a_typed_note(ways: &[(&str, bool, Way)]) {
    let mut cx = TestAppContext::single();
    let mut backend = annotated_middlemarch(vec![anchored("left", 5, 19, HighlightColor::Yellow)]);
    backend.places_details = true;
    *backend.opening.lock().unwrap() = Some(another_file());
    let details = backend.details.clone();
    let (view, vcx) = open_short_highlighted(&mut cx, backend);
    let mut faults = Vec::new();
    for (at, &(way, keeps, end)) in (0..).zip(ways) {
        // Cancel and Escape remove a new highlight. The other ways all keep it: a test of one is
        // sufficient.
        let is_new: &[bool] = if !keeps || at == 0 {
            &[false, true]
        } else {
            &[false]
        };
        for &new in is_new {
            let what = format!("{way}, new: {new}");
            let notes = || {
                let details = details.lock().unwrap();
                let notes = details[0].annotations.iter().map(|a| a.note.clone());
                notes.collect::<Vec<_>>()
            };
            let mut expected = notes();
            show_the_book(&view, vcx);
            update_reader(&view, vcx, |r, window, cx| {
                r.close_find(cx);
                r.go_to(0, 0, cx);
                if new {
                    let start = 25 + 20 * at;
                    r.select(start..start + 14, cx);
                    r.edit_note(window, cx);
                } else {
                    let left = r.model.pages.chapters[&0].highlights[0].clone();
                    r.open_highlight(&left, cx);
                    r.edit_note(window, cx);
                    r.set_note_text(&what, cx);
                }
            });
            if new {
                update_reader(&view, vcx, |r, _, cx| r.set_note_text(&what, cx));
            }
            assert!(bar_drawn(vcx), "{what}");
            end(&view, vcx);
            let editing = view.read_with(vcx, |v, cx| {
                let popover = |r: &Entity<ReaderView>| r.read(cx).model.marks.popover.clone();
                v.reader
                    .as_ref()
                    .and_then(popover)
                    .is_some_and(|p| p.editing)
            });
            assert!(!editing, "{what}: the editor closes");
            if keeps && new {
                expected.push(Some(what.clone()));
            } else if keeps {
                expected[0] = Some(what.clone());
            }
            let notes = notes();
            if notes != expected {
                faults.push(format!("{what}: {notes:?} instead of {expected:?}"));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

fn show_the_book(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    let shows_the_book = view.read_with(vcx, |v, cx| {
        (v.reader.as_ref()).is_some_and(|r| r.read(cx).model.doc.file.is_none())
    });
    if !shows_the_book {
        view.update_in(vcx, |v, window, cx| {
            v.select_book(BookId(1), cx);
            v.open_reader(window, cx);
        });
        settle(vcx);
    }
}

#[test]
fn a_quit_stores_the_typed_note() {
    assert_the_end_stores_the_note(true, false, false);
}

#[test]
fn the_close_of_the_window_stores_the_typed_note_of_a_new_highlight() {
    assert_the_end_stores_the_note(false, true, false);
}

#[test]
fn a_quit_does_not_store_a_cancelled_note() {
    assert_the_end_stores_the_note(true, false, true);
}

fn assert_the_end_stores_the_note(quit: bool, new: bool, escape: bool) {
    let mut cx = TestAppContext::single();
    let left = anchored("left", 5, 19, HighlightColor::Yellow);
    let backend = annotated_middlemarch(if new { vec![] } else { vec![left] });
    let details = backend.details.clone();
    let (view, vcx) = open_short_highlighted(&mut cx, backend);
    let typed = "Read this again";
    if new {
        update_reader(&view, vcx, |r, window, cx| {
            r.select(5..19, cx);
            r.edit_note(window, cx);
        });
        // The editor of a new highlight opens when the library has the highlight.
        update_reader(&view, vcx, |r, _, cx| r.set_note_text(typed, cx));
    } else {
        open_bar(&view, vcx, "left");
        type_a_note(&view, vcx, typed);
    }
    if escape {
        press(vcx, "escape");
    }
    end(quit, view, vcx);
    let details = details.lock().unwrap();
    let notes: Vec<_> = details[0]
        .annotations
        .iter()
        .map(|a| a.note.as_deref())
        .collect();
    let expected = (!escape).then_some(typed);
    assert_eq!(notes, [expected]);
}

#[test]
fn the_notebook_that_opens_over_the_note_editor_shows_the_typed_note() {
    let mut cx = TestAppContext::single();
    let highlight = anchored("left", 5, 19, HighlightColor::Yellow);
    let (view, vcx) = open_short_highlighted(&mut cx, annotated_middlemarch(vec![highlight]));
    open_bar(&view, vcx, "left");
    type_a_note(&view, vcx, "Read this again");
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
fn a_click_on_a_control_beside_the_pages_closes_a_selection_and_does_its_action() {
    assert_a_control_closes_the_card(|r, _, cx| r.select(5..19, cx));
}

#[test]
fn a_click_on_a_control_beside_the_pages_closes_a_highlight_and_does_its_action() {
    assert_a_control_closes_the_card(|r, _, cx| {
        let left = r.model.pages.placed_highlight(0, "left").cloned();
        r.open_highlight(&left.expect("the highlight"), cx);
    });
}

#[test]
fn a_click_on_a_control_beside_the_pages_closes_a_footnote_and_does_its_action() {
    assert_a_control_closes_the_card(|r, _, cx| {
        let link = LinkTarget {
            offset: 40,
            footnote: Some("The note.".into()),
            ..LinkTarget::default()
        };
        r.follow_link(&link, cx);
    });
}

#[test]
fn a_click_on_a_control_beside_the_pages_closes_go_to_page_and_does_its_action() {
    assert_a_control_closes_the_card(|_, window, cx| {
        window.dispatch_action(Box::new(ryn_ui::menus::GoToPage), cx)
    });
}

fn assert_a_control_closes_the_card(open: Step) {
    type Done = fn(&ReaderView) -> bool;
    let is_open = |r: &ReaderView| {
        let marks = &r.model.marks;
        marks.selection.is_some()
            || marks.popover.is_some()
            || r.popovers.selection_open
            || r.popovers.footnote.is_some()
            || r.go_to_page_open()
    };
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
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_spread(&mut cx);
    update_reader(&view, vcx, |r, _, _| r.model.doc.book.toc[2].offset = 2200);
    redraw(vcx);
    let mut faults = Vec::new();
    for (control, contents, done) in controls {
        update_reader(&view, vcx, |r, window, cx| {
            r.go_to(0, 0, cx);
            r.model.doc.book.bookmarks.clear();
            if r.model.listen.open {
                r.toggle_listen(cx);
            }
            if contents {
                r.toggle_contents(cx);
            }
            open(r, window, cx);
        });
        let before = read_reader(&view, vcx, |r| (is_open(r), done(r)));
        assert_eq!(before, (true, false), "{control}: no click yet");
        click_on(vcx, control);
        let (closed, acted) = read_reader(&view, vcx, |r| (!is_open(r), done(r)));
        if !(closed && acted) {
            faults.push(format!("{control}: closed {closed}, acted {acted}"));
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
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_spread(&mut cx);
    for (button, id) in [("reader-toast-dismiss", "right"), ("undo-delete", "left")] {
        open_bar(&view, vcx, id);
        click_on(vcx, "delete-highlight");
        update_reader(&view, vcx, |r, _, cx| r.select(25..40, cx));
        settle(vcx);
        assert!(selection_bar(&view, vcx));
        click_on(vcx, button);
        assert!(!selection_bar(&view, vcx), "{button}");
        let (message, left) = read_reader(&view, vcx, |r| {
            (
                r.model.doc.notices.shown().is_some(),
                r.model.pages.placed_highlight(0, id).is_some(),
            )
        });
        assert_eq!(
            (message, left),
            (false, button == "undo-delete"),
            "{button}"
        );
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
