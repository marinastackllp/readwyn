use super::*;

#[test]
fn decodes_simple_font_differences() {
    let doc_bytes = b"%PDF-1.4\n1 0 obj << /Type /Font /Subtype /Type1 \
            /Encoding << /Differences [65 /uni0B85 /space 200 /eacute] >> >> endobj";
    let doc = Document::load(doc_bytes).unwrap();
    let dict = doc.resolve(&Object::Ref(1, 0)).as_dict().unwrap();
    let font = Font::load(&doc, dict, &mut HashMap::new());
    assert_eq!(font.decode(b"AB\xC8C", usize::MAX), "அ éC");
}

#[test]
fn a_glyph_name_that_holds_its_code_keeps_the_text_of_the_code() {
    let doc_bytes = b"%PDF-1.4\n1 0 obj << /Type /Font /Subtype /Type3 \
            /Encoding << /Differences [65 /a65 /a66 /a1] >> >> endobj";
    let doc = Document::load(doc_bytes).unwrap();
    let dict = doc.resolve(&Object::Ref(1, 0)).as_dict().unwrap();
    let font = Font::load(&doc, dict, &mut HashMap::new());
    assert_eq!(font.decode(b"ABC", usize::MAX), "AB");
}

#[test]
fn the_pages_of_a_document_share_their_fonts() {
    let doc = Document::load(
        b"%PDF-1.4\n1 0 obj << /Font << /F << /Subtype /Type1 /ToUnicode 3 0 R >> \
              /G 2 0 R >> >> endobj\n\
              2 0 obj << /Subtype /Type1 /ToUnicode 3 0 R >> endobj\n\
              3 0 obj << /Length 0 >>\nstream\n\nendstream endobj",
    )
    .unwrap();
    let resources = doc.resolve(&Object::Ref(1, 0)).as_dict();
    let mut fonts = DocumentFonts::default();
    for _ in 0..2 {
        let text = page_text_in(
            &doc,
            b"BT /F 12 Tf (a) Tj /G 12 Tf (b) Tj ET",
            resources,
            &mut fonts,
        );
        assert_eq!(text.trim(), "ab");
    }
    assert_eq!(fonts.fonts.len(), 2);
    assert_eq!(fonts.cmaps.len(), 1);
}

#[test]
fn a_form_that_draws_itself_terminates() {
    let draws = "/X Do ".repeat(50);
    let pdf = format!(
        "%PDF-1.4\n1 0 obj << /Type /XObject /Subtype /Form \
             /Resources << /XObject << /X 1 0 R /Y 2 0 R >> >> >>\nstream\n\
             {draws} /Y Do BT (x) Tj ET\nendstream endobj\n\
             2 0 obj << /Type /XObject /Subtype /Form \
             /Resources << /XObject << /X 1 0 R >> >> >>\nstream\n{draws}\nendstream endobj\n\
             3 0 obj << /XObject << /X 1 0 R >> >> endobj"
    );
    let text = ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(1),
        "the text of a form that draws itself",
        move || {
            let doc = Document::load(pdf.as_bytes()).unwrap();
            let resources = doc.resolve(&Object::Ref(3, 0)).as_dict();
            page_text(&doc, b"/X Do /X Do", resources)
        },
    );
    assert_eq!(text.trim(), "x x");
}

#[test]
fn extracts_text_operators() {
    let doc = Document::load(b"%PDF-1.4\n1 0 obj << >> endobj").unwrap();
    let text = page_text(
        &doc,
        b"BT (One) Tj ( two) Tj T* [(thr) 10 (ee) -250 (four)] TJ 1 0 0 1 0 500 Tm (five) Tj \
              1 0 0 1 0 480 Tm (six) Tj 1 1 (seven) \" ET \
              BI /W 1 /H 1 ID \x00\xFF) EI Q BT (eight) Tj ET",
        None,
    );
    assert_eq!(text, "One two\nthree four five\nsix\nseven eight");
}

#[test]
fn the_text_goes_on_after_ascii_image_data_without_white_space_before_ei() {
    let doc = Document::load(b"%PDF-1.4\n1 0 obj << >> endobj").unwrap();
    for image in ["/F /AHx ID 7f>EI", "/F [/A85 /Fl] ID J,~>EI"] {
        let content = format!("BI /W 1 /H 1 {image} Q BT (after) Tj ET");
        assert_eq!(page_text(&doc, content.as_bytes(), None), "after");
    }
}

#[test]
fn a_symbol_font_without_an_encoding_has_its_own_letters() {
    let doc_bytes = b"%PDF-1.4\n1 0 obj << /Font << \
            /S << /Subtype /Type1 /BaseFont /Symbol >> \
            /Z << /Subtype /Type1 /BaseFont /ZapfDingbats \
            /Encoding << /Differences [108 /a71] >> >> >> >> endobj";
    let doc = Document::load(doc_bytes).unwrap();
    let resources = doc.resolve(&Object::Ref(1, 0)).as_dict();
    let text = page_text(&doc, b"BT /Z 9 Tf (l) Tj /S 9 Tf (m) Tj ET", resources);
    assert_eq!(text, "●μ");
}

#[test]
fn an_identity_encoding_has_codes_of_two_bytes() {
    for code in ["<0003>", "<03>"] {
        let cmap = format!(
            "1 begincodespacerange <00> <FF> endcodespacerange \
             1 beginbfchar {code} <0041> endbfchar"
        );
        let source = format!(
            "%PDF-1.4\n1 0 obj << /Subtype /Type0 /Encoding /Identity-H /ToUnicode 3 0 R >> endobj\n\
             3 0 obj << /Length {} >>\nstream\n{cmap}\nendstream endobj",
            cmap.len()
        );
        let doc = Document::load(source.as_bytes()).unwrap();
        let dict = doc.resolve(&Object::Ref(1, 0)).as_dict().unwrap();
        let font = Font::load(&doc, dict, &mut HashMap::new());
        assert_eq!(font.decode(b"\x00\x03\x00\x03", usize::MAX), "AA", "{code}");
    }
}
