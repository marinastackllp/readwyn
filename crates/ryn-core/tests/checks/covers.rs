use crate::support;

use std::time::{Duration, Instant};

use crate::support::{DUNE_ISBN, Env, OpenLibraryBook};
use ryn_api::calls::*;
use ryn_api::fault::Fault;
use ryn_api::{
    BookEdit, BookId, CoverKept, CoverOrigin, CoverSize, CoverSource, ErrorKind, Job, JobId,
    JobKind, JobState, LibraryId,
};
use ryn_fixtures::books;
use ryn_http::{Method, Response};

type AnswerOfTheSources = fn(&Env, &LibraryId);
type AnswerOfOpenLibrary = fn(&Env);

const DUNE: BookId = BookId(1);
const EMMA: BookId = BookId(3);
const COVER_ID: u64 = 7;
const ORIGINAL: &str = "https://covers.openlibrary.org/b/id/7.jpg";
const GOOGLE_SEARCH: &str = "https://www.googleapis.com/books/v1/volumes?q=";
const GOOGLE_COVER: &str = "https://books.google.com/books/content?id=g1";
const GOOGLE_EXTRA_LARGE: &str = "https://books.google.com/books/content?id=g1&zoom=6";

fn jpeg(width: u16, height: u16) -> Vec<u8> {
    books::cover_jpeg_sized([200, 120, 40], [20, 20, 80], width, height)
}

fn from_open_library() -> CoverSource {
    CoverSource::FetchFrom {
        source: "openlibrary".into(),
        query: None,
    }
}

fn size_of(path: &std::path::Path) -> (u32, u32) {
    let image = image::open(path).unwrap();
    (image.width(), image.height())
}

fn dune_on_open_library(env: &Env, width: u16, height: u16) {
    env.on_open_library(&OpenLibraryBook {
        isbn: DUNE_ISBN,
        pages: None,
        cover: Some(COVER_ID),
        description: "Desert planet.",
        subjects: &[],
    });
    env.http
        .on(Method::Get, ORIGINAL, Response::ok(jpeg(width, height)));
}

fn every_book_on_google(env: &Env, lib: &LibraryId, width: u16, height: u16) {
    env.every_book_on_google(lib, GOOGLE_COVER);
    env.http
        .on(Method::Get, GOOGLE_COVER, Response::ok(jpeg(width, height)));
}

fn choose_cover(env: &Env, lib: &LibraryId, book: BookId, width: u16, height: u16) {
    let file = env.file(&format!("chosen-{}.jpg", book.0), &jpeg(width, height));
    let image = env
        .core
        .cover_image(lib, book, &CoverSource::File(file))
        .unwrap();
    assert_eq!(image.origin, CoverOrigin::Chosen);
    save_cover(env, lib, book, image);
}

fn save_cover(env: &Env, lib: &LibraryId, book: BookId, image: ryn_api::CoverImage) {
    let edit = BookEdit {
        cover: Some(Some(image)),
        ..BookEdit::default()
    };
    env.core.edit_details(lib, book, &edit).unwrap();
}

fn cover_size(env: &Env, lib: &LibraryId, book: BookId) -> (u32, u32) {
    size_of(&env.core.book(lib, book).unwrap().row.cover_path.unwrap())
}

#[test]
fn a_fetched_cover_over_the_cap_is_stored_with_no_side_over_1200_pixels() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    dune_on_open_library(&env, 420, 1260);

    let report = env.core.fetch_metadata(&lib, DUNE).unwrap();

    assert!(report.changed_fields.contains(&"cover".to_owned()));
    let stored = env.core.book(&lib, DUNE).unwrap().row.cover_path.unwrap();
    assert_eq!(size_of(&stored), (400, 1200));
    assert_eq!(stored.extension().unwrap(), "jpg");
}

#[test]
fn fetch_metadata_does_not_propose_a_new_cover_for_a_cover_that_the_user_chose() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    choose_cover(&env, &lib, DUNE, 100, 150);
    dune_on_open_library(&env, 800, 1200);

    let lookup = env.core.lookup_metadata(&lib, DUNE, None).unwrap();
    assert_eq!(lookup.cover, None);
    assert!(!lookup.field_sources.contains_key("cover"));
    assert!(lookup.description.is_some());

    let report = env.core.fetch_metadata(&lib, DUNE).unwrap();
    assert!(!report.changed_fields.contains(&"cover".to_owned()));
    assert_eq!(cover_size(&env, &lib, DUNE), (100, 150));
}

