#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{
    BookEdit, BookId, BookOrigin, CoverSource, ExportFormat, FetchQuery, Format, HighlightColor,
    LibraryId, NewHighlight, ReadOutcome, ReadingStatus, Timestamp,
};
use ryn_fixtures::books::{self, BookSpec};
use ryn_http::{Method, Response};
use support::{DUNE_ISBN, Env, OpenLibraryBook, record_count};

const DUNE: BookId = BookId(1);
const PIRANESI: BookId = BookId(7);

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
fn each_finished_read_has_its_rating() {
    let env = Env::new();
    let lib = env.imported();
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    env.core.set_rating(&lib, PIRANESI, Some(8)).unwrap();
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::Read))
        .unwrap();
    env.core.set_rating(&lib, PIRANESI, Some(9)).unwrap();
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    env.core.set_rating(&lib, PIRANESI, Some(6)).unwrap();
    let reads = env.core.book(&lib, PIRANESI).unwrap().reads;
    assert_eq!(reads.len(), 2);
    assert_eq!(
        (reads[0].outcome, reads[0].rating),
        (ReadOutcome::Finished, Some(9))
    );
    assert_eq!(
        (reads[1].outcome, reads[1].rating),
        (ReadOutcome::InProgress, None)
    );
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::Read))
        .unwrap();
    let reads = env.core.book(&lib, PIRANESI).unwrap().reads;
    assert_eq!(reads[1].rating, Some(6));
    assert_eq!(reads[0].rating, Some(9));
}

#[test]
fn the_review_can_be_marked_as_containing_spoilers() {
    let env = Env::new();
    let lib = env.imported();
    let folder = data_folder(&env, &lib);
    assert!(!env.core.book(&lib, DUNE).unwrap().review_spoilers);
    env.core.set_review_spoilers(&lib, DUNE, true).unwrap();
    assert!(env.core.book(&lib, DUNE).unwrap().review_spoilers);
    let records = record_count(&folder);
    env.core.set_review_spoilers(&lib, DUNE, true).unwrap();
    assert_eq!(
        record_count(&folder),
        records,
        "an unchanged flag writes nothing"
    );
    env.core.set_review_spoilers(&lib, DUNE, false).unwrap();
    assert!(!env.core.book(&lib, DUNE).unwrap().review_spoilers);
}

#[test]
fn an_imported_book_names_its_calibre_id_also_if_the_id_is_out_of_range() {
    let env = Env::new();
    let source = env.calibre_library();
    let conn = rusqlite::Connection::open(source.join("metadata.db")).unwrap();
    conn.execute_batch(
        "INSERT INTO books (id, title, sort, path, uuid, has_cover)
         VALUES (-1, 'Minus', 'Minus', 'Edge/Minus', 'minus', 0);",
    )
    .unwrap();
    drop(conn);
    let lib = env.core.import_calibre(None).unwrap().library.id;
    let books = env.core.list_books(&lib, &Default::default()).unwrap();
    let minus = books.iter().find(|row| row.title == "Minus").unwrap().id;
    assert_eq!(
        env.core.book(&lib, minus).unwrap().origin,
        BookOrigin::Calibre { book: -1 }
    );
}

#[test]
fn an_imported_book_names_its_calibre_book_and_an_added_book_is_added() {
    let env = Env::new();
    let lib = env.imported();
    assert_eq!(
        env.core.book(&lib, DUNE).unwrap().origin,
        BookOrigin::Calibre { book: 1 }
    );
    let file = env.file(
        "middlemarch.epub",
        &books::epub(&BookSpec::new("Middlemarch", "George Eliot")),
    );
    let added = env.core.add_books(&lib, &[file]).unwrap().added[0];
    let detail = env.core.book(&lib, added).unwrap();
    assert_eq!(detail.origin, BookOrigin::Added);
    let file = &detail.files[0];
    assert!(file.added.is_some_and(|at| at >= detail.row.date_added));
}

#[test]
fn a_word_count_and_a_converted_epub_have_their_dates() {
    let env = Env::new();
    let lib = env.imported();
    let before = env.core.book(&lib, PIRANESI).unwrap();
    env.core.count_words(&lib, PIRANESI).unwrap();
    let after = env.core.book(&lib, PIRANESI).unwrap();
    let counted = after.word_count_at.unwrap();
    assert!(before.word_count_at.is_none_or(|t| t < counted));
    let converted = env
        .core
        .list_books(&lib, &Default::default())
        .unwrap()
        .into_iter()
        .map(|row| env.core.book(&lib, row.id).unwrap())
        .find_map(|d| d.files.into_iter().find(|f| f.converted_from.is_some()))
        .expect("the standard library has a book in an older format");
    assert!(converted.added.is_some());
}

