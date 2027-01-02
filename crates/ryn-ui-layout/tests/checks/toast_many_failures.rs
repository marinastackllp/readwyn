use crate::common::*;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use gpui::accesskit::{Live, Role};
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::{
    ApiError, ApiResult, Appearance, Backend, BookDetail, BookId, BookQuery, BookRow, Connection,
    DeviceOptions, Facets, HighlightColor, LibraryId, LibraryInfo, PartialBackend, SendReport,
    ServiceInfo,
};
use ryn_ui::LibraryWindow;
use ryn_view::state::Screen;

fn opened(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    open(cx, fake, Appearance::default(), 640., 400.)
}

pub(crate) fn four_failures() -> [String; 4] {
    let title = "Middlemarch: A Study of Provincial Life";
    let reason = ryn_text::text!("fault-disk-full");
    let shelf = "Victorian novels";
    [
        ryn_text::text!("book-rating-not-saved", title = title, reason = reason),
        ryn_text::text!("book-status-not-saved", title = title, reason = reason),
        ryn_text::text!("book-progress-not-saved", title = title, reason = reason),
        ryn_text::text!(
            "book-shelf-on-not-saved",
            title = title,
            shelf = shelf,
            reason = reason
        ),
    ]
}

/// 640 × 400 is a window of 1280 × 800 with Larger text at 200 %.
fn four_failures_fit_in_the_small_window(language: &str) {
    in_language(language);
    let mut cx = TestAppContext::single();
    let (view, vcx) = opened(&mut cx);
    let failures = four_failures();
    update(&view, vcx, |v, _, cx| {
        for failure in &failures {
            v.state.notices.error(failure.as_str());
        }
        cx.notify();
    });
    let message = view.read_with(vcx, |v, _| v.state.notices.message.clone());
    let message = message.expect("the failures show");
    for failure in &failures[..3] {
        assert!(message.contains(failure.as_str()), "{message}");
    }
    let toast = bounds(vcx, "toast");
    assert!(f(toast.top()) >= 0., "{toast:?}");
    assert!(f(toast.bottom()) <= 400., "{toast:?}");
    for part in ["toast-text", "toast-dismiss"] {
        let part = bounds(vcx, part);
        assert!(
            part.top() >= toast.top() && part.bottom() <= toast.bottom(),
            "{part:?} in {toast:?}"
        );
    }
}

#[test]
fn four_failures_fit_in_the_small_window_in_german() {
    ryn_test_rules::own_process!();
    four_failures_fit_in_the_small_window("de");
}

#[test]
fn four_failures_fit_in_the_small_window_in_tamil() {
    ryn_test_rules::own_process!();
    four_failures_fit_in_the_small_window("ta");
}

#[test]
fn two_failures_show_again_after_an_information_until_one_dismiss_ends_both() {
    for takes_undo in [false, true] {
        let mut cx = TestAppContext::single();
        let fake = annotated_middlemarch(vec![anchored("tea", 5, 19, HighlightColor::Pink)]);
        let (view, vcx) = open_a11y(&mut cx, fake, Appearance::default(), 1280., 800.);
        update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
        let both = "The rating was not saved. The status was not saved.";
        let alert = |vcx: &mut VisualTestContext| {
            let alert = find_node(vcx, Role::Alert, "The rating")?;
            let words = alert.label().or(alert.value())?;
            Some((words.to_owned(), alert.live()?))
        };
        update(&view, vcx, |v, _, cx| {
            v.state.notices.error("The rating was not saved.");
            v.state.notices.error("The status was not saved.");
            cx.notify();
        });
        let spoken = Some((both.to_owned(), Live::Assertive));
        assert_eq!(alert(vcx), spoken);

        update(&view, vcx, |v, window, cx| {
            v.delete_annotation_in(0, window, cx)
        });
        assert_eq!(alert(vcx), None, "the information shows for its time");
        if takes_undo {
            click_on(vcx, "undo-delete");
        } else {
            vcx.executor().advance_clock(Duration::from_secs(6));
        }
        settle(vcx);
        assert_eq!(alert(vcx), spoken, "after the Undo: {takes_undo}");

        click_on(vcx, "toast-dismiss");
        assert_eq!(view.read_with(vcx, |v, _| v.state.toast()), None);
    }
}

const CHILDREN: BookId = BookId(1);
const DUNE: BookId = BookId(2);

fn books() -> Vec<BookRow> {
    vec![
        row(1, "Children of Dune", &["Frank Herbert"]),
        row(2, "Dune", &["Frank Herbert"]),
    ]
}

#[derive(Default)]
struct TwoBooks {
    refuses: Arc<Mutex<Vec<BookId>>>,
    /// The reply of a refused copy is a report that skips the book, and not an error.
    skips: bool,
}