#[test]
fn fetch_metadata_proposes_a_taller_cover_that_the_user_did_not_choose() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    assert_eq!(cover_size(&env, &lib, DUNE), (180, 180));
    dune_on_open_library(&env, 400, 600);

    let lookup = env.core.lookup_metadata(&lib, DUNE, None).unwrap();

    let cover = lookup.cover.unwrap();
    assert_eq!((cover.width, cover.height), (400, 600));
    assert_eq!(cover.origin, CoverOrigin::Fetched("openlibrary".into()));
    assert_eq!(lookup.field_sources["cover"], "Open Library");
}

#[test]
fn fetch_metadata_does_not_propose_a_cover_that_is_not_taller() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    dune_on_open_library(&env, 400, 180);

    let lookup = env.core.lookup_metadata(&lib, DUNE, None).unwrap();
    assert_eq!(lookup.cover, None);

    env.core.fetch_metadata(&lib, DUNE).unwrap();
    assert_eq!(cover_size(&env, &lib, DUNE), (180, 180));
}

#[test]
fn a_book_without_a_cover_gets_the_fetched_cover() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let edit = BookEdit {
        cover: Some(None),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, DUNE, &edit).unwrap();
    dune_on_open_library(&env, 60, 90);

    let lookup = env.core.lookup_metadata(&lib, DUNE, None).unwrap();
    assert_eq!(lookup.cover.map(|c| (c.width, c.height)), Some((60, 90)));
}

#[test]
fn a_saved_fetched_cover_is_not_chosen_and_a_taller_one_replaces_it() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    dune_on_open_library(&env, 300, 450);
    let fetched = env
        .core
        .cover_image(&lib, DUNE, &from_open_library())
        .unwrap();
    assert_eq!(fetched.origin, CoverOrigin::Fetched("openlibrary".into()));
    save_cover(&env, &lib, DUNE, fetched);

    dune_on_open_library(&env, 600, 900);
    let lookup = env.core.lookup_metadata(&lib, DUNE, None).unwrap();
    assert_eq!(lookup.cover.map(|c| c.height), Some(900));
}

#[test]
fn the_cover_of_the_book_file_is_not_chosen() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let from_file = env
        .core
        .cover_image(&lib, DUNE, &CoverSource::BookFile)
        .unwrap();
    assert_eq!(from_file.origin, CoverOrigin::BookFile);
    save_cover(&env, &lib, DUNE, from_file);
    dune_on_open_library(&env, 400, 600);

    assert!(
        env.core
            .lookup_metadata(&lib, DUNE, None)
            .unwrap()
            .cover
            .is_some()
    );
}

#[test]
fn a_book_file_that_does_not_read_gives_the_fault_and_not_a_missing_cover() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let mut spec = books::BookSpec::new("Middlemarch", "George Eliot");
    spec.cover = Some(jpeg(600, 900));
    let file = env.file("middlemarch.epub", &books::epub(&spec));
    let book = env.core.add_books(&lib, &[file]).unwrap().added[0];
    let cover = || env.core.cover_image(&lib, book, &CoverSource::BookFile);
    assert_eq!(cover().unwrap().origin, CoverOrigin::BookFile);

    let folder = data_folder(&env, &lib);
    let away = folder.with_extension("away");
    env.move_folder(&folder, &away);
    assert_eq!(cover().unwrap_err().message, Fault::FolderGone.message());
    std::fs::rename(&away, &folder).unwrap();

    for file in env.core.book(&lib, book).unwrap().files {
        std::fs::remove_file(file.path).unwrap();
    }
    assert_eq!(cover().unwrap_err().message, Fault::FileGone.message());
}

#[test]
fn fetch_a_cover_always_shows_the_fetched_cover_with_both_sizes() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    choose_cover(&env, &lib, DUNE, 320, 500);
    dune_on_open_library(&env, 200, 300);

    let image = env
        .core
        .cover_image(&lib, DUNE, &from_open_library())
        .unwrap();

    assert_eq!((image.width, image.height), (200, 300));
    assert_eq!(
        image.replaces,
        Some(CoverSize {
            width: 320,
            height: 500
        })
    );
    let file = env.file("other.jpg", &jpeg(30, 45));
    let chosen = env
        .core
        .cover_image(&lib, DUNE, &CoverSource::File(file))
        .unwrap();
    assert_eq!(chosen.replaces, None);
}

