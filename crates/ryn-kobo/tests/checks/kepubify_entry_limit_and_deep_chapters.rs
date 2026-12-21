use std::io::Write;
use std::sync::mpsc;
use std::time::Duration;

use ryn_api::{AnnotationKind, HighlightColor};
use ryn_device::DeviceAnnotation;
use ryn_fixtures::books::{BookSpec, epub};
use ryn_formats::{BookText, ChapterText};
use ryn_kobo::kepub::capture;
use ryn_kobo::kepubify::{convert, convert_chapter};

/// The largest ZIP entry that `ryn_formats` reads from an EPUB (`MAX_ENTRY_SIZE` of
/// `crates/ryn-formats/src/epub.rs`).
const MAX_ENTRY_SIZE: u64 = 256 * 1024 * 1024;

/// An EPUB file in `dir` with one entry `name` that decompresses to more than
/// `MAX_ENTRY_SIZE` bytes, from a file of less than 2 MB.
fn bomb(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
    let path = dir.join("bomb.epub");
    let file = std::fs::File::create(&path).unwrap();
    let mut writer = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer.start_file(name, options).unwrap();
    let chunk = vec![0u8; 1 << 20];
    let mut written = 0u64;
    while written <= MAX_ENTRY_SIZE {
        writer.write_all(&chunk).unwrap();
        written += chunk.len() as u64;
    }
    writer.finish().unwrap();
    let size = std::fs::metadata(&path).unwrap().len();
    assert!(size < 2 * 1024 * 1024, "the bomb is {size} bytes");
    path
}

/// An entry over the limit that is not the package is left out, as in the reader (for
/// example, an unused font of 3 GB).
#[test]
fn fuzz_convert_leaves_out_an_entry_larger_than_the_epub_entry_limit() {
    let dir = tempfile::tempdir().unwrap();
    let path = bomb(dir.path(), "OEBPS/images/zeros.bin");
    let kepub = convert(&path).unwrap();
    let archive = zip::ZipArchive::new(std::io::Cursor::new(kepub)).unwrap();
    let names: Vec<&str> = archive.file_names().collect();
    assert_eq!(names, ["mimetype"]);
}

/// A package file over the limit fails the conversion: the KEPUB would be no book.
#[test]
fn fuzz_convert_refuses_a_package_file_larger_than_the_epub_entry_limit() {
    let dir = tempfile::tempdir().unwrap();
    let path = bomb(dir.path(), "OEBPS/content.opf");
    assert!(convert(&path).is_err());
}

#[test]
fn fuzz_convert_chapter_keeps_the_canonical_text_around_a_comment() {
    let html = "<html><body><svg><<!-- c -->b>x</svg></body></html>";
    let kepub = convert_chapter(html);
    assert_eq!(
        ChapterText::parse(&kepub).text(),
        ChapterText::parse(html).text(),
        "the KEPUB chapter: {kepub}"
    );
}

#[test]
fn fuzz_capture_with_points_ends_on_a_deeply_nested_chapter() {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Dune.epub");
        let mut spec = BookSpec::new("Dune", "Frank Herbert");
        spec.chapters = vec![vec!["Fear is the mind-killer.".to_string()]];
        std::fs::write(&path, epub(&spec)).unwrap();
        let book = BookText::open(&path).unwrap();
        let depth = 100_000;
        let mut html = String::from("<html><body>");
        html.push_str(&"<i>".repeat(depth));
        html.push_str(&"a".repeat(depth));
        html.push_str("</body></html>");
        let annotation = DeviceAnnotation {
            id: "h".into(),
            book_path: "Dune.epub".into(),
            on_card: false,
            kind: AnnotationKind::Highlight,
            text: "Fear".into(),
            note: None,
            chapter_title: None,
            chapter_index: Some(0),
            chapter_progress: 0.0,
            position: String::new(),
            created: None,
            modified: None,
            chapter_entry: Some("OEBPS/text/chapter1.xhtml".into()),
            start: None,
            end: None,
            color: Some(HighlightColor::Yellow),
            points: Some(("/1/4/2/1:0".into(), "/1/4/2/1:4".into())),
        };
        let captured = capture(&book, None, &annotation, Some(&html));
        let _ = sender.send(captured.is_some());
    });
    assert!(
        receiver.recv_timeout(Duration::from_secs(10)).is_ok(),
        "the capture did not end in 10 s"
    );
}
