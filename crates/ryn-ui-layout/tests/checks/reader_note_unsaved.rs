use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Context, Entity, TestAppContext, VisualTestContext, Window, px};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::{ReaderPanel, ReaderView};
use ryn_view::state::BookTab;

use crate::reader_note_end_of_app::end;

const TYPED: &str = "Read this again";
const OFFLINE: &str = "The note was not saved. The other computer is offline.";
const BOTH: &str = "Newer\n\nRead this again";

struct Offline {
    details: Arc<Mutex<Vec<BookDetail>>>,
    fails: Arc<Mutex<bool>>,
    lists_fail: Arc<Mutex<bool>>,
    places_fail: Arc<Mutex<bool>>,
    chapter_failures: Arc<Mutex<HashMap<u32, u32>>>,
}

impl Offline {
    fn open(
        cx: &mut TestAppContext,
        annotations: Vec<Annotation>,
    ) -> (Entity<LibraryWindow>, &mut VisualTestContext, Offline) {
        let mut backend = annotated_middlemarch(annotations);
        backend.places_details = true;
        let offline = Offline {
            details: backend.details.clone(),
            fails: backend.update_fails.clone(),
            lists_fail: backend.lists_fail.clone(),
            places_fail: backend.places_fail.clone(),
            chapter_failures: backend.chapter_failures.clone(),
        };
        offline.fail(true);
        *backend.opening.lock().unwrap() = Some(Ok(FileOpening::Outside(Box::new(OpenFile {
            id: FileId(9),
            copy: "/cache/opened-files/9/Frankenstein.epub".into(),
            content: FileContent::Book(reader_book(
                "Frankenstein",
                &chapter(PROSE, PARAGRAPHS, vec![]),
                1,
            )),
        }))));
        let (view, vcx) = open_short_highlighted(cx, backend);
        (view, vcx, offline)
    }

    fn fail(&self, fails: bool) {
        *self.fails.lock().unwrap() = fails;
    }

    fn notes(&self) -> Vec<Option<String>> {
        let details = self.details.lock().unwrap();
        let notes = details[0].annotations.iter().map(|a| a.note.clone());
        notes.collect()
    }

    fn newest_note(&self) -> Option<String> {
        self.notes().pop().expect("a highlight")
    }
}

fn left() -> Vec<Annotation> {
    vec![anchored("left", 5, 19, HighlightColor::Yellow)]
}

fn open_editor(r: &mut ReaderView, window: &mut Window, cx: &mut Context<ReaderView>) {
    let highlight = r.model.pages.chapters[&0].highlights[0].clone();
    r.open_highlight(&highlight, cx);
    r.edit_note(window, cx);
}

fn edit(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update_reader(view, vcx, open_editor);
}

/// [`edit`] and [`type_note`] with one draw of the window.
fn write_note(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, text: &str) {
    update_reader(view, vcx, |r, window, cx| {
        open_editor(r, window, cx);
        r.set_note_text(text, cx);
    });
}

fn write_first_note(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    makes_highlight: bool,
) {
    if !makes_highlight {
        return write_note(view, vcx, TYPED);
    }
    update_reader(view, vcx, |r, window, cx| {
        r.select(40..60, cx);
        r.edit_note(window, cx);
    });
    // The editor of a new highlight opens when the library has the highlight.
    type_note(view, vcx, TYPED);
}

fn open_reader_again(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, window, cx| v.open_reader(window, cx));
}

fn type_note(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, text: &str) {
    update_reader(view, vcx, |r, _, cx| r.set_note_text(text, cx));
}

fn editor(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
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
    let mut cx = TestAppContext::single();
    let (view, vcx, offline) = Offline::open(&mut cx, left());
    for new in [false, true] {
        offline.fail(true);
        write_first_note(&view, vcx, new);
        click_on(vcx, "save-note");
        assert_eq!(offline.newest_note(), None, "new: {new}");
        assert_eq!(editor(&view, vcx).as_deref(), Some(TYPED), "new: {new}");
        assert_eq!(reader_message(&view, vcx).as_deref(), Some(OFFLINE));
        assert!(
            focused(vcx).is_some_and(|(role, _)| role == Role::MultilineTextInput),
            "new: {new}: {:?}",
            focused(vcx)
        );
        offline.fail(false);
        click_on(vcx, "save-note");
        assert_eq!(offline.newest_note().as_deref(), Some(TYPED), "new: {new}");
        assert_eq!(editor(&view, vcx), None, "new: {new}");
    }
}

