use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookId, ReadingStatus};
use ryn_http::Method;
use ryn_store::StepClock;

const PIRANESI: BookId = BookId(7);

const NEW_YEARS_MORNING_IN_SYDNEY: i64 = 1_735_682_400_000;

fn review(id: u64, book: u64, isbn: &str, shelf: &str, rating: u8) -> String {
    format!(
        "<review><id>{id}</id><book><id type=\"integer\">{book}</id><isbn13>{isbn}</isbn13><title>T</title>\
         <authors><author><id>1</id><name>A</name></author></authors></book><rating>{rating}</rating>\
         <shelves><shelf name=\"{shelf}\" id=\"1\" review_shelf_id=\"\" sortable=\"false\"></shelf></shelves>\
         <started_at></started_at><read_at></read_at>\
         <date_added>Mon Jan 01 10:00:00 +0000 2024</date_added>\
         <date_updated>Mon Jan 01 10:00:00 +0000 2024</date_updated><body></body></review>"
    )
}

#[test]
fn goodreads_gets_the_date_of_my_day_not_the_utc_date() {
    ryn_test_rules::own_process!();
    // Nothing read the time zone of the process before.
    unsafe { std::env::set_var("TZ", "Australia/Sydney") };

    let clock = StepClock::at(NEW_YEARS_MORNING_IN_SYDNEY, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported_books(&[PIRANESI]);
    env.on_goodreads();
    env.goodreads_has(&[review(507, 50202953, "9781635575637", "next-up", 5)]);
    env.connect_goodreads();
    env.sync_goodreads(&lib);

    clock.advance(60);
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::Read))
        .unwrap();
    let finished = env
        .core
        .book(&lib, PIRANESI)
        .unwrap()
        .reads
        .iter()
        .filter_map(|r| r.finished)
        .max()
        .expect("the book has a finished read");
    assert!(
        finished.0 > NEW_YEARS_MORNING_IN_SYDNEY
            && finished.0 < NEW_YEARS_MORNING_IN_SYDNEY + 3_600_000,
        "the read finished at 09:00 to 10:00 on 1 January 2025 in Sydney: {finished:?}"
    );

    env.sync_goodreads(&lib);
    let put = env.http.requests_to(Method::Put, "/review/507.xml");
    let sent: Vec<String> = put
        .iter()
        .flat_map(|r| r.form_fields())
        .filter(|(k, _)| k == "review[read_at]")
        .map(|(_, v)| v)
        .collect();
    assert_eq!(
        sent.last().map(String::as_str),
        Some("2025-01-01"),
        "the reader finished the book on 1 January 2025 (Sydney), but the sync sent the \
         date read {sent:?}: the UTC date of the finish, a day early, in the reading \
         year 2024 of Goodreads"
    );
}
