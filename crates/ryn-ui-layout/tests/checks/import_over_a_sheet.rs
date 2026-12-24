use crate::common;

use std::path::PathBuf;

use common::*;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

pub fn two_libraries() -> Fake {
    let mut fake = Fake::new(numbered_books(3));
    fake.libraries.push(library("work", "Work library"));
    fake.facets.shelves = vec![value("Favorites", 2)];
    let scan = CalibreScan {
        source: PathBuf::from("/calibre"),
        books: 1,
        bytes: 1_000_000,
        seconds: 1,
        list: vec![CalibreBook {
            id: BookId(1),
            title: "Piranesi".into(),
            authors: vec!["Susanna Clarke".into()],
            language: None,
            identifiers: Default::default(),
            series: None,
            comic: false,
            uuid: None,
            seconds: 1.0,
        }],
    };
    fake.calibre = Some((scan, vec![false]));
    fake
}

pub fn import_into(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, index: usize) {
    update(view, vcx, |v, _, cx| v.import_calibre(None, cx));
    settle(vcx);
    let choice = bounds(vcx, leak(format!("import-into-library {index}")));
    vcx.simulate_click(choice.center(), Modifiers::none());
    settle(vcx);
    let start = bounds(vcx, "import-start");
    vcx.simulate_click(start.center(), Modifiers::none());
    settle(vcx);
}

fn shows(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, library: &str) {
    view.read_with(vcx, |v, _| {
        assert_eq!(
            v.state.library.current,
            Some(LibraryId(library.into())),
            "the window shows the library of the import"
        );
        assert_eq!(v.state.library.extras.jobs.len(), 1, "the import runs");
    });
}

#[test]
fn an_import_into_another_library_closes_the_sheet_of_a_shelf() {
    let mut cx = TestAppContext::single();
    let fake = two_libraries();
    let removed = fake.shelves_removed.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 1200.);
    update(&view, vcx, |v, _, cx| v.edit_hand_shelf("Favorites", cx));
    import_into(&view, vcx, 1);
    shows(&view, vcx, "work");
    update(&view, vcx, |v, _, cx| v.delete_smart_shelf(cx));
    assert_eq!(
        *removed.lock().unwrap(),
        Vec::<String>::new(),
        "the shelf of the other library keeps its books"
    );
    assert!(view.read_with(vcx, |v, _| v.smart_form().is_none()));
}

#[test]
fn an_import_into_another_library_closes_edit_details() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        two_libraries(),
        Appearance::default(),
        1280.,
        1200.,
    );
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    assert!(view.read_with(vcx, |v, _| v.edit_form().is_some()));
    import_into(&view, vcx, 1);
    shows(&view, vcx, "work");
    assert!(view.read_with(vcx, |v, _| v.edit_form().is_none()));
}

#[test]
fn an_import_into_the_library_that_shows_keeps_the_sheet_of_a_shelf() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        two_libraries(),
        Appearance::default(),
        1280.,
        1200.,
    );
    update(&view, vcx, |v, _, cx| v.edit_hand_shelf("Favorites", cx));
    import_into(&view, vcx, 0);
    shows(&view, vcx, "home");
    assert!(view.read_with(vcx, |v, _| v.smart_form().is_some()));
}

fn start_and_cancel(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    then: impl FnOnce(&mut LibraryWindow, &mut gpui::Context<LibraryWindow>),
) {
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(view, vcx, |v, _, cx| v.import_calibre(None, cx));
    settle(vcx);
    let choice = bounds(vcx, "import-into-library 1");
    vcx.simulate_click(choice.center(), Modifiers::none());
    settle(vcx);
    assert!(press_until(vcx, "tab", 20, |role, name| {
        role == gpui::accesskit::Role::Button && name.starts_with("Import 1")
    }));
    vcx.update(|window, cx| {
        for key in ["enter", "escape"] {
            window.dispatch_keystroke(gpui::Keystroke::parse(key).expect("a key"), cx);
        }
        view.update(cx, |v, cx| {
            assert!(v.import_form_mut().is_none(), "the sheet closed");
            then(v, cx);
        });
    });
    settle(vcx);
}

#[test]
fn cancel_while_the_import_starts_stops_it_and_keeps_the_library_that_shows() {
    let mut cx = TestAppContext::single();
    let fake = two_libraries();
    let (started, stopped) = (fake.imports_started.clone(), fake.jobs_stopped.clone());
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 1200.);
    let mut toast = None;
    start_and_cancel(&view, vcx, |v, _| toast = v.state.toast());
    assert_eq!(started.lock().unwrap().len(), 1);
    assert_eq!(*stopped.lock().unwrap(), [JobId(1)]);
    assert_eq!(toast, None, "the line of the start goes with the sheet");
    rest(vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.library.current, Some(LibraryId("home".into())));
        let done = v
            .state
            .library
            .extras
            .imports_done
            .get(&LibraryId("work".into()));
        assert_eq!(
            done.map(|d| d.headline.as_str()),
            Some("Import stopped. 0 of 1 book are in Work library."),
        );
    });
}

#[test]
fn the_late_start_of_a_cancelled_import_keeps_a_new_import_sheet_open() {
    let mut cx = TestAppContext::single();
    let fake = two_libraries();
    let stopped = fake.jobs_stopped.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 1200.);
    start_and_cancel(&view, vcx, |v, cx| v.import_calibre(None, cx));
    assert_eq!(*stopped.lock().unwrap(), [JobId(1)]);
    update(&view, vcx, |v, _, _| {
        assert!(v.import_form_mut().is_some_and(|form| !form.starting));
    });
}

#[test]
fn a_new_window_shows_the_end_of_an_import_that_no_window_saw() {
    let mut cx = TestAppContext::single();
    let fake = two_libraries();
    let home = LibraryId("home".into());
    let mut job = Job::running(JobId(3), JobKind::Import, &home, 1);
    job.done = 1;
    job.end(JobState::Done, None);
    fake.jobs.lock().unwrap().push(job);
    let unseen = fake.unseen_imports.clone();
    unseen.lock().unwrap().insert(home, JobId(3));
    let (_view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 1200.);
    rest(vcx);
    assert!(vcx.debug_bounds("import-done").is_some());
    assert!(unseen.lock().unwrap().is_empty());
}