type Way = fn(&Entity<LibraryWindow>, &mut VisualTestContext);

#[test]
fn a_typed_note_whose_store_fails_is_in_the_next_editor() {
    assert_the_next_editor_has_the_text(&[
        ("press beside", |_, vcx| press_beside(vcx)),
        ("jump and back", |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.go_to(0, 2200, cx));
            update_reader(view, vcx, |r, _, cx| r.go_to(0, 0, cx));
        }),
        ("panel", |view, vcx| {
            update_reader(view, vcx, |r, _, cx| {
                r.toggle_panel(ReaderPanel::Settings, cx)
            })
        }),
    ]);
}

#[test]
fn a_typed_note_whose_store_fails_at_the_close_is_in_the_editor_of_the_next_open() {
    assert_the_next_editor_has_the_text(&[
        ("close of the book", |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.close_book(cx));
            let message = view.read_with(vcx, |v, _| v.state.notices.message.clone());
            assert_eq!(message.as_deref(), Some(OFFLINE), "the window says it");
            open_reader_again(view, vcx);
        }),
        ("close while Save note stores", |view, vcx| {
            update_reader(view, vcx, |r, _, cx| {
                r.save_note(cx);
                r.close_book(cx);
            });
            let message = view.read_with(vcx, |v, _| v.state.notices.message.clone());
            assert_eq!(message.as_deref(), Some(OFFLINE), "the window says it");
            open_reader_again(view, vcx);
        }),
    ]);
}

#[test]
fn a_typed_note_whose_store_fails_at_the_open_of_a_file_is_in_the_next_editor() {
    assert_the_next_editor_has_the_text(&[("another file", |view, vcx| {
        update(view, vcx, |v, _, cx| {
            v.open_book_files(vec!["/Downloads/Frankenstein.epub".into()], cx)
        });
        assert_eq!(reader_message(view, vcx).as_deref(), Some(OFFLINE));
        update_reader(view, vcx, |r, _, cx| r.close_book(cx));
        open_reader_again(view, vcx);
    })]);
}

fn assert_the_next_editor_has_the_text(ways: &[(&str, Way)]) {
    let mut cx = TestAppContext::single();
    let (view, vcx, offline) = Offline::open(&mut cx, left());
    for &(typed, end) in ways {
        let before = offline.newest_note();
        offline.fail(true);
        write_note(&view, vcx, typed);
        end(&view, vcx);
        assert_eq!(editor(&view, vcx), None, "{typed}");
        assert_eq!(offline.newest_note(), before, "{typed}");
        edit(&view, vcx);
        assert_eq!(editor(&view, vcx).as_deref(), Some(typed));
        offline.fail(false);
        update_reader(&view, vcx, |r, _, cx| r.save_note(cx));
        assert_eq!(offline.newest_note().as_deref(), Some(typed));
    }
}

const LIST: &str = "The list of books was not updated. The disk is full.";

/// In some of the orders, the book page reads the details before the close stores the note. Each
/// round has its own order.
fn assert_the_close_shows_its_end(note_fails: bool, rounds: usize) {
    let mut cx = TestAppContext::single();
    let (view, vcx, offline) = Offline::open(&mut cx, left());
    offline.fail(note_fails);
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Highlights, window, cx)
    });
    for round in 0..rounds {
        let typed = format!("{TYPED}, round {round}");
        write_note(&view, vcx, &typed);
        *offline.lists_fail.lock().unwrap() = true;
        update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
        let shown = view.read_with(vcx, |v, _| {
            let row = v.state.book.dialog_annotation(0);
            let note = row.expect("the row of the highlight").note.clone();
            (v.state.notices.message.clone(), note)
        });
        let expected = if note_fails {
            (Some(format!("{OFFLINE} {LIST}")), None)
        } else {
            (Some(LIST.to_owned()), Some(typed))
        };
        assert_eq!(shown, expected, "round {round}");
        *offline.lists_fail.lock().unwrap() = false;
        update(&view, vcx, |v, window, cx| {
            v.state.notices.message = None;
            v.open_reader(window, cx);
        });
    }
}

