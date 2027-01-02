use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::common;

use common::Shared;
use common::*;
use gpui::VisualContext as _;
use gpui::{Entity, Focusable, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::book::{ReviewDraft, ReviewLine};
use ryn_view::failure::Place;
use ryn_view::reader::unsaved::UnsavedNotes;
use ryn_view::state::{BookTab, Screen};

pub const TYPED: &str = "Read this again";
const WAIT: Duration = Duration::from_secs(30);
const BOOK: BookId = BookId(1);
const OTHER: BookId = BookId(2);

/// The library and the disk of the app, which stay from one start to the next.
#[derive(Clone)]
pub struct Computer {
    details: Arc<Mutex<Vec<BookDetail>>>,
    fails: Arc<Mutex<bool>>,
    pub book_fails: Arc<Mutex<bool>>,
    pub during_store: DuringCall,
    waiting: Shared<WaitingNote>,
    pub review_fails: Arc<Mutex<bool>>,
    pub disk_is_full: Arc<Mutex<bool>>,
    pub disk_takes: Arc<Mutex<Duration>>,
    pub other_note: Arc<Mutex<Option<String>>>,
    pub jobs: Shared<Job>,
    pub version: Arc<Mutex<u64>>,
    pub saves_fail: Arc<Mutex<bool>>,
}

pub type Window<'a> = (Entity<LibraryWindow>, &'a mut VisualTestContext);

impl Computer {
    pub fn new() -> Computer {
        let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
        book.row.highlights = 1;
        book.annotations = vec![highlight("mark", "One")];
        let other = detail(row(2, "Walden", &["Henry David Thoreau"]));
        Computer {
            details: Arc::new(Mutex::new(vec![book, other])),
            fails: Arc::default(),
            book_fails: Arc::default(),
            during_store: Arc::default(),
            waiting: Shared::default(),
            review_fails: Arc::default(),
            disk_is_full: Arc::default(),
            disk_takes: Arc::default(),
            other_note: Arc::default(),
            jobs: Shared::default(),
            version: Arc::default(),
            saves_fail: Arc::default(),
        }
    }

    fn copy(&self) -> Computer {
        Computer {
            details: Arc::new(Mutex::new(self.details.lock().unwrap().clone())),
            waiting: Arc::new(Mutex::new(self.waiting.lock().unwrap().clone())),
            ..Computer::new()
        }
    }

    pub fn start<'a>(&self, cx: &'a mut TestAppContext) -> Window<'a> {
        let details = self.details.lock().unwrap().clone();
        let mut backend = Fake::new(details);
        backend.stored_highlights = true;
        backend.details = self.details.clone();
        backend.update_fails = self.fails.clone();
        backend.book_fails = self.book_fails.clone();
        backend.during_update = self.during_store.clone();
        backend.review_fails = self.review_fails.clone();
        backend.waiting_notes = self.waiting.clone();
        backend.waiting_notes_fail = self.disk_is_full.clone();
        backend.waiting_notes_take = self.disk_takes.clone();
        backend.other_note = self.other_note.clone();
        backend.jobs = self.jobs.clone();
        backend.version = self.version.clone();
        backend.saves_fail = self.saves_fail.clone();
        open(cx, backend, Appearance::default(), 1280., 800.)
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

    pub fn set_review(&self, review: &str) {
        self.details.lock().unwrap()[0].review = Some(review.to_owned());
    }

    pub fn review(&self) -> Option<String> {
        self.details.lock().unwrap()[0].review.clone()
    }

    pub fn waiting(&self) -> Vec<Option<String>> {
        let waiting = self.waiting.lock().unwrap();
        waiting.iter().map(|note| note.text.clone()).collect()
    }

    /// The library takes changes again.
    pub fn start_again(&self) {
        self.fail(false);
        let mut cx = TestAppContext::single();
        let _window = self.start(&mut cx);
        assert_eq!(self.waiting(), [], "nothing waits after the start");
    }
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

pub fn show_notebook(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
}

pub fn show_highlights_tab(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, window, cx| {
        v.select_book(BOOK, cx);
        v.set_book_tab(BookTab::Highlights, window, cx)
    });
}

