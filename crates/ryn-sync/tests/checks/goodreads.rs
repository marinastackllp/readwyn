use std::sync::Arc;

use ryn_api::{DeveloperKeyState, ReadingStatus, Timestamp};
use ryn_http::{FakeHttp, Method, Response};
use ryn_sync::oauth::{SigningKeys, authorization_header};
use ryn_sync::{
    BookState, Credentials, DeveloperKey, GoodreadsService, OAuthClock, PendingAuth, RemoteBook,
    SyncError, SyncService,
};

const BASE: &str = "https://www.goodreads.com";

struct FixedClock;

impl OAuthClock for FixedClock {
    fn timestamp(&self) -> u64 {
        1_700_000_000
    }

    fn nonce(&self) -> String {
        "fixednonce".to_owned()
    }
}

fn test_key() -> DeveloperKey {
    DeveloperKey {
        key: "test-key".to_owned(),
        secret: "test-secret".to_owned(),
    }
}

fn credentials() -> Credentials {
    Credentials {
        token: "test-token".to_owned(),
        secret: "test-token-secret".to_owned(),
    }
}

fn service(fake: &Arc<FakeHttp>) -> GoodreadsService {
    GoodreadsService::with_clock(fake.clone(), test_key(), Arc::new(FixedClock))
}

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn time(rfc3339: &str) -> Option<Timestamp> {
    Some(Timestamp::parse_rfc3339(rfc3339).unwrap())
}

fn library_fake() -> Arc<FakeHttp> {
    let fake = Arc::new(FakeHttp::new());
    fake.on(
        Method::Get,
        &format!("{BASE}/api/auth_user"),
        Response::ok(fixture("auth_user.xml")),
    );
    fake.on(
        Method::Get,
        &format!("{BASE}/review/list/4242.xml?v=2&shelf=all&per_page=200&page=1"),
        Response::ok(fixture("review_list_page1.xml")),
    );
    fake.on(
        Method::Get,
        &format!("{BASE}/review/list/4242.xml?v=2&shelf=all&per_page=200&page=2"),
        Response::ok(fixture("review_list_page2.xml")),
    );
    fake
}

fn assert_signed_with_user_token(fake: &FakeHttp) {
    for request in fake.requests() {
        let header = request.header_value("Authorization").unwrap_or_default();
        assert!(header.starts_with("OAuth "), "{}: {header}", request.url);
        assert!(header.contains("oauth_consumer_key=\"test-key\""));
        assert!(header.contains("oauth_token=\"test-token\""));
        assert!(header.contains("oauth_signature=\""));
    }
}

#[test]
fn the_saved_data_of_goodreads_keeps_its_keys() {
    let service = GoodreadsService::new(Arc::new(FakeHttp::new()), test_key());
    assert_eq!(service.id(), "goodreads");
    assert_eq!(service.identifier_scheme(), "goodreads");
}

#[test]
fn placeholder_key_is_not_configured_and_sends_nothing() {
    assert!(DeveloperKey::placeholder().is_placeholder());
    assert!(!test_key().is_placeholder());

    let fake = Arc::new(FakeHttp::new());
    let service = GoodreadsService::new(fake.clone(), DeveloperKey::placeholder());
    let pending = PendingAuth {
        url: String::new(),
        token: "req-token".to_owned(),
        secret: "req-secret".to_owned(),
    };
    let local = BookState {
        status: Some(ReadingStatus::Read),
        rating: Some(16),
        ..BookState::default()
    };
    let not_configured = |r: Result<(), SyncError>| matches!(r, Err(SyncError::NotConfigured(_)));
    assert!(not_configured(service.begin_auth().map(drop)));
    assert!(not_configured(service.finish_auth(&pending).map(drop)));
    assert!(not_configured(
        service
            .find_remote_id(&credentials(), "9788100000001")
            .map(drop)
    ));
    assert!(not_configured(
        service.fetch_library(&credentials()).map(drop)
    ));
    assert!(not_configured(service.push(
        &credentials(),
        "50",
        None,
        &local
    )));
    assert!(not_configured(
        service
            .work_ids(&credentials(), &["50".to_owned()])
            .map(drop)
    ));
    assert!(fake.requests().is_empty());
}

#[test]
fn begin_auth_gets_request_token_signed_by_consumer_only() {
    let fake = Arc::new(FakeHttp::new());
    fake.on(
        Method::Get,
        &format!("{BASE}/oauth/request_token"),
        Response::ok("oauth_token=req-token&oauth_token_secret=req-secret"),
    );
    let pending = service(&fake).begin_auth().unwrap();
    assert_eq!(
        pending,
        PendingAuth {
            url: format!("{BASE}/oauth/authorize?oauth_token=req-token"),
            token: "req-token".to_owned(),
            secret: "req-secret".to_owned(),
        }
    );
    let requests = fake.requests();
    assert_eq!(requests.len(), 1);
    let header = requests[0].header_value("Authorization").unwrap();
    assert!(header.contains("oauth_consumer_key=\"test-key\""));
    assert!(!header.contains("oauth_token"), "{header}");
    assert!(header.contains("oauth_signature=\""), "{header}");
}

#[test]
fn finish_auth_exchanges_request_token_for_credentials() {
    let fake = Arc::new(FakeHttp::new());
    fake.on(
        Method::Post,
        &format!("{BASE}/oauth/access_token"),
        Response::ok("oauth_token=test-token&oauth_token_secret=test-token-secret"),
    );
    let pending = PendingAuth {
        url: format!("{BASE}/oauth/authorize?oauth_token=req-token"),
        token: "req-token".to_owned(),
        secret: "req-secret".to_owned(),
    };
    assert_eq!(service(&fake).finish_auth(&pending).unwrap(), credentials());
    let requests = fake.requests_to(Method::Post, "/oauth/access_token");
    assert_eq!(requests.len(), 1);
    let header = requests[0].header_value("Authorization").unwrap();
    assert!(header.contains("oauth_token=\"req-token\""), "{header}");
}

