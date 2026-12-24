use crate::common;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use common::*;
use gpui::TestAppContext;
use gpui::accesskit::Role;
use ryn_api::*;
use ryn_ui::LibraryWindow;

const LINE: &str = "Adding book 3 of 12";

fn two_of_twelve() -> AddProgress {
    AddProgress {
        done: 2,
        total: 12,
        step: AddStep::Reading,
    }
}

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

/// The test executor runs a call of the backend to its end before the clock moves, so the run that
/// goes on longer is one that the test begins itself.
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
    let adding = Some(ryn_text::text!("import-adding-books"));

    update(&view, vcx, |v, _, cx| {
        v.add_files(home.clone(), vec![PathBuf::from("/books/walden.epub")], cx);
        v.add_files(home.clone(), vec![PathBuf::from("/books/emma.epub")], cx);
        v.state.begin_call(adding);
        v.state.begin_add(&home);
    });
    assert_eq!(*adds.lock().unwrap(), 2);
    assert_eq!(*polls.lock().unwrap(), 0, "the first poll waits 250 ms");
    let toast = view.read_with(vcx, |v, _| v.state.toast());
    let toast = toast.expect("the toast of the runs");
    assert!(toast.busy, "a run of Add books goes on: {toast:?}");
    assert!(vcx.debug_bounds("toast-meter").is_none());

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

    update(&view, vcx, |v, _, cx| {
        v.state.end_add();
        v.state.end_call(adding);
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
    assert!(
        find_node(vcx, Role::ProgressIndicator, LINE).is_none(),
        "no meter: {:?}",
        names_of_role(vcx, Role::ProgressIndicator)
    );
    let progress = view.read_with(vcx, |v, _| v.state.busy_progress());
    assert!(progress.is_none(), "{progress:?}");
}

#[test]
fn the_result_of_a_run_waits_for_a_longer_run_and_an_error_shows_at_once() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let answer = fake.add_answer.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let six_seconds = std::time::Duration::from_secs(6);
    let toast = |vcx: &mut gpui::VisualTestContext| {
        let toast = view.read_with(vcx, |v, _| v.state.toast());
        toast.map(|t| t.text).unwrap_or_default()
    };
    let add = |vcx: &mut gpui::VisualTestContext, reply: ApiResult<AddReport>| {
        *answer.lock().unwrap() = Some(reply);
        let files = vec![PathBuf::from("/books/walden.epub")];
        update(&view, vcx, |v, _, cx| {
            v.add_files(LibraryId("home".into()), files, cx)
        });
    };
    let adding = Some(ryn_text::text!("import-adding-books"));
    update(&view, vcx, |v, _, _| {
        v.state.begin_call(adding);
        v.state.begin_add(&LibraryId("home".into()));
    });
    let duplicate = AddReport {
        duplicates: vec![(PathBuf::from("/books/walden.epub"), BookId(1))],
        ..Default::default()
    };
    add(vcx, Ok(duplicate.clone()));
    assert_eq!(toast(vcx), "Adding books…");
    vcx.executor().advance_clock(six_seconds);
    settle(vcx);

    add(vcx, Err(ApiError::other("The disk is full.")));
    assert_eq!(toast(vcx), "The disk is full.");
    update(&view, vcx, |v, _, cx| v.dismiss_message(cx));
    assert_eq!(toast(vcx), "Adding books…");
    add(vcx, Err(ApiError::other("The disk is full.")));
    add(vcx, Ok(duplicate));
    assert_eq!(toast(vcx), "Adding books…");

    update(&view, vcx, |v, _, cx| {
        v.state.end_add();
        v.state.end_call(adding);
        v.refresh(cx);
    });
    assert!(toast(vcx).starts_with("No books added."), "{}", toast(vcx));
    vcx.executor().advance_clock(six_seconds);
    settle(vcx);
    assert_eq!(toast(vcx), "");
}

#[test]
fn the_line_of_another_action_shows_in_place_of_the_count() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    let copying = Some(ryn_text::text!("book-copying-to-device"));
    update(&view, vcx, |v, _, cx| {
        v.state
            .begin_call(Some(ryn_text::text!("import-adding-books")));
        v.state.begin_add(&LibraryId("home".into()));
        let poll = v.state.add_poll().expect("a run goes on");
        v.state.apply_add_progress(&poll, Some(two_of_twelve()));
        v.state.begin_call(copying);
        cx.notify();
    });
    let said = names_of_role(vcx, Role::Status);
    assert!(said.contains(&"Copying to the device…".into()), "{said:?}");
    assert!(vcx.debug_bounds("toast-meter").is_none());

    update(&view, vcx, |v, _, cx| {
        v.state.end_call(copying);
        cx.notify();
    });
    let said = names_of_role(vcx, Role::Status);
    assert!(said.contains(&LINE.into()), "{said:?}");
    assert!(vcx.debug_bounds("toast-meter").is_some());
}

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
