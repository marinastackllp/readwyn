//! This binary counts the bytes that it holds with its own allocator, so it has only this test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_api::{Inline, RenderBlock};
use ryn_fixtures::plain_book;
use ryn_reader::ReaderDoc;

static HELD: AtomicUsize = AtomicUsize::new(0);

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let block = unsafe { System.alloc(layout) };
        if !block.is_null() {
            HELD.fetch_add(layout.size(), Ordering::SeqCst);
        }
        block
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let block = unsafe { System.alloc_zeroed(layout) };
        if !block.is_null() {
            HELD.fetch_add(layout.size(), Ordering::SeqCst);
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
            HELD.fetch_add(new_size, Ordering::SeqCst);
        }
        moved
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

const RUNS: usize = 4_000;
const NOTE_CHARS: usize = 1_000;

#[test]
fn sec_the_runs_of_a_link_share_its_target() {
    let link = "<i>x</i>y".repeat(RUNS / 2);
    let note = "n".repeat(2 * NOTE_CHARS);
    let chapter = format!(
        "<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><body>\
         <p>Text <a epub:type=\"noteref\" href=\"#note\">{link}</a> more.</p>\
         <aside epub:type=\"footnote\" id=\"note\"><p>{note}</p></aside></body></html>"
    );
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("links.epub");
    std::fs::write(&path, plain_book::epub(&[("a.xhtml", &chapter)])).unwrap();
    let doc = ReaderDoc::open(&path, &dir.path().join("images")).unwrap();

    let before = HELD.load(Ordering::SeqCst);
    let chapter = doc.chapter(0).unwrap();
    let held = HELD.load(Ordering::SeqCst).saturating_sub(before);

    let runs: Vec<_> = chapter
        .blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Text(t) => Some(t),
            _ => None,
        })
        .flat_map(|t| &t.inlines)
        .filter_map(|i| match i {
            Inline::Text(run) => run.link.as_ref(),
            Inline::LineBreak => None,
        })
        .collect();
    assert_eq!(runs.len(), RUNS);
    assert!(
        runs.iter().all(|link| link
            .footnote
            .as_ref()
            .is_some_and(|n| n.starts_with(&"n".repeat(NOTE_CHARS)))),
        "each run of the link has the text of the note"
    );
    // A run takes about 200 bytes.
    assert!(
        held < RUNS * NOTE_CHARS / 2,
        "the chapter holds {held} bytes: each run of the link holds a copy of the note"
    );
}