type Leave = fn(&Entity<LibraryWindow>, &mut VisualTestContext);

const LEAVES: [(&str, Leave); 2] = [
    ("close of the book", |view, vcx| {
        update_reader(view, vcx, |r, _, cx| r.close_book(cx))
    }),
    ("another file", |view, vcx| {
        update(view, vcx, |v, _, cx| {
            v.open_book_files(vec!["/Downloads/Frankenstein.epub".into()], cx)
        })
    }),
];

fn shown_message(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    if view.read_with(vcx, |v, _| v.reader.is_some()) {
        return reader_message(view, vcx);
    }
    view.read_with(vcx, |v, _| v.state.notices.message.clone())
}

#[test]
fn an_emptied_note_whose_store_fails_says_so_after_the_book_closed() {
    let mut cx = TestAppContext::single();
    let mut noted = left();
    noted[0].note = Some("Old".into());
    let (view, vcx, offline) = Offline::open(&mut cx, noted);
    edit(&view, vcx);
    type_note(&view, vcx, "");
    update_reader(&view, vcx, |r, _, cx| {
        r.save_note(cx);
        r.close_book(cx);
    });
    assert_eq!(offline.newest_note().as_deref(), Some("Old"));
    assert_eq!(shown_message(&view, vcx).as_deref(), Some(OFFLINE));
}

#[test]
fn a_place_and_a_note_that_fail_at_one_close_both_say_so() {
    for (way, leave) in LEAVES {
        let mut cx = TestAppContext::single();
        let (view, vcx, offline) = Offline::open(&mut cx, left());
        *offline.places_fail.lock().unwrap() = true;
        update_reader(&view, vcx, |r, _, cx| r.next_page(cx));
        update_reader(&view, vcx, |r, _, cx| r.previous_page(cx));
        edit(&view, vcx);
        type_note(&view, vcx, TYPED);
        leave(&view, vcx);
        let both = format!("Your place was not saved. The drive is away. {OFFLINE}");
        assert_eq!(shown_message(&view, vcx), Some(both), "{way}");
    }
}

/// The stored note loads the list again, and that load fails after the message of the close.
#[test]
fn a_place_that_fails_shows_also_if_the_list_fails_again_after_the_close() {
    let mut cx = TestAppContext::single();
    let (view, vcx, offline) = Offline::open(&mut cx, left());
    offline.fail(false);
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Highlights, window, cx)
    });
    *offline.places_fail.lock().unwrap() = true;
    update_reader(&view, vcx, |r, _, cx| r.next_page(cx));
    update_reader(&view, vcx, |r, _, cx| r.previous_page(cx));
    edit(&view, vcx);
    type_note(&view, vcx, TYPED);
    *offline.lists_fail.lock().unwrap() = true;
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    settle(vcx);
    assert_eq!(offline.newest_note().as_deref(), Some(TYPED));
    let both = format!("Your place was not saved. The drive is away. {LIST}");
    assert_eq!(shown_message(&view, vcx), Some(both));
}

#[test]
fn the_failure_of_a_note_shows_also_if_the_list_of_books_fails_at_the_close() {
    assert_the_close_shows_its_end(true, 2);
}

#[test]
fn a_stored_note_shows_also_if_the_list_of_books_fails_at_the_close() {
    // If the row does not follow the store, only the third round fails.
    assert_the_close_shows_its_end(false, 6);
}

#[test]
fn cancel_and_escape_drop_a_note_whose_store_failed() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _offline) = Offline::open(&mut cx, left());
    for escape in [false, true] {
        write_note(&view, vcx, TYPED);
        click_on(vcx, "save-note");
        assert_eq!(editor(&view, vcx).as_deref(), Some(TYPED));
        cancel(&view, vcx, escape);
        assert_eq!(editor(&view, vcx), None, "escape: {escape}");
        edit(&view, vcx);
        assert_eq!(editor(&view, vcx).as_deref(), Some(""), "escape: {escape}");
        cancel(&view, vcx, escape);
    }
}

