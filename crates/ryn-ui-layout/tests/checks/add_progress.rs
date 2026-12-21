//! The busy toast of "Add books" with its count and its meter (`LibraryAddProgress.dc.html`),
//! and the poll of the progress while a run goes on.

use crate::common;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use common::*;
use gpui::TestAppContext;
use gpui::accesskit::Role;
use ryn_api::*;
use ryn_ui::LibraryWindow;

const LINE: &str = "Adding book 3 of 12";

/// 2 of 12 files are done: the third is in work.
fn two_of_twelve() -> AddProgress {
    AddProgress {
        done: 2,
        total: 12,
        step: AddStep::Reading,
    }
}

/// The busy toast of a run with 2 of 12 files done: the line, then the meter, 120 x 4 px,
/// right of the text and inside the toast. The toast says the line, and the meter is a
/// progress bar with the same name.
#[test]
fn the_busy_toast_of_add_books_shows_the_count_and_the_meter() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| {
        v.state.notices.busy = Some(ryn_text::text!("import-adding-books").to_owned());
        v.state.begin_add(&LibraryId("home".into()));
        let poll = v.state.add_poll().expect("a run goes on");
        v.state.apply_add_progress(&poll, Some(two_of_twelve()));
        cx.notify();
    });
    assert!(
        find_node(vcx, Role::Status, LINE).is_some(),
        "the toast says the line: {:?}",
        names_of_role(vcx, Role::Status)
    );
    assert!(
        find_node(vcx, Role::ProgressIndicator, LINE).is_some(),
        "the meter has the line as its name: {:?}",
        names_of_role(vcx, Role::ProgressIndicator)
    );
    let toast = bounds(vcx, "toast");
    let text = bounds(vcx, "toast-text");
    let meter = bounds(vcx, "toast-meter");
    assert!((f(meter.size.width) - 120.).abs() < 0.5, "{meter:?}");
    assert!((f(meter.size.height) - 4.).abs() < 0.5, "{meter:?}");
    assert!(meter.left() >= text.right(), "{meter:?} right of {text:?}");
    assert!(
        meter.left() >= toast.left()
            && meter.right() <= toast.right()
            && meter.top() >= toast.top()
            && meter.bottom() <= toast.bottom(),
        "{meter:?} inside {toast:?}"
    );
    assert!(f(toast.size.height) < 2. * 20. + 24., "one line: {toast:?}");
    assert!(
        vcx.debug_bounds("toast-dismiss").is_none(),
        "a busy toast has no Dismiss"
    );
}

/// Before the first progress, the busy toast shows its busy line and no meter.
#[test]
fn the_busy_toast_before_the_first_progress_has_no_meter() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.state.notices.busy = Some(ryn_text::text!("import-adding-books").to_owned());
        v.state.begin_add(&LibraryId("home".into()));
        cx.notify();
    });
    assert!(vcx.debug_bounds("toast").is_some());
    assert!(vcx.debug_bounds("toast-meter").is_none());
}

/// A backend whose "Add books" finds each file in the library already, and whose progress
/// is always 2 of 12 files done. It counts the calls of each.
struct Adding {
    adds: Arc<Mutex<usize>>,
    polls: Arc<Mutex<usize>>,
}

impl ryn_api::PartialBackend for Adding {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home", "Home library")])
    }
    fn list_books(&self, _: &LibraryId, _: &BookQuery) -> ApiResult<Vec<BookRow>> {
        Ok(vec![row(1, "Walden", &["Henry David Thoreau"])])
    }
    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        Ok(Facets::default())
    }
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection::this_mac("This Mac"))
    }
    fn book(&self, _: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        if book == BookId(1) {
            Ok(detail(row(1, "Walden", &["Henry David Thoreau"])))
        } else {
            Err(ApiError::other("no book"))
        }
    }
    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        Ok(Vec::new())
    }
    fn add_books(&self, _: &LibraryId, files: &[PathBuf]) -> ApiResult<AddReport> {
        *self.adds.lock().unwrap() += 1;
        Ok(AddReport {
            duplicates: files.iter().map(|f| (f.clone(), BookId(1))).collect(),
            ..Default::default()
        })
    }
    fn add_progress(&self, _: &LibraryId) -> ApiResult<Option<AddProgress>> {
        *self.polls.lock().unwrap() += 1;
        Ok(Some(two_of_twelve()))
    }
}

