use crate::common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::*;
use common::{Shared, SlowCall};
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

const AWAY: &str = "Can't reach the Mac.";

#[derive(Clone, Default)]
struct TwoBooks {
    away: Arc<Mutex<bool>>,
    tries: Arc<Mutex<usize>>,
    reviews: Shared<(BookId, Option<String>)>,
    slow: SlowCall,
}

impl TwoBooks {
    fn stored(&self, book: BookId) -> Option<String> {
        let reviews = self.reviews.lock().unwrap();
        let last = reviews.iter().rev().find(|(of, _)| *of == book);
        last.and_then(|(_, review)| review.clone())
    }
}

fn books() -> Vec<BookRow> {
    vec![
        row(1, "Middlemarch", &["George Eliot"]),
        row(2, "Walden", &["Henry David Thoreau"]),
    ]
}

impl PartialBackend for TwoBooks {
    fn services(&self) -> ryn_api::ApiResult<Vec<ryn_api::ServiceInfo>> {
        Ok(Vec::new())
    }
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home", "Home library")])
    }
    fn list_books(&self, _: &LibraryId, _: &BookQuery) -> ApiResult<Vec<BookRow>> {
        Ok(books())
    }
    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        Ok(Facets::default())
    }
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection::this_mac("This Mac"))
    }
    fn book(&self, _: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        let row = books().into_iter().find(|row| row.id == book);
        row.map(detail).ok_or_else(|| ApiError::other("no book"))
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }
    fn set_review(&self, _: &LibraryId, book: BookId, review: Option<String>) -> ApiResult<()> {
        *self.tries.lock().unwrap() += 1;
        let slow = self.slow.lock().unwrap().take();
        if let Some(others) = slow {
            others.advance_clock(Duration::from_secs(5));
        }
        if *self.away.lock().unwrap() {
            return Err(ApiError::new(ErrorKind::Network, AWAY));
        }
        self.reviews.lock().unwrap().push((book, review));
        Ok(())
    }
    fn store_waiting_notes(&self, notes: &[WaitingNote]) -> Vec<WaitingNote> {
        store_waiting(self, notes)
    }
}

fn open_library<'a>(
    cx: &'a mut TestAppContext,
    library: &TwoBooks,
) -> (Entity<LibraryWindow>, &'a mut VisualTestContext) {
    let backend: Arc<dyn Backend> = Arc::new(library.clone());
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (view, vcx) = open_view(
        cx,
        gpui::size(gpui::px(1280.), gpui::px(800.)),
        false,
        move |window, cx| LibraryWindow::new(backend, window, cx),
    );
    (view, vcx)
}

fn type_review(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, book: u64, text: &str) {
    update(view, vcx, |v, _, cx| v.select_book(BookId(book), cx));
    update(view, vcx, |v, window, cx| v.focus_review(window, cx));
    type_text(vcx, text);
}

#[test]
fn a_review_that_did_not_save_goes_again_after_another_book_opened() {
    let mut cx = TestAppContext::single();
    let library = TwoBooks::default();
    let (view, vcx) = open_library(&mut cx, &library);
    let wait = |vcx: &mut gpui::VisualTestContext, seconds: u64| {
        for _ in 0..seconds {
            vcx.executor().advance_clock(Duration::from_secs(1));
            vcx.run_until_parked();
        }
    };
    let message = |vcx: &mut gpui::VisualTestContext| {
        view.read_with(vcx, |v, _| v.state.notices.message.clone())
    };

    *library.away.lock().unwrap() = true;
    type_review(&view, vcx, 1, "A calm book.");
    update(&view, vcx, |v, _, cx| v.select_book(BookId(2), cx));
    let said = format!("Your review was not saved. {AWAY}");
    assert_eq!(message(vcx), Some(said), "the toast says why");

    update(&view, vcx, |v, _, _| v.state.notices.message = None);
    redraw(vcx);
    let tries = *library.tries.lock().unwrap();
    wait(vcx, 40);
    assert!(
        *library.tries.lock().unwrap() > tries,
        "the review goes again"
    );
    assert_eq!(message(vcx), None, "a try after the first gives no toast");
    assert!(library.reviews.lock().unwrap().is_empty());

    *library.away.lock().unwrap() = false;
    wait(vcx, 40);
    assert_eq!(
        *library.reviews.lock().unwrap(),
        vec![(BookId(1), Some("A calm book.".to_owned()))],
        "the library has the review once"
    );
    let tries = *library.tries.lock().unwrap();
    wait(vcx, 40);
    assert_eq!(*library.tries.lock().unwrap(), tries, "nothing goes again");
}

