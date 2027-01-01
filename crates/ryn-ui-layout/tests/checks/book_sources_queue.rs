use crate::common;

use common::*;
use std::time::Duration;

use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::state::Screen;

fn page(
    cx: &mut TestAppContext,
    queue: BookQueue,
) -> (Entity<LibraryWindow>, &mut VisualTestContext, FakeSource) {
    let fake = with_source(two_books(), source_entries());
    let source = fake.source.clone();
    source.set_queue(queue);
    let (view, vcx) = open_source(cx, fake, LargerText::Off, 1280., 800.);
    look_at_queue(vcx);
    (view, vcx, source)
}

fn library_page(
    cx: &mut TestAppContext,
    queue: BookQueue,
    width: f32,
) -> (Entity<LibraryWindow>, &mut VisualTestContext, FakeSource) {
    let fake = with_source(two_books(), source_entries());
    let source = fake.source.clone();
    let (view, vcx) = open_a11y(cx, fake, Appearance::default(), width, 800.);
    source.set_queue(queue);
    look_at_queue(vcx);
    (view, vcx, source)
}

fn focus_name(vcx: &mut VisualTestContext) -> String {
    focused(vcx).map(|(_, name)| name).unwrap_or_default()
}

fn shown_error(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, _| {
        let notices = &v.state.notices;
        notices.message.clone().filter(|_| notices.is_error)
    })
}

fn stopped(reason: BookQueueStop) -> BookQueue {
    book_queue(BookQueueState::Stopped(reason))
}

#[test]
fn stop_and_continue_keep_the_focus_and_cancel_goes_to_the_books() {
    let mut cx = TestAppContext::single();
    let (_view, vcx, source) = page(&mut cx, book_queue(BookQueueState::Running));
    let nodes = tree(vcx);
    let bar = starting(&nodes, Role::ProgressIndicator, "Downloading 4 of 12 books");
    assert!(bar.is_some(), "the bar has the name of its notice");
    assert!(press_to(
        vcx,
        "shift-tab",
        5,
        Role::Button,
        "Stop the download"
    ));
    press(vcx, "enter");
    assert_eq!(focus_name(vcx), "Continue the download");
    press(vcx, "enter");
    assert_eq!(focus_name(vcx), "Stop the download");
    press(vcx, "enter");
    press(vcx, "tab");
    assert_eq!(focus_name(vcx), "Cancel download");
    press(vcx, "enter");
    assert!(focus_name(vcx).starts_with("The Harbour at Wexley"));
    assert!(live_statuses(vcx).contains(&"Download cancelled".to_owned()));
    use BookQueueControl::*;
    assert_eq!(source.controls(), [Stop, Continue, Stop, DismissAll]);
}

#[test]
fn a_book_that_failed_stays_marked_after_dismiss() {
    let mut cx = TestAppContext::single();
    let (_view, vcx, source) = page(&mut cx, failed_queue());
    assert_eq!(source.controls(), [BookQueueControl::EndShown]);
    assert!(buttons(vcx).contains(&"Try again to download The Grammar of Rivers".to_owned()));
    click_on(vcx, "source-notice-dismiss");
    assert!(focus_name(vcx).starts_with("The Harbour at Wexley"));
    let nodes = tree(vcx);
    let tile = starting(&nodes, Role::Button, "The Grammar of Rivers, by").expect("the tile");
    let words = tile.description().unwrap_or_default();
    assert!(words.starts_with("not downloaded"), "{words}");
}

#[test]
fn the_page_of_a_book_changes_its_button_with_the_queue() {
    let mut cx = TestAppContext::single();
    let (_view, vcx, _source) = page(&mut cx, BookQueue::default());
    click_on(vcx, "source-cover b6");
    press(vcx, "enter");
    assert_eq!(focus_name(vcx), "Stop the download");
    press(vcx, "enter");
    assert_eq!(focus_name(vcx), "Continue the download");
}

