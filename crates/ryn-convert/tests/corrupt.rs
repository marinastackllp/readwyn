//! `docs/conversion/ebook.md` section 4.2: a corrupt file gives the defined
//! fallback, and the converter does not crash.
//!
//! The fallback: the conversion returns an error, and import keeps the original file
//! without a converted EPUB 3 (`crates/ryn-core/tests/checks/conversion.rs`). For a combo file
//! whose KF8 part is corrupt, the conversion uses the MOBI 6 part and says so in its
//! notes.

mod support;

use ryn_convert::{ConvertError, SourceKind, convert};
use support::writers::{Output, Writer};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

fn fixture_epub(dir: &std::path::Path) -> std::path::PathBuf {
    let mut spec = ryn_fixtures::books::BookSpec::new("Corrupt Check", "An Author");
    spec.chapters = vec![
        ryn_fixtures::books::paragraphs(30, 40, "alpha"),
        ryn_fixtures::books::paragraphs(30, 40, "beta"),
    ];
    let path = dir.join("book.epub");
    std::fs::write(&path, ryn_fixtures::books::epub(&spec)).unwrap();
    path
}

/// Variants of a file: truncated at many lengths, and with bytes changed.
fn variants(bytes: &[u8], seed: u64) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    for k in 1..24 {
        out.push(bytes[..bytes.len() * k / 24].to_vec());
    }
    let mut rng = Rng(seed);
    for _ in 0..60 {
        let mut v = bytes.to_vec();
        for _ in 0..(1 + rng.next() % 16) {
            let at = (rng.next() as usize) % v.len();
            v[at] = rng.next() as u8;
        }
        out.push(v);
    }
    // The record list: offsets past the end, and out of order.
    if bytes.len() > 100 {
        let mut v = bytes.to_vec();
        v[86..90].copy_from_slice(&u32::MAX.to_be_bytes());
        out.push(v);
        let mut v = bytes.to_vec();
        v[78..82].copy_from_slice(&(bytes.len() as u32 - 10).to_be_bytes());
        out.push(v);
    }
    out
}

fn assert_no_crash(name: &str, bytes: &[u8], seed: u64) {
    let mut converted = 0;
    let mut errors = 0;
    for v in variants(bytes, seed) {
        match convert(&v) {
            Ok(c) => {
                assert!(!c.epub.is_empty());
                converted += 1;
            }
            Err(ConvertError::Corrupt(_) | ConvertError::Unsupported(_) | ConvertError::Drm) => {
                errors += 1
            }
            Err(ConvertError::Io(e)) => panic!("{name}: unexpected I/O error {e}"),
        }
    }
    println!("{name}: {converted} converted, {errors} errors");
}

#[test]
fn corrupt_mobi_files_give_an_error_or_a_book_and_never_crash() {
    let spec = ryn_fixtures::books::BookSpec::new("Corrupt", "Author");
    for compression in [
        ryn_fixtures::books::MobiCompression::None,
        ryn_fixtures::books::MobiCompression::PalmDoc,
    ] {
        let mobi = ryn_fixtures::books::mobi(&spec, compression);
        assert!(convert(&mobi).is_ok());
        assert_no_crash(&format!("MOBI {compression:?}"), &mobi, 7);
    }
}

#[test]
fn corrupt_kf8_combo_epub_and_oeb_files_never_crash() {
    let dir = tempfile::tempdir().unwrap();
    let epub = fixture_epub(dir.path());
    let azw3 = std::fs::read(Writer::Calibre.write(Output::Azw3, &epub).unwrap()).unwrap();
    let combo = std::fs::read(Writer::Calibre.write(Output::Combo, &epub).unwrap()).unwrap();
    assert!(convert(&azw3).is_ok());
    assert_no_crash("AZW3", &azw3, 11);
    assert_no_crash("combo", &combo, 13);
    // EPUB 2: the fixture is EPUB 3, so make it say 2.0.
    let files = ryn_convert_fixture_epub2(&std::fs::read(&epub).unwrap());
    assert!(matches!(
        ryn_convert::classify(&files),
        Ok(SourceKind::Epub2(_))
    ));
    assert!(convert(&files).is_ok());
    assert_no_crash("EPUB 2", &files, 17);
}

