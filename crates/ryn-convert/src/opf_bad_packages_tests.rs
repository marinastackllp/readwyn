use super::*;

use std::io::Write;
use std::time::Duration;

const CONVERT_STACK: usize = 512 * 1024 * 1024;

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

fn ends_in_time<F: FnOnce() + Send + 'static>(what: &str, call: F) {
    ryn_test_rules::cpu::within_on_stack(CONVERT_STACK, BUDGET, what, call);
}

fn test_path(name: &str) -> String {
    let module = module_path!();
    let module = module.split_once("::").map_or(module, |(_, m)| m);
    format!("{module}::{name}")
}

/// A stack overflow aborts the whole process, so a child process holds it.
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

/// `classify` runs on the thread of the import, not on the conversion thread with its large stack.
#[test]
fn fuzz_deeply_nested_container_does_not_overflow_the_stack() {
    if std::env::var_os(CHILD).is_some() {
        let container = "<a>".repeat(500_000);
        let zip = zip_of(&[("META-INF/container.xml", container.as_bytes())]);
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
fn a_manifest_that_lists_its_package_document_gives_an_error() {
    let opf = "<package version=\"2.0\"><manifest>\
               <item id=\"c\" href=\"c.xhtml\" media-type=\"application/xhtml+xml\"/>\
               <item id=\"self\" href=\"content.opf\" media-type=\"application/oebps-package+xml\"/>\
               </manifest><spine><itemref idref=\"c\"/></spine></package>";
    let zip = zip_of(&[
        ("mimetype", b"application/epub+zip".as_slice()),
        ("content.opf", opf.as_bytes()),
        (
            "c.xhtml",
            b"<html><body><p>Text</p></body></html>".as_slice(),
        ),
    ]);
    let package = convert(&zip, Kind::Epub2).expect("the package reads");
    assert!(matches!(package.write(), Err(ConvertError::Corrupt(_))));
}
