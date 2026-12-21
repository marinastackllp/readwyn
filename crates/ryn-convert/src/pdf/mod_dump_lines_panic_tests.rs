use super::dump_lines;

/// A PDF of one page of 400 by 600 points with this content stream. The font F1 is
/// Times-Roman with every code 500 thousandths wide.
fn one_page_pdf(content: &str) -> Vec<u8> {
    let widths = vec!["500"; 224].join(" ");
    let objects = [
        (1, "<< /Type /Catalog /Pages 2 0 R >>".to_owned()),
        (
            2,
            "<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 400 600] >>".to_owned(),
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

#[test]
fn a_dump_up_to_the_largest_page_number_shows_every_page() {
    let pdf = one_page_pdf("BT /F1 10 Tf 40 500 Td (Hello) Tj ET\n");
    let dump = dump_lines(&pdf, 0, usize::MAX).unwrap();
    assert!(dump.contains("Hello"), "{dump:?}");
}
