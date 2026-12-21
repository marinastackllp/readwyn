//! `docs/conversion/ebook.md` section 9: the MOBI 6 writer on the 10 source EPUBs of the
//! round trips (section 3.3). They hold footnotes, images, tables, poetry, deep tables of
//! contents, and Tamil text, and two of them are larger than 2 MB.
//!
//! For each source EPUB:
//!
//! - Each section of the text stream has the canonical text of its spine document.
//! - Readwyn's own converter reads the MOBI 6 file back to an EPUB 3 with the same
//!   canonical text.
//! - Each internal link of the EPUB reaches the same text position as a `filepos` link.
//! - The cover is the cover, and each image is in the file byte for byte, or re-encoded
//!   as a JPEG that a Kindle shows.
//!
//! `ebook_convert_reads_the_mobi6` runs calibre's `ebook-convert` as a black box. It is
//! ignored by default; run it with `cargo test -p ryn-convert --test mobi_out -- --ignored`.

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use ryn_convert::{MobiMeta, MobiOutput, epub_to_mobi6};
use ryn_formats::{BookText, ChapterText};
use support::{difference, parallel, source_epubs};

/// The uncompressed text stream of a MOBI 6 file: the text records without their
/// trailing entries, decompressed, cut to the text length.
fn text_stream(bytes: &[u8]) -> Vec<u8> {
    let be16 = |at: usize| usize::from(ryn_parse::bytes::be_u16(bytes, at).unwrap());
    let be32 = |data: &[u8], at: usize| ryn_parse::bytes::be_u32(data, at).unwrap() as usize;
    let count = be16(76);
    let offsets: Vec<usize> = (0..count)
        .map(|i| be32(bytes, 78 + i * 8))
        .chain([bytes.len()])
        .collect();
    let record = |i: usize| &bytes[offsets[i]..offsets[i + 1]];
    let record0 = record(0);
    let length = be32(record0, 4);
    let records = usize::from(u16::from_be_bytes([record0[8], record0[9]]));
    let flags = u16::from_be_bytes([record0[0xF2], record0[0xF3]]);
    let mut text = Vec::with_capacity(length);
    for i in 1..=records {
        let r = record(i);
        let trailing = ryn_formats::trailing_entries_size(r, flags).unwrap();
        text.extend(ryn_formats::palmdoc_decompress(&r[..r.len() - trailing]).unwrap());
    }
    text.truncate(length);
    text
}

fn spine_texts(path: &Path) -> Vec<(String, String)> {
    let book = BookText::open(path).unwrap();
    book.spine()
        .iter()
        .map(|p| {
            (
                p.clone(),
                book.chapter(p).map(|c| c.text()).unwrap_or_default(),
            )
        })
        .collect()
}

