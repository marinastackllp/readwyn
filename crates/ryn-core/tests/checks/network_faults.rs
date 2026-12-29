use crate::support;

use std::time::Duration;

use crate::support::{DUNE_ISBN, Env, OpenLibraryBook, ended_job};
use ryn_api::calls::*;
use ryn_api::fault::Fault;
use ryn_api::health::{Check, DetailField, FieldPick};
use ryn_api::{BookEdit, BookId, ErrorKind, Job, JobKind, JobState, LibraryId};
use ryn_fixtures::books::{self, BookSpec};
use ryn_http::{HttpError, Method, NetFault, Response};

const DUNE: BookId = BookId(1);
const OPEN_LIBRARY: &str = "https://openlibrary.org/";
const GOOGLE: &str = "https://www.googleapis.com/";
const DUNE_COVER: &str = "https://covers.openlibrary.org/b/id/42";
const EMMA_ISBN: &str = "9780141439587";

const PORTAL: &str = "<!DOCTYPE html><html><head><title>Sign in to the network</title></head>\
<body><h1>Welcome to the free Wi-Fi</h1><form><input name=\"room\"></form></body></html>";

fn jpeg(width: u16, height: u16) -> Vec<u8> {
    books::cover_jpeg_sized([1, 2, 3], [4, 5, 6], width, height)
}

fn dune_on_open_library(env: &Env) {
    env.on_open_library(&OpenLibraryBook {
        isbn: DUNE_ISBN,
        pages: Some(896),
        cover: Some(42),
        description: "Fetched description.",
        subjects: &["Science Fiction"],
    });
    env.http
        .on(Method::Get, DUNE_COVER, Response::ok(jpeg(200, 300)));
}

fn fail(env: &Env, url_prefix: &str, fault: NetFault) {
    // Not UI text: the words of an HTTP client, which the user must not read.
    let words = "io: Connection reset by peer (os error 104)";
    env.http
        .fail(Method::Get, url_prefix, HttpError::net(fault, words));
}

fn data_folder(env: &Env, lib: &LibraryId) -> std::path::PathBuf {
    env.core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| &l.id == lib)
        .unwrap()
        .data_folder
}

#[test]
fn a_fetch_that_meets_a_fault_of_the_network_names_it_and_changes_nothing() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let before = env.core.book(&lib, DUNE).unwrap();
    let records = support::record_count(&data_folder(&env, &lib));
    let page = || Response::ok(PORTAL);
    let cases: [(&str, &dyn Fn(), Fault); 4] = [
        (
            "no name resolves",
            &|| {
                fail(&env, OPEN_LIBRARY, NetFault::NoName);
                fail(&env, GOOGLE, NetFault::NoName);
            },
            Fault::NetworkOffline,
        ),
        (
            "each source gives the page of a portal",
            &|| {
                env.http.on(Method::Get, OPEN_LIBRARY, page());
                env.http.on(Method::Get, GOOGLE, page());
            },
            Fault::NetworkPortal,
        ),
        (
            "the second source gives the page of a portal",
            &|| {
                dune_on_open_library(&env);
                env.http.on(Method::Get, GOOGLE, page());
            },
            Fault::NetworkPortal,
        ),
        (
            "the second source drops",
            &|| {
                dune_on_open_library(&env);
                fail(&env, GOOGLE, NetFault::Lost);
            },
            Fault::NetworkLost,
        ),
    ];
    for (case, answers, fault) in cases {
        answers();

        let error = env.core.fetch_metadata(&lib, DUNE).unwrap_err();

        assert_eq!(
            (error.kind, error.message),
            (ErrorKind::Other, fault.message()),
            "{case}"
        );
        assert_eq!(env.core.book(&lib, DUNE).unwrap(), before, "{case}");
        let now = support::record_count(&data_folder(&env, &lib));
        assert_eq!(now, records, "{case}");
    }
}

#[test]
fn a_slow_cover_download_fails_the_fetch_of_a_taller_cover() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    dune_on_open_library(&env);
    fail(&env, "https://covers.openlibrary.org/", NetFault::Slow);
    let records = support::record_count(&data_folder(&env, &lib));

    let error = env.core.fetch_taller_cover(&lib, DUNE).unwrap_err();

    assert_eq!(error.message, Fault::NetworkSlow.message());
    assert_eq!(support::record_count(&data_folder(&env, &lib)), records);
}