#[test]
fn auth_response_without_a_usable_token_is_a_parse_error() {
    let begin = |answer: String| {
        let fake = Arc::new(FakeHttp::new());
        fake.on(
            Method::Get,
            &format!("{BASE}/oauth/request_token"),
            Response::ok(answer),
        );
        service(&fake).begin_auth()
    };
    let long = "t".repeat(1024);
    for answer in [
        "oauth_problem=signature_invalid".to_owned(),
        "oauth_token=&oauth_token_secret=req-secret".to_owned(),
        "oauth_token=req-token&oauth_token_secret=".to_owned(),
        format!("oauth_token={long}t&oauth_token_secret=req-secret"),
        format!("oauth_token=req-token&oauth_token_secret={long}t"),
    ] {
        let result = begin(answer.clone());
        assert!(matches!(result, Err(SyncError::Parse(_))), "{answer}");
    }
    let pending = begin(format!("oauth_token={long}&oauth_token_secret={long}")).unwrap();
    assert_eq!(pending.token, long);
    assert_eq!(pending.secret, long);
}

#[test]
fn find_remote_id_maps_isbn_to_book_id() {
    let fake = Arc::new(FakeHttp::new());
    fake.on(
        Method::Get,
        &format!("{BASE}/book/isbn_to_id/9788100000001?key=test-key"),
        Response::ok("50\n"),
    );
    let service = service(&fake);
    assert_eq!(
        service
            .find_remote_id(&credentials(), "978-81-0000000-1")
            .unwrap(),
        Some("50".to_owned())
    );
    assert_eq!(
        service
            .find_remote_id(&credentials(), "9780000000000")
            .unwrap(),
        None
    );
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|id| (*id).to_owned()).collect()
}

fn works_answer(works: &[&str]) -> Response {
    let items: String = works
        .iter()
        .map(|work| format!("    <item>{work}</item>\n"))
        .collect();
    let mut response = Response::ok(format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<GoodreadsResponse>\n  <Request>\n    \
         <method><![CDATA[book_id_to_work_id]]></method>\n  </Request>\n  <work-ids>\n\
         {items}</work-ids>\n\n</GoodreadsResponse>\n"
    ));
    if works.contains(&"") {
        response.status = 207;
    }
    response
}

#[test]
fn work_ids_of_a_book_that_goodreads_does_not_know_is_no_work() {
    let fake = Arc::new(FakeHttp::new());
    let mut answer = Response::ok(fixture("id_to_work_id.xml"));
    answer.status = 207;
    fake.on(
        Method::Get,
        &format!("{BASE}/book/id_to_work_id/50,99,51?key=test-key"),
        answer,
    );
    let works = service(&fake)
        .work_ids(&credentials(), &ids(&["50", "99", "51"]))
        .unwrap();
    assert_eq!(works.len(), 2);
    assert_eq!(works.get("50").map(String::as_str), Some("7050"));
    assert_eq!(works.get("51").map(String::as_str), Some("7051"));
    assert_eq!(fake.requests().len(), 1);
    // The fake answers 404 to a request without a route, as Goodreads does for only unknown books.
    let works = service(&fake)
        .work_ids(&credentials(), &ids(&["98"]))
        .unwrap();
    assert!(works.is_empty());
}

#[test]
fn work_ids_of_no_book_sends_nothing_and_leaves_out_an_id_that_is_not_digits() {
    let fake = Arc::new(FakeHttp::new());
    fake.on(
        Method::Get,
        &format!("{BASE}/book/id_to_work_id/50?key=test-key"),
        works_answer(&["7050"]),
    );
    let service = service(&fake);
    assert!(service.work_ids(&credentials(), &[]).unwrap().is_empty());
    assert!(fake.requests().is_empty());
    let works = service
        .work_ids(&credentials(), &ids(&["50", "5,1", "x"]))
        .unwrap();
    assert_eq!(works.len(), 1);
    assert_eq!(works.get("50").map(String::as_str), Some("7050"));
}

#[test]
fn work_ids_that_do_not_match_the_book_ids_one_to_one_are_a_fault() {
    let fake = Arc::new(FakeHttp::new());
    for (ids, answer) in [
        ("50,51", works_answer(&["7050"])),
        ("52", works_answer(&["not a work"])),
        ("53", Response::ok("7053")),
        ("54", Response::ok("<html><body>A portal</body></html>")),
    ] {
        fake.on(
            Method::Get,
            &format!("{BASE}/book/id_to_work_id/{ids}?key=test-key"),
            answer,
        );
    }
    let service = service(&fake);
    assert!(
        service
            .work_ids(&credentials(), &ids(&["54"]))
            .is_err_and(|e| e.net_fault().is_some())
    );
    for asked in [&["50", "51"][..], &["52"], &["53"]] {
        assert!(
            matches!(
                service.work_ids(&credentials(), &ids(asked)),
                Err(SyncError::Parse(_))
            ),
            "{asked:?}"
        );
    }
}

