use super::*;

#[test]
fn an_image_is_known_by_its_signature() {
    assert!(is_image(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR"));
    assert!(is_image(b"\xFF\xD8\xFF\xE0"));
    assert!(is_image(b"GIF89a\x20\x00\x10\x00"));
    assert!(is_image(b"RIFF\0\0\0\0WEBPVP8 "));
    assert!(is_image(b"BM\0\0"));
    assert!(is_image(b"II*\0"));
}

#[test]
fn an_svg_document_is_an_image() {
    assert!(is_image(b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>"));
    assert!(is_image(
        b"\xEF\xBB\xBF  <?xml version=\"1.0\"?>\n<!-- art -->\n<svg width=\"1\"/>"
    ));
    assert!(is_image(
        b"<svg:svg xmlns:svg=\"http://www.w3.org/2000/svg\"/>"
    ));
}

#[test]
fn zeros_text_and_markup_are_no_image() {
    assert!(!is_image(&[0u8; 4096]));
    assert!(!is_image(b""));
    assert!(!is_image(b"Some words, no picture."));
    assert!(!is_image(b"<html><body><p>No picture.</p></body></html>"));
}
