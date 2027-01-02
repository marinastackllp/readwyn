use crate::book_quick_changes::{message, quit_with_check_in};
use crate::common;
use crate::common::health::panel;
use crate::common::notebook::two_saved_words;
use crate::common::quit_while_a_change_of_the_library_is_open::click;
use crate::common::smart_shelves::short_reads;
use crate::listen::apply_audiobook;
use crate::quit_while_a_change_of_the_library_is_open::library_with_shelves;

use std::sync::Mutex;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::health::{Check, FixChange, FixField, FixPreview, FixRequest};
use ryn_api::{
    AudiobookState, BookId, BookQueueState, BookQueueStop, HighlightColor, SplitEntry, SplitOutline,
};
use ryn_ui::LibraryWindow;
use ryn_view::health::HealthSheet;
use ryn_view::smart::SmartForm;
use ryn_view::state::{BookTab, NotebookView, Screen};

pub(crate) type View = Entity<LibraryWindow>;
pub(crate) type Act = fn(&View, &mut VisualTestContext);
pub(crate) type Case = (fn() -> Fake, Act, Act, &'static str);

fn quit_two_times(
    (view, vcx): (View, &mut VisualTestContext),
    fails: &Mutex<bool>,
    act: Act,
    ticks: usize,
) -> (usize, Option<String>, usize) {
    *fails.lock().unwrap() = true;
    act(&view, vcx);
    assert!(!message(&view, vcx).is_some_and(|said| said.contains("The disk is full.")));
    quit_with_check_in(ticks, vcx);
    let (first, said) = (vcx.cx.quits(), message(&view, vcx));
    *fails.lock().unwrap() = false;
    quit_with_check_in(ticks, vcx);
    (first, said, vcx.cx.quits())
}

pub(crate) fn a_quit_stops_with_the_message_of_each(cases: &[Case]) {
    let mut wrong = Vec::new();
    for (turn, (fake, before, act, words)) in cases.iter().enumerate() {
        let mut cx = TestAppContext::single();
        let fake = fake();
        let fails = fake.saves_fail.clone();
        let (view, vcx) = open_with(&mut cx, fake);
        before(&view, vcx);
        let ticks = if turn % 2 == 0 { 1000 } else { 0 };
        let ended = quit_two_times((view, vcx), &fails, *act, ticks);
        if ended != (0, Some((*words).to_owned()), 1) {
            wrong.push((turn, *words, ended));
        }
    }
    assert_eq!(wrong, []);
}

pub(crate) fn two_parts() -> Fake {
    let mut fake = Fake::new(numbered_books(2));
    let entry = |label: &str, words_before| SplitEntry {
        label: label.into(),
        depth: 0,
        words_before,
        splittable: true,
        front_page: false,
    };
    fake.outline = Some(SplitOutline {
        entries: vec![entry("Book One", 0), entry("Book Two", 25_000)],
        words: 50_000,
        words_per_page: 250,
    });
    fake
}

#[test]
fn a_quit_stops_with_the_message_of_the_voice_of_an_audiobook_that_the_library_refuses() {
    a_quit_stops_with_the_message_of_each(&[(
        || {
            let fake = two_books();
            fake.details.lock().unwrap()[1].narrated = true;
            fake
        },
        |view, vcx| {
            update(view, vcx, |v, _, cx| v.select_book(BookId(2), cx));
            let heart = natural_voice("natural-heart", "Heart", "American");
            let none = AudiobookState::None {
                voice: Some(heart.clone()),
                voices: vec![heart],
                automatic: true,
                kept: Some(12),
            };
            apply_audiobook(view, vcx, none);
        },
        |_, vcx| click(vcx, Role::Button, "Continue"),
        "The setting was not saved. The disk is full.",
    )]);
}

#[test]
fn a_quit_stops_with_the_message_of_an_audiobook_that_does_not_start() {
    a_quit_stops_with_the_message_of_each(
        &[(
            two_books as fn() -> Fake,
            (|view, vcx| {
                update(view, vcx, |v, _, cx| v.select_book(BookId(2), cx));
                let heart = natural_voice("natural-heart", "Heart", "American");
                let none = AudiobookState::None {
                    voice: Some(heart.clone()),
                    voices: vec![heart],
                    automatic: true,
                    kept: Some(12),
                };
                apply_audiobook(view, vcx, none);
            }) as Act,
            (|_, vcx| click(vcx, Role::Button, "Continue")) as Act,
            "The audiobook was not made. The disk is full.",
        ); 2],
    );
}

pub(crate) const OPEN_THE_CLASSICS: Act = |view, vcx| {
    update(view, vcx, |v, _, cx| v.open_book_source(cx));
    settle(vcx);
    look_at_queue(vcx);
};

#[test]
fn a_quit_stops_with_the_message_of_classics_that_do_not_download() {
    let words = "The downloads were not changed. The disk is full.";
    a_quit_stops_with_the_message_of_each(&[
        (
            || with_source(two_books(), source_entries()),
            |view, vcx| {
                OPEN_THE_CLASSICS(view, vcx);
                update(view, vcx, |v, w, cx| v.ask_download_shown(w, cx));
                settle(vcx);
            },
            |_, vcx| click(vcx, Role::Button, "Download 11 books"),
            words,
        ),
        (
            || {
                let fake = with_source(two_books(), source_entries());
                let stopped = BookQueueState::Stopped(BookQueueStop::User);
                fake.source.set_queue(book_queue(stopped));
                fake
            },
            OPEN_THE_CLASSICS,
            |_, vcx| click(vcx, Role::Button, "Continue"),
            words,
        ),
    ]);
}

#[test]
fn a_quit_stops_with_the_message_of_a_split_or_a_removed_audiobook_that_the_library_refuses() {
    a_quit_stops_with_the_message_of_each(&[
        (
            two_parts,
            |view, vcx| {
                update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
                update(view, vcx, |v, _, cx| v.open_split(cx));
                let form = view.read_with(vcx, |v, _| v.split_form().cloned());
                let mut form = form.expect("the sheet is open");
                form.checked = vec![true, true];
                update(view, vcx, |v, _, cx| v.open_split_with(form, cx));
            },
            |view, vcx| view.update(vcx, |v, cx| v.split_now(cx)),
            "The book was not split. The disk is full.",
        ),
        (
            two_books,
            |view, vcx| {
                update(view, vcx, |v, _, cx| v.select_book(BookId(2), cx));
                let ready = AudiobookState::Ready {
                    bytes: 290_000_000,
                    voice: "Heart".into(),
                    voice_id: "natural-heart".into(),
                    book_voice: None,
                    automatic: false,
                };
                apply_audiobook(view, vcx, ready);
                click(vcx, Role::Button, "Remove…");
                settle(vcx);
            },
            |_, vcx| click(vcx, Role::Button, "Remove audiobook"),
            "The audiobook was not removed. The disk is full.",
        ),
    ]);
}

fn highlighted() -> Fake {
    annotated_middlemarch(vec![anchored("tea", 5, 19, HighlightColor::Yellow)])
}

fn open_highlights(view: &View, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Highlights, window, cx);
    });
}