#[test]
fn work_ids_of_many_books_go_in_requests_of_at_most_50_ids() {
    let fake = Arc::new(FakeHttp::new());
    let books: Vec<String> = (100..160).map(|n| n.to_string()).collect();
    let works: Vec<String> = (1100..1160).map(|n| n.to_string()).collect();
    let answer = |range: std::ops::Range<usize>| {
        works_answer(&works[range].iter().map(String::as_str).collect::<Vec<_>>())
    };
    fake.on(
        Method::Get,
        &format!(
            "{BASE}/book/id_to_work_id/{}?key=test-key",
            books[..50].join(",")
        ),
        answer(0..50),
    );
    fake.on(
        Method::Get,
        &format!(
            "{BASE}/book/id_to_work_id/{}?key=test-key",
            books[50..].join(",")
        ),
        answer(50..60),
    );
    let works = service(&fake).work_ids(&credentials(), &books).unwrap();
    assert_eq!(works.len(), 60);
    assert_eq!(works.get("159").map(String::as_str), Some("1159"));
    assert_eq!(fake.requests().len(), 2);
}

#[test]
fn fetch_library_pages_and_maps_fields() {
    let fake = library_fake();
    let service = service(&fake);
    let books = service.fetch_library(&credentials()).unwrap();

    assert_eq!(
        fake.requests_to(Method::Get, "/review/list/4242.xml").len(),
        2
    );
    assert_signed_with_user_token(&fake);

    assert_eq!(
        books,
        vec![
            RemoteBook {
                remote_id: "50".to_owned(),
                work_id: Some("7050".to_owned()),
                review_id: Some("1001".to_owned()),
                isbn13: Some("9788100000001".to_owned()),
                title: "அறம்".to_owned(),
                authors: vec!["ஜெயமோகன்".to_owned()],
                state: BookState {
                    status: Some(ReadingStatus::Read),
                    shelves: vec!["favorites".to_owned(), "owned".to_owned()],
                    rating: Some(20),
                    review: Some("அருமையான கதைகள். Strong stories.".to_owned()),
                    review_spoilers: false,
                    percent_read: None,
                    started_at: time("2024-01-01T00:00:00Z"),
                    read_at: time("2024-01-03T00:00:00Z"),
                },
                exclusive_shelf: None,
                review_cut: false,
                read_count: 1,
                updated_at: time("2024-01-04T20:30:00Z"),
            },
            RemoteBook {
                remote_id: "51".to_owned(),
                work_id: None,
                review_id: Some("1002".to_owned()),
                isbn13: None,
                title: "The Left Hand of Darkness".to_owned(),
                authors: vec!["Ursula K. Le Guin".to_owned()],
                state: BookState {
                    status: Some(ReadingStatus::CurrentlyReading),
                    shelves: vec!["owned".to_owned()],
                    rating: None,
                    review: None,
                    review_spoilers: false,
                    percent_read: None,
                    started_at: time("2024-03-02T00:00:00Z"),
                    read_at: None,
                },
                exclusive_shelf: None,
                review_cut: false,
                read_count: 0,
                updated_at: time("2024-03-03T20:00:00Z"),
            },
            RemoteBook {
                remote_id: "52".to_owned(),
                work_id: None,
                review_id: Some("1003".to_owned()),
                isbn13: Some("9780000000052".to_owned()),
                title: "Good Omens".to_owned(),
                authors: vec!["Terry Pratchett".to_owned(), "Neil Gaiman".to_owned()],
                state: BookState {
                    status: Some(ReadingStatus::ToRead),
                    shelves: vec!["sci-fi & fantasy".to_owned()],
                    ..BookState::default()
                },
                exclusive_shelf: None,
                review_cut: false,
                read_count: 0,
                updated_at: time("2024-02-09T01:35:09Z"),
            },
            RemoteBook {
                remote_id: "53".to_owned(),
                work_id: None,
                review_id: Some("1004".to_owned()),
                isbn13: None,
                title: "A Long Book".to_owned(),
                authors: vec!["Some Author".to_owned()],
                state: BookState {
                    status: Some(ReadingStatus::DidNotFinish),
                    shelves: vec![],
                    rating: Some(7),
                    review: Some("Too slow & too long.".to_owned()),
                    review_spoilers: true,
                    percent_read: None,
                    started_at: time("2024-04-02T00:00:00Z"),
                    read_at: None,
                },
                exclusive_shelf: None,
                review_cut: false,
                read_count: 0,
                updated_at: time("2024-04-10T10:00:00Z"),
            },
        ]
    );

    service.fetch_library(&credentials()).unwrap();
    assert_eq!(fake.requests_to(Method::Get, "/api/auth_user").len(), 1);
}

type Call = (Method, String, Vec<(String, String)>);

fn calls(fake: &FakeHttp) -> Vec<Call> {
    fake.requests()
        .into_iter()
        .map(|r| {
            let path = r.url.strip_prefix(BASE).unwrap_or(&r.url).to_owned();
            let fields = r.form_fields();
            (r.method, path, fields)
        })
        .collect()
}

fn call(method: Method, path: &str, fields: &[(&str, &str)]) -> Call {
    (
        method,
        path.to_owned(),
        fields
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect(),
    )
}

fn push_fake() -> Arc<FakeHttp> {
    let fake = Arc::new(FakeHttp::new());
    fake.on(
        Method::Post,
        &format!("{BASE}/shelf/add_to_shelf.xml"),
        Response::ok("<shelf></shelf>"),
    );
    fake.on(
        Method::Put,
        &format!("{BASE}/review/"),
        Response::ok("<review></review>"),
    );
    fake.on(
        Method::Post,
        &format!("{BASE}/review.xml"),
        Response::new(201, "<review><id>3001</id></review>"),
    );
    fake.on(
        Method::Post,
        &format!("{BASE}/user_status.xml"),
        Response::new(201, "<user_status></user_status>"),
    );
    fake
}

