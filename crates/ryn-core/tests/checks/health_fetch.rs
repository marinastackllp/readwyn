use crate::support;

use std::time::{Duration, Instant};

use crate::support::{Env, OpenLibraryBook};
use ryn_api::calls::*;
use ryn_api::health::{Check, DetailField, DetailsKept, FieldPick, FoundValue};
use ryn_api::{BookEdit, BookId, ErrorKind, Job, JobId, JobKind, JobState, LibraryId};
use ryn_fixtures::books::{self, BookSpec};
use ryn_http::{Method, Response};

const EMMA_ISBN: &str = "9780141439587";
const PERSUASION_ISBN: &str = "9780141439686";
const UNKNOWN_ISBN: &str = "9780000000002";
const EMMA_COVER: &str = "https://covers.openlibrary.org/b/id/7.jpg";

fn jpeg(width: u16, height: u16) -> Vec<u8> {
    books::cover_jpeg_sized([200, 120, 40], [20, 20, 80], width, height)
}

fn added(env: &Env, lib: &LibraryId, spec: &BookSpec) -> BookId {
    let name = format!("{}.epub", spec.title);
    let path = env.file(&name, &books::epub(spec));
    let report = env.core.add_books(lib, &[path]).unwrap();
    assert!(report.review.is_empty(), "{report:?}");
    report.added[0]
}

