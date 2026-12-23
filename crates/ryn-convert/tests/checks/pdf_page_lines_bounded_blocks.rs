// Regression test of the crash of the fuzz target `pdf_page_lines`
// (`fuzz/ryn-convert/fuzz_targets/pdf_page_lines.rs`). The input describes two pages;
// the first holds one span that ends at about 3 * 10^302. The column edges of
// `pdf/flow.rs` rounded the end to `i64::MAX` and looked up the end plus 1, which
// overflowed. The test decodes the input as the fuzz target does and runs the same steps.

use std::sync::Arc;

use ryn_convert::fuzz_api::{
    pdf_blocks, pdf_body_size, pdf_dictionary, pdf_page_lines, pdf_remove_furniture, pdf_runs,
};
use ryn_formats::pdf::{FontFace, PageContent, TextSpan};

/// The pieces of text of the fuzz target, in its order: the input picks them by index.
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

/// The decoder of the fuzz target: the same bytes give the same pages.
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
            starts: Vec::new(),
            rotation: [0, 90, 180, 270, 1][usize::from(style >> 4) % 5],
        }
    }
}

/// Runs the steps of the fuzz target on `data`. Returns the count of spans and the count
/// of blocks.
fn run(data: &[u8]) -> (usize, usize) {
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
    let span_total: usize = contents.iter().map(|c| c.spans.len()).sum();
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
    (span_total, blocks.len())
}

#[test]
fn fuzz_crash_pdf_page_lines_3877332534ee_gives_bounded_blocks() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/fuzz/pdf_page_lines-crash-3877332534ee"
    );
    let data = std::fs::read(path).expect("the fixture of the crash exists");
    let (spans, blocks) = run(&data);
    // Without images, each block holds at least one line, and each line at least one
    // span.
    assert!(
        blocks <= spans,
        "{blocks} blocks from {spans} spans: the flow made blocks from nothing"
    );
}