#[test]
fn fetch_a_cover_names_the_source_whose_cover_does_not_download() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    dune_on_open_library(&env, 400, 600);
    env.http.on(
        Method::Get,
        "https://covers.openlibrary.org/",
        Response::new(500, "down"),
    );
    env.http
        .on(Method::Get, ORIGINAL, Response::new(500, "down"));

    for source in [from_open_library(), CoverSource::Fetch { query: None }] {
        let error = env.core.cover_image(&lib, DUNE, &source).unwrap_err();
        assert_eq!(
            error.message,
            "Open Library could not answer now. Try again later."
        );
    }
}

fn dune_without_a_cover_on_open_library(env: &Env) {
    env.on_open_library(&OpenLibraryBook {
        isbn: DUNE_ISBN,
        pages: None,
        cover: None,
        description: "Desert planet.",
        subjects: &[],
    });
}

fn dune_with_a_cover_that_does_not_exist(env: &Env) {
    dune_on_open_library(env, 400, 600);
    env.http
        .on(Method::Get, ORIGINAL, Response::new(404, "none"));
}

#[test]
fn fetch_a_cover_says_which_source_has_no_cover_for_the_book() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let answers: [(&str, AnswerOfOpenLibrary); 2] = [
        (
            "a book without a cover",
            dune_without_a_cover_on_open_library,
        ),
        (
            "a cover that does not exist",
            dune_with_a_cover_that_does_not_exist,
        ),
    ];
    for (answer, set_up) in answers {
        set_up(&env);
        for (source, message) in [
            (
                from_open_library(),
                "Open Library has no cover for this book.",
            ),
            (
                CoverSource::Fetch { query: None },
                "No source has a cover for this book.",
            ),
        ] {
            let error = env.core.cover_image(&lib, DUNE, &source).unwrap_err();
            assert_eq!(error.message, message, "{answer}");
            assert_eq!(error.kind, ErrorKind::NotFound, "{answer}: {message}");
        }
    }
}

#[test]
fn fetch_a_cover_names_the_source_that_fails_beside_a_source_without_a_cover() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    dune_without_a_cover_on_open_library(&env);
    env.http
        .on(Method::Get, GOOGLE_SEARCH, Response::new(429, "busy"));

    let error = env
        .core
        .cover_image(&lib, DUNE, &CoverSource::Fetch { query: None })
        .unwrap_err();

    assert_eq!(
        error.message,
        "Google Books is busy. Try again in a few minutes."
    );
}

