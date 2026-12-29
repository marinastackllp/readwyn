use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookId, MAX_SHELF_NAME, Timestamp};
use ryn_http::Method;

const DUNE: BookId = BookId(1);

fn goodreads_has_dune(env: &Env, inner: &str) {
    env.goodreads_has(&[format!(
        "<review><id>9001</id><book><id>234225</id><title>Dune</title></book><rating>4</rating>\
         {inner}<body>A good book.</body></review>"
    )]);
}

#[test]
fn sec_a_goodreads_time_after_now_is_no_change_and_no_time_of_a_read() {
    const TIMES: &str = "<started_at>Fri Dec 31 00:00:00 +0000 9999</started_at>\
                         <read_at>Fri Dec 31 23:59:59 -2359 9999</read_at>\
                         <date_updated>Fri Dec 31 23:59:59 -2359 9999</date_updated>";
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.core.set_shelf(&lib, DUNE, "zoo-shelf", true).unwrap();
    env.on_goodreads();
    let read = "<shelf name=\"read\" exclusive=\"true\"/>";
    goodreads_has_dune(&env, &format!("<shelves>{read}</shelves>{TIMES}"));
    env.connect_goodreads();
    env.sync_goodreads(&lib);
    goodreads_has_dune(
        &env,
        &format!("<shelves>{read}<shelf name=\"zoo-shelf\"/></shelves>{TIMES}"),
    );
    env.core.set_rating(&lib, DUNE, Some(6)).unwrap();
    env.sync_goodreads(&lib);
    let dune = env.core.book(&lib, DUNE).unwrap();
    assert_eq!(dune.row.rating, Some(6));
    assert!(
        dune.row.shelves.iter().any(|s| s == "zoo-shelf"),
        "{:?}",
        dune.row.shelves
    );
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
fn sec_a_goodreads_shelf_that_the_library_does_not_take_stays_on_goodreads() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let too_long = "l".repeat(MAX_SHELF_NAME + 1);
    env.on_goodreads();
    goodreads_has_dune(
        &env,
        &format!(
            "<shelves><shelf name=\"read\" exclusive=\"true\"/><shelf name=\"zoo\"/>\
             <shelf name=\"{too_long}\"/></shelves>"
        ),
    );
    env.connect_goodreads();
    env.sync_goodreads(&lib);
    let shelves = env.core.book(&lib, DUNE).unwrap().row.shelves;
    assert_eq!(shelves, ["favorites", "owned", "zoo"]);
    let sent: Vec<_> = env
        .http
        .requests_to(Method::Post, "/shelf/add_to_shelf.xml")
        .iter()
        .map(|request| request.form_fields())
        .collect();
    let field = |name: &str, value: &str| (name.to_owned(), value.to_owned());
    assert!(
        sent.iter().any(|f| f.contains(&field("name", "favorites"))),
        "{sent:?}"
    );
    let removes = field("a", "remove");
    assert!(sent.iter().all(|f| !f.contains(&removes)), "{sent:?}");
}
