use super::tests::texts;

#[test]
fn sec_a_glyph_far_outside_the_page_is_no_text_of_the_page() {
    let texts = texts(
        "BT /F1 10 Tf 72 700 Td (Hello) Tj ET \
         BT /F1 10 Tf -50 700 Td (Margin) Tj ET \
         BT /F1 10 Tf 100000 700 Td (Far) Tj ET \
         BT /F1 10 Tf 72 -100000 Td (Below) Tj ET",
    );
    assert_eq!(texts, ["Hello", "Margin"]);
}

#[test]
fn sec_a_line_that_runs_off_the_page_ends_near_the_page() {
    /// The width of "a" in Times at 100 points.
    const LETTER: f64 = 44.4;
    /// The largest side of a page in ISO 32000.
    const LARGEST_SIDE: f64 = 14_400.0;
    let content = format!("BT /F1 100 Tf 72 700 Td {} ET", "(a) Tj ".repeat(1_000));
    let letters: usize = texts(&content).iter().map(String::len).sum();
    let near = (600.0 + LARGEST_SIDE - 72.0) / LETTER;
    assert!(
        (letters as f64 - near).abs() <= 1.0,
        "the page keeps {letters} letters of a line that runs off it, not {near}"
    );
}
