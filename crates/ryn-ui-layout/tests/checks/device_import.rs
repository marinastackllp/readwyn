//! "Import from <e-reader>" (`ImportDevice.dc.html`): its ways in (the welcome page, the menu
//! of "Add books", the Sync screen), the list with its ticks, the keys, the start, and the
//! notice of its end.

use crate::common;

use common::*;
use gpui::accesskit::{Role, Toggled};
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

const TITLE: &str = "Import from Kobo Clara 2E";

fn on_kobo(title: &str, cannot: Option<CannotImport>) -> DeviceImportBook {
    DeviceImportBook {
        key: format!("{title}.epub"),
        title: title.into(),
        author: Some("Jane Austen".into()),
        size: Some(1_100_000),
        percent_read: Some(62.),
        cannot,
    }
}

/// `fake` with a Kobo that has three books, one of them with copy protection.
fn with_kobo(mut fake: Fake) -> Fake {
    fake.devices = vec![kobo()];
    fake.import_books = DeviceImportBooks {
        books: vec![
            on_kobo("Emma", None),
            on_kobo("Persuasion", None),
            on_kobo("Rented", Some(CannotImport::Protected)),
        ],
        in_library: 0,
    };
    fake
}

/// The sheet over an empty library, from the welcome page.
fn open_sheet(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_with(cx, fake);
    click_on(vcx, "welcome-device-0");
    settle(vcx);
    (view, vcx)
}

fn check_box(vcx: &mut VisualTestContext, name: &str) -> gpui::accesskit::Node {
    node_named(vcx, Role::CheckBox, name).unwrap_or_else(|| panic!("no check box {name}"))
}

fn button(vcx: &mut VisualTestContext, words: &str) -> gpui::accesskit::Node {
    let nodes = tree(vcx);
    with_role(&nodes, Role::Button)
        .into_iter()
        .find(|(_, name)| name == words)
        .map(|(node, _)| node.clone())
        .unwrap_or_else(|| panic!("no button {words}: {:?}", names_of(&nodes, Role::Button)))
}

#[test]
fn the_welcome_page_offers_the_import_only_with_an_e_reader() {
    let mut cx = TestAppContext::single();
    let (_, vcx) = open_with(&mut cx, Fake::new(vec![]));
    assert!(find_node(vcx, Role::Button, "Import from Kobo").is_none());

    let mut cx = TestAppContext::single();
    let (_, vcx) = open_with(&mut cx, with_kobo(Fake::new(vec![])));
    assert!(node_named(vcx, Role::Button, TITLE).is_some());
}

/// The app cannot read the e-reader (it has no access yet): no way leads to a sheet that
/// can only fail.
#[test]
fn an_e_reader_that_the_app_cannot_read_has_no_way() {
    let mut cx = TestAppContext::single();
    let mut fake = with_kobo(Fake::new(vec![]));
    fake.devices[0].needs_access = true;
    let (_, vcx) = open_with(&mut cx, fake);
    assert!(find_node(vcx, Role::Button, "Import from Kobo").is_none());
}

#[test]
fn the_sheet_lists_the_books_and_says_why_a_book_cannot_come_in() {
    let mut cx = TestAppContext::single();
    let (_, vcx) = open_sheet(&mut cx, with_kobo(Fake::new(vec![])));
    assert!(node_named(vcx, Role::Dialog, TITLE).is_some());
    assert_eq!(check_box(vcx, "Emma").toggled(), Some(Toggled::True));
    let rented = check_box(vcx, "Rented");
    assert!(rented.is_disabled());
    assert_eq!(
        rented.description(),
        Some("by Jane Austen. Has copy protection")
    );
    assert_eq!(check_box(vcx, "All books").toggled(), Some(Toggled::True));
    assert!(!button(vcx, "Import 2 books").is_disabled());
    // The first focus is the list, on its first book.
    assert_eq!(focused(vcx), Some((Role::CheckBox, "Emma".to_owned())));
}

