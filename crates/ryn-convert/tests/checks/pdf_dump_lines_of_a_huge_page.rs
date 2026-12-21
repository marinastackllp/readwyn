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

/// A media box 10^30 points wide, ten lines of running text at the left, and one word
/// at x = 10^25. If the column gutter search makes one bin for each point between the
/// left and the right edge of the text, the count saturates `usize`, and the count plus 1
/// overflows. (A width of 10^12 asks for terabytes instead.)
#[test]
fn fuzz_dump_lines_of_a_page_wider_than_the_range_of_usize_does_not_overflow() {
    let mut content = String::new();
    for i in 0..10 {
        content.push_str(&format!(
            "BT /F1 10 Tf 40 {} Td (running text line {i} of the page) Tj ET\n",
            500 - 12 * i
        ));
    }
    content.push_str(&format!("BT /F1 10 Tf {} 200 Td (far) Tj ET\n", big(25)));
    let pdf = one_page_pdf(&format!("0 0 {} 600", big(30)), &content);
    let lines = ryn_convert::pdf::dump_lines(&pdf, 0, 0).expect("the PDF loads");
    assert!(lines.contains("running text line 0"), "{lines}");
}