fn finished(env: &Env, id: JobId) -> Job {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let job = env
            .core
            .jobs()
            .unwrap()
            .into_iter()
            .find(|j| j.id == id)
            .expect("the job is listed");
        if job.state != JobState::Running {
            return job;
        }
        assert!(Instant::now() < deadline, "the job did not finish: {job:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

struct Library {
    lib: LibraryId,
    emma: BookId,
    persuasion: BookId,
    unknown: BookId,
}

fn library(env: &Env) -> Library {
    let lib = env.core.create_library("Home").unwrap().id;
    env.core.set_cover_pace(Duration::ZERO);
    let mut emma = BookSpec::new("Emma", "Jane Austen");
    emma.isbn = Some(EMMA_ISBN.into());
    let mut persuasion = BookSpec::new("Persuasion", "Jane Austen");
    persuasion.isbn = Some(PERSUASION_ISBN.into());
    persuasion.description = Some("Second chances.".into());
    persuasion.cover = Some(jpeg(300, 450));
    let mut unknown = BookSpec::new("Not on any source", "Nobody");
    unknown.isbn = Some(UNKNOWN_ISBN.into());
    unknown.description = Some("A book.".into());
    let library = Library {
        emma: added(env, &lib, &emma),
        persuasion: added(env, &lib, &persuasion),
        unknown: added(env, &lib, &unknown),
        lib,
    };
    env.on_open_library(&OpenLibraryBook {
        isbn: EMMA_ISBN,
        pages: Some(474),
        cover: Some(7),
        description: "Matchmaking in Highbury.",
        subjects: &["Fiction"],
    });
    env.http
        .on(Method::Get, EMMA_COVER, Response::ok(jpeg(400, 600)));
    env.core
        .set_health_fields(&[
            DetailField::Cover,
            DetailField::Description,
            DetailField::Publisher,
        ])
        .unwrap();
    library
}

fn persuasion_on_open_library(env: &Env) {
    let edition = serde_json::json!({
        "key": "/books/OL2M",
        "isbn_13": [PERSUASION_ISBN],
        "covers": [8],
        "works": [{ "key": "/works/OL2W" }],
    });
    let work = serde_json::json!({ "key": "/works/OL2W", "description": "Second chances." });
    env.http.on(
        Method::Get,
        &format!("https://openlibrary.org/isbn/{PERSUASION_ISBN}.json"),
        Response::ok(edition.to_string()),
    );
    env.http.on(
        Method::Get,
        "https://openlibrary.org/works/OL2W.json",
        Response::ok(work.to_string()),
    );
    env.http.on(
        Method::Get,
        "https://covers.openlibrary.org/b/id/8.jpg",
        Response::ok(jpeg(400, 600)),
    );
}

fn fields_of(env: &Env, job: JobId, book: BookId) -> Vec<DetailField> {
    let found = env.core.found_details(job).unwrap();
    found
        .changes
        .iter()
        .find(|c| c.book == book)
        .map(|c| c.fields.iter().map(|f| f.field).collect())
        .unwrap_or_default()
}

#[test]
fn fetch_missing_details_proposes_only_the_missing_fields_that_count() {
    let env = Env::new();
    let l = library(&env);
    persuasion_on_open_library(&env);
    let findings = env
        .core
        .health_findings(&l.lib, Check::MissingDetails)
        .unwrap();
    assert_eq!(findings.total, 3, "{findings:?}");

    let job = env
        .core
        .start_health_fetch(&l.lib, Check::MissingDetails)
        .unwrap();
    assert_eq!(job.kind, JobKind::FetchDetails);
    assert_eq!(job.total, 3);
    assert_eq!(finished(&env, job.id).state, JobState::Done);

    let found = env.core.found_details(job.id).unwrap();
    assert_eq!(found.books, 3);
    assert_eq!(found.changes.len(), 1, "{found:?}");
    let change = &found.changes[0];
    assert_eq!((change.book, change.title.as_str()), (l.emma, "Emma"));
    assert_eq!(
        fields_of(&env, job.id, l.emma),
        vec![DetailField::Cover, DetailField::Description]
    );
    let FoundValue::Cover { file, size } = &change.fields[0].value else {
        panic!("a cover: {change:?}");
    };
    assert!(file.is_file());
    assert_eq!((size.width, size.height), (400, 600));
    assert_eq!(
        change.fields[1].value,
        FoundValue::Text("Matchmaking in Highbury.".into())
    );
    assert_eq!(change.fields[1].source, "openlibrary");
    assert_eq!(change.fields[1].source_name, "Open Library");
    let reason = |book: BookId| {
        found
            .kept
            .iter()
            .find(|k| k.book == book)
            .map(|k| k.reason.clone())
    };
    assert_eq!(reason(l.persuasion), Some(DetailsKept::NoValues));
    assert_eq!(reason(l.unknown), Some(DetailsKept::NotFound));
    let emma = env.core.book(&l.lib, l.emma).unwrap();
    assert_eq!(emma.description, None);
    assert_eq!(emma.row.cover_path, None);
}

#[test]
fn applying_the_review_stores_only_the_ticked_fields_in_one_write() {
    let env = Env::new();
    let l = library(&env);
    let job = env
        .core
        .start_health_fetch(&l.lib, Check::MissingDetails)
        .unwrap();
    finished(&env, job.id);
    let folder = env
        .core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|x| x.id == l.lib)
        .unwrap()
        .data_folder;
    let records = support::record_count(&folder);

    let stored = env
        .core
        .apply_found_details(
            job.id,
            &[FieldPick {
                book: l.emma,
                field: DetailField::Description,
            }],
        )
        .unwrap();

    assert_eq!(stored, 1);
    let emma = env.core.book(&l.lib, l.emma).unwrap();
    assert_eq!(
        emma.description.as_deref(),
        Some("<p>Matchmaking in Highbury.</p>")
    );
    assert_eq!(emma.row.cover_path, None, "the cover was not ticked");
    assert_eq!(support::record_count(&folder), records + 2);
    assert_eq!(
        emma.metadata_fetched.map(|m| m.sources),
        Some(vec!["Open Library".to_owned()])
    );
    let findings = env
        .core
        .health_findings(&l.lib, Check::MissingDetails)
        .unwrap();
    let emma = findings.findings.iter().find(|f| f.row.id == l.emma);
    assert_eq!(emma.map(|f| f.detail.as_str()), Some("No cover, publisher"));
}

#[test]
fn a_field_that_got_a_value_since_the_run_keeps_it() {
    let env = Env::new();
    let l = library(&env);
    let job = env
        .core
        .start_health_fetch(&l.lib, Check::MissingDetails)
        .unwrap();
    finished(&env, job.id);
    let typed = BookEdit {
        description: Some(Some("Typed by hand.".into())),
        ..BookEdit::default()
    };
    env.core.edit_details(&l.lib, l.emma, &typed).unwrap();

    let picks = [DetailField::Cover, DetailField::Description].map(|field| FieldPick {
        book: l.emma,
        field,
    });
    let stored = env.core.apply_found_details(job.id, &picks).unwrap();

    assert_eq!(stored, 1, "only the cover");
    let emma = env.core.book(&l.lib, l.emma).unwrap();
    assert_eq!(emma.description.as_deref(), Some("Typed by hand."));
    let cover = emma.row.cover_path.expect("the found cover");
    assert_eq!(image::image_dimensions(&cover).unwrap(), (400, 600));
    let log = log_text(&env, &l.lib);
    assert!(
        log.contains(r#""origin":{"fetched":"openlibrary"}"#),
        "{log}"
    );
}

#[test]
fn applying_the_review_saves_the_other_fields_and_books_when_one_cover_file_is_gone() {
    let env = Env::new();
    let l = library(&env);
    let edition = serde_json::json!({
        "key": "/books/OL3M",
        "isbn_13": [UNKNOWN_ISBN],
        "covers": [9],
    });
    env.http.on(
        Method::Get,
        &format!("https://openlibrary.org/isbn/{UNKNOWN_ISBN}.json"),
        Response::ok(edition.to_string()),
    );
    env.http.on(
        Method::Get,
        "https://covers.openlibrary.org/b/id/9.jpg",
        Response::ok(jpeg(500, 750)),
    );
    let job = env
        .core
        .start_health_fetch(&l.lib, Check::MissingDetails)
        .unwrap();
    finished(&env, job.id);
    let found = env.core.found_details(job.id).unwrap();
    let cover_of = |book: BookId| {
        let change = found.changes.iter().find(|c| c.book == book).unwrap();
        change
            .fields
            .iter()
            .find_map(|f| match &f.value {
                FoundValue::Cover { file, .. } => Some(file.clone()),
                _ => None,
            })
            .expect("a found cover")
    };
    assert_ne!(cover_of(l.emma), cover_of(l.unknown));
    std::fs::remove_file(cover_of(l.emma)).unwrap();

    let picks = [
        (l.emma, DetailField::Cover),
        (l.emma, DetailField::Description),
        (l.unknown, DetailField::Cover),
    ]
    .map(|(book, field)| FieldPick { book, field });
    let stored = env.core.apply_found_details(job.id, &picks).unwrap();

    assert_eq!(stored, 2, "the description of Emma and the other cover");
    let emma = env.core.book(&l.lib, l.emma).unwrap();
    assert_eq!(
        emma.description.as_deref(),
        Some("<p>Matchmaking in Highbury.</p>")
    );
    assert_eq!(emma.row.cover_path, None, "its found cover is gone");
    let other = env.core.book(&l.lib, l.unknown).unwrap();
    let cover = other.row.cover_path.expect("the found cover");
    assert_eq!(image::image_dimensions(&cover).unwrap(), (500, 750));
}

#[test]
fn the_bulk_fetch_of_small_cover_takes_the_books_of_its_findings_that_are_not_ignored() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1), BookId(3), BookId(7)]);
    env.core.set_cover_pace(Duration::ZERO);
    env.core.check_library_files(&lib).unwrap();
    let findings = env.core.health_findings(&lib, Check::SmallCover).unwrap();
    assert_eq!(findings.total, 3, "{findings:?}");
    let ignored = findings.findings[0].row.id;
    env.core
        .ignore_finding(&lib, ignored, Check::SmallCover, true)
        .unwrap();
    let shown: Vec<BookId> = env
        .core
        .health_findings(&lib, Check::SmallCover)
        .unwrap()
        .findings
        .iter()
        .map(|f| f.row.id)
        .collect();

    let job = env
        .core
        .start_health_fetch(&lib, Check::SmallCover)
        .unwrap();

    assert_eq!(job.kind, JobKind::FindCovers);
    assert_eq!(job.total as usize, shown.len());
    finished(&env, job.id);
    let found = env.core.found_covers(job.id).unwrap();
    let mut looked: Vec<BookId> = found
        .changes
        .iter()
        .map(|c| c.book)
        .chain(found.kept.iter().map(|k| k.book))
        .collect();
    looked.sort();
    let mut shown = shown;
    shown.sort();
    assert_eq!(looked, shown);
    assert!(!looked.contains(&ignored));
}