pub fn type_note(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, text: &str) {
    update(view, vcx, |v, window, cx| v.edit_annotation(0, window, cx));
    type_text(vcx, text);
    settle(vcx);
    let typed = view.read_with(vcx, |v, cx| {
        let editor = v.annotation_editor(0).expect("the editor is open");
        editor.read(cx).text()
    });
    assert!(typed.ends_with(text), "{typed:?}");
}

pub fn type_review(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, text: &str) {
    update(view, vcx, |v, _, cx| v.select_book(BOOK, cx));
    update(view, vcx, |v, window, cx| v.focus_review(window, cx));
    type_text(vcx, text);
}

type Way = fn(&Entity<LibraryWindow>, &mut VisualTestContext);

const WAYS_FROM_A_NOTE: [(&str, Way); 3] = [
    ("open editor", |_, _| {}),
    ("Save note", |view, vcx| {
        update(view, vcx, |v, window, cx| v.save_annotation(0, window, cx));
    }),
    ("the highlights closed", |view, vcx| {
        update(view, vcx, |v, window, cx| v.close_annotations(window, cx));
    }),
];

/// `quits`: each way ends with a quit on one page and with a closed window on the other.
fn a_note_that_is_not_stored_waits_for_the_next_start(show: Way, quits: [bool; 3]) {
    for ((way, leave), quit) in WAYS_FROM_A_NOTE.into_iter().zip(quits) {
        let way = format!("{way}, quit: {quit}");
        let computer = Computer::new();
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        show(&view, vcx);
        type_note(&view, vcx, TYPED);
        computer.fail(true);
        leave(&view, vcx);
        end(quit, view, vcx);
        assert_eq!(computer.note(), None, "{way}");
        computer.start_again();
        assert_eq!(computer.note().as_deref(), Some(TYPED), "{way}");
    }
}

#[test]
fn a_note_of_the_notebook_whose_store_fails_at_the_end_is_stored_at_the_next_start() {
    a_note_that_is_not_stored_waits_for_the_next_start(show_notebook, [true, false, true]);
}

#[test]
fn a_note_of_the_highlights_tab_whose_store_fails_at_the_end_is_stored_at_the_next_start() {
    a_note_that_is_not_stored_waits_for_the_next_start(show_highlights_tab, [false, true, false]);
}

#[test]
fn a_review_whose_store_fails_at_a_quit_is_stored_at_the_next_start() {
    a_review_that_is_not_stored_waits_for_the_next_start(true);
}

#[test]
fn a_review_whose_store_fails_as_its_window_closes_is_stored_at_the_next_start() {
    a_review_that_is_not_stored_waits_for_the_next_start(false);
}

fn a_review_that_is_not_stored_waits_for_the_next_start(quit: bool) {
    let ways: [(&str, Way); 3] = [
        ("typed", |_, _| {}),
        ("the save failed", |_, vcx| {
            vcx.executor().advance_clock(Duration::from_secs(5));
            vcx.run_until_parked();
        }),
        ("another book", |view, vcx| {
            update(view, vcx, |v, _, cx| v.select_book(OTHER, cx));
        }),
    ];
    for (way, leave) in ways {
        let computer = Computer::new();
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        computer.fail(true);
        type_review(&view, vcx, TYPED);
        leave(&view, vcx);
        end(quit, view, vcx);
        assert_eq!(computer.review(), None, "{way}");
        computer.start_again();
        assert_eq!(computer.review().as_deref(), Some(TYPED), "{way}");
    }
}

#[test]
fn a_waiting_review_shows_as_not_saved_and_the_window_tries_again() {
    let computer = Computer::new();
    computer.set_review("Old");
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    computer.fail(true);
    show_review(&view, vcx);
    replace_review(vcx, TYPED);
    end(true, view, vcx);
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_review(&view, vcx);
    let line = |view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, _| v.state.book.review.line())
    };
    assert_eq!(review_field(&view, vcx), TYPED);
    assert_eq!(line(&view, vcx), ReviewLine::NotSaved);
    computer.fail(false);
    vcx.executor().advance_clock(Duration::from_secs(40));
    vcx.run_until_parked();
    assert_eq!(computer.review().as_deref(), Some(TYPED));
    assert_eq!(computer.waiting(), []);
    assert_eq!(line(&view, vcx), ReviewLine::Saved);
}

