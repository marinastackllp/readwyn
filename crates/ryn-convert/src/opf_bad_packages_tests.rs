use super::*;

use std::io::Write;
use std::time::Duration;

const CONVERT_STACK: usize = 512 * 1024 * 1024;

const BUDGET: Duration = Duration::from_secs(1);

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

fn ends_in_time<F: FnOnce() + Send + 'static>(what: &str, call: F) {
    ryn_test_rules::cpu::within_on_stack(CONVERT_STACK, BUDGET, what, call);
}

fn overlapping_zip(count: usize, size: usize) -> Vec<u8> {
    let content = vec![0u8; size];
    let mut encoder = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
    encoder.write_all(&content).expect("deflate");
    let mut crc = flate2::Crc::new();
    crc.update(&content);
    let data = encoder.finish().expect("deflate");
    let crc = crc.sum();
    // Longer than 255 bytes: the length needs both of its bytes.
    let name = |i: usize| format!("{}{i:04}.bin", "f".repeat(300));

    let mut out = Vec::new();
    let local_name = name(0);
    out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
    out.extend_from_slice(&20u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&8u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0x0021u16.to_le_bytes());
    out.extend_from_slice(&crc.to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&(size as u32).to_le_bytes());
    out.extend_from_slice(&(local_name.len() as u16).to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(local_name.as_bytes());
    out.extend_from_slice(&data);

    let central_start = out.len();
    for i in 0..count {
        let entry_name = name(i);
        out.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&8u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0x0021u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(size as u32).to_le_bytes());
        out.extend_from_slice(&(entry_name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(entry_name.as_bytes());
    }
    let central_size = out.len() - central_start;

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
    const ENTRY: usize = 64 * 1024;
    let bomb = overlapping_zip(40, ENTRY);
    assert!(bomb.len() < ENTRY, "the archive is {} bytes", bomb.len());
    let read = |entry: u64, total: u64| {
        let limits = Limits {
            entry,
            total,
            ..LIMITS
        };
        read_zip_within(&bomb, &limits).map(|files| files.len())
    };
    let entry = ENTRY as u64;
    assert_eq!(read(entry, 40 * entry).ok(), Some(40));
    for (entry, total) in [(entry, 40 * entry - 1), (entry - 1, 40 * entry)] {
        let result = read(entry, total);
        assert!(
            matches!(result, Err(ConvertError::Unsupported(_))),
            "{entry} bytes for a file and {total} for all: {result:?}"
        );
    }
}

#[test]
fn fuzz_nested_metadata_elements_end_in_time() {
    // The tree has at most 256 levels: a walk of the subtree of each element takes ten times the
    // budget.
    let opf = format!(
        "<package version=\"2.0\" unique-identifier=\"id\"><metadata>{}x",
        "<dc:title>".repeat(4_000)
    );
    let zip = zip_of(&[
        ("mimetype", b"application/epub+zip".as_slice()),
        ("content.opf", opf.as_bytes()),
    ]);
    let package = ryn_test_rules::cpu::within_on_stack(
        CONVERT_STACK,
        Duration::from_millis(150),
        "convert of nested metadata elements",
        move || convert(&zip, Kind::Epub2).expect("the package reads"),
    );
    let titles = package.metadata.dc.iter().filter(|d| d.name == "title");
    let titles: Vec<_> = titles.map(|d| d.value.as_str()).collect();
    assert_eq!(titles, ["x"], "only the outer element takes the text");
}

#[test]
fn a_reference_with_100000_hashes_is_left_out_in_time() {
    let opf = "<package version=\"2.0\"><manifest>\
               <item id=\"c\" href=\"c.xhtml\" media-type=\"application/xhtml+xml\"/>\
               <item id=\"ncx\" href=\"toc.ncx\" media-type=\"application/x-dtbncx+xml\"/>\
               </manifest><spine toc=\"ncx\"><itemref idref=\"c\"/></spine></package>";
    let lost = format!("missing{}", "#".repeat(100_000));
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
    ends_in_time("convert of references with 100,000 `#`", move || {
        let package = convert(&zip, Kind::Epub2).expect("the package reads");
        let labels: Vec<&str> = package.toc.iter().map(|e| e.label.as_str()).collect();
        assert_eq!(labels, ["Chapter"]);
    });
}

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
