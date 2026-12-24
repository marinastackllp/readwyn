use crate::common;

use std::path::PathBuf;

use common::*;
use gpui::TestAppContext;
use gpui::accesskit::Role;
use ryn_api::*;

fn book(id: u64, title: &str, author: &str) -> CalibreBook {
    CalibreBook {
        id: BookId(id),
        title: title.into(),
        authors: vec![author.into()],
        language: None,
        identifiers: Default::default(),
        series: None,
        comic: false,
        uuid: None,
        seconds: 1.0,
    }
}

fn calibre() -> Fake {
    let mut fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    let list = vec![
        book(1, "Piranesi", "Susanna Clarke"),
        book(2, "Middlemarch", "George Eliot"),
        book(3, "The Remains of the Day", "Kazuo Ishiguro"),
        book(4, "Persuasion", "Jane Austen"),
        book(5, "Never Let Me Go", "Kazuo Ishiguro"),
        book(6, "Wuthering Heights", "Emily Brontë"),
    ];
    let scan = CalibreScan {
        source: PathBuf::from("/Users/sid/Calibre Library"),
        books: 6,
        bytes: 14_000_000,
        seconds: 6,
        list,
    };
    fake.calibre = Some((scan, vec![false, true, false, true, false, false]));
    fake
}

#[test]
fn the_new_books_come_first_and_the_books_of_the_library_after_their_heading() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, calibre(), Appearance::default(), 1280., 1200.);
    update(&view, vcx, |v, _, cx| v.import_calibre(None, cx));
    settle(vcx);
    assert!(vcx.debug_bounds("import-books").is_none());

    let home = bounds(vcx, "import-into-library 0");
    vcx.simulate_click(home.center(), gpui::Modifiers::none());
    settle(vcx);
    let list = bounds(vcx, "import-books");
    assert_eq!(f(list.size.height), 352., "{list:?}");
    let first = bounds(vcx, "import-book 0");
    let heading = bounds(vcx, "import-books-have");
    let last = bounds(vcx, "import-book 6");
    assert_eq!(f(first.size.height), 50.);
    assert_eq!(f(heading.top() - first.top()), 200., "{heading:?}");
    assert_eq!(f(last.top() - heading.top()), 100., "{last:?}");
    assert!(last.bottom() <= list.bottom(), "{last:?} in {list:?}");
    let sheet = bounds(vcx, "import-sheet");
    let start = bounds(vcx, "import-start");
    assert!(start.bottom() <= sheet.bottom(), "{start:?} in {sheet:?}");
}

#[test]
fn a_library_whose_books_cannot_be_counted_is_not_called_empty() {
    let mut cx = TestAppContext::single();
    let fake = Fake {
        library_stats_fail: true,
        ..calibre()
    };
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.import_calibre(None, cx));
    settle(vcx);
    let nodes = tree(vcx);
    let choices: Vec<String> = radios(&nodes, "Import into")
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(choices, ["A new library", "Home library"]);
}

#[test]
fn return_twice_in_the_name_field_starts_one_import() {
    let mut cx = TestAppContext::single();
    let fake = calibre();
    let started = fake.imports_started.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.import_calibre(None, cx));
    settle(vcx);
    assert!(press_until(vcx, "tab", 10, |role, _| role == Role::TextInput));

    vcx.update(|window, cx| {
        for _ in 0..2 {
            window.dispatch_keystroke(gpui::Keystroke::parse("enter").expect("a key"), cx);
        }
    });
    settle(vcx);
    assert_eq!(started.lock().unwrap().len(), 1);
    view.read_with(vcx, |v, _| {
        assert!(v.state.notices.is_error, "the start failed");
    });

    press(vcx, "enter");
    assert_eq!(
        started.lock().unwrap().len(),
        2,
        "the user can try again after the error"
    );
}

#[test]
fn a_failed_comparison_shows_its_error_and_a_click_on_the_library_compares_again() {
    let mut cx = TestAppContext::single();
    let fake = calibre();
    let error = "Can’t reach Sid’s iMac.";
    *fake.calibre_matches_errors.lock().unwrap() = vec![ApiError::other(error)];
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 1200.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.import_calibre(None, cx));
    settle(vcx);

    let home = bounds(vcx, "import-into-library 0");
    vcx.simulate_click(home.center(), gpui::Modifiers::none());
    settle(vcx);
    let lines = names_of_role(vcx, Role::Status);
    assert!(lines.iter().any(|line| line == error), "{lines:?}");
    assert!(
        lines.iter().any(|line| line.starts_with("Found ")),
        "the folder was read: {lines:?}"
    );
    assert!(vcx.debug_bounds("import-books").is_none());

    let home = bounds(vcx, "import-into-library 0");
    vcx.simulate_click(home.center(), gpui::Modifiers::none());
    settle(vcx);
    assert!(vcx.debug_bounds("import-books").is_some());
    assert!(find_node(vcx, Role::Status, error).is_none());
}