/// The canonical text of a book: the texts of its documents with text, joined by one
/// space.
fn book_text(chapters: &[(String, String)]) -> String {
    chapters
        .iter()
        .map(|(_, t)| t.as_str())
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn write(path: &Path) -> (MobiOutput, Duration) {
    let meta = MobiMeta::from_epub(path).unwrap();
    let started = Instant::now();
    let output = epub_to_mobi6(path, &meta).unwrap();
    (output, started.elapsed())
}

fn check(path: &Path) -> Vec<String> {
    let mut failures = Vec::new();
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    let (output, took) = write(path);
    let size = std::fs::metadata(path).unwrap().len();
    eprintln!(
        "{name}: {size} bytes of EPUB, {} bytes of MOBI 6, {} ms",
        output.bytes.len(),
        took.as_millis()
    );
    // A 2 MB EPUB converts in well under a second in a release build.
    if !cfg!(debug_assertions) && size <= 3_000_000 && took > Duration::from_millis(500) {
        failures.push(format!("{name}: took {} ms", took.as_millis()));
    }

    let chapters = spine_texts(path);
    let stream = text_stream(&output.bytes);
    let names: Vec<&String> = output.sections.iter().map(|s| &s.chapter).collect();
    let spine: Vec<&String> = chapters.iter().map(|(p, _)| p).collect();
    if names != spine {
        failures.push(format!("{name}: the sections do not follow the spine"));
    }
    for (section, (chapter, text)) in output.sections.iter().zip(&chapters) {
        let html = String::from_utf8_lossy(&stream[section.start as usize..section.end as usize]);
        if let Some(d) = difference(text, &ChapterText::parse(&html).text()) {
            failures.push(format!("{name}: the section of {chapter} differs {d}"));
        }
    }

    let conversion = ryn_convert::convert(&output.bytes).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let back = dir.path().join("back.epub");
    std::fs::write(&back, &conversion.epub).unwrap();
    if let Some(d) = difference(&book_text(&chapters), &book_text(&spine_texts(&back))) {
        failures.push(format!("{name}: the converted EPUB 3 differs {d}"));
    }

    let source = ryn_convert::inspect::epub(path).unwrap();
    let written = ryn_convert::inspect::original(&output.bytes).unwrap();
    if let Some(d) = difference(&source.text, &written.text) {
        failures.push(format!("{name}: the text of the MOBI 6 differs {d}"));
    }
    let missing: Vec<&(usize, usize)> = source
        .links
        .iter()
        .filter(|l| !written.links.contains(l))
        .collect();
    if !missing.is_empty() {
        failures.push(format!(
            "{name}: {} of {} links do not reach the same position, for example {:?}",
            missing.len(),
            source.links.len(),
            &missing[..missing.len().min(3)]
        ));
    }
    if source.cover.is_some() && written.cover.is_none() {
        failures.push(format!("{name}: the cover is not marked as the cover"));
    }
    for image in &written.images {
        let kept = source.images.contains(image);
        if !kept && !(image.starts_with(&[0xFF, 0xD8, 0xFF]) && image.len() <= 127 * 1024) {
            failures.push(format!(
                "{name}: an image is neither kept nor a JPEG that fits"
            ));
        }
    }
    failures
}

#[test]
fn every_source_epub_converts_to_mobi6_with_the_same_text() {
    let Some(entries) = source_epubs() else {
        return;
    };
    assert_eq!(entries.len(), 10);
    let failures: Vec<String> = parallel(&entries, |entry| check(&entry.path()))
        .into_iter()
        .flatten()
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// calibre's `ebook-convert` reads the MOBI 6 file as a black box: the EPUB that it
/// writes has the canonical text of the source EPUB. calibre writes block boundaries
/// in its own way, so the comparison ignores whitespace.
#[test]
#[ignore = "on request, the tools of the Mac: runs ebook-convert of calibre; run with --ignored"]
fn ebook_convert_reads_the_mobi6() {
    let tool = Path::new("/opt/homebrew/bin/ebook-convert");
    assert!(tool.exists(), "calibre is not installed");
    let words = |text: &str| -> String { text.split_whitespace().collect::<Vec<_>>().join(" ") };
    let Some(entries) = source_epubs() else {
        return;
    };
    let failures: Vec<String> = parallel(&entries, |entry| {
        let path = entry.path();
        let (output, _) = write(&path);
        let dir = tempfile::tempdir().unwrap();
        // The MOBI 6 file stays in the cache for a look with other tools.
        let mobi = support::cache().join(format!("mobi6-{}.mobi", support::sha256(&entry.bytes())));
        let epub = dir.path().join("book.epub");
        support::write_atomic(&mobi, &output.bytes);
        let run = support::with_slot(|| {
            std::process::Command::new(tool)
                .arg(&mobi)
                .arg(&epub)
                .output()
                .unwrap()
        });
        if !run.status.success() {
            return Some(format!(
                "{}: ebook-convert failed: {}",
                entry.file,
                String::from_utf8_lossy(&run.stderr)
            ));
        }
        let source = ryn_convert::inspect::epub(&path).unwrap();
        let read = ryn_convert::inspect::epub(&epub).unwrap();
        let same = difference(&words(&source.text), &words(&read.text));
        eprintln!(
            "{}: ebook-convert read {} characters, {} images; {}",
            entry.file,
            read.text.chars().count(),
            read.images.len(),
            same.as_deref().unwrap_or("the same text")
        );
        same.map(|d| format!("{}: the text differs {d}", entry.file))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