#[test]
fn the_keys_move_and_tick_and_the_import_gets_only_the_ticked_books() {
    let mut cx = TestAppContext::single();
    let fake = with_kobo(Fake::new(vec![]));
    let imports = fake.imports.clone();
    let (view, vcx) = open_sheet(&mut cx, fake);
    press(vcx, "down");
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::CheckBox, "Persuasion".to_owned()))
    );
    press(vcx, "space");
    settle(vcx);
    assert_eq!(check_box(vcx, "Persuasion").toggled(), Some(Toggled::False));
    assert_eq!(check_box(vcx, "All books").toggled(), Some(Toggled::Mixed));
    // The heading is no stop, and the book under it takes no tick.
    press(vcx, "down");
    press(vcx, "space");
    settle(vcx);
    assert_eq!(focused(vcx), Some((Role::CheckBox, "Rented".to_owned())));
    assert_eq!(check_box(vcx, "Rented").toggled(), Some(Toggled::False));

    click_on(vcx, "device-import-start");
    settle(vcx);
    assert_eq!(*imports.lock().unwrap(), [["Emma.epub".to_owned()]]);
    assert!(node_named(vcx, Role::Dialog, TITLE).is_none());
    drop(view);
}

#[test]
fn escape_closes_the_sheet_and_nothing_comes_in() {
    let mut cx = TestAppContext::single();
    let fake = with_kobo(Fake::new(vec![]));
    let imports = fake.imports.clone();
    let (_, vcx) = open_sheet(&mut cx, fake);
    press(vcx, "escape");
    settle(vcx);
    assert!(node_named(vcx, Role::Dialog, TITLE).is_none());
    assert!(imports.lock().unwrap().is_empty());
}

/// The disk is full at the first book: the library stays empty, and the welcome page says why.
/// "Dismiss" closes the notice.
#[test]
fn an_import_that_brought_no_book_says_why_on_the_welcome_page() {
    let mut cx = TestAppContext::single();
    let mut fake = with_kobo(Fake::new(vec![]));
    fake.import_report = DeviceImportReport {
        total: 2,
        fault: Some(ryn_api::fault::Fault::DiskFull.message()),
        ..DeviceImportReport::default()
    };
    let (_, vcx) = open_sheet(&mut cx, fake);
    click_on(vcx, "device-import-start");
    settle(vcx);
    let (welcome, notice) = (bounds(vcx, "welcome"), bounds(vcx, "import-done"));
    assert!(notice.top() >= welcome.top() && notice.bottom() < welcome.bottom());
    let words = said(vcx).join(" ");
    assert!(words.contains("The disk is full."), "{words}");
    let nodes = tree(vcx);
    let (dismiss, _) = find_with_id(&nodes, Role::Button, "Dismiss").expect("Dismiss");
    a11y_press(vcx, dismiss);
    settle(vcx);
    assert!(vcx.debug_bounds("import-done").is_none());
}

/// "All books" clears and sets every tick, and the import waits for one.
#[test]
fn all_books_clears_and_sets_every_tick() {
    let mut cx = TestAppContext::single();
    let (_, vcx) = open_sheet(&mut cx, with_kobo(Fake::new(vec![])));
    click_on(vcx, "device-import-all");
    settle(vcx);
    assert_eq!(check_box(vcx, "Emma").toggled(), Some(Toggled::False));
    assert!(button(vcx, "Import").is_disabled());
    click_on(vcx, "device-import-all");
    settle(vcx);
    assert!(!button(vcx, "Import 2 books").is_disabled());
}

#[test]
fn a_library_that_has_every_book_says_so() {
    let mut cx = TestAppContext::single();
    let mut fake = with_kobo(Fake::new(vec![]));
    fake.import_books = DeviceImportBooks {
        books: vec![],
        in_library: 30,
    };
    let (_, vcx) = open_sheet(&mut cx, fake);
    let words = loose_texts_of_dialog(&tree(vcx)).join(" ");
    assert!(
        words.contains("Every book on Kobo Clara 2E is in Home library already."),
        "{words}"
    );
    button(vcx, "Done");
    assert!(vcx.debug_bounds("device-import-start").is_none());
}

