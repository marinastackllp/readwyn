//! A note whose store fails: the typed text is never lost
//! (`owner-data-loss-failed-store-of-a-note-loses-the-typed-text-any`,
//! `docs/process.md`, "The data of the user").

use std::sync::{Arc, Mutex};

use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext, px};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::ReaderPanel;

const TYPED: &str = "Read this again";
const OFFLINE: &str = "The other computer is offline.";
/// The editor after the store of [`TYPED`] failed and the Notebook stored "Newer".
const BOTH: &str = "Newer\n\nRead this again";

/// Middlemarch in the reader, whose store of a note fails while `fails` is true.
struct Offline {
    details: Arc<Mutex<Vec<BookDetail>>>,
    fails: Arc<Mutex<bool>>,
}

impl Offline {
    fn open(
        cx: &mut TestAppContext,
        annotations: Vec<Annotation>,
    ) -> (Entity<LibraryWindow>, &mut VisualTestContext, Offline) {
        let backend = annotated_middlemarch(annotations);
        let offline = Offline {
            details: backend.details.clone(),
            fails: backend.update_fails.clone(),
        };
        offline.fail(true);
        *backend.opening.lock().unwrap() = Some(Ok(FileOpening::Outside(Box::new(OpenFile {
            id: FileId(9),
            copy: "/cache/opened-files/9/Frankenstein.epub".into(),
            content: FileContent::Book(reader_book("Frankenstein", &chapter(PROSE, 40, vec![]), 1)),
        }))));
        let (view, vcx) = open_highlighted(cx, backend);
        (view, vcx, offline)
    }

    fn fail(&self, fails: bool) {
        *self.fails.lock().unwrap() = fails;
    }

    fn note(&self) -> Option<String> {
        self.details.lock().unwrap()[0].annotations[0].note.clone()
    }
}

fn left() -> Vec<Annotation> {
    vec![anchored("left", 5, 19, HighlightColor::Yellow)]
}

/// Opens the note editor of the highlight of the page.
fn edit(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    let highlight = read_reader(view, vcx, |r| {
        r.model.pages.chapters[&0].highlights[0].clone()
    });
    update_reader(view, vcx, |r, _, cx| r.open_highlight(&highlight, cx));
    update_reader(view, vcx, |r, window, cx| r.edit_note(window, cx));
}

fn type_note(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, text: &str) {
    update_reader(view, vcx, |r, _, cx| r.set_note_text(text, cx));
}

/// The text of the note editor, if it is open.
fn editor(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    settle(vcx);
    let reader = view.read_with(vcx, |v, _| v.reader.clone())?;
    reader.read_with(vcx, |r, cx| {
        let editing = r.model.marks.popover.as_ref().is_some_and(|p| p.editing);
        editing.then(|| r.note_text(cx))
    })
}

fn reader_message(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    read_reader(view, vcx, |r| {
        r.model.doc.notices.shown().map(|n| n.text.clone())
    })
}

/// "Save note" while the other computer is offline: the message says why, the editor is there
/// again with the text and the focus, and the next "Save note" stores it.
#[test]
fn a_save_that_fails_opens_the_editor_again_with_the_text() {
    for new in [false, true] {
        let mut cx = TestAppContext::single();
        let (view, vcx, offline) = Offline::open(&mut cx, if new { vec![] } else { left() });
        if new {
            update_reader(&view, vcx, |r, _, cx| r.select(5..19, cx));
            update_reader(&view, vcx, |r, window, cx| r.edit_note(window, cx));
        } else {
            edit(&view, vcx);
        }
        type_note(&view, vcx, TYPED);
        click_on(vcx, "save-note");
        assert_eq!(offline.note(), None);
        assert_eq!(editor(&view, vcx).as_deref(), Some(TYPED), "new: {new}");
        assert_eq!(reader_message(&view, vcx).as_deref(), Some(OFFLINE));
        assert!(
            focused(vcx).is_some_and(|(role, _)| role == Role::MultilineTextInput),
            "{:?}",
            focused(vcx)
        );
        offline.fail(false);
        click_on(vcx, "save-note");
        assert_eq!(offline.note().as_deref(), Some(TYPED), "new: {new}");
        assert_eq!(editor(&view, vcx), None);
    }
}