fn read_state() -> BookState {
    BookState {
        status: Some(ReadingStatus::Read),
        shelves: vec!["favorites".to_owned(), "owned".to_owned()],
        rating: Some(16),
        review: Some("அருமை.".to_owned()),
        review_spoilers: false,
        percent_read: Some(100.0),
        started_at: time("2024-01-01T17:00:00Z"),
        read_at: time("2024-01-03T18:00:00Z"),
    }
}

fn on_goodreads(state: BookState, review_id: Option<&str>) -> RemoteBook {
    RemoteBook {
        remote_id: "50".to_owned(),
        work_id: None,
        review_id: review_id.map(str::to_owned),
        isbn13: None,
        title: "அறம்".to_owned(),
        authors: vec!["ஜெயமோகன்".to_owned()],
        state,
        exclusive_shelf: None,
        review_cut: false,
        read_count: 0,
        updated_at: time("2024-01-04T20:30:00Z"),
    }
}

#[test]
fn push_sends_nothing_when_nothing_differs() {
    let reading = BookState {
        status: Some(ReadingStatus::CurrentlyReading),
        rating: None,
        review: None,
        read_at: None,
        percent_read: Some(42.6),
        ..read_state()
    };
    for (local, read_there) in [
        (read_state(), time("2024-01-03T09:00:00Z")),
        (reading, None),
    ] {
        let fake = push_fake();
        let remote = on_goodreads(
            BookState {
                percent_read: None,
                read_at: read_there,
                ..local.clone()
            },
            Some("1001"),
        );
        service(&fake)
            .push(&credentials(), "50", Some(&remote), &local)
            .unwrap();
        assert_eq!(calls(&fake), [], "{local:?}");
    }
}

#[test]
fn push_status_change_only_moves_exclusive_shelf() {
    let fake = push_fake();
    let remote = on_goodreads(
        BookState {
            status: Some(ReadingStatus::CurrentlyReading),
            ..read_state()
        },
        Some("1001"),
    );
    service(&fake)
        .push(&credentials(), "50", Some(&remote), &read_state())
        .unwrap();
    assert_eq!(
        calls(&fake),
        [call(
            Method::Post,
            "/shelf/add_to_shelf.xml",
            &[("name", "read"), ("book_id", "50")]
        )]
    );
    assert_signed_with_user_token(&fake);
}

#[test]
fn push_does_not_remove_remote_status_when_local_has_none() {
    let fake = push_fake();
    let remote = on_goodreads(read_state(), Some("1001"));
    let local = BookState {
        status: None,
        ..read_state()
    };
    service(&fake)
        .push(&credentials(), "50", Some(&remote), &local)
        .unwrap();
    assert_eq!(calls(&fake), []);
}

#[test]
fn push_adds_missing_and_removes_extra_shelves() {
    let fake = push_fake();
    let remote = on_goodreads(read_state(), Some("1001"));
    let local = BookState {
        shelves: vec!["owned".to_owned(), "tamil".to_owned()],
        ..read_state()
    };
    service(&fake)
        .push(&credentials(), "50", Some(&remote), &local)
        .unwrap();
    assert_eq!(
        calls(&fake),
        [
            call(
                Method::Post,
                "/shelf/add_to_shelf.xml",
                &[("name", "tamil"), ("book_id", "50")]
            ),
            call(
                Method::Post,
                "/shelf/add_to_shelf.xml",
                &[("name", "favorites"), ("book_id", "50"), ("a", "remove")]
            ),
        ]
    );
}

#[test]
fn push_updates_rating_and_review_with_put_when_review_id_is_known() {
    let fake = push_fake();
    let remote = on_goodreads(
        BookState {
            rating: Some(12),
            review: None,
            ..read_state()
        },
        Some("1001"),
    );
    let local = BookState {
        rating: Some(15),
        review: Some("நல்ல நூல்.".to_owned()),
        ..read_state()
    };
    service(&fake)
        .push(&credentials(), "50", Some(&remote), &local)
        .unwrap();
    assert_eq!(
        calls(&fake),
        [call(
            Method::Put,
            "/review/1001.xml",
            &[("review[rating]", "3.75"), ("review[review]", "நல்ல நூல்.")]
        )]
    );
    assert_signed_with_user_token(&fake);
}

#[test]
fn push_sends_the_spoiler_flag_with_the_review() {
    let fake = push_fake();
    let remote = on_goodreads(read_state(), Some("1001"));
    let local = BookState {
        review_spoilers: true,
        ..read_state()
    };
    service(&fake)
        .push(&credentials(), "50", Some(&remote), &local)
        .unwrap();
    assert_eq!(
        calls(&fake),
        [call(
            Method::Put,
            "/review/1001.xml",
            &[("review[spoiler_flag]", "1")]
        )]
    );
    let fake = push_fake();
    service(&fake)
        .push(&credentials(), "50", None, &local)
        .unwrap();
    let created = calls(&fake)
        .into_iter()
        .find(|(method, path, _)| *method == Method::Put && path == "/review/3001.xml")
        .unwrap();
    assert!(
        created
            .2
            .contains(&("review[spoiler_flag]".to_owned(), "1".to_owned()))
    );
}

#[test]
fn push_clears_rating_review_and_read_at() {
    let fake = push_fake();
    let remote = on_goodreads(read_state(), Some("1001"));
    let local = BookState {
        rating: None,
        review: None,
        read_at: None,
        ..read_state()
    };
    service(&fake)
        .push(&credentials(), "50", Some(&remote), &local)
        .unwrap();
    assert_eq!(
        calls(&fake),
        [call(
            Method::Put,
            "/review/1001.xml",
            &[
                ("review[rating]", "0"),
                ("review[review]", ""),
                ("review[read_at]", "")
            ]
        )]
    );
}

