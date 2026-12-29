//! The allocator counts the bytes of the whole test binary, so it has only this test.

mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use common::builders::{CONTAINER, zip_file};
use ryn_api::Format;
use ryn_formats::{read_accessibility, read_metadata};

static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static ALLOCATED: AtomicUsize = AtomicUsize::new(0);

struct Counting;

fn grew(by: usize) {
    let held = HELD.fetch_add(by, Ordering::SeqCst) + by;
    PEAK.fetch_max(held, Ordering::SeqCst);
    ALLOCATED.fetch_add(by, Ordering::SeqCst);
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

fn nested(open: impl Fn(usize) -> String, close: &str, text: &str) -> String {
    let opened: String = (0..200).map(open).collect();
    format!("{opened}{text}{}", close.repeat(200))
}

#[test]
fn sec_a_long_value_of_a_package_is_not_copied_for_each_element_or_word() {
    const BOUND: usize = 8 << 20;
    let long = "x".repeat(200_000);
    let packages = [
        (
            "the words of a rel",
            format!(
                "<link rel=\"{}\" href=\"{long}\"/>",
                "a11y:certifierReport unknown ".repeat(200)
            ),
        ),
        (
            "nested properties",
            nested(
                |_| "<meta property=\"schema:accessibilityFeature\">".to_owned(),
                "</meta>",
                &long,
            ),
        ),
        (
            "nested refinements",
            nested(
                |i| format!("<meta refines=\"#c{i}\" property=\"role\">"),
                "</meta>",
                &long,
            ),
        ),
        (
            "nested creators",
            nested(|_| "<dc:creator>".to_owned(), "</dc:creator>", &long),
        ),
        (
            "a refinement of many titles",
            format!(
                "<meta refines=\"#a\" property=\"title-type\">{long}</meta>{}",
                "<dc:title id=\"a\">Zoo</dc:title>".repeat(200)
            ),
        ),
    ];
    let mut over = Vec::new();
    for (what, metadata) in packages {
        let opf = format!("<package version=\"3.0\"><metadata>{metadata}</metadata></package>");
        let epub = zip_file(&[
            ("mimetype", b"application/epub+zip"),
            ("META-INF/container.xml", CONTAINER),
            ("OPS/package.opf", opf.as_bytes()),
        ]);
        let (_dir, path) = common::write_temp("long.epub", &epub);
        let before = HELD.load(Ordering::SeqCst);
        PEAK.store(before, Ordering::SeqCst);
        ALLOCATED.store(0, Ordering::SeqCst);
        read_metadata(&path, Format::Epub).unwrap();
        read_accessibility(&path).unwrap();
        let peak = PEAK.load(Ordering::SeqCst) - before;
        let allocated = ALLOCATED.load(Ordering::SeqCst);
        eprintln!("{what}: a peak of {peak} bytes, {allocated} bytes allocated");
        if peak >= BOUND || allocated >= 2 * BOUND {
            over.push((what, peak, allocated));
        }
    }
    assert!(over.is_empty(), "over {BOUND} bytes: {over:?}");
}
