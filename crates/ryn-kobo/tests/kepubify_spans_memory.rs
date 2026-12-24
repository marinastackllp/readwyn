//! The allocator counts the bytes of the whole test binary, so it has only this test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::io::{Cursor, Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use zip::write::SimpleFileOptions;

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

fn chapter(text: &str) -> String {
    format!(
        "<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>T</title></head>\
         <body><p>{text}</p></body></html>"
    )
}

fn epub(path: &Path, chapters: &[(&str, String)]) {
    let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    for (name, html) in chapters {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(html.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

fn converted(path: &Path) -> zip::ZipArchive<Cursor<Vec<u8>>> {
    let (kepub, peak) = peak_of(|| ryn_kobo::kepubify::convert(path).unwrap());
    assert!(peak < 1 << 30, "the send of the book takes {peak} bytes");
    zip::ZipArchive::new(Cursor::new(kepub)).unwrap()
}

fn entry(kepub: &mut zip::ZipArchive<Cursor<Vec<u8>>>, name: &str) -> String {
    let mut html = String::new();
    let mut entry = kepub.by_name(name).unwrap();
    entry.read_to_string(&mut html).unwrap();
    html
}

#[test]
fn sec_the_spans_of_a_book_of_tiny_sentences_stay_in_the_memory_budget() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("dots.epub");
    let chapters = [
        ("a.xhtml", chapter("One sentence. Another one.")),
        ("b.xhtml", chapter(&". ".repeat(1 << 20))),
        ("c.xhtml", chapter(&". ".repeat(1 << 20))),
        ("d.xhtml", chapter(&". ".repeat(10 << 20))),
    ];
    epub(&path, &chapters);
    let source: usize = chapters.iter().map(|(_, html)| html.len()).sum();
    drop(chapters);
    let mut kepub = converted(&path);
    let written: usize = ["a.xhtml", "b.xhtml", "c.xhtml", "d.xhtml"]
        .iter()
        .map(|name| entry(&mut kepub, name).len())
        .sum();
    assert!(
        written < source + (65 << 20),
        "{source} bytes of chapters became {written} bytes"
    );
    let first = entry(&mut kepub, "a.xhtml");
    assert!(first.contains("<span class=\"koboSpan\" id=\"kobo.1.2\">Another one.</span>"));
    let last = entry(&mut kepub, "d.xhtml");
    assert_eq!(last.matches(". ").count(), 10 << 20);
    drop((kepub, first, last));

    // The tags of 1.3 million sentences just fit the limit.
    let drawing = format!("<svg><text>{}</text></svg>", "a".repeat(200 << 20));
    let text = drawing + &". ".repeat(1_300_000);
    epub(&path, &[("long.xhtml", chapter(&text))]);
    drop(text);
    let long = entry(&mut converted(&path), "long.xhtml");
    assert!(long.len() > 200 << 20, "{} bytes", long.len());
    let end = &long[long.len() - 200..];
    assert!(end.contains("id=\"kobo.1.1300000\""), "{end}");
}
