use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::common;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::reader::unsaved::NoteStore;
use ryn_view::state::BookTab;

const TYPED: &str = "Read this again";
const WAIT: Duration = Duration::from_secs(30);

pub struct Computer {
    details: Arc<Mutex<Vec<BookDetail>>>,
    fails: Arc<Mutex<bool>>,
    waiting: common::Shared<WaitingNote>,
    pub disk_is_full: Arc<Mutex<bool>>,
    pub refused_note: Arc<Mutex<Option<String>>>,
    pub jobs: common::Shared<Job>,
}

impl Computer {
    pub fn start(
        cx: &mut TestAppContext,
    ) -> (Entity<LibraryWindow>, &mut VisualTestContext, Computer) {
        let yellow = anchored("left", 5, 19, HighlightColor::Yellow);
        let backend = annotated_middlemarch(vec![yellow]);
        let computer = Computer {
            details: backend.details.clone(),
            fails: backend.update_fails.clone(),
            waiting: backend.waiting_notes.clone(),
            disk_is_full: backend.waiting_notes_fail.clone(),
            refused_note: backend.refused_note.clone(),
            jobs: backend.jobs.clone(),
        };
        let (view, vcx) = open_highlighted(cx, backend);
        (view, vcx, computer)
    }

    pub fn fail(&self, fails: bool) {
        *self.fails.lock().unwrap() = fails;
    }

    pub fn note(&self) -> Option<String> {
        self.details.lock().unwrap()[0].annotations[0].note.clone()
    }

    pub fn set_note(&self, note: &str) {
        self.details.lock().unwrap()[0].annotations[0].note = Some(note.to_owned());
    }

    pub fn waiting(&self) -> Vec<Option<String>> {
        let waiting = self.waiting.lock().unwrap();
        waiting.iter().map(|note| note.text.clone()).collect()
    }
}

pub fn type_note(
    computer: &Computer,
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    text: &str,
) {
    let mut highlight = read_reader(view, vcx, |r| {
        r.model.pages.chapters[&0].highlights[0].clone()
    });
    highlight.note = computer.note();
    update_reader(view, vcx, |r, _, cx| r.open_highlight(&highlight, cx));
    update_reader(view, vcx, |r, window, cx| r.edit_note(window, cx));
    update_reader(view, vcx, |r, _, cx| r.set_note_text(text, cx));
}

pub fn end(quit: bool, view: Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    drop(view);
    if quit {
        // A clone: the quit frees `vcx`.
        let app = vcx.cx.clone();
        app.quit();
    } else {
        vcx.update(|window, _| window.remove_window());
        vcx.run_until_parked();
    }
}

type Way = fn(&Entity<LibraryWindow>, &mut VisualTestContext);

#[test]
fn a_note_whose_store_fails_at_the_end_of_the_app_is_stored_at_the_next_start() {
    let ways: [(&str, Way); 3] = [
        ("open editor", |_, _| {}),
        ("Save note", |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.save_note(cx));
        }),
        ("the book closed", |view, vcx| {
            update_reader(view, vcx, |r, _, cx| r.close_book(cx));
        }),
    ];
    for (way, before) in ways {
        for quit in [true, false] {
            let mut cx = TestAppContext::single();
            let (view, vcx, computer) = Computer::start(&mut cx);
            computer.fail(true);
            type_note(&computer, &view, vcx, TYPED);
            before(&view, vcx);
            end(quit, view, vcx);
            assert_eq!(computer.note(), None, "{way}, quit: {quit}");
            let typed = Some(TYPED.to_owned());
            assert_eq!(computer.waiting(), [typed], "{way}, quit: {quit}");

            let mut next = annotated_middlemarch(vec![]);
            next.details = computer.details.clone();
            next.waiting_notes = computer.waiting.clone();
            let mut cx = TestAppContext::single();
            let (_view, _vcx) = open_highlighted(&mut cx, next);
            assert_eq!(
                computer.note().as_deref(),
                Some(TYPED),
                "{way}, quit: {quit}"
            );
        }
    }
}