#[test]
fn a_review_that_the_user_emptied_stays_empty_after_a_failed_quit() {
    an_emptied_review_stays_empty(false);
}

#[test]
fn a_review_that_the_user_emptied_and_left_stays_empty_after_a_failed_quit() {
    an_emptied_review_stays_empty(true);
}

fn an_emptied_review_stays_empty(leaves: bool) {
    for saves in [false, true] {
        let way = format!("saves: {saves}");
        let computer = Computer::new();
        computer.set_review("Old");
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        computer.fail(true);
        type_review(&view, vcx, "");
        press(vcx, "secondary-a");
        press(vcx, "backspace");
        if saves {
            vcx.executor().advance_clock(Duration::from_secs(5));
            vcx.run_until_parked();
        }
        if leaves {
            update(&view, vcx, |v, _, cx| v.select_book(OTHER, cx));
        }
        end(true, view, vcx);
        assert_eq!(computer.review().as_deref(), Some("Old"), "{way}");
        computer.start_again();
        assert_eq!(computer.review(), None, "{way}");
    }
}

#[test]
fn a_changed_note_replaces_the_note_that_its_editor_opened_with() {
    for saves in [false, true] {
        let computer = Computer::new();
        // The field has other line ends than the note.
        computer.set_note("Old\r\nline");
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        show_highlights_tab(&view, vcx);
        type_note(&view, vcx, " and new");
        computer.fail(true);
        if saves {
            update(&view, vcx, |v, window, cx| v.save_annotation(0, window, cx));
        }
        end(true, view, vcx);
        computer.start_again();
        let note = computer.note().unwrap_or_default();
        assert_eq!(note, "Old\nline and new", "saves: {saves}");
    }
}

/// In these tests, no store runs before the end.
fn save_note_at_once(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, leaves: bool) {
    view.update_in(vcx, |v, window, cx| {
        v.save_annotation(0, window, cx);
        if leaves {
            v.close_annotations(window, cx);
        }
    });
}

#[test]
fn a_typed_note_whose_store_did_not_end_is_stored_before_the_app_ends() {
    a_note_whose_store_did_not_end_is_stored(TYPED, [true, false]);
}

#[test]
fn an_emptied_note_whose_store_did_not_end_is_removed_before_the_app_ends() {
    a_note_whose_store_did_not_end_is_stored("", [false, true]);
}

/// `quits`: the end is a quit or a closed window, first with the highlights open, then closed.
fn a_note_whose_store_did_not_end_is_stored(text: &str, quits: [bool; 2]) {
    let stored = (!text.is_empty()).then_some(text);
    for (leaves, quit) in [false, true].into_iter().zip(quits) {
        let computer = Computer::new();
        if text.is_empty() {
            computer.set_note("Old");
        }
        let before = computer.note();
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        show_highlights_tab(&view, vcx);
        update(&view, vcx, |v, window, cx| v.edit_annotation(0, window, cx));
        if text.is_empty() {
            press(vcx, "secondary-a");
            press(vcx, "backspace");
        } else {
            type_text(vcx, text);
        }
        save_note_at_once(&view, vcx, leaves);
        assert_eq!(computer.note(), before, "the store must not have run yet");
        end(quit, view, vcx);
        let way = format!("{text:?}, leaves: {leaves}, quit: {quit}");
        assert_eq!(computer.note().as_deref(), stored, "{way}");
        assert_eq!(computer.waiting(), [], "{way}");
    }
}

