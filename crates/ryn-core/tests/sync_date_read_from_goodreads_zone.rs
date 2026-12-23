//! The date read of Goodreads is a day: it stays the day that Goodreads shows in each time
//! zone of the reader, and the next sync sends no other day back.
//!
//! This test sets `TZ` of its process, so it is the only test of its binary
//! (`crates/ryn-core/tests/sync_date_read_zone.rs`).

mod support;

use ryn_api::BookId;
use ryn_api::calls::*;
use ryn_http::{Method, Response};
use support::Env;

const GR: &str = "https://www.goodreads.com";

#[test]
fn the_date_read_of_goodreads_keeps_its_day_west_of_goodreads() {
    // The reader lives in Honolulu (UTC-10), where midnight of Goodreads (UTC-8) is still the
    // day before. Nothing read the time zone of the process before.
    unsafe { std::env::set_var("TZ", "Pacific/Honolulu") };

    let env = Env::new();
    let lib = env.imported();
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
    http.on(
        Method::Get,
        &format!("{GR}/review/list/4242.xml"),
        Response::ok(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><GoodreadsResponse>\
             <reviews start=\"1\" end=\"1\" total=\"1\"><review><id>507</id>\
             <book><id type=\"integer\">50202953</id><isbn13>9781635575637</isbn13><title>T</title>\
             <authors><author><id>1</id><name>A</name></author></authors></book><rating>0</rating>\
             <shelves><shelf name=\"read\" id=\"1\" exclusive=\"true\"></shelf>\
             <shelf name=\"favorites\" id=\"2\" exclusive=\"false\"></shelf></shelves>\
             <started_at></started_at><read_at>Wed Jan 03 00:00:00 -0800 2024</read_at>\
             <date_updated>Mon Jan 08 10:00:00 -0800 2024</date_updated><body></body></review>\
             </reviews></GoodreadsResponse>",
        ),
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
    env.core.begin_connect("goodreads").unwrap();
    env.core.finish_connect("goodreads").unwrap();

    env.core.set_status(&lib, BookId(7), None).unwrap();
    let piranesi = |preview: ryn_api::ServiceSyncPreview| {
        preview.changes.into_iter().find(|c| c.book == BookId(7))
    };
    let preview = env.core.preview_service_sync(&lib, "goodreads").unwrap();
    env.core
        .sync_service(&lib, "goodreads", &preview.picked())
        .unwrap();
    let again = env.core.preview_service_sync(&lib, "goodreads").unwrap();
    let change = piranesi(again);
    assert!(
        change.is_none(),
        "nothing changed on either side: {change:?}"
    );
}