#[test]
fn a_note_whose_store_did_not_end_is_stored_before_the_app_ends() {
    for (text, stored) in [(TYPED, Some(TYPED)), ("", None)] {
        for close_book in [false, true] {
            for quit in [true, false] {
                let mut cx = TestAppContext::single();
                let (view, vcx, computer) = Computer::start(&mut cx);
                if text.is_empty() {
                    type_note(&computer, &view, vcx, "Old");
                    update_reader(&view, vcx, |r, _, cx| r.save_note(cx));
                    assert_eq!(computer.note().as_deref(), Some("Old"));
                }
                let before = computer.note();
                let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader"));
                type_note(&computer, &view, vcx, text);
                // Not `update_reader`: it waits for the store.
                reader.update_in(vcx, |r, _, cx| {
                    r.save_note(cx);
                    if close_book {
                        r.close_book(cx);
                    }
                });
                drop(reader);
                assert_eq!(computer.note(), before, "the store must not have run yet");
                end(quit, view, vcx);
                let way = format!("{text:?}, quit: {quit}, closed: {close_book}");
                assert_eq!(computer.note().as_deref(), stored, "{way}");
                assert!(computer.waiting().is_empty(), "{way}");
            }
        }
    }
}

#[test]
fn a_note_that_a_press_beside_the_editor_saves_is_stored_before_the_app_ends() {
    for quit in [true, false] {
        let mut cx = TestAppContext::single();
        let (view, vcx, computer) = Computer::start(&mut cx);
        type_note(&computer, &view, vcx, TYPED);
        let spread = bounds(vcx, "reader-spread");
        let beside = gpui::point(spread.right() - gpui::px(4.), spread.center().y);
        let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader"));
        // Not `simulate_click`: it waits for the store.
        reader.update_in(vcx, |r, window, cx| r.mouse_down(beside, window, cx));
        let is_open = reader.read_with(vcx, |r, _| r.model.marks.popover.is_some());
        assert!(!is_open, "the press closes the editor");
        drop(reader);
        assert_eq!(computer.note(), None, "the store must not have run yet");
        end(quit, view, vcx);
        assert_eq!(computer.note().as_deref(), Some(TYPED), "quit: {quit}");
        assert!(computer.waiting().is_empty(), "quit: {quit}");
    }
}

#[test]
fn a_text_that_the_user_took_back_is_not_stored_at_the_end() {
    for back in ["Stored", ""] {
        for close_book in [true, false] {
            let mut cx = TestAppContext::single();
            let (view, vcx, computer) = Computer::start(&mut cx);
            type_note(&computer, &view, vcx, "Stored");
            update_reader(&view, vcx, |r, _, cx| r.save_note(cx));
            computer.fail(true);
            type_note(&computer, &view, vcx, TYPED);
            update_reader(&view, vcx, |r, _, cx| r.save_note(cx));
            computer.fail(false);
            // The editor opened again with the text.
            update_reader(&view, vcx, |r, _, cx| r.set_note_text(back, cx));
            if close_book {
                update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
            }
            end(true, view, vcx);
            let way = format!("{back:?}, closed: {close_book}");
            assert_eq!(computer.note().as_deref(), Some("Stored"), "{way}");
            assert!(computer.waiting().is_empty(), "{way}");
        }
    }
}

#[test]
fn the_end_of_the_app_puts_a_typed_text_below_a_note_that_the_user_did_not_see() {
    for saved in [false, true] {
        let mut cx = TestAppContext::single();
        let (view, vcx, computer) = Computer::start(&mut cx);
        computer.fail(true);
        type_note(&computer, &view, vcx, TYPED);
        if saved {
            update_reader(&view, vcx, |r, _, cx| r.save_note(cx));
        }
        computer.set_note("Newer");
        computer.fail(false);
        end(true, view, vcx);
        let both = format!("Newer\n\n{TYPED}");
        assert_eq!(computer.note(), Some(both), "saved: {saved}");
        assert!(computer.waiting().is_empty());
    }
}

#[test]
fn the_end_of_the_app_keeps_the_text_of_the_reader_beside_an_open_editor_of_the_book_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx, computer) = Computer::start(&mut cx);
    computer.fail(true);
    type_note(&computer, &view, vcx, TYPED);
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Highlights, window, cx)
    });
    update(&view, vcx, |v, window, cx| v.edit_annotation(0, window, cx));
    vcx.simulate_input("Another");
    settle(vcx);
    computer.fail(false);
    end(true, view, vcx);
    assert_eq!(
        computer.note().as_deref(),
        Some("Another\n\nRead this again")
    );
}

