//! A note that the user types in the Notebook or in the Highlights tab, and does not save:
//! the library stores it when the user goes to another place. Only Cancel and Escape in the
//! editor drop it. If the store fails, the editor shows the text again.

use crate::common;

use std::sync::{Arc, Mutex};

use common::Shared;
use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::state::{BookTab, Screen};

const NOTE: &str = "Dorothea sees it at last.";
const FULL: &str = "The disk is full.";

/// A stored note: its library, its book, its highlight, and the text.
type Stored = (LibraryId, BookId, String, Option<String>);

/// Two libraries with the same two books, each with one highlight. `update_highlight`
/// fails while `full` is true.
#[derive(Clone, Default)]
struct Notes {
    full: Arc<Mutex<bool>>,
    stored: Shared<Stored>,
}

fn home() -> LibraryId {
    LibraryId("home".into())
}

fn books() -> Vec<BookRow> {
    [(1, "Middlemarch"), (2, "Walden")]
        .into_iter()
        .map(|(id, title)| {
            let mut row = row(id, title, &["Anon"]);
            row.highlights = 1;
            row
        })
        .collect()
}

impl PartialBackend for Notes {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![
            library("home", "Home library"),
            library("work", "Work library"),
        ])
    }
    fn list_books(&self, _: &LibraryId, _: &BookQuery) -> ApiResult<Vec<BookRow>> {
        Ok(books())
    }
    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        Ok(Facets::default())
    }
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection::this_mac("This Mac"))
    }
    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        Ok(Vec::new())
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }
    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        let row = books().into_iter().find(|row| row.id == book);
        let mut detail = row.map(detail).ok_or_else(|| ApiError::other("no book"))?;
        let mut mark = highlight(&format!("mark of {}", book.0), "One");
        for (_, _, _, note) in self
            .stored
            .lock()
            .unwrap()
            .iter()
            .filter(|(at, of, id, _)| at == library && *of == book && *id == mark.id)
        {
            mark.note = note.clone();
        }
        detail.annotations = vec![mark];
        Ok(detail)
    }
    /// Only Walden has a hit.
    fn search_highlights(&self, _: &LibraryId, _: &str) -> ApiResult<Vec<HighlightHits>> {
        Ok(vec![HighlightHits {
            book: BookId(2),
            title: "Walden".into(),
            authors: vec!["Anon".into()],
            annotations: vec![highlight("mark of 2", "One")],
        }])
    }
    fn update_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        id: &str,
        change: &HighlightChange,
    ) -> ApiResult<()> {
        if *self.full.lock().unwrap() {
            return Err(ApiError::other(FULL));
        }
        let note = change.note.clone().expect("the change names the note");
        let stored = (library.clone(), book, id.to_owned(), note);
        self.stored.lock().unwrap().push(stored);
        Ok(())
    }
}

impl Notes {
    fn stored(&self) -> Vec<Stored> {
        self.stored.lock().unwrap().clone()
    }

    /// The library has the note of Middlemarch, once.
    fn has_the_note(&self) {
        let note = Some(NOTE.to_owned());
        assert_eq!(
            self.stored(),
            vec![(home(), BookId(1), "mark of 1".to_owned(), note)]
        );
    }
}

fn open_notes<'a>(
    cx: &'a mut TestAppContext,
    notes: &Notes,
) -> (Entity<LibraryWindow>, &'a mut VisualTestContext) {
    let backend: Arc<dyn Backend> = Arc::new(notes.clone());
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (view, vcx) = cx.add_window_view(move |window, cx| LibraryWindow::new(backend, window, cx));
    vcx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(800.)));
    settle(vcx);
    (view, vcx)
}

/// Types `text` in the note editor of the only highlight of the shown book.
fn type_note(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, text: &str) {
    update(view, vcx, |v, window, cx| v.edit_annotation(0, window, cx));
    vcx.simulate_input(text);
    settle(vcx);
    assert_eq!(editor_text(view, vcx).as_deref(), Some(text));
}

fn editor_text(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    update(view, vcx, |v, _, cx| {
        Some(v.annotation_editor(0)?.read(cx).text())
    })
}

fn in_the_notebook(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    shows_book(view, vcx, 1);
}

fn on_the_highlights_tab(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Highlights, window, cx)
    });
    shows_book(view, vcx, 1);
}

fn shows_book(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, book: u64) {
    let shown = view.read_with(vcx, |v, _| v.state.book.highlights_book());
    assert_eq!(shown, Some(BookId(book)), "the highlights of the book show");
}