/// An end of the editor that stores the text by itself: the editor does not come back over
/// what the user does now, but the next "Add note" of the highlight has the text.
#[test]
fn a_typed_note_whose_store_fails_is_in_the_next_editor() {
    type Way = fn(&Entity<LibraryWindow>, &mut VisualTestContext);
    let ways: [(&str, Way); 6] = [
        ("press beside", |_, vcx| press_beside(vcx)),
        ("jump and back", |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.go_to(0, 11000, cx));
            update_reader(view, vcx, |r, _, cx| r.go_to(0, 0, cx));
        }),
        ("panel", |view, vcx| {
            update_reader(view, vcx, |r, _, cx| {
                r.toggle_panel(ReaderPanel::Settings, cx)
            })
        }),
        ("close of the book", |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.close_book(cx));
            let message = view.read_with(vcx, |v, _| v.state.notices.message.clone());
            assert_eq!(message.as_deref(), Some(OFFLINE), "the window says it");
            update(view, vcx, |v, window, cx| v.open_reader(window, cx));
            settle(vcx);
        }),
        ("close while Save note stores", |view, vcx| {
            update_reader(view, vcx, |r, _, cx| {
                r.save_note(cx);
                r.close_book(cx);
            });
            let message = view.read_with(vcx, |v, _| v.state.notices.message.clone());
            assert_eq!(message.as_deref(), Some(OFFLINE), "the window says it");
            update(view, vcx, |v, window, cx| v.open_reader(window, cx));
            settle(vcx);
        }),
        ("another file", |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.open_book_files(vec!["/Downloads/Frankenstein.epub".into()], cx)
            });
            settle(vcx);
            assert_eq!(reader_message(view, vcx).as_deref(), Some(OFFLINE));
            update_reader(view, vcx, |r, _, cx| r.close_book(cx));
            update(view, vcx, |v, window, cx| v.open_reader(window, cx));
            settle(vcx);
        }),
    ];
    for (way, end) in ways {
        let mut cx = TestAppContext::single();
        let (view, vcx, offline) = Offline::open(&mut cx, left());
        edit(&view, vcx);
        type_note(&view, vcx, TYPED);
        end(&view, vcx);
        assert_eq!(editor(&view, vcx), None, "{way}");
        assert_eq!(offline.note(), None, "{way}");
        edit(&view, vcx);
        assert_eq!(editor(&view, vcx).as_deref(), Some(TYPED), "{way}");
        offline.fail(false);
        update_reader(&view, vcx, |r, _, cx| r.save_note(cx));
        assert_eq!(offline.note().as_deref(), Some(TYPED), "{way}");
    }
}

/// Cancel and Escape drop the text, also after a store that failed.
#[test]
fn cancel_and_escape_drop_a_note_whose_store_failed() {
    for escape in [false, true] {
        let mut cx = TestAppContext::single();
        let (view, vcx, _offline) = Offline::open(&mut cx, left());
        edit(&view, vcx);
        type_note(&view, vcx, TYPED);
        click_on(vcx, "save-note");
        assert_eq!(editor(&view, vcx).as_deref(), Some(TYPED));
        if escape {
            press(vcx, "escape");
        } else {
            update_reader(&view, vcx, |r, _, cx| r.cancel_note(cx));
        }
        assert_eq!(editor(&view, vcx), None);
        edit(&view, vcx);
        assert_eq!(editor(&view, vcx).as_deref(), Some(""), "escape: {escape}");
    }
}

/// Presses on the page beside the note editor.
fn press_beside(vcx: &mut VisualTestContext) {
    let spread = bounds(vcx, "reader-spread");
    let at = gpui::point(spread.right() - px(4.), spread.center().y);
    vcx.simulate_click(at, gpui::Modifiers::none());
    settle(vcx);
}

