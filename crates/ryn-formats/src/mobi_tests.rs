use super::*;

fn decompress(input: &[u8]) -> Vec<u8> {
    palmdoc_decompress(input).expect("valid PalmDOC data")
}

#[test]
fn palmdoc_copies_plain_bytes() {
    assert_eq!(decompress(b"abc 123~"), b"abc 123~");
    assert_eq!(decompress(&[0x00, 0x09, 0x7F]), [0x00, 0x09, 0x7F]);
    assert_eq!(decompress(&[]), b"");
}

#[test]
fn palmdoc_copies_literal_runs() {
    assert_eq!(
        decompress(&[0x03, 0xC1, 0xFF, 0x80, b'z']),
        [0xC1, 0xFF, 0x80, b'z']
    );
    assert_eq!(
        decompress(&[0x08, 1, 2, 3, 4, 5, 6, 7, 8]),
        [1, 2, 3, 4, 5, 6, 7, 8]
    );
}

#[test]
fn palmdoc_expands_space_plus_character() {
    // 0xE2 is a space followed by 0xE2 ^ 0x80 = 'b'.
    assert_eq!(decompress(&[b'a', 0xE2]), b"a b");
    assert_eq!(decompress(&[0xC0, 0xFF]), [b' ', 0x40, b' ', 0x7F]);
}

#[test]
fn palmdoc_resolves_back_references() {
    // Distance 4, length 3: (4 << 3) | (3 - 3) = 0x0020, with the top bits 10.
    assert_eq!(
        decompress(&[b'a', b'b', b'c', b'd', 0x80, 0x20]),
        b"abcdabc"
    );
    // Distance 2, length 6 overlaps the bytes that it writes.
    assert_eq!(decompress(&[b'a', b'b', 0x80, 0x13]), b"abababab");
    let mut input = vec![b'x'; 2047];
    input[0] = b'y';
    input.extend_from_slice(&[0xBF, 0xFF]);
    let out = decompress(&input);
    assert_eq!(out.len(), 2047 + 10);
    assert_eq!(&out[2047..], b"yxxxxxxxxx");
    assert_eq!(decompress(&[b'a', 0xE2, 0x80, 0x18]), b"a ba b");
}

#[test]
fn palmdoc_rejects_invalid_input() {
    assert!(palmdoc_decompress(&[b'a', 0x80, 0x00]).is_err());
    assert!(palmdoc_decompress(&[b'a', 0x80, 0x28]).is_err());
    assert!(palmdoc_decompress(&[b'a', 0x80]).is_err());
    assert!(palmdoc_decompress(&[0x05, b'a']).is_err());
}

#[test]
fn trailing_entries_without_flags_are_empty() {
    assert_eq!(trailing_entries_size(b"text\x83", 0), Some(0));
}

#[test]
fn multibyte_trailing_entry_uses_the_low_two_bits() {
    // Two continuation bytes and the size byte 0x02: (0x02 & 3) + 1 = 3 bytes.
    assert_eq!(trailing_entries_size(b"abc\xE0\xAE\x02", 1), Some(3));
    // Only the low two bits count.
    assert_eq!(trailing_entries_size(b"abc\xFC", 1), Some(1));
}

#[test]
fn other_trailing_entries_use_backward_encoded_sizes() {
    // One entry: two data bytes and the size byte 0x83 (size 3, high bit set).
    assert_eq!(trailing_entries_size(b"hello\xAA\xBB\x83", 2), Some(3));
    // A two-byte size: 202 = 1 * 128 + 74, written as 0x81 0x4A.
    let mut record = b"text".to_vec();
    record.extend(std::iter::repeat_n(0x55, 200));
    record.extend_from_slice(&[0x81, 0x4A]);
    assert_eq!(trailing_entries_size(&record, 2), Some(202));
    // Two entries (bits 1 and 2) and a multibyte entry (bit 0). The multibyte
    // entry is the innermost one.
    let record = b"abc\xE0\x01\x10\x20\x83\x99\x82";
    assert_eq!(trailing_entries_size(record, 0b111), Some(7));
}

#[test]
fn trailing_entries_that_do_not_fit_are_rejected() {
    assert_eq!(trailing_entries_size(b"\x90", 2), None);
    assert_eq!(trailing_entries_size(b"ab\x03", 1), None);
    assert_eq!(trailing_entries_size(b"", 2), None);
    assert_eq!(trailing_entries_size(b"", 1), None);
}
