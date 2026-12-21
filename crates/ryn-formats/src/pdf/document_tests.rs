use super::*;

#[test]
fn finds_object_numbers() {
    assert_eq!(object_number_before(b"12 0 obj", 5), Some(12));
    assert_eq!(object_number_before(b"\n7  0\r\nobj", 7), Some(7));
    assert_eq!(object_number_before(b"x12 0 obj", 6), None);
    assert_eq!(object_number_before(b"0 obj", 2), None);
    assert_eq!(object_number_before(b"obj", 0), None);
}

#[test]
fn loads_objects_streams_and_trailer() {
    let pdf = b"%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\n\
2 0 obj << /Length 5 >>\nstream\nhello\nendstream endobj\n\
3 0 obj << /Length 99 >>\nstream\nwrong length\r\nendstream\nendobj\n\
1 0 obj << /Type /Catalog /Version /1.7 >> endobj\n\
trailer << /Root 1 0 R >>\n%%EOF";
    let doc = Document::load(pdf).unwrap();
    let catalog = doc.catalog().unwrap();
    assert_eq!(
        catalog.get(b"Version"),
        Some(&Object::Name(b"1.7".to_vec()))
    );
    let Some(Object::Stream(s2)) = doc.objects.get(&2) else {
        panic!("object 2 is a stream");
    };
    assert_eq!(s2.data, b"hello");
    let Some(Object::Stream(s3)) = doc.objects.get(&3) else {
        panic!("object 3 is a stream");
    };
    assert_eq!(s3.data, b"wrong length");
}

#[test]
fn decodes_filters() {
    assert_eq!(ascii_hex_decode(b"48 65 6C6C 6F>"), b"Hello");
    assert_eq!(ascii_hex_decode(b"414"), b"A@");
    assert_eq!(
        ascii85_decode(b"87cURD]i,\"Ebo80~>", MAX_STREAM_SIZE).unwrap(),
        b"Hello World!"
    );
    assert_eq!(
        ascii85_decode(b"z~>", MAX_STREAM_SIZE).unwrap(),
        [0, 0, 0, 0]
    );
    assert!(ascii85_decode(b"\x7f", MAX_STREAM_SIZE).is_err());
    assert!(ascii85_decode(b"uuuuu", MAX_STREAM_SIZE).is_err());
    assert!(inflate(b"not flate data", MAX_STREAM_SIZE).is_err());
    assert_eq!(
        run_length_decode(b"\x02abc\xFEz\x80", MAX_STREAM_SIZE).unwrap(),
        b"abczzz"
    );
    // "-----A---B" with 9-bit codes: the example of the PDF specification.
    assert_eq!(
        lzw_decode(
            &[0x80, 0x0B, 0x60, 0x50, 0x22, 0x0C, 0x0C, 0x85, 0x01],
            true,
            MAX_STREAM_SIZE
        )
        .unwrap(),
        b"-----A---B"
    );
}

#[test]
fn undoes_predictors() {
    // PNG: a row with Sub, a row with Up.
    let data = vec![1, 10, 5, 2, 1, 1];
    assert_eq!(unpredict(12, 1, 8, 2, data).unwrap(), [10, 15, 11, 16]);
    // Paeth and Average.
    let data = vec![3, 8, 8, 4, 1, 1];
    assert_eq!(unpredict(15, 1, 8, 2, data).unwrap(), [8, 12, 9, 13]);
    assert_eq!(unpredict(2, 1, 8, 3, vec![5, 1, 1]).unwrap(), [5, 6, 7]);
}

#[test]
fn loads_an_object_whose_string_holds_an_object_header() {
    // The first parse of object 1 ends at `2 0 obj` inside its string and fails;
    // the second parse reads the whole object.
    let pdf = b"%PDF-1.4\n1 0 obj << /Title (see 2 0 obj and the trailer) >> endobj\n\
trailer << /Root 1 0 R /Info 1 0 R >>\n%%EOF";
    let doc = Document::load(pdf).unwrap();
    assert_eq!(
        doc.info().and_then(|info| info.get(b"Title")),
        Some(&Object::String(b"see 2 0 obj and the trailer".to_vec()))
    );
    assert!(!doc.objects.contains_key(&2));
}

/// A string or a dictionary that never ends after each of 300,000 keywords. A load that
/// searched the rest of the file for the end of each one would read about 4 × 10^11 bytes:
/// the lexer reads byte by byte in a debug build, below 1 GB/s, so more than 400 s of a
/// CPU. The three linear loads take 8.7 s of CPU time in a quiet run (2026-12-18). The
/// budget of 90 s of CPU time (`ryn_test_rules::cpu`) is about 10 times that: a budget of
/// 30 s failed under the load of the T3 server.
#[test]
fn unterminated_strings_after_keywords_load_in_linear_time() {
    ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(90),
        "the loads of unterminated strings",
        || {
            for unit in [&b"1 0 obj <"[..], b"trailer (", b"1 0 obj << /A ("] {
                let mut pdf = b"%PDF-1.4\n".to_vec();
                for _ in 0..300_000 {
                    pdf.extend_from_slice(unit);
                }
                // No `)` or `>` follows, so no string of the units ends.
                pdf.extend_from_slice(b"\n9 0 obj 42 endobj\n");
                let doc = Document::load(&pdf).unwrap();
                assert_eq!(doc.object(9), &Object::Int(42));
            }
        },
    );
}

