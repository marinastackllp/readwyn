#![no_main]

use std::sync::Arc;

use libfuzzer_sys::fuzz_target;
use ryn_convert::fuzz_api::{
    pdf_blocks, pdf_body_size, pdf_dictionary, pdf_page_lines, pdf_remove_furniture, pdf_runs,
};
use ryn_formats::pdf::{FontFace, PageContent, TextSpan};

// The input describes pages of text spans. A fuzzer that writes PDF files seldom reaches
// far coordinates and sizes; this target reaches them at once.
// The spans keep to what `ryn_formats::pdf` gives: a finite size above 0.01, an end
// that is not before the start, a rotation of 0, 90, 180, 270, or 1, and a page larger
// than 1 point each way. Coordinates can be very large, infinite, or NaN, as the
// matrix products of the content interpreter can make them.

/// Pieces of text that the layout and the flow treat in their own ways: running text,
/// capitals, page numbers, Roman numerals, a bracketed page number, leader dots, a
/// hyphen at a line end, a ligature, a note marker, and a single capital (a drop cap).
const WORDS: [&str; 16] = [
    "the",
    "running text of a page",
    "CHAPTER",
    "Word",
    "hyph-",
    "12",
    "xiv",
    "[15]",
    "Page 7",
    ". . . . . 9",
    "A",
    "\u{FB01}ne",
    "*",
    "1",
    "\u{2014}",
    "self-",
];

struct Input<'a> {
    data: &'a [u8],
    at: usize,
}

impl Input<'_> {
    fn byte(&mut self) -> u8 {
        let b = self.data.get(self.at).copied().unwrap_or(0);
        self.at += 1;
        b
    }

    fn done(&self) -> bool {
        self.at >= self.data.len()
    }

    fn number(&mut self) -> f64 {
        let low = self.byte();
        let high = self.byte();
        let raw = f64::from(i16::from_le_bytes([low, high]));
        match self.byte() % 16 {
            0 => raw * 1e6,
            1 => raw * 1e20,
            2 => raw * 1e300,
            3 => {
                if raw < 0.0 {
                    f64::NEG_INFINITY
                } else {
                    f64::INFINITY
                }
            }
            4 => f64::NAN,
            _ => raw / 16.0,
        }
    }

    /// A page size: finite or infinite (the difference of two finite numbers can
    /// overflow), larger than 1.
    fn page_size(&mut self, default: f64) -> f64 {
        let v = self.number().abs();
        if v > 1.0 { v } else { default }
    }

    fn span(&mut self) -> TextSpan {
        let mut text = String::new();
        for k in 0..=self.byte() % 4 {
            if k > 0 {
                text.push(' ');
            }
            text.push_str(WORDS[usize::from(self.byte() % 16)]);
        }
        let x0 = self.number();
        let x1 = (x0 + self.number().abs()).max(x0);
        let baseline = self.number();
        let size = self.number().abs();
        let size = if size.is_finite() && size > 0.01 {
            size
        } else {
            10.0
        };
        let style = self.byte();
        TextSpan {
            text,
            x0,
            x1,
            baseline,
            size,
            face: Arc::new(FontFace {
                name: String::new(),
                bold: style & 1 != 0,
                italic: style & 2 != 0,
                monospace: style & 4 != 0,
            }),
            invisible: style & 8 != 0,
            rotation: [0, 90, 180, 270, 1][usize::from(style >> 4) % 5],
        }
    }
}

fuzz_target!(|data: &[u8]| {
    let mut input = Input { data, at: 0 };
    let page_count = 1 + usize::from(input.byte() % 4);
    let mut contents: Vec<PageContent> = Vec::with_capacity(page_count);
    for _ in 0..page_count {
        let width = input.page_size(612.0);
        let height = input.page_size(792.0);
        let span_count = usize::from(input.byte() % 48);
        let mut spans = Vec::with_capacity(span_count);
        for _ in 0..span_count {
            if input.done() {
                break;
            }
            spans.push(input.span());
        }
        contents.push(PageContent {
            width,
            height,
            spans,
            ..PageContent::default()
        });
    }
    let mut pages: Vec<_> = contents
        .iter()
        .enumerate()
        .map(|(index, content)| pdf_page_lines(content, index))
        .collect();
    let markers = pdf_remove_furniture(&mut pages);
    let body = pdf_body_size(&pages);
    let blocks = pdf_blocks(pages, &[], &markers, body);
    let dictionary = pdf_dictionary(&blocks);
    for block in &blocks {
        let _ = pdf_runs(block, &dictionary);
    }
});
