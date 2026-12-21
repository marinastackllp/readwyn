#![allow(dead_code)]

pub mod builders;

use std::path::PathBuf;

use ryn_fixtures::books::{BookSpec, cover_jpeg, paragraphs};

/// Writes `bytes` to `name` in a new temporary directory. Keep the directory alive
/// while the file is in use.
pub fn write_temp(name: &str, bytes: &[u8]) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let path = dir.path().join(name);
    std::fs::write(&path, bytes).expect("the file writes");
    (dir, path)
}

/// An English book with all metadata fields and a cover.
pub fn full_spec() -> BookSpec {
    let mut spec = BookSpec::new("The Left Hand of Darkness", "Ursula K. Le Guin");
    spec.authors.push("Second Author".to_owned());
    spec.isbn = Some("978-0-306-40615-7".to_owned());
    spec.description = Some("A story about Gethen & its people.".to_owned());
    spec.publisher = Some("Ace Books".to_owned());
    spec.date = Some("1969-03-01".to_owned());
    spec.series = Some(("Hainish Cycle".to_owned(), 4.5));
    spec.subjects = vec!["Science Fiction".to_owned(), "Classics".to_owned()];
    spec.chapters = vec![
        vec![
            "Winter is a world.".to_owned(),
            "Genly Ai arrives.".to_owned(),
        ],
        vec!["The king is pregnant.".to_owned()],
    ];
    spec.cover = Some(cover_jpeg([200, 30, 30], [20, 20, 160]));
    spec
}

pub fn tamil_spec() -> BookSpec {
    let mut spec = BookSpec::new("அறம்", "ஜெயமோகன்");
    spec.language = "ta".to_owned();
    spec.chapters = vec![
        vec![
            "அறம் என்பது ஒரு சிறுகதைத் தொகுப்பு.".to_owned(),
            "இந்தக் கதைகள் உண்மை மனிதர்களைப் பற்றியவை.".to_owned(),
        ],
        vec!["ஜெயமோகன் எழுதிய நூல்கள் பல.".to_owned()],
    ];
    spec
}

/// A book with several chapters and several thousand words, so that a MOBI file spans
/// several 4096-byte text records.
pub fn long_spec() -> BookSpec {
    let mut spec = BookSpec::new("A Long Book", "Some Author");
    spec.chapters = (0..6)
        .map(|chapter| {
            let mut paras = paragraphs(20, 60, "word");
            paras.push(format!("Chapter {chapter} ends here, with punctuation!"));
            paras
        })
        .collect();
    spec
}