#[test]
fn the_sidebar_shows_the_queue_on_the_other_pages() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _source) = library_page(&mut cx, book_queue(BookQueueState::Running), 1280.);
    let nodes = tree(vcx);
    let section = starting(&nodes, Role::Button, "Downloading books").expect("the section");
    assert_eq!(section.description(), Some("Opens Readwyn Classics."));
    click_on(vcx, "queue-section");
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.screen),
        Screen::BookSources
    );
    assert!(starting(&tree(vcx), Role::Button, "Downloading books").is_none());
    click_on(vcx, "source-cover b6");
    assert!(starting(&tree(vcx), Role::Button, "Downloading books").is_some());
}

#[test]
fn the_sidebar_continues_a_stopped_queue() {
    let mut cx = TestAppContext::single();
    let (_view, vcx, source) = library_page(&mut cx, stopped(BookQueueStop::DiskFull), 1280.);
    let shown = buttons(vcx);
    for wanted in [
        "Show the download in Readwyn Classics",
        "Continue the download",
    ] {
        assert!(shown.contains(&wanted.to_owned()), "{shown:?}");
    }
    click_on(vcx, "queue-button 1");
    assert_eq!(source.controls(), [BookQueueControl::Continue]);
}

#[test]
fn a_window_with_the_rail_says_a_fault_and_marks_the_sidebar() {
    let mut cx = TestAppContext::single();
    let (view, vcx, source) = library_page(&mut cx, book_queue(BookQueueState::Running), 640.);
    source.set_queue(stopped(BookQueueStop::NoNetwork));
    look_at_queue(vcx);
    let nodes = tree(vcx);
    let show = starting(&nodes, Role::Button, "Show sidebar").expect("the button");
    assert_eq!(show.description(), Some("The download stopped"));
    let error = shown_error(&view, vcx);
    assert_eq!(
        error.as_deref(),
        Some("The download stopped: the connection was lost. 3 of 12 books are in Home library.")
    );
    source.set_queue(book_queue(BookQueueState::Running));
    look_at_queue(vcx);
    let error = shown_error(&view, vcx);
    assert_eq!(error, None, "the fault ended");
}

#[test]
fn the_buttons_of_the_sidebar_share_a_row_if_their_names_fit() {
    let mut cx = TestAppContext::single();
    let queue = stopped(BookQueueStop::DiskFull);
    let (_view, vcx, _source) = library_page(&mut cx, queue, 1280.);
    let section = bounds(vcx, "queue-section");
    let show = bounds(vcx, "queue-button 0");
    let go_on = bounds(vcx, "queue-button 1");
    assert_eq!(show.top(), go_on.top());
    assert!((f(go_on.left()) - f(show.right()) - 6.).abs() < 1.);
    assert!(go_on.right() < section.right());
}

#[test]
fn the_page_takes_the_toast_of_a_fault_away() {
    let mut cx = TestAppContext::single();
    let running = book_queue(BookQueueState::Running);
    let (view, vcx, source) = library_page(&mut cx, running, 1280.);
    let mut ended = failed_queue();
    ended.state = BookQueueState::Ended { shown: false };
    source.set_queue(ended);
    look_at_queue(vcx);
    let error = shown_error(&view, vcx).expect("the fault");
    assert!(error.contains("did not download"), "{error}");
    update(&view, vcx, |v, _, cx| v.open_book_source(cx));
    assert_eq!(shown_error(&view, vcx), None, "the notice says it");
    bounds(vcx, "source-notice");
}

#[test]
fn the_end_shows_one_toast_and_the_window_takes_the_result() {
    let mut cx = TestAppContext::single();
    let (view, vcx, source) = library_page(&mut cx, book_queue(BookQueueState::Running), 1280.);
    source.set_queue(BookQueue {
        state: BookQueueState::Ended { shown: false },
        libraries: vec![home_added(12)],
        ..BookQueue::default()
    });
    // The toast goes away after some seconds.
    for _ in 0..12 {
        vcx.executor().advance_clock(Duration::from_millis(500));
        settle(vcx);
        if view.read_with(vcx, |v, _| v.state.notices.message.is_some()) {
            break;
        }
    }
    assert_eq!(source.controls(), [BookQueueControl::EndShown]);
    let said = said(vcx);
    assert!(
        said.iter().any(|s| s == "Added 12 books to Home library."),
        "{said:?}"
    );
}

