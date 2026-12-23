//! The publication date of an imported book is the date that the calibre user entered.
//! calibre stores the date from a book file (`dc:date` of the OPF) as local midnight, as
//! a UTC instant: at UTC+5:30, 1 May 2024 is `2024-04-30 18:30:00+00:00`. A date that
//! `calibredb set_metadata` sets is UTC midnight.
//!
//! This test sets `TZ` of its process, so it is the only test of its binary. The system
//! zone of `jiff` is cached for minutes, so each zone has its own binary:
//! `pubdate_zone.rs` is the zone east of UTC.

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
            // 1 May 2024 from a book file, at UTC-4 (daylight saving time).
            (1, "2024-05-01 04:00:00+00:00"),
            // 1 January 1965 from a book file, at UTC-5.
            (2, "1965-01-01 05:00:00+00:00"),
            // 1 May 2024 from `calibredb set_metadata`.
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