impl TwoBooks {
    fn change(&self, book: BookId) -> ApiResult<()> {
        if self.refuses.lock().unwrap().contains(&book) {
            return Err(ApiError::other("The disk is full."));
        }
        Ok(())
    }
}

impl PartialBackend for TwoBooks {
    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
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
    fn set_shelf(&self, _: &LibraryId, book: BookId, _: &str, _: bool) -> ApiResult<()> {
        self.change(book)
    }
    fn send_to_device(&self, _: &LibraryId, books: &[BookId]) -> ApiResult<SendReport> {
        if let Err(error) = self.change(books[0]) {
            if !self.skips {
                return Err(error);
            }
            return Ok(SendReport {
                skipped: vec![(books[0], error.message)],
                ..SendReport::default()
            });
        }
        Ok(SendReport {
            copied: books.to_vec(),
            ..SendReport::default()
        })
    }
}

fn open_two_books(
    cx: &mut TestAppContext,
    backend: TwoBooks,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend: Arc<dyn Backend> = Arc::new(backend);
    let size = gpui::size(gpui::px(1280.), gpui::px(800.));
    open_view(cx, size, false, move |window, cx| {
        LibraryWindow::new(backend, window, cx)
    })
}

fn error(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    let toast = view.read_with(vcx, |v, _| v.state.toast());
    toast.filter(|toast| toast.error).map(|toast| toast.text)
}

#[test]
fn a_title_in_the_title_of_another_book_hides_no_failure() {
    let of_children = "Children of Dune was not added to Sci-fi. The disk is full.";
    let of_dune = "Dune was not added to Sci-fi. The disk is full.";
    for (order, texts) in [
        ([CHILDREN, DUNE], [of_children, of_dune]),
        ([DUNE, CHILDREN], [of_dune, of_children]),
    ] {
        let mut cx = TestAppContext::single();
        let backend = TwoBooks::default();
        *backend.refuses.lock().unwrap() = order.to_vec();
        let (view, vcx) = open_two_books(&mut cx, backend);
        for book in order {
            update(&view, vcx, |v, _, cx| v.select_book(book, cx));
            update(&view, vcx, |v, _, cx| {
                v.set_shelf("Sci-fi".into(), true, cx)
            });
        }
        assert_eq!(error(&view, vcx), Some(texts.join(" ")));
    }
}

fn a_copy_of_another_book_ends_no_failure(skips: bool, failed: &str) {
    let mut cx = TestAppContext::single();
    let backend = TwoBooks {
        skips,
        ..TwoBooks::default()
    };
    let refuses = backend.refuses.clone();
    *refuses.lock().unwrap() = vec![DUNE];
    let (view, vcx) = open_two_books(&mut cx, backend);
    let copy = |vcx: &mut VisualTestContext, book: BookId| {
        update(&view, vcx, |v, _, cx| v.select_book(book, cx));
        update(&view, vcx, |v, _, cx| v.send_to_device(cx));
        let covered = error(&view, vcx);
        vcx.executor().advance_clock(Duration::from_secs(6));
        settle(vcx);
        (covered, error(&view, vcx))
    };
    let failed = Some(failed.to_owned());
    assert_eq!(copy(vcx, DUNE), (failed.clone(), failed.clone()));
    assert_eq!(copy(vcx, CHILDREN), (None, failed));
    refuses.lock().unwrap().clear();
    assert_eq!(copy(vcx, DUNE), (None, None), "the new try worked");
}

#[test]
fn a_copy_of_another_book_does_not_end_the_failure_of_a_copy() {
    let failed = "The book was not copied to the device. The disk is full.";
    a_copy_of_another_book_ends_no_failure(false, failed);
}

#[test]
fn a_copy_of_another_book_does_not_end_the_failure_of_a_skipped_book() {
    let failed = "Not copied: The disk is full. The device did not change.";
    a_copy_of_another_book_ends_no_failure(true, failed);
}

#[test]
fn a_dismiss_of_four_failures_shows_the_fourth() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = opened(&mut cx);
    update(&view, vcx, |v, _, cx| {
        for failure in ["A failed.", "B failed.", "C failed.", "D failed."] {
            v.state.notices.error(failure);
        }
        cx.notify();
    });
    let three = "A failed. B failed. C failed. And 1 more problem.";
    assert_eq!(error(&view, vcx).as_deref(), Some(three));
    click_on(vcx, "toast-dismiss");
    assert_eq!(error(&view, vcx).as_deref(), Some("D failed."));
    click_on(vcx, "toast-dismiss");
    assert_eq!(error(&view, vcx), None);
}
