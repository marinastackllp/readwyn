use super::*;

use std::io::Write;
use std::time::Duration;

/// The stack of the conversion thread of `ryn_convert::convert`.
const CONVERT_STACK: usize = 512 * 1024 * 1024;

/// The budget of CPU time of a call on a small input (`ryn_test_rules::cpu`). The calls
/// took 0.08 s to 0.49 s under nextest on 2026-12-18, so the budget is about ten times the
/// most.
const BUDGET: Duration = Duration::from_secs(5);

const CHILD: &str = "RYN_OPF_BAD_PACKAGES_CHILD";

fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, data) in files {
        out.start_file(
            *name,
            zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated),
        )
        .expect("a ZIP entry");
        out.write_all(data).expect("ZIP data");
    }
    out.finish().expect("a ZIP archive").into_inner()
}

/// Runs `call` on a thread of the stack of the conversion, within [`BUDGET`].
fn ends_in_time<F: FnOnce() + Send + 'static>(what: &str, call: F) {
    ryn_test_rules::cpu::within_on_stack(CONVERT_STACK, BUDGET, what, call);
}

/// The path of a test of this module for the filter of the test harness, without the
/// crate name, for example `opf::opf_bad_packages_tests::fuzz_x`.
fn test_path(name: &str) -> String {
    let module = module_path!();
    let module = module.split_once("::").map_or(module, |(_, m)| m);
    format!("{module}::{name}")
}

/// Runs the test `name` again in a child process with `CHILD` set, and returns whether
/// the child ended without a crash. A stack overflow aborts the whole process, so the
/// child holds it.
fn child_succeeds(name: &str) -> bool {
    let status = std::process::Command::new(std::env::current_exe().expect("the test binary"))
        .arg(test_path(name))
        .arg("--exact")
        .arg("--nocapture")
        .arg("--test-threads=1")
        .env(CHILD, "1")
        .status()
        .expect("a child process");
    status.success()
}