/// "Add books" through the window. The test executor runs a call of the backend to its
/// end before the clock moves, so a run that goes on longer is a second run that the test
/// begins itself (as the review of "Add books" in the same library would). Each poll
/// shows the count in the busy toast; one loop asks, also for two runs of "Add books";
/// the loop ends with the last run. The end of a run of "Add books" shows its message,
/// with no meter.
#[test]
fn add_books_asks_for_the_progress_while_a_run_goes_on() {
    let mut cx = TestAppContext::single();
    let adds = Arc::new(Mutex::new(0));
    let polls = Arc::new(Mutex::new(0));
    let backend: Arc<dyn Backend> = Arc::new(Adding {
        adds: adds.clone(),
        polls: polls.clone(),
    });
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (view, vcx) = cx.add_window_view(move |window, cx| LibraryWindow::new(backend, window, cx));
    vcx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(800.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let home = LibraryId("home".into());

    // Two runs of "Add books", and a run that the test ends itself.
    update(&view, vcx, |v, _, cx| {
        v.add_files(home.clone(), vec![PathBuf::from("/books/walden.epub")], cx);
        v.add_files(home.clone(), vec![PathBuf::from("/books/emma.epub")], cx);
        v.state.begin_add(&home);
    });
    assert_eq!(*adds.lock().unwrap(), 2);
    assert_eq!(*polls.lock().unwrap(), 0, "the first poll waits 250 ms");
    let toast = view.read_with(vcx, |v, _| v.state.toast());
    let toast = toast.expect("the toast of the runs");
    assert!(!toast.busy, "the runs of Add books ended: {toast:?}");
    assert!(
        toast
            .text
            .starts_with("No books added. 1 already in the library."),
        "{toast:?}"
    );
    assert!(vcx.debug_bounds("toast-meter").is_none());

    // The run that goes on shows its busy line; the poll gives the count.
    update(&view, vcx, |v, _, cx| {
        v.state.notices.busy = Some(ryn_text::text!("import-adding-books").to_owned());
        cx.notify();
    });
    vcx.executor()
        .advance_clock(std::time::Duration::from_millis(300));
    settle(vcx);
    assert_eq!(*polls.lock().unwrap(), 1, "one loop asks");
    assert!(
        find_node(vcx, Role::Status, LINE).is_some(),
        "the toast shows the count: {:?}",
        names_of_role(vcx, Role::Status)
    );
    assert!(vcx.debug_bounds("toast-meter").is_some());

    // The last run ends: the loop asks no more.
    update(&view, vcx, |v, _, cx| {
        v.state.end_add();
        v.state.notices.busy = None;
        cx.notify();
    });
    vcx.executor()
        .advance_clock(std::time::Duration::from_millis(300));
    vcx.executor()
        .advance_clock(std::time::Duration::from_millis(1000));
    settle(vcx);
    assert_eq!(
        *polls.lock().unwrap(),
        1,
        "the loop ended with the last run"
    );
    // `debug_bounds` keeps the bounds of the meter of an earlier frame (`docs/ui/gpui.md`,
    // "Stale debug bounds"): the tree of the screen reader and the state prove it gone.
    assert!(
        find_node(vcx, Role::ProgressIndicator, LINE).is_none(),
        "no meter: {:?}",
        names_of_role(vcx, Role::ProgressIndicator)
    );
    let progress = view.read_with(vcx, |v, _| v.state.busy_progress());
    assert!(progress.is_none(), "{progress:?}");
}

/// A failed "Add books" ends its run: the error shows, and the loop asks no more.
#[test]
fn a_failed_add_ends_its_run() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    *fake.add_answer.lock().unwrap() = Some(Err(ApiError::other("The disk is full.")));
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.add_files(
            LibraryId("home".into()),
            vec![PathBuf::from("/books/walden.epub")],
            cx,
        );
    });
    let (poll, toast) = view.read_with(vcx, |v, _| (v.state.add_poll(), v.state.toast()));
    assert!(poll.is_none(), "the run ended: {poll:?}");
    let toast = toast.expect("the toast of the error");
    assert!(
        toast.error && toast.text.contains("The disk is full."),
        "{toast:?}"
    );
}
