// A stack overflow aborts the whole process; `join()` in `ryn_convert::convert` does not
// catch an abort.
//
// The safe behavior: `convert` returns, with a book or with an error, and the process
// lives. The test runs the conversion in a child process (this test binary, started again
// with `RYN_HTML_DEEP_NESTING_IN_THE_CONVERSION_CHILD=1`), so that an abort ends only the child.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const CHILD: &str = "RYN_HTML_DEEP_NESTING_IN_THE_CONVERSION_CHILD";

const LEVELS: usize = 1_000_000;

fn epub2_with_document(document: &str) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", stored).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    )
    .unwrap();
    zip.start_file("OPS/c.xhtml", deflated).unwrap();
    zip.write_all(document.as_bytes()).unwrap();
    zip.start_file("OPS/package.opf", deflated).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">x</dc:identifier><dc:title>T</dc:title><dc:language>en</dc:language></metadata><manifest><item id="c" href="c.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c"/></spine></package>"#,
    )
    .unwrap();
    zip.finish().unwrap().into_inner()
}

fn deep_document() -> String {
    let mut document = String::with_capacity(LEVELS * 3 + 512);
    document.push_str(
        r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>c</title></head><body>"#,
    );
    document.push_str(&"<b>".repeat(LEVELS));
    document.push_str("deep</body></html>");
    document
}

fn run_child() {
    eprintln!("s02_1 child: started");
    let epub = epub2_with_document(&deep_document());
    assert!(
        matches!(
            ryn_convert::classify(&epub),
            Ok(ryn_convert::SourceKind::Epub2(_))
        ),
        "the test book must be an EPUB 2"
    );
    // A book or an error are both safe; only an abort is not.
    let result = ryn_convert::convert(&epub);
    eprintln!(
        "s02_1 child: convert returned {}",
        match &result {
            Ok(_) => "a book".to_owned(),
            Err(e) => format!("an error: {e}"),
        }
    );
}

fn test_name() -> String {
    let module = module_path!();
    let module = module.split_once("::").map_or(module, |(_, rest)| rest);
    format!("{module}::sec_deeply_nested_html_does_not_abort_the_conversion")
}

fn scratch() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ryn-hardening-sec_s02_1-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn sec_deeply_nested_html_does_not_abort_the_conversion() {
    if std::env::var_os(CHILD).is_some() {
        run_child();
        return;
    }
    let dir = scratch();
    let stdout_path = dir.join("child-stdout.txt");
    let stderr_path = dir.join("child-stderr.txt");
    let stdout = std::fs::File::create(&stdout_path).unwrap();
    let stderr = std::fs::File::create(&stderr_path).unwrap();
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            test_name().as_str(),
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(CHILD, "1")
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr))
        .spawn()
        .expect("start the child test process");
    let start = Instant::now();
    let limit = Duration::from_secs(300);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break Some(status);
        }
        if start.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let stdout = std::fs::read_to_string(&stdout_path).unwrap_or_default();
    let stderr = std::fs::read_to_string(&stderr_path).unwrap_or_default();
    let tail = |s: &str| -> String {
        let chars: Vec<char> = s.chars().collect();
        chars[chars.len().saturating_sub(2000)..].iter().collect()
    };
    let Some(status) = status else {
        panic!(
            "converting an EPUB 2 with {LEVELS} nested <b> elements did not finish in {} s\n\
             stdout:\n{}\nstderr:\n{}",
            limit.as_secs(),
            tail(&stdout),
            tail(&stderr)
        );
    };
    assert!(
        stderr.contains("s02_1 child: started"),
        "the child process did not run the test (status {status:?})\nstdout:\n{}\nstderr:\n{}",
        tail(&stdout),
        tail(&stderr)
    );
    assert!(
        status.success(),
        "converting an EPUB 2 with {LEVELS} nested <b> elements ended the process \
         (status {status:?}, a stack overflow aborts the process); the conversion must \
         return a book or an error\nstdout:\n{}\nstderr:\n{}",
        tail(&stdout),
        tail(&stderr)
    );
}
