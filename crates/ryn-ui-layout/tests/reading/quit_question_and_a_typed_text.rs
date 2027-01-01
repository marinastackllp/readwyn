//! The system can end the app while a question of a quit shows. Only `waiting-notes.json` then has a
//! typed text.

use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use crate::common;

use common::*;
use gpui::{Entity, Focusable, TestAppContext, VisualTestContext};
use ryn_api::{ApiResult, BookId, BooksDetails, Job, JobState, PartialBackend, WaitingNote};
use ryn_ui::LibraryWindow;
use ryn_view::many::ManyForm;
use ryn_view::open_stores::OpenStores;

use crate::book_page_end_of_app::{
    Computer, end, show_highlights_tab, show_notebook, type_note, type_review,
};
use crate::common::quit_while_importing::import;
use crate::quit_while_importing::alert_open;
use crate::quit_with_unsaved_details::type_description;
use crate::reader_note_end_of_app as reader;
use crate::restart_while_importing::language_settings;

pub const TYPED: &str = "Tea";
const MORE: &str = "Teas";

type View = Entity<LibraryWindow>;
type Way = fn(&View, &mut VisualTestContext);

const NOTEBOOK: Way = |view, vcx| {
    show_notebook(view, vcx);
    type_note(view, vcx, TYPED);
};
const HIGHLIGHTS: Way = |view, vcx| {
    show_highlights_tab(view, vcx);
    type_note(view, vcx, TYPED);
};
const REVIEW: Way = |view, vcx| type_review(view, vcx, TYPED);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Question {
    Details,
    DetailsOfMany,
    Import,
}

impl Question {
    fn prepare(self, jobs: &Shared<Job>, view: &View, vcx: &mut VisualTestContext) {
        // A quit waits for the jobs: the wait must take each task that waits already.
        vcx.executor().set_block_on_ticks(1000..=1000);
        match self {
            Question::Details => {
                update(view, vcx, |v, window, cx| v.open_edit(window, cx));
                type_description(view, vcx);
            }
            Question::DetailsOfMany => {
                update(view, vcx, |v, _, cx| {
                    let library = v.state.library.libraries[0].id.clone();
                    let books = vec![BookId(1), BookId(2)];
                    let shared = BooksDetails::of(&[]);
                    let (titles, covers) = (Vec::new(), Vec::new());
                    let mut form =
                        ManyForm::new(library, books, titles, covers, &[], shared, String::new());
                    form.tags.names.push("Victorian".into());
                    v.open_many_with(form, cx);
                });
            }
            Question::Import => {
                let job = import(view, vcx, JobState::Running);
                *jobs.lock().unwrap() = vec![job];
            }
        }
    }

    fn shows(self, view: &View, vcx: &mut VisualTestContext) -> bool {
        match self {
            Question::Details => view.read_with(vcx, |v, _| v.discard_open()),
            Question::DetailsOfMany => vcx.debug_bounds("many-discard-alert").is_some(),
            Question::Import => alert_open(view, vcx),
        }
    }
}

fn typed() -> Vec<Option<String>> {
    vec![Some(TYPED.to_owned())]
}

// The Notebook opens no "Edit details". The question of one book has the Highlights tab, so the
// question of many books leaves it out.
#[test]
fn the_question_about_details_shows_with_the_typed_note_on_the_disk() {
    assert_the_question_shows_with_the_text(Question::Details, HIGHLIGHTS);
}

#[test]
fn the_question_about_details_shows_with_the_typed_review_on_the_disk() {
    assert_the_question_shows_with_the_text(Question::Details, REVIEW);
}

#[test]
fn the_question_about_many_books_shows_with_the_typed_review_on_the_disk() {
    assert_the_question_shows_with_the_text(Question::DetailsOfMany, REVIEW);
}

#[test]
fn the_question_about_an_import_shows_with_the_typed_note_of_the_notebook_on_the_disk() {
    assert_the_question_shows_with_the_text(Question::Import, NOTEBOOK);
}

