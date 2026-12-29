use std::io::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use crate::common::builders::{PNG, epub3, handmade_pdf, zip_file};
use crate::common::{full_spec, long_spec, tamil_spec};
use ryn_api::Format;
use ryn_fixtures::books::{MobiCompression, epub, mobi, pdf};
use ryn_fixtures::comics::{Packing, cb7};
use ryn_formats::{FormatError, comic, extract_text, read_metadata, word_count};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }
}

fn write(path: &Path, bytes: &[u8]) {
    std::fs::write(path, bytes).expect("the file writes");
}

fn assert_errors(path: &Path, bytes: &[u8], format: Format, what: &str) {
    write(path, bytes);
    assert!(
        read_metadata(path, format).is_err(),
        "read_metadata accepted {what} as {format:?}"
    );
    assert!(
        extract_text(path, format).is_err(),
        "extract_text accepted {what} as {format:?}"
    );
}

fn runs_without_panic(path: &Path, bytes: &[u8], format: Format) -> bool {
    write(path, bytes);
    catch_unwind(AssertUnwindSafe(|| {
        let _ = read_metadata(path, format);
        let _ = extract_text(path, format);
        let _ = word_count(path, format);
    }))
    .is_ok()
}

#[test]
fn garbage_input_is_an_error_for_each_format() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book");
    let mut rng = Rng(0x5EED_1234_ABCD_0001);
    let mut inputs: Vec<(String, Vec<u8>)> = vec![
        ("an empty file".into(), Vec::new()),
        ("short text".into(), b"hello".to_vec()),
    ];
    for len in [10, 100, 1000, 100_000] {
        inputs.push((format!("{len} random bytes"), rng.bytes(len)));
    }
    for format in Format::ALL {
        for (what, bytes) in &inputs {
            assert_errors(&path, bytes, format, what);
        }
    }

    let mut zip_like = b"PK\x03\x04".to_vec();
    zip_like.extend(rng.bytes(500));
    assert_errors(
        &path,
        &zip_like,
        Format::Epub,
        "a ZIP signature and garbage",
    );

    let mut pdf_like = b"%PDF-1.7\n".to_vec();
    pdf_like.extend(rng.bytes(500).iter().map(|b| b'a' + b % 26));
    assert_errors(&path, &pdf_like, Format::Pdf, "a PDF header and garbage");

    let mut mobi_like = vec![0u8; 78];
    mobi_like[60..68].copy_from_slice(b"BOOKMOBI");
    assert_errors(
        &path,
        &mobi_like,
        Format::Mobi,
        "a PalmDB header without records",
    );
    mobi_like[76..78].copy_from_slice(&u16::MAX.to_be_bytes());
    assert_errors(
        &path,
        &mobi_like,
        Format::Mobi,
        "a PalmDB header with a huge count",
    );
}

#[test]
fn a_file_in_another_format_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book");
    let spec = full_spec();
    let books = [
        (Format::Epub, epub(&spec)),
        (Format::Mobi, mobi(&spec, MobiCompression::PalmDoc)),
        (Format::Pdf, pdf(&spec)),
    ];
    let same_reader = |a: Format, b: Format| {
        matches!(
            (a, b),
            (Format::Epub, Format::Oeb) | (Format::Oeb, Format::Epub) | (Format::Cbz, Format::Epub)
        )
    };
    for (actual, bytes) in &books {
        for format in Format::ALL {
            if format != *actual && !same_reader(format, *actual) {
                assert_errors(&path, bytes, format, &format!("a {actual:?} file"));
            }
        }
    }
}

