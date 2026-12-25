//! The text of a footnote card whose note has formulas.

use std::ops::Range;

use ryn_api::{Formula, Inline, RenderBlock, RenderChapter, RunStyle, StyledRun, TextBlock};

use super::layout::{LayoutConfig, Measure, Page, paginate};

pub const TEXT_SIZE: f32 = 14.5;
pub const LINE_HEIGHT: f32 = 23.0;

/// The card scrolls, so the note is one page.
const PAGE_HEIGHT: f32 = 1_000_000.0;

#[derive(Default)]
struct Lines {
    blocks: Vec<RenderBlock>,
    inlines: Vec<Inline>,
}

impl Lines {
    fn end(&mut self) {
        let inlines = std::mem::take(&mut self.inlines);
        if !inlines.is_empty() {
            self.blocks.push(RenderBlock::Text(TextBlock {
                scale: 1.0,
                inlines,
                ..TextBlock::default()
            }));
        }
    }

    fn run(&mut self, chars: &[char], range: Range<usize>, formula: Option<u32>) {
        self.inlines.push(Inline::Text(StyledRun {
            text: chars[range.clone()].iter().collect(),
            start: range.start as u32,
            style: RunStyle {
                scale: 1.0,
                ..RunStyle::default()
            },
            formula,
            ..StyledRun::default()
        }));
    }

    fn text(&mut self, chars: &[char], range: Range<usize>) {
        let mut at = range.start;
        for line in chars[range].split(|&c| c == '\n') {
            if at > 0 && chars[at - 1] == '\n' {
                self.end();
            }
            let blank = line.iter().take_while(|c| c.is_whitespace()).count();
            let from = if self.inlines.is_empty() { blank } else { 0 };
            if from < line.len() {
                self.run(chars, at + from..at + line.len(), None);
            }
            at += line.len() + 1;
        }
    }
}

/// The places can come from another computer: a formula that does not fit shows in its words.
pub fn page(note: &str, formulas: &[Formula], width: f32, measure: &dyn Measure) -> Page {
    let chars: Vec<char> = note.chars().collect();
    let mut lines = Lines::default();
    let mut drawn: Vec<Formula> = Vec::new();
    let mut at = 0;
    for formula in formulas {
        let place = formula.start as usize..formula.end as usize;
        if place.start < at || place.is_empty() || place.end > chars.len() {
            continue;
        }
        lines.text(&chars, at..place.start);
        at = place.end;
        if formula.block {
            lines.end();
        }
        lines.run(&chars, place, Some(drawn.len() as u32));
        if formula.block {
            lines.end();
        }
        drawn.push(formula.clone());
    }
    lines.text(&chars, at..chars.len());
    lines.end();
    let chapter = RenderChapter {
        blocks: lines.blocks,
        formulas: drawn,
        length: chars.len() as u32,
        ..RenderChapter::default()
    };
    let config = LayoutConfig {
        width,
        height: PAGE_HEIGHT,
        font_size: TEXT_SIZE,
        line_spacing: LINE_HEIGHT / TEXT_SIZE,
        hyphenate: false,
        scroll: true,
    };
    let page = paginate(&chapter, &config, measure)
        .pages
        .into_iter()
        .next();
    let mut page = page.map_or_else(Page::default, std::sync::Arc::unwrap_or_clone);
    let bottoms = page.lines.iter().map(|line| line.top + line.height);
    page.height = bottoms.fold(0.0, f32::max);
    page
}

#[cfg(test)]
#[path = "note_tests.rs"]
mod tests;