fn shown_note(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, _| {
        v.state
            .book
            .dialog_annotation(0)
            .and_then(|a| a.note.clone())
    })
}

#[test]
fn a_typed_note_is_stored_when_the_user_chooses_another_book_of_the_notebook() {
    let mut cx = TestAppContext::single();
    let notes = Notes::default();
    let (view, vcx) = open_notes(&mut cx, &notes);
    in_the_notebook(&view, vcx);
    type_note(&view, vcx, NOTE);
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(2), cx));
    shows_book(&view, vcx, 2);
    notes.has_the_note();
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(1), cx));
    shows_book(&view, vcx, 1);
    assert_eq!(shown_note(&view, vcx).as_deref(), Some(NOTE));
    notes.has_the_note();
}

#[test]
fn a_typed_note_is_stored_when_a_search_shows_another_book() {
    let mut cx = TestAppContext::single();
    let notes = Notes::default();
    let (view, vcx) = open_notes(&mut cx, &notes);
    in_the_notebook(&view, vcx);
    type_note(&view, vcx, NOTE);
    update(&view, vcx, |v, _, cx| v.set_notebook_query("pond", cx));
    shows_book(&view, vcx, 2);
    notes.has_the_note();
}

#[test]
fn a_typed_note_of_the_highlights_tab_is_stored_when_another_book_opens() {
    let mut cx = TestAppContext::single();
    let notes = Notes::default();
    let (view, vcx) = open_notes(&mut cx, &notes);
    on_the_highlights_tab(&view, vcx);
    type_note(&view, vcx, NOTE);
    update(&view, vcx, |v, _, cx| v.back_to_library(cx));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(2), cx));
    notes.has_the_note();
    on_the_highlights_tab(&view, vcx);
    assert_eq!(shown_note(&view, vcx).as_deref(), Some(NOTE));
}

#[test]
fn a_typed_note_is_stored_when_the_menu_of_another_book_opens() {
    for over_library in [true, false] {
        let mut cx = TestAppContext::single();
        let notes = Notes::default();
        let (view, vcx) = open_notes(&mut cx, &notes);
        on_the_highlights_tab(&view, vcx);
        type_note(&view, vcx, NOTE);
        update(&view, vcx, |v, _, cx| v.back_to_library(cx));
        update(&view, vcx, |v, _, cx| {
            if over_library {
                v.open_book_menu_over_library(BookId(2), cx);
            } else {
                let spot = ryn_ui::window::MenuSpot::Pointer(300, 300);
                v.open_book_menu(BookId(2), spot, cx);
            }
        });
        notes.has_the_note();
    }
}

/// Escape while the focus is in the list, not in the editor, closes the Highlights tab.
#[test]
fn a_typed_note_is_stored_when_the_highlights_tab_closes() {
    let mut cx = TestAppContext::single();
    let notes = Notes::default();
    let (view, vcx) = open_notes(&mut cx, &notes);
    on_the_highlights_tab(&view, vcx);
    type_note(&view, vcx, NOTE);
    update(&view, vcx, |v, window, cx| {
        v.focus_annotation(0, window, cx)
    });
    press(vcx, "escape");
    settle(vcx);
    assert!(!view.read_with(vcx, |v, _| v.annotations_open()));
    notes.has_the_note();
    on_the_highlights_tab(&view, vcx);
    assert_eq!(shown_note(&view, vcx).as_deref(), Some(NOTE));
}

/// The two libraries have books with the same IDs: the note goes to its own library.
#[test]
fn a_typed_note_is_stored_in_its_library_when_the_library_switches() {
    let mut cx = TestAppContext::single();
    let notes = Notes::default();
    let (view, vcx) = open_notes(&mut cx, &notes);
    in_the_notebook(&view, vcx);
    type_note(&view, vcx, NOTE);
    update(&view, vcx, |v, _, cx| {
        v.select_library(LibraryId("work".into()), cx)
    });
    notes.has_the_note();
}

