//! The sheet "Import from calibre" into a library that has books
//! (`ImportIntoLibrary.dc.html`): "Import into" lists the library with its books, and the
//! list of books shows the books that the library does not have first, highlighted and
//! ticked, then the heading "Already in Home library · 2" and the books that it has.

use crate::common;

use std::path::PathBuf;

use common::*;
use gpui::TestAppContext;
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

/// The sample of the board: six books, and the library has Middlemarch and Persuasion.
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
    // Without a choice, the import makes a new library, and lists no books.
    assert!(vcx.debug_bounds("import-books").is_none());

    let home = bounds(vcx, "import-into-library 0");
    vcx.simulate_click(home.center(), gpui::Modifiers::none());
    settle(vcx);
    let list = bounds(vcx, "import-books");
    // Four new books, the heading, and two books: seven items of 50 px, and the border.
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
