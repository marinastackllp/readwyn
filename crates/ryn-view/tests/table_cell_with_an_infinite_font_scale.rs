//! The layout of a table cell whose text has an infinite size ends.
//!
//! `ryn-reader` multiplies the font size of each nested inline element into
//! `RunStyle::scale`, and limits the product (`ryn_api::font_scale`). A chapter can also
//! come from another Mac, so the layout takes a scale only through `font_scale` too: 100
//! nested `<span style="font-size:250%">` give 2.5^100, which is `f32::INFINITY`. Such a
//! run in a table cell gave lines of infinite height, and the cut of the row between
//! pages never placed a line.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ryn_api::{Inline, RenderBlock, RenderChapter, RunStyle, StyledRun, TextBlock};
use ryn_view::reader::layout::{FragmentFont, LayoutConfig, Measure, paginate};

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

/// The scale of the text inside `levels` nested elements with `font-size: 250%`, as
/// `ryn-reader` computes it: each element multiplies the scale of its parent by 2.5.
fn nested_scale(levels: usize) -> f32 {
    (0..levels).fold(1.0f32, |scale, _| scale * 2.5)
}

fn run(text: &str, start: u32, scale: f32) -> Inline {
    Inline::Text(StyledRun {
        text: text.into(),
        start,
        style: RunStyle {
            scale,
            ..RunStyle::default()
        },
        ..Default::default()
    })
}

#[test]
fn a_table_cell_inside_100_nested_spans_of_font_size_250_percent_is_laid_out() {
    let scale = nested_scale(100);
    assert!(
        scale.is_infinite(),
        "precondition: 2.5^100 overflows f32 to infinity, got {scale}"
    );
    // `<table><tr><td>` + 100 x `<span style="font-size:250%">` + `a<br/>b` + closes.
    let cell = TextBlock {
        scale: 1.0,
        inlines: vec![run("a", 0, scale), Inline::LineBreak, run("b", 2, scale)],
        ..TextBlock::default()
    };
    let chapter = RenderChapter {
        index: 0,
        path: "text/chapter1.xhtml".into(),
        blocks: vec![RenderBlock::Table {
            rows: vec![vec![vec![cell]]],
            headers: Vec::new(),
            style: ryn_api::TableStyle::default(),
        }],
        length: 3,
        ..RenderChapter::default()
    };
    let config = LayoutConfig {
        width: 560.0,
        height: 700.0,
        font_size: 19.0,
        line_spacing: 1.5,
        hyphenate: false,
    };

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let layout = paginate(&chapter, &config, &FakeMeasure);
        let _ = tx.send(layout.pages.len());
    });
    // The layout of this chapter takes microseconds. The thread that loops allocates a
    // page each turn, so the wait stays short; the process ends after the test fails.
    match rx.recv_timeout(Duration::from_secs(2)) {
        Ok(pages) => assert!(pages >= 1, "the chapter has at least one page"),
        Err(_) => panic!(
            "the layout of a table cell whose text has an infinite size \
             (100 nested spans of font-size 250%) did not end within 2 s: `place_row` loops \
             forever, and the reader hangs on the chapter"
        ),
    }
}
