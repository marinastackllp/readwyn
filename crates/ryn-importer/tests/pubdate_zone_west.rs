//! `jiff` caches the system zone for minutes, so each zone has its own test binary.

use std::sync::Arc;

use ryn_api::BookId;
use ryn_fixtures::calibre;
use ryn_store::{Store, SystemClock};

fn imported_pubdates(dates: &[(i64, &str)]) -> Vec<Option<String>> {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    let mut books = calibre::standard_books();
    for (id, date) in dates {
        books.iter_mut().find(|b| b.id == *id).unwrap().pubdate = (*date).to_owned();
    }
    calibre::write_library(&source, &calibre::standard_columns(), &books);
    let mut store = Store::open(
        &dir.path().join("data"),
        &dir.path().join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap();
    ryn_importer::import_library(&source, &mut store).unwrap();
    dates
        .iter()
        .map(|(id, _)| {
            store
                .cache()
                .book(BookId(*id as u64), store.blobs())
                .unwrap()
                .unwrap()
                .pubdate
        })
        .collect()
}

fn set_zone(zone: &str) {
    // SAFETY: this is the only test of the binary, and no other thread reads the
    // environment while it changes.
    unsafe { std::env::set_var("TZ", zone) };
}

#[test]
fn the_publication_date_is_the_date_that_the_calibre_user_entered_west_of_utc() {
    set_zone("America/New_York");
    assert_eq!(
        imported_pubdates(&[
            (1, "2024-05-01 04:00:00+00:00"),
            (2, "1965-01-01 05:00:00+00:00"),
            (3, "2024-05-01 00:00:00+00:00"),
            // 1 January 1965 from a book file that calibre read in summer, at UTC-4.
            (4, "1965-01-01 04:00:00+00:00"),
        ]),
        [
            Some("2024-05-01".to_owned()),
            Some("1965-01-01".to_owned()),
            Some("2024-05-01".to_owned()),
            Some("1965-01-01".to_owned()),
        ]
    );
}