fn cancel(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, escape: bool) {
    if escape {
        press(vcx, "escape");
    } else {
        update_reader(view, vcx, |r, _, cx| r.cancel_note(cx));
    }
}

pub fn beside_the_editor(vcx: &mut VisualTestContext) -> gpui::Point<gpui::Pixels> {
    let spread = bounds(vcx, "reader-spread");
    let at = gpui::point(spread.right() - px(4.), spread.center().y);
    // The press area of the page slider reaches over the end of the page.
    for control in ["reader-track", "reader-next"] {
        assert!(
            !bounds(vcx, control).contains(&at),
            "{control} is at {at:?}"
        );
    }
    at
}

fn press_beside(vcx: &mut VisualTestContext) {
    let at = beside_the_editor(vcx);
    vcx.simulate_click(at, gpui::Modifiers::none());
    settle(vcx);
}

fn change_in_the_notebook(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    offline: &Offline,
    (typed, newer): (&str, &str),
) {
    let before = offline.newest_note();
    offline.fail(true);
    write_note(view, vcx, typed);
    update_reader(view, vcx, |r, _, cx| r.close_book(cx));
    assert_eq!(offline.newest_note(), before);
    offline.fail(false);
    update(view, vcx, |v, _, cx| {
        v.go(ryn_view::state::Screen::Notebook, cx)
    });
    update(view, vcx, |v, window, cx| {
        v.edit_annotation(0, window, cx);
        let editor = v.annotation_editor(0).expect("the note editor");
        editor.update(cx, |input, cx| input.set_text(newer, cx));
        v.save_annotation(0, window, cx);
    });
    assert_eq!(offline.newest_note().as_deref(), Some(newer));
    open_reader_again(view, vcx);
}

enum Then {
    NewerThenBoth,
    Newer,
    Both,
}

#[test]
fn a_kept_text_that_the_user_leaves_never_replaces_a_newer_note_of_the_notebook() {
    assert_the_newer_note_stays(&[
        (
            "press beside",
            |_, vcx| press_beside(vcx),
            Then::NewerThenBoth,
        ),
        (
            "Back",
            |view, vcx| update_reader(view, vcx, |r, _, cx| r.close(cx)),
            Then::NewerThenBoth,
        ),
    ]);
}

#[test]
fn a_kept_text_that_the_user_drops_never_replaces_a_newer_note_of_the_notebook() {
    assert_the_newer_note_stays(&[
        ("Escape", |view, vcx| cancel(view, vcx, true), Then::Newer),
        ("Cancel", |view, vcx| cancel(view, vcx, false), Then::Newer),
    ]);
}

#[test]
fn a_kept_text_that_the_user_saves_stays_with_a_newer_note_of_the_notebook() {
    assert_the_newer_note_stays(&[("Save note", |_, vcx| click_on(vcx, "save-note"), Then::Both)]);
}

fn assert_the_newer_note_stays(ways: &[(&str, Way, Then)]) {
    let mut cx = TestAppContext::single();
    let (view, vcx, offline) = Offline::open(&mut cx, left());
    for (way, end, then) in ways {
        let (typed, newer) = (format!("Typed: {way}"), format!("Newer: {way}"));
        let both = format!("{newer}\n\n{typed}");
        change_in_the_notebook(&view, vcx, &offline, (&typed, &newer));
        edit(&view, vcx);
        assert_eq!(editor(&view, vcx).as_ref(), Some(&both), "{way}");
        end(&view, vcx);
        assert_eq!(editor(&view, vcx), None, "{way}");
        let (stored, next) = match then {
            Then::NewerThenBoth => (&newer, &both),
            Then::Newer => (&newer, &newer),
            Then::Both => (&both, &both),
        };
        assert_eq!(offline.newest_note().as_ref(), Some(stored), "{way}");
        if view.read_with(vcx, |v, _| v.reader.is_none()) {
            open_reader_again(&view, vcx);
        }
        edit(&view, vcx);
        assert_eq!(editor(&view, vcx).as_ref(), Some(next), "{way}");
        cancel(&view, vcx, false);
    }
}

