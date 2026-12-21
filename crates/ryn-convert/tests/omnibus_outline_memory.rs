//! The memory of the outline of a split (`docs/security.md`, the rules of the merge and
//! the split): the outline reads the documents of a book one at a time, so it holds about
//! one copy of the documents of the book, not their parsed text. A book of 100,000
//! entries in 2,000 documents took more than 1 GiB.
//!
//! The test binary counts the bytes that it allocates (`Counting`), so it holds this one
//! test only: another test that runs at the same time would count too.

use std::alloc::{GlobalAlloc, Layout, System};
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_convert::omnibus::outline;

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

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller keeps the contract of `GlobalAlloc::alloc_zeroed`.
        let ptr = unsafe { System.alloc_zeroed(layout) };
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

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: the caller keeps the contract of `GlobalAlloc::realloc`.
        let new = unsafe { System.realloc(ptr, layout, new_size) };
        if !new.is_null() {
            LIVE.fetch_sub(layout.size(), Ordering::SeqCst);
            grew(new_size);
        }
        new
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

const DOCUMENTS: usize = 200;
const SECTIONS: usize = 10;
/// The words of the paragraph of each section. The heading adds one word.
const WORDS: usize = 500;

/// A document of `SECTIONS` sections: a heading with an ID, and a paragraph.
fn document(d: usize) -> String {
    let mut body = String::new();
    for k in 0..SECTIONS {
        body.push_str(&format!("<h2 id=\"s{k}\">Part</h2>\n<p>"));
        body.push_str(&"zoo ".repeat(WORDS));
        body.push_str("</p>\n");
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>Document {d}</title></head><body>\n{body}</body></html>\n"
    )
}

/// An EPUB 2 of `documents`, with an entry of the NCX for each section: the entries point
/// into the documents, as the entries of a converted PDF do.
fn epub(documents: &[String]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", deflated).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    )
    .unwrap();
    let mut manifest = String::new();
    let mut spine = String::new();
    let mut points = String::new();
    for (d, html) in documents.iter().enumerate() {
        manifest.push_str(&format!(
            "<item id=\"d{d}\" href=\"d{d}.xhtml\" media-type=\"application/xhtml+xml\"/>"
        ));
        spine.push_str(&format!("<itemref idref=\"d{d}\"/>"));
        for k in 0..SECTIONS {
            let n = d * SECTIONS + k;
            points.push_str(&format!(
                "<navPoint id=\"n{n}\" playOrder=\"{}\"><navLabel><text>Part {n}</text></navLabel><content src=\"d{d}.xhtml#s{k}\"/></navPoint>",
                n + 1
            ));
        }
        zip.start_file(format!("OEBPS/d{d}.xhtml"), deflated)
            .unwrap();
        zip.write_all(html.as_bytes()).unwrap();
    }
    zip.start_file("OEBPS/toc.ncx", deflated).unwrap();
    write!(
        zip,
        "<?xml version=\"1.0\"?><ncx xmlns=\"http://www.daisy.org/z3986/2005/ncx/\" version=\"2005-1\"><head/><docTitle><text>Long</text></docTitle><navMap>{points}</navMap></ncx>"
    )
    .unwrap();
    zip.start_file("OEBPS/content.opf", deflated).unwrap();
    write!(
        zip,
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"2.0\" unique-identifier=\"id\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:identifier id=\"id\">urn:uuid:5a0c3a8e-0f6b-4c1e-9d2a-7b4e8f1c2d3a</dc:identifier><dc:title>Long</dc:title><dc:language>en</dc:language></metadata><manifest>{manifest}<item id=\"ncx\" href=\"toc.ncx\" media-type=\"application/x-dtbncx+xml\"/></manifest><spine toc=\"ncx\">{spine}</spine></package>"
    )
    .unwrap();
    zip.finish().unwrap().into_inner()
}

#[test]
fn the_outline_of_a_long_book_holds_one_copy_of_its_documents() {
    let documents: Vec<String> = (0..DOCUMENTS).map(document).collect();
    let document_bytes: usize = documents.iter().map(String::len).sum();
    let book = epub(&documents);
    drop(documents);

    let start = LIVE.load(Ordering::SeqCst);
    PEAK.store(start, Ordering::SeqCst);
    let outline = outline(&book).unwrap();
    let grown = PEAK.load(Ordering::SeqCst).saturating_sub(start);

    // The outline is right: an entry for each section, at its place.
    let words = (WORDS + 1) as u64;
    assert_eq!(outline.entries.len(), DOCUMENTS * SECTIONS);
    assert_eq!(outline.words, (DOCUMENTS * SECTIONS) as u64 * words);
    for (n, entry) in outline.entries.iter().enumerate() {
        assert_eq!(entry.label, format!("Part {n}"));
        assert_eq!(entry.depth, 0);
        assert_eq!(entry.words_before, n as u64 * words, "entry {n}");
        assert!(entry.splittable, "entry {n}");
    }
    // The memory: the decompressed documents, and the parse of one document at a time.
    // The parsed text of every document takes more than 16 bytes for each character.
    assert!(
        grown < 4 * document_bytes,
        "the outline took {grown} bytes for {document_bytes} bytes of documents"
    );
}