#[test]
fn the_question_about_an_import_shows_with_the_typed_note_on_the_disk() {
    assert_the_question_shows_with_the_text(Question::Import, HIGHLIGHTS);
}

#[test]
fn the_question_about_an_import_shows_with_the_typed_review_on_the_disk() {
    assert_the_question_shows_with_the_text(Question::Import, REVIEW);
}

fn assert_the_question_shows_with_the_text(question: Question, page: Way) {
    let computer = Computer::new();
    // The review saves itself after a pause.
    *computer.review_fails.lock().unwrap() = true;
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    page(&view, vcx);
    question.prepare(&computer.jobs, &view, vcx);
    assert_eq!(computer.waiting(), []);
    assert!(!vcx.simulate_system_quit(), "the app did not ask");
    settle(vcx);
    assert!(question.shows(&view, vcx), "no question");
    assert_eq!(computer.waiting(), typed());
}

#[test]
fn the_question_of_a_restart_shows_with_the_typed_text_on_the_disk() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let settings_cx = cx.clone();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    Question::Import.prepare(&computer.jobs, &view, vcx);
    press_button(language_settings(settings_cx), "Restart now");
    assert!(alert_open(&view, vcx), "the restart did not ask");
    assert_eq!(computer.waiting(), typed());
}

#[test]
fn the_question_about_details_shows_with_the_typed_note_of_the_reader_in_the_library() {
    assert_the_question_shows_with_the_note_of_the_reader(Question::Details, false);
}

#[test]
fn the_question_about_details_shows_with_the_typed_note_of_the_reader_on_the_disk() {
    assert_the_question_shows_with_the_note_of_the_reader(Question::Details, true);
}

#[test]
fn the_question_about_an_import_shows_with_the_typed_note_of_the_reader_on_the_disk() {
    assert_the_question_shows_with_the_note_of_the_reader(Question::Import, false);
}

#[test]
fn the_question_about_an_import_shows_with_the_refused_note_of_the_reader_on_the_disk() {
    assert_the_question_shows_with_the_note_of_the_reader(Question::Import, true);
}

fn assert_the_question_shows_with_the_note_of_the_reader(question: Question, library_fails: bool) {
    let mut cx = TestAppContext::single();
    let (view, vcx, computer) = reader::Computer::start(&mut cx);
    computer.fail(library_fails);
    question.prepare(&computer.jobs, &view, vcx);
    reader::type_note(&computer, &view, vcx, TYPED);
    assert!(!vcx.simulate_system_quit(), "the app did not ask");
    settle(vcx);
    assert!(question.shows(&view, vcx), "no question");
    // The question about the details closes the book, and that saves the note.
    if question == Question::Details && !library_fails {
        assert_eq!(computer.note().as_deref(), Some(TYPED));
        assert_eq!(computer.waiting(), []);
    } else {
        assert_eq!(computer.note(), None);
        assert_eq!(computer.waiting(), typed());
    }
}

fn ask_about_the_import_and_stay(computer: &Computer, view: &View, vcx: &mut VisualTestContext) {
    Question::Import.prepare(&computer.jobs, view, vcx);
    assert!(!vcx.simulate_system_quit());
    settle(vcx);
    assert!(alert_open(view, vcx));
    click_on(vcx, "quit-alert-keep");
    assert!(!alert_open(view, vcx));
}

fn cancel_note(view: &View, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, w, cx| v.cancel_annotation_edit(0, w, cx));
}

fn type_more(view: &View, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, window, cx| {
        let editor = v.annotation_editor(0).expect("the editor");
        window.focus(&editor.read(cx).focus_handle(cx));
    });
    vcx.simulate_input("s");
}

fn save_note(view: &View, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, w, cx| v.save_annotation(0, w, cx));
}