fn note_after_the_end_of_the_app(quit: bool, typed: Option<&str>) -> Option<String> {
    let mut cx = TestAppContext::single();
    let (view, vcx, offline) = Offline::open(&mut cx, left());
    change_in_the_notebook(&view, vcx, &offline, (TYPED, "Newer"));
    edit(&view, vcx);
    assert_eq!(editor(&view, vcx).as_deref(), Some(BOTH));
    if let Some(text) = typed {
        type_note(&view, vcx, text);
    }
    end(quit, view, vcx);
    offline.newest_note()
}

#[test]
fn a_quit_stores_both_texts() {
    let stored = note_after_the_end_of_the_app(true, None);
    assert_eq!(stored.as_deref(), Some(BOTH));
}

#[test]
fn the_close_of_the_window_stores_the_changed_text_of_both() {
    let changed = Some("Newer, again");
    let stored = note_after_the_end_of_the_app(false, changed);
    assert_eq!(stored.as_deref(), changed);
}

#[test]
fn cancel_of_the_first_note_after_a_failure_removes_its_highlight() {
    let mut cx = TestAppContext::single();
    let (view, vcx, offline) = Offline::open(&mut cx, left());
    for escape in [false, true] {
        for new in [false, true] {
            write_first_note(&view, vcx, new);
            click_on(vcx, "save-note");
            assert_eq!(editor(&view, vcx).as_deref(), Some(TYPED));
            assert_eq!(offline.notes().len(), 1 + usize::from(new));
            cancel(&view, vcx, escape);
            let notes = offline.notes();
            assert_eq!(notes, [None], "escape: {escape}, new: {new}");
        }
    }
}

#[test]
fn a_failed_store_at_the_close_keeps_the_undo_of_a_delete() {
    assert_the_close_keeps_the_undo(false);
}

#[test]
fn a_failed_store_of_a_saved_note_at_the_close_keeps_the_undo_of_a_delete() {
    assert_the_close_keeps_the_undo(true);
}

fn assert_the_close_keeps_the_undo(saved: bool) {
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
    write_note(&view, vcx, TYPED);
    update_reader(&view, vcx, |r, _, cx| {
        if saved {
            r.save_note(cx);
        }
        r.close_book(cx);
    });
    vcx.executor()
        .advance_clock(std::time::Duration::from_secs(20));
    settle(vcx);
    let message =
        |vcx: &mut VisualTestContext| view.read_with(vcx, |v, _| v.state.notices.message.clone());
    assert_eq!(message(vcx).as_deref(), Some(OFFLINE), "saved: {saved}");
    assert!(find_node(vcx, Role::Button, "Undo").is_none());
    click_on(vcx, "toast-dismiss");
    assert_eq!(message(vcx).as_deref(), Some("Highlight deleted."));
    click_on(vcx, "undo-delete");
    let stored = offline.details.lock().unwrap()[0].annotations.clone();
    assert_eq!(stored.last(), Some(&gulls));
    open_reader_again(&view, vcx);
    edit(&view, vcx);
    assert_eq!(editor(&view, vcx).as_deref(), Some(TYPED), "the text stays");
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
    write_note(&view, vcx, TYPED);
    click_on(vcx, "save-note");
    assert_eq!(library.newest_note().as_deref(), Some(TYPED));
    edit(&view, vcx);
    assert_eq!(editor(&view, vcx).as_deref(), Some(TYPED));
    type_note(&view, vcx, "Read this again, slowly");
    click_on(vcx, "save-note");
    assert_eq!(
        library.newest_note().as_deref(),
        Some("Read this again, slowly")
    );
}

#[test]
fn a_note_saved_on_an_old_page_goes_below_the_newer_note_and_the_page_shows_both() {
    let mut cx = TestAppContext::single();
    let (view, vcx, library) = open_without_a_later_chapter(&mut cx);
    write_note(&view, vcx, TYPED);
    library.details.lock().unwrap()[0].annotations[0].note = Some("Newer".into());
    click_on(vcx, "save-note");
    assert_eq!(library.newest_note().as_deref(), Some(BOTH));
    edit(&view, vcx);
    assert_eq!(editor(&view, vcx).as_deref(), Some(BOTH));
    type_note(&view, vcx, "Newest");
    click_on(vcx, "save-note");
    assert_eq!(library.newest_note().as_deref(), Some("Newest"));
}