fn ryn_convert_fixture_epub2(epub: &[u8]) -> Vec<u8> {
    use std::io::{Read, Write};
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(epub)).unwrap();
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).unwrap();
        let name = f.name().to_owned();
        let mut data = Vec::new();
        f.read_to_end(&mut data).unwrap();
        if name.ends_with(".opf") {
            data = String::from_utf8(data)
                .unwrap()
                .replace("version=\"3.0\"", "version=\"2.0\"")
                .into_bytes();
        }
        let method = if name == "mimetype" {
            zip::CompressionMethod::Stored
        } else {
            zip::CompressionMethod::Deflated
        };
        out.start_file(
            name,
            zip::write::SimpleFileOptions::default().compression_method(method),
        )
        .unwrap();
        out.write_all(&data).unwrap();
    }
    out.finish().unwrap().into_inner()
}

#[test]
fn a_combo_file_with_a_corrupt_kf8_part_uses_the_mobi6_part() {
    let dir = tempfile::tempdir().unwrap();
    let epub = fixture_epub(dir.path());
    let mut combo = std::fs::read(Writer::Calibre.write(Output::Combo, &epub).unwrap()).unwrap();
    let whole = convert(&combo).unwrap();
    assert!(whole.notes.is_empty());
    // Damage the KF8 record 0: its MOBI header is gone.
    let count = u16::from_be_bytes([combo[76], combo[77]]) as usize;
    let offset =
        |i: usize| u32::from_be_bytes(combo[78 + i * 8..82 + i * 8].try_into().unwrap()) as usize;
    let boundary = (0..count)
        .find(|&i| combo[offset(i)..].starts_with(b"BOUNDARY"))
        .unwrap();
    let kf8 = offset(boundary + 1);
    combo[kf8 + 16..kf8 + 20].copy_from_slice(b"XXXX");
    combo[kf8..kf8 + 2].copy_from_slice(&99u16.to_be_bytes());
    let fallback = convert(&combo).unwrap();
    assert_eq!(fallback.kind, SourceKind::Combo);
    assert_eq!(fallback.notes.len(), 1, "{:?}", fallback.notes);
    assert_eq!(
        fallback.notes[0],
        ryn_api::conversion::ConversionNote::Kf8PartLeftOut
    );
    let out = dir.path().join("fallback.epub");
    std::fs::write(&out, &fallback.epub).unwrap();
    let text = ryn_convert::inspect::epub(&out).unwrap().text;
    assert!(
        text.contains("alpha alpha"),
        "{}",
        &text[..text.len().min(200)]
    );
    assert!(text.contains("beta beta"));
}

#[test]
fn drm_and_unknown_files_are_errors() {
    let spec = ryn_fixtures::books::BookSpec::new("Locked", "Author");
    let mut mobi = ryn_fixtures::books::mobi(&spec, ryn_fixtures::books::MobiCompression::None);
    let record0 = u32::from_be_bytes(mobi[78..82].try_into().unwrap()) as usize;
    mobi[record0 + 12..record0 + 14].copy_from_slice(&2u16.to_be_bytes());
    assert!(matches!(convert(&mobi), Err(ConvertError::Drm)));
    assert!(matches!(
        convert(b"not a book at all"),
        Err(ConvertError::Unsupported(_))
    ));
    assert!(convert(&[]).is_err());
}

#[test]
fn corrupt_pdf_files_give_an_error_or_a_book_and_never_crash() {
    let mut spec = ryn_fixtures::books::BookSpec::new("Corrupt Pdf", "Author");
    spec.chapters = vec![
        ryn_fixtures::books::paragraphs(10, 30, "alpha"),
        ryn_fixtures::books::paragraphs(10, 30, "beta"),
    ];
    let pdf = ryn_fixtures::books::pdf(&spec);
    let whole = convert(&pdf).unwrap();
    assert_eq!(whole.kind, SourceKind::Pdf);
    assert_no_crash("PDF", &pdf, 19);
    let mut encrypted = pdf.clone();
    let at = encrypted.windows(7).rposition(|w| w == b"trailer").unwrap() + 7;
    let rest = String::from_utf8_lossy(&encrypted[at..]).replacen(
        "<<",
        "<< /Encrypt << /Filter /Standard >>",
        1,
    );
    encrypted.truncate(at);
    encrypted.extend_from_slice(rest.as_bytes());
    assert!(matches!(
        convert(&encrypted),
        Err(ConvertError::Unsupported(_))
    ));
    let empty = b"%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
        2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n\
        3 0 obj << /Type /Page /MediaBox [0 0 612 792] >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF";
    assert!(matches!(convert(empty), Err(ConvertError::Unsupported(_))));
}

#[test]
fn split_combo_reports_a_file_that_it_cannot_read() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_split-combo"))
        .args(["/no/such/combo", "/no/such/mobi6", "/no/such/kf8"])
        .output()
        .expect("the tool runs");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.starts_with("error: cannot read"), "{stderr}");
}
