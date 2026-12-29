use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{
    BookId, Format, HighlightColor, LibraryId, MergeRequest, NewHighlight, SeriesRef, SplitPart,
    SplitRequest,
};
use ryn_fixtures::books::{self, BookSpec};

const PNG: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0x0D, b'I', b'H', b'D', b'R', 0, 0, 0,
    1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1F, 0x15, 0xC4, 0x89, 0, 0, 0, 0x0D, b'I', b'D', b'A', b'T',
    0x78, 0x9C, 0x63, 0xF8, 0xCF, 0xC0, 0xF0, 0x1F, 0, 0x05, 0x00, 0x01, 0xFF, 0x89, 0x99, 0x3D,
    0x1D, 0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82,
];

fn spec(title: &str, author: &str, word: &str) -> BookSpec {
    let mut spec = BookSpec::new(title, author);
    spec.chapters = vec![
        books::paragraphs(4, 30, word),
        books::paragraphs(3, 30, word),
    ];
    spec.toc = vec![(0, "Chapter 1".into()), (1, "Chapter 2".into())];
    spec
}

fn library(env: &Env) -> (LibraryId, BookId, BookId) {
    let lib = env.core.create_library("Main").unwrap().id;
    let mut first = spec("Leviathan Wakes", "James S. A. Corey", "alpha");
    first.cover = Some(PNG.to_vec());
    let second = spec("Caliban's War", "Daniel Abraham", "beta");
    let files = [
        env.file("a.epub", &books::epub(&first)),
        env.file("b.epub", &books::epub(&second)),
    ];
    let added = env.core.add_books(&lib, &files).unwrap().added;
    (lib, added[0], added[1])
}

fn text(env: &Env, lib: &LibraryId, book: BookId) -> String {
    let detail = env.core.book(lib, book).unwrap();
    let epub = detail.reading_epub().unwrap();
    ryn_formats::extract_text(&epub.path, Format::Epub).unwrap()
}

fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn merge_request(a: BookId, b: BookId) -> MergeRequest {
    MergeRequest {
        books: vec![a, b],
        title: "The Expanse 1\u{2013}2".into(),
        authors: vec!["James S. A. Corey".into(), "Daniel Abraham".into()],
        series: Some(SeriesRef {
            name: "The Expanse Omnibus".into(),
            index: 1.0,
        }),
        cover: Some(a),
        cover_pages: false,
        remove_books: false,
    }
}

#[test]
fn a_merge_adds_a_new_book_and_the_merged_books_keep_their_reading_data() {
    let env = Env::new();
    let (lib, a, b) = library(&env);
    env.core.record_progress(&lib, a, 40.0).unwrap();
    env.core
        .create_highlight(
            &lib,
            a,
            &NewHighlight {
                chapter: 0,
                start: 0,
                end: 5,
                color: HighlightColor::Yellow,
                note: None,
            },
        )
        .unwrap();
    let report = env.core.merge_books(&lib, &merge_request(a, b)).unwrap();
    let merged = env.core.book(&lib, report.book).unwrap();
    assert_eq!(merged.row.title, "The Expanse 1\u{2013}2");
    assert_eq!(merged.row.authors, ["James S. A. Corey", "Daniel Abraham"]);
    assert_eq!(
        merged.row.series.as_ref().unwrap().name,
        "The Expanse Omnibus"
    );
    assert!(merged.row.readable);
    assert!(merged.row.cover_path.is_some());
    assert_eq!(merged.files.len(), 1);
    assert_eq!(merged.files[0].format, Format::Epub);
    assert!(merged.word_count.unwrap() > 0);
    assert!(merged.annotations.is_empty());
    assert_eq!(merged.row.percent_read, None);
    assert_eq!(
        words(&text(&env, &lib, report.book)),
        words(&format!("{} {}", text(&env, &lib, a), text(&env, &lib, b)))
    );
    let first = env.core.book(&lib, a).unwrap();
    assert_eq!(first.annotations.len(), 1);
    assert_eq!(first.row.percent_read, Some(40.0));
    assert!(env.core.book(&lib, b).is_ok());
}