#[test]
fn the_disk_follows_a_note_of_the_notebook_that_the_user_cancels_after_the_question() {
    assert_the_disk_follows(NOTEBOOK, cancel_note, &[], None);
}

#[test]
fn the_disk_follows_a_note_that_the_user_cancels_after_the_question() {
    assert_the_disk_follows(HIGHLIGHTS, cancel_note, &[], None);
}

#[test]
fn the_disk_follows_a_note_that_the_user_saves_after_the_question() {
    assert_the_disk_follows(HIGHLIGHTS, save_note, &[], Some(TYPED));
}

#[test]
fn the_disk_follows_a_note_that_the_user_types_on_after_the_question() {
    assert_the_disk_follows(NOTEBOOK, type_more, &[MORE], Some(MORE));
}

#[test]
fn the_disk_follows_a_note_that_the_user_types_on_and_cancels_after_the_question() {
    assert_the_disk_follows(
        HIGHLIGHTS,
        |view, vcx| {
            type_more(view, vcx);
            cancel_note(view, vcx);
        },
        &[],
        None,
    );
}

fn assert_the_disk_follows(page: Way, act: Way, waits: &[&str], stored: Option<&str>) {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    page(&view, vcx);
    ask_about_the_import_and_stay(&computer, &view, vcx);
    assert_eq!(computer.waiting(), typed());
    act(&view, vcx);
    let waits: Vec<_> = waits.iter().map(|text| Some((*text).to_owned())).collect();
    assert_eq!(computer.waiting(), waits);

    computer.jobs.lock().unwrap().clear();
    end(true, view, vcx);
    assert_eq!(computer.note().as_deref(), stored);
    computer.start_again();
    assert_eq!(computer.note().as_deref(), stored);
}

#[test]
fn the_note_of_a_highlight_that_the_user_deletes_after_the_question_leaves_the_disk() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    ask_about_the_import_and_stay(&computer, &view, vcx);
    assert_eq!(computer.waiting(), typed());
    update(&view, vcx, |v, window, cx| {
        v.delete_annotation_in(0, window, cx)
    });
    assert_eq!(computer.waiting(), []);
}

#[test]
fn a_note_that_the_user_cancels_before_the_disk_has_it_leaves_the_disk() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    Question::Import.prepare(&computer.jobs, &view, vcx);
    view.update_in(vcx, |v, window, cx| {
        assert!(!v.close_may_go_on(window, cx));
    });
    assert_eq!(computer.waiting(), [], "the question waits for no write");
    // The frame sees the cancelled note while the write of the typed one is open.
    vcx.update(|window, cx| {
        view.update(cx, |v, cx| v.cancel_annotation_edit(0, window, cx));
        window.draw(cx).clear();
    });
    // Not `settle`: it draws one more frame, and no frame must be needed.
    vcx.run_until_parked();
    assert_eq!(computer.waiting(), []);
}

#[test]
fn a_note_that_the_user_types_while_the_import_stops_is_on_the_disk() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    // The stop does not end in this test.
    update(&view, vcx, |v, _, _| v.state.quit.stopping = true);
    redraw(vcx);
    type_note(&view, vcx, TYPED);
    assert_eq!(computer.waiting(), typed());
    assert!(!vcx.simulate_system_quit(), "the import still stops");
    cancel_note(&view, vcx);
    assert_eq!(computer.waiting(), []);
}

#[test]
fn a_second_question_writes_the_text_that_a_full_disk_refused() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    *computer.disk_is_full.lock().unwrap() = true;
    ask_about_the_import_and_stay(&computer, &view, vcx);
    assert_eq!(computer.waiting(), []);
    assert_eq!(computer.note(), None, "the user did not save the note");
    *computer.disk_is_full.lock().unwrap() = false;
    ask_about_the_import_and_stay(&computer, &view, vcx);
    assert_eq!(computer.waiting(), typed());
}

