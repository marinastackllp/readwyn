//! "Readwyn ⇄ Goodreads" sends the date read as the date of the reader's day in the time
//! zone of this computer, not as the UTC date of the finish. A reader in Sydney who
//! finishes a book at 09:00 on 1 January 2025 gets the date read "2025-01-01".
//!
//! This test sets `TZ` of its process, so it is the only test of its binary. It stays
//! outside the one binary `crates/ryn-core/tests/checks/main.rs`: the other tests of that
//! binary run in threads of the same process, and the time zone of the system is read once.

mod support;

use ryn_api::calls::*;
use ryn_api::{BookId, ReadingStatus};
use ryn_http::{Method, Response};
use ryn_store::StepClock;
use support::Env;

const GR: &str = "https://www.goodreads.com";

/// 2024-12-31T22:00:00Z: 09:00 on 1 January 2025 in Sydney (AEDT, UTC+11).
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

fn fake_goodreads(env: &Env) {
    let http = &env.http;
    http.on(
        Method::Get,
        &format!("{GR}/oauth/request_token"),
        Response::ok("oauth_token=req-token&oauth_token_secret=req-secret"),
    );
    http.on(
        Method::Post,
        &format!("{GR}/oauth/access_token"),
        Response::ok("oauth_token=user-token&oauth_token_secret=user-secret"),
    );
    http.on(
        Method::Get,
        &format!("{GR}/api/auth_user"),
        Response::ok(
            r#"<?xml version="1.0"?><GoodreadsResponse><user id="4242"><name>R</name></user></GoodreadsResponse>"#,
        ),
    );
    let reviews = [
        review(501, 234225, "9780441013593", "read", 4),
        review(507, 50202953, "9781635575637", "next-up", 5),
    ];
    http.on(
        Method::Get,
        &format!("{GR}/review/list/4242.xml"),
        Response::ok(format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><GoodreadsResponse>\
             <reviews start=\"1\" end=\"2\" total=\"2\">{}</reviews></GoodreadsResponse>",
            reviews.concat()
        )),
    );
    http.on(
        Method::Post,
        &format!("{GR}/shelf/add_to_shelf.xml"),
        Response::new(201, "<shelf/>"),
    );
    http.on(
        Method::Put,
        &format!("{GR}/review/"),
        Response::ok("<review/>"),
    );
    http.on(
        Method::Post,
        &format!("{GR}/review.xml"),
        Response::new(201, "<review><id>901</id></review>"),
    );
    http.on(
        Method::Post,
        &format!("{GR}/user_status.xml"),
        Response::new(201, "<user_status/>"),
    );
}

#[test]
fn goodreads_gets_the_date_of_my_day_not_the_utc_date() {
    // The reader lives in Sydney. This test binary has this one test, so the time zone
    // of the process is set before anything reads it.
    unsafe { std::env::set_var("TZ", "Australia/Sydney") };

    let clock = StepClock::at(NEW_YEARS_MORNING_IN_SYDNEY, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported();
    fake_goodreads(&env);
    env.core.begin_connect("goodreads").unwrap();
    env.core.finish_connect("goodreads").unwrap();
    // The first sync matches the books of the library with the books on Goodreads.
    let first = sync_all(&env.core, &lib, "goodreads").unwrap();
    assert!(first.errors.is_empty(), "{:?}", first.errors);

    // A minute later, still on the morning of 1 January 2025 in Sydney, the reader
    // finishes "Piranesi".
    clock.advance(60);
    env.core
        .set_status(&lib, BookId(7), Some(ReadingStatus::Read))
        .unwrap();
    let finished = env
        .core
        .book(&lib, BookId(7))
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

    let second = sync_all(&env.core, &lib, "goodreads").unwrap();
    assert!(second.errors.is_empty(), "{:?}", second.errors);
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

/// A review of the sync, then the sync with each change that the review ticks at the start.
fn sync_all(
    core: &ryn_core::Core,
    library: &ryn_api::LibraryId,
    service: &str,
) -> ryn_api::ApiResult<ryn_api::ServiceSyncReport> {
    let preview = core.preview_service_sync(library, service)?;
    core.sync_service(library, service, &preview.picked())
}
