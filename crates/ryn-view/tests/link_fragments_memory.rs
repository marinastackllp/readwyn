//! The memory of the layout of a long link (`docs/security.md`): each fragment of a link
//! shares the one target of its run, with the text of its footnote. Before the fix, each
//! word of the link held a copy of the target: a link of 10,000 words to a note of 8,000
//! characters held 80 MB of copies of the note. The test binary counts the bytes that it
//! holds with its own allocator, so it has only this test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_api::{Inline, LinkTarget, RenderBlock, RenderChapter, RunStyle, StyledRun, TextBlock};
use ryn_view::reader::layout::{FragmentFont, LayoutConfig, Measure, paginate};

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

/// Every character is half the size wide; ascent 0.8, descent 0.2 of the size (the
/// `FakeMeasure` of `crates/ryn-view/src/reader/layout_tests.rs`).
struct FakeMeasure;

impl Measure for FakeMeasure {
    fn width(&self, text: &str, _: FragmentFont, size: f32) -> f32 {
        text.chars().count() as f32 * size * 0.5
    }
    fn metrics(&self, _: FragmentFont, size: f32) -> (f32, f32) {
        (size * 0.8, size * 0.2)
    }
    fn x_for_char(&self, _: &str, _: FragmentFont, size: f32, index: usize) -> f32 {
        index as f32 * size * 0.5
    }
    fn char_at_x(&self, text: &str, _: FragmentFont, size: f32, x: f32) -> usize {
        ((x / (size * 0.5)).round().max(0.0) as usize).min(text.chars().count())
    }
}

const WORDS: usize = 10_000;
const NOTE_CHARS: usize = 8_000;

#[test]
fn sec_the_fragments_of_a_link_share_its_target() {
    let text = vec!["word"; WORDS].join(" ");
    let length = text.chars().count() as u32;
    let link = LinkTarget {
        footnote: Some("n".repeat(NOTE_CHARS)),
        ..LinkTarget::default()
    };
    let chapter = RenderChapter {
        path: "text/chapter1.xhtml".into(),
        blocks: vec![RenderBlock::Text(TextBlock {
            scale: 1.0,
            inlines: vec![Inline::Text(StyledRun {
                text,
                start: 0,
                style: RunStyle {
                    scale: 1.0,
                    ..RunStyle::default()
                },
                link: Some(link.into()),
                ..Default::default()
            })],
            ..TextBlock::default()
        })],
        length,
        ..RenderChapter::default()
    };
    let config = LayoutConfig {
        width: 560.0,
        height: 700.0,
        font_size: 19.0,
        line_spacing: 1.5,
        hyphenate: false,
    };

    let before = HELD.load(Ordering::SeqCst);
    let layout = paginate(&chapter, &config, &FakeMeasure);
    let held = HELD.load(Ordering::SeqCst).saturating_sub(before);

    let fragments: Vec<_> = layout
        .pages
        .iter()
        .flat_map(|page| &page.lines)
        .flat_map(|line| &line.fragments)
        .filter(|fragment| !fragment.text.trim().is_empty())
        .collect();
    assert!(fragments.len() >= WORDS, "{} fragments", fragments.len());
    assert!(
        fragments.iter().all(|fragment| fragment
            .link
            .as_ref()
            .and_then(|link| link.footnote.as_ref())
            .is_some_and(|note| note.len() == NOTE_CHARS)),
        "each word of the link has the text of the note"
    );
    // The fragments and the pages take some MB.
    assert!(
        held < 16 * 1024 * 1024,
        "the layout holds {held} bytes: each word of the link holds a copy of the note"
    );
}