fn wait_for(env: &Env, id: JobId, ready: impl Fn(&Job) -> bool) -> Job {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let job = env
            .core
            .jobs()
            .unwrap()
            .into_iter()
            .find(|j| j.id == id)
            .expect("the job is listed");
        if ready(&job) {
            return job;
        }
        assert!(Instant::now() < deadline, "the job did not get on: {job:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn finished(env: &Env, id: JobId) -> Job {
    wait_for(env, id, |job| job.state != JobState::Running)
}

fn library_with_covers(env: &Env) -> LibraryId {
    let lib = env.imported_books(&[DUNE, EMMA]);
    env.core.set_cover_pace(Duration::ZERO);
    every_book_on_google(env, &lib, 400, 600);
    lib
}

#[test]
fn find_better_covers_lists_taller_covers_and_stores_nothing() {
    let env = Env::new();
    let lib = library_with_covers(&env);
    choose_cover(&env, &lib, EMMA, 100, 150);
    let before = env.core.book(&lib, DUNE).unwrap().row.cover_path;

    let job = env.core.start_find_covers(&lib, &[DUNE, EMMA]).unwrap();
    assert_eq!(job.kind, JobKind::FindCovers);
    assert_eq!(job.total, 2);
    let done = finished(&env, job.id);
    assert_eq!(done.state, JobState::Done);
    assert_eq!(done.done, 2);

    let found = env.core.found_covers(job.id).unwrap();
    assert_eq!(found.books, 2);
    assert_eq!(found.changes.len(), 1);
    let change = &found.changes[0];
    assert_eq!(change.book, DUNE);
    assert_eq!(change.title, "Dune");
    assert_eq!(
        change.current_size,
        Some(CoverSize {
            width: 180,
            height: 180
        })
    );
    assert_eq!(
        change.found_size,
        CoverSize {
            width: 400,
            height: 600
        }
    );
    assert_eq!(change.source, "google");
    assert_eq!(change.source_name, "Google Books");
    assert_eq!(size_of(&change.found), (400, 600));
    assert!(change.current.is_some());
    assert_eq!(found.kept.len(), 1);
    assert_eq!(found.kept[0].book, EMMA);
    assert_eq!(found.kept[0].reason, CoverKept::Chosen);
    assert!(
        env.http
            .requests()
            .iter()
            .all(|r| !r.url.contains("Emma") && !r.url.contains("Austen")),
        "no request for the chosen cover"
    );
    assert_eq!(env.core.book(&lib, DUNE).unwrap().row.cover_path, before);
}

#[test]
fn applying_the_review_replaces_only_the_ticked_covers() {
    let env = Env::new();
    let lib = library_with_covers(&env);
    let emma_before = env.core.book(&lib, EMMA).unwrap().row.cover_path;

    let job = env.core.start_find_covers(&lib, &[DUNE, EMMA]).unwrap();
    finished(&env, job.id);
    let found = env.core.found_covers(job.id).unwrap();
    assert_eq!(found.changes.len(), 2);

    assert_eq!(env.core.apply_found_covers(job.id, &[DUNE]).unwrap(), 1);

    assert_eq!(cover_size(&env, &lib, DUNE), (400, 600));
    assert_eq!(
        env.core.book(&lib, EMMA).unwrap().row.cover_path,
        emma_before
    );
    every_book_on_google(&env, &lib, 600, 900);
    let lookup = env.core.lookup_metadata(&lib, DUNE, None).unwrap();
    assert_eq!(lookup.cover.map(|c| c.height), Some(900));
}

fn details_from(env: &Env, lib: &LibraryId, book: BookId) -> Option<Vec<String>> {
    let detail = env.core.book(lib, book).unwrap();
    detail.metadata_fetched.map(|fetched| fetched.sources)
}

#[test]
fn applying_the_review_records_the_source_of_each_cover() {
    let env = Env::new();
    let lib = library_with_covers(&env);
    let job = env.core.start_find_covers(&lib, &[DUNE, EMMA]).unwrap();
    finished(&env, job.id);
    assert_eq!(details_from(&env, &lib, DUNE), None);

    assert_eq!(env.core.apply_found_covers(job.id, &[DUNE]).unwrap(), 1);

    assert_eq!(
        details_from(&env, &lib, DUNE),
        Some(vec!["Google Books".to_owned()])
    );
    assert_eq!(details_from(&env, &lib, EMMA), None);
}

#[test]
fn a_saved_cover_of_a_source_records_the_fetch_and_a_chosen_one_does_not() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    dune_on_open_library(&env, 300, 450);
    choose_cover(&env, &lib, DUNE, 200, 300);
    assert_eq!(details_from(&env, &lib, DUNE), None);

    let image = env
        .core
        .cover_image(&lib, DUNE, &from_open_library())
        .unwrap();
    save_cover(&env, &lib, DUNE, image);

    assert_eq!(
        details_from(&env, &lib, DUNE),
        Some(vec!["Open Library".to_owned()])
    );
}

#[test]
fn a_cover_that_changed_since_the_run_stays() {
    let env = Env::new();
    let lib = library_with_covers(&env);
    let job = env.core.start_find_covers(&lib, &[DUNE]).unwrap();
    finished(&env, job.id);
    choose_cover(&env, &lib, DUNE, 90, 135);

    assert_eq!(env.core.apply_found_covers(job.id, &[DUNE]).unwrap(), 0);
    assert_eq!(cover_size(&env, &lib, DUNE), (90, 135));
}

