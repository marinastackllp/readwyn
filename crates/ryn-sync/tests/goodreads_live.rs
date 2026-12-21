//! The live check of Goodreads: the real service, with a real developer key and a real
//! account. Every test here is `#[ignore]`: a plain `cargo test` sends no request.
//! `docs/library/sync-services.md`, "The live check", gives the rules of the check. This
//! comment gives the steps.
//!
//! The check runs in steps, because the user allows the access in a browser between the
//! first two. Set `RYN_GOODREADS_KEY_FILE` and `RYN_GOODREADS_SECRET_FILE` (a file with the
//! developer key, a file with its secret) and `RYN_GOODREADS_LIVE_DIR` (a folder outside
//! the repository: it gets the tokens of the account). Then run one test at a time with
//! `cargo test -p ryn-sync --test goodreads_live -- --ignored --exact <test> --nocapture`:
//!
//! 1. `live_1_begin_auth` prints the address of the sign-in page. Open it and allow the
//!    access.
//! 2. `live_2_finish_auth_and_read_the_library` keeps the token of the account in the
//!    folder and reads the whole review list.
//! 3. `live_3_review_round_trip` changes the rating (to a quarter star), the review, its
//!    spoiler flag, the date read, and a shelf of the first book, reads them back, and puts the book back.
//! 4. `live_4_status_and_progress_round_trip` moves the first book to currently-reading,
//!    sends a progress (`send_progress`), reads the status back, and puts the book back.
//! 5. `live_5_new_review_of_a_book_on_no_shelf` gives a rating, a review, and a date read to
//!    the book of `RYN_GOODREADS_NEW_ISBN`, which is on no shelf, and reads them back. The
//!    book stays on the shelf "read" of the account.
//! 6. `live_6_works_of_the_editions` reads the works of the first books of the account and
//!    the status of `work.editions`. It changes nothing.
//! 7. `live_7_date_updated_and_the_whole_review` changes the first book one field at a time
//!    and prints whether `date_updated` moved, the order of the list by `date_updated`, and
//!    what `review.show` gives of a long review.
//! 8. `live_8_the_whole_text_of_a_long_review` reads a long review of the first book back by
//!    each method that names a review.
//! 9. `live_9_white_space_of_a_review_and_the_shelf_counts` reviews the book of
//!    `RYN_GOODREADS_NEW_ISBN` once for each kind of white space and prints what comes back,
//!    then puts it on a shelf and takes it off, and prints the counts of `shelves.list`. The
//!    book stays on the shelf "read" of the account.
//!
//! Steps 3 to 5 and 7 to 9 change the account for some seconds. Use an account for tests. Each request
//! goes through `ryn_http::Paced` at `GOODREADS_PACE`, as in the app.

use std::path::PathBuf;
use std::sync::Arc;

use ryn_api::{ReadingStatus, Timestamp};
use ryn_http::{HttpClient, Paced, Request, UreqClient};
use ryn_sync::{
    BookState, Credentials, DeveloperKey, GOODREADS_PACE, GoodreadsService, PendingAuth,
    RemoteBook, SyncService,
};

/// The shelf that step 3 adds and removes.
const CHECK_SHELF: &str = "readwyn-live-check";

fn env_path(name: &str) -> PathBuf {
    std::env::var_os(name)
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("set {name} (see the comment of this file)"))
}

fn read_trimmed(path: &PathBuf) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .trim()
        .to_owned()
}

fn key() -> DeveloperKey {
    let key = DeveloperKey {
        key: read_trimmed(&env_path("RYN_GOODREADS_KEY_FILE")),
        secret: read_trimmed(&env_path("RYN_GOODREADS_SECRET_FILE")),
    };
    assert!(!key.is_placeholder(), "the key file is empty");
    key
}

fn http() -> Arc<dyn HttpClient> {
    Arc::new(Paced::new(Arc::new(UreqClient::default()), GOODREADS_PACE))
}

fn service(http: &Arc<dyn HttpClient>) -> GoodreadsService {
    GoodreadsService::new(http.clone(), key())
}

fn live_dir() -> PathBuf {
    let dir = env_path("RYN_GOODREADS_LIVE_DIR");
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    dir
}

