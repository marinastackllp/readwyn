use super::*;

fn font(source: &str) -> Font {
    let doc = Document::load(source.as_bytes()).unwrap();
    let dict = doc.resolve(&Object::Ref(1, 0)).as_dict().unwrap();
    Font::load(&doc, dict)
}

#[test]
fn sec_long_font_name_is_cut() {
    let name = "N".repeat(MAX_FONT_NAME + 1);
    let f = font(&format!(
        "%PDF-1.4\n1 0 obj << /Type /Font /Subtype /Type1 /BaseFont /{name} >> endobj"
    ));
    assert_eq!(f.face.name.len(), MAX_FONT_NAME);
}

#[test]
fn sec_differences_after_the_limit_are_not_read() {
    let filler = "0 ".repeat(MAX_DIFFERENCES);
    let f = font(&format!(
        "%PDF-1.4\n1 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica \
         /Encoding << /Differences [67 /A {filler} 66 /A] >> >> endobj"
    ));
    let chars = f.decode(b"BC");
    assert_eq!(chars[0].text, "B");
    assert_eq!(chars[1].text, "A");
}
