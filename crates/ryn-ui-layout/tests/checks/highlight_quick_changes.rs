use std::collections::HashSet;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::book_page_end_of_app::{show_highlights_tab, show_notebook};
use crate::common;
use crate::reader_note_end_of_app::end;

use common::{Shared, *};
use gpui::{Context, Entity, TestAppContext, VisualTestContext, Window};
use ryn_api::HighlightColor::{Blue, Green, Pink, Yellow};
use ryn_api::*;
use ryn_test_rules::waits::until_the_other_threads_wait;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::ReaderView;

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
    /// The library has the first change, and no page loaded it yet.
    AwaitStore,
}

use Change::*;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Then {
    Reads,
    ClosesBook,
    Quits,
    ClosesWindow,
}

type Kept = Option<(HighlightColor, Option<&'static str>)>;
type Case = (&'static [Change], Kept);

const COLOURS: Case = (&[Colour(Pink), Colour(Blue)], Some((Blue, None)));

const CASES: [Case; 7] = [
    COLOURS,
    (&[Colour(Pink), Colour(Yellow)], Some((Yellow, None))),
    (&[Colour(Pink), Note("tea")], Some((Pink, Some("tea")))),
    (&[Note("tea"), Colour(Pink)], Some((Pink, Some("tea")))),
    (&[Colour(Pink), Delete], None),
    (&[Note("tea"), Delete], None),
    (
        &[Colour(Pink), AwaitStore, Colour(Yellow)],
        Some((Yellow, None)),
    ),
];

const CASES_OF_THE_CARD: [Case; 2] = [
    (
        &[Colour(Pink), CloseCard, Colour(Yellow)],
        Some((Yellow, None)),
    ),
    (
        &[Colour(Pink), CloseCard, AwaitStore, Colour(Yellow)],
        Some((Yellow, None)),
    ),
];

/// The app of the test runs the background calls in a random order: of some highlights, the call
/// of the newest change comes first.
const COPIES: usize = 4;

/// For one highlight, one after the other: the next round shows a colour or a note that the round
/// before it did not leave.
type Rounds = [Case; 2];

const UNDO_AFTER_A_COLOUR: Rounds = [
    (&[Colour(Pink), Delete, Undo], Some((Pink, None))),
    (&[Colour(Green), Delete, Undo], Some((Green, None))),
];

const UNDO_AFTER_A_NOTE: Rounds = [
    (&[Note("tea"), Delete, Undo], Some((Yellow, Some("tea")))),
    (
        &[Note("gulls"), Delete, Undo],
        Some((Yellow, Some("gulls"))),
    ),
];

const UNDO_AFTER_THE_CLOSE: [Case; 1] = [(
    &[NoteWithoutSave("tea"), Delete, Undo],
    Some((Yellow, Some("tea"))),
)];

struct Marked {
    id: String,
    case: Case,
}

struct Library {
    details: Shared<BookDetail>,
    on_edit: OnHighlightEdit,
    on_rating: OnCall,
}

impl Library {
    fn open<'a>(
        page: Page,
        marked: &[&Marked],
        cx: &'a mut TestAppContext,
    ) -> (View, &'a mut VisualTestContext, Library) {
        let at =
            |(at, marked): (u32, &&Marked)| anchored(&marked.id, 30 * at + 5, 30 * at + 19, Yellow);
        let mut fake = annotated_middlemarch((0..).zip(marked).map(at).collect());
        // A book that opens again shows the highlights that the library has then.
        fake.places_details = true;
        let library = Library {
            details: fake.details.clone(),
            on_edit: fake.on_highlight_edit.clone(),
            on_rating: fake.on_rating.clone(),
        };
        let (view, vcx) = open_short_highlighted(cx, fake);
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

    fn kept(&self, id: &str) -> Option<(HighlightColor, Option<String>)> {
        let details = self.details.lock().unwrap();
        let kept = details[0].annotations.iter().find(|a| a.id == id);
        kept.map(|a| (a.color, a.note.clone()))
    }

    /// The library is slow with the first colour of each highlight: it ends after the newest change
    /// of the app, a rating, came to the library. A newer colour that does not wait for it passes it.
    /// The reply gets a message for each slow colour.
    fn is_slow(
        &self,
        view: &View,
        vcx: &mut VisualTestContext,
        colours: &[&Marked],
    ) -> Receiver<()> {
        let count = colours.len();
        let first = Mutex::new(colours.iter().map(|m| m.id.clone()).collect::<HashSet<_>>());
        let (newest, came) = channel();
        let came = Mutex::new(came);
        let (ends, ended) = channel();
        *self.on_edit.lock().unwrap() = Some(Arc::new(move |id| {
            let is_first = first.lock().unwrap().remove(id);
            if is_first {
                let came = came.lock().unwrap().recv_timeout(Duration::from_secs(10));
                came.unwrap();
                until_the_other_threads_wait();
                ends.send(()).unwrap();
            }
        }));
        *self.on_rating.lock().unwrap() = Some(Box::new(move || {
            (0..count).for_each(|_| newest.send(()).unwrap());
        }));
        view.update(vcx, |v, cx| v.set_rating(Some(4), cx));
        ended
    }
}

fn in_reader(
    r: &mut ReaderView,
    (id, change): (&str, Change),
    window: &mut Window,
    cx: &mut Context<ReaderView>,
) {
    let is_open = r.model.marks.popover.as_ref().is_some_and(|p| p.id == id);
    if !matches!(change, Undo | CloseCard) && !is_open {
        let highlights = &r.model.pages.chapters[&0].highlights;
        let highlight = highlights.iter().find(|h| h.id == id).unwrap().clone();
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
}

fn in_window(
    v: &mut LibraryWindow,
    (id, change): (&str, Change),
    window: &mut Window,
    cx: &mut Context<LibraryWindow>,
) {
    let loaded = v.state.book.loaded_annotations(BookId(1)).unwrap();
    let index = loaded.iter().position(|a| a.id == id);
    match (change, index) {
        (Colour(colour), Some(index)) => v.set_highlight_colour(index, colour, cx),
        (Note(text), Some(index)) => {
            v.edit_annotation(index, window, cx);
            let editor = v.annotation_editor(index).expect("the editor is open");
            editor.update(cx, |editor, cx| editor.set_text(text, cx));
            v.save_annotation(index, window, cx);
        }
        (Delete, Some(index)) => v.delete_annotation(index, cx),
        (Undo, None) => v.undo_delete(cx),
        _ => unreachable!("{change:?} of a highlight at {index:?} is no change of the page"),
    }
}

fn close_book(view: &View, vcx: &mut VisualTestContext) {
    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    reader.update(vcx, |r, cx| r.close_book(cx));
}

fn open_book(view: &View, vcx: &mut VisualTestContext) {
    if view.read_with(vcx, |v, _| v.reader.is_none()) {
        update(view, vcx, |v, window, cx| v.open_reader(window, cx));
    }
}

struct Changes<'a> {
    page: Page,
    view: &'a View,
    vcx: &'a mut VisualTestContext,
    library: &'a Library,
}

impl Changes<'_> {
    /// All changes up to one that waits come in one update of the window: no store runs between
    /// them, and the window draws one time.
    fn make<'m>(&mut self, changes: impl Iterator<Item = (&'m Marked, &'m [Change])>) {
        let changes: Vec<_> = changes
            .flat_map(|(of, changes)| changes.iter().map(|change| (of.id.as_str(), *change)))
            .collect();
        for changes in changes.chunk_by(|_, (_, next)| !matches!(next, Undo | AwaitStore)) {
            let changes = match changes {
                [(id, AwaitStore), changes @ ..] => {
                    let stores = || self.library.kept(id) == Some((Yellow, None));
                    while stores() && self.vcx.executor().tick() {}
                    changes
                }
                [(_, Undo), ..] => {
                    // The message with "Undo" comes with the reply of the delete.
                    settle(self.vcx);
                    changes
                }
                _ => changes,
            };
            self.view.update_in(self.vcx, |v, window, cx| {
                for change in changes {
                    match v.reader.clone() {
                        Some(r) => r.update(cx, |r, cx| in_reader(r, *change, window, cx)),
                        None => in_window(v, *change, window, cx),
                    }
                }
            });
        }
    }

    fn make_each(&mut self, marked: &[&Marked]) {
        if self.page != Page::ReaderThenTab {
            return self.make(marked.iter().map(|m| (*m, m.case.0)));
        }
        open_book(self.view, self.vcx);
        self.make(marked.iter().map(|m| (*m, &m.case.0[..1])));
        close_book(self.view, self.vcx);
        self.make(marked.iter().map(|m| (*m, &m.case.0[1..])));
    }
}

