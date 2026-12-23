//! The allocator counts the bytes of the whole test binary, so it has only this test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_api::Format;
use ryn_fixtures::comics::{Packing, cb7};
use ryn_formats::comic;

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

fn page(width: u8, len: usize) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x11, 0x08, 0, 60, 0, width];
    bytes.extend([3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1]);
    bytes.resize(len, width);
    bytes
}

#[test]
fn sec_the_scan_of_a_cb7_does_not_hold_a_whole_block_in_memory() {
    const BYTES: usize = 32 << 20;
    const BOUND: usize = 8 << 20;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("long.cb7");
    let (first, second) = (page(41, 3_000), page(42, BYTES));
    let entries: [(&str, Option<&[u8]>); 2] =
        [("001.jpg", Some(&first)), ("002.jpg", Some(&second))];
    let file = cb7(&entries, Packing::Lzma2 { dictionary: 16 }, None);
    std::fs::write(&path, &file).unwrap();
    drop((first, second, file));
    let (scan, peak) = peak_of(|| comic::scan(&path, Format::Cb7).unwrap());
    let widths: Vec<u32> = scan.pages.iter().map(|p| p.width).collect();
    assert_eq!(widths, [41, 42]);
    assert!(peak < BOUND, "a block of {BYTES} bytes takes {peak} bytes");
}
