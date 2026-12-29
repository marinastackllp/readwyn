use std::sync::Arc;

use ryn_formats::pdf::{FontFace, PageContent, TextSpan};

use super::convert;
use super::flow;
use super::layout::{self, Line, Piece, Script};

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

fn big(zeros: usize) -> String {
    format!("1{}", "0".repeat(zeros))
}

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
fn fuzz_convert_of_a_page_with_a_huge_number_keeps_its_words() {
    let words = "BT /F1 10 Tf 40 500 Td (Some words of the page) Tj ET\n\
                 BT /F1 10 Tf 40 488 Td (More words of the page) Tj ET\n";
    let far = format!("{words}BT /F1 10 Tf {} 200 Td (far) Tj ET\n", big(25));
    let spaced = format!(
        "{words}BT /F1 10 Tf {} Tc 40 400 Td (Hello) Tj ET\n",
        big(30)
    );
    for (what, media_box, content) in [
        ("tall page", format!("0 0 612 {}", big(20)), words),
        ("wide page", format!("0 0 {} 600", big(30)), &far),
        ("wide spacing", "0 0 400 600".to_owned(), &spaced),
    ] {
        let converted = convert(&one_page_pdf(&media_box, content))
            .unwrap_or_else(|e| panic!("the {what} did not convert: {e}"));
        let text = format!("{:?}", converted.book.chapters[0].doc.nodes);
        assert!(text.contains("Some words of the page"), "{what}: {text}");
    }
}

#[test]
fn fuzz_remove_furniture_at_a_huge_baseline_does_not_overflow() {
    let mut pages = vec![vec![line("Running header", 40.0, 300.0, 1e30, 10.0)]];
    let markers = flow::remove_furniture(&mut pages);
    assert_eq!(markers.len(), 1);
}

#[test]
fn fuzz_blocks_of_a_line_with_a_huge_number_do_not_overflow() {
    for (what, line, body) in [
        (
            "ends far right",
            line("Hello", 40.0, 1e30, 100.0, 10.0),
            10.0,
        ),
        (
            "starts far left",
            line("Hello", -1e30, 50.0, 100.0, 10.0),
            10.0,
        ),
        (
            "has a huge size",
            line("Hello", 40.0, 300.0, 100.0, 1e30),
            1e30,
        ),
    ] {
        let blocks = flow::blocks(vec![vec![line]], &[], &[], body);
        let texts: Vec<String> = blocks
            .iter()
            .flat_map(|b| b.lines.iter().map(Line::text))
            .collect();
        assert_eq!(texts, ["Hello"], "the line {what}");
    }
}

#[test]
fn fuzz_page_lines_of_a_huge_page_do_not_overflow_or_take_its_width_in_memory() {
    for (width, far) in [(1e30, 1e25), (1e15, 999_999_999_999_000.0)] {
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
        spans.push(span("far", far, far + 15.0, 400.0, 10.0));
        let content = PageContent {
            width,
            height: 600.0,
            spans,
            ..PageContent::default()
        };
        let lines: Vec<String> = layout::page_lines(&content, 0)
            .iter()
            .map(Line::text)
            .collect();
        assert_eq!(lines.len(), 11, "a page {width} points wide: {lines:?}");
        assert_eq!(lines[0], "running text line 0 of the page");
    }
}