#[test]
fn push_creates_review_with_post_when_review_id_is_unknown() {
    let on_read = call(
        Method::Post,
        "/shelf/add_to_shelf.xml",
        &[("name", "read"), ("book_id", "50")],
    );
    for (status, moves) in [
        (Some(ReadingStatus::Read), vec![on_read]),
        (None, Vec::new()),
    ] {
        let fake = push_fake();
        fake.on(
            Method::Post,
            &format!("{BASE}/review.xml"),
            Response::new(
                201,
                r#"<?xml version="1.0" encoding="UTF-8"?>
<review>
  <id type="integer">9136044743</id>
  <book-id type="integer">50</book-id>
  <rating type="integer">4</rating>
  <read-status>read</read-status>
</review>"#,
            ),
        );
        let local = BookState {
            status,
            shelves: vec![],
            ..read_state()
        };
        service(&fake)
            .push(&credentials(), "50", None, &local)
            .unwrap();
        let mut expected = moves;
        expected.extend([
            call(
                Method::Post,
                "/review.xml",
                &[
                    ("book_id", "50"),
                    ("review[rating]", "4"),
                    ("review[review]", "அருமை."),
                ],
            ),
            call(
                Method::Put,
                "/review/9136044743.xml",
                &[("review[read_at]", "2024-01-03")],
            ),
        ]);
        assert_eq!(calls(&fake), expected, "{status:?}");
    }
}

#[test]
fn push_uses_review_id_from_add_to_shelf_response() {
    let fake = push_fake();
    fake.on(
        Method::Post,
        &format!("{BASE}/shelf/add_to_shelf.xml"),
        Response::new(201, fixture("add_to_shelf.xml")),
    );
    let local = BookState {
        shelves: vec![],
        review: None,
        read_at: None,
        ..read_state()
    };
    service(&fake)
        .push(&credentials(), "50", None, &local)
        .unwrap();
    assert_eq!(
        calls(&fake),
        [
            call(
                Method::Post,
                "/shelf/add_to_shelf.xml",
                &[("name", "read"), ("book_id", "50")]
            ),
            call(
                Method::Put,
                "/review/2001.xml",
                &[("review[rating]", "4"), ("review[read_at]", "")]
            ),
        ]
    );
}

#[test]
fn a_book_read_without_a_date_keeps_no_date_read_when_it_goes_onto_read() {
    let put_date = call(Method::Put, "/review/1001.xml", &[("review[read_at]", "")]);
    let on_read = call(
        Method::Post,
        "/shelf/add_to_shelf.xml",
        &[("name", "read"), ("book_id", "50")],
    );
    let local = BookState {
        read_at: None,
        ..read_state()
    };
    let fake = push_fake();
    let remote = on_goodreads(
        BookState {
            status: Some(ReadingStatus::ToRead),
            ..local.clone()
        },
        Some("1001"),
    );
    service(&fake)
        .push(&credentials(), "50", Some(&remote), &local)
        .unwrap();
    assert_eq!(calls(&fake), [on_read, put_date]);
}

#[test]
fn a_new_review_of_a_book_without_a_date_read_clears_the_date_of_goodreads() {
    let fake = push_fake();
    let local = BookState {
        rating: Some(16),
        ..BookState::default()
    };
    service(&fake)
        .push(&credentials(), "50", None, &local)
        .unwrap();
    assert_eq!(
        calls(&fake),
        [
            call(
                Method::Post,
                "/review.xml",
                &[("book_id", "50"), ("review[rating]", "4")]
            ),
            call(Method::Put, "/review/3001.xml", &[("review[read_at]", "")]),
        ]
    );
}

#[test]
fn send_progress_posts_the_percent() {
    let fake = push_fake();
    service(&fake)
        .send_progress(&credentials(), "50", 43)
        .unwrap();
    assert_eq!(
        calls(&fake),
        [call(
            Method::Post,
            "/user_status.xml",
            &[
                ("user_status[book_id]", "50"),
                ("user_status[percent]", "43")
            ]
        )]
    );
}

#[test]
fn push_reports_non_success_status() {
    let fake = push_fake();
    fake.on(
        Method::Post,
        &format!("{BASE}/shelf/add_to_shelf.xml"),
        Response::new(422, "invalid shelf"),
    );
    let error = service(&fake)
        .push(&credentials(), "50", None, &read_state())
        .unwrap_err();
    assert!(matches!(error, SyncError::Status(422, _)), "{error:?}");
}

#[test]
fn a_normal_shelf_named_like_a_status_survives_a_push() {
    let fake = push_fake();
    fake.on(
        Method::Get,
        &format!("{BASE}/api/auth_user"),
        Response::ok(fixture("auth_user.xml")),
    );
    fake.on(
        Method::Get,
        &format!("{BASE}/review/list/4242.xml?v=2&shelf=all&per_page=200&page=1"),
        Response::ok(
            r#"<GoodreadsResponse><reviews start="1" end="1" total="1"><review>
              <id>1001</id><book><id>50</id><title>T</title></book><rating>0</rating>
              <shelves>
                <shelf name="next-up" exclusive="false"></shelf>
                <shelf name="read" exclusive="true"></shelf>
                <shelf name="owned" exclusive="false"></shelf>
              </shelves>
            </review></reviews></GoodreadsResponse>"#,
        ),
    );
    let service = service(&fake);
    let remote = service.fetch_library(&credentials()).unwrap().remove(0);
    assert_eq!(remote.state.status, Some(ReadingStatus::Read));
    let local = BookState {
        shelves: vec!["owned".to_owned()],
        ..remote.state.clone()
    };
    let before = fake.requests().len();
    service
        .push(&credentials(), "50", Some(&remote), &local)
        .unwrap();
    let pushed: Vec<Call> = calls(&fake).split_off(before);
    assert_eq!(pushed, [], "the push removes the Goodreads shelf next-up");
}

