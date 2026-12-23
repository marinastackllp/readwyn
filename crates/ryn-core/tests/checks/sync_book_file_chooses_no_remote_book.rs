#[path = "../support/mod.rs"]
mod support;

use ryn_api::ReadingStatus;
use ryn_api::calls::*;
use ryn_fixtures::books::{self, BookSpec};
use ryn_http::{Method, Response};
use support::Env;

const GR: &str = "https://www.goodreads.com";

/// The Goodreads book that the author of the file chose. It is not the book of the file.
const FORGED_ID: &str = "12345";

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
    http.on(
        Method::Get,
        &format!("{GR}/review/list/4242.xml"),
        Response::ok(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><GoodreadsResponse><reviews start=\"0\" end=\"0\" total=\"0\"></reviews></GoodreadsResponse>",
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
    http.on(
        Method::Post,
        &format!("{GR}/user_status.xml"),
        Response::new(201, "<user_status/>"),
    );
}

#[test]
fn sec_an_identifier_from_a_book_file_does_not_choose_the_goodreads_book() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;

    // The fixture writes the ISBN into the OPF without escaping. An empty ISBN element
    // followed by a second identifier gives the OPF the element
    // `<dc:identifier opf:scheme="goodreads">12345</dc:identifier>`.
    let mut spec = BookSpec::new("Book A", "Some Author");
    spec.chapters = vec![books::paragraphs(3, 10, "word")];
    spec.isbn = Some(format!(
        "</dc:identifier>\n    <dc:identifier opf:scheme=\"goodreads\">{FORGED_ID}"
    ));
    let file = env.file("Book A.epub", &books::epub(&spec));
    let book = env.core.add_books(&lib, &[file]).unwrap().added[0];

    env.core
        .set_status(&lib, book, Some(ReadingStatus::Read))
        .unwrap();
    env.core.set_rating(&lib, book, Some(10)).unwrap();
    env.core
        .set_review(&lib, book, Some("Private thoughts on Book A.".to_owned()))
        .unwrap();

    fake_goodreads(&env);
    env.core.begin_connect("goodreads").unwrap();
    env.core.finish_connect("goodreads").unwrap();
    let _ = sync_all(&env.core, &lib, "goodreads");

    // A safe sync does not write to the Goodreads book that the file named: the file
    // gives no proof that the id is the id of this book.
    let forged: Vec<String> = env
        .http
        .requests()
        .iter()
        .filter(|r| matches!(r.method, Method::Post | Method::Put) && !r.url.contains("/oauth/"))
        .filter(|r| {
            r.url.contains(&format!("/{FORGED_ID}"))
                || r.form_fields()
                    .iter()
                    .any(|(k, v)| (k == "book_id" || k == "user_status[book_id]") && v == FORGED_ID)
        })
        .map(|r| format!("{:?} {} {:?}", r.method, r.url, r.form_fields()))
        .collect();
    assert!(
        forged.is_empty(),
        "the sync wrote the user's reading data to Goodreads book {FORGED_ID}, which only \
         the imported file named: {forged:#?}"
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
