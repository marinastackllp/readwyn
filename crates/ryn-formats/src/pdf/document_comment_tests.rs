use super::*;

fn title(doc: &Document) -> Option<&[u8]> {
    match doc.info()?.get(b"Title")? {
        Object::String(bytes) => Some(bytes.as_slice()),
        _ => None,
    }
}

#[test]
fn an_object_header_in_a_comment_is_not_an_object() {
    let pdf = b"%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\n\
4 0 obj << /Title (Zoo Book) >> endobj\n\
trailer << /Root 1 0 R /Info 4 0 R >>\n%%EOF\n\
%4 0 obj << /Title (Commented Title) >> endobj\n";
    let doc = Document::load(pdf).unwrap();
    assert_eq!(title(&doc), Some(&b"Zoo Book"[..]));
}

#[test]
fn a_trailer_in_a_comment_is_not_a_trailer() {
    let pdf = b"%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\n\
4 0 obj << /Title (Zoo Book) >> endobj\n\
5 0 obj << /Title (Other) >> endobj\n\
trailer << /Root 1 0 R /Info 4 0 R >>\n%%EOF\n\
% trailer << /Root 1 0 R /Info 5 0 R >>\n";
    let doc = Document::load(pdf).unwrap();
    assert_eq!(title(&doc), Some(&b"Zoo Book"[..]));
}

#[test]
fn finds_headers_after_a_percent_sign_that_starts_no_comment() {
    // A `%` in a string of the line.
    assert_eq!(object_number_before(b"x (50%) 4 0 obj", 12), Some(4));
    // A `%` in the data of a stream that ends without an end of line.
    assert_eq!(
        object_number_before(b"\x01%\x02endstream endobj 5 0 obj", 24),
        Some(5)
    );
    // A `%` on an earlier line.
    assert_eq!(object_number_before(b"% a comment\n6 0 obj", 16), Some(6));
    // A `%` before the header on its line.
    assert_eq!(object_number_before(b"%4 0 obj", 5), None);
    assert_eq!(object_number_before(b"% text 4 0 obj", 11), None);
}