/// Each part has its own window in the pages of the library: a frame of them costs CPU time for
/// each highlight.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Part {
    Quick,
    Undone,
}

const ALL: &[Part] = &[Part::Quick, Part::Undone];

fn wrong(page: Page, then: Then, parts: &[Part]) -> Vec<String> {
    let of_page: &[_] = match page {
        Page::Reader => &CASES_OF_THE_CARD,
        _ => &[],
    };
    // At the end of the app, `Library::is_slow` sets the order: copies are not necessary.
    let at_end = matches!(then, Then::Quits | Then::ClosesWindow);
    let copies = std::iter::repeat_n(COLOURS, if at_end { 0 } else { COPIES - 1 });
    let quick = CASES
        .into_iter()
        .chain(of_page.iter().copied())
        .chain(copies);
    let quick: Vec<_> = match parts {
        // The changes after the last Undo, and the slow colour of `Library::is_slow`.
        [Part::Undone] => vec![COLOURS],
        _ => quick.collect(),
    };
    let quick: Vec<_> = (quick.into_iter().enumerate())
        .map(|(at, case)| Marked {
            id: format!("quick {at}"),
            case,
        })
        .collect();
    let mut undone: Vec<(_, &[Case])> = vec![
        ("colour", &UNDO_AFTER_A_COLOUR),
        ("note", &UNDO_AFTER_A_NOTE),
    ];
    if page == Page::ReaderThenTab {
        undone.push(("typed", &UNDO_AFTER_THE_CLOSE));
    }
    if !parts.contains(&Part::Undone) {
        undone.clear();
    }
    // `ReaderThenTab` has one round: a second round opens the book again and costs CPU time.
    let rounds = if at_end || page == Page::ReaderThenTab {
        0..1
    } else {
        0..2
    };
    let rounds: Vec<_> = rounds
        .flat_map(|round| undone.iter().map(move |(id, rounds)| (*id, rounds[round])))
        .map(|(id, case)| Marked {
            id: id.to_owned(),
            case,
        })
        .collect();

    let mut cx = TestAppContext::single();
    let marked: Vec<_> = quick.iter().chain(&rounds[..undone.len()]).collect();
    let (view, vcx, library) = Library::open(page, &marked, &mut cx);
    let mut wrong = Vec::new();
    let mut check = |marked: &Marked| {
        let (changes, expected) = marked.case;
        let kept = library.kept(&marked.id);
        let expected = expected.map(|(colour, note)| (colour, note.map(str::to_owned)));
        if kept != expected {
            wrong.push(format!(
                "{page:?}, {then:?}, {changes:?}: {kept:?} instead of {expected:?}"
            ));
        }
    };
    let mut changes = Changes {
        page,
        view: &view,
        vcx,
        library: &library,
    };
    // In the tab, the highlights of one round change together: a frame between them costs CPU time.
    // In the Notebook, only a store between them shows a change that does not wait for the older one.
    let together = match page {
        Page::Tab | Page::ReaderThenTab => undone.len().max(1),
        Page::Reader | Page::Notebook => 1,
    };
    let rounds: Vec<_> = rounds.chunks(together).collect();
    for (at, round) in rounds.iter().enumerate() {
        changes.make_each(&round.iter().collect::<Vec<_>>());
        // No `settle` after the last Undo: the next changes can come before its store.
        if at + 1 < rounds.len() {
            settle(changes.vcx);
            round.iter().for_each(&mut check);
        }
    }
    // A wait for a store runs the stores of all highlights.
    let (awaits, others): (Vec<_>, Vec<_>) =
        (quick.iter()).partition(|m| m.case.0.contains(&AwaitStore));
    if !awaits.is_empty() {
        changes.make_each(&awaits);
    }
    changes.make_each(&others);
    match then {
        Then::Reads => settle(vcx),
        Then::ClosesBook => {
            close_book(&view, vcx);
            settle(vcx);
        }
        Then::Quits | Then::ClosesWindow => {
            // The end of the app stores the notes before the colours, one at a time.
            let has_note = |m: &Marked| m.case.0.iter().any(|change| matches!(change, Note(_)));
            let colours: Vec<_> = others.into_iter().filter(|m| !has_note(m)).collect();
            let ended = library.is_slow(&view, vcx, &colours);
            end(then == Then::Quits, view, vcx);
            // The app does not wait for a colour that a newer one replaced.
            for _ in &colours {
                ended.recv_timeout(Duration::from_secs(10)).unwrap();
            }
            until_the_other_threads_wait();
        }
    }
    let last = rounds.last().copied().unwrap_or_default();
    quick.iter().chain(last).for_each(check);
    wrong
}