fn delete_highlight(_: &View, vcx: &mut VisualTestContext) {
    click(vcx, Role::Button, "Delete");
}

#[test]
fn a_quit_stops_with_the_message_of_a_change_of_a_highlight_that_the_library_refuses() {
    a_quit_stops_with_the_message_of_each(&[
        (
            highlighted,
            open_highlights,
            |view, vcx| {
                view.update(vcx, |v, cx| {
                    v.set_highlight_colour(0, HighlightColor::Pink, cx);
                });
            },
            "The colour of the highlight was not saved. The disk is full.",
        ),
        (
            highlighted,
            open_highlights,
            delete_highlight,
            "The highlight was not deleted. The disk is full.",
        ),
        (
            highlighted,
            |view, vcx| {
                open_highlights(view, vcx);
                delete_highlight(view, vcx);
                settle(vcx);
            },
            |view, vcx| view.update(vcx, |v, cx| v.undo_delete(cx)),
            "The highlight was not restored. The disk is full.",
        ),
        (
            two_saved_words,
            |view, vcx| {
                update(view, vcx, |v, _, cx| {
                    v.go(Screen::Notebook, cx);
                    v.set_notebook_view(NotebookView::Words, cx);
                });
            },
            |view, vcx| {
                view.update_in(vcx, |v, window, cx| v.remove_word_group_in(0, window, cx));
            },
            "The word was not removed. The disk is full.",
        ),
    ]);
}

