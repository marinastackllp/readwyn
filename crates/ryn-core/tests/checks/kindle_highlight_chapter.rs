#[path = "../support/mod.rs"]
mod support;

use std::fs;
use std::path::PathBuf;

use ryn_api::calls::*;
use ryn_api::{BookId, HighlightColor, NewHighlight, SyncDirection};
use ryn_fixtures::kindle::{KindleBook, MbpEntry, kindle_mbp, write_kindle};
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, write_device};
use support::Env;

const DUNE: BookId = BookId(1);
const DUNE_PATH: &str = "documents/Dune - Frank Herbert.mobi";

fn kindle(env: &Env) -> PathBuf {
    env.paths.mount_roots[0].join("Kindle")
}

#[test]
fn a_kindle_highlight_gets_the_title_of_its_chapter() {
    let env = Env::new();
    let lib = env.imported();
    write_kindle(&kindle(&env), &[]);
    let report = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert_eq!(report.copied, [DUNE], "{report:?}");
    let path = kindle(&env).join(DUNE_PATH);
    let bytes = fs::read(&path).unwrap();
    let text = ryn_convert::mobi_text(&bytes).unwrap();
    let html = String::from_utf8(text.text.clone()).unwrap();

    let detail = env.core.book(&lib, DUNE).unwrap();
    let epub = ryn_formats::BookText::open(&detail.reading_epub().unwrap().path).unwrap();
    let chapter_path = epub.spine()[1].clone();
    let chapter_text = epub.chapter(&chapter_path).unwrap().text().to_owned();

    let word = "sand";
    let at = chapter_text.rfind(word).unwrap();
    let start = chapter_text[..at].chars().count() as u32;
    let mac = env
        .core
        .create_highlight(
            &lib,
            DUNE,
            &NewHighlight {
                chapter: 1,
                start,
                end: start + word.chars().count() as u32,
                color: HighlightColor::Yellow,
                note: None,
            },
        )
        .unwrap();
    assert!(
        mac.chapter_title.is_some(),
        "a Mac highlight in the second chapter has the title of its chapter"
    );

    let paragraph: String = chapter_text
        .split_whitespace()
        .take(3)
        .collect::<Vec<_>>()
        .join(" ");
    let at = html.find(&paragraph).unwrap() as u32;
    let mbp = kindle_mbp(
        "Dune",
        text.unique_id.unwrap(),
        at,
        1_790_000_000,
        &[MbpEntry::Highlight {
            start: at,
            end: at + paragraph.len() as u32,
            text: paragraph.clone(),
        }],
    );
    fs::write(path.with_extension("mbp"), mbp).unwrap();
    env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);

    let detail = env.core.book(&lib, DUNE).unwrap();
    let from_kindle = detail
        .annotations
        .iter()
        .find(|a| a.source == "kindle")
        .expect("the Kindle highlight");
    let anchor = from_kindle
        .anchor
        .as_ref()
        .expect("the sync placed the Kindle highlight in the library EPUB");
    assert_eq!(
        anchor.chapter, chapter_path,
        "the highlight is in the second chapter"
    );
    assert_eq!(
        from_kindle.chapter_title, mac.chapter_title,
        "the Kindle highlight is in the same chapter as the Mac highlight, but it has no \
         chapter title: the Notebook and the export show it under the title of the \
         chapter before it"
    );
}