#[test]
fn applying_the_review_saves_the_covers_that_it_has_when_one_cover_file_is_gone() {
    let env = Env::new();
    let lib = library_with_covers(&env);
    let dune_cover = "https://books.google.com/books/content?id=g2";
    env.http.on(
        Method::Get,
        &format!("{GOOGLE_SEARCH}isbn:{DUNE_ISBN}"),
        Response::ok(format!(
            r#"{{"totalItems":1,"items":[{{"id":"g2","volumeInfo":{{"title":"Dune","imageLinks":{{"thumbnail":"{dune_cover}"}}}}}}]}}"#
        )),
    );
    env.http
        .on(Method::Get, dune_cover, Response::ok(jpeg(500, 750)));
    let dune_before = env.core.book(&lib, DUNE).unwrap().row.cover_path;
    let job = env.core.start_find_covers(&lib, &[DUNE, EMMA]).unwrap();
    finished(&env, job.id);
    let found = env.core.found_covers(job.id).unwrap();
    assert_eq!(found.changes.len(), 2);
    let dune = found.changes.iter().find(|c| c.book == DUNE).unwrap();
    let emma = found.changes.iter().find(|c| c.book == EMMA).unwrap();
    assert_ne!(dune.found, emma.found);
    std::fs::remove_file(&dune.found).unwrap();

    assert_eq!(
        env.core.apply_found_covers(job.id, &[DUNE, EMMA]).unwrap(),
        1
    );

    assert_eq!(cover_size(&env, &lib, EMMA), (400, 600));
    assert_eq!(
        env.core.book(&lib, DUNE).unwrap().row.cover_path,
        dune_before
    );
}

#[test]
fn a_book_without_a_taller_cover_or_unknown_to_the_sources_stays() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.core.set_cover_pace(Duration::ZERO);
    every_book_on_google(&env, &lib, 120, 180);

    let job = env.core.start_find_covers(&lib, &[DUNE]).unwrap();
    finished(&env, job.id);
    let found = env.core.found_covers(job.id).unwrap();
    assert!(found.changes.is_empty());
    assert_eq!(found.kept[0].reason, CoverKept::NoTaller);

    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.core.set_cover_pace(Duration::ZERO);
    let job = env.core.start_find_covers(&lib, &[DUNE]).unwrap();
    finished(&env, job.id);
    let found = env.core.found_covers(job.id).unwrap();
    assert_eq!(found.kept[0].reason, CoverKept::NotFound);
}

#[test]
fn the_run_waits_between_the_requests_to_open_library_and_names_the_app() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.core.set_cover_pace(Duration::from_millis(100));
    dune_on_open_library(&env, 400, 600);

    let start = Instant::now();
    let job = env.core.start_find_covers(&lib, &[DUNE]).unwrap();
    finished(&env, job.id);

    let open_library: Vec<_> = env
        .http
        .requests()
        .into_iter()
        .filter(|r| r.url.contains("openlibrary.org"))
        .collect();
    assert_eq!(open_library.len(), 3, "{open_library:?}");
    assert!(start.elapsed() >= Duration::from_millis(200));
    for request in &open_library {
        let agent = request.header_value("User-Agent").unwrap();
        assert!(agent.starts_with("Readwyn/"), "{agent}");
    }
    let found = env.core.found_covers(job.id).unwrap();
    assert_eq!(found.changes[0].source_name, "Open Library");
}

#[test]
fn a_stopped_run_keeps_what_it_found() {
    let env = Env::new();
    let lib = library_with_covers(&env);
    env.core.hold_jobs(true);
    env.core.let_jobs_take(1);
    let job = env.core.start_find_covers(&lib, &[DUNE, EMMA]).unwrap();
    wait_for(&env, job.id, |job| job.done == 1);
    env.core.stop_job(job.id).unwrap();

    assert_eq!(finished(&env, job.id).state, JobState::Stopped);
    let found = env.core.found_covers(job.id).unwrap();
    let books: Vec<BookId> = found.changes.iter().map(|change| change.book).collect();
    assert_eq!(books, [DUNE]);
    assert!(env.core.found_covers(JobId(999)).is_err());
}