#[test]
fn a_check_without_a_bulk_fetch_or_without_findings_starts_nothing() {
    let env = Env::new();
    let l = library(&env);
    let error = env
        .core
        .start_health_fetch(&l.lib, Check::Case)
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
    let empty = env.core.create_library("Empty").unwrap().id;
    let error = env
        .core
        .start_health_fetch(&empty, Check::MissingDetails)
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
    assert!(env.core.jobs().unwrap().is_empty());
}

#[test]
fn fetch_missing_details_of_a_selection_runs_on_the_selected_books_that_miss_a_field() {
    let env = Env::new();
    let l = library(&env);
    env.core
        .set_health_fields(&[DetailField::Cover, DetailField::Description])
        .unwrap();
    env.core
        .ignore_finding(&l.lib, l.emma, Check::MissingDetails, true)
        .unwrap();

    let job = env
        .core
        .start_fetch_details(&l.lib, &[l.persuasion, l.emma])
        .unwrap();

    assert_eq!(job.kind, JobKind::FetchDetails);
    assert_eq!(job.total, 1);
    assert_eq!(finished(&env, job.id).state, JobState::Done);
    let found = env.core.found_details(job.id).unwrap();
    assert_eq!(found.books, 1);
    assert_eq!(
        fields_of(&env, job.id, l.emma),
        vec![DetailField::Cover, DetailField::Description]
    );
    assert!(found.kept.is_empty(), "{found:?}");
}