#[test]
fn highlights_from_my_clippings_show_in_reading_order() {
    let env = Env::new();
    let lib = env.imported();
    let mut spec = ryn_fixtures::books::BookSpec::new("Red Rising", "Pierce Brown");
    spec.chapters = vec![
        vec![
            "I live for the dream that my children will be born free.".into(),
            "Break the chains.".into(),
        ],
        vec![
            "Man cannot be free if he does not know that he is a slave.".into(),
            "Hope is a dangerous thing.".into(),
        ],
    ];
    let file = env.file(
        "Red Rising - Pierce Brown.epub",
        &ryn_fixtures::books::epub(&spec),
    );
    let book = env.core.add_books(&lib, &[file]).unwrap().added[0];

    let mount = kindle(&env);
    fs::create_dir_all(mount.join("documents/Red Rising_ABCDEF0123456789.sdr")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/version.txt"), "Kindle 5.17.1").unwrap();
    fs::write(
        mount.join("documents/Red Rising_ABCDEF0123456789.kfx"),
        b"\xe0\x01\x00\xea not a MOBI book",
    )
    .unwrap();
    let entry = |location: &str, minute: u32, text: &str| {
        format!(
            "\u{feff}Red Rising (The Red Rising Trilogy, Book 1) (Brown, Pierce)\r\n\
             - Your Highlight on page 4 | Location {location} | Added on Monday, September 28, 2026 1:{minute:02}:00 AM\r\n\r\n\
             {text}\r\n==========\r\n"
        )
    };
    let clippings = [
        entry("30-31", 1, "Hope is a dangerous thing."),
        entry("10-11", 2, "Break the chains."),
    ]
    .concat();
    fs::write(mount.join("documents/My Clippings.txt"), clippings).unwrap();

    env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    let detail = env.core.book(&lib, book).unwrap();
    assert_eq!(detail.annotations.len(), 2, "{:?}", detail.annotations);
    for annotation in &detail.annotations {
        assert!(
            annotation.anchor.is_some(),
            "the sync found the place of the highlight in the library's EPUB: {annotation:?}"
        );
    }
    let texts: Vec<&str> = detail.annotations.iter().map(|a| a.text.as_str()).collect();
    assert_eq!(
        texts,
        ["Break the chains.", "Hope is a dangerous thing."],
        "the highlights of the book screen and the Notebook are in reading order"
    );
}

fn dune_with_a_kindle_highlight(env: &Env) -> (ryn_api::LibraryId, PathBuf) {
    let lib = env.imported();
    write_kindle(&kindle(env), &[]);
    let report = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert_eq!(report.copied, [DUNE], "{report:?}");
    let path = kindle(env).join(DUNE_PATH);
    let bytes = fs::read(&path).unwrap();
    let text = ryn_convert::mobi_text(&bytes).unwrap();
    let html = String::from_utf8(text.text.clone()).unwrap();
    let detail = env.core.book(&lib, DUNE).unwrap();
    let reading = detail.reading_epub().unwrap().path.clone();
    let epub = ryn_formats::BookText::open(&reading).unwrap();
    let chapter_text = epub.chapter(&epub.spine()[1]).unwrap().text().to_owned();
    let paragraph: String = chapter_text
        .split_whitespace()
        .take(3)
        .collect::<Vec<_>>()
        .join(" ");
    let at = html.find(&paragraph).unwrap() as u32;
    let mbp = kindle_mbp(
        "Dune",
        text.unique_id.unwrap(),
        at,
        1_790_000_000,
        &[MbpEntry::Highlight {
            start: at,
            end: at + paragraph.len() as u32,
            text: paragraph.clone(),
        }],
    );
    fs::write(path.with_extension("mbp"), mbp).unwrap();
    (lib, reading)
}

#[test]
fn a_sync_stops_when_the_folder_of_the_library_epub_is_gone() {
    let env = Env::new();
    let (lib, reading) = dune_with_a_kindle_highlight(&env);
    let preview = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::FromDevice)
        .unwrap();

    let blobs = reading.parent().unwrap().to_owned();
    let kept = blobs.with_extension("kept");
    fs::rename(&blobs, &kept).unwrap();
    let applied = env.core.apply_device_sync(
        &lib,
        preview.id,
        &ryn_api::SyncChoices {
            merge: true,
            unchecked: Vec::new(),
        },
    );
    fs::rename(&kept, &blobs).unwrap();

    let error = applied.unwrap_err();
    assert_eq!(error.message, ryn_api::fault::Fault::FolderGone.message());
    let detail = env.core.book(&lib, DUNE).unwrap();
    assert!(
        detail.annotations.iter().all(|a| a.source != "kindle"),
        "the sync saved the Kindle highlight without its chapter"
    );
}

#[test]
fn a_kindle_highlight_of_a_book_whose_library_file_is_gone_gets_its_place_when_the_file_is_back() {
    let env = Env::new();
    let (lib, reading) = dune_with_a_kindle_highlight(&env);
    let kept = reading.with_extension("kept");
    fs::rename(&reading, &kept).unwrap();
    let report = env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);
    assert_eq!(report.highlights_added, 1);
    fs::rename(&kept, &reading).unwrap();

    env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);
    let detail = env.core.book(&lib, DUNE).unwrap();
    let highlight = detail.annotations.iter().find(|a| a.source == "kindle");
    let highlight = highlight.expect("the Kindle highlight");
    assert!(highlight.anchor.is_some(), "{highlight:?}");
}

