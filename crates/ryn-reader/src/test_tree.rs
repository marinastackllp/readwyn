use std::path::PathBuf;

use ryn_api::{Inline, LinkTarget, RenderBlock, StyledRun, TextBlock};
use ryn_formats::NoteText;

use crate::tree::{Built, ImageInfo, Resolver, build_chapter};

/// The resolver of a chapter without a style sheet, a link target, a note, and a picture.
pub fn resolver() -> Resolver<'static> {
    Resolver {
        style_sheet: &|_| None,
        link: &|_| None,
        footnote: &|_, _| None,
        image: &|_| None,
    }
}

pub fn any_link(_: &str) -> Option<LinkTarget> {
    Some(LinkTarget::default())
}

pub fn note_of(href: &str, _: Option<&str>) -> Option<NoteText> {
    Some(NoteText {
        text: format!("The note {href}."),
        ..NoteText::default()
    })
}

pub fn picture(width: u32, height: u32) -> impl Fn(&str) -> Option<ImageInfo> {
    move |src| {
        Some(ImageInfo {
            path: PathBuf::from(src),
            width: Some(width),
            height: Some(height),
        })
    }
}

pub fn built(html: &str) -> Built {
    build_chapter(html, &resolver())
}

pub fn texts(blocks: &[RenderBlock]) -> Vec<&TextBlock> {
    blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Text(t) => Some(t),
            _ => None,
        })
        .collect()
}

pub fn texts_and_cells(blocks: &[RenderBlock]) -> Vec<&TextBlock> {
    blocks
        .iter()
        .flat_map(|b| match b {
            RenderBlock::Text(t) => vec![t],
            RenderBlock::Table { rows, .. } => rows.iter().flatten().flatten().collect(),
            _ => Vec::new(),
        })
        .collect()
}

/// A line break is `|`.
pub fn text(block: &TextBlock) -> String {
    block
        .inlines
        .iter()
        .map(|i| match i {
            Inline::Text(run) => run.text.as_str(),
            Inline::LineBreak => "|",
        })
        .collect()
}

pub fn runs(block: &TextBlock) -> Vec<&StyledRun> {
    block
        .inlines
        .iter()
        .filter_map(|i| match i {
            Inline::Text(run) => Some(run),
            Inline::LineBreak => None,
        })
        .collect()
}
