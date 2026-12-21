use super::decode_font;
use std::io::Write;

/// A FONT record with the given declared size whose data is a zlib stream
/// that inflates to `inflated` zero bytes.
fn font_bomb(declared_size: u32, inflated: usize) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    let chunk = vec![0u8; 1 << 20];
    let mut left = inflated;
    while left > 0 {
        let n = left.min(chunk.len());
        encoder.write_all(&chunk[..n]).unwrap();
        left -= n;
    }
    let stream = encoder.finish().unwrap();

    let mut record = Vec::with_capacity(24 + stream.len());
    record.extend_from_slice(b"FONT");
    record.extend_from_slice(&declared_size.to_be_bytes()); // size
    record.extend_from_slice(&1u32.to_be_bytes()); // flags: zlib, no XOR
    record.extend_from_slice(&24u32.to_be_bytes()); // data offset
    record.extend_from_slice(&0u32.to_be_bytes()); // key length
    record.extend_from_slice(&0u32.to_be_bytes()); // key offset
    record.extend_from_slice(&stream);
    record
}

#[test]
fn sec_font_record_inflation_is_bounded() {
    const INFLATED: usize = 200 << 20;
    const LIMIT: usize = 64 << 20;
    let record = font_bomb(4096, INFLATED);
    // The record is a few hundred kilobytes: a ratio of about 1000:1.
    assert!(
        record.len() < 1 << 20,
        "the bomb record is {} bytes",
        record.len()
    );

    let decoded = decode_font(&record);
    if let Some(font) = decoded {
        assert!(
            font.len() <= LIMIT,
            "a FONT record of {} bytes that declares 4096 bytes inflated to {} bytes",
            record.len(),
            font.len()
        );
    }
}
