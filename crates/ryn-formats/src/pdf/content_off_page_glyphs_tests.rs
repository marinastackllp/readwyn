//! A glyph that starts more than `MAX_OFF_PAGE` units outside its page is no text of the
//! page (a line of a million glyphs that runs off the page made one word of a million
//! characters).

use super::*;

const DOC: &str = "%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
        2 0 obj << /Type /Pages /Kids [3 0 R] /MediaBox [0 0 600 800] >> endobj\n\
        3 0 obj << /Type /Page /Resources << /Font << /F1 9 0 R >> >> >> endobj\n\
        9 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Times-Roman >> endobj\n";

fn spans(content: &str) -> Vec<String> {
    let cache = FontCache::default();
    let doc = Document::load(DOC.as_bytes()).unwrap();
    let pages = doc.pages();
    let mut interpreter = Interpreter::new(&doc, &cache, 600.0, 800.0);
    let font = cache.get(&doc, &Object::Ref(9, 0));
    let state = GraphicsState {
        ctm: view_matrix([0.0, 0.0, 600.0, 800.0], 0).0,
        face: Arc::new(font.face.clone()),
        font,
        font_size: 0.0,
        char_spacing: 0.0,
        word_spacing: 0.0,
        horizontal_scaling: 1.0,
        leading: 0.0,
        rise: 0.0,
        render_mode: 0,
    };
    interpreter.run(content.as_bytes(), pages[0].resources, state.clone(), 0);
    interpreter.flush_accent(&state);
    interpreter.flush();
    interpreter.out.spans.into_iter().map(|s| s.text).collect()
}

#[test]
fn sec_a_glyph_far_outside_the_page_is_no_text_of_the_page() {
    let texts = spans(
        "BT /F1 10 Tf 72 700 Td (Hello) Tj ET \
         BT /F1 10 Tf -50 700 Td (Margin) Tj ET \
         BT /F1 10 Tf 100000 700 Td (Far) Tj ET \
         BT /F1 10 Tf 72 -100000 Td (Below) Tj ET",
    );
    assert_eq!(texts, ["Hello", "Margin"]);
}

#[test]
fn sec_a_line_that_runs_off_the_page_ends_near_the_page() {
    // 200,000 glyphs of about 4.4 units each: a line of almost 900,000 units.
    let content = format!("BT /F1 10 Tf 72 700 Td {} ET", "(a) Tj ".repeat(200_000));
    let texts = spans(&content);
    let letters: usize = texts.iter().map(|t| t.len()).sum();
    assert!(letters > 100, "{letters} letters");
    assert!(
        letters < 10_000,
        "the page keeps {letters} letters of a line that runs off it"
    );
}