/// Two lines: a token and its secret.
fn write_pair(path: PathBuf, token: &str, secret: &str) {
    std::fs::write(&path, format!("{token}\n{secret}\n"))
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

fn read_pair(path: PathBuf) -> (String, String) {
    let text = read_trimmed(&path);
    let mut lines = text.lines();
    match (lines.next(), lines.next()) {
        (Some(token), Some(secret)) => (token.to_owned(), secret.to_owned()),
        _ => panic!("{}: not a token and a secret", path.display()),
    }
}

fn credentials() -> Credentials {
    let (token, secret) = read_pair(live_dir().join("credentials"));
    Credentials { token, secret }
}

fn date(text: &str) -> Option<Timestamp> {
    Timestamp::parse_rfc3339(&format!("{text}T12:00:00Z"))
}

fn day(time: Option<Timestamp>) -> Option<String> {
    time.map(Timestamp::date_string)
}

fn print_book(book: &RemoteBook) {
    println!(
        "{} | {} | {:?} | review id {:?} | status {:?} | shelves {:?} | rating {:?} | \
         review {:?} | spoilers {} | started {:?} | read {:?} | updated {:?}",
        book.remote_id,
        book.title,
        book.authors,
        book.review_id,
        book.state.status,
        book.state.shelves,
        book.state.rating,
        book.state.review,
        book.state.review_spoilers,
        day(book.state.started_at),
        day(book.state.read_at),
        book.updated_at.map(Timestamp::to_rfc3339),
    );
}

fn first_book(service: &GoodreadsService, credentials: &Credentials) -> RemoteBook {
    let books = service.fetch_library(credentials).expect("fetch_library");
    books
        .first()
        .cloned()
        .unwrap_or_else(|| panic!("the account has no book: put one book on a shelf first"))
}

fn the_book(service: &GoodreadsService, credentials: &Credentials, id: &str) -> Option<RemoteBook> {
    service
        .fetch_library(credentials)
        .expect("fetch_library")
        .into_iter()
        .find(|b| b.remote_id == id)
}

#[test]
#[ignore = "on request, a live service: sends requests to Goodreads"]
fn live_1_begin_auth() {
    let pending = service(&http()).begin_auth().expect("begin_auth");
    write_pair(live_dir().join("pending"), &pending.token, &pending.secret);
    println!("Open this page and allow the access: {}", pending.url);
}

#[test]
#[ignore = "on request, a live service: sends requests to Goodreads"]
fn live_2_finish_auth_and_read_the_library() {
    let service = service(&http());
    let (token, secret) = read_pair(live_dir().join("pending"));
    let pending = PendingAuth {
        url: String::new(),
        token,
        secret,
    };
    let credentials = service.finish_auth(&pending).expect("finish_auth");
    write_pair(
        live_dir().join("credentials"),
        &credentials.token,
        &credentials.secret,
    );
    let books = service.fetch_library(&credentials).expect("fetch_library");
    println!("{} books on the shelves of the account", books.len());
    books.iter().take(20).for_each(print_book);
}

#[test]
#[ignore = "on request, a live service: sends requests to Goodreads and changes one book of the account for some seconds"]
fn live_3_review_round_trip() {
    let service = service(&http());
    let credentials = credentials();
    let book = first_book(&service, &credentials);
    print_book(&book);
    let mut base = book.state.clone();
    // A shelf of an earlier run that stopped half way goes too.
    base.shelves.retain(|s| s != CHECK_SHELF);

    let mut changed = base.clone();
    // A rating in quarter stars (3¾ or 3¼) checks that Goodreads keeps the quarter.
    changed.rating = Some(if base.rating == Some(15) { 13 } else { 15 });
    changed.review = Some("Readwyn live check: this review goes away in a moment.".to_owned());
    changed.review_spoilers = true;
    changed.read_at = date("2025-03-04");
    changed.shelves.push(CHECK_SHELF.to_owned());
    service
        .push(&credentials, &book.remote_id, Some(&book), &changed)
        .expect("push the change");

    let remote = the_book(&service, &credentials, &book.remote_id).expect("the book is on a shelf");
    print_book(&remote);
    let restore = service.push(&credentials, &book.remote_id, Some(&remote), &base);
    assert_eq!(remote.state.rating, changed.rating, "the rating came back");
    assert_eq!(remote.state.review, changed.review, "the review came back");
    assert!(remote.state.review_spoilers, "the spoiler flag came back");
    assert_eq!(
        day(remote.state.read_at),
        day(changed.read_at),
        "the date read came back"
    );
    assert!(
        remote.state.shelves.iter().any(|s| s == CHECK_SHELF),
        "the shelf came back: {:?}",
        remote.state.shelves
    );
    restore.expect("put the book back");

    let back = the_book(&service, &credentials, &book.remote_id).expect("the book is on a shelf");
    print_book(&back);
    assert_eq!(back.state.rating, base.rating, "the rating is back");
    assert_eq!(back.state.shelves, base.shelves, "the shelves are back");
    assert_eq!(back.state.review, base.review, "the review is back");
    assert_eq!(
        back.state.review_spoilers, base.review_spoilers,
        "the flag is back"
    );
    assert_eq!(
        day(back.state.read_at),
        day(base.read_at),
        "the date read is back"
    );
}

#[test]
#[ignore = "on request, a live service: sends requests to Goodreads and changes one book of the account for some seconds"]
fn live_4_status_and_progress_round_trip() {
    let service = service(&http());
    let credentials = credentials();
    let book = first_book(&service, &credentials);
    print_book(&book);
    let reading = BookState {
        status: Some(ReadingStatus::CurrentlyReading),
        percent_read: Some(42.0),
        ..book.state.clone()
    };
    service
        .push(&credentials, &book.remote_id, Some(&book), &reading)
        .expect("push currently-reading");
    service
        .send_progress(&credentials, &book.remote_id, 42)
        .expect("send the progress");
    let remote = the_book(&service, &credentials, &book.remote_id).expect("the book is on a shelf");
    print_book(&remote);
    let restore = service.push(&credentials, &book.remote_id, Some(&remote), &book.state);
    assert_eq!(remote.state.status, Some(ReadingStatus::CurrentlyReading));
    restore.expect("put the book back");
    let back = the_book(&service, &credentials, &book.remote_id).expect("the book is on a shelf");
    print_book(&back);
    assert_eq!(back.state.status, book.state.status, "the status is back");
    assert_eq!(back.state.rating, book.state.rating, "the rating stays");
}

/// The ISBN of a book that the account has on no shelf: `RYN_GOODREADS_NEW_ISBN`. After the
/// check the book stays on the shelf "read" of the account: Goodreads refuses the delete of a
/// review with 401 for this kind of key.
fn new_book_isbn() -> String {
    std::env::var("RYN_GOODREADS_NEW_ISBN")
        .unwrap_or_else(|_| panic!("set RYN_GOODREADS_NEW_ISBN to the ISBN of a book on no shelf"))
}

#[test]
#[ignore = "on request, a live service: sends requests to Goodreads and puts a book on the shelf \"read\" of the account"]
fn live_5_new_review_of_a_book_on_no_shelf() {
    let service = service(&http());
    let credentials = credentials();
    let isbn = new_book_isbn();
    let id = service
        .find_remote_id(&credentials, &isbn)
        .expect("isbn_to_id")
        .expect("Goodreads knows the ISBN");
    println!("the book id of {isbn}: {id}");
    assert!(
        the_book(&service, &credentials, &id).is_none(),
        "the book {id} is on a shelf of the account already: remove it first"
    );
    let local = BookState {
        rating: Some(13),
        review: Some("Readwyn live check: a new review.".to_owned()),
        read_at: date("2025-02-01"),
        ..BookState::default()
    };
    service
        .push(&credentials, &id, None, &local)
        .expect("push the new review");
    let remote =
        the_book(&service, &credentials, &id).expect("the book is on a shelf after the push");
    print_book(&remote);
    assert_eq!(remote.state.rating, local.rating, "the rating came");
    assert_eq!(remote.state.review, local.review, "the review came");
    assert_eq!(
        day(remote.state.read_at),
        day(local.read_at),
        "the date read came"
    );
}

/// Step 6: the works of the editions (`docs/library/sync-services.md`, "The work of a book"). It
/// changes nothing. It prints how many books of the review list name their work, compares
/// the work of the first three books with the answer of `book.id_to_work_id` for the three
/// at once, and prints the status of `work.editions` for one work: the documentation says
/// that this method needs an extra permission.
#[test]
#[ignore = "on request, a live service: sends requests to Goodreads"]
fn live_6_works_of_the_editions() {
    let http = http();
    let service = service(&http);
    let credentials = credentials();
    let books = service.fetch_library(&credentials).expect("fetch_library");
    let named = books.iter().filter(|b| b.work_id.is_some()).count();
    println!(
        "the review list names the work of {named} of {} books",
        books.len()
    );
    let first: Vec<&RemoteBook> = books.iter().take(3).collect();
    let ids: Vec<String> = first.iter().map(|b| b.remote_id.clone()).collect();
    let works = service.work_ids(&credentials, &ids).expect("work_ids");
    for book in &first {
        let asked = works.get(&book.remote_id);
        println!(
            "{} | work in the list {:?} | work of id_to_work_id {asked:?}",
            book.remote_id, book.work_id
        );
        if let Some(work) = &book.work_id {
            assert_eq!(asked, Some(work), "{}", book.remote_id);
        }
    }
    let Some(work) = works.values().next() else {
        panic!("id_to_work_id gave no work for {ids:?}");
    };
    let url = format!(
        "https://www.goodreads.com/work/editions/{work}?format=xml&key={}",
        key().key
    );
    match http.send(&Request::get(url).no_redirects()) {
        // Only the status: the body can quote the developer key.
        Ok(response) => println!("work.editions answers the status {}", response.status),
        Err(_) => println!("work.editions did not answer"),
    }
}

/// A GET of the account, signed with the developer key and the token of the account. The
/// answer can quote the developer key: the caller prints only what it reads out of it.
fn signed_get(http: &Arc<dyn HttpClient>, credentials: &Credentials, path: &str) -> String {
    let key = key();
    let url = format!("https://www.goodreads.com{path}");
    let keys = ryn_sync::oauth::SigningKeys {
        consumer_key: &key.key,
        consumer_secret: &key.secret,
        token: Some(&credentials.token),
        token_secret: &credentials.secret,
    };
    let header = ryn_sync::oauth::authorization_header(
        ryn_http::Method::Get,
        &url,
        &[],
        &keys,
        &ryn_sync::SystemOAuthClock,
    );
    let response = http
        .send(
            &Request::get(url)
                .header("Authorization", &header)
                .no_redirects(),
        )
        .unwrap_or_else(|_| panic!("GET {path} did not answer"));
    assert_eq!(response.status, 200, "GET {path}");
    response.text()
}

/// Each text of `<name>` in `xml`, in order, without CDATA and white space at the ends.
fn texts_of(xml: &str, name: &str) -> Vec<String> {
    let (open, close) = (format!("<{name}"), format!("</{name}>"));
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find(&open) {
        let after = &rest[start + open.len()..];
        let Some(gt) = after.find('>') else { break };
        if !after[..gt].is_empty() && !after.starts_with([' ', '>']) {
            rest = &after[gt..];
            continue;
        }
        let inner = &after[gt + 1..];
        let Some(end) = inner.find(&close) else { break };
        let text = inner[..end].trim();
        let text = text
            .strip_prefix("<![CDATA[")
            .and_then(|t| t.strip_suffix("]]>"))
            .unwrap_or(text);
        out.push(text.trim().to_owned());
        rest = &inner[end..];
    }
    out
}

/// Step 7: which changes move `date_updated` of the review list, whether the list sorts by
/// it, and whether `review.show` gives the whole text of a review that the list cuts. It
/// changes the first book of the account one field at a time, and puts it back after each.
#[test]
#[ignore = "on request, a live service: sends requests to Goodreads and changes one book of the account for some minutes"]
fn live_7_date_updated_and_the_whole_review() {
    let http = http();
    let service = service(&http);
    let credentials = credentials();
    let book = first_book(&service, &credentials);
    print_book(&book);
    let mut base = book.state.clone();
    base.shelves.retain(|s| s != CHECK_SHELF);

    let mut results: Vec<(String, bool)> = Vec::new();
    let mut now = book.clone();
    let mut step = |name: &str, change: &dyn Fn(&mut BookState)| {
        let mut changed = now.state.clone();
        change(&mut changed);
        // `date_updated` has seconds: a change in the same second would not show.
        std::thread::sleep(std::time::Duration::from_secs(2));
        service
            .push(&credentials, &book.remote_id, Some(&now), &changed)
            .unwrap_or_else(|e| panic!("push {name}: {e}"));
        let after = the_book(&service, &credentials, &book.remote_id).expect("on a shelf");
        let moved = after.updated_at != now.updated_at;
        println!(
            "{name}: date_updated {:?} -> {:?}: {}",
            now.updated_at.map(Timestamp::to_rfc3339),
            after.updated_at.map(Timestamp::to_rfc3339),
            if moved { "MOVED" } else { "SAME" }
        );
        results.push((name.to_owned(), moved));
        now = after;
    };

    step("rating", &|s| {
        s.rating = Some(if s.rating == Some(14) { 16 } else { 14 })
    });
    step("rating back", &|s| s.rating = base.rating);
    step("review text", &|s| {
        s.review = Some("Readwyn live check: this review goes away in a moment.".to_owned())
    });
    step("spoiler flag on", &|s| s.review_spoilers = true);
    step("spoiler flag off", &|s| s.review_spoilers = false);
    step("review back", &|s| {
        s.review = base.review.clone();
        s.review_spoilers = base.review_spoilers;
    });
    step("date read", &|s| s.read_at = date("2025-03-04"));
    step("date read back", &|s| s.read_at = base.read_at);
    step("shelf added", &|s| s.shelves.push(CHECK_SHELF.to_owned()));
    step("shelf removed", &|s| s.shelves.retain(|x| x != CHECK_SHELF));
    step("status currently-reading", &|s| {
        s.status = Some(ReadingStatus::CurrentlyReading)
    });
    step("status back", &|s| s.status = base.status);

    // A review over the cut of the list, with a blank line.
    let long = format!(
        "{}\n\nReadwyn live check, second paragraph: the end of the review is here.",
        "Readwyn live check: a long review. ".repeat(12)
    );
    step("long review", &|s| s.review = Some(long.clone()));
    let listed = now.state.review.clone().unwrap_or_default();
    println!(
        "the list gives {} of {} characters of the long review: {listed:?}",
        listed.chars().count(),
        long.chars().count()
    );

    // The order of the list by date_updated, newest first: the changed book comes first.
    let user = signed_get(&http, &credentials, "/api/auth_user");
    let user_id = user
        .split("<user id=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("auth_user names the user")
        .to_owned();
    let sorted = signed_get(
        &http,
        &credentials,
        &format!("/review/list/{user_id}.xml?v=2&shelf=all&sort=date_updated&order=d&per_page=5"),
    );
    let updated = texts_of(&sorted, "date_updated");
    let ids: Vec<String> = sorted
        .split("<book>")
        .skip(1)
        .filter_map(|b| texts_of(b, "id").into_iter().next())
        .collect();
    println!("sort=date_updated&order=d: books {ids:?}, date_updated {updated:?}");
    let parsed: Vec<_> = updated
        .iter()
        .filter_map(|t| ryn_sync::fuzz_api::parse_goodreads_date(t))
        .collect();
    let newest_first = parsed.windows(2).all(|w| w[0] >= w[1]);
    println!(
        "newest first: {newest_first}, the changed book first: {}",
        ids.first() == Some(&book.remote_id)
    );

    // review.show: the whole text?
    let review_id = now.review_id.clone().expect("the book has a review id");
    let shown = signed_get(
        &http,
        &credentials,
        &format!("/review/show.xml?id={review_id}"),
    );
    let body = texts_of(&shown, "body")
        .into_iter()
        .next()
        .unwrap_or_default();
    println!(
        "review.show gives a body of {} characters, the end of the review in it: {}: {body:?}",
        body.chars().count(),
        body.contains("the end of the review is here")
    );

    std::thread::sleep(std::time::Duration::from_secs(2));
    service
        .push(&credentials, &book.remote_id, Some(&now), &base)
        .expect("put the book back");
    let back = the_book(&service, &credentials, &book.remote_id).expect("on a shelf");
    print_book(&back);
    println!("RESULTS: {results:?}");
    assert_eq!(back.state.review, base.review, "the review is back");
    assert_eq!(back.state.rating, base.rating, "the rating is back");
    assert_eq!(back.state.shelves, base.shelves, "the shelves are back");
}

/// A GET without a signature. The answer can quote the developer key: the caller prints
/// only what it reads out of it.
fn plain_get(http: &Arc<dyn HttpClient>, url: &str) -> (u16, String) {
    match http.send(&Request::get(url.to_owned())) {
        Ok(response) => (response.status, response.text()),
        Err(_) => (0, String::new()),
    }
}

/// Step 8: which method of Goodreads gives back the whole text of a long review. It gives
/// the first book of the account a review of some thousand characters, reads it back by
/// each method that names a review, and puts the review back.
#[test]
#[ignore = "on request, a live service: sends requests to Goodreads and changes the review of one book of the account for some seconds"]
fn live_8_the_whole_text_of_a_long_review() {
    const END: &str = "READWYN-END-OF-THE-LONG-REVIEW";
    let http = http();
    let service = service(&http);
    let credentials = credentials();
    let key = key().key;
    let book = first_book(&service, &credentials);
    print_book(&book);
    let paragraph = "Readwyn live check: a long review, one paragraph of many. ".repeat(10);
    let long = format!("{}{END}", format!("{paragraph}\n\n").repeat(8));
    let mut changed = book.state.clone();
    changed.review = Some(long.clone());
    service
        .push(&credentials, &book.remote_id, Some(&book), &changed)
        .expect("push the long review");
    let now = the_book(&service, &credentials, &book.remote_id).expect("on a shelf");
    let review_id = now.review_id.clone().expect("a review id");
    let user = signed_get(&http, &credentials, "/api/auth_user");
    let user_id = user
        .split("<user id=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("auth_user names the user")
        .to_owned();
    println!(
        "wrote {} characters; review id {review_id}",
        long.chars().count()
    );

    let report = |name: &str, status: u16, text: &str| {
        let body = texts_of(text, "body").into_iter().next();
        let user_review = texts_of(text, "user_review").into_iter().next();
        println!(
            "{name}: status {status}, {} bytes, the end marker {}, <body> {:?} characters, \
             <user_review> {:?} characters",
            text.len(),
            if text.contains(END) {
                "FOUND"
            } else {
                "missing"
            },
            body.map(|b| b.chars().count()),
            user_review.map(|b| b.chars().count()),
        );
    };
    let base = "https://www.goodreads.com";
    let signed = |path: &str| signed_get(&http, &credentials, path);
    report(
        "review.list v=2 (signed)",
        200,
        &signed(&format!(
            "/review/list/{user_id}.xml?v=2&shelf=all&sort=date_updated&order=d&per_page=1"
        )),
    );
    report(
        "review.show (signed)",
        200,
        &signed(&format!("/review/show.xml?id={review_id}")),
    );
    let (s, t) = plain_get(
        &http,
        &format!("{base}/review/show.xml?id={review_id}&key={key}"),
    );
    report("review.show (key)", s, &t);
    let (s, t) = plain_get(
        &http,
        &format!(
            "{base}/review/show_by_user_and_book.xml?user_id={user_id}&book_id={}&key={key}",
            book.remote_id
        ),
    );
    report("review.show_by_user_and_book (key)", s, &t);
    let (s, t) = plain_get(
        &http,
        &format!(
            "{base}/review/list/{user_id}.xml?v=1&shelf=all&per_page=1&sort=date_updated&order=d&key={key}"
        ),
    );
    report("review.list v=1 (key)", s, &t);
    let (s, t) = plain_get(
        &http,
        &format!("{base}/review/list_rss/{user_id}?shelf=%23ALL%23&sort=date_updated"),
    );
    report("list_rss (public)", s, &t);
    let (s, t) = plain_get(&http, &format!("{base}/review/show/{review_id}"));
    report("web page /review/show/ID", s, &t);

    service
        .push(&credentials, &book.remote_id, Some(&now), &book.state)
        .expect("put the review back");
    let back = the_book(&service, &credentials, &book.remote_id).expect("on a shelf");
    print_book(&back);
    assert_eq!(back.state.review, book.state.review, "the review is back");
}

/// The raw text of `<body>` of the first review of `xml`, with CDATA and the white space
/// of the XML around it.
fn raw_body(xml: &str) -> Option<String> {
    let review = &xml[xml.find("<review>")?..];
    let start = review.find("<body>")? + "<body>".len();
    let end = review[start..].find("</body>")?;
    Some(review[start..start + end].to_owned())
}

/// Each shelf of the account with its count, by `shelf_counts`.
fn print_counts(service: &GoodreadsService, credentials: &Credentials, when: &str) {
    match service.shelf_counts(credentials) {
        Ok(Some(counts)) => {
            let line: Vec<String> = counts
                .iter()
                .map(|c| {
                    let exclusive = if c.exclusive { " (exclusive)" } else { "" };
                    format!("{} {}{exclusive}", c.name, c.books)
                })
                .collect();
            println!("shelves {when}: {}", line.join(", "));
        }
        Ok(None) => println!("shelves {when}: no list"),
        Err(e) => println!("shelves {when}: error {e:?}"),
    }
}

/// Step 9: which white space of a review Goodreads keeps, and whether `shelves.list`
/// counts a book that goes onto a shelf and off it. It reviews the book of
/// `RYN_GOODREADS_NEW_ISBN`, which is on no shelf, once for each kind of white space, and
/// prints the text sent, the raw `<body>` of `review.list`, and the review that Readwyn
/// reads. Then it puts the book on `CHECK_SHELF` and takes it off. The book stays on the
/// shelf "read" with its rating and without a review.
#[test]
#[ignore = "on request, a live service: sends requests to Goodreads and puts a book on the shelf \"read\" of the account"]
fn live_9_white_space_of_a_review_and_the_shelf_counts() {
    let http = http();
    let service = service(&http);
    let credentials = credentials();
    let user_id = service.account(&credentials).expect("account");
    print_counts(&service, &credentials, "before");
    let isbn = new_book_isbn();
    let id = service
        .find_remote_id(&credentials, &isbn)
        .expect("isbn_to_id")
        .expect("Goodreads knows the ISBN");
    println!("the book id of {isbn}: {id}");
    assert!(
        the_book(&service, &credentials, &id).is_none(),
        "the book {id} is on a shelf of the account already: take another ISBN"
    );
    let cases = [
        "One space. Two  spaces. Three   spaces. Four    spaces.",
        "   Three spaces at the start and three at the end.   ",
        "A no-break\u{a0}space, and two\u{a0}\u{a0}no-break spaces.",
        "An em\u{2003}space, a thin\u{2009}space, an ideographic\u{3000}space.",
        "Line one.\nLine two.\n\nA new paragraph.\tAfter a tab.",
        "Two spaces before a line break.  \nAnd two after a line break.\n  The end.",
    ];
    let mut remote: Option<RemoteBook> = None;
    for text in cases {
        let mut local = remote.as_ref().map(|r| r.state.clone()).unwrap_or_default();
        local.rating = Some(16);
        local.review = Some(text.to_owned());
        service
            .push(&credentials, &id, remote.as_ref(), &local)
            .expect("push the review");
        let xml = signed_get(
            &http,
            &credentials,
            &format!(
                "/review/list/{user_id}.xml?v=2&shelf=all&sort=date_updated&order=d&per_page=1"
            ),
        );
        let now = the_book(&service, &credentials, &id).expect("on a shelf");
        println!("sent    {text:?}");
        println!("raw     {:?}", raw_body(&xml));
        println!("read    {:?}", now.state.review);
        println!(
            "same_review {}",
            ryn_api::same_review(Some(text), now.state.review.as_deref())
        );
        remote = Some(now);
    }
    print_counts(&service, &credentials, "with the book on \"read\"");
    let now = remote.expect("the book");
    let mut on_shelf = now.state.clone();
    on_shelf.shelves.push(CHECK_SHELF.to_owned());
    service
        .push(&credentials, &id, Some(&now), &on_shelf)
        .expect("put the book on the shelf");
    print_counts(
        &service,
        &credentials,
        &format!("with the book on {CHECK_SHELF}"),
    );
    let now = the_book(&service, &credentials, &id).expect("on a shelf");
    let mut off_shelf = now.state.clone();
    off_shelf.shelves.retain(|s| s != CHECK_SHELF);
    off_shelf.review = None;
    service
        .push(&credentials, &id, Some(&now), &off_shelf)
        .expect("take the book off the shelf and clear the review");
    print_counts(
        &service,
        &credentials,
        &format!("with the book off {CHECK_SHELF}"),
    );
    let back = the_book(&service, &credentials, &id).expect("on a shelf");
    print_book(&back);
}
