//! The scale of the text inside many nested elements with a large or a small
//! `font-size` stays in the limits of `ryn_api::font_scale`: the product of the scales
//! never overflows `f32`.

use super::*;
use ryn_api::{MAX_FONT_SCALE, MIN_FONT_SCALE};

fn no_style_sheet(_: &str) -> Option<String> {
    None
}

fn no_link(_: &str) -> Option<ryn_api::LinkTarget> {
    None
}

fn no_footnote(_: &str, _: Option<&str>) -> Option<String> {
    None
}

fn no_image(_: &str) -> Option<ImageInfo> {
    None
}

fn chapter(body: &str) -> Built {
    let resolver = Resolver {
        style_sheet: &no_style_sheet,
        link: &no_link,
        footnote: &no_footnote,
        image: &no_image,
    };
    build_chapter(body, &resolver)
}

/// The text blocks of `blocks`, also the cells of a table.
fn texts(blocks: &[RenderBlock]) -> Vec<&TextBlock> {
    blocks
        .iter()
        .flat_map(|b| match b {
            RenderBlock::Text(t) => vec![t],
            RenderBlock::Table { rows, .. } => rows.iter().flatten().flatten().collect(),
            _ => Vec::new(),
        })
        .collect()
}

/// The scale of each run of text of `blocks`.
fn run_scales(blocks: &[RenderBlock]) -> Vec<f32> {
    texts(blocks)
        .into_iter()
        .flat_map(|t| &t.inlines)
        .filter_map(|i| match i {
            Inline::Text(run) => Some(run.style.scale),
            Inline::LineBreak => None,
        })
        .collect()
}

#[test]
fn the_text_inside_100_nested_spans_of_font_size_250_percent_has_the_largest_scale() {
    let open = "<span style=\"font-size:250%\">".repeat(100);
    let close = "</span>".repeat(100);
    let built = chapter(&format!(
        "<table><tr><td>{open}a<br/>b{close}</td></tr></table>"
    ));
    let scales = run_scales(&built.blocks);
    assert!(!scales.is_empty(), "the cell has its runs");
    assert!(
        scales.iter().all(|s| *s == MAX_FONT_SCALE),
        "the scales of the runs: {scales:?}"
    );
}

#[test]
fn the_text_inside_100_nested_spans_of_font_size_50_percent_has_the_smallest_scale() {
    let open = "<span style=\"font-size:50%\">".repeat(100);
    let close = "</span>".repeat(100);
    let built = chapter(&format!("<p>{open}tiny{close}</p>"));
    let scales = run_scales(&built.blocks);
    assert!(!scales.is_empty(), "the paragraph has its run");
    assert!(
        scales.iter().all(|s| *s == MIN_FONT_SCALE),
        "the scales of the runs: {scales:?}"
    );
}

#[test]
fn a_block_inside_100_nested_divs_of_font_size_250_percent_has_the_largest_scale() {
    let open = "<div style=\"font-size:250%\">".repeat(100);
    let close = "</div>".repeat(100);
    let built = chapter(&format!("{open}<p>big</p>{close}"));
    let blocks = texts(&built.blocks);
    assert!(!blocks.is_empty(), "the chapter has its paragraph");
    assert!(
        blocks.iter().all(|t| t.scale == MAX_FONT_SCALE),
        "the scales of the blocks: {:?}",
        blocks.iter().map(|t| t.scale).collect::<Vec<_>>()
    );
}
