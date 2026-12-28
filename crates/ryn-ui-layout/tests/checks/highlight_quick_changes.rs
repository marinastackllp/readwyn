use std::time::Duration;

use crate::book_page_end_of_app::{show_highlights_tab, show_notebook};
use crate::common;
use crate::reader_note_end_of_app::end;

use common::{Shared, *};
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::HighlightColor::{Blue, Green, Pink, Yellow};
use ryn_api::*;
use ryn_ui::LibraryWindow;

type View = Entity<LibraryWindow>;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    Reader,
    Tab,
    Notebook,
    /// The first change in the reader, the next ones in the tab Highlights of the closed book.
    ReaderThenTab,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Change {
    Colour(HighlightColor),
    Note(&'static str),
    NoteWithoutSave(&'static str),
    Delete,
    Undo,
    CloseCard,
    /// The library has the first colour, and no page loaded it yet.
    AwaitStore,
}

use Change::*;

#[derive(Debug, Clone, Copy, PartialEq)]
enum End {
    Quit,
    CloseWindow,
}

type Kept = Vec<(HighlightColor, Option<String>)>;
type Case = fn(usize) -> (Vec<Change>, Kept);

/// The app of the test runs the background calls in a random order: in some rounds, the call of the
/// newest change comes first.
const EACH_ORDER: usize = 32;
/// For changes that show a fault in each order.
const FEW: usize = 4;

/// The rounds, and for each one the changes and what the library keeps after it. No round starts
/// with the colour that the round before it left.
const CASES: [(usize, Case); 9] = [
    (EACH_ORDER, |round| {
        let (first, last) = [(Pink, Blue), (Green, Yellow)][round % 2];
        (vec![Colour(first), Colour(last)], vec![(last, None)])
    }),
    (EACH_ORDER, |round| {
        let colour = [Pink, Green][round % 2];
        (vec![Colour(colour), Delete, Undo], vec![(colour, None)])
    }),
    (EACH_ORDER, |_| (vec![Colour(Pink), Delete], Vec::new())),
    (FEW, |_| {
        (vec![Colour(Pink), Colour(Yellow)], vec![(Yellow, None)])
    }),
    (FEW, |_| {
        let changes = vec![Colour(Pink), AwaitStore, Colour(Yellow)];
        (changes, vec![(Yellow, None)])
    }),
    (FEW, |round| {
        let (colour, note) = [(Pink, "tea"), (Green, "gulls")][round % 2];
        let kept = vec![(colour, Some(note.to_owned()))];
        (vec![Colour(colour), Note(note)], kept)
    }),
    (FEW, |round| {
        let (colour, note) = [(Pink, "tea"), (Green, "gulls")][round % 2];
        let kept = vec![(colour, Some(note.to_owned()))];
        (vec![Note(note), Colour(colour)], kept)
    }),
    (EACH_ORDER, |round| {
        let note = ["tea", "gulls"][round % 2];
        let kept = vec![(Yellow, Some(note.to_owned()))];
        (vec![Note(note), Delete, Undo], kept)
    }),
    (EACH_ORDER, |_| (vec![Note("tea"), Delete], Vec::new())),
];

const CASES_OF_THE_CLOSE: [(usize, Case); 1] = [(EACH_ORDER, |round| {
    let note = ["tea", "gulls"][round % 2];
    let kept = vec![(Yellow, Some(note.to_owned()))];
    (vec![NoteWithoutSave(note), Delete, Undo], kept)
})];

const CASES_OF_THE_CARD: [(usize, Case); 2] = [
    (FEW, |_| {
        let changes = vec![Colour(Pink), CloseCard, Colour(Yellow)];
        (changes, vec![(Yellow, None)])
    }),
    (FEW, |_| {
        let changes = vec![Colour(Pink), CloseCard, AwaitStore, Colour(Yellow)];
        (changes, vec![(Yellow, None)])
    }),
];

fn in_reader(view: &View, vcx: &mut VisualTestContext, change: Change) {
    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    // Not `update_reader`: it lets each store run.
    reader.update_in(vcx, |r, window, cx| {
        if !matches!(change, Undo | CloseCard) && r.model.marks.popover.is_none() {
            let highlight = r.model.pages.chapters[&0].highlights[0].clone();
            r.open_highlight(&highlight, cx);
        }
        match change {
            Colour(colour) => r.pick_color(colour, cx),
            Note(text) | NoteWithoutSave(text) => {
                r.edit_note(window, cx);
                r.set_note_text(text, cx);
                if matches!(change, Note(_)) {
                    r.save_note(cx);
                }
            }
            Delete => r.delete_highlight(cx),
            Undo => r.undo_delete(cx),
            CloseCard => r.model.marks.popover = None,
            AwaitStore => unreachable!("{change:?} is no change of the reader"),
        }
    });
}

fn in_window(view: &View, vcx: &mut VisualTestContext, change: Change) {
    view.update_in(vcx, |v, window, cx| match change {
        Colour(colour) => v.set_highlight_colour(0, colour, cx),
        Note(text) => {
            v.edit_annotation(0, window, cx);
            let editor = v.annotation_editor(0).expect("the editor is open");
            editor.update(cx, |editor, cx| editor.set_text(text, cx));
            v.save_annotation(0, window, cx);
        }
        Delete => v.delete_annotation(0, cx),
        Undo => v.undo_delete(cx),
        NoteWithoutSave(_) | CloseCard | AwaitStore => {
            unreachable!("{change:?} is no change of the page")
        }
    });
}

fn close_book(view: &View, vcx: &mut VisualTestContext) {
    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    reader.update(vcx, |r, cx| r.close_book(cx));
}

fn make(
    page: Page,
    changes: &[Change],
    view: &View,
    vcx: &mut VisualTestContext,
    library: &Library,
) {
    let before = library.kept();
    for (at, change) in changes.iter().enumerate() {
        if *change == Undo {
            // The message with "Undo" comes with the reply of the delete.
            settle(vcx);
        }
        if *change == AwaitStore {
            while library.kept() == before && vcx.executor().tick() {}
            continue;
        }
        match page {
            Page::Reader => in_reader(view, vcx, *change),
            Page::ReaderThenTab if at == 0 => {
                in_reader(view, vcx, *change);
                close_book(view, vcx);
            }
            _ => in_window(view, vcx, *change),
        }
    }
}

struct Library {
    details: Shared<BookDetail>,
    on_edit: OnCall,
}

impl Library {
    fn open(page: Page, cx: &mut TestAppContext) -> (View, &mut VisualTestContext, Library) {
        let mut fake = annotated_middlemarch(vec![anchored("tea", 5, 19, Yellow)]);
        // A book that opens again shows the highlights that the library has then.
        fake.places_details = true;
        let library = Library {
            details: fake.details.clone(),
            on_edit: fake.on_highlight_edit.clone(),
        };
        let (view, vcx) = open_highlighted(cx, fake);
        match page {
            Page::Reader => {}
            Page::ReaderThenTab => show_highlights_tab(&view, vcx),
            Page::Tab | Page::Notebook => {
                close_book(&view, vcx);
                settle(vcx);
                match page {
                    Page::Tab => show_highlights_tab(&view, vcx),
                    _ => show_notebook(&view, vcx),
                }
            }
        }
        (view, vcx, library)
    }

    fn kept(&self) -> Kept {
        let details = self.details.lock().unwrap();
        let kept = details[0].annotations.iter();
        kept.map(|a| (a.color, a.note.clone())).collect()
    }
}

fn wrong_while_the_app_runs(page: Page, closes: bool, rounds: usize, case: Case) -> Vec<String> {
    let mut cx = TestAppContext::single();
    let (view, vcx, library) = Library::open(page, &mut cx);
    let mut wrong = Vec::new();
    for round in 0..rounds {
        let is_closed = view.read_with(vcx, |v, _| v.reader.is_none());
        if is_closed && matches!(page, Page::Reader | Page::ReaderThenTab) {
            update(&view, vcx, |v, window, cx| v.open_reader(window, cx));
        }
        let (changes, kept) = case(round);
        make(page, &changes, &view, vcx, &library);
        if closes {
            close_book(&view, vcx);
        }
        settle(vcx);
        if library.kept() != kept {
            let stored = library.kept();
            wrong.push(format!(
                "{page:?}, closes: {closes}, round {round}, {changes:?}: {stored:?}"
            ));
        }
    }
    wrong
}

fn wrong_at_the_end(page: Page, how: End, case: Case) -> Option<String> {
    let mut cx = TestAppContext::single();
    let (view, vcx, library) = Library::open(page, &mut cx);
    // The end runs the stores in threads: a newer one can pass the slow one.
    let slow = || std::thread::sleep(Duration::from_millis(50));
    *library.on_edit.lock().unwrap() = Some(Box::new(slow));
    let (changes, kept) = case(0);
    make(page, &changes, &view, vcx, &library);
    end(how == End::Quit, view, vcx);
    let stored = library.kept();
    (stored != kept).then(|| format!("{page:?}, {how:?}, {changes:?}: {stored:?}"))
}

fn check(page: Page) {
    let mut wrong = Vec::new();
    let of_page: &[_] = match page {
        Page::Reader => &CASES_OF_THE_CARD,
        Page::ReaderThenTab => &CASES_OF_THE_CLOSE,
        Page::Tab | Page::Notebook => &[],
    };
    for &(rounds, case) in CASES.iter().chain(of_page) {
        let deletes_for_good = case(0).1.is_empty();
        if !deletes_for_good {
            wrong.extend(wrong_while_the_app_runs(page, false, rounds, case));
            if page == Page::Reader {
                wrong.extend(wrong_while_the_app_runs(page, true, rounds, case));
            }
        }
        for how in [End::Quit, End::CloseWindow] {
            wrong.extend(wrong_at_the_end(page, how, case));
        }
    }
    assert!(wrong.is_empty(), "the library kept:\n{}", wrong.join("\n"));
}

#[test]
fn the_library_keeps_each_of_two_quick_changes_of_a_highlight_in_the_reader() {
    check(Page::Reader);
}

#[test]
fn the_library_keeps_each_of_two_quick_changes_of_a_highlight_in_the_tab_highlights() {
    check(Page::Tab);
}

#[test]
fn the_library_keeps_each_of_two_quick_changes_of_a_highlight_in_the_notebook() {
    check(Page::Notebook);
}

#[test]
fn the_library_keeps_a_change_in_the_tab_highlights_after_one_in_the_closed_reader() {
    check(Page::ReaderThenTab);
}