#[test]
fn the_end_of_the_app_puts_a_typed_text_below_a_note_that_the_user_did_not_see() {
    for leaves in [false, true] {
        for at_the_next_start in [false, true] {
            let computer = Computer::new();
            computer.set_note("Old");
            let mut cx = TestAppContext::single();
            let (view, vcx) = computer.start(&mut cx);
            show_notebook(&view, vcx);
            type_note(&view, vcx, " and new");
            computer.fail(true);
            if leaves {
                update(&view, vcx, |v, window, cx| v.close_annotations(window, cx));
            }
            computer.set_note("Newer");
            computer.fail(at_the_next_start);
            end(true, view, vcx);
            computer.start_again();
            let both = "Newer\n\nOld and new";
            assert_eq!(computer.note().as_deref(), Some(both), "leaves: {leaves}");
        }
    }
}

#[test]
fn a_text_that_the_user_took_back_is_not_stored_at_the_end() {
    a_text_taken_back_is_not_stored(false);
}

#[test]
fn a_text_that_the_user_took_back_after_a_second_look_is_not_stored_at_the_end() {
    a_text_taken_back_is_not_stored(true);
}

fn a_text_taken_back_is_not_stored(reopened: bool) {
    let ways: [(&str, Way); 2] = [
        ("cancel", |view, vcx| {
            update(view, vcx, |v, window, cx| {
                v.cancel_annotation_edit(0, window, cx)
            });
        }),
        ("empty field", |_, vcx| {
            press(vcx, "secondary-a");
            press(vcx, "backspace");
        }),
    ];
    for (way, take_back) in ways {
        let computer = Computer::new();
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        show_highlights_tab(&view, vcx);
        type_note(&view, vcx, TYPED);
        computer.fail(true);
        if reopened {
            update(&view, vcx, |v, window, cx| v.close_annotations(window, cx));
            show_highlights_tab(&view, vcx);
            let text = update(&view, vcx, |v, window, cx| {
                let editor = v.annotation_editor(0).expect("the editor opens again");
                window.focus(&editor.read(cx).focus_handle(cx));
                editor.read(cx).text()
            });
            assert_eq!(text, TYPED);
        } else {
            update(&view, vcx, |v, window, cx| v.save_annotation(0, window, cx));
        }
        take_back(&view, vcx);
        computer.fail(false);
        end(true, view, vcx);
        computer.start_again();
        assert_eq!(computer.note(), None, "{way}");
    }
}

#[test]
fn an_untouched_editor_keeps_an_earlier_text_whose_store_fails_while_it_is_open() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    computer.fail(true);
    view.update_in(vcx, |v, window, cx| {
        v.save_annotation(0, window, cx);
        v.edit_annotation(0, window, cx);
    });
    settle(vcx);
    end(true, view, vcx);
    computer.start_again();
    assert_eq!(computer.note().as_deref(), Some(TYPED));
}

const OTHER_REVIEW: &str = "From another computer";
const BOTH_REVIEWS: &str = "From another computer\n\nRead this again";

fn quit_with_two_reviews() -> Computer {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    type_review(&view, vcx, TYPED);
    computer.set_review(OTHER_REVIEW);
    end(true, view, vcx);
    computer
}

fn show_review(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| v.select_book(BOOK, cx));
    update(view, vcx, |v, window, cx| v.focus_review(window, cx));
}

