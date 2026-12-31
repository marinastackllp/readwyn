use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::common;
use crate::common::comic::comic_detail;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::ReaderPanel;

const TYPED: &str = "Read this again";

struct Elsewhere {
    details: Arc<Mutex<Vec<BookDetail>>>,
    version: Arc<Mutex<u64>>,
    updates_fail: Arc<Mutex<bool>>,
}

impl Elsewhere {
    fn of(backend: &Fake) -> Elsewhere {
        Elsewhere {
            details: backend.details.clone(),
            version: backend.version.clone(),
            updates_fail: backend.update_fails.clone(),
        }
    }

    fn open(
        cx: &mut TestAppContext,
        annotations: Vec<Annotation>,
    ) -> (Entity<LibraryWindow>, &mut VisualTestContext, Elsewhere) {
        let mut backend = annotated_middlemarch(annotations);
        backend.places_details = true;
        let elsewhere = Elsewhere::of(&backend);
        let (view, vcx) = open_short_highlighted(cx, backend);
        (view, vcx, elsewhere)
    }

    fn change(&self, vcx: &mut VisualTestContext, change: impl FnOnce(&mut BookDetail)) {
        change(&mut self.details.lock().unwrap()[0]);
        *self.version.lock().unwrap() += 1;
        vcx.executor().advance_clock(Duration::from_secs(2));
        settle(vcx);
    }

    fn note(&self) -> Option<String> {
        self.details.lock().unwrap()[0].annotations[0].note.clone()
    }
}

fn left() -> Annotation {
    anchored("left", 5, 19, HighlightColor::Yellow)
}

fn drawn(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<PlacedHighlight> {
    read_reader(view, vcx, |r| r.model.pages.chapters[&0].highlights.clone())
}

fn drawn_ids(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<String> {
    drawn(view, vcx).into_iter().map(|h| h.id).collect()
}

fn open_card(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    let highlight = drawn(view, vcx)[0].clone();
    update_reader(view, vcx, |r, _, cx| r.open_highlight(&highlight, cx));
}

fn type_note(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, text: &str) {
    open_card(view, vcx);
    update_reader(view, vcx, |r, window, cx| r.edit_note(window, cx));
    update_reader(view, vcx, |r, _, cx| r.set_note_text(text, cx));
}

fn card_note(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<Option<String>> {
    read_reader(view, vcx, |r| {
        r.model.marks.popover.as_ref().map(|p| p.note.clone())
    })
}

fn editor(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    let reader = view.read_with(vcx, |v, _| v.reader.clone())?;
    reader.read_with(vcx, |r, cx| {
        let editing = r.model.marks.popover.as_ref().is_some_and(|p| p.editing);
        editing.then(|| r.note_text(cx))
    })
}

#[test]
fn an_open_reader_shows_a_highlight_that_changes_elsewhere() {
    let mut cx = TestAppContext::single();
    let (view, vcx, elsewhere) = Elsewhere::open(&mut cx, vec![left()]);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ReaderPanel::Contents, cx)
    });
    elsewhere.change(vcx, |book| {
        book.annotations
            .push(anchored("new", 30, 40, HighlightColor::Pink));
    });
    assert_eq!(drawn_ids(&view, vcx), ["left", "new"]);
    let rows = read_reader(&view, vcx, |r| r.highlight_rows().len());
    assert_eq!(rows, 2, "the tab Highlights has it too");

    elsewhere.change(vcx, |book| {
        book.annotations[0].note = Some("Newer".into());
        book.annotations[0].color = HighlightColor::Blue;
    });
    let first = drawn(&view, vcx).remove(0);
    assert_eq!(first.note.as_deref(), Some("Newer"));
    assert_eq!(first.color, HighlightColor::Blue);

    elsewhere.change(vcx, |book| {
        book.annotations.remove(0);
    });
    assert_eq!(drawn_ids(&view, vcx), ["new"]);
}

