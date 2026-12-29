//! Keep this one test only: the allocator counts the bytes of each test that runs at the same time.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_metadata::{Cover, MAX_COVER_SIDE, MAX_DECODE_BYTES, cap_cover};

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

/// One decode in full takes over 64 MB.
const MAX_CAP_BYTES: usize = 40 << 20;

#[test]
fn sec_a_cover_over_the_decode_limit_never_takes_the_memory_of_a_full_decode() {
    let side = 5000;
    assert!(u64::from(side).pow(2) * 3 > MAX_DECODE_BYTES);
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
