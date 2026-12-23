use std::sync::Arc;

use ryn_formats::pdf::{FontFace, PageContent, TextSpan};

use super::convert;
use super::flow;
use super::layout::{self, Line, Piece, Script};

/// A PDF of one page with this media box and this content stream. The font F1 is
/// Times-Roman with every code 500 thousandths wide.
fn one_page_pdf(media_box: &str, content: &str) -> Vec<u8> {
    let widths = vec!["500"; 224].join(" ");
    let objects = [
        (1, "<< /Type /Catalog /Pages 2 0 R >>".to_owned()),
        (
            2,
            format!("<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [{media_box}] >>"),
        ),
        (
            3,
            "<< /Type /Page /Parent 2 0 R /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>"
                .to_owned(),
        ),
        (
            4,
            format!(
                "<< /Type /Font /Subtype /Type1 /BaseFont /Times-Roman /FirstChar 32 /LastChar 255 /Widths [{widths}] /Encoding /WinAnsiEncoding >>"
            ),
        ),
        (
            5,
            format!(
                "<< /Length {} >>\nstream\n{content}\nendstream",
                content.len()
            ),
        ),
    ];
    let mut out = b"%PDF-1.4\n".to_vec();
    for (id, body) in &objects {
        out.extend_from_slice(format!("{id} 0 obj\n{body}\nendobj\n").as_bytes());
    }
    out.extend_from_slice(b"trailer\n<< /Root 1 0 R >>\n%%EOF\n");
    out
}

/// A 1 followed by `zeros` zeros, as a PDF writes a large number (PDF has no exponent).
fn big(zeros: usize) -> String {
    format!("1{}", "0".repeat(zeros))
}

/// A line of one piece in column 0 of a page.
fn line(text: &str, x0: f64, x1: f64, baseline: f64, size: f64) -> Line {
    Line {
        page: 0,
        x0,
        x1,
        baseline,
        size,
        pieces: vec![Piece {
            text: text.into(),
            x0,
            x1,
            size,
            baseline,
            face: Arc::new(FontFace::default()),
            script: Script::Normal,
            space_before: false,
            starts: Vec::new(),
            links: Vec::new(),
        }],
        column: 0,
        column_x0: 0.0,
        column_x1: 400.0,
    }
}

fn span(text: &str, x0: f64, x1: f64, baseline: f64, size: f64) -> TextSpan {
    TextSpan {
        text: text.into(),
        x0,
        x1,
        baseline,
        size,
        face: Arc::new(FontFace::default()),
        invisible: false,
        starts: Vec::new(),
        rotation: 0,
    }
}

#[test]
fn fuzz_convert_of_a_page_taller_than_the_range_of_i64_does_not_overflow() {
    let content = "BT /F1 10 Tf 40 500 Td (Some words of the page) Tj ET\n\
                   BT /F1 10 Tf 40 488 Td (More words of the page) Tj ET\n";
    let pdf = one_page_pdf(&format!("0 0 612 {}", big(20)), content);
    // The test passes if the conversion returns, with a book or with an error.
    let _ = convert(&pdf);
}

#[test]
fn fuzz_convert_of_a_line_with_a_huge_character_spacing_does_not_overflow() {
    let content = format!("BT /F1 10 Tf {} Tc 40 500 Td (Hello) Tj ET\n", big(30));
    let pdf = one_page_pdf("0 0 400 600", &content);
    // The test passes if the conversion returns, with a book or with an error.
    let _ = convert(&pdf);
}

#[test]
fn fuzz_remove_furniture_at_a_huge_baseline_does_not_overflow() {
    let mut pages = vec![vec![line("Running header", 40.0, 300.0, 1e30, 10.0)]];
    let markers = flow::remove_furniture(&mut pages);
    assert_eq!(markers.len(), 1);
}

#[test]
fn fuzz_blocks_of_a_line_that_ends_far_right_do_not_overflow() {
    let pages = vec![vec![line("Hello", 40.0, 1e30, 100.0, 10.0)]];
    let blocks = flow::blocks(pages, &[], &[], 10.0);
    assert_eq!(blocks.len(), 1);
}

#[test]
fn fuzz_blocks_of_a_line_that_starts_far_left_do_not_overflow() {
    let pages = vec![vec![line("Hello", -1e30, 50.0, 100.0, 10.0)]];
    let blocks = flow::blocks(pages, &[], &[], 10.0);
    assert_eq!(blocks.len(), 1);
}

#[test]
fn fuzz_blocks_with_a_huge_body_size_do_not_overflow() {
    let pages = vec![vec![line("CHAPTER ONE", 40.0, 300.0, 100.0, 1e30)]];
    let blocks = flow::blocks(pages, &[], &[], 1e30);
    assert_eq!(blocks.len(), 1);
}

#[test]
fn fuzz_page_lines_of_a_page_wider_than_the_range_of_usize_do_not_overflow() {
    let mut spans: Vec<TextSpan> = (0..10)
        .map(|i| {
            span(
                &format!("running text line {i} of the page"),
                40.0,
                195.0,
                100.0 + 12.0 * f64::from(i),
                10.0,
            )
        })
        .collect();
    spans.push(span("far", 1e25, 1e25 + 15.0, 400.0, 10.0));
    let content = PageContent {
        width: 1e30,
        height: 600.0,
        spans,
        ..PageContent::default()
    };
    let lines = layout::page_lines(&content, 0);
    assert!(
        lines
            .iter()
            .any(|l| l.text().starts_with("running text line 0")),
        "{:?}",
        lines.iter().map(Line::text).collect::<Vec<_>>()
    );
}