#[test]
fn remove_the_merged_books_takes_them_out_in_the_same_write() {
    let env = Env::new();
    let (lib, a, b) = library(&env);
    let request = MergeRequest {
        remove_books: true,
        cover: None,
        ..merge_request(a, b)
    };
    let folder = env.core.libraries().unwrap()[0].data_folder.clone();
    let last_time = || {
        let segments = ryn_store::log::read_all(&folder.join("log")).unwrap();
        segments.last().unwrap().records.last().unwrap().ts
    };
    let before = last_time();
    let report = env.core.merge_books(&lib, &request).unwrap();
    let segments = ryn_store::log::read_all(&folder.join("log")).unwrap();
    let mut times: Vec<_> = segments
        .iter()
        .flat_map(|s| &s.records)
        .map(|r| r.ts)
        .filter(|&ts| ts > before)
        .collect();
    times.dedup();
    assert_eq!(
        times.len(),
        1,
        "one write adds the new book and removes the others"
    );
    assert!(env.core.book(&lib, a).is_err());
    assert!(env.core.book(&lib, b).is_err());
    let merged = env.core.book(&lib, report.book).unwrap();
    assert!(merged.row.cover_path.is_none());
}

#[test]
fn a_merged_book_splits_back_into_its_books() {
    let env = Env::new();
    let (lib, a, b) = library(&env);
    let merged = env
        .core
        .merge_books(
            &lib,
            &MergeRequest {
                cover_pages: true,
                ..merge_request(a, b)
            },
        )
        .unwrap()
        .book;
    let outline = env.core.split_outline(&lib, merged).unwrap();
    let labels: Vec<(&str, u32)> = outline
        .entries
        .iter()
        .map(|e| (e.label.as_str(), e.depth))
        .collect();
    assert_eq!(
        labels,
        [
            ("Leviathan Wakes", 0),
            ("Chapter 1", 1),
            ("Chapter 2", 1),
            ("Caliban's War", 0),
            ("Chapter 1", 1),
            ("Chapter 2", 1),
        ]
    );
    assert_eq!(outline.words, 7 * 30 * 2);
    assert_eq!(outline.entries[3].words_before, 7 * 30);
    let report = env
        .core
        .split_book(
            &lib,
            &SplitRequest {
                book: merged,
                parts: vec![
                    SplitPart {
                        entry: 0,
                        title: "Leviathan Wakes".into(),
                    },
                    SplitPart {
                        entry: 3,
                        title: "Caliban's War (again)".into(),
                    },
                ],
                remove_book: true,
            },
        )
        .unwrap();
    assert_eq!(report.books.len(), 2);
    assert!(env.core.book(&lib, merged).is_err());
    let one = env.core.book(&lib, report.books[0]).unwrap();
    let two = env.core.book(&lib, report.books[1]).unwrap();
    assert_eq!(two.row.title, "Caliban's War (again)");
    assert_eq!(one.row.authors, ["James S. A. Corey", "Daniel Abraham"]);
    assert!(one.row.cover_path.is_none());
    assert_eq!(
        words(&text(&env, &lib, report.books[0])),
        words(&text(&env, &lib, a))
    );
    assert_eq!(
        words(&text(&env, &lib, report.books[1])),
        words(&text(&env, &lib, b))
    );
}

#[test]
fn the_new_books_of_a_book_without_an_author_have_no_author_in_their_epubs() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let file = env.file("a.epub", &books::epub(&spec("Beowulf", "", "alpha")));
    let source = env.core.add_books(&lib, &[file]).unwrap().added[0];
    let request = SplitRequest {
        book: source,
        parts: vec![SplitPart {
            entry: 1,
            title: "Part Two".into(),
        }],
        remove_book: false,
    };
    let made = env.core.split_book(&lib, &request).unwrap().books[0];
    let detail = env.core.book(&lib, made).unwrap();
    assert_eq!(detail.row.authors, ["Unknown"]);
    let epub = &detail.reading_epub().unwrap().path;
    let metadata = ryn_formats::read_metadata(epub, Format::Epub).unwrap();
    assert!(metadata.authors.is_empty(), "{:?}", metadata.authors);
}

#[test]
fn a_book_without_an_epub_does_not_merge() {
    let env = Env::new();
    let (lib, a, _) = library(&env);
    let comic = env.file("saga.cbz", &books::cbz("Saga", "Brian K. Vaughan", 1));
    let comic = env.core.add_books(&lib, &[comic]).unwrap().added[0];
    let merge = |other| {
        env.core
            .merge_books(&lib, &merge_request(a, other))
            .unwrap_err()
    };
    assert_eq!(
        merge(comic).message,
        ryn_text::text!("core-omnibus-comic", title = "Saga")
    );
    assert_eq!(merge(BookId(999)).kind, ryn_api::ErrorKind::NotFound);
}
