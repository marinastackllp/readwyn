//! The memory of the images of a PDF: an image of one pixel whose few bytes inflate to
//! 200 MiB takes a small part of that, whatever its last filter is.
//!
//! The test binary counts the bytes that it allocates (`Counting`), so it holds this one
//! test only: another test that runs at the same time would count too.

use std::alloc::{GlobalAlloc, Layout, System};
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};

use flate2::Compression;
use flate2::write::ZlibEncoder;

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

const PAYLOAD: usize = 200 << 20;
const PEAK_LIMIT: usize = 100 << 20;

/// `PAYLOAD` zeros, compressed twice with zlib.
fn bomb() -> Vec<u8> {
    let inner = ZlibEncoder::new(Vec::new(), Compression::best());
    let mut outer = ZlibEncoder::new(inner, Compression::best());
    let zeros = vec![0; 1 << 20];
    for _ in 0..PAYLOAD / zeros.len() {
        outer.write_all(&zeros).unwrap();
    }
    outer.finish().unwrap().finish().unwrap()
}

/// A PDF of one page with a line of text and two images of one pixel. `image` holds the
/// entries of the dictionary of each image, and object 8 is a soft mask for them.
fn pdf(image: &str, bomb: &[u8]) -> Vec<u8> {
    let content = "BT /F1 12 Tf 72 720 Td (A page with small images) Tj ET\n\
                   q 100 0 0 100 72 400 cm /A Do Q q 100 0 0 100 300 400 cm /B Do Q";
    let mut out = format!(
        "%PDF-1.4\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n\
         2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 612 792] >>\nendobj\n\
         3 0 obj\n<< /Type /Page /Parent 2 0 R /Contents 5 0 R /Resources \
         << /Font << /F1 4 0 R >> /XObject << /A 6 0 R /B 7 0 R >> >> >>\nendobj\n\
         4 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n\
         5 0 obj\n<< /Length {} >>\nstream\n{content}\nendstream\nendobj\n",
        content.len()
    )
    .into_bytes();
    let filters = "/Filter [/FlateDecode /FlateDecode]";
    for (id, entries) in [(6, image), (7, image), (8, filters)] {
        out.extend_from_slice(
            format!(
                "{id} 0 obj\n<< /Type /XObject /Subtype /Image /Width 1 /Height 1 \
                 /ColorSpace /DeviceGray /BitsPerComponent 8 {entries} /Length {} >>\nstream\n",
                bomb.len()
            )
            .as_bytes(),
        );
        out.extend_from_slice(bomb);
        out.extend_from_slice(b"\nendstream\nendobj\n");
    }
    out.extend_from_slice(b"trailer\n<< /Root 1 0 R >>\n%%EOF\n");
    out
}

#[test]
fn sec_an_image_of_one_pixel_does_not_inflate_its_whole_stream() {
    let bomb = bomb();
    let images = [
        "/Filter [/FlateDecode /FlateDecode]",
        "/Filter [/FlateDecode /FlateDecode /JPXDecode]",
        "/Filter [/FlateDecode /FlateDecode /JBIG2Decode]",
        "/Filter [/FlateDecode /FlateDecode /CCITTFaxDecode]",
        "/Filter [/FlateDecode /FlateDecode /DCTDecode]",
        "/SMask 8 0 R",
    ];
    let mut over = Vec::new();
    for image in images {
        let pdf = pdf(image, &bomb);
        let before = LIVE.load(Ordering::SeqCst);
        PEAK.store(before, Ordering::SeqCst);
        ryn_convert::convert(&pdf).unwrap();
        let peak = PEAK.load(Ordering::SeqCst) - before;
        if peak > PEAK_LIMIT {
            over.push(format!("{image}: {} MiB", peak >> 20));
        }
    }
    assert!(over.is_empty(), "{over:#?}");
}