#[test]
fn truncated_files_are_errors() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book");
    let spec = long_spec();

    let epub_bytes = epub(&spec);
    for cut in [10, 100, epub_bytes.len() / 2, epub_bytes.len() - 10] {
        assert_errors(
            &path,
            &epub_bytes[..cut],
            Format::Epub,
            &format!("an EPUB cut at {cut}"),
        );
    }

    for compression in [MobiCompression::None, MobiCompression::PalmDoc] {
        let mobi_bytes = mobi(&spec, compression);
        for cut in [70, 100, mobi_bytes.len() / 2] {
            assert_errors(
                &path,
                &mobi_bytes[..cut],
                Format::Mobi,
                &format!("a MOBI cut at {cut}"),
            );
        }
    }

    let pdf_bytes = pdf(&spec);
    for cut in [8, 30] {
        assert_errors(
            &path,
            &pdf_bytes[..cut],
            Format::Pdf,
            &format!("a PDF cut at {cut}"),
        );
    }
}

#[test]
fn truncated_and_mutated_files_never_panic() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book");
    let inputs = [
        ("EPUB 2", Format::Epub, epub(&full_spec())),
        ("EPUB 3", Format::Epub, epub3()),
        (
            "MOBI",
            Format::Mobi,
            mobi(&full_spec(), MobiCompression::None),
        ),
        (
            "Tamil MOBI",
            Format::Mobi,
            mobi(&tamil_spec(), MobiCompression::PalmDoc),
        ),
        ("PDF", Format::Pdf, pdf(&full_spec())),
        ("hand-made PDF", Format::Pdf, handmade_pdf()),
    ];
    let rounds: usize = std::env::var("RYN_FORMATS_FUZZ_ROUNDS")
        .ok()
        .and_then(|r| r.parse().ok())
        .unwrap_or(75);
    let mut rng = Rng(0xC0FF_EE00_1234_5678);
    for (name, format, bytes) in &inputs {
        let step = (bytes.len() / 32).max(1);
        for cut in (0..bytes.len()).step_by(step) {
            assert!(
                runs_without_panic(&path, &bytes[..cut], *format),
                "a reader panicked on the {name} cut at {cut}"
            );
        }
        for round in 0..rounds {
            let mut mutated = bytes.clone();
            for _ in 0..1 + rng.below(8) {
                let at = rng.below(mutated.len());
                mutated[at] = rng.next() as u8;
            }
            assert!(
                runs_without_panic(&path, &mutated, *format),
                "a reader panicked on the {name} mutation round {round}"
            );
        }
    }
}

fn comic_corpus(name: &str) -> Option<Vec<u8>> {
    let path = ryn_test_rules::private::file(&format!("corpus/comics/{name}"))?;
    Some(std::fs::read(path).expect("the corpus file reads"))
}

fn comic_inputs() -> Vec<(&'static str, Format, Vec<u8>)> {
    let info = b"<ComicInfo><Title>Zoo</Title><Pages><Page Image=\"1\"/></Pages></ComicInfo>";
    let cover = ryn_fixtures::books::cover_jpeg([200, 30, 30], [20, 20, 160]);
    let entries: [(&str, &[u8]); 4] = [
        ("ComicInfo.xml", info),
        ("ch1/p01.jpg", &cover),
        ("ch1/p02.png", PNG),
        ("ch2/p03.png", PNG),
    ];
    let mut stored = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut tar = tar::Builder::new(Vec::new());
    for (name, bytes) in entries {
        stored.start_file(name, options).unwrap();
        stored.write_all(bytes).unwrap();
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(0o644);
        tar.append_data(&mut header, name, bytes).unwrap();
    }
    let files = entries.map(|(name, bytes)| (name, Some(bytes)));
    let lzma2 = Packing::Lzma2 { dictionary: 16 };
    vec![
        ("CBZ", Format::Cbz, zip_file(&entries)),
        (
            "stored CBZ",
            Format::Cbz,
            stored.finish().unwrap().into_inner(),
        ),
        ("CBT", Format::Cbt, tar.into_inner().unwrap()),
        ("CB7", Format::Cb7, cb7(&files, lzma2, None)),
        (
            "CB7 with a packed header",
            Format::Cb7,
            cb7(&files, Packing::Copy, Some(lzma2)),
        ),
    ]
}

