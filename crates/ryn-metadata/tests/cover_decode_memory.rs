//! The memory of the cap of a large fetched cover (`docs/security.md`, "Outbound
//! connections"): a cover over the cap whose decode in full would take more than
//! `MAX_DECODE_BYTES` decodes at a reduced size (a JPEG at 1/2, 1/4, or 1/8 of its size).
//! A JPEG of 8000 x 8000 pixels took 355 MiB when it decoded in full.
//!
//! The test binary counts the bytes that it allocates (`Counting`), so it holds this one
//! test only: another test that runs at the same time would count too.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_metadata::{Cover, MAX_COVER_SIDE, cap_cover};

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

/// The most bytes that the cap of the cover may allocate on top of its file: one decode in
/// full of the RGB pixels takes 192 MB.
const MAX_CAP_BYTES: usize = 100 << 20;

#[test]
fn sec_a_cover_of_sixty_four_megapixels_decodes_at_a_reduced_size() {
    let side = 8000;
    let bytes = ryn_fixtures::books::cover_jpeg_sized([200, 120, 40], [20, 20, 80], side, side);
    let cover = Cover {
        bytes,
        extension: "jpg".to_owned(),
        width: u32::from(side),
        height: u32::from(side),
    };
    let before = LIVE.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    let capped = cap_cover(cover).unwrap();
    let used = PEAK.load(Ordering::SeqCst) - before;
    assert!(
        used <= MAX_CAP_BYTES,
        "the cap of a cover of {side} x {side} allocated {used} bytes"
    );
    assert_eq!(
        (capped.width, capped.height),
        (MAX_COVER_SIDE, MAX_COVER_SIDE)
    );
    let stored = image::load_from_memory(&capped.bytes).unwrap();
    assert_eq!(
        (stored.width(), stored.height()),
        (MAX_COVER_SIDE, MAX_COVER_SIDE)
    );
}