#[test]
fn a_note_that_the_user_types_after_a_cancelled_quit_goes_to_no_disk() {
    let computer = Computer::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    ask_about_the_import_and_stay(&computer, &view, vcx);
    cancel_note(&view, vcx);
    type_note(&view, vcx, "Another");
    assert_eq!(computer.waiting(), []);
}

const SLOW_WRITE: Duration = Duration::from_millis(1500);

#[test]
fn a_note_that_the_user_cancels_just_before_a_quit_does_not_replace_the_stored_note() {
    assert_the_stored_note_stays(Duration::ZERO, true);
}

#[test]
fn a_note_that_the_user_cancels_just_before_the_window_closes_does_not_replace_the_stored_note() {
    assert_the_stored_note_stays(Duration::ZERO, false);
}

#[test]
fn a_note_that_the_user_cancels_just_before_a_quit_with_a_slow_disk_does_not_replace_the_stored_note()
 {
    assert_the_stored_note_stays(SLOW_WRITE, true);
}

#[test]
fn a_note_that_the_user_cancels_just_before_the_window_closes_with_a_slow_disk_does_not_replace_the_stored_note()
 {
    assert_the_stored_note_stays(SLOW_WRITE, false);
}

/// The process ends after the last end of the window: the next start finds the file as it is then.
fn assert_the_stored_note_stays(takes: Duration, quit: bool) {
    let computer = Computer::new();
    computer.set_note("Old. ");
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    show_highlights_tab(&view, vcx);
    type_note(&view, vcx, TYPED);
    ask_about_the_import_and_stay(&computer, &view, vcx);
    let edited = Some(format!("Old. {TYPED}"));
    assert_eq!(computer.waiting(), [edited]);
    *computer.disk_takes.lock().unwrap() = takes;
    // Not `cancel_note`: it lets the disk follow before the end.
    view.update_in(vcx, |v, w, cx| v.cancel_annotation_edit(0, w, cx));
    drop(view);
    if quit {
        let app = vcx.cx.clone();
        app.quit();
    } else {
        vcx.update(|window, _| window.remove_window());
    }
    assert_eq!(computer.waiting(), []);
    *computer.disk_takes.lock().unwrap() = Duration::ZERO;
    computer.start_again();
    assert_eq!(computer.note().as_deref(), Some("Old. "));
}

struct HangingDisk {
    writes: Sender<()>,
    go: Mutex<Receiver<()>>,
}

impl PartialBackend for HangingDisk {
    fn keep_waiting_notes(&self, _: &[WaitingNote], _: &[WaitingNote]) -> ApiResult<()> {
        self.writes.send(()).unwrap();
        // The limit is only for a fault: the test then fails and does not hang.
        let _ = (self.go.lock().unwrap()).recv_timeout(Duration::from_secs(20));
        Ok(())
    }
}

#[test]
fn a_write_that_hangs_does_not_hold_the_end_of_the_app() {
    let ((writes, writing), (go, wait)) = (channel(), channel());
    let disk = HangingDisk {
        writes,
        go: Mutex::new(wait),
    };
    let mut cx = TestAppContext::single();
    let (view, vcx) = Computer::new().start(&mut cx);
    let limit = Duration::from_secs(2);
    let unsaved = vcx.update(|_, cx| {
        ryn_ui::shared::set_open_stores(OpenStores::with_limit(limit), cx);
        ryn_ui::shared::unsaved_notes(cx)
    });
    let write = std::thread::spawn(move || drop(unsaved.keep_typed_on_disk(&disk)));
    writing.recv().unwrap();
    let began = Instant::now();
    end(true, view, vcx);
    assert!(!write.is_finished(), "the end waited for the write");
    let took = began.elapsed();
    assert!(took >= limit, "the end did not wait: {took:?}");
    assert!(took < limit * 2, "a quit has one limit: {took:?}");
    go.send(()).unwrap();
    write.join().unwrap();
}