const IN_B: &str = "The last sentence of the second chapter is about the rain.";
const IN_C: &str = "The third chapter starts with a letter from the harbour.";

fn three_chapters() -> ryn_fixtures::books::BookSpec {
    let mut spec = ryn_fixtures::books::BookSpec::new("Harbour Letters", "Ann Author");
    spec.chapters = vec![
        vec![
            "The first chapter starts with a ship that nobody expected.".into(),
            "It ends when the ship leaves the harbour again at night.".into(),
        ],
        vec![
            "The second chapter starts in the kitchen of the old house.".into(),
            IN_B.into(),
        ],
        vec![
            IN_C.into(),
            "It ends with an answer that comes too late.".into(),
        ],
    ];
    spec
}

fn library_with_a_highlight_in_c(env: &Env) -> (ryn_api::LibraryId, BookId) {
    let lib = env.imported();
    let file = env.file(
        "Harbour.epub",
        &ryn_fixtures::books::epub(&three_chapters()),
    );
    let book = env.core.add_books(&lib, &[file]).unwrap().added[0];
    let path = env.core.book_file(&lib, book).unwrap();
    let epub = ryn_formats::BookText::open(&path).unwrap();
    let chapter = epub.chapter(&epub.spine()[2]).unwrap().text();
    let start = chapter[..chapter.find(IN_C).unwrap()].chars().count() as u32;
    let highlight = NewHighlight {
        chapter: 2,
        start,
        end: start + IN_C.chars().count() as u32,
        color: HighlightColor::Yellow,
        note: None,
    };
    env.core.create_highlight(&lib, book, &highlight).unwrap();
    (lib, book)
}

fn in_order(env: &Env, lib: &ryn_api::LibraryId, book: BookId) -> Vec<(String, Option<u32>)> {
    let detail = env.core.book(lib, book).unwrap();
    let annotations = detail.annotations.into_iter();
    annotations.map(|a| (a.text, a.chapter_index)).collect()
}

#[test]
fn a_kindle_highlight_of_a_book_with_a_title_page_shows_in_reading_order() {
    let env = Env::new();
    let (lib, book) = library_with_a_highlight_in_c(&env);
    let mut spec = three_chapters();
    spec.chapters
        .insert(0, vec!["Harbour Letters, a novel.".into()]);
    let mut mobi = KindleBook::new("documents/Harbour Letters - Ann Author.mobi", spec, 77);
    let start = mobi.position_of(IN_B, 0);
    let highlight = MbpEntry::Highlight {
        start,
        end: start + IN_B.len() as u32,
        text: IN_B.into(),
    };
    mobi.mbp = Some(kindle_mbp(
        "Harbour Letters",
        mobi.uid,
        start,
        1_790_000_000,
        &[highlight],
    ));
    write_kindle(&kindle(&env), &[mobi]);

    env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);

    let expected = [(IN_B.to_owned(), Some(1)), (IN_C.to_owned(), Some(2))];
    assert_eq!(in_order(&env, &lib, book), expected);
}

#[test]
fn a_kobo_highlight_of_a_book_with_a_title_page_shows_in_reading_order() {
    let env = Env::new();
    let (lib, book) = library_with_a_highlight_in_c(&env);
    let spec = three_chapters();
    let path = "Ann Author/Harbour Letters - Ann Author.kepub.epub";
    let mut kepub = KoboBook::new(path, "Harbour Letters", "Ann Author");
    kepub.opf_folder = Some("OEBPS".into());
    kepub.file = Some(ryn_fixtures::books::kepub(&spec, "OEBPS"));
    kepub.chapters = ["titlepage", "chapter1", "chapter2", "chapter3"]
        .map(|name| (format!("text/{name}.xhtml"), Some(name.to_owned())))
        .into();
    let (span, text) = ryn_fixtures::books::kepub_spans(&spec.chapters[1])[1][0].clone();
    assert_eq!(text.trim_end(), IN_B);
    let mut highlight = KoboHighlight::new("kobo-b", "text/chapter2.xhtml", IN_B, None);
    highlight.start = Some((span.clone(), 0));
    highlight.end = Some((span, IN_B.chars().count() as u32));
    kepub.highlights = vec![highlight];
    write_device(&env.kobo(), &[kepub]);

    env.sync(&lib, SyncDirection::FromDevice);

    let expected = [(IN_B.to_owned(), Some(1)), (IN_C.to_owned(), Some(2))];
    assert_eq!(in_order(&env, &lib, book), expected);
}