fn review_field(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> String {
    update(view, vcx, |v, _, cx| v.review_input().read(cx).text())
}

fn wait_for_the_save(vcx: &mut VisualTestContext) {
    vcx.executor().advance_clock(Duration::from_secs(5));
    vcx.run_until_parked();
}

#[test]
fn the_end_of_the_app_keeps_the_review_of_the_library_and_the_typed_one() {
    let computer = quit_with_two_reviews();
    assert_eq!(computer.review().as_deref(), Some(OTHER_REVIEW));
    assert_eq!(computer.waiting(), [Some(TYPED.to_owned())]);
}

#[test]
fn a_typed_review_shows_below_the_one_of_the_library_and_a_look_decides_nothing() {
    let computer = quit_with_two_reviews();
    let looks: [Way; 3] = [
        |_, _| {},
        |_, vcx| wait_for_the_save(vcx),
        |view, vcx| update(view, vcx, |v, _, cx| v.select_book(OTHER, cx)),
    ];
    for (n, leave) in looks.into_iter().enumerate() {
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        show_review(&view, vcx);
        assert_eq!(review_field(&view, vcx), BOTH_REVIEWS, "start {n}");
        let line = view.read_with(vcx, |v, _| v.state.book.review.line());
        assert_eq!(line, ReviewLine::NotSaved, "start {n}");
        leave(&view, vcx);
        end(n % 2 == 0, view, vcx);
        assert_eq!(computer.review().as_deref(), Some(OTHER_REVIEW), "{n}");
        assert_eq!(computer.waiting(), [Some(TYPED.to_owned())], "{n}");
    }
}

#[test]
fn the_review_that_a_save_finds_in_the_field_is_the_review_of_the_library() {
    the_text_in_the_field_replaces_both_reviews(true, &[Some(TYPED), Some(OTHER_REVIEW)]);
}

#[test]
fn the_empty_field_that_a_save_finds_leaves_no_review_in_the_library() {
    the_text_in_the_field_replaces_both_reviews(true, &[None]);
}

#[test]
fn the_review_that_the_end_finds_in_the_field_is_the_review_of_the_library() {
    the_text_in_the_field_replaces_both_reviews(false, &[Some(TYPED), Some(OTHER_REVIEW)]);
}

#[test]
fn the_empty_field_that_the_end_finds_leaves_no_review_in_the_library() {
    the_text_in_the_field_replaces_both_reviews(false, &[None]);
}

fn the_text_in_the_field_replaces_both_reviews(saves: bool, texts: &[Option<&str>]) {
    let after_the_first_quit = quit_with_two_reviews();
    for &wanted in texts {
        let way = format!("{wanted:?}");
        let computer = after_the_first_quit.copy();
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        show_review(&view, vcx);
        press(vcx, "secondary-a");
        press(vcx, "backspace");
        type_text(vcx, wanted.unwrap_or_default());
        if saves {
            wait_for_the_save(vcx);
            assert_eq!(computer.review().as_deref(), wanted, "{way}");
            let line = view.read_with(vcx, |v, _| v.state.book.review.line());
            assert_eq!(line, ReviewLine::Saved, "{way}");
        }
        end(saves, view, vcx);
        assert_eq!(computer.review().as_deref(), wanted, "{way}");
        assert_eq!(computer.waiting(), [], "{way}");
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        show_review(&view, vcx);
        let field = review_field(&view, vcx);
        assert_eq!(field, wanted.unwrap_or_default(), "{way}");
    }
}

#[test]
fn a_change_that_the_user_takes_back_after_a_failed_save_decides_nothing() {
    let computer = quit_with_two_reviews();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_review(&view, vcx);
    computer.fail(true);
    vcx.simulate_input("x");
    wait_for_the_save(vcx);
    press(vcx, "backspace");
    assert_eq!(review_field(&view, vcx), BOTH_REVIEWS);
    computer.fail(false);
    wait_for_the_save(vcx);
    end(true, view, vcx);
    assert_eq!(computer.review().as_deref(), Some(OTHER_REVIEW));
    assert_eq!(computer.waiting(), [Some(TYPED.to_owned())]);
}

fn replace_review(vcx: &mut VisualTestContext, text: &str) {
    press(vcx, "secondary-a");
    press(vcx, "backspace");
    type_text(vcx, text);
}

#[test]
fn the_choice_of_the_other_review_replaces_a_text_whose_reply_was_lost() {
    let after_the_quit = quit_with_two_reviews();
    for saves in [true, false] {
        let computer = after_the_quit.copy();
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        show_review(&view, vcx);
        computer.fail(true);
        vcx.simulate_input("x");
        wait_for_the_save(vcx);
        computer.set_review(&format!("{BOTH_REVIEWS}x"));
        press(vcx, "backspace");
        computer.fail(false);
        replace_review(vcx, OTHER_REVIEW);
        if saves {
            wait_for_the_save(vcx);
            let line = view.read_with(vcx, |v, _| v.state.book.review.line());
            assert_eq!(line, ReviewLine::Saved);
            assert_eq!(computer.review().as_deref(), Some(OTHER_REVIEW));
        }
        end(true, view, vcx);
        assert_eq!(computer.review().as_deref(), Some(OTHER_REVIEW), "{saves}");
        assert_eq!(computer.waiting(), [], "{saves}");
    }
}

fn quit_after_a_review_that_the_field_did_not_show(fails: bool) -> Computer {
    let computer = Computer::new();
    computer.set_review("Old");
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_review(&view, vcx);
    replace_review(vcx, TYPED);
    computer.fail(true);
    wait_for_the_save(vcx);
    update(&view, vcx, |v, _, cx| v.select_book(OTHER, cx));
    computer.set_review(OTHER_REVIEW);
    show_review(&view, vcx);
    assert_eq!(review_field(&view, vcx), TYPED);
    computer.fail(fails);
    end(true, view, vcx);
    assert_eq!(computer.waiting(), [Some(TYPED.to_owned())]);
    computer
}

fn start_shows_both_reviews(computer: &Computer) {
    computer.fail(false);
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    assert_eq!(computer.review().as_deref(), Some(OTHER_REVIEW));
    show_review(&view, vcx);
    assert_eq!(review_field(&view, vcx), BOTH_REVIEWS);
}

#[test]
fn a_quit_replaces_no_review_that_came_while_another_book_was_open() {
    let computer = quit_after_a_review_that_the_field_did_not_show(false);
    assert_eq!(computer.review().as_deref(), Some(OTHER_REVIEW));
    start_shows_both_reviews(&computer);
}

#[test]
fn the_next_start_replaces_no_review_that_came_while_another_book_was_open() {
    let computer = quit_after_a_review_that_the_field_did_not_show(true);
    start_shows_both_reviews(&computer);
}

#[test]
fn a_quit_with_a_full_disk_says_that_a_review_beside_another_one_is_lost() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    type_review(&view, vcx, TYPED);
    computer.set_review(OTHER_REVIEW);
    *computer.disk_is_full.lock().unwrap() = true;
    assert!(!vcx.simulate_system_quit(), "the app must ask");
    settle(vcx);
    let lost = view.read_with(vcx, |v, _| v.state.quit.lost.clone());
    let lost: Vec<_> = lost.iter().map(|note| note.text.as_deref()).collect();
    assert_eq!(lost, [Some(TYPED)]);
    assert_eq!(computer.review().as_deref(), Some(OTHER_REVIEW));
}