fn comic_runs_without_panic(path: &Path, out: &Path, bytes: &[u8], format: Format) -> bool {
    write(path, bytes);
    catch_unwind(AssertUnwindSafe(|| {
        let _ = comic::scan(path, format);
        let _ = read_metadata(path, format);
        let _ = extract_text(path, format);
        let _ = comic::write_cbz(path, format, out);
    }))
    .is_ok()
}

#[test]
fn truncated_comic_archives_are_errors() {
    let (Some(cbz), Some(cbt)) = (
        comic_corpus("the-lantern-keeper-1.cbz"),
        comic_corpus("harbour-sketches.cbt"),
    ) else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("comic");
    for cut in [10, 100, cbz.len() / 2, cbz.len() - 10] {
        write(&path, &cbz[..cut]);
        assert!(
            matches!(
                comic::scan(&path, Format::Cbz),
                Err(FormatError::Malformed(_))
            ),
            "a CBZ cut at {cut} scanned"
        );
    }
    for cut in [10, 300] {
        write(&path, &cbt[..cut]);
        assert!(
            comic::scan(&path, Format::Cbt).is_err(),
            "a CBT cut at {cut} scanned"
        );
    }
    write(&path, &cbt[..cbt.len() / 2]);
    if let Ok(scan) = comic::scan(&path, Format::Cbt) {
        assert!(scan.pages.len() < 12);
    }
}

#[test]
fn a_page_that_fails_its_crc_does_not_fail_the_scan() {
    let Some(mut bytes) = comic_corpus("broken-page.cbz") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("comic.cbz");
    assert_eq!(&bytes[30..37], b"p01.jpg");
    bytes[37 + 20_000] ^= 0x55;
    write(&path, &bytes);
    let scan = comic::scan(&path, Format::Cbz).unwrap();
    assert_eq!(scan.pages.len(), 5);
    assert_eq!((scan.pages[0].width, scan.pages[0].height), (600, 900));
    assert_eq!(scan.cover, None);
    let out = dir.path().join("copy.cbz");
    comic::write_cbz(&path, Format::Cbz, &out).unwrap();
    let copy = zip::ZipArchive::new(std::fs::File::open(&out).unwrap()).unwrap();
    let mut pages: Vec<&str> = copy
        .file_names()
        .filter(|n| *n != "ComicInfo.xml")
        .collect();
    pages.sort_unstable();
    assert_eq!(pages, ["p02.jpg", "p03.jpg", "p04.gif", "p05.jpg"]);
    let files: Vec<_> = std::fs::read_dir(dir.path()).unwrap().collect();
    assert_eq!(files.len(), 2);
}

#[test]
fn truncated_and_mutated_comic_archives_never_panic() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("comic");
    let out = dir.path().join("copy.cbz");
    let rounds: usize = std::env::var("RYN_FORMATS_FUZZ_ROUNDS")
        .ok()
        .and_then(|r| r.parse().ok())
        .unwrap_or(75);
    let mut rng = Rng(0xC0FF_EE00_CB2C_0007);
    for (name, format, bytes) in comic_inputs() {
        write(&path, &bytes);
        assert_eq!(comic::scan(&path, format).unwrap().pages.len(), 3, "{name}");
        let step = (bytes.len() / 32).max(1);
        for cut in (0..bytes.len()).step_by(step) {
            assert!(
                comic_runs_without_panic(&path, &out, &bytes[..cut], format),
                "the comic reader panicked on the {name} cut at {cut}"
            );
        }
        for round in 0..rounds {
            let mut mutated = bytes.clone();
            for _ in 0..1 + rng.below(8) {
                let at = rng.below(mutated.len());
                mutated[at] = rng.next() as u8;
            }
            // The random positions rarely hit the headers.
            let at = rng.below(mutated.len().min(1024));
            mutated[at] = rng.next() as u8;
            assert!(
                comic_runs_without_panic(&path, &out, &mutated, format),
                "the comic reader panicked on the {name} mutation round {round}"
            );
        }
    }
}
