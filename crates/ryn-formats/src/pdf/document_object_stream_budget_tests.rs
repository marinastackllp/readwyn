//! The object streams of one document decode within one budget of decoded bytes, and an
//! object stream that gives no object does not decode.

use std::io::Write as _;

use super::*;

fn zlib(data: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

/// An object stream, number `id`, with `/N` of `count`, whose decoded data is `decoded`
/// bytes: object `object` (`<< /A 1 >>`) at offset 0, then spaces.
fn object_stream(id: u32, count: i64, object: u32, decoded: usize) -> Vec<u8> {
    let header = format!("{object} 0 ");
    let mut data = header.clone().into_bytes();
    data.extend_from_slice(b"<< /A 1 >>");
    data.resize(decoded, b' ');
    let compressed = zlib(&data);
    let mut out = format!(
        "{id} 0 obj\n<< /Type /ObjStm /N {count} /First {} /Filter /FlateDecode /Length {} >>\nstream\n",
        header.len(),
        compressed.len()
    )
    .into_bytes();
    out.extend_from_slice(&compressed);
    out.extend_from_slice(b"\nendstream\nendobj\n");
    out
}

fn pdf(streams: &[Vec<u8>]) -> Vec<u8> {
    let mut out = b"%PDF-1.5\n1 0 obj\n<< /Type /Catalog >>\nendobj\n".to_vec();
    for stream in streams {
        out.extend_from_slice(stream);
    }
    out.extend_from_slice(b"trailer\n<< /Root 1 0 R >>\n%%EOF\n");
    out
}

#[test]
fn sec_object_stream_without_objects_does_not_decode() {
    // Object stream 10 gives no object (/N 0) and decodes to 2,000 bytes. Object stream
    // 11 holds object 20 and decodes to 1,000 bytes. With a budget of 2,500 bytes, a load
    // that decodes stream 10 has 500 bytes left for stream 11, and object 20 is lost.
    let file = pdf(&[
        object_stream(10, 0, 30, 2_000),
        object_stream(11, 1, 20, 1_000),
    ]);
    let doc = Document::load_within(&file, 2_500).unwrap();
    assert!(
        matches!(doc.object(20), Object::Dict(_)),
        "object 20 of the second object stream did not load: the object stream with /N 0 \
         decoded and took the budget of the document"
    );
    assert_eq!(doc.object(30), &Object::Null);
}

#[test]
fn sec_object_streams_decode_within_one_budget_of_the_document() {
    // Three object streams of 1,000 decoded bytes each, with a budget of 2,500 bytes: the
    // third stream does not decode. (A hostile file has 400 streams of Flate over Flate,
    // each about 1 KB in the file and 250 MiB decoded.)
    let file = pdf(&[
        object_stream(10, 1, 20, 1_000),
        object_stream(11, 1, 21, 1_000),
        object_stream(12, 1, 22, 1_000),
    ]);
    let doc = Document::load_within(&file, 2_500).unwrap();
    assert!(matches!(doc.object(20), Object::Dict(_)));
    assert!(matches!(doc.object(21), Object::Dict(_)));
    assert_eq!(
        doc.object(22),
        &Object::Null,
        "the third object stream decoded past the budget of the document"
    );
}

#[test]
fn object_streams_of_a_real_file_load_with_the_default_budget() {
    let file = pdf(&[
        object_stream(10, 1, 20, 1_000),
        object_stream(11, 1, 21, 1_000),
    ]);
    let doc = Document::load(&file).unwrap();
    assert!(matches!(doc.object(20), Object::Dict(_)));
    assert!(matches!(doc.object(21), Object::Dict(_)));
}
