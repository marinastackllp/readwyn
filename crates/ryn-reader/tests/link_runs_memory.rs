//! The memory of a link of many runs (`docs/security.md`): each run of a link shares the
//! one target of the link, with the text of its footnote. Before the fix, each run held a
//! copy of the target: a link of 40,000 runs to a note of 1,000 characters (the longest
//! note text that the reader gives) held 40 MB of copies of the note. The test binary counts the bytes that it holds with its own
//! allocator, so it has only this test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_api::{Inline, RenderBlock};
use ryn_fixtures::books::{BookSpec, epub};
use ryn_reader::ReaderDoc;

/// The bytes that the test holds now.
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

const RUNS: usize = 40_000;
/// The longest note text that the reader gives (`MAX_NOTE` of `ryn-formats`).
const NOTE_CHARS: usize = 1_000;

#[test]
fn sec_the_runs_of_a_link_share_its_target() {
    // One link of RUNS runs: each run is in italics or not, so no two runs join.
    let mut link = String::from("<a epub:type=\"noteref\" href=\"#note\">");
    for i in 0..RUNS {
        if i % 2 == 0 {
            link.push_str("<i>x</i>");
        } else {
            link.push('y');
        }
    }
    link.push_str("</a>");
    let note = "n".repeat(2 * NOTE_CHARS);
    let mut spec = BookSpec::new("Links", "An Author");
    spec.markup = true;
    spec.chapters = vec![vec![format!("Text {link} more.")]];
    spec.blocks = vec![(
        0,
        1,
        format!("<aside epub:type=\"footnote\" id=\"note\"><p>{note}</p></aside>"),
    )];
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("links.epub");
    std::fs::write(&path, epub(&spec)).unwrap();
    let doc = ReaderDoc::open(&path, &dir.path().join("images")).unwrap();
    let index = (0..doc.chapters().len())
        .find(|&i| {
            doc.chapter_text(i)
                .is_some_and(|text| text.text().contains("xyxy"))
        })
        .expect("the chapter of the link");

    let before = HELD.load(Ordering::SeqCst);
    let chapter = doc.chapter(index).unwrap();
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
    assert!(runs.len() >= RUNS, "the link has {} runs", runs.len());
    assert!(
        runs.iter().all(|link| link
            .footnote
            .as_ref()
            .is_some_and(|n| n.starts_with(&"n".repeat(NOTE_CHARS)))),
        "each run of the link has the text of the note"
    );
    // The runs take about 8 MB, and one copy of the note 1 KB.
    assert!(
        held < 20 * 1024 * 1024,
        "the chapter holds {held} bytes: each run of the link holds a copy of the note"
    );
}