#[test]
fn a_put_is_signed_without_its_form_fields_and_a_post_with_them() {
    let fake = push_fake();
    let remote = on_goodreads(read_state(), Some("1001"));
    let mut shelves = read_state().shelves;
    shelves.push("new-shelf".to_owned());
    let local = BookState {
        rating: Some(12),
        shelves,
        ..read_state()
    };
    service(&fake)
        .push(&credentials(), "50", Some(&remote), &local)
        .unwrap();
    let keys = SigningKeys {
        consumer_key: "test-key",
        consumer_secret: "test-secret",
        token: Some("test-token"),
        token_secret: "test-token-secret",
    };
    let puts = fake.requests_to(Method::Put, "/review/1001.xml");
    let put = &puts[0];
    assert_eq!(
        put.form_fields(),
        [("review[rating]".to_owned(), "3".to_owned())]
    );
    let unsigned_form = authorization_header(Method::Put, &put.url, &[], &keys, &FixedClock);
    assert_eq!(
        put.header_value("Authorization"),
        Some(unsigned_form.as_str())
    );
    let posts = fake.requests_to(Method::Post, "/shelf/add_to_shelf.xml");
    let post = &posts[0];
    let signed_form = authorization_header(
        Method::Post,
        &post.url,
        &post.form_fields(),
        &keys,
        &FixedClock,
    );
    assert_eq!(
        post.header_value("Authorization"),
        Some(signed_form.as_str())
    );
}

#[test]
fn a_new_review_without_an_id_in_the_answer_fails_when_a_date_read_must_go() {
    let fake = push_fake();
    fake.on(
        Method::Post,
        &format!("{BASE}/review.xml"),
        Response::new(201, "<review></review>"),
    );
    let local = BookState {
        status: None,
        shelves: vec![],
        ..read_state()
    };
    let error = service(&fake)
        .push(&credentials(), "50", None, &local)
        .unwrap_err();
    assert!(matches!(error, SyncError::Parse(_)), "{error:?}");
}

fn other_key() -> DeveloperKey {
    DeveloperKey {
        key: "saved-key".to_owned(),
        secret: "saved-secret".to_owned(),
    }
}

fn token_fake() -> Arc<FakeHttp> {
    let fake = Arc::new(FakeHttp::new());
    fake.on(
        Method::Get,
        &format!("{BASE}/oauth/request_token"),
        Response::ok("oauth_token=req-token&oauth_token_secret=req-secret"),
    );
    fake
}