#[test]
fn fetch_missing_details_ends_with_the_message_of_the_fault() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    env.core.set_cover_pace(Duration::ZERO);
    let mut emma = BookSpec::new("Emma", "Jane Austen");
    emma.isbn = Some(EMMA_ISBN.into());
    let path = env.file("Emma.epub", &books::epub(&emma));
    let emma = env.core.add_books(&lib, &[path]).unwrap().added[0];
    env.core
        .set_health_fields(&[DetailField::Cover, DetailField::Description])
        .unwrap();
    env.on_open_library(&OpenLibraryBook {
        isbn: EMMA_ISBN,
        pages: Some(474),
        cover: None,
        description: "Matchmaking in Highbury.",
        subjects: &["Fiction"],
    });
    fail(&env, GOOGLE, NetFault::Slow);
    let before = env.core.book(&lib, emma).unwrap();

    let job = env
        .core
        .start_health_fetch(&lib, Check::MissingDetails)
        .unwrap();
    assert_eq!(job.kind, JobKind::FetchDetails);
    let done = ended_job(&env.core, job.id);

    assert_eq!(done.state, JobState::Failed, "{done:?}");
    assert_eq!(done.message, Some(Fault::NetworkSlow.message()));
    let found = env.core.found_details(job.id).unwrap();
    assert!(found.changes.is_empty(), "{found:?}");
    assert_eq!(env.core.book(&lib, emma).unwrap(), before);
}

#[test]
fn a_bulk_fetch_keeps_what_it_found_before_the_fault() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    env.core.set_cover_pace(Duration::ZERO);
    env.core
        .set_health_fields(&[DetailField::Description])
        .unwrap();
    dune_on_open_library(&env);
    env.http.on(Method::Get, GOOGLE, Response::ok("{}"));
    let lost = format!("{OPEN_LIBRARY}isbn/{EMMA_ISBN}");
    fail(&env, &lost, NetFault::Lost);
    let add = |title: &str, author: &str, isbn: &str| {
        let mut spec = BookSpec::new(title, author);
        spec.isbn = Some(isbn.into());
        env.add_new_book(&lib, &format!("{title}.epub"), &spec)
    };
    let books = [
        add("Dune", "Frank Herbert", DUNE_ISBN),
        add("Emma", "Jane Austen", EMMA_ISBN),
    ];
    let failed = |job: Job| {
        let done = ended_job(&env.core, job.id);
        assert_eq!(done.state, JobState::Failed, "{done:?}");
        assert_eq!(done.message, Some(Fault::NetworkLost.message()));
        job.id
    };

    let job = failed(env.core.start_find_covers(&lib, &books).unwrap());
    let found = env.core.found_covers(job).unwrap();
    assert_eq!(found.changes.len(), 1, "{found:?}");
    assert!(found.kept.is_empty(), "{found:?}");
    assert_eq!(env.core.apply_found_covers(job, &books[..1]).unwrap(), 1);

    let job = failed(env.core.start_fetch_details(&lib, &books).unwrap());
    let found = env.core.found_details(job).unwrap();
    assert_eq!(found.changes.len(), 1, "{found:?}");
    let pick = FieldPick {
        book: books[0],
        field: DetailField::Description,
    };
    assert_eq!(env.core.apply_found_details(job, &[pick]).unwrap(), 1);
    assert_eq!(
        env.core
            .book(&lib, books[0])
            .unwrap()
            .description
            .as_deref(),
        Some("<p>Fetched description.</p>")
    );
}

#[test]
fn a_source_that_fails_without_a_fault_of_the_network_is_still_skipped() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    dune_on_open_library(&env);
    env.http.on(Method::Get, GOOGLE, Response::new(500, "down"));
    let none = BookEdit {
        description: Some(None),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, DUNE, &none).unwrap();

    let report = env.core.fetch_metadata(&lib, DUNE).unwrap();

    assert_eq!(report.sources_used, ["openlibrary"]);
    let after = env.core.book(&lib, DUNE).unwrap();
    assert_eq!(
        after.description.as_deref(),
        Some("<p>Fetched description.</p>")
    );
}