#[test]
fn an_open_reader_shows_a_bookmark_that_changes_elsewhere() {
    let mut cx = TestAppContext::single();
    let (view, vcx, elsewhere) = Elsewhere::open(&mut cx, vec![]);
    let shown = |vcx: &mut VisualTestContext| read_reader(&view, vcx, |r| r.shown_bookmarks());
    assert!(shown(vcx).is_empty());
    elsewhere.change(vcx, |book| {
        book.bookmarks.push(Bookmark {
            id: "elsewhere".into(),
            position: ReadingPosition {
                chapter: "c.xhtml".into(),
                offset: 0,
            },
            title: None,
            text: String::new(),
            created: Timestamp::now(),
        });
    });
    assert_eq!(shown(vcx), ["elsewhere"]);
    assert!(vcx.debug_bounds("reader-ribbon").is_some());
    elsewhere.change(vcx, |book| book.bookmarks.clear());
    assert!(shown(vcx).is_empty());
}

#[test]
fn a_reply_from_before_a_bookmark_of_the_user_does_not_remove_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx, elsewhere) = Elsewhere::open(&mut cx, vec![]);
    let before = elsewhere.details.lock().unwrap()[0].clone();
    let library = view.read_with(vcx, |v, _| v.state.library.current.clone());
    let asked = update_reader(&view, vcx, |r, _, _| {
        r.model.begin_follow(&(library, 7)).expect("a read")
    });
    click_on(vcx, "reader-bookmark");
    let marked = read_reader(&view, vcx, |r| r.shown_bookmarks());
    assert_eq!(marked.len(), 1);
    let followed = update_reader(&view, vcx, |r, _, _| {
        r.model.apply_follow(&asked, Ok(before))
    });
    redraw(vcx);
    assert_eq!(followed, None);
    assert_eq!(read_reader(&view, vcx, |r| r.shown_bookmarks()), marked);
}

#[test]
fn a_selection_stays_when_a_highlight_changes_elsewhere() {
    let mut cx = TestAppContext::single();
    let (view, vcx, elsewhere) = Elsewhere::open(&mut cx, vec![left()]);
    update_reader(&view, vcx, |r, _, cx| r.select(50..70, cx));
    elsewhere.change(vcx, |book| {
        book.annotations[0].note = Some("A note takes room in the line".into());
    });
    assert!(drawn(&view, vcx)[0].note.is_some());
    let (selection, bar) = read_reader(&view, vcx, |r| {
        (r.model.marks.selection.clone(), r.popovers.selection_open)
    });
    assert_eq!(selection, Some(50..70));
    assert!(bar, "the bar of the selection stays");
}

#[test]
fn an_open_card_stays_and_follows_its_highlight() {
    let mut cx = TestAppContext::single();
    let (view, vcx, elsewhere) = Elsewhere::open(&mut cx, vec![left()]);
    open_card(&view, vcx);
    elsewhere.change(vcx, |book| {
        book.annotations[0].note = Some("Newer".into());
    });
    assert_eq!(card_note(&view, vcx), Some(Some("Newer".into())));

    elsewhere.change(vcx, |book| book.annotations.clear());
    assert_eq!(card_note(&view, vcx), Some(Some("Newer".into())));
    assert_eq!(drawn_ids(&view, vcx), ["left"], "the card has its place");
    press(vcx, "escape");
    settle(vcx);
    assert_eq!(card_note(&view, vcx), None);
    assert!(drawn_ids(&view, vcx).is_empty());
}