#[test]
fn a_saved_key_wins_over_the_configured_key_and_its_removal_returns_to_it() {
    let fake = token_fake();
    let service = service(&fake);
    assert_eq!(service.developer_key(), DeveloperKeyState::Configured);

    assert!(
        service.use_saved_key(Some(other_key())),
        "the key in use changed"
    );
    assert_eq!(service.developer_key(), DeveloperKeyState::Saved);
    service.begin_auth().unwrap();
    assert!(
        !service.use_saved_key(Some(other_key())),
        "the same key changes nothing"
    );

    assert!(service.use_saved_key(None), "the key in use changed back");
    assert_eq!(service.developer_key(), DeveloperKeyState::Configured);
    service.begin_auth().unwrap();

    let keys: Vec<String> = fake
        .requests()
        .iter()
        .map(|r| {
            r.header_value("Authorization")
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    assert!(
        keys[0].contains("oauth_consumer_key=\"saved-key\""),
        "{}",
        keys[0]
    );
    assert!(
        keys[1].contains("oauth_consumer_key=\"test-key\""),
        "{}",
        keys[1]
    );
}

#[test]
fn a_question_about_a_key_gives_the_answer_of_its_use_and_keeps_the_key_in_use() {
    let fake = token_fake();
    let service = service(&fake);
    assert!(service.changes_key(Some(&other_key())));
    assert!(!service.changes_key(None), "the configured key is in use");
    assert!(
        !service.changes_key(Some(&DeveloperKey::placeholder())),
        "a blank key is no key"
    );
    assert_eq!(
        service.developer_key(),
        DeveloperKeyState::Configured,
        "the question changed nothing"
    );

    service.use_saved_key(Some(other_key()));
    assert!(!service.changes_key(Some(&other_key())), "the same key");
    assert!(service.changes_key(None), "back to the configured key");
    assert_eq!(service.developer_key(), DeveloperKeyState::Saved);
}

#[test]
fn without_a_configured_key_a_saved_key_lets_the_service_connect() {
    let fake = token_fake();
    let service = GoodreadsService::new(fake.clone(), DeveloperKey::placeholder());
    assert_eq!(service.developer_key(), DeveloperKeyState::Missing);
    assert!(matches!(
        service.begin_auth(),
        Err(SyncError::NotConfigured(_))
    ));
    assert!(fake.requests().is_empty());

    service.use_saved_key(Some(other_key()));
    assert_eq!(service.developer_key(), DeveloperKeyState::Saved);
    assert!(service.begin_auth().is_ok());

    service.use_saved_key(None);
    assert_eq!(service.developer_key(), DeveloperKeyState::Missing);
}

#[test]
fn a_check_of_a_key_signs_with_that_key_and_keeps_the_key_in_use() {
    let fake = token_fake();
    let service = service(&fake);
    service.check_key(&other_key()).unwrap();
    let requests = fake.requests();
    assert_eq!(requests.len(), 1);
    let header = requests[0].header_value("Authorization").unwrap();
    assert!(
        header.contains("oauth_consumer_key=\"saved-key\""),
        "{header}"
    );
    assert_eq!(service.developer_key(), DeveloperKeyState::Configured);

    fake.on(
        Method::Get,
        &format!("{BASE}/oauth/request_token"),
        Response::new(401, "Invalid OAuth Request"),
    );
    let error = service.check_key(&other_key()).unwrap_err();
    assert!(matches!(error, SyncError::Status(401, _)), "{error:?}");
}

fn changes_page(end: usize, total: usize, books: &[(&str, &str)]) -> Response {
    let reviews: String = books
        .iter()
        .map(|(id, updated)| {
            format!(
                "<review><id>9{id}</id><book><id>{id}</id><title>T</title></book>\
                 <date_updated>{updated}</date_updated></review>"
            )
        })
        .collect();
    Response::ok(format!(
        "<GoodreadsResponse><reviews end=\"{end}\" total=\"{total}\">{reviews}</reviews>\
         </GoodreadsResponse>"
    ))
}

#[test]
fn the_newest_changes_go_on_over_the_pages_and_stop_at_the_first_older_book() {
    let fake = library_fake();
    let list = |page: usize| {
        format!(
            "{BASE}/review/list/4242.xml?v=2&shelf=all&sort=date_updated&order=d&per_page=200&page={page}"
        )
    };
    let pages = [
        changes_page(
            2,
            6,
            &[
                ("50", "Wed Apr 10 10:00:00 +0000 2024"),
                ("51", "Sun Mar 03 20:00:00 +0000 2024"),
            ],
        ),
        changes_page(
            4,
            6,
            &[
                ("52", "Fri Mar 01 12:00:00 +0000 2024"),
                ("53", "Fri Mar 01 11:59:59 +0000 2024"),
            ],
        ),
        changes_page(
            6,
            6,
            &[
                ("54", "Thu Jan 04 12:30:00 +0000 2024"),
                ("55", "Wed Jan 03 12:30:00 +0000 2024"),
            ],
        ),
    ];
    for (page, answer) in (1..).zip(pages) {
        fake.on(Method::Get, &list(page), answer);
    }
    let books = service(&fake)
        .fetch_changed(&credentials(), time("2024-03-01T12:00:00Z").unwrap())
        .unwrap();
    let ids: Vec<&str> = books.iter().map(|b| b.remote_id.as_str()).collect();
    assert_eq!(ids, ["50", "51", "52"]);
    let urls: Vec<String> = fake.requests().into_iter().map(|r| r.url).collect();
    assert_eq!(
        urls,
        [format!("{BASE}/api/auth_user"), list(1), list(2)],
        "no page after the first older book"
    );
    assert_signed_with_user_token(&fake);
}

#[test]
fn a_shelf_is_read_by_its_name() {
    let fake = library_fake();
    fake.on(
        Method::Get,
        &format!("{BASE}/review/list/4242.xml?v=2&shelf=sci-fi%20%26%20more&per_page=200&page=1"),
        Response::ok(fixture("review_list_page2.xml")),
    );
    let books = service(&fake)
        .fetch_shelf(&credentials(), "sci-fi & more")
        .unwrap();
    let ids: Vec<&str> = books.iter().map(|b| b.remote_id.as_str()).collect();
    assert_eq!(ids, ["52", "53"]);
}

const SHELF_LIST: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<GoodreadsResponse>
  <Request><authentication>true</authentication><key><![CDATA[test-key]]></key><method><![CDATA[shelf_list]]></method></Request>
  <shelves start="1" end="4" total="4">
    <user_shelf>
      <id type="integer">1</id>
      <name>read</name>
      <book_count type="integer">12</book_count>
      <exclusive_flag type="boolean">true</exclusive_flag>
    </user_shelf>
    <user_shelf>
      <id type="integer">2</id>
      <name>to-read</name>
      <book_count type="integer">3</book_count>
      <exclusive_flag type="boolean">true</exclusive_flag>
    </user_shelf>
    <user_shelf>
      <id type="integer">3</id>
      <name>owned</name>
      <book_count type="integer">5</book_count>
      <exclusive_flag type="boolean">false</exclusive_flag>
    </user_shelf>
    <user_shelf>
      <id type="integer">4</id>
      <name>abandoned</name>
      <book_count type="integer">1</book_count>
      <exclusive_flag type="boolean">true</exclusive_flag>
    </user_shelf>
  </shelves>
</GoodreadsResponse>"#;

#[test]
fn the_shelf_list_gives_each_shelf_with_its_number_of_books() {
    let fake = library_fake();
    fake.on(
        Method::Get,
        &format!("{BASE}/shelf/list.xml?user_id=4242&page=1"),
        Response::ok(SHELF_LIST.as_bytes().to_vec()),
    );
    let shelves = service(&fake)
        .shelf_counts(&credentials())
        .unwrap()
        .unwrap();
    let got: Vec<(&str, u64, bool)> = shelves
        .iter()
        .map(|s| (s.name.as_str(), s.books, s.exclusive))
        .collect();
    assert_eq!(
        got,
        [
            ("read", 12, true),
            ("to-read", 3, true),
            ("owned", 5, false),
            ("abandoned", 1, true)
        ]
    );
    assert_signed_with_user_token(&fake);
}

#[test]
fn a_shelf_list_of_two_pages_gives_the_shelves_of_both() {
    let page = |end: usize, name: &str| {
        Response::ok(format!(
            "<GoodreadsResponse><shelves end=\"{end}\" total=\"2\"><user_shelf><name>{name}</name>\
             <book_count>7</book_count></user_shelf></shelves></GoodreadsResponse>"
        ))
    };
    let url = |page: usize| format!("{BASE}/shelf/list.xml?user_id=4242&page={page}");
    let fake = library_fake();
    fake.on(Method::Get, &url(1), page(1, "owned"));
    fake.on(Method::Get, &url(2), page(2, "tamil"));
    let shelves = service(&fake)
        .shelf_counts(&credentials())
        .unwrap()
        .unwrap();
    let names: Vec<&str> = shelves.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["owned", "tamil"]);

    fake.on(Method::Get, &url(2), page(1, "owned"));
    let stuck = service(&fake).shelf_counts(&credentials());
    assert!(matches!(stuck, Err(SyncError::Parse(_))), "{stuck:?}");
}

#[test]
fn a_shelf_list_without_the_numbers_fails() {
    let fake = library_fake();
    fake.on(
        Method::Get,
        &format!("{BASE}/shelf/list.xml?user_id=4242&page=1"),
        Response::ok(
            SHELF_LIST
                .replace("<book_count type=\"integer\">3</book_count>", "")
                .into_bytes(),
        ),
    );
    assert!(matches!(
        service(&fake).shelf_counts(&credentials()),
        Err(SyncError::Parse(_))
    ));
}

fn switch_answers(edition: &str) -> Response {
    Response::ok(format!(
        "<review><id type=\"integer\">1001</id><book-id type=\"integer\">{edition}</book-id></review>"
    ))
}

fn put(fields: &[(&str, &str)]) -> Call {
    call(Method::Put, "/review/1001.xml", fields)
}

#[test]
fn a_switch_of_the_edition_moves_the_review_and_then_its_dates() {
    let fake = push_fake();
    fake.on(
        Method::Put,
        &format!("{BASE}/review/"),
        switch_answers("77"),
    );
    let entry = on_goodreads(read_state(), Some("1001"));
    service(&fake)
        .switch_edition(&credentials(), &entry, "77")
        .unwrap();
    assert_eq!(
        calls(&fake),
        [
            put(&[("review[book_id]", "77")]),
            put(&[
                ("review[read_at]", "2024-01-03"),
                ("review[started_at]", "2024-01-01")
            ]),
        ]
    );
    assert_signed_with_user_token(&fake);
}

#[test]
fn a_switch_of_an_edition_sends_only_the_dates_that_the_entry_has() {
    let started = BookState {
        status: Some(ReadingStatus::CurrentlyReading),
        started_at: time("2024-01-01T00:00:00Z"),
        ..BookState::default()
    };
    let to_read = BookState {
        status: Some(ReadingStatus::ToRead),
        ..BookState::default()
    };
    let moved = put(&[("review[book_id]", "77")]);
    let dates = put(&[
        ("review[read_at]", ""),
        ("review[started_at]", "2024-01-01"),
    ]);
    for (state, expected) in [
        (to_read, vec![moved.clone()]),
        (started, vec![moved, dates]),
    ] {
        let fake = push_fake();
        fake.on(
            Method::Put,
            &format!("{BASE}/review/"),
            switch_answers("77"),
        );
        let entry = on_goodreads(state, Some("1001"));
        service(&fake)
            .switch_edition(&credentials(), &entry, "77")
            .unwrap();
        assert_eq!(calls(&fake), expected);
    }
}

#[test]
fn a_switch_that_goodreads_does_not_do_is_an_error() {
    let fake = push_fake();
    fake.on(
        Method::Put,
        &format!("{BASE}/review/"),
        switch_answers("50"),
    );
    let entry = on_goodreads(read_state(), Some("1001"));
    let error = service(&fake)
        .switch_edition(&credentials(), &entry, "77")
        .unwrap_err();
    assert!(matches!(error, SyncError::Parse(_)), "{error:?}");
    assert_eq!(calls(&fake).len(), 1);
}

#[test]
fn an_edition_gives_its_title_and_its_isbn() {
    let fake = push_fake();
    fake.on(
        Method::Get,
        &format!("{BASE}/book/show/77.xml"),
        Response::ok(
            "<GoodreadsResponse><book><id>77</id><title>The Complete Edition</title>\
             <isbn13>9781476793313</isbn13></book></GoodreadsResponse>",
        ),
    );
    let edition = service(&fake)
        .edition(&credentials(), "77")
        .unwrap()
        .unwrap();
    assert_eq!(edition.id, "77");
    assert_eq!(edition.title, "The Complete Edition");
    assert_eq!(edition.isbn.as_deref(), Some("9781476793313"));
}

struct NoDates(FakeHttp);

impl ryn_http::HttpClient for NoDates {
    fn send(&self, request: &ryn_http::Request) -> Result<Response, ryn_http::HttpError> {
        let _ = self.0.send(request);
        match &request.form_fields()[..] {
            [(name, edition)] if name == "review[book_id]" => Ok(switch_answers(edition)),
            _ => Ok(Response::new(500, "down")),
        }
    }
}

#[test]
fn a_switch_whose_dates_fail_goes_back_to_the_old_edition() {
    let http = Arc::new(NoDates(FakeHttp::new()));
    let service = GoodreadsService::new(http.clone(), test_key());
    let entry = on_goodreads(read_state(), Some("1001"));
    let error = service
        .switch_edition(&credentials(), &entry, "77")
        .unwrap_err();
    assert!(matches!(error, SyncError::Status(500, _)), "{error:?}");
    let calls = calls(&http.0);
    assert_eq!(calls.len(), 3);
    assert_eq!(calls[0], put(&[("review[book_id]", "77")]));
    assert_eq!(calls[2], put(&[("review[book_id]", "50")]));
}