#[test]
fn the_sheet_with_many_books_fits_a_small_window() {
    let mut cx = TestAppContext::single();
    let mut fake = with_kobo(Fake::new(vec![]));
    fake.import_books.books = (0..3000)
        .map(|n| on_kobo(&format!("Book {n}"), None))
        .collect();
    let (_, vcx) = open(&mut cx, fake, Appearance::default(), 960., 640.);
    click_on(vcx, "welcome-device-0");
    settle(vcx);
    let sheet = bounds(vcx, "device-import");
    assert!(f(sheet.bottom()) <= 640., "{sheet:?}");
    let start = bounds(vcx, "device-import-start");
    assert!(start.bottom() <= sheet.bottom(), "{start:?} in {sheet:?}");
    // The rows are as wide as the list, and their facts are at its right edge.
    let list = bounds(vcx, "device-import-list");
    let (row, facts) = (
        bounds(vcx, "device-import-book 0"),
        bounds(vcx, "device-import-facts 0"),
    );
    assert!(f(list.right() - row.right()) <= 1., "{row:?} in {list:?}");
    assert!(
        f(row.right() - facts.right()) <= 12.,
        "{facts:?} in {row:?}"
    );
    // Only the rows of the view are drawn.
    assert!(vcx.debug_bounds("device-import-book 40").is_none());
}

#[test]
fn the_menu_of_add_books_opens_the_sheet() {
    let mut cx = TestAppContext::single();
    let (_, vcx) = open_with(&mut cx, with_kobo(two_books()));
    open_from_the_menu(vcx);
    assert!(node_named(vcx, Role::Dialog, TITLE).is_some());
}

/// Opens the sheet with the menu of the arrow beside "Add books".
fn open_from_the_menu(vcx: &mut VisualTestContext) {
    let nodes = tree(vcx);
    let more = ryn_text::text!("library-add-books-more");
    let (arrow, _) = find_with_id(&nodes, Role::Button, more).expect("the arrow");
    a11y_press(vcx, arrow);
    settle(vcx);
    let items = names_of_role(vcx, Role::MenuItem);
    assert!(
        items.iter().any(|n| n == "Import from Kobo Clara 2E…"),
        "{items:?}"
    );
    click_on(vcx, "add-import-device 0");
    settle(vcx);
}

/// The row of the Sync screen about the books that the library does not have opens the sheet.
#[test]
fn the_sync_screen_opens_the_sheet() {
    let mut cx = TestAppContext::single();
    let mut fake = with_kobo(kobo_fake());
    fake.contents = Some(DeviceContents {
        not_in_library: vec![device_book("Emma", "Jane Austen", "Emma.epub")],
        ..contents()
    });
    let (_, vcx) = open_sync(&mut cx, fake);
    settle(vcx);
    click_on(vcx, "device-only-import");
    settle(vcx);
    assert!(node_named(vcx, Role::Dialog, TITLE).is_some());
}

/// The notice of the end: what came in, what did not and why, and the way to the new books.
#[test]
fn the_end_says_what_came_in_and_what_did_not() {
    let mut cx = TestAppContext::single();
    let mut fake = with_kobo(two_books());
    fake.import_report = DeviceImportReport {
        report: AddReport {
            added: vec![BookId(1)],
            ..AddReport::default()
        },
        not_imported: vec![("Persuasion".into(), CannotImport::Damaged)],
        total: 2,
        stopped: false,
        fault: None,
    };
    let (_, vcx) = open_with(&mut cx, fake);
    open_from_the_menu(vcx);
    click_on(vcx, "device-import-start");
    settle(vcx);
    let words = said(vcx).join(" ");
    assert!(
        words.contains("Imported 1 book from Kobo Clara 2E into Home library."),
        "{words}"
    );
    assert!(words.contains("Persuasion: the file is damaged"), "{words}");
    assert!(vcx.debug_bounds("import-bring").is_some());
    click_on(vcx, "import-show");
    settle(vcx);
    assert!(vcx.debug_bounds("tile 1").is_some());
}
