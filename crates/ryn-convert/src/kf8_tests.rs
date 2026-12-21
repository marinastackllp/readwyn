use super::*;

#[test]
fn base32_uses_the_digits_0_to_v() {
    assert_eq!(base32("0001"), Some(1));
    assert_eq!(base32("000A"), Some(10));
    assert_eq!(base32("00AF"), Some(10 * 32 + 15));
    assert_eq!(base32("V"), Some(31));
    assert_eq!(base32("W"), None);
    assert_eq!(base32(""), None);
}

#[test]
fn finds_position_links() {
    let html = b"<a href=\"kindle:pos:fid:000A:off:00000000AF\">x</a><a href='kindle:pos:fid:0001:off:0000000000'>";
    assert_eq!(pos_targets(html), vec![(10, 10 * 32 + 15), (1, 0)]);
}

#[test]
fn decodes_an_obfuscated_compressed_font() {
    use std::io::Write;
    let font = b"\x00\x01\x00\x00 a font that is long enough".repeat(10);
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    z.write_all(&font).unwrap();
    let mut data = z.finish().unwrap();
    let key = b"secret";
    for (i, b) in data.iter_mut().take(1040).enumerate() {
        *b ^= key[i % key.len()];
    }
    let mut record = b"FONT".to_vec();
    record.extend_from_slice(&(font.len() as u32).to_be_bytes());
    record.extend_from_slice(&3u32.to_be_bytes());
    record.extend_from_slice(&30u32.to_be_bytes());
    record.extend_from_slice(&(key.len() as u32).to_be_bytes());
    record.extend_from_slice(&24u32.to_be_bytes());
    record.extend_from_slice(key);
    assert_eq!(record.len(), 30);
    record.extend_from_slice(&data);
    assert_eq!(decode_font(&record).unwrap(), font);
}
