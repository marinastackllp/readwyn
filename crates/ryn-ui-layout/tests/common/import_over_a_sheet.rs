use super::*;
use gpui::{Entity, Modifiers, VisualTestContext};
use ryn_ui::LibraryWindow;
use std::path::PathBuf;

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
