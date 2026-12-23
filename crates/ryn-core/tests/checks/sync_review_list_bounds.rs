#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookId, MAX_BOOK_SHELVES, Timestamp};
use ryn_http::{Method, Response};
use support::Env;

const GR: &str = "https://www.goodreads.com";

/// Dune of the imported library. It has the identifier `goodreads:234225`.
const DUNE: BookId = BookId(1);

/// A review list of one review of Dune: `inner` goes into the review.
fn list_of_dune(inner: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><GoodreadsResponse>\
         <reviews start=\"1\" end=\"1\" total=\"1\"><review><id>9001</id>\
         <book><id>234225</id><title>Dune</title></book><rating>4</rating>{inner}\
         <body>A good book.</body></review></reviews></GoodreadsResponse>"
    )
}

fn connect_goodreads(env: &Env, list: String) {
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
        Response::ok(list),
    );
    http.on(
        Method::Post,
        &format!("{GR}/shelf/add_to_shelf.xml"),
        Response::new(201, "<shelf><review-id>9001</review-id></shelf>"),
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
    env.core.begin_connect("goodreads").unwrap();
    env.core.finish_connect("goodreads").unwrap();
}

#[test]
fn sec_a_goodreads_time_after_now_is_no_change_and_no_time_of_a_read() {
    let env = Env::new();
    let lib = env.imported();
    env.core.set_shelf(&lib, DUNE, "zoo-shelf", true).unwrap();
    connect_goodreads(
        &env,
        list_of_dune(
            "<shelves><shelf name=\"read\" exclusive=\"true\"/></shelves>\
             <started_at>Fri Dec 31 00:00:00 +0000 9999</started_at>\
             <read_at>Fri Dec 31 23:59:59 -2359 9999</read_at>\
             <date_updated>Fri Dec 31 23:59:59 -2359 9999</date_updated>",
        ),
    );
    let first = sync_all(&env.core, &lib, "goodreads").unwrap();
    assert!(first.errors.is_empty(), "{:?}", first.errors);
    // Goodreads has the shelf that the sync sent.
    env.http.on(
        Method::Get,
        &format!("{GR}/review/list/4242.xml"),
        Response::ok(list_of_dune(
            "<shelves><shelf name=\"read\" exclusive=\"true\"/><shelf name=\"zoo-shelf\"/></shelves>\
             <started_at>Fri Dec 31 00:00:00 +0000 9999</started_at>\
             <read_at>Fri Dec 31 23:59:59 -2359 9999</read_at>\
             <date_updated>Fri Dec 31 23:59:59 -2359 9999</date_updated>",
        )),
    );
    // The rating changes on both sides: Goodreads keeps 4 stars, and the user gives 3 here.
    // A remote change of the year 9999 would count as newer than each change of the user, and
    // the remote rating would win.
    env.core.set_rating(&lib, DUNE, Some(6)).unwrap();
    let second = sync_all(&env.core, &lib, "goodreads").unwrap();
    assert!(second.errors.is_empty(), "{:?}", second.errors);
    let dune = env.core.book(&lib, DUNE).unwrap();
    assert_eq!(dune.row.rating, Some(6));
    assert!(
        dune.row.shelves.iter().any(|s| s == "zoo-shelf"),
        "{:?}",
        dune.row.shelves
    );
    // No time of the year 9999 (or of the epoch, its fallback) reaches the library.
    let first_day = Timestamp::parse_rfc3339("2000-01-01T00:00:00Z").unwrap();
    let last_day = Timestamp::parse_rfc3339("3000-01-01T00:00:00Z").unwrap();
    let in_range = |t: Option<Timestamp>| t.is_none_or(|t| first_day < t && t < last_day);
    for read in &dune.reads {
        assert!(
            in_range(read.started) && in_range(read.finished),
            "{read:?}"
        );
    }
    for review in &dune.service_reviews {
        assert!(in_range(Some(review.updated)), "{review:?}");
    }
}

#[test]
fn sec_a_pull_takes_at_most_max_book_shelves_shelves_of_a_book() {
    let env = Env::new();
    let lib = env.imported();
    let shelves: String = (0..MAX_BOOK_SHELVES + 500)
        .map(|i| format!("<shelf name=\"zoo{i:05}\" exclusive=\"false\"/>"))
        .collect();
    connect_goodreads(
        &env,
        list_of_dune(&format!(
            "<shelves><shelf name=\"read\" exclusive=\"true\"/>{shelves}</shelves>"
        )),
    );
    let report = sync_all(&env.core, &lib, "goodreads").unwrap();
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    let pulled: Vec<String> = env
        .core
        .book(&lib, DUNE)
        .unwrap()
        .row
        .shelves
        .into_iter()
        .filter(|s| s.starts_with("zoo"))
        .collect();
    assert_eq!(pulled.len(), MAX_BOOK_SHELVES);
    assert!(pulled.iter().any(|s| s == "zoo00000"));
    let last = format!("zoo{:05}", MAX_BOOK_SHELVES - 1);
    assert!(pulled.contains(&last));
    // The push removes the book from no remote shelf that the pull left out.
    let removed = env
        .http
        .requests_to(Method::Post, "/shelf/add_to_shelf.xml")
        .iter()
        .filter(|r| {
            r.form_fields()
                .contains(&("a".to_owned(), "remove".to_owned()))
        })
        .count();
    assert_eq!(removed, 0);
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
