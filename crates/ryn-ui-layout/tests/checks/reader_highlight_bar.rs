//! The bar of a highlight and the bar of a selection belong to their text: a bar closes when
//! a panel opens, and it never stays over a page that does not show its text.

use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::{ReaderPanel, ReaderView};

/// A range of text at the end of the right page of the first spread, 1280 × 800 px.
fn right_page_text() -> std::ops::Range<u32> {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlighted(&mut cx, annotated_middlemarch(vec![]));
    assert_eq!(read_reader(&view, vcx, |r| r.pages_per_spread()), 2);
    let end = read_reader(&view, vcx, |r| r.layout(0).expect("a layout").pages[1].end);
    end - 60..end - 20
}

/// Middlemarch with a highlight on each page of the first spread: "left" and "right".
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

/// The bar of a selection: open, and drawn with its colours.
fn selection_bar(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    let open = read_reader(view, vcx, |r| r.popovers.selection_open);
    assert_eq!(open, find_node(vcx, Role::RadioGroup, "").is_some());
    open
}

/// The highlight whose bar is open. The state and the drawn bar agree.
fn bar(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    settle(vcx);
    let open = read_reader(view, vcx, |r| {
        r.model.marks.popover.as_ref().map(|p| p.id.clone())
    });
    // The bounds of an element that went stay in the test window: the tree says what shows.
    assert_eq!(open.is_some(), bar_drawn(vcx));
    open
}

type Step = fn(&mut ReaderView, &mut gpui::Window, &mut gpui::Context<ReaderView>);

/// Each panel closes the bar as it opens, also over the page of its highlight: the highlights
/// panel took the right page away, and the bin of the bar deleted a highlight that nobody saw.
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

/// ⇧⌘H from the open bar: the row of the panel has the focus, not the page.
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

/// The bar of a selection closes too.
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

/// Each change of the page under the bar: the bar of the highlight of the right page goes
/// when that page goes.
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

/// A narrower window has one page. The bar of the highlight that stays on the page stays; the
/// bar of the highlight of the page that goes, goes.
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

/// Full screen grows the pages: the bar stays only over a page with its highlight.
#[test]
fn full_screen_keeps_the_bar_only_with_its_highlight() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_spread(&mut cx);
    open_bar(&view, vcx, "right");
    click_on(vcx, "reader-full-screen");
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
    // The way back has the same pages as before.
    vcx.update(|window, _| window.toggle_fullscreen());
    settle(vcx);
    lay_out(&view, vcx);
    assert_eq!(bar(&view, vcx).as_deref(), Some("right"));
}

/// The text of the note editor is not lost when the page goes without a word of the user:
/// it is stored, and the highlight that "Add note" made stays.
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

/// Opens the note editor of the highlight "left", or of a new highlight that "Add note" of a
/// selection makes, and types `text` into it.
fn type_a_note(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, new: bool, text: &str) {
    if new {
        update_reader(view, vcx, |r, _, cx| r.select(5..19, cx));
    } else {
        open_bar(view, vcx, "left");
    }
    update_reader(view, vcx, |r, window, cx| r.edit_note(window, cx));
    update_reader(view, vcx, |r, _, cx| r.set_note_text(text, cx));
}

/// Cancel and Escape drop a text of the note editor. A press beside the editor, a turn of the
/// page, a jump, Find, and Back store it
/// (`owner-data-loss-note-editor-of-the-reader-drops-a-typed-note-any`). The note of a
/// highlight that "Add note" made is kept with its highlight.
#[test]
fn only_cancel_and_escape_drop_a_typed_note() {
    type Way = fn(&Entity<LibraryWindow>, &mut VisualTestContext);
    let ways: [(&str, bool, Way); 10] = [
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
        ("Cancel", false, |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.cancel_note(cx))
        }),
        ("Escape", false, |_, vcx| press(vcx, "escape")),
    ];
    for (way, keeps, end) in ways {
        for new in [false, true] {
            let mut cx = TestAppContext::single();
            let backend = annotated_middlemarch(if new {
                vec![]
            } else {
                vec![anchored("left", 5, 19, HighlightColor::Yellow)]
            });
            let details = backend.details.clone();
            let (view, vcx) = open_highlighted(&mut cx, backend);
            type_a_note(&view, vcx, new, "Read this again");
            assert!(bar_drawn(vcx), "{way}, new: {new}");
            end(&view, vcx);
            settle(vcx);
            let editing = read_reader(&view, vcx, |r| {
                r.model.marks.popover.as_ref().is_some_and(|p| p.editing)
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
            assert_eq!(notes, expected, "{way}, new: {new}");
        }
    }
}
