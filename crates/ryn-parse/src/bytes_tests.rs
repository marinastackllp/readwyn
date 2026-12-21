use super::*;

#[test]
fn a_number_inside_the_slice_is_read_in_its_byte_order() {
    let data = [0x01, 0x02, 0x03, 0x04, 0x05];
    assert_eq!(be_u16(&data, 1), Some(0x0203));
    assert_eq!(le_u16(&data, 1), Some(0x0302));
    assert_eq!(be_u32(&data, 1), Some(0x0203_0405));
    assert_eq!(le_u32(&data, 1), Some(0x0504_0302));
    assert_eq!(le_u24(&data, 2), Some(0x0005_0403));
}

#[test]
fn a_read_past_the_end_gives_none() {
    let data = [0xFF; 5];
    assert_eq!(be_u16(&[], 0), None);
    assert_eq!(be_u32(&[], 0), None);
    assert_eq!(be_u16(&data, 3), Some(0xFFFF));
    assert_eq!(be_u16(&data, 4), None);
    assert_eq!(le_u16(&data, 4), None);
    assert_eq!(be_u32(&data, 1), Some(u32::MAX));
    assert_eq!(be_u32(&data, 2), None);
    assert_eq!(le_u32(&data, 2), None);
    assert_eq!(le_u24(&data, 2), Some(0xFF_FFFF));
    assert_eq!(le_u24(&data, 3), None);
    assert_eq!(be_u32(&data, 5), None);
    assert_eq!(be_u32(&data, 99), None);
}

#[test]
fn an_offset_near_the_largest_number_gives_none() {
    let data = [0; 8];
    for at in [usize::MAX, usize::MAX - 1, usize::MAX - 3] {
        assert_eq!(be_u16(&data, at), None);
        assert_eq!(be_u32(&data, at), None);
        assert_eq!(le_u16(&data, at), None);
        assert_eq!(le_u24(&data, at), None);
        assert_eq!(le_u32(&data, at), None);
    }
}

#[test]
fn a_cursor_moves_by_what_it_read() {
    let mut cursor = Cursor::new(&[1, 0, 2, 3, 0, 0, 0, 9]);
    assert_eq!(cursor.peek(), Some(1));
    assert_eq!(cursor.u8(), Some(1));
    assert_eq!(cursor.be_u16(), Some(2));
    assert_eq!(cursor.le_u32(), Some(3));
    assert_eq!(cursor.take(1), Some(&[9][..]));
    assert_eq!(cursor.peek(), None);
    assert_eq!(cursor.take(0), Some(&[][..]));
}

#[test]
fn a_cursor_stays_where_it_is_after_a_read_past_the_end() {
    let mut cursor = Cursor::at(&[1, 2, 3], 1);
    assert_eq!(cursor.le_u32(), None);
    assert_eq!(cursor.take(3), None);
    assert_eq!(cursor.take(usize::MAX), None);
    assert_eq!(cursor.be_u16(), Some(0x0203));
    assert_eq!(cursor.u8(), None);
    assert_eq!(cursor.be_u16(), None);
}

#[test]
fn a_64_bit_number_is_read_in_its_byte_order() {
    let data = [0, 1, 2, 3, 4, 5, 6, 7, 8];
    assert_eq!(be_u64(&data, 1), Some(0x0102_0304_0506_0708));
    assert_eq!(le_u64(&data, 1), Some(0x0807_0605_0403_0201));
    assert_eq!(be_u64(&data, 2), None);
    assert_eq!(le_u64(&data, usize::MAX), None);
}

#[test]
fn the_byte_order_mark_of_utf8_goes() {
    assert_eq!(without_utf8_bom(b"\xEF\xBB\xBF{}"), b"{}");
    assert_eq!(without_utf8_bom(b"{}"), b"{}");
    assert_eq!(without_utf8_bom(b"\xEF\xBB"), b"\xEF\xBB");
    assert_eq!(without_utf8_bom(b""), b"");
}

#[test]
fn the_bytes_after_a_byte_order_mark_tell_that_there_was_one() {
    assert_eq!(after_utf8_bom(b"\xEF\xBB\xBF{}"), Some(&b"{}"[..]));
    assert_eq!(after_utf8_bom(b"\xEF\xBB\xBF"), Some(&b""[..]));
    assert_eq!(after_utf8_bom(b"{}"), None);
    assert_eq!(after_utf8_bom(b"\xEF\xBB"), None);
}

#[test]
fn each_byte_order_mark_at_the_start_of_a_text_goes() {
    assert_eq!(text_without_boms("\u{FEFF}\u{FEFF}title"), "title");
    assert_eq!(text_without_boms("title\u{FEFF}"), "title\u{FEFF}");
    assert_eq!(text_without_boms(" \u{FEFF}title"), " \u{FEFF}title");
    assert_eq!(text_without_boms(""), "");
}
