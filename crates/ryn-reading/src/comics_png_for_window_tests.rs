use super::page_check_tests::Comic;

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&[0; 4]);
}

fn png(extra: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::new();
    header.extend(16u32.to_be_bytes());
    header.extend(24u32.to_be_bytes());
    header.extend([8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &header);
    for (kind, data) in extra {
        chunk(&mut out, kind, data);
    }
    chunk(&mut out, b"IEND", &[]);
    out
}

#[test]
fn sec_a_png_page_with_a_colour_profile_is_kept_without_it() {
    let profile: &[u8] = b"zoo profile\0\0\x78\x9c\x03\x00\x00\x00\x00\x01";
    let text = png(&[(b"tEXt", b"Comment\0zoo")]);
    let comic = Comic::of(&[("1.png", &png(&[(b"iCCP", profile)])), ("2.png", &text)]);
    assert_eq!(std::fs::read(comic.page(0)).unwrap(), png(&[]));
    assert_eq!(std::fs::read(comic.page(1)).unwrap(), text);
}