/// The store of [`TYPED`] fails, the Notebook then stores "Newer" for the same highlight, and the
/// book opens again.
fn change_in_the_notebook(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    offline: &Offline,
) {
    edit(view, vcx);
    type_note(view, vcx, TYPED);
    update_reader(view, vcx, |r, _, cx| r.close_book(cx));
    assert_eq!(offline.note(), None);
    offline.fail(false);
    update(view, vcx, |v, _, cx| {
        v.go(ryn_view::state::Screen::Notebook, cx)
    });
    settle(vcx);
    update(view, vcx, |v, window, cx| {
        v.edit_annotation(0, window, cx);
        let editor = v.annotation_editor(0).expect("the note editor");
        editor.update(cx, |input, cx| input.set_text("Newer", cx));
        v.save_annotation(0, window, cx);
    });
    settle(vcx);
    assert_eq!(offline.note().as_deref(), Some("Newer"));
    update(view, vcx, |v, window, cx| v.open_reader(window, cx));
    settle(vcx);
}

/// Opens the note editor over the stored note, and gives its text. The chapter of the fake has
/// fixed notes: the core gives the stored note.
fn edit_stored(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    offline: &Offline,
) -> Option<String> {
    let mut highlight = read_reader(view, vcx, |r| {
        r.model.pages.chapters[&0].highlights[0].clone()
    });
    highlight.note = offline.note();
    update_reader(view, vcx, |r, _, cx| r.open_highlight(&highlight, cx));
    update_reader(view, vcx, |r, window, cx| r.edit_note(window, cx));
    editor(view, vcx)
}

/// A note that the Notebook stored after the failure is newer than the kept text. The editor
/// of the reader has both, and no end without a change of the user stores them. "Save note"
/// stores what the editor shows, and Cancel and Escape drop only the kept text.
#[test]
fn a_kept_text_never_replaces_a_newer_note_of_the_notebook() {
    type Way = fn(&Entity<LibraryWindow>, &mut VisualTestContext);
    let ways: [(&str, Way, &str, &str); 6] = [
        ("press beside", |_, vcx| press_beside(vcx), "Newer", BOTH),
        (
            "panel",
            |view, vcx| {
                update_reader(view, vcx, |r, _, cx| {
                    r.toggle_panel(ReaderPanel::Settings, cx)
                })
            },
            "Newer",
            BOTH,
        ),
        (
            "Back",
            |view, vcx| update_reader(view, vcx, |r, _, cx| r.close(cx)),
            "Newer",
            BOTH,
        ),
        ("Escape", |_, vcx| press(vcx, "escape"), "Newer", "Newer"),
        (
            "Cancel",
            |view, vcx| update_reader(view, vcx, |r, _, cx| r.cancel_note(cx)),
            "Newer",
            "Newer",
        ),
        ("Save note", |_, vcx| click_on(vcx, "save-note"), BOTH, BOTH),
    ];
    for (way, end, stored, next) in ways {
        let mut cx = TestAppContext::single();
        let (view, vcx, offline) = Offline::open(&mut cx, left());
        change_in_the_notebook(&view, vcx, &offline);
        assert_eq!(
            edit_stored(&view, vcx, &offline).as_deref(),
            Some(BOTH),
            "{way}"
        );
        end(&view, vcx);
        assert_eq!(editor(&view, vcx), None, "{way}");
        assert_eq!(offline.note().as_deref(), Some(stored), "{way}");
        assert_eq!(
            edit_stored(&view, vcx, &offline).as_deref(),
            Some(next),
            "{way}"
        );
    }
}

