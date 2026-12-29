use ryn_api::calls::*;
use ryn_store::StepClock;

use crate::two_computers::{Computer, small_book};

/// In the season of the card of year in review, in every time zone.
const DECEMBER_15_2026_NOON_UTC_MS: i64 = 1_797_336_000_000;

/// If the card opens the library in the app and that store stays open, the next change of the app
/// takes a used record number and is lost.
#[test]
fn a_change_after_turning_readwyn_server_off_in_december_is_kept() {
    let clock = StepClock::at(DECEMBER_15_2026_NOON_UTC_MS, 1000);
    let mac = Computer::with_clock(&clock);
    let (library, book) = mac.library_with(&small_book("Emma"));
    let background = mac.server.clone();
    mac.server.set_on_stop(move || background.release());
    let app = mac.client_beside_the_server();

    app.year_review_card(&library).unwrap();
    app.set_rating(&library, book, Some(8)).unwrap();
    app.set_server_enabled(false).unwrap();
    assert!(app.in_process().is_some(), "the app holds the libraries");

    let review = "A clever, funny book.";
    app.set_review(&library, book, Some(review.into())).unwrap();
    let detail = app.book(&library, book).unwrap();
    assert_eq!(detail.review.as_deref(), Some(review));
    assert_eq!(detail.row.rating, Some(8));
}