#[test]
fn object_streams_keep_the_first_entry_of_a_number() {
    let body = b"5 0 5 4 6 8 (a) (b) (c)";
    let pdf = [
        &b"%PDF-1.5\n1 0 obj << /Type /ObjStm /N 3 /First 12 /Length 23 >>\nstream\n"[..],
        body,
        b"\nendstream\nendobj\n6 0 obj (direct) endobj\n%%EOF",
    ]
    .concat();
    let doc = Document::load(&pdf).unwrap();
    assert_eq!(doc.object(5), &Object::String(b"a".to_vec()));
    assert_eq!(doc.object(6), &Object::String(b"direct".to_vec()));
}

#[test]
fn decoders_stop_at_the_stream_cap() {
    assert!(unpredict(12, 32, 16, 1 << 24, vec![0]).is_err());
    assert_eq!(unpredict(12, 1, 8, 4, vec![0]).unwrap(), [0; 4]);
    assert_eq!(
        unpredict(12, 1, 8, 3, vec![0, 1, 2, 3, 2, 1]).unwrap(),
        [1, 2, 3, 2, 2, 3]
    );
    // Run length: 128 bytes of input repeat one byte 128 times each.
    let runs: Vec<u8> = std::iter::repeat_n([0x81u8, b'x'], 64).flatten().collect();
    assert_eq!(
        run_length_decode(&runs, MAX_STREAM_SIZE).unwrap().len(),
        64 * 128
    );
}

#[test]
fn a_huge_predictor_row_from_one_byte_stays_small() {
    // 16 colours of 8 bits and 2^24 columns: one row of exactly 256 MiB, at the cap.
    // One byte of input must not pad to a whole row.
    ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(1),
        "two rows of 256 MiB from four bytes",
        || {
            assert_eq!(
                unpredict(12, 16, 8, 1 << 24, vec![0]).unwrap(),
                Vec::<u8>::new()
            );
            let out = unpredict(12, 16, 8, 1 << 24, vec![2, 7, 9]).unwrap();
            assert_eq!(out, [7, 9]);
        },
    );
    assert_eq!(unpredict(12, 1, 8, 1000, vec![0, 5]).unwrap().len(), 1000);
}

#[test]
fn a_chain_of_filters_shares_one_output_limit() {
    use std::io::Write as _;
    let zlib = |data: &[u8]| {
        let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::none());
        encoder.write_all(data).unwrap();
        encoder.finish().unwrap()
    };
    let flate = || Object::Name(b"FlateDecode".to_vec());
    // The inner stream holds 600 bytes and is about 611 bytes itself: each of the two
    // stages fits in 1,000 bytes, the two stages together do not.
    let inner = zlib(&[b'a'; 600]);
    let chain = Stream {
        dict: Dict(vec![(
            b"Filter".to_vec(),
            Object::Array(vec![flate(), flate()]),
        )]),
        data: zlib(&inner),
    };
    let doc = Document::load(b"%PDF-1.4\n1 0 obj << >> endobj").unwrap();
    assert!(doc.decode_chain(&chain, 1000).is_err());
    assert_eq!(doc.decode_chain(&chain, 2000).unwrap().data, [b'a'; 600]);
    let single = Stream {
        dict: Dict(vec![(b"Filter".to_vec(), flate())]),
        data: inner,
    };
    assert_eq!(doc.decode_chain(&single, 1000).unwrap().data, [b'a'; 600]);
    assert!(doc.decode_chain(&single, 599).is_err());

    // Flate, then run length: 16 bytes inflate, then repeat to 1,024 bytes. The run
    // length stage gets only the room that the Flate stage left.
    let runs: Vec<u8> = std::iter::repeat_n([0x81u8, b'x'], 8).flatten().collect();
    let name = |n: &[u8]| Object::Name(n.to_vec());
    let flate_runs = Stream {
        dict: Dict(vec![(
            b"Filter".to_vec(),
            Object::Array(vec![flate(), name(b"RunLengthDecode")]),
        )]),
        data: zlib(&runs),
    };
    assert!(doc.decode_chain(&flate_runs, 1039).is_err());
    assert_eq!(
        doc.decode_chain(&flate_runs, 1040).unwrap().data,
        [b'x'; 1024]
    );

    // Flate, then LZW: 9 bytes inflate, then decode to 10 bytes.
    let lzw = [0x80u8, 0x0B, 0x60, 0x50, 0x22, 0x0C, 0x0C, 0x85, 0x01];
    let flate_lzw = Stream {
        dict: Dict(vec![(
            b"Filter".to_vec(),
            Object::Array(vec![flate(), name(b"LZWDecode")]),
        )]),
        data: zlib(&lzw),
    };
    assert!(doc.decode_chain(&flate_lzw, 18).is_err());
    assert_eq!(
        doc.decode_chain(&flate_lzw, 19).unwrap().data,
        b"-----A---B"
    );

    // Each stage stops at its own limit, not only at the check after the stage.
    assert!(run_length_decode(&runs, 1023).is_err());
    assert_eq!(run_length_decode(&runs, 1024).unwrap().len(), 1024);
    assert!(run_length_decode(b"\x02abc", 2).is_err());
    assert!(lzw_decode(&lzw, true, 9).is_err());
    assert_eq!(lzw_decode(&lzw, true, 10).unwrap(), b"-----A---B");
    assert!(ascii85_decode(b"zz~>", 7).is_err());
    assert_eq!(ascii85_decode(b"zz~>", 8).unwrap(), [0; 8]);
    assert!(ascii85_decode(b"87cURD]i,\"Ebo80~>", 11).is_err());
}

#[test]
fn resolves_reference_cycles_to_null() {
    let pdf = b"%PDF-1.4\n1 0 obj 2 0 R endobj 2 0 obj 1 0 R endobj";
    let doc = Document::load(pdf).unwrap();
    assert_eq!(doc.resolve(&Object::Ref(1, 0)), &Object::Null);
    assert_eq!(doc.resolve(&Object::Ref(9, 0)), &Object::Null);
}