/// The store of the first text waits for its thread while the user types on.
#[test]
fn a_store_that_waits_does_not_go_over_the_newer_text_of_the_end() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    let type_on = |vcx: &mut VisualTestContext| {
        let key = gpui::Keystroke::parse("x").expect("a key");
        vcx.update(|window, cx| window.dispatch_keystroke(key, cx));
    };
    type_review(&view, vcx, "one");
    view.update_in(vcx, |v, _, cx| v.save_review(cx));
    type_on(vcx);
    assert_eq!(computer.review(), None, "the store must not have run yet");
    end(false, view, vcx);
    assert_eq!(computer.review().as_deref(), Some("onex"));

    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, "one");
    save_note_at_once(&view, vcx, false);
    type_on(vcx);
    assert_eq!(computer.note(), None, "the store must not have run yet");
    end(false, view, vcx);
    assert_eq!(computer.note().as_deref(), Some("onex"));
    assert_eq!(computer.waiting(), []);
}

#[test]
fn a_text_that_no_place_took_stays_in_the_list_of_the_app() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    computer.fail(true);
    *computer.disk_is_full.lock().unwrap() = true;
    type_review(&view, vcx, "A calm book.");
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    let app = vcx.cx.clone();
    end(false, view, vcx);
    let unsaved = app.update(ryn_ui::shared::unsaved_notes);
    let backend = Fake::new(Vec::new());
    let mut texts = unsaved.stop_at_end(&backend);
    texts.sort_by_key(|note| note.highlight.is_none());
    let texts: Vec<_> = texts.iter().map(|note| note.text.as_deref()).collect();
    assert_eq!(texts, [Some(TYPED), Some("A calm book.")]);
}