#[test]
fn a_book_removed_since_the_run_is_left_out_of_the_review() {
    let env = Env::new();
    let lib = library_with_covers(&env);
    let job = env.core.start_find_covers(&lib, &[DUNE, EMMA]).unwrap();
    finished(&env, job.id);
    env.core.remove_book(&lib, EMMA).unwrap();

    assert_eq!(
        env.core.apply_found_covers(job.id, &[DUNE, EMMA]).unwrap(),
        1
    );
    assert_eq!(cover_size(&env, &lib, DUNE), (400, 600));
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

fn log_text(env: &Env, lib: &LibraryId) -> String {
    let mut text = String::new();
    let mut stack = vec![data_folder(env, lib).join("log")];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                text.push_str(&std::fs::read_to_string(&path).unwrap());
            }
        }
    }
    text
}

fn small_covers(env: &Env, lib: &LibraryId) -> ryn_api::health::Findings {
    env.core.check_library_files(lib).unwrap();
    env.core
        .health_findings(lib, ryn_api::health::Check::SmallCover)
        .unwrap()
}

fn small(env: &Env, lib: &LibraryId, book: BookId) -> bool {
    small_covers(env, lib)
        .findings
        .iter()
        .any(|f| f.row.id == book)
}

#[test]
fn the_small_cover_check_skips_a_cover_that_the_user_chose() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    assert!(small(&env, &lib, DUNE));

    choose_cover(&env, &lib, DUNE, 100, 150);

    let findings = small_covers(&env, &lib);
    assert!(findings.findings.iter().all(|f| f.row.id != DUNE));
    assert_eq!(findings.settled, 0);
    assert_eq!(findings.ignored, 0);
}

#[test]
fn fetch_taller_cover_gives_the_tallest_cover_and_records_nothing() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    dune_on_open_library(&env, 300, 450);
    every_book_on_google(&env, &lib, 400, 600);
    let records = support::record_count(&data_folder(&env, &lib));

    let image = env.core.fetch_taller_cover(&lib, DUNE).unwrap().unwrap();

    assert_eq!((image.width, image.height), (400, 600));
    assert_eq!(image.origin, CoverOrigin::Fetched("google".into()));
    assert_eq!(
        image.replaces,
        Some(CoverSize {
            width: 180,
            height: 180
        })
    );
    assert_eq!(support::record_count(&data_folder(&env, &lib)), records);
    assert!(small(&env, &lib, DUNE));
}

#[test]
fn no_taller_cover_settles_the_finding_until_the_cover_changes() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    every_book_on_google(&env, &lib, 120, 180);
    assert!(small(&env, &lib, DUNE));

    assert_eq!(env.core.fetch_taller_cover(&lib, DUNE).unwrap(), None);

    let findings = small_covers(&env, &lib);
    assert!(findings.findings.iter().all(|f| f.row.id != DUNE));
    assert_eq!(findings.settled, 1);
    let log = log_text(&env, &lib);
    assert!(
        log.contains(r#""type":"taller_cover_not_found","book":1,"#),
        "{log}"
    );
    assert!(
        log.contains(r#""sources":["openlibrary","google"]"#),
        "{log}"
    );

    let image = ryn_api::CoverImage {
        bytes: jpeg(150, 225),
        extension: "jpg".into(),
        width: 150,
        height: 225,
        origin: CoverOrigin::Fetched("google".into()),
        replaces: None,
    };
    save_cover(&env, &lib, DUNE, image);
    assert!(small(&env, &lib, DUNE));
    assert_eq!(small_covers(&env, &lib).settled, 0);
}

#[test]
fn a_large_cover_that_does_not_exist_does_not_keep_the_finding() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    only_the_thumbnail_of_google_downloads(&env, &lib, Response::new(404, "none"));

    assert_eq!(env.core.fetch_taller_cover(&lib, DUNE).unwrap(), None);

    assert!(!small(&env, &lib, DUNE));
    assert_eq!(small_covers(&env, &lib).settled, 1);
}

fn only_the_thumbnail_of_google_downloads(env: &Env, lib: &LibraryId, large: Response) {
    let volume = serde_json::json!({ "id": "g1", "volumeInfo": {
        "imageLinks": { "extraLarge": GOOGLE_EXTRA_LARGE, "thumbnail": GOOGLE_COVER }
    } });
    every_book_on_google(env, lib, 120, 180);
    env.http.on(
        Method::Get,
        "https://www.googleapis.com/books/v1/volumes/g1",
        Response::ok(volume.to_string()),
    );
    env.http.on(Method::Get, GOOGLE_EXTRA_LARGE, large);
}