#[test]
fn a_second_end_of_the_window_tries_again_if_no_place_took_the_note() {
    let mut cx = TestAppContext::single();
    let (view, vcx, computer) = Computer::start(&mut cx);
    computer.fail(true);
    type_note(&computer, &view, vcx, TYPED);
    let unsaved = vcx.update(|_, cx| ryn_ui::shared::unsaved_notes(cx));
    let mut nowhere = annotated_middlemarch(vec![]);
    nowhere.details = computer.details.clone();
    nowhere.update_fails = computer.fails.clone();
    nowhere.waiting_notes_fail = Arc::new(Mutex::new(true));
    // Not "Save note": the editor would open again, and its text would go another way.
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    let waiting = unsaved.stop_at_end(&nowhere);
    unsaved.store_at_end(&nowhere, &waiting);
    assert!(nowhere.waiting_notes.lock().unwrap().is_empty());
    computer.fail(false);
    end(true, view, vcx);
    assert_eq!(computer.note().as_deref(), Some(TYPED));
}

/// Each store waits for the go.
struct SlowLibrary {
    runs: Sender<()>,
    go: Mutex<Receiver<()>>,
    fails: bool,
    stores: Mutex<Vec<String>>,
    disk: Mutex<Vec<WaitingNote>>,
}

impl PartialBackend for SlowLibrary {
    fn update_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &str,
        change: &HighlightChange,
    ) -> ApiResult<ryn_api::ChangedNote> {
        self.runs.send(()).unwrap();
        self.go.lock().unwrap().recv_timeout(WAIT).unwrap();
        if self.fails {
            return Err(ApiError::other("The disk is full."));
        }
        let note = change.note.clone().flatten().unwrap_or_default();
        self.stores.lock().unwrap().push(note);
        Ok(change.changed(None))
    }

    fn keep_waiting_notes(&self, notes: &[WaitingNote], _: &[WaitingNote]) -> ApiResult<()> {
        self.disk.lock().unwrap().extend_from_slice(notes);
        Ok(())
    }
}

/// The store does not run: the caller runs it.
fn note_store(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    highlight: usize,
    text: &str,
) -> NoteStore {
    let highlight = read_reader(view, vcx, |r| {
        r.model.pages.chapters[&0].highlights[highlight].clone()
    });
    update_reader(view, vcx, |r, _, cx| r.open_highlight(&highlight, cx));
    update_reader(view, vcx, |r, window, cx| r.edit_note(window, cx));
    let store = update_reader(view, vcx, |r, _, _| r.model.save_note(text.into()));
    store.expect("a changed note")
}

fn texts(notes: &[WaitingNote]) -> Vec<&str> {
    let texts = notes.iter().map(|note| note.text.as_deref());
    texts.map(Option::unwrap_or_default).collect()
}

#[test]
fn the_end_waits_for_the_store_that_runs_and_no_other_store_runs_after_it() {
    for fails in [false, true] {
        let mut cx = TestAppContext::single();
        let left = anchored("left", 5, 19, HighlightColor::Yellow);
        let right = anchored("right", 25, 40, HighlightColor::Yellow);
        let (view, vcx) = open_highlighted(&mut cx, annotated_middlemarch(vec![left, right]));
        let one = note_store(&view, vcx, 0, "one");
        let two = note_store(&view, vcx, 1, "two");
        let unsaved = vcx.update(|_, cx| ryn_ui::shared::unsaved_notes(cx));
        let (runs, running) = channel();
        let (go, wait) = channel();
        let library = SlowLibrary {
            runs,
            go: Mutex::new(wait),
            fails,
            stores: Mutex::default(),
            disk: Mutex::default(),
        };
        let waiting = std::thread::scope(|scope| {
            scope.spawn(|| one.run(&library));
            running.recv_timeout(WAIT).unwrap();
            let end = scope.spawn(|| unsaved.stop_at_end(&library));
            while library.disk.lock().unwrap().is_empty() {
                assert!(!end.is_finished(), "the end does not keep the texts first");
                std::thread::yield_now();
            }
            assert_eq!(texts(&library.disk.lock().unwrap()), ["one", "two"]);
            assert!(!end.is_finished(), "the end does not wait for the store");
            go.send(()).unwrap();
            end.join().unwrap()
        });
        assert_eq!(texts(&waiting), ["one", "two"], "fails: {fails}");
        // The library would wait for a go that does not come.
        two.run(&library).unwrap();
        let stored: &[&str] = if fails { &[] } else { &["one"] };
        assert_eq!(*library.stores.lock().unwrap(), stored);
    }
}