/// A ZIP archive whose central directory has `count` entries that all name the same
/// compressed data: `size` bytes of zeros. The archive is a few hundred kilobytes; its
/// files are `count * size` bytes.
fn overlapping_zip(count: usize, size: usize) -> Vec<u8> {
    let chunk = vec![0u8; 1 << 20];
    let mut encoder = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
    let mut crc = flate2::Crc::new();
    let mut left = size;
    while left > 0 {
        let n = left.min(chunk.len());
        encoder.write_all(&chunk[..n]).expect("deflate");
        crc.update(&chunk[..n]);
        left -= n;
    }
    let data = encoder.finish().expect("deflate");
    let crc = crc.sum();
    let name = |i: usize| format!("f{i:04}.bin");

    let mut out = Vec::new();
    // The one local file header and its data.
    let local_name = name(0);
    out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
    out.extend_from_slice(&20u16.to_le_bytes()); // version needed
    out.extend_from_slice(&0u16.to_le_bytes()); // flags
    out.extend_from_slice(&8u16.to_le_bytes()); // deflate
    out.extend_from_slice(&0u16.to_le_bytes()); // time
    out.extend_from_slice(&0x0021u16.to_le_bytes()); // date: 1980-01-01
    out.extend_from_slice(&crc.to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&(size as u32).to_le_bytes());
    out.extend_from_slice(&(local_name.len() as u16).to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // extra length
    out.extend_from_slice(local_name.as_bytes());
    out.extend_from_slice(&data);

    // The central directory: every entry points at offset 0.
    let central_start = out.len();
    for i in 0..count {
        let entry_name = name(i);
        out.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version made by
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&8u16.to_le_bytes()); // deflate
        out.extend_from_slice(&0u16.to_le_bytes()); // time
        out.extend_from_slice(&0x0021u16.to_le_bytes()); // date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(size as u32).to_le_bytes());
        out.extend_from_slice(&(entry_name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra length
        out.extend_from_slice(&0u16.to_le_bytes()); // comment length
        out.extend_from_slice(&0u16.to_le_bytes()); // disk
        out.extend_from_slice(&0u16.to_le_bytes()); // internal attributes
        out.extend_from_slice(&0u32.to_le_bytes()); // external attributes
        out.extend_from_slice(&0u32.to_le_bytes()); // offset of the local header
        out.extend_from_slice(entry_name.as_bytes());
    }
    let central_size = out.len() - central_start;

    // The end of the central directory.
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(count as u16).to_le_bytes());
    out.extend_from_slice(&(count as u16).to_le_bytes());
    out.extend_from_slice(&(central_size as u32).to_le_bytes());
    out.extend_from_slice(&(central_start as u32).to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

#[test]
fn fuzz_a_zip_whose_entries_share_one_stream_is_refused() {
    let bomb = overlapping_zip(40, 64 * 1024 * 1024);
    assert!(
        bomb.len() < 1024 * 1024,
        "the archive is {} bytes",
        bomb.len()
    );
    let result = read_zip(&bomb);
    let total: Option<usize> = result
        .as_ref()
        .ok()
        .map(|files| files.values().map(Vec::len).sum());
    assert!(
        result.is_err(),
        "an archive of {} bytes gave {} bytes of files",
        bomb.len(),
        total.unwrap_or(0)
    );
}

/// `classify` runs on the thread of the import, not on the conversion thread with its
/// large stack (`crates/ryn-host/src/convert.rs`). A stack overflow there aborts the
/// process, so a child process holds the call.
#[test]
fn fuzz_deeply_nested_container_does_not_overflow_the_stack() {
    if std::env::var_os(CHILD).is_some() {
        let container = "<a>".repeat(500_000);
        let zip = zip_of(&[("META-INF/container.xml", container.as_bytes())]);
        // The stack of a main thread: more than a thread of the import has.
        let worker = std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(move || {
                let _ = classify(&zip);
            })
            .expect("a worker thread");
        let _ = worker.join();
        return;
    }
    assert!(
        child_succeeds("fuzz_deeply_nested_container_does_not_overflow_the_stack"),
        "classify of a deeply nested container.xml crashed the process"
    );
}

#[test]
fn fuzz_unmatched_end_tags_in_the_container_end_in_time() {
    let container = format!("{}{}", "<a>".repeat(50_000), "</b>".repeat(50_000));
    let zip = zip_of(&[("META-INF/container.xml", container.as_bytes())]);
    ends_in_time(
        "classify of a container.xml with unmatched end tags",
        move || {
            let _ = classify(&zip);
        },
    );
}

#[test]
fn fuzz_nested_metadata_elements_end_in_time() {
    let opf = format!(
        "<package version=\"2.0\" unique-identifier=\"id\"><metadata>{}x",
        "<dc:title>".repeat(100_000)
    );
    let zip = zip_of(&[
        ("mimetype", b"application/epub+zip".as_slice()),
        ("content.opf", opf.as_bytes()),
    ]);
    ends_in_time("convert of nested metadata elements", move || {
        let _ = convert(&zip, Kind::Epub2);
    });
}

#[test]
fn fuzz_nested_page_targets_end_in_time() {
    let opf = "<package version=\"2.0\"><manifest>\
               <item id=\"ncx\" href=\"toc.ncx\" media-type=\"application/x-dtbncx+xml\"/>\
               </manifest><spine toc=\"ncx\"/></package>";
    let ncx = format!("<ncx><pageList>{}", "<pageTarget>".repeat(50_000));
    let zip = zip_of(&[
        ("mimetype", b"application/epub+zip".as_slice()),
        ("content.opf", opf.as_bytes()),
        ("toc.ncx", ncx.as_bytes()),
    ]);
    ends_in_time("convert of nested page targets", move || {
        let _ = convert(&zip, Kind::Epub2);
    });
}

#[test]
fn a_reference_with_a_million_hashes_is_left_out_in_time() {
    let opf = "<package version=\"2.0\"><manifest>\
               <item id=\"c\" href=\"c.xhtml\" media-type=\"application/xhtml+xml\"/>\
               <item id=\"ncx\" href=\"toc.ncx\" media-type=\"application/x-dtbncx+xml\"/>\
               </manifest><spine toc=\"ncx\"><itemref idref=\"c\"/></spine></package>";
    let lost = format!("missing{}", "#".repeat(1 << 20));
    let point = |label: &str, src: &str| {
        format!(
            "<navPoint><navLabel><text>{label}</text></navLabel><content src=\"{src}\"/></navPoint>"
        )
    };
    let ncx = format!(
        "<ncx><navMap>{}{}</navMap></ncx>",
        point("Lost", &lost),
        point("Chapter", "c.xhtml")
    );
    let chapter = format!("<html><body><p><a href=\"{lost}\">Text</a></p></body></html>");
    let zip = zip_of(&[
        ("mimetype", b"application/epub+zip".as_slice()),
        ("content.opf", opf.as_bytes()),
        ("toc.ncx", ncx.as_bytes()),
        ("c.xhtml", chapter.as_bytes()),
    ]);
    ends_in_time("convert of references with a million `#`", move || {
        let package = convert(&zip, Kind::Epub2).expect("the package reads");
        let labels: Vec<&str> = package.toc.iter().map(|e| e.label.as_str()).collect();
        assert_eq!(labels, ["Chapter"]);
    });
}

/// The EPUB 3 of a book of one chapter with the text "Text", whose package file `opf`
/// also lists the file `extra`.
fn converted_with_item(kind: Kind, opf: &str, extra: &str) -> BTreeMap<String, String> {
    let dir = directory(opf);
    let container = format!(
        "<container><rootfiles><rootfile full-path=\"{opf}\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>"
    );
    let package = format!(
        "<package version=\"2.0\"><manifest>\
         <item id=\"c\" href=\"c.xhtml\" media-type=\"application/xhtml+xml\"/>\
         <item id=\"extra\" href=\"{}\" media-type=\"text/xml\"/>\
         </manifest><spine><itemref idref=\"c\"/></spine></package>",
        relative(dir, extra)
    );
    let chapter = format!("{dir}c.xhtml");
    let mut files: BTreeMap<&str, &[u8]> = BTreeMap::from([(extra, b"<extra/>".as_slice())]);
    files.extend([
        ("mimetype", b"application/epub+zip".as_slice()),
        ("META-INF/container.xml", container.as_bytes()),
        ("META-INF/encryption.xml", b"<encryption/>"),
        (opf, package.as_bytes()),
        (&chapter, b"<html><body><p>Text</p></body></html>"),
    ]);
    let files: Vec<(&str, &[u8])> = files.into_iter().collect();
    let book = convert(&zip_of(&files), kind)
        .expect("the package reads")
        .write()
        .unwrap_or_else(|error| panic!("{opf} with the item {extra}: {error}"));
    read_zip(&book)
        .expect("a written book")
        .into_iter()
        .map(|(name, data)| (name, String::from_utf8(data).expect("a text")))
        .collect()
}

#[test]
fn a_manifest_that_lists_a_file_of_the_archive_itself_converts() {
    for (kind, opf, extra) in [
        (Kind::Epub2, "OEBPS/book.opf", "OEBPS/book.opf"),
        (Kind::Epub2, "content.opf", "mimetype"),
        (Kind::Epub2, "OEBPS/book.opf", "META-INF/container.xml"),
        (Kind::Epub2, "OEBPS/book.opf", "META-INF/encryption.xml"),
        (Kind::Oeb, "OEBPS/book.xml", "OEBPS/book.xml"),
    ] {
        let files = converted_with_item(kind, opf, extra);
        let text = format!("{}c.xhtml", directory(opf));
        assert!(files[&text].contains("<p>Text</p>"), "{extra}: {files:?}");
        let written = &files[&opf.replace("book.xml", "content.opf")];
        assert!(!written.contains("id=\"extra\""), "{extra}: {written}");
    }
}

#[test]
fn a_file_with_the_name_of_the_new_package_document_gets_a_name_of_its_own() {
    let files = converted_with_item(Kind::Oeb, "OEBPS/book.xml", "OEBPS/content.opf");
    assert!(files["OEBPS/content.opf"].contains("href=\"c.xhtml\""));
    assert!(
        files.values().any(|text| text.contains("<extra")),
        "{files:?}"
    );
}