/// The app quits, or the window closes, over the editor with both texts: it stores them only if
/// the user changed them.
#[test]
fn the_end_of_the_app_stores_both_texts_only_after_a_change() {
    for quit in [true, false] {
        for typed in [None, Some("Newer, again")] {
            let mut cx = TestAppContext::single();
            let (view, vcx, offline) = Offline::open(&mut cx, left());
            change_in_the_notebook(&view, vcx, &offline);
            assert_eq!(edit_stored(&view, vcx, &offline).as_deref(), Some(BOTH));
            if let Some(text) = typed {
                type_note(&view, vcx, text);
            }
            drop(view);
            if quit {
                // The app context, not `vcx`: the quit frees the test context of the window.
                cx.quit();
            } else {
                vcx.update(|window, _| window.remove_window());
                vcx.run_until_parked();
            }
            let stored = typed.unwrap_or("Newer");
            assert_eq!(offline.note().as_deref(), Some(stored), "quit: {quit}");
        }
    }
}

/// The editor that opens again after a failure is still the editor of the first note: Cancel
/// and Escape remove the highlight that "Add note" made, but not a highlight that was there.
#[test]
fn cancel_of_the_first_note_after_a_failure_removes_its_highlight() {
    for escape in [false, true] {
        for new in [false, true] {
            let mut cx = TestAppContext::single();
            let (view, vcx, offline) = Offline::open(&mut cx, if new { vec![] } else { left() });
            if new {
                update_reader(&view, vcx, |r, _, cx| r.select(5..19, cx));
                update_reader(&view, vcx, |r, window, cx| r.edit_note(window, cx));
            } else {
                edit(&view, vcx);
            }
            type_note(&view, vcx, TYPED);
            click_on(vcx, "save-note");
            assert_eq!(editor(&view, vcx).as_deref(), Some(TYPED));
            if escape {
                press(vcx, "escape");
            } else {
                update_reader(&view, vcx, |r, _, cx| r.cancel_note(cx));
            }
            settle(vcx);
            let left = offline.details.lock().unwrap()[0].annotations.len();
            assert_eq!(left, usize::from(!new), "escape: {escape}, new: {new}");
        }
    }
}

/// The book closes with the Undo of a deleted highlight in its toast and a typed note whose
/// store fails: the window says the error until the user closes it, and then offers the Undo.
/// The close stores the note, or "Save note" did and the book closes before the store ends.
#[test]
fn a_failed_store_at_the_close_keeps_the_undo_of_a_delete() {
    for saved in [false, true] {
        let mut cx = TestAppContext::single();
        let gulls = anchored("gulls", 40, 60, HighlightColor::Pink);
        let mut annotations = left();
        annotations.push(gulls.clone());
        let (view, vcx, offline) = Offline::open(&mut cx, annotations);
        let placed = read_reader(&view, vcx, |r| {
            r.model.pages.chapters[&0].highlights[1].clone()
        });
        update_reader(&view, vcx, |r, _, cx| {
            r.open_highlight(&placed, cx);
            r.delete_highlight(cx);
        });
        edit(&view, vcx);
        type_note(&view, vcx, TYPED);
        update_reader(&view, vcx, |r, _, cx| {
            if saved {
                r.save_note(cx);
            }
            r.close_book(cx);
        });
        vcx.executor()
            .advance_clock(std::time::Duration::from_secs(20));
        settle(vcx);
        let message = |vcx: &mut VisualTestContext| {
            view.read_with(vcx, |v, _| v.state.notices.message.clone())
        };
        assert_eq!(message(vcx).as_deref(), Some(OFFLINE), "saved: {saved}");
        assert!(find_node(vcx, Role::Button, "Undo").is_none());
        click_on(vcx, "toast-dismiss");
        assert_eq!(message(vcx).as_deref(), Some("Highlight deleted."));
        click_on(vcx, "undo-delete");
        let stored = offline.details.lock().unwrap()[0].annotations.clone();
        assert_eq!(stored.last(), Some(&gulls));
        update(&view, vcx, |v, window, cx| v.open_reader(window, cx));
        settle(vcx);
        edit(&view, vcx);
        assert_eq!(editor(&view, vcx).as_deref(), Some(TYPED), "the text stays");
    }
}
