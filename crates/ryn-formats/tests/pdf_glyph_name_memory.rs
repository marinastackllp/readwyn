//! The allocator counts the bytes of the whole test binary, so it has only this test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::io::Write as _;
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

fn zlib(data: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

fn pdf_with_empty_glyph_names(count: usize) -> Vec<u8> {
    let cmap = [0u16, 1, 3, 0, 0, 12, 6, 10, 0, 0, 0]
        .map(u16::to_be_bytes)
        .concat();
    let mut post = vec![0, 2, 0, 0];
    post.resize(34 + count, 0);
    let mut program = [0u16, 1, 2, 0, 0, 0].map(u16::to_be_bytes).concat();
    for (tag, offset, length) in [
        (b"cmap", 44, cmap.len()),
        (b"post", 44 + cmap.len(), post.len()),
    ] {
        program.extend_from_slice(tag);
        for number in [0, offset, length] {
            program.extend_from_slice(&u32::try_from(number).unwrap().to_be_bytes());
        }
    }
    program.extend(cmap);
    program.extend(post);
    let packed = zlib(&program);
    let mut out = format!(
        "%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
        2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 600 800] >> endobj\n\
        3 0 obj << /Type /Page /Parent 2 0 R /Contents 5 0 R \
        /Resources << /Font << /F1 4 0 R >> >> >> endobj\n\
        5 0 obj << /Length 37 >>\nstream\nBT /F1 10 Tf 72 700 Td (Hello) Tj ET \nendstream endobj\n\
        4 0 obj << /Type /Font /Subtype /TrueType /FontDescriptor 6 0 R >> endobj\n\
        6 0 obj << /Type /FontDescriptor /Flags 4 /FontFile2 7 0 R >> endobj\n\
        7 0 obj << /Filter /FlateDecode /Length {} >>\nstream\n",
        packed.len()
    )
    .into_bytes();
    out.extend_from_slice(&packed);
    out.extend_from_slice(b"\nendstream endobj\n");
    out
}

#[test]
fn sec_the_glyph_names_of_a_font_take_a_bounded_memory() {
    const BYTES: usize = 4 << 20;
    const BOUND: usize = 32 << 20;
    let file = pdf_with_empty_glyph_names(BYTES);
    let document = PdfDocument::load(&file).unwrap();
    let (pages, peak) = peak_of(|| document.pages(1));
    assert_eq!(pages[0].content.spans[0].text, "Hello");
    assert!(
        peak < BOUND,
        "{BYTES} bytes of empty names take {peak} bytes"
    );
}
