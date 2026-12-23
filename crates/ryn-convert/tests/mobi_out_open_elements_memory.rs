//! The memory of the MOBI 6 writer for a document of many elements: the writer keeps an
//! entry for each open element, so it stops at a count of them, and it keeps nothing for a
//! closed one.
//!
//! The test binary counts the bytes that it allocates (`Counting`), so it holds this one
//! test only: another test that runs at the same time would count too.

use std::alloc::{GlobalAlloc, Layout, System};
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_convert::{ConvertError, MobiMeta, MobiOutput, epub_bytes_to_mobi6};

/// The global allocator of this binary: the system allocator, and the bytes that are
/// allocated now and at most.
struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn grew(size: usize) {
    let now = LIVE.fetch_add(size, Ordering::SeqCst) + size;
    PEAK.fetch_max(now, Ordering::SeqCst);
}

// SAFETY: each call goes to `System` with the same arguments; the counters do not change
// what the allocator returns.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller keeps the contract of `GlobalAlloc::alloc`.
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            grew(layout.size());
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the caller keeps the contract of `GlobalAlloc::dealloc`.
        unsafe { System.dealloc(ptr, layout) };
        LIVE.fetch_sub(layout.size(), Ordering::SeqCst);
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// The count of start tags without an end tag. An entry of the writer for each takes more
/// than 60 MB.
const OPEN: usize = 1_000_000;

/// The count of elements with an end tag, each with its own name. A count of the open
/// elements of each name takes about 20 MB.
const NAMES: usize = 240_000;

fn epub(document: &str) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, data) in [
        ("mimetype", "application/epub+zip"),
        (
            "META-INF/container.xml",
            r#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
        ),
        (
            "content.opf",
            r#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">open</dc:identifier><dc:title>Open</dc:title><dc:language>en</dc:language></metadata><manifest><item id="c1" href="c1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
        ),
        ("c1.xhtml", document),
    ] {
        zip.start_file(name, deflated).unwrap();
        zip.write_all(data.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// What the conversion of a book with `document` gives, and the most bytes that it takes.
fn converted(document: &str) -> (Result<MobiOutput, ConvertError>, usize) {
    let epub = epub(document);
    let start = LIVE.load(Ordering::SeqCst);
    PEAK.store(start, Ordering::SeqCst);
    let output = epub_bytes_to_mobi6(&epub, &MobiMeta::default());
    let grown = PEAK.load(Ordering::SeqCst).saturating_sub(start);
    (output, grown)
}

#[test]
fn sec_a_document_of_many_elements_takes_little_memory() {
    for before in ["<html><body>", "<html><head>"] {
        let (output, grown) = converted(&format!("{before}{}", "<b>".repeat(OPEN)));
        assert!(grown < 64 << 20, "{before}: {grown} bytes");
        assert!(
            matches!(output, Err(ConvertError::Unsupported(_))),
            "{before}: the book is not refused"
        );
    }

    let names: String = (0..NAMES).map(|n| format!("<x{n:x}></x{n:x}>")).collect();
    let (output, grown) = converted(&format!("<html><body>{names}<p>Zoo.</p></body></html>"));
    assert!(output.is_ok(), "{:?}", output.err());
    assert!(grown < 16 << 20, "names: {grown} bytes");
}
