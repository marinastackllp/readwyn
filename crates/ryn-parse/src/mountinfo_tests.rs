use super::*;

#[test]
fn an_octal_escape_is_its_byte_and_other_text_stays() {
    assert_eq!(
        unescape("/media/admin/KOBO\\040eReader"),
        "/media/admin/KOBO eReader"
    );
    assert_eq!(unescape("a\\011b\\012c\\134d"), "a\tb\nc\\d");
    // Not three octal digits, or over 0o377: the text stays.
    assert_eq!(unescape("a\\04"), "a\\04");
    assert_eq!(unescape("a\\400"), "a\\400");
    assert_eq!(unescape("a\\08x"), "a\\08x");
}