fn check(page: Page, then: Then, parts: &[Part]) {
    let wrong = wrong(page, then, parts);
    assert!(wrong.is_empty(), "the library kept:\n{}", wrong.join("\n"));
}

#[test]
fn the_library_keeps_each_of_two_quick_changes_of_a_highlight_in_the_reader() {
    check(Page::Reader, Then::Reads, ALL);
}

#[test]
fn the_close_of_the_book_keeps_each_of_two_quick_changes_of_a_highlight_in_the_reader() {
    check(Page::Reader, Then::ClosesBook, ALL);
}

#[test]
fn the_end_of_the_app_keeps_each_of_two_quick_changes_of_a_highlight_in_the_reader() {
    ryn_test_rules::own_process!();
    check(Page::Reader, Then::Quits, ALL);
}

#[test]
fn the_library_keeps_each_of_two_quick_changes_of_a_highlight_in_the_tab_highlights() {
    check(Page::Tab, Then::Reads, &[Part::Quick]);
}

#[test]
fn the_library_keeps_an_undo_of_a_highlight_in_the_tab_highlights() {
    check(Page::Tab, Then::Reads, &[Part::Undone]);
}

#[test]
fn the_end_of_the_app_keeps_each_of_two_quick_changes_of_a_highlight_in_the_notebook() {
    ryn_test_rules::own_process!();
    check(Page::Notebook, Then::ClosesWindow, &[Part::Quick]);
}

#[test]
fn the_end_of_the_app_keeps_an_undo_of_a_highlight_in_the_notebook() {
    ryn_test_rules::own_process!();
    check(Page::Notebook, Then::ClosesWindow, &[Part::Undone]);
}

#[test]
fn the_library_keeps_a_change_in_the_tab_highlights_after_one_in_the_closed_reader() {
    check(Page::ReaderThenTab, Then::Reads, &[Part::Quick]);
}

#[test]
fn the_library_keeps_an_undo_in_the_tab_highlights_after_a_change_in_the_closed_reader() {
    check(Page::ReaderThenTab, Then::Reads, &[Part::Undone]);
}

#[test]
fn the_end_of_the_app_keeps_a_change_in_the_tab_highlights_after_one_in_the_closed_reader() {
    ryn_test_rules::own_process!();
    check(Page::ReaderThenTab, Then::ClosesWindow, &[Part::Quick]);
}

#[test]
fn the_end_of_the_app_keeps_an_undo_in_the_tab_highlights_after_a_change_in_the_closed_reader() {
    ryn_test_rules::own_process!();
    check(Page::ReaderThenTab, Then::ClosesWindow, &[Part::Undone]);
}
