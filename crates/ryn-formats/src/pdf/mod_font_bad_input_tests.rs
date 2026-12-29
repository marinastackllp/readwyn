use super::document::Document;
use super::font::Font;

#[test]
fn fuzz_a_font_whose_first_code_is_the_largest_integer_keeps_the_width_of_each_letter() {
    const LARGEST: i64 = i64::MAX;
    for (what, font, text, width) in [
        (
            "a list of widths",
            format!("/Subtype /Type0 /DescendantFonts [<< /DW 500 /W [{LARGEST} [100 200]] >>]"),
            &b"\x00\x03"[..],
            0.5,
        ),
        (
            "a range of widths",
            format!("/Subtype /Type0 /DescendantFonts [<< /DW 500 /W [{LARGEST} {LARGEST} 7] >>]"),
            b"\x00\x03",
            0.5,
        ),
        (
            "the widths of a simple font",
            format!(
                "/Subtype /Type1 /FirstChar {LARGEST} /Widths [100 200] \
                 /FontDescriptor << /MissingWidth 500 >>"
            ),
            b"A",
            0.5,
        ),
    ] {
        let source =
            format!("%PDF-1.4\n1 0 obj << /Type /Font /Encoding /Identity-H {font} >> endobj");
        let doc = Document::load(source.as_bytes()).unwrap();
        let font = Font::load(&doc, doc.object(1).as_dict().unwrap());
        let widths: Vec<f64> = font.decode(text).iter().map(|c| c.width).collect();
        assert_eq!(widths, [width], "{what}");
    }
}