#[test]
fn a_quit_saves_the_review_that_waits() {
    let mut cx = TestAppContext::single();
    let library = TwoBooks::default();
    let (view, vcx) = open_library(&mut cx, &library);
    type_review(&view, vcx, 1, "A calm book.");
    assert_eq!(*library.tries.lock().unwrap(), 0, "the save waits");
    // Not `vcx`: the quit frees it.
    cx.quit();
    assert_eq!(
        *library.reviews.lock().unwrap(),
        vec![(BookId(1), Some("A calm book.".to_owned()))]
    );
}

#[test]
fn a_close_of_the_window_saves_each_review_that_waits() {
    let mut cx = TestAppContext::single();
    let library = TwoBooks::default();
    let (view, vcx) = open_library(&mut cx, &library);
    *library.away.lock().unwrap() = true;
    type_review(&view, vcx, 1, "A calm book.");
    type_review(&view, vcx, 2, "A cold pond.");
    *library.away.lock().unwrap() = false;
    assert!(library.reviews.lock().unwrap().is_empty());
    drop(view);
    vcx.update(|window, _| window.remove_window());
    vcx.run_until_parked();
    let mut saved = library.reviews.lock().unwrap().clone();
    saved.sort_by_key(|(book, _)| book.0);
    assert_eq!(
        saved,
        vec![
            (BookId(1), Some("A calm book.".to_owned())),
            (BookId(2), Some("A cold pond.".to_owned())),
        ]
    );
}

#[test]
fn the_library_keeps_no_review_that_the_user_deleted_while_it_was_saved() {
    for leaves in [false, true] {
        let mut cx = TestAppContext::single();
        let library = TwoBooks::default();
        let (view, vcx) = open_library(&mut cx, &library);
        type_review(&view, vcx, 1, "Bad");
        *library.slow.lock().unwrap() = Some(vcx.executor());
        view.update_in(vcx, |_, window, cx| {
            cx.spawn_in(window, async move |view, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(1500))
                    .await;
                for key in ["secondary-a", "backspace"] {
                    let key = gpui::Keystroke::parse(key).expect("a key");
                    let _ = cx.update(|window, cx| window.dispatch_keystroke(key, cx));
                }
                if leaves {
                    let _ = view.update(cx, |v, cx| v.select_book(BookId(2), cx));
                }
            })
            .detach();
        });
        vcx.executor().advance_clock(Duration::from_secs(10));
        settle(vcx);
        let reviews = library.reviews.lock().unwrap().clone();
        let bad = (BookId(1), Some("Bad".to_owned()));
        assert!(reviews.contains(&bad), "leaves: {leaves}: {reviews:?}");
        assert_eq!(library.stored(BookId(1)), None, "leaves: {leaves}");
        view.read_with(vcx, |v, _| assert!(!v.state.book.review.dirty));
    }
}

#[test]
fn the_review_tab_says_that_a_review_is_not_saved_until_a_save_succeeds() {
    let mut cx = TestAppContext::single();
    let library = TwoBooks::default();
    let (view, vcx) = open_library(&mut cx, &library);
    vcx.update(|window, _| window.set_a11y_forced(true));
    const NOT_SAVED: &str = "Your review is not saved yet. Readwyn tries again.";
    let line = |vcx: &mut VisualTestContext| -> Vec<String> {
        let mut texts = names_of_role(vcx, Role::Label);
        texts.retain(|t| [NOT_SAVED, "Saving…", "Saved as you type"].contains(&t.as_str()));
        texts
    };
    let wait = |vcx: &mut VisualTestContext, seconds: u64| {
        for _ in 0..seconds {
            vcx.executor().advance_clock(Duration::from_secs(1));
            vcx.run_until_parked();
        }
        settle(vcx);
    };

    *library.away.lock().unwrap() = true;
    type_review(&view, vcx, 1, "A calm book.");
    assert_eq!(line(vcx), ["Saving…"], "the save waits for the typing");
    wait(vcx, 2);
    assert_eq!(line(vcx), [NOT_SAVED]);
    wait(vcx, 40);
    assert_eq!(line(vcx), [NOT_SAVED], "a try that fails keeps the words");

    type_review(&view, vcx, 2, "");
    assert_eq!(line(vcx), ["Saved as you type"], "the review of book 2");
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.focus_review(window, cx));
    assert_eq!(line(vcx), [NOT_SAVED], "the review of book 1");

    *library.away.lock().unwrap() = false;
    wait(vcx, 40);
    assert_eq!(line(vcx), ["Saved as you type"]);
}