fn google_is_down(env: &Env, _: &LibraryId) {
    dune_on_open_library(env, 120, 180);
    env.http
        .on(Method::Get, GOOGLE_SEARCH, Response::new(500, "down"));
}

fn the_large_cover_of_google_fails(env: &Env, lib: &LibraryId) {
    only_the_thumbnail_of_google_downloads(env, lib, Response::new(503, "busy"));
}

fn the_work_of_open_library_fails(env: &Env, lib: &LibraryId) {
    every_book_on_google(env, lib, 120, 180);
    dune_without_a_cover_on_open_library(env);
    env.http.on(
        Method::Get,
        "https://openlibrary.org/works/OL1W.json",
        Response::new(503, "busy"),
    );
}

#[test]
fn a_source_that_fails_settles_nothing() {
    let cases: [(&str, AnswerOfTheSources); 3] = [
        ("Google Books", google_is_down),
        ("Google Books", the_large_cover_of_google_fails),
        ("Open Library", the_work_of_open_library_fails),
    ];
    for (case, (source, set_up)) in cases.into_iter().enumerate() {
        let env = Env::new();
        let lib = env.imported_books(&[DUNE]);
        set_up(&env, &lib);
        let records = support::record_count(&data_folder(&env, &lib));

        let result = env.core.fetch_taller_cover(&lib, DUNE);

        assert_eq!(
            support::record_count(&data_folder(&env, &lib)),
            records,
            "case {case}, {source}: {}",
            log_text(&env, &lib)
        );
        assert!(small(&env, &lib, DUNE), "case {case}, {source}");
        let error = result.unwrap_err();
        assert!(error.message.contains(source), "case {case}: {error:?}");
    }
}

#[test]
fn find_better_covers_settles_a_small_cover_that_no_source_beats() {
    let answers: [(&str, AnswerOfTheSources); 2] = [
        ("a cover that is not taller", |env, lib| {
            every_book_on_google(env, lib, 120, 180);
        }),
        ("a cover that does not exist", |env, _| {
            dune_with_a_cover_that_does_not_exist(env);
        }),
    ];
    for (answer, set_up) in answers {
        let env = Env::new();
        let lib = env.imported_books(&[DUNE]);
        set_up(&env, &lib);
        assert!(small(&env, &lib, DUNE), "{answer}");

        assert_eq!(
            kept_by_find_better_covers(&env, &lib),
            CoverKept::NoTaller,
            "{answer}"
        );

        assert!(!small(&env, &lib, DUNE), "{answer}");
        assert_eq!(small_covers(&env, &lib).settled, 1, "{answer}");
        let log = log_text(&env, &lib);
        assert!(
            log.contains(r#""sources":["openlibrary","google"]"#),
            "{answer}: {log}"
        );
    }
}

fn kept_by_find_better_covers(env: &Env, lib: &LibraryId) -> CoverKept {
    env.core.set_cover_pace(Duration::ZERO);
    let job = env.core.start_find_covers(lib, &[DUNE]).unwrap();
    finished(env, job.id);
    env.core.found_covers(job.id).unwrap().kept[0]
        .reason
        .clone()
}

#[test]
fn find_better_covers_settles_nothing_for_a_taller_cover() {
    let env = Env::new();
    let lib = library_with_covers(&env);
    let job = env.core.start_find_covers(&lib, &[DUNE]).unwrap();
    finished(&env, job.id);
    assert_eq!(env.core.found_covers(job.id).unwrap().changes.len(), 1);
    assert!(small(&env, &lib, DUNE));
}

#[test]
fn find_better_covers_settles_nothing_if_a_source_fails() {
    let cases: [(&str, AnswerOfTheSources); 2] = [
        ("Google Books is down", google_is_down),
        ("the large cover fails", the_large_cover_of_google_fails),
    ];
    for (case, set_up) in cases {
        let env = Env::new();
        let lib = env.imported_books(&[DUNE]);
        set_up(&env, &lib);

        assert_eq!(
            kept_by_find_better_covers(&env, &lib),
            CoverKept::Failed("Google Books could not answer now. Try again later.".into()),
            "{case}"
        );

        let log = log_text(&env, &lib);
        assert!(!log.contains("taller_cover_not_found"), "{case}: {log}");
        assert!(small(&env, &lib, DUNE), "{case}");
    }
}
