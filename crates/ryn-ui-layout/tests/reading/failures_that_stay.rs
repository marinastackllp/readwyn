use crate::book_quick_changes::message;
use crate::comic::{open_comic, update_comic};
use crate::common;
use crate::common::comic::comic;
use crate::common::library3d::{enter_in, view_3d};

use std::time::Duration;

use common::*;
use gpui::accesskit::Role;
use gpui::{Context, Entity, TestAppContext, VisualTestContext};
use ryn_api::{Appearance, BookId, HighlightColor, LibraryId, ReadingDirection};
use ryn_ui::LibraryWindow;
use ryn_view::reader::source::Notice;
use ryn_view::state::Screen;

type View = Entity<LibraryWindow>;
type Change = fn(&mut LibraryWindow, &mut Context<LibraryWindow>);

const NOT_RESTORED: &str = "The highlight was not restored. The other computer is offline.";

const CHANGES: [(Change, &str); 4] = [
    (
        |v, cx| v.set_rating(Some(4), cx),
        "The rating of Middlemarch was not saved. The disk is full.",
    ),
    (
        |v, cx| v.set_shelf("Sci-fi".into(), true, cx),
        "Middlemarch was not added to Sci-fi. The disk is full.",
    ),
    (
        |v, cx| v.set_shelf("Novels".into(), true, cx),
        "Middlemarch was not added to Novels. The disk is full.",
    ),
    (
        |v, cx| v.set_shelf("Classics".into(), true, cx),
        "Middlemarch was not added to Classics. The disk is full.",
    ),
];

fn offers_undo(vcx: &mut VisualTestContext) -> bool {
    settle(vcx);
    vcx.debug_bounds("undo-delete").is_some()
}

fn message_after_a_while(view: &View, vcx: &mut VisualTestContext) -> Option<String> {
    vcx.executor().advance_clock(Duration::from_secs(20));
    settle(vcx);
    message(view, vcx)
}

/// The library refuses the first `refused` changes of the book, and then each Undo.
fn a_refused_undo_is_named_and_keeps_its_button(refused: usize, undos: usize) {
    let mut cx = TestAppContext::single();
    let highlights = [("tea", 5), ("rain", 30)].map(|(id, at)| {
        let end = at + 10;
        anchored(id, at, end, HighlightColor::Pink)
    });
    let fake = annotated_middlemarch(highlights[..undos].to_vec());
    let (details, restore) = (fake.details.clone(), fake.restore_fails.clone());
    let saves_fail = fake.saves_fail.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    *saves_fail.lock().unwrap() = true;
    for (change, _) in &CHANGES[..refused] {
        update(&view, vcx, |v, _, cx| change(v, cx));
    }
    *saves_fail.lock().unwrap() = false;
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    *restore.lock().unwrap() = true;
    for _ in 0..undos {
        update(&view, vcx, |v, window, cx| {
            v.delete_annotation_in(0, window, cx)
        });
        click_on(vcx, "undo-delete");
    }
    let shown = message(&view, vcx).expect("the refusal shows");
    assert!(shown.contains(NOT_RESTORED), "{refused}: {shown}");
    assert!(offers_undo(vcx), "{refused}: {shown}");

    *restore.lock().unwrap() = false;
    for left in (0..undos).rev() {
        let shown = message(&view, vcx).unwrap_or_default();
        assert!(shown.contains(NOT_RESTORED), "{refused}: {shown}");
        click_on(vcx, "undo-delete");
        let stored = details.lock().unwrap()[0].annotations.len();
        assert_eq!(stored, undos - left, "{refused}");
    }
    let mut named = String::new();
    while let Some(shown) = message(&view, vcx) {
        assert!(!offers_undo(vcx), "{refused}: {shown}");
        named += &shown;
        click_on(vcx, "toast-dismiss");
    }
    for (_, words) in &CHANGES[..refused] {
        assert_eq!(named.matches(words).count(), 1, "{words} in {named}");
    }
}

#[test]
fn a_refused_undo_as_the_first_or_the_third_failure_keeps_its_button() {
    a_refused_undo_is_named_and_keeps_its_button(0, 1);
    a_refused_undo_is_named_and_keeps_its_button(2, 1);
}

#[test]
fn a_refused_undo_as_the_fourth_failure_is_named_with_its_button() {
    a_refused_undo_is_named_and_keeps_its_button(3, 1);
}

#[test]
fn a_refused_undo_as_the_fifth_failure_is_named_with_its_button() {
    a_refused_undo_is_named_and_keeps_its_button(4, 1);
}

#[test]
fn each_of_two_refused_undos_after_three_failures_is_named_with_its_button() {
    a_refused_undo_is_named_and_keeps_its_button(3, 2);
}

