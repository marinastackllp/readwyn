//! "Import from calibre" opens over a sheet of the library that shows: from the menu File,
//! and from Settings, which is another window. If the import goes into another library, the
//! window shows that library, and the sheets of the library before close
//! (`docs/features.md`, "A switch of the library").

use crate::common;

use std::path::PathBuf;

use common::*;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

/// Two libraries, which both have the shelf by hand "Favorites", and a calibre library with
/// one book.
fn two_libraries() -> Fake {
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

/// Opens the import sheet, chooses the library at `index` of "Import into", and clicks
/// "Import".
fn import_into(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, index: usize) {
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
    // "Delete shelf" of the sheet would act on the shelf of the same name in "work".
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

/// The library does not change: the sheet and its input stay.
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