#[test]
fn a_selection_without_a_missing_field_starts_no_fetch() {
    let env = Env::new();
    let l = library(&env);
    env.core
        .set_health_fields(&[DetailField::Cover, DetailField::Description])
        .unwrap();

    let error = env
        .core
        .start_fetch_details(&l.lib, &[l.persuasion])
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
    assert_eq!(
        error.message,
        "The selected books have every detail that Clean up counts."
    );
    assert!(env.core.jobs().unwrap().is_empty());
}

fn log_text(env: &Env, lib: &LibraryId) -> String {
    let folder = env
        .core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| &l.id == lib)
        .unwrap()
        .data_folder;
    let mut text = String::new();
    let mut stack = vec![folder.join("log")];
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

#[test]
fn a_book_without_an_author_is_searched_by_its_title_alone() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    env.core.set_cover_pace(Duration::ZERO);
    let mut spec = BookSpec::new("Beowulf", "");
    spec.authors.clear();
    spec.isbn = None;
    let book = added(&env, &lib, &spec);
    assert_eq!(
        env.core.book(&lib, book).unwrap().row.authors,
        [ryn_api::details::UNKNOWN_AUTHOR]
    );
    let volumes = serde_json::json!({ "items": [{ "id": "g1", "volumeInfo": {
        "title": "Beowulf", "description": "A hero fights three monsters."
    } }] });
    env.http.on(
        Method::Get,
        "https://www.googleapis.com/books/v1/volumes?q=intitle:Beowulf",
        Response::ok(volumes.to_string()),
    );

    let job = env.core.start_fetch_details(&lib, &[book]).unwrap();
    finished(&env, job.id);
    let covers = env.core.start_find_covers(&lib, &[book]).unwrap();
    finished(&env, covers.id);
    let stored = ryn_api::FetchQuery {
        title: "Beowulf".into(),
        authors: vec![ryn_api::details::UNKNOWN_AUTHOR.into()],
    };
    env.core.lookup_metadata(&lib, book, Some(&stored)).unwrap();

    let searched: Vec<String> = env.http.requests().into_iter().map(|r| r.url).collect();
    assert!(searched.iter().any(|url| url.contains("title=Beowulf")));
    assert!(searched.iter().any(|url| url.contains("intitle:Beowulf")));
    assert!(
        searched.iter().all(|url| !url.contains("Unknown")),
        "{searched:?}"
    );
    assert!(
        fields_of(&env, job.id, book).contains(&DetailField::Description),
        "{:?}",
        env.core.found_details(job.id)
    );
}