#[test]
fn an_undo_that_waits_under_a_failure_shows_if_the_failure_ends_by_itself() {
    let mut cx = TestAppContext::single();
    let fake = annotated_middlemarch(vec![anchored("tea", 5, 19, HighlightColor::Pink)]);
    let saves_fail = fake.saves_fail.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    update(&view, vcx, |v, window, cx| {
        v.delete_annotation_in(0, window, cx)
    });
    let appearance = |larger_covers| Appearance {
        larger_covers,
        ..Appearance::default()
    };
    for fails in [true, false] {
        *saves_fail.lock().unwrap() = fails;
        update(&view, vcx, |v, _, cx| {
            v.set_appearance(appearance(true), cx)
        });
        assert_eq!(offers_undo(vcx), !fails);
    }
    assert_eq!(message(&view, vcx).as_deref(), Some("Highlight deleted."));
}

fn a_second_try_ends_the_failure(change: Change, words: &str) {
    let mut cx = TestAppContext::single();
    let mut books = numbered_books(2);
    books[0].row.title = "Middlemarch".into();
    let fake = Fake::new(books);
    let saves_fail = fake.saves_fail.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    *saves_fail.lock().unwrap() = true;
    update(&view, vcx, |v, _, cx| {
        v.state.notices.error("Another failure.");
        change(v, cx);
    });
    let both = format!("Another failure. {words}");
    assert_eq!(message(&view, vcx), Some(both));
    *saves_fail.lock().unwrap() = false;
    update(&view, vcx, |v, _, cx| change(v, cx));
    let left = message_after_a_while(&view, vcx);
    assert_eq!(left.as_deref(), Some("Another failure."), "{words}");
}

#[test]
fn a_change_of_a_book_that_is_stored_at_the_second_try_ends_its_failure() {
    for (change, words) in &CHANGES[..2] {
        a_second_try_ends_the_failure(*change, words);
    }
}

#[test]
fn a_change_of_many_books_that_is_stored_at_the_second_try_ends_its_failure() {
    a_second_try_ends_the_failure(
        |v, cx| {
            v.state.selection.select_all(&[BookId(1), BookId(2)]);
            v.set_selection_shelf("Novels".into(), true, None, cx);
        },
        "The books were not added to Novels. The disk is full.",
    );
}

#[test]
fn a_setting_that_is_stored_at_the_second_try_ends_its_failure() {
    a_second_try_ends_the_failure(
        |v, cx| {
            let larger = Appearance {
                larger_covers: true,
                ..Appearance::default()
            };
            v.set_appearance(larger, cx)
        },
        "The setting was not saved. The disk is full.",
    );
}

#[test]
fn got_it_that_is_stored_at_the_second_try_ends_its_failure() {
    let mut cx = TestAppContext::single();
    let fake = common::library3d::fake();
    let saves_fail = fake.saves_fail.clone();
    let (view, _, vcx) = enter_in(&mut cx, fake);
    for fails in [true, false] {
        *saves_fail.lock().unwrap() = fails;
        view_3d(&view, vcx).update(vcx, |l, cx| {
            l.show_controls(cx);
            l.close_card(cx);
        });
        settle(vcx);
        assert_eq!(message(&view, vcx).is_some(), fails);
    }
}

fn notices(count: usize) -> Vec<Notice> {
    let texts = ["One.", "Two.", "Three.", "Four."];
    texts[..count].iter().map(|t| Notice::failure(*t)).collect()
}

fn the_window_shows_each(count: usize, view: &View, vcx: &mut VisualTestContext) {
    let shown = message_after_a_while(view, vcx);
    if count == 1 {
        assert_eq!(shown.as_deref(), Some("One."));
    } else {
        let all = "One. Two. Three. And 1 more problem.";
        assert_eq!(shown.as_deref(), Some(all));
        click_on(vcx, "toast-dismiss");
        assert_eq!(message(view, vcx).as_deref(), Some("Four."));
    }
    click_on(vcx, "toast-dismiss");
    assert_eq!(message(view, vcx), None);
}

fn open_book(cx: &mut TestAppContext) -> (View, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 4, vec![]);
    let book = reader_book("Middlemarch", &chapter, 0);
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    open_reader(cx, fake, book, chapter, 1280., 800.)
}

fn show_in_book(view: &View, vcx: &mut VisualTestContext, notices: Vec<Notice>) {
    update_reader(view, vcx, |r, _, cx| {
        for notice in notices {
            r.show_notice(notice, cx);
        }
    });
}

#[test]
fn a_book_that_closes_gives_its_failures_to_the_window() {
    for count in [1, 4] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_book(&mut cx);
        show_in_book(&view, vcx, notices(count));
        update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
        the_window_shows_each(count, &view, vcx);
    }
}

#[test]
fn a_comic_that_closes_gives_its_failures_to_the_window() {
    for count in [1, 4] {
        let mut cx = TestAppContext::single();
        let (view, vcx, _) = open_comic(&mut cx, comic(ReadingDirection::LeftToRight), 1280.);
        update_comic(&view, vcx, |c, _, cx| {
            for notice in notices(count) {
                c.show_notice(notice, cx);
            }
        });
        update_comic(&view, vcx, |c, _, cx| c.close(cx));
        the_window_shows_each(count, &view, vcx);
    }
}