#[test]
fn a_typed_note_that_is_not_stored_shows_again_in_its_editor() {
    let mut cx = TestAppContext::single();
    let notes = Notes::default();
    *notes.full.lock().unwrap() = true;
    let (view, vcx) = open_notes(&mut cx, &notes);
    in_the_notebook(&view, vcx);
    type_note(&view, vcx, NOTE);
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(2), cx));
    shows_book(&view, vcx, 2);
    let message = view.read_with(vcx, |v, _| v.state.notices.message.clone());
    assert_eq!(message.as_deref(), Some(FULL), "the toast says why");
    assert_eq!(editor_text(&view, vcx), None, "Walden has no typed note");

    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(1), cx));
    shows_book(&view, vcx, 1);
    assert_eq!(editor_text(&view, vcx).as_deref(), Some(NOTE));

    *notes.full.lock().unwrap() = false;
    update(&view, vcx, |v, window, cx| v.save_annotation(0, window, cx));
    notes.has_the_note();
    assert_eq!(editor_text(&view, vcx), None, "the saved editor closes");
}

/// Cancel drops the text. A field that the user emptied removes the note only with Return
/// or "Save note", as in the reader.
#[test]
fn a_cancelled_an_empty_or_an_unchanged_note_stores_nothing() {
    let mut cx = TestAppContext::single();
    let notes = Notes::default();
    let (view, vcx) = open_notes(&mut cx, &notes);
    in_the_notebook(&view, vcx);
    type_note(&view, vcx, NOTE);
    update(&view, vcx, |v, window, cx| {
        v.cancel_annotation_edit(0, window, cx)
    });
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(2), cx));
    assert_eq!(notes.stored(), vec![]);

    type_note(&view, vcx, "  ");
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(1), cx));
    assert_eq!(notes.stored(), vec![]);

    type_note(&view, vcx, NOTE);
    update(&view, vcx, |v, window, cx| v.save_annotation(0, window, cx));
    notes.has_the_note();
    update(&view, vcx, |v, window, cx| v.edit_annotation(0, window, cx));
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(2), cx));
    notes.has_the_note();
}

/// The highlights load again while a note editor is open, for example after the reader
/// changed the note. The editor stays with its older text. The user typed nothing there, so
/// the newer note stays.
#[test]
fn an_untouched_editor_does_not_store_its_text_over_a_newer_note() {
    let mut cx = TestAppContext::single();
    let notes = Notes::default();
    let (view, vcx) = open_notes(&mut cx, &notes);
    in_the_notebook(&view, vcx);
    type_note(&view, vcx, NOTE);
    update(&view, vcx, |v, window, cx| v.save_annotation(0, window, cx));
    update(&view, vcx, |v, window, cx| v.edit_annotation(0, window, cx));

    let newer = "Dorothea chooses.";
    let change = HighlightChange {
        note: Some(Some(newer.into())),
        ..Default::default()
    };
    PartialBackend::update_highlight(&notes, &home(), BookId(1), "mark of 1", &change)
        .expect("it stores");
    let stored = notes.stored();
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(1), cx));
    assert_eq!(shown_note(&view, vcx).as_deref(), Some(newer));
    assert_eq!(editor_text(&view, vcx).as_deref(), Some(NOTE), "it stays");

    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(2), cx));
    shows_book(&view, vcx, 2);
    assert_eq!(notes.stored(), stored, "nothing is stored");
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(1), cx));
    assert_eq!(shown_note(&view, vcx).as_deref(), Some(newer));
}

#[test]
fn a_note_that_opened_again_is_stored_by_the_next_leave_without_more_typing() {
    let mut cx = TestAppContext::single();
    let notes = Notes::default();
    *notes.full.lock().unwrap() = true;
    let (view, vcx) = open_notes(&mut cx, &notes);
    in_the_notebook(&view, vcx);
    type_note(&view, vcx, NOTE);
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(2), cx));
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(1), cx));
    assert_eq!(editor_text(&view, vcx).as_deref(), Some(NOTE));

    *notes.full.lock().unwrap() = false;
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(2), cx));
    notes.has_the_note();
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(1), cx));
    assert_eq!(shown_note(&view, vcx).as_deref(), Some(NOTE));
    assert_eq!(
        editor_text(&view, vcx),
        None,
        "the stored text opens no editor"
    );
}

/// The app quits, or the window closes, with the editor open: the library gets the note, once.
#[test]
fn a_typed_note_is_stored_when_the_app_quits_or_the_window_closes() {
    for quit in [true, false] {
        let mut cx = TestAppContext::single();
        let notes = Notes::default();
        let (view, vcx) = open_notes(&mut cx, &notes);
        in_the_notebook(&view, vcx);
        type_note(&view, vcx, NOTE);
        if quit {
            // The app context, not `vcx`: the quit frees the test context of the window.
            cx.quit();
        } else {
            drop(view);
            vcx.update(|window, _| window.remove_window());
            vcx.run_until_parked();
        }
        notes.has_the_note();
    }
}