#[test]
fn a_quit_stops_with_the_message_of_a_change_of_a_shelf_that_the_library_refuses() {
    const SAVE: Act = |view, vcx| view.update(vcx, |v, cx| v.save_smart_shelf(cx));
    const DELETE: Act = |view, vcx| view.update(vcx, |v, cx| v.delete_smart_shelf(cx));
    a_quit_stops_with_the_message_of_each(&[
        (
            library_with_shelves,
            |view, vcx| {
                update(view, vcx, |v, _, cx| {
                    v.open_smart_form(SmartForm::with("Soon", short_reads().rules), cx);
                });
            },
            SAVE,
            "The shelf was not saved. The disk is full.",
        ),
        (
            library_with_shelves,
            |view, vcx| {
                update(view, vcx, |v, _, cx| v.edit_smart_shelf(&short_reads(), cx));
            },
            DELETE,
            "The shelf was not deleted. The disk is full.",
        ),
        (
            library_with_shelves,
            |view, vcx| {
                update(view, vcx, |v, _, cx| {
                    let mut form = SmartForm::of_hand_shelf("Victorian");
                    form.name = "Old novels".into();
                    v.open_smart_form(form, cx);
                });
            },
            SAVE,
            "The shelf was not saved. The disk is full.",
        ),
        (
            library_with_shelves,
            |view, vcx| {
                update(view, vcx, |v, _, cx| v.edit_hand_shelf("Victorian", cx));
            },
            DELETE,
            "The shelf was not deleted. The disk is full.",
        ),
    ]);
}

pub(crate) fn open_health(view: &View, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| v.go(Screen::Health, cx));
}

fn mark_not_duplicates(view: &View, vcx: &mut VisualTestContext) {
    view.update(vcx, |v, cx| v.mark_not_duplicates(0, cx));
}

const NOT_MARKED: &str =
    "Readwyn could not save whether these books are duplicates. The disk is full.";

#[test]
fn a_quit_stops_with_the_message_of_a_mark_of_library_health_that_the_library_refuses() {
    a_quit_stops_with_the_message_of_each(&[
        (panel, open_health, mark_not_duplicates, NOT_MARKED),
        (
            panel,
            |view, vcx| {
                open_health(view, vcx);
                mark_not_duplicates(view, vcx);
                settle(vcx);
            },
            |view, vcx| view.update(vcx, |v, cx| v.undo_not_duplicates(cx)),
            NOT_MARKED,
        ),
        (
            panel,
            open_health,
            |view, vcx| {
                view.update(vcx, |v, cx| v.ignore_finding(BookId(3), Check::Case, cx));
            },
            "The list was not changed. The disk is full.",
        ),
    ]);
}

#[test]
fn a_quit_stops_with_the_message_of_a_repair_of_library_health_that_the_library_refuses() {
    a_quit_stops_with_the_message_of_each(&[
        (
            panel,
            |view, vcx| {
                open_health(view, vcx);
                update(view, vcx, |v, _, cx| v.open_duplicate_merge(0, cx));
            },
            |view, vcx| view.update(vcx, |v, cx| v.apply_merge(cx)),
            "The books were not combined. The disk is full.",
        ),
        (
            panel,
            |view, vcx| {
                open_health(view, vcx);
                update(view, vcx, |v, _, cx| {
                    v.open_fix(FixRequest::Case { book: None }, cx);
                });
                let change = FixChange {
                    book: BookId(3),
                    title: "MIDDLEMARCH".into(),
                    field: FixField::Title,
                    before: "MIDDLEMARCH".into(),
                    after: "Middlemarch".into(),
                    authors: Vec::new(),
                    series: None,
                };
                update(view, vcx, |v, _, _| {
                    let Some(HealthSheet::Fix(sheet)) = &mut v.state.health.sheet else {
                        panic!("the sheet is open");
                    };
                    sheet.preview = Some(FixPreview {
                        changes: vec![change],
                        ..FixPreview::default()
                    });
                });
            },
            |view, vcx| view.update(vcx, |v, cx| v.apply_fix(cx)),
            "The details were not saved. The disk is full.",
        ),
    ]);
}

#[test]
fn a_quit_stops_with_the_message_of_a_name_of_a_device_that_this_computer_refuses() {
    let mut cx = TestAppContext::single();
    let backend = Devices::new(vec![kobo_with_id()]);
    let fails = backend.rename_fails.clone();
    let (view, vcx) = open_devices(&mut cx, backend);
    update(&view, vcx, |v, window, cx| {
        v.open_place(Screen::Sync, window, cx);
    });
    update(&view, vcx, |v, window, cx| {
        v.start_device_rename(window, cx)
    });
    vcx.simulate_input("Bo");
    let ended = quit_two_times(
        (view, vcx),
        &fails,
        |view, vcx| view.update_in(vcx, |v, window, cx| v.save_device_name(window, cx)),
        1000,
    );
    let words = "The name of the device was not saved. The disk is full.";
    assert_eq!(ended, (0, Some(words.to_owned()), 1));
}