#[test]
fn a_fetch_records_its_sources_and_its_date() {
    let env = Env::new();
    let lib = env.imported();
    assert_eq!(env.core.book(&lib, DUNE).unwrap().metadata_fetched, None);
    env.on_open_library(&OpenLibraryBook {
        isbn: DUNE_ISBN,
        pages: None,
        cover: None,
        description: "Fetched.",
        subjects: &[],
    });
    env.core.fetch_metadata(&lib, DUNE).unwrap();
    let fetched = env.core.book(&lib, DUNE).unwrap().metadata_fetched.unwrap();
    assert_eq!(fetched.sources, ["Open Library"]);
    let folder = data_folder(&env, &lib);
    let records = record_count(&folder);
    env.core.fetch_metadata(&lib, DUNE).unwrap();
    assert_eq!(record_count(&folder), records);
}

#[test]
fn a_lookup_names_the_source_of_each_value_and_a_save_records_the_fetch() {
    let env = Env::new();
    let lib = env.imported();
    env.on_open_library(&OpenLibraryBook {
        isbn: DUNE_ISBN,
        pages: None,
        cover: None,
        description: "From Open Library.",
        subjects: &[],
    });
    env.http.on(
        Method::Get,
        "https://www.googleapis.com/books/v1/volumes",
        Response::ok(r#"{"totalItems":1,"items":[{"id":"g1","volumeInfo":{"title":"Dune","pageCount":604,"categories":["Fiction / Classics"]}}]}"#),
    );
    let lookup = env.core.lookup_metadata(&lib, DUNE, None).unwrap();
    let source = |field: &str| lookup.field_sources.get(field).map(String::as_str);
    assert_eq!(source("description"), Some("Open Library"));
    assert_eq!(source("genres"), Some("Google Books"));
    assert_eq!(source("google identifier"), Some("Google Books"));
    let edit = BookEdit {
        description: Some(lookup.description.clone()),
        fetched_from: vec!["openlibrary".into()],
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, DUNE, &edit).unwrap();
    let fetched = env.core.book(&lib, DUNE).unwrap().metadata_fetched.unwrap();
    assert_eq!(fetched.sources, ["Open Library"]);
}

#[test]
fn a_cover_comes_from_the_source_that_the_user_names() {
    let env = Env::new();
    let lib = env.imported();
    let open_library_cover = books::cover_jpeg([200, 0, 0], [10, 10, 10]);
    let google_cover = books::cover_jpeg([0, 200, 0], [10, 10, 10]);
    env.on_open_library(&OpenLibraryBook {
        isbn: DUNE_ISBN,
        pages: None,
        cover: Some(7),
        description: "D.",
        subjects: &[],
    });
    env.http.on(
        Method::Get,
        "https://covers.openlibrary.org/b/id/7-L.jpg",
        Response::ok(open_library_cover.clone()),
    );
    env.http.on(
        Method::Get,
        "https://www.googleapis.com/books/v1/volumes",
        Response::ok(r#"{"totalItems":1,"items":[{"id":"g1","volumeInfo":{"title":"Dune","imageLinks":{"thumbnail":"https://books.google.com/books/content?id=g1"}}}]}"#),
    );
    env.http.on(
        Method::Get,
        "https://books.google.com/books/content?id=g1",
        Response::ok(google_cover.clone()),
    );
    let google = env
        .core
        .cover_image(&lib, DUNE, &fetch_from("google", None))
        .unwrap();
    assert_eq!(google.bytes, google_cover);
    let open_library = env
        .core
        .cover_image(&lib, DUNE, &fetch_from("openlibrary", None))
        .unwrap();
    assert_eq!(open_library.bytes, open_library_cover);
    assert!(
        env.core
            .cover_image(&lib, DUNE, &fetch_from("nowhere", None))
            .is_err()
    );
}

fn fetch_from(source: &str, query: Option<FetchQuery>) -> CoverSource {
    CoverSource::FetchFrom {
        source: source.into(),
        query,
    }
}

fn dune_without_isbn(env: &Env, lib: &LibraryId) {
    let edit = BookEdit {
        identifiers: [("isbn".to_owned(), None)].into(),
        ..BookEdit::default()
    };
    env.core.edit_details(lib, DUNE, &edit).unwrap();
    env.http.on(
        Method::Get,
        "https://www.googleapis.com/books/v1/volumes",
        Response::ok(r#"{"totalItems":1,"items":[{"id":"g1","volumeInfo":{"title":"Arrakis","pageCount":604,"imageLinks":{"thumbnail":"https://books.google.com/books/content?id=g1"}}}]}"#),
    );
    env.http.on(
        Method::Get,
        "https://books.google.com/books/content?id=g1",
        Response::ok(books::cover_jpeg([0, 200, 0], [10, 10, 10])),
    );
}

fn typed() -> FetchQuery {
    FetchQuery {
        title: "Arrakis".into(),
        authors: vec!["Anonymous".into()],
    }
}

fn searched_titles(env: &Env) -> Vec<String> {
    env.http
        .requests_to(Method::Get, "googleapis.com/books/v1/volumes?q=")
        .into_iter()
        .map(|r| r.url)
        .collect()
}

#[test]
fn fetch_details_searches_with_the_typed_title_and_authors() {
    let env = Env::new();
    let lib = env.imported();
    dune_without_isbn(&env, &lib);

    env.core
        .lookup_metadata(&lib, DUNE, Some(&typed()))
        .unwrap();

    let searched = searched_titles(&env);
    assert!(
        searched
            .iter()
            .any(|url| url.contains("q=intitle:Arrakis+inauthor:Anonymous")),
        "the sources search with the typed values: {searched:?}"
    );
    assert!(!searched.iter().any(|url| url.contains("intitle:Dune")));
    assert_eq!(env.core.book(&lib, DUNE).unwrap().row.title, "Dune");
}

#[test]
fn fetch_details_without_a_query_searches_with_the_stored_title() {
    let env = Env::new();
    let lib = env.imported();
    dune_without_isbn(&env, &lib);

    let unknown = env.core.lookup_metadata(&lib, DUNE, None);
    assert!(unknown.is_err(), "no source has a book with this title");

    assert!(
        searched_titles(&env)
            .iter()
            .any(|url| url.contains("q=intitle:Dune"))
    );
}

#[test]
fn a_blank_typed_title_searches_with_the_stored_title() {
    let env = Env::new();
    let lib = env.imported();
    dune_without_isbn(&env, &lib);
    let blank = FetchQuery {
        title: "  ".into(),
        authors: vec!["Anonymous".into()],
    };

    let unknown = env.core.lookup_metadata(&lib, DUNE, Some(&blank));
    assert!(unknown.is_err(), "no source has a book with this title");

    assert!(
        searched_titles(&env)
            .iter()
            .any(|url| url.contains("q=intitle:Dune+inauthor:Anonymous"))
    );
}

#[test]
fn fetch_a_cover_searches_with_the_typed_title_and_authors() {
    let env = Env::new();
    let lib = env.imported();
    dune_without_isbn(&env, &lib);

    let every_source = CoverSource::Fetch {
        query: Some(typed()),
    };
    env.core
        .cover_image(&lib, DUNE, &fetch_from("google", Some(typed())))
        .unwrap();
    env.core.cover_image(&lib, DUNE, &every_source).unwrap();

    let searched = searched_titles(&env);
    assert_eq!(searched.len(), 2, "{searched:?}");
    assert!(
        searched
            .iter()
            .all(|url| url.contains("q=intitle:Arrakis+inauthor:Anonymous")),
        "{searched:?}"
    );
}

fn highlight(env: &Env, lib: &LibraryId, quote: &str, note: Option<&str>) {
    let path = env.core.book_file(lib, PIRANESI).unwrap();
    let book = ryn_formats::BookText::open(&path).unwrap();
    let reader = env.core.open_reader(lib, PIRANESI).unwrap();
    let text = book.chapter(&reader.chapters[0]).unwrap().text();
    let at = text.find(quote).unwrap();
    let start = text[..at].chars().count() as u32;
    env.core
        .create_highlight(
            lib,
            PIRANESI,
            &NewHighlight {
                chapter: 0,
                start,
                end: start + quote.chars().count() as u32,
                color: HighlightColor::Blue,
                note: note.map(str::to_owned),
            },
        )
        .unwrap();
}

#[test]
fn the_notebook_finds_highlights_and_notes_by_their_text() {
    let env = Env::new();
    let lib = env.imported();
    highlight(
        &env,
        &lib,
        "My notes for the year filled two notebooks and part of a third.",
        Some("The Other keeps NOTES too."),
    );
    let hits = env.core.search_highlights(&lib, "notebooks").unwrap();
    let piranesi = hits.iter().find(|h| h.book == PIRANESI).unwrap();
    assert_eq!(piranesi.title, "Piranesi");
    assert_eq!(piranesi.annotations.len(), 1);
    assert!(piranesi.annotations[0].page.is_some());
    let by_note = env.core.search_highlights(&lib, "the other keeps").unwrap();
    assert_eq!(by_note.len(), 1);
    assert_eq!(by_note[0].book, PIRANESI);
    assert!(
        env.core
            .search_highlights(&lib, "zzz-nothing")
            .unwrap()
            .is_empty()
    );
    assert!(env.core.search_highlights(&lib, "").unwrap().is_empty());
}

#[test]
fn the_highlights_of_a_book_export_as_markdown_and_plain_text() {
    let env = Env::new();
    let lib = env.imported();
    highlight(
        &env,
        &lib,
        "My notes for the year filled two notebooks and part of a third.",
        Some("A note."),
    );
    let markdown = env
        .core
        .export_highlights(&lib, PIRANESI, ExportFormat::Markdown)
        .unwrap();
    assert_eq!(markdown.file_name, "Piranesi - Highlights.md");
    assert!(markdown.text.starts_with("# Piranesi\n"));
    assert!(
        markdown
            .text
            .contains("> My notes for the year filled two notebooks")
    );
    assert!(markdown.text.contains("\n- A note.\n"));
    let plain = env
        .core
        .export_highlights(&lib, PIRANESI, ExportFormat::PlainText)
        .unwrap();
    assert!(plain.text.contains("“My notes for the year"));
}

#[test]
fn the_accessibility_of_a_book_comes_from_the_publishers_epub_file() {
    let env = Env::new();
    let lib = env.imported();
    let with = env.file("with.epub", &ryn_fixtures::claims::epub_with_claims());
    let without = env.file("without.epub", &ryn_fixtures::claims::epub_without_claims());
    let with = env.core.add_books(&lib, &[with]).unwrap().added[0];
    let other = env.core.create_library("Plain").unwrap().id;
    let without = env.core.add_books(&other, &[without]).unwrap().added[0];
    let claims = env.core.book_accessibility(&lib, with).unwrap();
    assert_eq!(
        claims.certifier.as_deref(),
        Some(ryn_fixtures::claims::CERTIFIER)
    );
    assert_eq!(
        claims.conforms_to,
        ["EPUB Accessibility 1.1 - WCAG 2.2 Level AA"]
    );
    assert!(claims.features.iter().any(|f| f == "MathML"));
    assert_eq!(claims.summary_language.as_deref(), Some("en"));
    let plain = env.core.book_accessibility(&other, without).unwrap();
    assert!(plain.is_empty(), "{plain:?}");
    let mobi = env.file(
        "harbour.mobi",
        &books::mobi(
            &BookSpec::new("Harbour", "Ada Quay"),
            ryn_fixtures::MobiCompression::PalmDoc,
        ),
    );
    let converted = env.core.add_books(&lib, &[mobi]).unwrap().added[0];
    let detail = env.core.book(&lib, converted).unwrap();
    assert!(detail.reading_epub().is_some() && detail.publisher_epub().is_none());
    assert_eq!(
        env.core.book_accessibility(&lib, converted).unwrap(),
        ryn_api::BookAccessibility::default()
    );
}

#[test]
fn open_in_opens_the_file_that_it_names_for_a_comic_that_is_also_a_pdf() {
    let mut env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let data = data_folder(&env, &lib);
    let at = Timestamp(support::START);
    let book = BookId(1);
    let mut events = vec![ryn_store::Event::BookAdded {
        book,
        title: "Night Tram".into(),
        authors: vec!["Ines Okafor".into()],
        added_at: at,
    }];
    std::fs::create_dir_all(data.join("blobs")).unwrap();
    for (format, bytes) in [
        (Format::Cbz, books::cbz("Night Tram", "Ines Okafor", 3)),
        (
            Format::Pdf,
            books::pdf(&BookSpec::new("Night Tram", "Ines Okafor")),
        ),
    ] {
        let name = format!("{}.{}", ryn_hash::sha256_hex(&bytes), format.extension());
        std::fs::write(data.join("blobs").join(&name), &bytes).unwrap();
        events.push(ryn_store::Event::FormatAdded {
            book,
            format,
            blob: name.parse().unwrap(),
            size: bytes.len() as u64,
            original_name: None,
        });
    }
    support::write_records(&data, at, &events);
    env.restart();

    let detail = env.core.book(&lib, book).unwrap();
    assert_eq!(detail.files.len(), 2, "setup: neither file is converted");
    let named = ryn_view::book::shown_file(&detail).unwrap();
    assert_eq!(env.core.book_file(&lib, book).unwrap(), named.path);
}