#[test]
fn a_dismissed_failure_of_a_book_does_not_come_back_in_the_window() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    show_in_book(&view, vcx, notices(1));
    click_on(vcx, "reader-toast-dismiss");
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    assert_eq!(message_after_a_while(&view, vcx), None);
}

fn undo_of_a_deleted_highlight() -> Box<ryn_view::reader::source::UndoHighlight> {
    let deleted = ryn_view::book::UndoDelete {
        target: ryn_view::book::BookTarget {
            library: LibraryId("home".into()),
            book: BookId(1),
        },
        annotation: anchored("tea", 5, 19, HighlightColor::Pink),
    };
    let undo = Notice::highlight_deleted(Some(deleted), 0).undo;
    undo.expect("the Undo")
}

/// The refused Undo takes the third place, and the failures after the first two are only a number.
#[test]
fn a_book_gives_its_failures_and_its_refused_undo_to_a_window_that_shows_a_failure() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.state.notices.error("In the window.");
        cx.notify();
    });
    let mut all = notices(4);
    all.push(Notice::undo_failed(
        "Not restored.",
        undo_of_a_deleted_highlight(),
    ));
    show_in_book(&view, vcx, all);
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    assert!(offers_undo(vcx));
    assert_eq!(
        message_after_a_while(&view, vcx).as_deref(),
        Some("In the window. One. Not restored. And 3 more problems.")
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    assert!(find_node(vcx, Role::Button, "Undo").is_some());
    click_on(vcx, "toast-dismiss");
    assert!(!offers_undo(vcx));
    let others = message(&view, vcx).unwrap_or_default();
    for words in ["Two.", "Three.", "Four."] {
        assert!(others.contains(words), "{words} in {others}");
    }
}

/// The library window has the refused Undo, and the comic only says it.
fn open_comic_that_says_a_refused_undo(
    cx: &mut TestAppContext,
) -> (
    View,
    &mut VisualTestContext,
    Entity<ryn_ui::comic::ComicView>,
) {
    let mut fake = annotated_middlemarch(vec![]);
    fake.details.lock().unwrap()[0].row.formats = vec![ryn_api::Format::Cbz];
    fake.comic = Some(one_page_comic());
    let (view, vcx) = open_with(cx, fake);
    update(&view, vcx, |v, window, cx| {
        v.select_book(BookId(1), cx);
        v.open_reader(window, cx);
    });
    let comic = view.read_with(vcx, |v, _| v.comic.clone());
    comic
        .as_ref()
        .expect("the comic is open")
        .update(vcx, |c, cx| {
            c.show_notice(Notice::failure("In the comic."), cx);
        });
    let refused = ryn_ui::shared::Change::HighlightUndone {
        undo: undo_of_a_deleted_highlight(),
        error: Some("Not restored.".into()),
    };
    vcx.update(|_, cx| ryn_ui::shared::publish(refused, cx));
    settle(vcx);
    let comic = comic.expect("the comic is open");
    assert_eq!(
        said_by(&comic, vcx).as_deref(),
        Some("In the comic. Not restored.")
    );
    (view, vcx, comic)
}

fn said_by(
    comic: &Entity<ryn_ui::comic::ComicView>,
    vcx: &mut VisualTestContext,
) -> Option<String> {
    settle(vcx);
    comic.read_with(vcx, |c, _| {
        c.state.notices.shown().map(|notice| notice.text.clone())
    })
}

#[test]
fn an_undo_that_works_after_a_comic_closed_ends_its_failure() {
    let mut cx = TestAppContext::single();
    let (view, vcx, comic) = open_comic_that_says_a_refused_undo(&mut cx);
    comic.update(vcx, |c, cx| c.close(cx));
    assert!(offers_undo(vcx));
    let both = "Not restored. In the comic.";
    assert_eq!(message(&view, vcx).as_deref(), Some(both));
    click_on(vcx, "undo-delete");
    assert_eq!(message(&view, vcx).as_deref(), Some("In the comic."));
}

#[test]
fn a_refused_undo_that_the_user_dismissed_in_the_window_goes_from_the_comic() {
    let mut cx = TestAppContext::single();
    let (view, vcx, comic) = open_comic_that_says_a_refused_undo(&mut cx);
    update(&view, vcx, |v, _, cx| v.dismiss_message(cx));
    assert_eq!(said_by(&comic, vcx).as_deref(), Some("In the comic."));
    comic.update(vcx, |c, cx| c.close(cx));
    assert!(!offers_undo(vcx));
    assert_eq!(message(&view, vcx).as_deref(), Some("In the comic."));
}

/// The library can be on another computer that does not answer.
#[test]
fn a_book_that_closes_gives_its_failures_before_the_library_answers() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    show_in_book(&view, vcx, notices(1));
    let reader = view.read_with(vcx, |v, _| v.reader.clone());
    vcx.update(|_, cx| {
        reader
            .expect("the reader")
            .update(cx, |r, cx| r.close_book(cx));
    });
    let (is_closed, message) = view.read_with(vcx, |v, _| {
        (v.reader.is_none(), v.state.notices.message.clone())
    });
    assert!(is_closed);
    assert_eq!(message.as_deref(), Some("One."));
}
