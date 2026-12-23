//! The memory of the operands of a content stream and of a CMap. The test binary counts
//! the bytes that it holds with its own allocator, so it has only this test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_api::Format;
use ryn_formats::extract_text;
use ryn_formats::pdf::PdfDocument;

/// The bytes that the test holds now, and the most that it held since the last reset.
static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

struct Counting;

fn grew(by: usize) {
    let held = HELD.fetch_add(by, Ordering::SeqCst) + by;
    PEAK.fetch_max(held, Ordering::SeqCst);
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let block = unsafe { System.alloc(layout) };
        if !block.is_null() {
            grew(layout.size());
        }
        block
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let block = unsafe { System.alloc_zeroed(layout) };
        if !block.is_null() {
            grew(layout.size());
        }
        block
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        unsafe { System.dealloc(block, layout) };
        HELD.fetch_sub(layout.size(), Ordering::SeqCst);
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let moved = unsafe { System.realloc(block, layout, new_size) };
        if !moved.is_null() {
            HELD.fetch_sub(layout.size(), Ordering::SeqCst);
            grew(new_size);
        }
        moved
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// A PDF of one page with the font `F1`, whose ToUnicode CMap is `cmap`.
fn pdf(content: &[u8], cmap: &[u8]) -> Vec<u8> {
    let mut data = b"%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
        2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 600 800] >> endobj\n\
        3 0 obj << /Type /Page /Parent 2 0 R /Contents 5 0 R \
        /Resources << /Font << /F1 4 0 R >> >> >> endobj\n\
        4 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Times-Roman \
        /ToUnicode 6 0 R >> endobj\n"
        .to_vec();
    for (id, stream) in [(5, content), (6, cmap)] {
        data.extend_from_slice(
            format!("{id} 0 obj << /Length {} >>\nstream\n", stream.len()).as_bytes(),
        );
        data.extend_from_slice(stream);
        data.extend_from_slice(b"\nendstream endobj\n");
    }
    data
}

/// The most bytes that `work` held above what the test held before it.
fn peak_of<T>(work: impl FnOnce() -> T) -> (T, usize) {
    let before = HELD.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    let out = work();
    (out, PEAK.load(Ordering::SeqCst) - before)
}

#[test]
fn sec_operands_without_an_operator_take_a_bounded_memory() {
    const BYTES: usize = 4 << 20;
    // The content and its copies, and the operands of one operator.
    const BOUND: usize = 40 << 20;
    let mut over = Vec::new();
    let mut check = |what: String, peak: usize| {
        if peak > BOUND {
            over.push(format!("{what}: {peak} bytes"));
        }
    };
    let shown = b" BT /F1 10 Tf 72 700 Td (Hello) Tj ET";
    for (start, item, end) in [
        ("", "1 ", ""),
        ("", ".5 ", ""),
        ("[", "1 ", "] TJ"),
        ("", "[1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1] ", "TJ"),
        ("/P <<", "/A 1 ", ">> DP"),
        ("BI ", "/A 1 ", "ID x EI"),
    ] {
        let mut content = start.as_bytes().to_vec();
        content.extend(item.bytes().cycle().take(BYTES / item.len() * item.len()));
        content.extend_from_slice(end.as_bytes());
        content.extend_from_slice(shown);
        let file = pdf(&content, b"");
        drop(content);

        let document = PdfDocument::load(&file).unwrap();
        let (pages, peak) = peak_of(|| document.pages(1));
        check(format!("the page of {start}{item}"), peak);
        assert_eq!(pages[0].content.spans[0].text, "Hello");
        drop((document, pages));

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("book.pdf");
        std::fs::write(&path, &file).unwrap();
        drop(file);
        let (text, peak) = peak_of(|| extract_text(&path, Format::Pdf).unwrap());
        check(format!("the text of {start}{item}"), peak);
        assert_eq!(text, "Hello");
    }

    let mut cmap = b"1 beginbfrange <00> <01> [".to_vec();
    cmap.extend(b"1 ".iter().cycle().take(BYTES));
    cmap.extend_from_slice(b"] endbfrange 1 beginbfchar <48> <004A> endbfchar");
    let document = PdfDocument::load(&pdf(shown, &cmap)).unwrap();
    drop(cmap);
    let (pages, peak) = peak_of(|| document.pages(1));
    check("the CMap".to_owned(), peak);
    assert_eq!(pages[0].content.spans[0].text, "Jello");
    assert!(over.is_empty(), "{over:#?}");
}
