#[path = "../support/mod.rs"]
mod support;

use std::path::Path;
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{
    BookId, ErrorKind, ReadingStatus, ServiceDirection, ServiceField, ServiceLeftReason,
};
use ryn_http::{Method, Response};
use ryn_store::StepClock;
use support::{Env, START};

const GR: &str = "https://www.goodreads.com";

/// The seconds from `START` (2027-01-15) to 2031-02-27, after the remote changes of 2031 of
/// these tests: a time of the service after now is no change.
const LATER: i64 = 130_000_000;

fn review(
    id: u64,
    book: u64,
    isbn: &str,
    shelves: &[&str],
    rating: u8,
    body: &str,
    updated: &str,
) -> String {
    let shelves: String = shelves
        .iter()
        .map(|s| {
            format!(r#"<shelf name="{s}" id="1" review_shelf_id="" sortable="false"></shelf>"#)
        })
        .collect();
    format!(
        "<review><id>{id}</id><book><id type=\"integer\">{book}</id><isbn13>{isbn}</isbn13><title>T</title>\
         <authors><author><id>1</id><name>A</name></author></authors></book><rating>{rating}</rating>\
         <shelves>{shelves}</shelves><started_at></started_at><read_at></read_at>\
         <date_added>{updated}</date_added><date_updated>{updated}</date_updated><body>{body}</body></review>"
    )
}

fn review_list(reviews: &[String]) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><GoodreadsResponse><reviews start=\"1\" end=\"{n}\" total=\"{n}\">{}</reviews></GoodreadsResponse>",
        reviews.concat(),
        n = reviews.len()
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
        Response::ok(r#"<?xml version="1.0"?><GoodreadsResponse><user id="4242"><name>R</name></user></GoodreadsResponse>"#),
    );
    http.on(
        Method::Get,
        &format!("{GR}/review/list/4242.xml"),
        Response::ok(review_list(&[
            review(
                501,
                234225,
                "9780441013593",
                &["read"],
                4,
                "Remote review",
                "Mon Jan 01 10:00:00 +0000 2024",
            ),
            review(
                507,
                50202953,
                "9781635575637",
                &["next-up"],
                5,
                "",
                "Mon Jan 01 10:00:00 +0000 2024",
            ),
        ])),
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

fn connect(env: &Env) {
    let start = env.core.begin_connect("goodreads").unwrap();
    assert!(
        start
            .url
            .starts_with("https://www.goodreads.com/oauth/authorize")
    );
    assert!(start.url.contains("oauth_token=req-token"));
    env.core.finish_connect("goodreads").unwrap();
}

fn writes(env: &Env) -> usize {
    env.http
        .requests()
        .iter()
        .filter(|r| matches!(r.method, Method::Post | Method::Put) && !r.url.contains("/oauth/"))
        .count()
}

fn files_contain(dir: &Path, needle: &str) -> bool {
    let mut stack = vec![dir.to_owned()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else {
            continue;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if String::from_utf8_lossy(&std::fs::read(&path).unwrap()).contains(needle) {
                return true;
            }
        }
    }
    false
}

#[test]
fn connecting_stores_the_token_in_the_keychain_only() {
    let env = Env::new();
    let lib = env.imported();
    fake_goodreads(&env);
    let services = env.core.services().unwrap();
    assert_eq!(services.len(), 1);
    assert_eq!(services[0].name, "Goodreads");
    assert!(!services[0].connected);
    assert!(env.core.finish_connect("goodreads").is_err());
    connect(&env);
    assert!(env.core.services().unwrap()[0].connected);
    let stored = ryn_core::SecretStore::get(env.secrets.as_ref(), "goodreads.credentials")
        .unwrap()
        .unwrap();
    assert!(stored.contains("user-token"));
    sync_all(&env.core, &lib, "goodreads").unwrap();
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    assert!(!files_contain(&data, "user-secret"));
    assert!(!files_contain(&env.paths.app_support, "user-secret"));
    assert!(!files_contain(&env.paths.cache_root, "user-secret"));
}

#[test]
fn sync_without_an_account_is_refused() {
    let env = Env::new();
    let lib = env.imported();
    let error = sync_all(&env.core, &lib, "goodreads").unwrap_err();
    assert_eq!(error.kind, ErrorKind::NotConnected);
    assert!(env.http.requests().is_empty());
    assert!(sync_all(&env.core, &lib, "storygraph").is_err());
}

#[test]
fn first_sync_pushes_local_data_and_fills_gaps_from_goodreads() {
    let env = Env::new();
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    let report = sync_all(&env.core, &lib, "goodreads").unwrap();
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert!(report.pushed.contains(&BookId(1)));
    assert_eq!(report.pulled, [BookId(7)]);

    let dune = env.core.book(&lib, BookId(1)).unwrap();
    assert_eq!(dune.row.rating, Some(20));
    assert_eq!(dune.review.as_deref(), Some("A classic."));
    let put = env.http.requests_to(Method::Put, "/review/501.xml");
    assert_eq!(put.len(), 1);
    let fields = put[0].form_fields();
    assert!(
        fields.contains(&("review[rating]".to_owned(), "5".to_owned())),
        "{fields:?}"
    );
    assert!(
        fields.contains(&("review[review]".to_owned(), "A classic.".to_owned())),
        "{fields:?}"
    );
    let shelved: Vec<String> = env
        .http
        .requests_to(Method::Post, "/shelf/add_to_shelf.xml")
        .iter()
        .flat_map(|r| r.form_fields())
        .filter(|(k, _)| k == "name")
        .map(|(_, v)| v)
        .collect();
    assert!(shelved.contains(&"favorites".to_owned()));
    assert!(shelved.contains(&"owned".to_owned()));

    let piranesi = env.core.book(&lib, BookId(7)).unwrap();
    assert_eq!(piranesi.row.rating, Some(20));
    assert_eq!(piranesi.row.status, Some(ReadingStatus::NextUp));
}

#[test]
fn each_sync_is_recorded_with_its_date() {
    let env = Env::new();
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    assert_eq!(env.core.services().unwrap()[0].last_synced, None);
    let report = sync_all(&env.core, &lib, "goodreads").unwrap();
    let last = env.core.services().unwrap()[0].last_synced;
    assert!(last.is_some());
    let recent = env.core.recent_syncs(&lib, 5).unwrap();
    assert_eq!(recent.len(), 1);
    assert_eq!(recent[0].title(), "Readwyn ⇄ Goodreads");
    assert_eq!(recent[0].peer, "service:goodreads");
    assert_eq!(recent[0].at, last.unwrap());
    let mut books = report.pushed.clone();
    books.extend(report.pulled.iter().copied());
    books.sort();
    books.dedup();
    assert_eq!(recent[0].changes, books.len() as u32);
    env.core.disconnect_service("goodreads").unwrap();
    let services = env.core.services().unwrap();
    assert!(!services[0].connected);
    assert_eq!(services[0].last_synced, last);
}

#[test]
fn later_syncs_send_only_new_local_changes() {
    let env = Env::new();
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    sync_all(&env.core, &lib, "goodreads").unwrap();
    goodreads_took_all(&env, &lib);
    let after_first = writes(&env);
    let report = sync_all(&env.core, &lib, "goodreads").unwrap();
    assert!(report.pushed.is_empty(), "{:?}", report.pushed);
    assert!(report.pulled.is_empty(), "{:?}", report.pulled);
    assert_eq!(writes(&env), after_first);

    env.core
        .set_status(&lib, BookId(7), Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    env.core.record_progress(&lib, BookId(7), 30.0).unwrap();
    let report = sync_all(&env.core, &lib, "goodreads").unwrap();
    assert_eq!(report.pushed, [BookId(7)]);
    // The sync never sends progress.
    assert!(
        env.http
            .requests_to(Method::Post, "/user_status.xml")
            .is_empty()
    );
}

#[test]
fn a_newer_goodreads_change_is_pulled() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    sync_all(&env.core, &lib, "goodreads").unwrap();
    // The next sync runs after the change of 2031: a change after now is no change.
    clock.advance(LATER);
    // On Goodreads, the owner moves Piranesi to "read" with a review, after the sync.
    env.http.on(
        Method::Get,
        &format!("{GR}/review/list/4242.xml"),
        Response::ok(review_list(&[
            review(
                501,
                234225,
                "9780441013593",
                &["read", "favorites", "owned"],
                5,
                "A classic.",
                "Mon Jan 01 10:00:00 +0000 2024",
            ),
            review(
                507,
                50202953,
                "9781635575637",
                &["read", "favorites"],
                5,
                "Wonderful",
                "Sat Jan 04 10:00:00 +0000 2031",
            ),
        ])),
    );
    let report = sync_all(&env.core, &lib, "goodreads").unwrap();
    assert_eq!(report.pulled, [BookId(7)]);
    let piranesi = env.core.book(&lib, BookId(7)).unwrap();
    assert_eq!(piranesi.row.status, Some(ReadingStatus::Read));
    assert_eq!(piranesi.review.as_deref(), Some("Wonderful"));
}

#[test]
fn the_review_date_and_the_spoiler_flag_follow_goodreads() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    sync_all(&env.core, &lib, "goodreads").unwrap();
    let dune = env.core.book(&lib, BookId(1)).unwrap();
    assert_eq!(dune.service_reviews.len(), 1);
    assert_eq!(dune.service_reviews[0].name, "Goodreads");
    assert!(dune.service_reviews[0].updated.0 >= support::START);
    assert!(
        env.core
            .book(&lib, BookId(7))
            .unwrap()
            .service_reviews
            .is_empty()
    );

    // On Goodreads, the owner reviews Piranesi with spoilers, after the sync. The next sync
    // runs after that change of 2031: a change after now is no change.
    clock.advance(LATER);
    env.http.on(
        Method::Get,
        &format!("{GR}/review/list/4242.xml"),
        Response::ok(review_list(&[
            review(
                501,
                234225,
                "9780441013593",
                &["read", "favorites", "owned"],
                5,
                "A classic.",
                "Mon Jan 01 10:00:00 +0000 2024",
            ),
            review(
                507,
                50202953,
                "9781635575637",
                &["read", "favorites"],
                5,
                "The house is the world.",
                "Sat Jan 04 10:00:00 +0000 2031",
            )
            .replace("<body>", "<spoiler_flag>true</spoiler_flag><body>"),
        ])),
    );
    sync_all(&env.core, &lib, "goodreads").unwrap();
    let piranesi = env.core.book(&lib, BookId(7)).unwrap();
    assert!(piranesi.review_spoilers);
    assert_eq!(
        piranesi.service_reviews[0].updated,
        ryn_api::Timestamp::parse_rfc3339("2031-01-04T10:00:00Z").unwrap()
    );

    env.core.set_review_spoilers(&lib, BookId(1), true).unwrap();
    sync_all(&env.core, &lib, "goodreads").unwrap();
    let flagged = env
        .http
        .requests_to(Method::Put, "/review/501.xml")
        .into_iter()
        .any(|r| {
            r.form_fields()
                .contains(&("review[spoiler_flag]".to_owned(), "1".to_owned()))
        });
    assert!(flagged);
}

#[test]
fn a_placeholder_developer_key_sends_nothing() {
    let env = Env::new();
    let core = ryn_core::Core::new(
        env.paths.clone(),
        ryn_core::Services {
            clock: std::sync::Arc::new(ryn_store::SystemClock),
            secrets: env.secrets.clone(),
            http: env.http.clone(),
            metadata_sources: Vec::new(),
            sync_services: ryn_core::default_sync_services(
                env.http.clone(),
                ryn_sync::DeveloperKey::placeholder(),
            ),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: std::sync::Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap();
    let error = core.begin_connect("goodreads").unwrap_err();
    // The words name the service and tell the user where to add the key.
    assert_eq!(
        error.message,
        "Add a developer key for Goodreads in Settings › Reading services first."
    );
    assert!(env.http.requests().is_empty());
}

fn saved_key() -> ryn_api::ServiceKey {
    ryn_api::ServiceKey {
        key: " saved-key ".to_owned(),
        secret: "saved-secret\n".to_owned(),
    }
}

fn consumer_keys(env: &Env) -> Vec<String> {
    env.http
        .requests()
        .iter()
        .filter_map(|r| {
            let header = r.header_value("Authorization")?;
            let start = header.find("oauth_consumer_key=\"")? + "oauth_consumer_key=\"".len();
            let rest = &header[start..];
            Some(rest[..rest.find('"')?].to_owned())
        })
        .collect()
}

/// A key that the user saves is checked with Goodreads, kept in the secret store only, used
/// for each later request, and loaded again at the next start.
#[test]
fn a_saved_developer_key_is_checked_kept_in_the_secret_store_and_used() {
    let mut env = Env::new();
    fake_goodreads(&env);
    let info = |env: &Env| env.core.services().unwrap()[0].developer_key;
    assert_eq!(info(&env), ryn_api::DeveloperKeyState::Configured);

    env.core.set_service_key("goodreads", &saved_key()).unwrap();
    assert_eq!(info(&env), ryn_api::DeveloperKeyState::Saved);
    // The check: one request token, signed with the saved key, without its spaces.
    assert_eq!(consumer_keys(&env), ["saved-key"]);
    let stored = ryn_core::SecretStore::get(env.secrets.as_ref(), "goodreads.developer-key")
        .unwrap()
        .unwrap();
    assert!(stored.contains("saved-secret"), "{stored}");
    assert!(!files_contain(&env.paths.app_support, "saved-secret"));

    env.restart();
    assert_eq!(info(&env), ryn_api::DeveloperKeyState::Saved);
    connect(&env);
    assert!(consumer_keys(&env).iter().all(|k| k == "saved-key"));
}

/// Goodreads refuses a wrong key with 401: the app keeps nothing, and the key in use stays.
#[test]
fn a_refused_developer_key_is_not_kept() {
    let env = Env::new();
    fake_goodreads(&env);
    env.http.on(
        Method::Get,
        &format!("{GR}/oauth/request_token"),
        Response::new(401, "Invalid OAuth Request"),
    );
    let error = env
        .core
        .set_service_key("goodreads", &saved_key())
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert_eq!(
        error.message,
        ryn_text::text!("core-service-key-refused", service = "Goodreads")
    );
    assert_eq!(
        env.core.services().unwrap()[0].developer_key,
        ryn_api::DeveloperKeyState::Configured
    );
    assert!(
        ryn_core::SecretStore::get(env.secrets.as_ref(), "goodreads.developer-key")
            .unwrap()
            .is_none()
    );
}

/// A blank key or secret is refused before any request.
#[test]
fn a_blank_developer_key_is_refused_without_a_request() {
    let env = Env::new();
    for (key, secret) in [("", "s"), ("k", " "), ("PLACEHOLDER-DEVELOPER-KEY", "s")] {
        let key = ryn_api::ServiceKey {
            key: key.to_owned(),
            secret: secret.to_owned(),
        };
        let error = env.core.set_service_key("goodreads", &key).unwrap_err();
        assert_eq!(error.kind, ErrorKind::Invalid);
    }
    assert!(env.http.requests().is_empty());
}

/// The tokens of an account belong to the key that connected it: a new key disconnects the
/// account, and the same key again keeps it.
#[test]
fn another_developer_key_disconnects_the_account_and_the_same_key_keeps_it() {
    let env = Env::new();
    fake_goodreads(&env);
    env.core.set_service_key("goodreads", &saved_key()).unwrap();
    connect(&env);
    env.core.set_service_key("goodreads", &saved_key()).unwrap();
    assert!(env.core.services().unwrap()[0].connected, "the same key");

    let other = ryn_api::ServiceKey {
        key: "other-key".to_owned(),
        secret: "other-secret".to_owned(),
    };
    env.core.set_service_key("goodreads", &other).unwrap();
    assert!(!env.core.services().unwrap()[0].connected, "another key");
    assert!(
        ryn_core::SecretStore::get(env.secrets.as_ref(), "goodreads.credentials")
            .unwrap()
            .is_none()
    );
}

/// The removal of the saved key returns to the key of `config.json` and disconnects the
/// account of the saved key.
#[test]
fn removing_the_saved_developer_key_returns_to_the_configured_key() {
    let mut env = Env::new();
    fake_goodreads(&env);
    env.core.set_service_key("goodreads", &saved_key()).unwrap();
    connect(&env);
    env.core.remove_service_key("goodreads").unwrap();
    let info = env.core.services().unwrap();
    assert_eq!(
        info[0].developer_key,
        ryn_api::DeveloperKeyState::Configured
    );
    assert!(!info[0].connected);
    env.restart();
    assert_eq!(
        env.core.services().unwrap()[0].developer_key,
        ryn_api::DeveloperKeyState::Configured
    );
    // A removal without a saved key changes nothing.
    connect(&env);
    env.core.remove_service_key("goodreads").unwrap();
    assert!(env.core.services().unwrap()[0].connected);
}

/// Without a key, Connect asks for one in Settings, and sends nothing.
#[test]
fn without_a_developer_key_connect_asks_for_one() {
    let env = Env::new();
    let core = ryn_core::Core::new(
        env.paths.clone(),
        ryn_core::Services {
            clock: std::sync::Arc::new(ryn_store::SystemClock),
            secrets: env.secrets.clone(),
            http: env.http.clone(),
            metadata_sources: Vec::new(),
            sync_services: ryn_core::default_sync_services(
                env.http.clone(),
                ryn_sync::DeveloperKey::placeholder(),
            ),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: std::sync::Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap();
    assert_eq!(
        core.services().unwrap()[0].developer_key,
        ryn_api::DeveloperKeyState::Missing
    );
    let error = core.begin_connect("goodreads").unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert_eq!(
        error.message,
        ryn_text::text!("core-service-needs-key", service = "Goodreads")
    );
    assert!(env.http.requests().is_empty());
}

/// The live check of the whole sync of the core with Goodreads
/// (`docs/information/conversion.md`, "Keys and tokens"): the standard calibre library, a
/// developer key that the user saves, and the account of step 2 of
/// `crates/ryn-sync/tests/goodreads_live.rs`. The first sync pushes the six books with an
/// identifier of Goodreads to the account; the second sync must send and take nothing. The
/// test changes the account: use an account for tests. It sends requests at the pace of the
/// app, so it takes about a minute.
#[test]
#[ignore = "on request, a live service: sends requests to Goodreads and puts books on the shelves of the account"]
fn live_sync_of_the_standard_library_then_nothing_to_send() {
    let read = |name: &str| {
        let path = std::env::var(name).unwrap_or_else(|_| panic!("set {name}"));
        std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{path}: {e}"))
            .trim()
            .to_owned()
    };
    let dir = tempfile::tempdir().unwrap();
    let paths = ryn_core::config::Paths::for_home(&dir.path().join("home"));
    let http: Arc<dyn ryn_http::HttpClient> = Arc::new(ryn_http::Paced::new(
        Arc::new(ryn_http::UreqClient::default()),
        ryn_sync::GOODREADS_PACE,
    ));
    let secrets = Arc::new(ryn_core::MemorySecrets::default());
    let core = ryn_core::Core::new(
        paths.clone(),
        ryn_core::Services {
            clock: Arc::new(ryn_store::SystemClock),
            secrets: secrets.clone(),
            http: http.clone(),
            metadata_sources: Vec::new(),
            sync_services: ryn_core::default_sync_services(
                http,
                ryn_sync::DeveloperKey::placeholder(),
            ),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap();
    let info = |core: &ryn_core::Core| core.services().unwrap()[0].clone();
    assert_eq!(
        info(&core).developer_key,
        ryn_api::DeveloperKeyState::Missing
    );

    // A wrong secret: Goodreads refuses it, and the app keeps nothing.
    let key = read("RYN_GOODREADS_KEY_FILE");
    let wrong = ryn_api::ServiceKey {
        key: key.clone(),
        secret: "not-the-secret".to_owned(),
    };
    let refused = core.set_service_key("goodreads", &wrong).unwrap_err();
    println!("a wrong secret: {refused:?}");
    assert_eq!(
        info(&core).developer_key,
        ryn_api::DeveloperKeyState::Missing
    );

    let right = ryn_api::ServiceKey {
        key,
        secret: read("RYN_GOODREADS_SECRET_FILE"),
    };
    core.set_service_key("goodreads", &right).unwrap();
    assert_eq!(info(&core).developer_key, ryn_api::DeveloperKeyState::Saved);

    // The account of the live check of `ryn-sync`: its token pair, two lines.
    let live = std::env::var("RYN_GOODREADS_LIVE_DIR").expect("set RYN_GOODREADS_LIVE_DIR");
    let pair = std::fs::read_to_string(Path::new(&live).join("credentials")).unwrap();
    let mut lines = pair.lines();
    let credentials = ryn_sync::Credentials {
        token: lines.next().unwrap().to_owned(),
        secret: lines.next().unwrap().to_owned(),
    };
    ryn_core::SecretStore::set(
        secrets.as_ref(),
        "goodreads.credentials",
        &serde_json::to_string(&credentials).unwrap(),
    )
    .unwrap();
    assert!(info(&core).connected);

    let root = paths.home.join("Calibre Library");
    ryn_fixtures::calibre::write_standard_library(&root);
    let lib = core.import_calibre(None).unwrap().library.id;
    let first = sync_all(&core, &lib, "goodreads").unwrap();
    println!("the first sync: {first:?}");
    assert!(first.errors.is_empty(), "{:?}", first.errors);
    let review = core.preview_service_sync(&lib, "goodreads").unwrap();
    assert!(
        review.changes.is_empty(),
        "the second review has changes: {review:?}"
    );
    let second = core.sync_service(&lib, "goodreads", &[]).unwrap();
    println!("the second sync: {second:?}");
    assert!(second.errors.is_empty(), "{:?}", second.errors);
    assert!(
        second.pushed.is_empty() && second.pulled.is_empty(),
        "the second sync changed books: {second:?}"
    );
}

/// Two ISBNs of two editions of Piranesi on Goodreads, of one work: A (on a shelf in the live
/// check of the work) and B (in the library).
const LIVE_EDITION_A_ISBN: &str = "9781526622426";
const LIVE_EDITION_B_ISBN: &str = "9781635575637";

/// The live check of the work of a book: a shelf of the account has edition A of Piranesi,
/// and Piranesi in the library has no Goodreads ID and the ISBN of edition B. The review
/// must link Piranesi to the edition of the work on the shelf, and plan no "Add" of edition
/// B. The test puts edition A on "to-read" if no shelf has an edition of the work, and
/// Goodreads keeps it there (a removal from an exclusive shelf does nothing): use an
/// account for tests. It sends no change of the review. It needs the three variables of the
/// check above.
#[test]
#[ignore = "on request, a live service: sends requests to Goodreads and can put a book on the shelf to-read of the account"]
fn live_review_links_a_book_to_the_edition_of_its_work_on_a_shelf() {
    let read = |name: &str| {
        let path = std::env::var(name).unwrap_or_else(|_| panic!("set {name}"));
        std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{path}: {e}"))
            .trim()
            .to_owned()
    };
    let key = ryn_sync::DeveloperKey {
        key: read("RYN_GOODREADS_KEY_FILE"),
        secret: read("RYN_GOODREADS_SECRET_FILE"),
    };
    let live = std::env::var("RYN_GOODREADS_LIVE_DIR").expect("set RYN_GOODREADS_LIVE_DIR");
    let pair = std::fs::read_to_string(Path::new(&live).join("credentials")).unwrap();
    let mut lines = pair.lines();
    let credentials = ryn_sync::Credentials {
        token: lines.next().unwrap().to_owned(),
        secret: lines.next().unwrap().to_owned(),
    };
    let http: Arc<dyn ryn_http::HttpClient> = Arc::new(ryn_http::Paced::new(
        Arc::new(ryn_http::UreqClient::default()),
        ryn_sync::GOODREADS_PACE,
    ));

    // The editions and their work, and the shelves of the account.
    use ryn_sync::SyncService;
    let service = ryn_sync::GoodreadsService::new(http.clone(), key.clone());
    let find = |isbn: &str| {
        service
            .find_remote_id(&credentials, isbn)
            .unwrap()
            .unwrap_or_else(|| panic!("Goodreads does not know {isbn}"))
    };
    let (edition_a, edition_b) = (find(LIVE_EDITION_A_ISBN), find(LIVE_EDITION_B_ISBN));
    assert_ne!(edition_a, edition_b);
    let works = service
        .work_ids(&credentials, &[edition_a.clone(), edition_b.clone()])
        .unwrap();
    println!("edition A {edition_a}, edition B {edition_b}, works {works:?}");
    let work = works
        .get(&edition_a)
        .expect("the work of edition A")
        .clone();
    assert_eq!(works.get(&edition_b), Some(&work));
    let shelved = service.fetch_library(&credentials).unwrap();
    assert!(
        shelved.iter().all(|b| b.remote_id != edition_b),
        "edition B is on a shelf of the account: remove it on goodreads.com first"
    );
    let named = shelved.iter().filter(|b| b.work_id.is_some()).count();
    println!(
        "the shelves name the work of {named} of {} books",
        shelved.len()
    );
    let on_a_shelf = |books: &[ryn_sync::RemoteBook]| {
        let unnamed: Vec<String> = books
            .iter()
            .filter(|b| b.work_id.is_none())
            .map(|b| b.remote_id.clone())
            .collect();
        let asked = service.work_ids(&credentials, &unnamed).unwrap();
        books
            .iter()
            .filter(|b| b.work_id.as_ref().or_else(|| asked.get(&b.remote_id)) == Some(&work))
            .map(|b| b.remote_id.clone())
            .collect::<Vec<_>>()
    };
    let mut same_work = on_a_shelf(&shelved);
    if same_work.is_empty() {
        let to_read = ryn_sync::BookState {
            status: Some(ReadingStatus::ToRead),
            ..ryn_sync::BookState::default()
        };
        service
            .push(&credentials, &edition_a, None, &to_read)
            .unwrap();
        println!("put edition A {edition_a} on to-read");
        same_work = vec![edition_a.clone()];
    }
    println!("the editions of the work on a shelf: {same_work:?}");

    // The library: Piranesi without a Goodreads ID, with the ISBN of edition B.
    let dir = tempfile::tempdir().unwrap();
    let paths = ryn_core::config::Paths::for_home(&dir.path().join("home"));
    let secrets = Arc::new(ryn_core::MemorySecrets::default());
    let core = ryn_core::Core::new(
        paths.clone(),
        ryn_core::Services {
            clock: Arc::new(ryn_store::SystemClock),
            secrets: secrets.clone(),
            http: http.clone(),
            metadata_sources: Vec::new(),
            sync_services: ryn_core::default_sync_services(http, key),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap();
    ryn_core::SecretStore::set(
        secrets.as_ref(),
        "goodreads.credentials",
        &serde_json::to_string(&credentials).unwrap(),
    )
    .unwrap();
    let root = paths.home.join("Calibre Library");
    ryn_fixtures::calibre::write_standard_library(&root);
    let lib = core.import_calibre(None).unwrap().library.id;
    let edit = ryn_api::BookEdit {
        identifiers: [
            ("goodreads".to_owned(), None),
            ("isbn".to_owned(), Some(LIVE_EDITION_B_ISBN.to_owned())),
        ]
        .into(),
        ..ryn_api::BookEdit::default()
    };
    core.edit_details(&lib, BookId(7), &edit).unwrap();

    let review = core.preview_service_sync(&lib, "goodreads").unwrap();
    assert!(review.left_out.is_empty(), "{:?}", review.left_out);
    let piranesi = review
        .changes
        .iter()
        .find(|c| c.book == BookId(7))
        .expect("Piranesi has changes: its shelves");
    println!("the change of Piranesi: {piranesi:?}");
    assert!(
        same_work.contains(&piranesi.remote_id),
        "Piranesi links to {}, not to an edition of the work on a shelf",
        piranesi.remote_id
    );
    assert!(
        piranesi
            .to_service
            .as_ref()
            .is_none_or(|t| t.before.is_some())
    );
    assert!(review.changes.iter().all(|c| c.remote_id != edition_b));
}

#[test]
fn a_review_reads_the_shelves_and_sends_and_writes_nothing() {
    let env = Env::new();
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    let before = writes(&env);
    let preview = env.core.preview_service_sync(&lib, "goodreads").unwrap();
    assert_eq!(writes(&env), before);
    let dune = preview
        .changes
        .iter()
        .find(|c| c.book == BookId(1))
        .expect("Dune goes to Goodreads");
    assert_eq!(dune.to_service.as_ref().unwrap().after.rating, Some(20));
    let piranesi = preview
        .changes
        .iter()
        .find(|c| c.book == BookId(7))
        .expect("Piranesi comes from Goodreads");
    assert!(piranesi.from_service.is_some());
    // The review keeps nothing: no sync, no time of a sync, no change of a book.
    assert!(env.core.recent_syncs(&lib, 5).unwrap().is_empty());
    assert_eq!(env.core.services().unwrap()[0].last_synced, None);
    assert_ne!(env.core.book(&lib, BookId(7)).unwrap().row.rating, Some(20));
}

#[test]
fn a_sync_sends_and_takes_only_the_ticked_books() {
    let env = Env::new();
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    let preview = env.core.preview_service_sync(&lib, "goodreads").unwrap();
    let ticked: Vec<_> = preview
        .changes
        .iter()
        .filter(|c| c.book == BookId(1))
        .filter_map(ryn_api::ServiceChange::picked)
        .collect();
    let report = env.core.sync_service(&lib, "goodreads", &ticked).unwrap();
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert_eq!(report.pushed, [BookId(1)]);
    assert!(report.pulled.is_empty(), "{:?}", report.pulled);
    assert!(report.left_out.is_empty(), "{:?}", report.left_out);
    assert_eq!(report.unticked as usize, preview.changes.len() - 1);
    assert_eq!(
        env.http.requests_to(Method::Put, "/review/501.xml").len(),
        1
    );
    // Goodreads has the new Dune.
    env.http.on(
        Method::Get,
        &format!("{GR}/review/list/4242.xml"),
        Response::ok(review_list(&[
            as_in_library(&env, &lib, BookId(1), 501, 234225, "9780441013593"),
            review(
                507,
                50202953,
                "9781635575637",
                &["next-up"],
                5,
                "",
                "Mon Jan 01 10:00:00 +0000 2024",
            ),
        ])),
    );
    // Piranesi, not ticked, keeps its state, and the next review shows it again.
    assert_ne!(env.core.book(&lib, BookId(7)).unwrap().row.rating, Some(20));
    let again = env.core.preview_service_sync(&lib, "goodreads").unwrap();
    assert!(again.changes.iter().any(|c| c.book == BookId(7)));
    assert!(!again.changes.iter().any(|c| c.book == BookId(1)));
}

#[test]
fn a_ticked_change_that_changed_after_the_review_stays_out_and_the_others_go() {
    let env = Env::new();
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    let preview = env.core.preview_service_sync(&lib, "goodreads").unwrap();
    let dune = preview
        .changes
        .iter()
        .find(|c| c.book == BookId(1))
        .unwrap();
    assert_eq!(dune.to_service.as_ref().unwrap().after.rating, Some(20));
    // After the review, the rating of Dune changes in the library.
    env.core.set_rating(&lib, BookId(1), Some(12)).unwrap();
    let report = env
        .core
        .sync_service(&lib, "goodreads", &preview.picked())
        .unwrap();
    assert_eq!(report.changed_after_review(), 1);
    let left = &report.left_out[0];
    assert_eq!(left.reason, ServiceLeftReason::Changed);
    assert_eq!(
        left.change.fields(ServiceDirection::ToService),
        [ServiceField::Rating]
    );
    // The review of Dune went, without the rating.
    let put = env.http.requests_to(Method::Put, "/review/501.xml");
    assert_eq!(put.len(), 1);
    let fields = put[0].form_fields();
    assert!(
        fields.iter().any(|(k, _)| k == "review[review]"),
        "{fields:?}"
    );
    assert!(
        !fields.iter().any(|(k, _)| k == "review[rating]"),
        "{fields:?}"
    );
    // The other ticked books sync.
    assert_eq!(report.pulled, [BookId(7)]);
    // The next review shows the new rating.
    let again = env.core.preview_service_sync(&lib, "goodreads").unwrap();
    let dune = again.changes.iter().find(|c| c.book == BookId(1)).unwrap();
    // The fake keeps its list: the fields that went stand in both directions, and only the
    // rating goes to Goodreads with a tick.
    let picked = dune.picked().unwrap();
    assert_eq!(
        picked.fields(ServiceDirection::ToService),
        [ServiceField::Rating]
    );
    assert_eq!(picked.to_service.as_ref().unwrap().after.rating, Some(12));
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

/// The review list of the fake with Dune as the library has it, and Piranesi on `shelves`
/// with 5 stars.
fn piranesi_on(env: &Env, lib: &ryn_api::LibraryId, shelves: &[&str]) {
    env.http.on(
        Method::Get,
        &format!("{GR}/review/list/4242.xml"),
        Response::ok(review_list(&[
            as_in_library(env, lib, BookId(1), 501, 234225, "9780441013593"),
            review(
                507,
                50202953,
                "9781635575637",
                shelves,
                5,
                "",
                "Mon Jan 01 10:00:00 +0000 2024",
            ),
        ])),
    );
}

fn progress_posts(env: &Env) -> Vec<Vec<(String, String)>> {
    env.http
        .requests_to(Method::Post, "/user_status.xml")
        .iter()
        .map(|r| r.form_fields())
        .collect()
}

#[test]
fn a_shelf_goes_alone_and_the_progress_waits_for_its_own_action() {
    let env = Env::new();
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    sync_all(&env.core, &lib, "goodreads").unwrap();
    goodreads_took_all(&env, &lib);
    // Piranesi is on currently-reading in the library and on Goodreads.
    env.core
        .set_status(&lib, BookId(7), Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    sync_all(&env.core, &lib, "goodreads").unwrap();
    piranesi_on(&env, &lib, &["currently-reading", "favorites"]);
    let preview = env.core.preview_service_sync(&lib, "goodreads").unwrap();
    assert!(
        !preview.changes.iter().any(|c| c.book == BookId(7)),
        "{:?}",
        preview.changes
    );

    // The book gets the shelf "owned", a rating, and a new progress in Readwyn.
    env.core.set_shelf(&lib, BookId(7), "owned", true).unwrap();
    env.core.set_rating(&lib, BookId(7), Some(16)).unwrap();
    env.core.record_progress(&lib, BookId(7), 43.0).unwrap();
    let preview = env.core.preview_service_sync(&lib, "goodreads").unwrap();
    let piranesi = preview
        .changes
        .iter()
        .find(|c| c.book == BookId(7))
        .unwrap();
    let owned = ServiceField::Shelf("owned".to_owned());
    assert_eq!(
        piranesi.fields(ServiceDirection::ToService),
        [owned.clone(), ServiceField::Rating]
    );
    assert!(piranesi.links.is_empty());
    let note = preview
        .progress
        .iter()
        .find(|p| p.book == BookId(7))
        .unwrap();
    assert_eq!(note.percent, 43);
    assert_eq!(note.last_sent, None);

    let shelved_before = env
        .http
        .requests_to(Method::Post, "/shelf/add_to_shelf.xml")
        .len();
    // The user ticks only "owned".
    let ticked = piranesi.only(std::slice::from_ref(&owned), &[]).unwrap();
    let report = env.core.sync_service(&lib, "goodreads", &[ticked]).unwrap();
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert_eq!(report.pushed, [BookId(7)]);
    let shelved: Vec<Vec<(String, String)>> = env
        .http
        .requests_to(Method::Post, "/shelf/add_to_shelf.xml")
        .iter()
        .skip(shelved_before)
        .map(|r| r.form_fields())
        .filter(|f| f.contains(&("book_id".to_owned(), "50202953".to_owned())))
        .collect();
    assert_eq!(shelved.len(), 1, "{shelved:?}");
    assert!(shelved[0].contains(&("name".to_owned(), "owned".to_owned())));
    assert!(progress_posts(&env).is_empty());
    assert!(
        env.http
            .requests_to(Method::Put, "/review/507.xml")
            .is_empty(),
        "the rating stays back"
    );

    // Goodreads now has the shelf. The next review shows the rating, no shelf, and the
    // progress in its group.
    piranesi_on(&env, &lib, &["currently-reading", "favorites", "owned"]);
    let preview = env.core.preview_service_sync(&lib, "goodreads").unwrap();
    let piranesi = preview
        .changes
        .iter()
        .find(|c| c.book == BookId(7))
        .unwrap();
    assert_eq!(
        piranesi.fields(ServiceDirection::ToService),
        [ServiceField::Rating]
    );
    // The rating stands in the other direction too, without a tick.
    assert_eq!(
        piranesi.fields(ServiceDirection::FromService),
        [ServiceField::Rating]
    );
    assert!(
        !piranesi.is_picked(ServiceDirection::FromService, &ServiceField::Rating),
        "{piranesi:?}"
    );
    assert!(preview.progress.iter().any(|p| p.book == BookId(7)));

    // "Send progress to Goodreads".
    let detail = env.core.book(&lib, BookId(7)).unwrap();
    assert_eq!(detail.service_progress.len(), 1);
    assert!(detail.service_progress[0].currently_reading);
    assert_eq!(detail.service_progress[0].last_sent, None);
    let sent = env
        .core
        .send_service_progress(&lib, "goodreads", BookId(7))
        .unwrap();
    assert_eq!(sent.percent, 43);
    let posts = progress_posts(&env);
    assert_eq!(posts.len(), 1);
    assert!(posts[0].contains(&("user_status[book_id]".to_owned(), "50202953".to_owned())));
    assert!(posts[0].contains(&("user_status[percent]".to_owned(), "43".to_owned())));
    let detail = env.core.book(&lib, BookId(7)).unwrap();
    assert_eq!(detail.service_progress[0].last_sent, Some(sent));
    let preview = env.core.preview_service_sync(&lib, "goodreads").unwrap();
    assert!(!preview.progress.iter().any(|p| p.book == BookId(7)));
    // A sync after the progress sends no progress either.
    sync_all(&env.core, &lib, "goodreads").unwrap();
    assert_eq!(progress_posts(&env).len(), 1);
}

#[test]
fn a_book_off_currently_reading_on_the_service_sends_no_progress() {
    let env = Env::new();
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    sync_all(&env.core, &lib, "goodreads").unwrap();
    env.core.record_progress(&lib, BookId(1), 50.0).unwrap();
    let detail = env.core.book(&lib, BookId(1)).unwrap();
    assert!(!detail.service_progress.iter().any(|p| p.currently_reading));
    let error = env
        .core
        .send_service_progress(&lib, "goodreads", BookId(1))
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert!(progress_posts(&env).is_empty());
}

/// A date of the library as Goodreads writes it: "Mon Jan 03 00:00:00 +0000 2024". The
/// weekday is not read.
fn goodreads_date(at: ryn_api::Timestamp) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let date = at.date_string();
    let mut parts = date.split('-');
    let (year, month, day) = (
        parts.next().unwrap(),
        parts.next().unwrap().parse::<usize>().unwrap(),
        parts.next().unwrap(),
    );
    format!("Mon {} {day} 00:00:00 +0000 {year}", MONTHS[month - 1])
}

/// The review of `book` as Goodreads has it after a sync that sent all of the book: its
/// status and shelves, its rating, its review, and its date read.
fn as_in_library(
    env: &Env,
    lib: &ryn_api::LibraryId,
    book: BookId,
    id: u64,
    remote: u64,
    isbn: &str,
) -> String {
    let detail = env.core.book(lib, book).unwrap();
    let mut shelves: Vec<String> = detail
        .row
        .status
        .map(|s| s.as_str().to_owned())
        .into_iter()
        .collect();
    shelves.extend(detail.row.shelves.iter().cloned());
    let shelves: String = shelves
        .iter()
        .map(|s| {
            format!(r#"<shelf name="{s}" id="1" review_shelf_id="" sortable="false"></shelf>"#)
        })
        .collect();
    let read_at = detail
        .reads
        .iter()
        .rev()
        .find_map(|r| r.finished)
        .map(goodreads_date)
        .unwrap_or_default();
    format!(
        "<review><id>{id}</id><book><id type=\"integer\">{remote}</id><isbn13>{isbn}</isbn13><title>T</title>\
         <authors><author><id>1</id><name>A</name></author></authors></book><rating>{}</rating>\
         <precise_rating>{}</precise_rating>\
         <shelves>{shelves}</shelves><started_at></started_at><read_at>{read_at}</read_at>\
         <date_added>Mon Jan 01 10:00:00 +0000 2024</date_added>\
         <date_updated>Mon Jan 01 10:00:00 +0000 2024</date_updated><body>{}</body></review>",
        detail.row.rating.map_or(0, ryn_api::rating::whole_stars_up),
        detail
            .row
            .rating
            .map_or_else(|| "0.0".to_owned(), ryn_api::rating::stars_number),
        detail.review.as_deref().unwrap_or("")
    )
}

/// Goodreads after a sync that sent all of Dune and of Piranesi.
fn goodreads_took_all(env: &Env, lib: &ryn_api::LibraryId) {
    let list = review_list(&[
        as_in_library(env, lib, BookId(1), 501, 234225, "9780441013593"),
        as_in_library(env, lib, BookId(7), 507, 50202953, "9781635575637"),
    ]);
    env.http.on(
        Method::Get,
        &format!("{GR}/review/list/4242.xml"),
        Response::ok(list),
    );
}

/// The fake has only Piranesi, on the exclusive shelf `shelf` with the date read `read_at`
/// (`""`: none), and on its shelf of the library.
fn only_piranesi(env: &Env, shelf: &str, read_at: &str, updated: &str) {
    let piranesi = review(
        507,
        50202953,
        "9781635575637",
        &[shelf, "favorites"],
        0,
        "",
        updated,
    )
    .replacen("sortable=\"false\"", "exclusive=\"true\"", 1)
    .replace(
        "<read_at></read_at>",
        &format!("<read_at>{read_at}</read_at>"),
    );
    env.http.on(
        Method::Get,
        &format!("{GR}/review/list/4242.xml"),
        Response::ok(review_list(&[piranesi])),
    );
}

/// The fields of Piranesi that the next review ticks at the start, in `direction`.
fn picked_of_piranesi(
    env: &Env,
    lib: &ryn_api::LibraryId,
    direction: ServiceDirection,
) -> Vec<ServiceField> {
    let preview = env.core.preview_service_sync(lib, "goodreads").unwrap();
    preview
        .changes
        .iter()
        .find(|c| c.book == BookId(7))
        .and_then(|c| c.picked())
        .map(|c| c.fields(direction))
        .unwrap_or_default()
}

/// Each finish of Piranesi in the library, by the number of its read.
fn finishes_of_piranesi(env: &Env, lib: &ryn_api::LibraryId) -> Vec<Option<String>> {
    let reads = env.core.book(lib, BookId(7)).unwrap().reads;
    reads
        .iter()
        .map(|r| r.finished.map(|at| at.date_string()))
        .collect()
}

#[test]
fn a_date_read_of_a_book_that_is_not_read_stays_on_goodreads() {
    const UPDATED: &str = "Mon Jan 08 10:00:00 +0000 2024";
    let env = Env::new();
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    let date = "Wed Jan 03 00:00:00 +0000 2024";
    env.core.set_status(&lib, BookId(7), None).unwrap();
    only_piranesi(&env, "did-not-finish", date, UPDATED);
    let report = sync_all(&env.core, &lib, "goodreads").unwrap();
    let done = report.done.iter().find(|c| c.book == BookId(7)).unwrap();
    // The library has no place for the date, so the summary does not say that it came.
    assert_eq!(
        done.fields(ServiceDirection::FromService),
        [ServiceField::Status]
    );
    assert_eq!(
        env.core.book(&lib, BookId(7)).unwrap().row.status,
        Some(ReadingStatus::DidNotFinish)
    );

    assert_eq!(
        picked_of_piranesi(&env, &lib, ServiceDirection::ToService),
        []
    );
    sync_all(&env.core, &lib, "goodreads").unwrap();
    let cleared = env
        .http
        .requests_to(Method::Put, "/review/507.xml")
        .iter()
        .flat_map(|r| r.form_fields())
        .any(|(k, _)| k == "review[read_at]");
    assert!(!cleared, "the sync changed the date read on Goodreads");

    // The book goes onto "read" on Goodreads and keeps its date: now the date comes too.
    only_piranesi(&env, "read", date, "Tue Jan 09 10:00:00 +0000 2024");
    sync_all(&env.core, &lib, "goodreads").unwrap();
    assert!(finishes_of_piranesi(&env, &lib).contains(&Some("2024-01-03".to_owned())));
}

#[test]
fn a_read_book_without_a_date_read_on_goodreads_gets_a_finish_without_a_day() {
    let env = Env::new();
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    env.core.set_status(&lib, BookId(7), None).unwrap();
    only_piranesi(&env, "read", "", "Mon Jan 08 10:00:00 +0000 2024");
    sync_all(&env.core, &lib, "goodreads").unwrap();
    assert_eq!(
        env.core.book(&lib, BookId(7)).unwrap().row.status,
        Some(ReadingStatus::Read)
    );
    assert_eq!(finishes_of_piranesi(&env, &lib), [None]);
    assert_eq!(
        env.core.book(&lib, BookId(7)).unwrap().row.last_read,
        None,
        "no one knows the day of the read"
    );
    // Goodreads has no date, and the next sync sends none.
    assert_eq!(
        picked_of_piranesi(&env, &lib, ServiceDirection::ToService),
        []
    );
}

#[test]
fn an_import_of_a_read_book_without_a_date_read_leaves_its_last_read_empty() {
    let env = Env::new();
    let lib = env.imported();
    env.core.set_status(&lib, BookId(7), None).unwrap();
    let export = "Book Id,Title,Author,Additional Authors,ISBN,ISBN13,My Rating,Date Read,\
                  Bookshelves,Exclusive Shelf,My Review,Spoiler\n\
                  50202953,Piranesi,Susanna Clarke,,,,5.0,,,read,,\n";
    let preview = env.core.preview_goodreads_import(&lib, export).unwrap();
    let report = env
        .core
        .import_goodreads(&lib, export, &preview.changes)
        .unwrap();
    assert_eq!(report.pulled, [BookId(7)]);
    let book = env.core.book(&lib, BookId(7)).unwrap();
    assert_eq!(book.row.status, Some(ReadingStatus::Read));
    assert_eq!(book.row.last_read, None);
}

#[test]
fn a_book_without_a_goodreads_id_links_to_the_edition_of_its_work_on_a_shelf() {
    // The shelf "read" has edition A of Dune (234225) of the work 3634639. Dune in the
    // library has no Goodreads ID and the ISBN of edition B (999001), which is on no shelf.
    let env = Env::new();
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    let edit = ryn_api::BookEdit {
        identifiers: [
            ("goodreads".to_owned(), None),
            ("isbn".to_owned(), Some("9780593099322".to_owned())),
        ]
        .into(),
        ..ryn_api::BookEdit::default()
    };
    env.core.edit_details(&lib, BookId(1), &edit).unwrap();
    let edition_a = review(
        501,
        234225,
        "9780441013593",
        &["read"],
        4,
        "Remote review",
        "Mon Jan 01 10:00:00 +0000 2024",
    )
    .replace("</book>", "<work>  <id>3634639</id>\n</work></book>");
    env.http.on(
        Method::Get,
        &format!("{GR}/review/list/4242.xml"),
        Response::ok(review_list(&[edition_a])),
    );
    env.http.on(
        Method::Get,
        &format!("{GR}/book/isbn_to_id/9780593099322"),
        Response::ok("999001"),
    );
    env.http.on(
        Method::Get,
        &format!("{GR}/book/id_to_work_id/999001?"),
        Response::ok(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<GoodreadsResponse>\n  <work-ids>\n    \
             <item>3634639</item>\n</work-ids>\n</GoodreadsResponse>\n",
        ),
    );

    let preview = env.core.preview_service_sync(&lib, "goodreads").unwrap();
    let dune = preview
        .changes
        .iter()
        .find(|c| c.book == BookId(1))
        .expect("Dune goes to Goodreads");
    assert_eq!(dune.remote_id, "234225");
    // The changes go to edition A, which has the book: no "Add".
    let to_service = dune.to_service.as_ref().expect("the rating goes");
    assert!(to_service.before.is_some());
    assert!(preview.changes.iter().all(|c| c.remote_id != "999001"));
    assert!(preview.left_out.is_empty(), "{:?}", preview.left_out);
    assert_eq!(
        env.http.requests_to(Method::Get, "/book/isbn_to_id/").len(),
        1
    );
    assert_eq!(
        env.http
            .requests_to(Method::Get, "/book/id_to_work_id/")
            .len(),
        1
    );

    // The sync takes the edition of the review: it sends to edition A and searches nothing.
    let report = env
        .core
        .sync_service(&lib, "goodreads", &preview.picked())
        .unwrap();
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    // No write names edition B, and the rating of Dune goes to the review of edition A.
    let writes_b = env.http.requests().iter().any(|r| {
        matches!(r.method, Method::Post | Method::Put)
            && (r.url.contains("999001") || r.form_fields().iter().any(|(_, v)| v == "999001"))
    });
    assert!(!writes_b);
    assert_eq!(
        env.http.requests_to(Method::Put, "/review/501.xml").len(),
        1
    );
    assert_eq!(
        env.http.requests_to(Method::Get, "/book/isbn_to_id/").len(),
        1
    );
    assert_eq!(
        env.core
            .book(&lib, BookId(1))
            .unwrap()
            .identifiers
            .get("goodreads")
            .map(String::as_str),
        Some("234225")
    );
}

/// The status of Piranesi in the library.
fn status_of_piranesi(env: &Env, lib: &ryn_api::LibraryId) -> Option<ReadingStatus> {
    env.core.book(lib, BookId(7)).unwrap().row.status
}

/// The values of `field` in the forms that the syncs sent to Goodreads.
fn sent_values(env: &Env, field: &str) -> Vec<String> {
    env.http
        .requests()
        .iter()
        .filter(|r| matches!(r.method, Method::Post | Method::Put))
        .flat_map(|r| r.form_fields())
        .filter(|(name, _)| name == field)
        .map(|(_, value)| value)
        .collect()
}

#[test]
fn a_status_whose_goodreads_shelf_is_not_exclusive_stays_in_the_library() {
    let env = Env::new();
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    let shelves: String = [
        ("read", true),
        ("currently-reading", true),
        ("to-read", true),
        ("did-not-finish", false),
        ("favorites", false),
    ]
    .iter()
    .map(|(name, exclusive)| {
        format!(
            "<user_shelf><name>{name}</name><book_count>1</book_count>\
             <exclusive_flag>{exclusive}</exclusive_flag></user_shelf>"
        )
    })
    .collect();
    env.http.on(
        Method::Get,
        &format!("{GR}/shelf/list.xml"),
        Response::ok(format!(
            "<GoodreadsResponse><shelves start=\"1\" end=\"5\" total=\"5\">{shelves}</shelves></GoodreadsResponse>"
        )),
    );
    env.core
        .set_status(&lib, BookId(7), Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    only_piranesi(
        &env,
        "currently-reading",
        "",
        "Mon Jan 08 10:00:00 +0000 2024",
    );
    sync_all(&env.core, &lib, "goodreads").unwrap();

    // The normal shelf takes no book off "currently-reading" on Goodreads.
    env.core
        .set_status(&lib, BookId(7), Some(ReadingStatus::DidNotFinish))
        .unwrap();
    for _ in 0..2 {
        sync_all(&env.core, &lib, "goodreads").unwrap();
        assert_eq!(
            status_of_piranesi(&env, &lib),
            Some(ReadingStatus::DidNotFinish)
        );
    }
    assert!(!sent_values(&env, "name").contains(&"did-not-finish".to_owned()));

    // A status with an exclusive shelf goes as before.
    env.core
        .set_status(&lib, BookId(7), Some(ReadingStatus::ToRead))
        .unwrap();
    sync_all(&env.core, &lib, "goodreads").unwrap();
    assert!(sent_values(&env, "name").contains(&"to-read".to_owned()));
}

/// Goodreads has only Piranesi, on "read" with the review `body`.
fn piranesi_reviewed(env: &Env, body: &str) {
    env.http.on(
        Method::Get,
        &format!("{GR}/review/list/4242.xml"),
        Response::ok(review_list(&[review(
            507,
            50202953,
            "9781635575637",
            &["read"],
            0,
            &format!("<![CDATA[{body}]]>"),
            "Mon Jan 08 10:00:00 +0000 2024",
        )])),
    );
}

/// The user writes `edit`. The review of the sync shows it, and a sync with the changes that
/// start with a tick sends no review of Piranesi and keeps the text of the user.
fn an_edit_waits_for_a_tick(env: &Env, lib: &ryn_api::LibraryId, edit: &str) {
    env.core
        .set_review(lib, BookId(7), Some(edit.to_owned()))
        .unwrap();
    let preview = env.core.preview_service_sync(lib, "goodreads").unwrap();
    let change = preview
        .changes
        .iter()
        .find(|c| c.book == BookId(7))
        .unwrap();
    assert!(
        change
            .fields(ServiceDirection::ToService)
            .contains(&ServiceField::Review)
    );
    let report = sync_all(&env.core, lib, "goodreads").unwrap();
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert!(
        !sent_values(env, "review[review]")
            .iter()
            .any(|r| r.contains("hall")),
        "the sync replaced the whole review on Goodreads"
    );
    let kept = env.core.book(lib, BookId(7)).unwrap().review;
    assert_eq!(kept.as_deref(), Some(edit));
}

#[test]
fn an_edit_of_the_start_of_a_long_goodreads_review_starts_without_a_tick() {
    // Goodreads gives 300 characters of a review without its line breaks.
    let lines = format!("{}<br/>{}", "A long hall. ".repeat(12), "x".repeat(144));
    // Text from a web page: the library keeps one space of each run of white space.
    let pasted = format!(
        " A long <i>hall</i>. {}{} ",
        "On.\u{a0} ".repeat(20),
        "x".repeat(180)
    );
    for body in [lines, pasted] {
        let env = Env::new();
        let lib = env.imported();
        fake_goodreads(&env);
        connect(&env);
        piranesi_reviewed(&env, &body);
        sync_all(&env.core, &lib, "goodreads").unwrap();
        let pulled = env.core.book(&lib, BookId(7)).unwrap().review.unwrap();
        assert!(pulled.starts_with("A long hall."), "{pulled}");
        an_edit_waits_for_a_tick(&env, &lib, &pulled.replacen("long", "wide", 1));
        an_edit_waits_for_a_tick(&env, &lib, &format!("{pulled} And a new end."));
    }
}

#[test]
fn a_long_goodreads_review_that_the_library_never_had_goes_only_with_a_tick() {
    let long = "A long hall. ".repeat(23) + "x";
    // The user wrote the review longer on Goodreads after a sync.
    let env = Env::new();
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    piranesi_reviewed(&env, "A long hall.");
    sync_all(&env.core, &lib, "goodreads").unwrap();
    piranesi_reviewed(&env, &long);
    an_edit_waits_for_a_tick(&env, &lib, "A wide hall.");

    // The first sync finds another review in the library.
    let env = Env::new();
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    piranesi_reviewed(&env, &long);
    an_edit_waits_for_a_tick(&env, &lib, "My hall.");
}

#[test]
fn an_edit_of_a_long_review_that_the_library_has_whole_goes_to_goodreads() {
    let env = Env::new();
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    let whole = "A long hall. ".repeat(40).trim().to_owned();
    env.core
        .set_review(&lib, BookId(7), Some(whole.clone()))
        .unwrap();
    piranesi_reviewed(&env, &whole[..300]);
    sync_all(&env.core, &lib, "goodreads").unwrap();
    let edit = whole.replacen("long", "wide", 1);
    env.core
        .set_review(&lib, BookId(7), Some(edit.clone()))
        .unwrap();
    sync_all(&env.core, &lib, "goodreads").unwrap();
    assert!(sent_values(&env, "review[review]").contains(&edit));
}

#[test]
fn a_rating_sent_without_a_status_brings_no_status_back() {
    let env = Env::new();
    let lib = env.imported();
    fake_goodreads(&env);
    connect(&env);
    env.http.on(
        Method::Get,
        &format!("{GR}/review/list/4242.xml"),
        Response::ok(review_list(&[])),
    );
    env.core.set_status(&lib, BookId(7), None).unwrap();
    env.core.set_rating(&lib, BookId(7), Some(16)).unwrap();
    sync_all(&env.core, &lib, "goodreads").unwrap();
    assert!(sent_values(&env, "review[rating]").contains(&"4".to_owned()));

    // Goodreads puts a book with a new review on "read".
    env.http.on(
        Method::Get,
        &format!("{GR}/review/list/4242.xml"),
        Response::ok(review_list(&[review(
            507,
            50202953,
            "9781635575637",
            &["read", "favorites"],
            4,
            "",
            "Mon Jan 18 10:00:00 +0000 2027",
        )])),
    );
    sync_all(&env.core, &lib, "goodreads").unwrap();
    assert_eq!(status_of_piranesi(&env, &lib), None);
    assert_eq!(finishes_of_piranesi(&env, &lib), []);
}
