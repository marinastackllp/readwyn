use crate::support;

use std::path::PathBuf;

use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookId, Format, LibraryId, Timestamp};
use ryn_fixtures::books::{BookSpec, MobiCompression};

fn spec(title: &str) -> BookSpec {
    let mut spec = BookSpec::new(title, "Ada Brook");
    spec.chapters = vec![
        ryn_fixtures::books::paragraphs(6, 40, "harbour"),
        ryn_fixtures::books::paragraphs(6, 40, "lantern"),
    ];
    spec
}

fn unconverted(env: &mut Env, with_blob: bool) -> (LibraryId, PathBuf, Vec<u8>) {
    let lib = env.core.create_library("Library").unwrap().id;
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    let mobi = ryn_fixtures::books::mobi(&spec("The Lantern Shore"), MobiCompression::PalmDoc);
    let hash = ryn_hash::sha256_hex(&mobi);
    std::fs::create_dir_all(data.join("blobs")).unwrap();
    let path = data.join(format!("blobs/{hash}.mobi"));
    if with_blob {
        std::fs::write(&path, &mobi).unwrap();
    }
    let blob: ryn_store::BlobRef = format!("{hash}.mobi").parse().unwrap();
    let at = Timestamp(support::START);
    let events = [
        ryn_store::Event::BookAdded {
            book: BookId(1),
            title: "The Lantern Shore".into(),
            authors: vec!["Ada Brook".into()],
            added_at: at,
        },
        ryn_store::Event::FormatAdded {
            book: BookId(1),
            format: Format::Mobi,
            blob,
            size: mobi.len() as u64,
            original_name: Some("The Lantern Shore.mobi".into()),
        },
    ];
    support::write_records(&data, at, &events);
    env.restart();
    (lib, path, mobi)
}

#[test]
fn a_book_file_that_is_gone_gives_the_message_of_the_fault() {
    let env = Env::new();
    let lib = env.core.create_library("Library").unwrap().id;
    let incoming = env.dir.path().join("incoming");
    std::fs::create_dir_all(&incoming).unwrap();
    for name in ["gone.mobi", "gone.pdf"] {
        let report = env.core.add_books(&lib, &[incoming.join(name)]).unwrap();
        assert_eq!(
            report
                .failed
                .first()
                .map(|(_, error)| error.message.as_str()),
            Some(ryn_text::text!("fault-file-gone")),
            "{name}"
        );
        assert!(report.added.is_empty());
    }
}

#[test]
fn an_original_that_does_not_read_is_converted_at_the_retry() {
    let mut env = Env::new();
    let (lib, path, mobi) = unconverted(&mut env, false);
    let error = env.core.convert_library(&lib).unwrap_err();
    assert_eq!(error.message, ryn_text::text!("fault-file-gone"));
    assert!(!env.core.book(&lib, BookId(1)).unwrap().row.readable);

    std::fs::write(&path, &mobi).unwrap();
    let report = env.core.convert_library(&lib).unwrap();
    assert_eq!(report.converted, [BookId(1)]);
    assert!(report.failed.is_empty());
    assert!(env.core.book(&lib, BookId(1)).unwrap().row.readable);
}

#[test]
fn a_converted_book_has_the_voice_of_its_converted_text() {
    let mut env = Env::new();
    let (lib, _, _) = unconverted(&mut env, true);
    let report = env.core.convert_library(&lib).unwrap();
    assert_eq!(report.converted, [BookId(1)]);
    let voice = env.core.book(&lib, BookId(1)).unwrap().voice;
    assert_eq!(voice.automatic.as_deref(), Some("en-GB"), "{voice:?}");
    assert_eq!(env.core.book_voice(&lib, BookId(1)).unwrap(), voice);
    env.restart();
    assert_eq!(env.core.book(&lib, BookId(1)).unwrap().voice, voice);
}

#[test]
fn an_original_that_is_gone_does_not_stop_the_conversion_of_the_other_books() {
    let mut env = Env::new();
    let (lib, path, mobi) = unconverted(&mut env, false);
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    let second = ryn_fixtures::books::mobi(&spec("The Salt Road"), MobiCompression::PalmDoc);
    let name = format!("{}.mobi", ryn_hash::sha256_hex(&second));
    std::fs::write(data.join("blobs").join(&name), &second).unwrap();
    let at = Timestamp(support::START);
    let events = [
        ryn_store::Event::BookAdded {
            book: BookId(2),
            title: "The Salt Road".into(),
            authors: vec!["Ada Brook".into()],
            added_at: at,
        },
        ryn_store::Event::FormatAdded {
            book: BookId(2),
            format: Format::Mobi,
            blob: name.parse().unwrap(),
            size: second.len() as u64,
            original_name: Some("The Salt Road.mobi".into()),
        },
    ];
    support::write_records(&data, at, &events);
    env.restart();

    let error = env.core.convert_library(&lib).unwrap_err();
    assert_eq!(error.message, ryn_text::text!("fault-file-gone"));
    let readable = |env: &Env, book| env.core.book(&lib, BookId(book)).unwrap().row.readable;
    assert!(!readable(&env, 1));
    assert!(readable(&env, 2), "the book after the lost file");

    std::fs::write(&path, &mobi).unwrap();
    let report = env.core.convert_library(&lib).unwrap();
    assert_eq!(report.converted, [BookId(1)]);
    assert!(readable(&env, 1));
}

#[test]
fn a_word_count_and_the_accessibility_of_a_file_that_is_gone_give_the_message_of_the_fault() {
    let env = Env::new();
    let lib = env.core.create_library("Library").unwrap().id;
    let file = env.file("harbour.epub", &ryn_fixtures::books::epub(&spec("Harbour")));
    let book = env.core.add_books(&lib, &[file]).unwrap().added[0];
    let detail = env.core.book(&lib, book).unwrap();
    for file in &detail.files {
        std::fs::remove_file(&file.path).unwrap();
    }
    for error in [
        env.core.count_words(&lib, book).unwrap_err(),
        env.core.book_accessibility(&lib, book).unwrap_err(),
    ] {
        assert_eq!(error.message, ryn_text::text!("fault-file-gone"));
    }
}