/// The library takes a review only after the go.
struct SlowLibrary {
    runs: Sender<()>,
    go: Mutex<Receiver<()>>,
    reviews: Mutex<Vec<Option<String>>>,
    disk: Mutex<Vec<WaitingNote>>,
}

impl PartialBackend for SlowLibrary {
    fn set_review(&self, _: &LibraryId, _: BookId, review: Option<String>) -> ApiResult<()> {
        self.runs.send(()).unwrap();
        self.go.lock().unwrap().recv_timeout(WAIT).unwrap();
        self.reviews.lock().unwrap().push(review);
        Ok(())
    }

    fn keep_waiting_notes(&self, notes: &[WaitingNote], _: &[WaitingNote]) -> ApiResult<()> {
        self.disk.lock().unwrap().extend_from_slice(notes);
        Ok(())
    }
}

#[test]
fn the_end_waits_for_the_store_of_a_review_that_runs() {
    let (runs, running) = channel();
    let (go, wait) = channel();
    let library = SlowLibrary {
        runs,
        go: Mutex::new(wait),
        reviews: Mutex::default(),
        disk: Mutex::default(),
    };
    let mut draft = ReviewDraft::default();
    let home = LibraryId("home".into());
    let place = Place::Library(ryn_api::Computer::with_server(None), home);
    draft.load(Some(place), BOOK, "");
    let unsaved = UnsavedNotes::default();
    let one = unsaved.review(draft.save_request("one").expect("a changed review"));
    std::thread::scope(|scope| {
        scope.spawn(|| one.run(&library));
        running.recv_timeout(WAIT).unwrap();
        // The user typed more, and the app quits.
        let two = unsaved.review(draft.save_request("one, two").expect("a changed review"));
        let end = scope.spawn(|| unsaved.stop_at_end(&library));
        while library.disk.lock().unwrap().is_empty() {
            assert!(!end.is_finished(), "the end does not keep the text first");
            std::thread::yield_now();
        }
        assert!(!end.is_finished(), "the end does not wait for the store");
        go.send(()).unwrap();
        let waiting = end.join().unwrap();
        assert_eq!(waiting.len(), 1);
        assert_eq!(waiting[0].text.as_deref(), Some("one, two"));
        assert_eq!(waiting[0].review_step(Some("one")), ReviewStep::Store);
        // The library would wait for a go that does not come.
        two.run(&library).unwrap();
    });
    assert_eq!(*library.reviews.lock().unwrap(), [Some("one".to_owned())]);
}

#[test]
fn a_repeated_save_replaces_no_review_that_the_field_did_not_show() {
    let computer = Computer::new();
    computer.set_review("Old");
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_review(&view, vcx);
    computer.fail(true);
    replace_review(vcx, TYPED);
    wait_for_the_save(vcx);
    computer.set_review(OTHER_REVIEW);
    computer.fail(false);
    vcx.executor().advance_clock(Duration::from_secs(60));
    vcx.run_until_parked();
    assert_eq!(computer.review().as_deref(), Some(OTHER_REVIEW));
    assert_eq!(review_field(&view, vcx), BOTH_REVIEWS);
    let line = |vcx: &VisualTestContext| view.read_with(vcx, |v, _| v.state.book.review.line());
    assert_eq!(line(vcx), ReviewLine::NotSaved);
    assert_eq!(computer.waiting(), [Some(TYPED.to_owned())]);

    vcx.simulate_input("!");
    let both = format!("{BOTH_REVIEWS}!");
    assert_eq!(
        review_field(&view, vcx),
        both,
        "the caret stays in the typed text"
    );
    wait_for_the_save(vcx);
    assert_eq!(computer.review(), Some(both));
    assert_eq!(line(vcx), ReviewLine::Saved);
    assert_eq!(computer.waiting(), []);
}

