// The safe behavior: `ryn_convert::classify` of a book whose `META-INF/container.xml` nests
// very deep returns (with any result) on a thread with the 8 MiB stack of a main thread, and
// the process does not abort.
//
// The test runs the call in a child process (this test binary, filtered to this test), so
// that an abort ends only the child and the test reports it as a failure.

use std::io::Write;
use std::process::Command;
use std::time::{Duration, Instant};

const CHILD_ENV: &str = "RYN_XML_DEEP_CONTAINER_CHILD";
const LEVELS: usize = 400_000;

/// An EPUB 3 whose container file nests `<a>` `levels` times. The package document is
/// valid, so the fallback to the first `.opf` file finds it.
fn epub_with_deep_container(levels: usize) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", deflated).unwrap();
    let deep = "<a>".repeat(levels);
    zip.write_all(deep.as_bytes()).unwrap();
    zip.start_file("OPS/c.xhtml", deflated).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>T</title></head><body><p>Text.</p></body></html>"#,
    )
    .unwrap();
    zip.start_file("OPS/package.opf", deflated).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">x</dc:identifier><dc:title>T</dc:title><dc:language>en</dc:language></metadata><manifest><item id="c" href="c.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c"/></spine></package>"#,
    )
    .unwrap();
    zip.finish().unwrap().into_inner()
}

fn child_work() {
    let bytes = epub_with_deep_container(LEVELS);
    let handle = std::thread::Builder::new()
        .name("sec-s05-0".into())
        .stack_size(8 * 1024 * 1024)
        .spawn(move || {
            let _ = ryn_convert::classify(&bytes);
        })
        .unwrap();
    handle.join().unwrap();
}

#[test]
fn sec_deep_container_xml_does_not_overflow_the_stack() {
    if std::env::var_os(CHILD_ENV).is_some() {
        child_work();
        return;
    }
    let exe = std::env::current_exe().unwrap();
    let mut child = Command::new(exe)
        .args([
            "sec_deep_container_xml_does_not_overflow_the_stack",
            "--test-threads=1",
            "--nocapture",
        ])
        .env(CHILD_ENV, "1")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(120);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("classify of a deeply nested container.xml did not end in 120 s");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let mut stderr = String::new();
    if let Some(mut pipe) = child.stderr.take() {
        use std::io::Read;
        let _ = pipe.read_to_string(&mut stderr);
    }
    assert!(
        status.success(),
        "classify of an EPUB whose container.xml nests <a> {LEVELS} times aborted the \
         process (stack overflow in the recursive walk or drop of the XML tree of \
         crates/ryn-convert/src/xml.rs): {status:?}\n{stderr}"
    );
}
