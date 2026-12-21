//! A check of the books to convert keeps the version of the library
//! (`AddFields::conversion_checked`): a library that did not change converts nothing again,
//! and a library that got a new original converts it.

use ryn_api::{ConversionReport, Format};
use ryn_fixtures::books::{BookSpec, MobiCompression};
use ryn_host::Host;
use ryn_store::Event;

use crate::AddHost;
use crate::support::TestAddHost;

/// An original without a conversion record that comes after a check converts at the next
/// check.
#[test]
fn a_new_original_after_a_check_converts_at_the_next_check() {
    let host = TestAddHost::new();
    let library = host.host.add_library("main");
    let add: &dyn AddHost = &host;
    assert_eq!(
        add.convert_missing(&library).unwrap(),
        ConversionReport::default()
    );
    let book = {
        let store = host.store(&library).unwrap();
        let mut store = ryn_host::store::lock_store(&store).unwrap();
        let mut spec = BookSpec::new("The Lantern Shore", "Ada Brook");
        spec.chapters = vec![ryn_fixtures::books::paragraphs(6, 40, "lantern")];
        let bytes = ryn_fixtures::books::mobi(&spec, MobiCompression::PalmDoc);
        let blob = store.blobs().put_bytes(&bytes, "mobi").unwrap();
        let book = store.next_book_id().unwrap();
        let added_at = store.now();
        store
            .append(vec![
                Event::BookAdded {
                    book,
                    title: "The Lantern Shore".to_owned(),
                    authors: vec!["Ada Brook".to_owned()],
                    added_at,
                },
                Event::FormatAdded {
                    book,
                    format: Format::Mobi,
                    blob,
                    size: bytes.len() as u64,
                    original_name: None,
                },
            ])
            .unwrap();
        book
    };
    let report = add.convert_missing(&library).unwrap();
    assert_eq!(report.converted, [book], "{:?}", report.failed);
}