#[test]
fn a_text_that_the_user_types_stays() {
    let mut cx = TestAppContext::single();
    let (view, vcx, elsewhere) = Elsewhere::open(&mut cx, vec![left()]);
    type_note(&view, vcx, TYPED);
    elsewhere.change(vcx, |book| {
        book.annotations[0].note = Some("Newer".into());
    });
    assert_eq!(editor(&view, vcx).as_deref(), Some(TYPED));
    update_reader(&view, vcx, |r, _, cx| r.cancel_note(cx));
    assert_eq!(card_note(&view, vcx), Some(Some("Newer".into())));

    type_note(&view, vcx, TYPED);
    elsewhere.change(vcx, |book| book.annotations.clear());
    assert_eq!(editor(&view, vcx).as_deref(), Some(TYPED));
    *elsewhere.updates_fail.lock().unwrap() = true;
    click_on(vcx, "save-note");
    assert_eq!(
        editor(&view, vcx).as_deref(),
        Some(TYPED),
        "no store takes the text, so it stays in the editor"
    );
    press(vcx, "escape");
    settle(vcx);
    assert!(drawn_ids(&view, vcx).is_empty());
}

#[test]
fn a_text_that_no_store_took_comes_back_after_its_highlight_went_elsewhere() {
    let mut cx = TestAppContext::single();
    let (view, vcx, elsewhere) = Elsewhere::open(&mut cx, vec![left()]);
    *elsewhere.updates_fail.lock().unwrap() = true;
    type_note(&view, vcx, TYPED);
    elsewhere.change(vcx, |book| book.annotations.clear());
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ReaderPanel::Settings, cx)
    });
    assert_eq!(editor(&view, vcx), None);
    assert_eq!(drawn_ids(&view, vcx), ["left"], "the way to the text");
    open_card(&view, vcx);
    update_reader(&view, vcx, |r, window, cx| r.edit_note(window, cx));
    assert_eq!(editor(&view, vcx).as_deref(), Some(TYPED));
}

#[test]
fn an_editor_without_a_change_does_not_replace_a_newer_note() {
    let mut cx = TestAppContext::single();
    let mut old = left();
    old.note = Some("Old".into());
    let (view, vcx, elsewhere) = Elsewhere::open(&mut cx, vec![old]);
    type_note(&view, vcx, "Old");
    elsewhere.change(vcx, |book| {
        book.annotations[0].note = Some("Newer".into());
    });
    click_on(vcx, "save-note");
    assert_eq!(editor(&view, vcx), None);
    assert_eq!(elsewhere.note().as_deref(), Some("Newer"));
}

#[test]
fn the_delete_of_a_highlight_that_went_elsewhere_says_no_error() {
    let mut cx = TestAppContext::single();
    let (view, vcx, elsewhere) = Elsewhere::open(&mut cx, vec![left()]);
    open_card(&view, vcx);
    elsewhere.change(vcx, |book| book.annotations.clear());
    update_reader(&view, vcx, |r, _, cx| r.delete_highlight(cx));
    assert!(drawn_ids(&view, vcx).is_empty());
    let notice = read_reader(&view, vcx, |r| r.model.doc.notices.shown().is_some());
    assert!(!notice);
}

#[test]
fn an_open_comic_shows_a_bookmark_that_changes_elsewhere() {
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![comic_detail()]);
    let comic = one_page_comic();
    let position = comic.position_of(0);
    backend.comic = Some(comic);
    let elsewhere = Elsewhere::of(&backend);
    let (view, vcx) = open(&mut cx, backend, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, window, cx| {
        v.select_book(BookId(1), cx);
        v.open_reader(window, cx);
    });
    settle(vcx);
    let comic = view.read_with(vcx, |v, _| v.comic.clone().expect("the comic is open"));
    let shown = |vcx: &mut VisualTestContext| comic.read_with(vcx, |c, _| c.shown_bookmarks());
    assert!(shown(vcx).is_empty());
    elsewhere.change(vcx, |book| {
        book.bookmarks.push(Bookmark {
            id: "elsewhere".into(),
            position,
            title: None,
            text: String::new(),
            created: Timestamp::now(),
        });
    });
    assert_eq!(shown(vcx), ["elsewhere"]);
    assert!(vcx.debug_bounds("comic-ribbon-0").is_some());
    elsewhere.change(vcx, |book| book.bookmarks.clear());
    assert!(shown(vcx).is_empty());
}
