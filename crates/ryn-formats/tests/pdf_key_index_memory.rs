//! The allocator counts the bytes of the whole test binary, so it has only this test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_formats::pdf::PdfDocument;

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

fn peak_of<T>(work: impl FnOnce() -> T) -> (T, usize) {
    let before = HELD.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    let out = work();
    (out, PEAK.load(Ordering::SeqCst) - before)
}

fn pdf_with_x_objects(pages: usize, names: usize) -> Vec<u8> {
    let kids: String = (0..pages).map(|p| format!("{} 0 R ", p + 10)).collect();
    let mut out = format!(
        "%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
        2 0 obj << /Type /Pages /Kids [{kids}] /Count {pages} /MediaBox [0 0 600 800] \
        /Resources << /XObject 3 0 R >> >> endobj\n\
        4 0 obj << /Length 11 >>\nstream\n/X00000 Do \nendstream endobj\n\
        5 0 obj << /Type /XObject /Subtype /Form /BBox [0 0 600 800] \
        /Resources << /Font << /F1 6 0 R >> >> /Length 37 >>\nstream\n\
        BT /F1 10 Tf 72 700 Td (Hello) Tj ET \nendstream endobj\n\
        6 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> endobj\n"
    );
    for page in 0..pages {
        out.push_str(&format!(
            "{} 0 obj << /Type /Page /Parent 2 0 R /Contents 4 0 R >> endobj\n",
            page + 10
        ));
    }
    out.push_str("3 0 obj <<");
    for name in 0..names {
        out.push_str(&format!("/X{name:05} 5 0 R"));
    }
    out.push_str(">> endobj\n");
    out.into_bytes()
}

#[test]
fn sec_the_pages_share_one_small_index_of_a_large_dictionary() {
    const PAGES: usize = 8;
    const NAMES: usize = 100_000;
    const BOUND: usize = 20 * NAMES;
    let file = pdf_with_x_objects(PAGES, NAMES);
    let document = PdfDocument::load(&file).unwrap();
    let (pages, peak) = peak_of(|| document.pages(PAGES));
    assert_eq!(pages.len(), PAGES);
    for page in &pages {
        assert_eq!(page.content.spans[0].text, "Hello");
    }
    assert!(peak < BOUND, "{NAMES} names take {peak} bytes");
}
