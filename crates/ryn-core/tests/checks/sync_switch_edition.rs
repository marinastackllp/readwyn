#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookEdit, BookId, LibraryId, ReadingStatus, ServiceDirection, ServiceField};
use ryn_http::{Method, Response};
use support::Env;

const GR: &str = "https://www.goodreads.com";

const DUNE: BookId = BookId(1);
const DUNE_ID: u64 = 234225;

const OTHER_ID: u64 = 777001;

fn on_goodreads(book: u64, shelf: &str, rating: u8, review: &str) -> String {
    let updated = "Mon Jan 01 10:00:00 +0000 2024";
    format!(
        "<review><id>{book}9</id><book><id type=\"integer\">{book}</id><title>Dune</title>\
         <authors><author><id>1</id><name>A</name></author></authors><work><id>7</id></work></book><rating>{rating}</rating>\
         <shelves><shelf name=\"{shelf}\" id=\"1\" review_shelf_id=\"\" sortable=\"false\"></shelf></shelves>\
         <started_at></started_at><read_at></read_at><date_added>{updated}</date_added>\
         <date_updated>{updated}</date_updated><body>{review}</body></review>"
    )
}

fn account_has(env: &Env, books: &[String]) {
    let n = books.len();
    env.http.on(
        Method::Get,
        &format!("{GR}/review/list/4242.xml"),
        Response::ok(format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><GoodreadsResponse><reviews start=\"1\" end=\"{n}\" total=\"{n}\">{}</reviews></GoodreadsResponse>",
            books.concat()
        )),
    );
}

fn connected() -> (Env, LibraryId) {
    let env = Env::new();
    let library = env.imported();
    let ok = "<?xml version=\"1.0\"?><GoodreadsResponse><user id=\"4242\"><name>R</name></user></GoodreadsResponse>";
    for (method, path, response) in [
        (
            Method::Get,
            "/oauth/request_token",
            Response::ok("oauth_token=req-token&oauth_token_secret=req-secret"),
        ),
        (
            Method::Post,
            "/oauth/access_token",
            Response::ok("oauth_token=user-token&oauth_token_secret=user-secret"),
        ),
        (Method::Get, "/api/auth_user", Response::ok(ok)),
        (
            Method::Post,
            "/shelf/add_to_shelf.xml",
            Response::new(201, "<shelf/>"),
        ),
        (
            Method::Put,
            "/review/",
            Response::ok(format!("<review><book-id>{OTHER_ID}</book-id></review>")),
        ),
        (
            Method::Get,
            "/book/show/",
            Response::ok(
                "<GoodreadsResponse><book><title>Dune: Deluxe</title></book></GoodreadsResponse>",
            ),
        ),
        (
            Method::Post,
            "/review.xml",
            Response::new(201, "<review><id>901</id></review>"),
        ),
        (
            Method::Post,
            "/user_status.xml",
            Response::new(201, "<user_status/>"),
        ),
    ] {
        env.http.on(method, &format!("{GR}{path}"), response);
    }
    env.core.begin_connect("goodreads").unwrap();
    env.core.finish_connect("goodreads").unwrap();
    (env, library)
}

fn answer_the_work_of_dune(env: &Env, library: &LibraryId) {
    let _ = env.core.preview_service_sync(library, "goodreads").unwrap();
    let asked = env
        .http
        .requests_to(Method::Get, "/book/id_to_work_id/")
        .remove(0)
        .url;
    let ids = asked.rsplit('/').next().unwrap().split('?').next().unwrap();
    let items: String = ids
        .split(',')
        .map(|id| {
            if id == OTHER_ID.to_string() {
                "<item>7</item>"
            } else {
                "<item></item>"
            }
        })
        .collect();
    assert!(items.contains('7'), "{ids}");
    env.http.on(
        Method::Get,
        &format!("{GR}/book/id_to_work_id/"),
        Response::ok(format!(
            "<GoodreadsResponse><work-ids>{items}</work-ids></GoodreadsResponse>"
        )),
    );
}

#[test]
fn the_sync_switches_the_edition_and_adds_no_second_book() {
    let (env, library) = connected();
    let edit = BookEdit {
        identifiers: [("goodreads".to_owned(), Some(OTHER_ID.to_string()))].into(),
        ..BookEdit::default()
    };
    env.core.edit_details(&library, DUNE, &edit).unwrap();
    env.core
        .set_status(&library, DUNE, Some(ReadingStatus::Read))
        .unwrap();
    account_has(&env, &[on_goodreads(DUNE_ID, "read", 5, "A classic.")]);
    answer_the_work_of_dune(&env, &library);

    let preview = env
        .core
        .preview_service_sync(&library, "goodreads")
        .unwrap();
    let change = preview.changes.iter().find(|c| c.book == DUNE).unwrap();
    let to = change.to_service.as_ref().unwrap();
    let title = |state: &ryn_api::ServiceBookState| state.edition.clone().unwrap().title;
    assert_eq!(title(to.before.as_ref().unwrap()), "Dune");
    assert_eq!(title(&to.after), "Dune: Deluxe");
    let switch = change.only(&[ServiceField::Edition], &[]).unwrap();
    let report = env
        .core
        .sync_service(&library, "goodreads", &[switch])
        .unwrap();
    assert_eq!(report.pushed, [DUNE], "{report:?}");
    assert_eq!(
        report.done[0].fields(ServiceDirection::ToService),
        [ServiceField::Edition]
    );
    let sent: Vec<_> = env
        .http
        .requests()
        .into_iter()
        .filter(|r| matches!(r.method, Method::Post | Method::Put) && !r.url.contains("/oauth/"))
        .map(|r| (r.url.clone(), r.form_fields()))
        .collect();
    let field = ("review[book_id]".to_owned(), OTHER_ID.to_string());
    assert_eq!(sent, [(format!("{GR}/review/{DUNE_ID}9.xml"), vec![field])]);

    account_has(&env, &[on_goodreads(OTHER_ID, "read", 5, "A classic.")]);
    let again = env
        .core
        .preview_service_sync(&library, "goodreads")
        .unwrap();
    let edition = again
        .changes
        .iter()
        .filter(|c| c.book == DUNE)
        .flat_map(|c| c.fields(ServiceDirection::ToService))
        .any(|f| f == ServiceField::Edition);
    assert!(!edition, "{again:?}");
}