#[test]
fn the_library_loads_again_for_a_group_of_books_that_arrive_quickly() {
    let mut cx = TestAppContext::single();
    let (_view, vcx, source) = page(&mut cx, book_queue(BookQueueState::Running));
    let before = source.change(|a| a.files_asked);
    for n in 0..6 {
        source.change(|a| a.queue.libraries[0].added = 4 + n);
        vcx.executor().advance_clock(Duration::from_millis(500));
        vcx.run_until_parked();
    }
    let running = source.change(|a| a.files_asked) - before;
    assert!((1..=4).contains(&running), "{running} questions");

    source.change(|a| {
        a.queue.books.clear();
        a.queue.libraries[0].added = 15;
        a.queue.state = BookQueueState::Ended { shown: false };
    });
    let before = source.change(|a| a.files_asked);
    vcx.executor().advance_clock(Duration::from_millis(500));
    vcx.run_until_parked();
    assert!(source.change(|a| a.files_asked) > before, "the last books");
}

/// The Undo that a fault covered shows after the fault ends without "Dismiss".
fn the_undo_under_a_fault_shows_after_it(
    width: f32,
    fault: impl FnOnce(&Entity<LibraryWindow>, &mut VisualTestContext, &FakeSource),
    end: impl FnOnce(&Entity<LibraryWindow>, &mut VisualTestContext, &FakeSource),
) {
    let mut cx = TestAppContext::single();
    let running = book_queue(BookQueueState::Running);
    let (view, vcx, source) = library_page(&mut cx, running, width);
    let library = view.read_with(vcx, |v, _| v.state.library.current.clone());
    let deleted = ryn_view::book::UndoDelete {
        target: ryn_view::book::BookTarget {
            library: library.expect("a library"),
            book: BookId(1),
        },
        annotation: anchored("tea", 5, 19, HighlightColor::Pink),
    };
    let undo = ryn_view::reader::source::Notice::highlight_deleted(Some(deleted), 0).undo;
    let refused = ryn_ui::shared::Change::HighlightUndone {
        undo: undo.expect("the Undo"),
        error: Some("Not restored.".into()),
    };
    vcx.update(|_, cx| ryn_ui::shared::publish(refused, cx));
    settle(vcx);
    fault(&view, vcx, &source);
    settle(vcx);
    assert!(vcx.debug_bounds("undo-delete").is_none(), "it waits");
    assert_ne!(shown_error(&view, vcx).as_deref(), Some("Not restored."));
    end(&view, vcx, &source);
    settle(vcx);
    assert_eq!(shown_error(&view, vcx).as_deref(), Some("Not restored."));
    bounds(vcx, "undo-delete");
}

#[test]
fn an_undo_shows_after_a_fault_that_a_poll_of_the_queue_ends() {
    the_undo_under_a_fault_shows_after_it(
        640.,
        |_, vcx, source| {
            source.set_queue(stopped(BookQueueStop::NoNetwork));
            look_at_queue(vcx);
        },
        |_, vcx, source| {
            source.set_queue(book_queue(BookQueueState::Running));
            look_at_queue(vcx);
        },
    );
}

#[test]
fn an_undo_shows_after_a_fault_that_the_page_of_the_queue_ends() {
    the_undo_under_a_fault_shows_after_it(
        1280.,
        |_, vcx, source| {
            let mut ended = failed_queue();
            ended.state = BookQueueState::Ended { shown: false };
            source.set_queue(ended);
            look_at_queue(vcx);
        },
        |view, vcx, _| update(view, vcx, |v, _, cx| v.open_book_source(cx)),
    );
}

#[test]
fn an_undo_shows_after_a_fault_that_a_poll_of_the_connection_ends() {
    const AWAY: &str = "The server is away.";
    the_undo_under_a_fault_shows_after_it(
        1280.,
        |view, vcx, _| {
            update(view, vcx, |v, _, cx| {
                v.state.server.connection_unread = Some(AWAY.into());
                let fault = ryn_text::text!("server-not-loaded", reason = AWAY);
                v.state.notices.error(fault);
                v.state.undos.toast_replaced(true);
                cx.notify();
            })
        },
        |_, vcx, _| vcx.executor().advance_clock(Duration::from_secs(10)),
    );
}
