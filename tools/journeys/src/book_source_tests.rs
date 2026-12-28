use std::collections::BTreeSet;

use ryn_api::{BookId, Format, Timestamp};
use ryn_store::Event;
use ryn_store::blob::BlobStore;
use ryn_store::log::encode_line;

use super::*;
use crate::journey::{Journey, Verb};

#[test]
fn each_sample_book_has_its_own_title_in_the_order_of_the_alphabet() {
    let titles: Vec<String> = (1..=MOST_BOOKS).map(title).collect();
    let sorted: BTreeSet<&String> = titles.iter().collect();
    assert_eq!(sorted.len(), MOST_BOOKS);
    assert!(titles.iter().eq(sorted));
    assert!(titles.len() >= 100);
}

#[test]
fn a_sample_book_has_the_facts_that_the_book_list_needs() {
    let spec = spec_of(7);
    assert_eq!(spec.title, "The Amber Lighthouse");
    assert_eq!(spec.chapters[0][0], "Here begins The Amber Lighthouse.");
    assert!(spec.description.is_some() && spec.cover.is_some() && spec.identifier.is_some());
    assert_ne!(epub(&spec_of(7)), epub(&spec_of(8)));
}

fn journey(section: &str, steps: &str) -> Result<Journey> {
    Journey::parse(&format!(
        r#"{{"id": "x", "about": "x", {section} "steps": [{{"name": "start", "start": {{}}}}, {steps}]}}"#
    ))
}

const SECTION: &str = r#""book_source": {"books": 3},"#;

#[test]
fn a_step_for_each_book_becomes_one_step_for_each_book() {
    let each = r#"{"for_each_book": {"from": 2, "to": 3, "steps": [
        {"name": "read", "see": {"role": "text", "name": {"text": "{first-words}"}}},
        {"name": "next", "key": {"keys": "right"}}]}}"#;
    let journey = journey(SECTION, each).unwrap();
    let names: Vec<&str> = journey.steps.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "start",
            "read (The Amber Clockmaker)",
            "next (The Amber Clockmaker)",
            "read (The Amber Compass)",
            "next (The Amber Compass)",
        ]
    );
    let Verb::See(target) = &journey.steps[3].verb else {
        panic!("{:?}", journey.steps[3]);
    };
    let shown = format!("{:?}", target.name);
    assert!(shown.contains("Here begins The Amber Compass."), "{shown}");
}

#[test]
fn an_order_needs_a_section_and_a_book_that_exists() {
    let order = |order: &str| format!(r#"{{"name": "server", "book_server": {order}}}"#);
    let publish = order(r#"{"publish": 3}"#);
    assert!(journey(SECTION, &publish).is_ok());
    let error = journey("", &publish).unwrap_err();
    assert!(error.contains("needs a book_source section"), "{error}");
    for (wrong, words) in [
        (r#"{"publish": 4}"#, "has 3 books, not 4"),
        (r#"{"damage": 0}"#, "has no book 0"),
        (r#"{"pace": 0}"#, "above 0"),
    ] {
        let error = journey(SECTION, &order(wrong)).unwrap_err();
        assert!(error.contains(words), "{error}");
    }
}

fn source(folder: &Path, files: &[&str]) -> Source {
    let entries = files.iter().zip(1..).map(|(file, number)| Entry {
        title: title(number),
        epub: File {
            sha256: ryn_hash::sha256_hex(file.as_bytes()),
        },
    });
    let library = folder.join("library");
    std::fs::create_dir_all(library.join("log")).unwrap();
    std::fs::write(
        folder.join("libraries.json"),
        serde_json::json!({"libraries": [{"data_folder": library}]}).to_string(),
    )
    .unwrap();
    let blobs = BlobStore::new(library.join("blobs"));
    let mut log = String::new();
    for (file, book) in files.iter().zip(1..) {
        let blob = blobs.put_bytes(file.as_bytes(), "epub").unwrap();
        let copy = blobs.put_bytes(format!("the copy of {file}").as_bytes(), "epub");
        let events = [
            Event::FormatAdded {
                book: BookId(book),
                format: Format::Epub,
                blob: blob.clone(),
                size: 1,
                original_name: None,
            },
            Event::ConversionAdded {
                book: BookId(book),
                source: blob,
                blob: copy.unwrap(),
                size: 1,
                converter: 1,
                notes: Vec::new(),
            },
        ];
        for event in events {
            let seq = log.lines().count() as u64 + 1;
            log.push_str(&encode_line(seq, Timestamp(1000), "owner-1", &event));
        }
    }
    std::fs::write(library.join("log/000001.jsonl"), log).unwrap();
    Source {
        server: BookServer::new(),
        folder: tempfile::tempdir().unwrap(),
        samples: Vec::new(),
        published: entries.collect(),
    }
}

#[test]
fn the_check_finds_a_doubled_a_missing_and_a_damaged_book() {
    let app = tempfile::tempdir().unwrap();
    let source = source(app.path(), &["a", "b"]);
    let check = |titles: &[String]| source.check(&Holds { books: 2 }, titles, app.path());
    let whole = [title(2), title(1)];
    assert!(check(&whole).is_ok());
    let error = check(&[title(1), title(2), title(2)]).unwrap_err();
    assert!(
        error.contains("too many: [The Amber Clockmaker]"),
        "{error}"
    );
    let error = check(&[title(1)]).unwrap_err();
    assert!(error.contains("missing: [The Amber Clockmaker]"), "{error}");
    let blob = format!("library/blobs/{}.epub", ryn_hash::sha256_hex(b"a"));
    std::fs::write(app.path().join(blob), "damaged").unwrap();
    let error = check(&whole).unwrap_err();
    assert!(error.contains("the files by SHA-256"), "{error}");
}

#[test]
fn a_wrong_file_is_a_whole_book_that_only_its_sha256_tells_from_the_right_one() {
    let right = epub(&spec_of(1));
    let wrong = wrong_file(right.clone());
    assert_eq!(wrong.len(), right.len());
    assert_ne!(ryn_hash::sha256_hex(&wrong), ryn_hash::sha256_hex(&right));
    let read = |bytes: Vec<u8>| {
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        (0..zip.len())
            .map(|n| {
                let mut file = zip.by_index(n).unwrap();
                let mut content = Vec::new();
                std::io::Read::read_to_end(&mut file, &mut content).unwrap();
                (file.name().to_owned(), content)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(read(wrong), read(right));
}