#[test]
fn a_quit_during_a_save_loses_no_typed_review() {
    let after_the_first_quit = quit_with_two_reviews();
    for tasks in 0.. {
        let computer = after_the_first_quit.copy();
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        show_review(&view, vcx);
        let press_at_once = |vcx: &mut VisualTestContext, key: &str| {
            let key = gpui::Keystroke::parse(key).expect("a key");
            let window = vcx.window_handle();
            vcx.before_frame(|cx| {
                window.update(cx, |_, window, cx| window.dispatch_keystroke(key, cx))
            })
            .expect("the window is open");
        };
        press_at_once(vcx, "x");
        view.update_in(vcx, |v, _, cx| v.save_review(cx));
        for _ in 0..tasks {
            vcx.executor().tick();
        }
        let is_saved = view.read_with(vcx, |v, _| v.state.book.review.line() == ReviewLine::Saved);
        press_at_once(vcx, "backspace");
        end(true, view, vcx);
        let (review, waiting) = if is_saved {
            (BOTH_REVIEWS, vec![])
        } else {
            (OTHER_REVIEW, vec![Some(TYPED.to_owned())])
        };
        assert_eq!(computer.review().as_deref(), Some(review), "{tasks}");
        assert_eq!(computer.waiting(), waiting, "{tasks}");
        if is_saved {
            assert!(tasks > 0, "a quit comes before the reply");
            return;
        }
    }
}

#[test]
fn a_save_over_an_older_load_replaces_no_saved_review() {
    let (old, long) = ("Old", "Old. My long review.");
    let computer = Computer::new();
    computer.set_review(old);
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_review(&view, vcx);
    replace_review(vcx, long);
    wait_for_the_save(vcx);
    assert_eq!(computer.review().as_deref(), Some(long));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(2), cx));
    computer.set_review(old);
    show_review(&view, vcx);
    assert_eq!(review_field(&view, vcx), old);
    computer.set_review(long);
    replace_review(vcx, "Old. One more word.");
    wait_for_the_save(vcx);
    assert_eq!(computer.review().as_deref(), Some(long));
    let both = format!("{long}\n\nOld. One more word.");
    assert_eq!(review_field(&view, vcx), both);
}

#[test]
fn a_refused_review_stays_after_a_cancelled_quit_and_a_step_back_on_a_full_disk() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_review(&view, vcx);
    replace_review(vcx, TYPED);
    computer.set_review(OTHER_REVIEW);
    *computer.disk_is_full.lock().unwrap() = true;
    wait_for_the_save(vcx);
    assert_eq!(review_field(&view, vcx), BOTH_REVIEWS);
    computer.set_review("Newest");
    let cancel_a_quit = |vcx: &mut VisualTestContext| {
        assert!(!vcx.simulate_system_quit(), "the app must ask");
        settle(vcx);
        let lost = view.read_with(vcx, |v, _| v.state.quit.lost.clone());
        click_on(vcx, "quit-alert-cancel");
        lost.into_iter()
            .filter_map(|note| note.text)
            .collect::<Vec<_>>()
    };
    vcx.simulate_input("x");
    assert_eq!(cancel_a_quit(vcx), [format!("{BOTH_REVIEWS}x")]);
    press(vcx, "backspace");
    assert_eq!(review_field(&view, vcx), BOTH_REVIEWS);
    assert_eq!(cancel_a_quit(vcx), [TYPED]);
    *computer.disk_is_full.lock().unwrap() = false;
    end(true, view, vcx);
    assert_eq!(computer.review().as_deref(), Some("Newest"));
    assert_eq!(computer.waiting(), [Some(TYPED.to_owned())]);
}

#[test]
fn a_review_whose_save_a_cancelled_quit_replaced_is_saved_if_the_user_types_it_again() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    *computer.disk_is_full.lock().unwrap() = true;
    type_review(&view, vcx, "One");
    let key = gpui::Keystroke::parse("x").expect("a key");
    view.update_in(vcx, |v, _, cx| v.save_review(cx));
    vcx.update(|window, cx| window.dispatch_keystroke(key, cx));
    let goes_on = view.update_in(vcx, |v, window, cx| v.close_may_go_on(window, cx));
    assert!(goes_on, "the library takes the text");
    assert_eq!(computer.review().as_deref(), Some("Onex"));
    settle(vcx);
    press(vcx, "backspace");
    wait_for_the_save(vcx);
    assert_eq!(review_field(&view, vcx), "One");
    assert_eq!(computer.review().as_deref(), Some("One"));
}
