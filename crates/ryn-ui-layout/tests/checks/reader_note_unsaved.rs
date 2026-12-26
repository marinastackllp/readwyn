use std::collections::HashMap;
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
const BOTH: &str = "Newer\n\nRead this again";

struct Offline {
    details: Arc<Mutex<Vec<BookDetail>>>,
    fails: Arc<Mutex<bool>>,
    chapter_failures: Arc<Mutex<HashMap<u32, u32>>>,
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
            chapter_failures: backend.chapter_failures.clone(),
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

fn press_beside(vcx: &mut VisualTestContext) {
    let spread = bounds(vcx, "reader-spread");
    let at = gpui::point(spread.right() - px(4.), spread.center().y);
    vcx.simulate_click(at, gpui::Modifiers::none());
    settle(vcx);
}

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

#[test]
fn the_end_of_the_app_stores_both_texts_or_the_changed_text() {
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
            let stored = typed.unwrap_or(BOTH);
            assert_eq!(offline.note().as_deref(), Some(stored), "quit: {quit}");
        }
    }
}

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

/// No chapter loads after the first page, so only the reply of a store can change a note there.
fn open_without_a_later_chapter(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext, Offline) {
    let (view, vcx, library) = Offline::open(cx, left());
    library.fail(false);
    library.chapter_failures.lock().unwrap().insert(0, u32::MAX);
    (view, vcx, library)
}

#[test]
fn a_field_that_opens_before_the_chapter_loads_starts_with_the_stored_note() {
    let mut cx = TestAppContext::single();
    let (view, vcx, library) = open_without_a_later_chapter(&mut cx);
    edit(&view, vcx);
    type_note(&view, vcx, TYPED);
    click_on(vcx, "save-note");
    assert_eq!(library.note().as_deref(), Some(TYPED));
    edit(&view, vcx);
    assert_eq!(editor(&view, vcx).as_deref(), Some(TYPED));
    type_note(&view, vcx, "Read this again, slowly");
    click_on(vcx, "save-note");
    assert_eq!(library.note().as_deref(), Some("Read this again, slowly"));
}

#[test]
fn a_note_saved_on_an_old_page_goes_below_the_newer_note_and_the_page_shows_both() {
    let mut cx = TestAppContext::single();
    let (view, vcx, library) = open_without_a_later_chapter(&mut cx);
    edit(&view, vcx);
    type_note(&view, vcx, TYPED);
    library.details.lock().unwrap()[0].annotations[0].note = Some("Newer".into());
    click_on(vcx, "save-note");
    assert_eq!(library.note().as_deref(), Some(BOTH));
    edit(&view, vcx);
    assert_eq!(editor(&view, vcx).as_deref(), Some(BOTH));
    type_note(&view, vcx, "Newest");
    click_on(vcx, "save-note");
    assert_eq!(library.note().as_deref(), Some("Newest"));
}
