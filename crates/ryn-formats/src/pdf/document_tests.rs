use std::time::Duration;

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
fn blanks_between_the_stream_keyword_and_its_end_of_line_are_no_data() {
    use std::io::Write as _;
    let content = b"BT /F1 12 Tf (Hello) Tj ET";
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(content).unwrap();
    let flate = encoder.finish().unwrap();
    let load = |after_keyword: &[u8], length: usize, data: &[u8], filter: &str| {
        let mut pdf =
            format!("%PDF-1.4\n1 0 obj << /Length {length} {filter} >>stream").into_bytes();
        for part in [after_keyword, data, b"\r\nendstream endobj\n%%EOF"] {
            pdf.extend_from_slice(part);
        }
        Document::load(&pdf).unwrap()
    };
    for after_keyword in [&b" \r\n"[..], b" \n", b"\t  \r\n", b"\r\n", b"\n"] {
        for length in [flate.len(), 9_999] {
            let doc = load(after_keyword, length, &flate, "/Filter /FlateDecode");
            let Object::Stream(stream) = doc.object(1) else {
                panic!("object 1 is a stream");
            };
            assert_eq!(
                doc.decode_stream(stream).unwrap(),
                content,
                "{:?} and a length of {length}",
                String::from_utf8_lossy(after_keyword)
            );
        }
    }
    for (after_keyword, data) in [(&b"\n"[..], &b" \n a"[..]), (b"", b" \t a")] {
        let doc = load(after_keyword, data.len(), data, "");
        let Object::Stream(stream) = doc.object(1) else {
            panic!("object 1 is a stream");
        };
        assert_eq!(stream.data, data);
    }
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
    assert_eq!(
        run_length_decode(b"\x02abc\x80\x00d", MAX_STREAM_SIZE).unwrap(),
        b"abc",
        "the code 128 ends the data"
    );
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
    let data = vec![1, 10, 5, 2, 1, 1];
    assert_eq!(unpredict(12, 1, 8, 2, data).unwrap(), [10, 15, 11, 16]);
    let data = vec![3, 8, 8, 4, 1, 1];
    assert_eq!(unpredict(15, 1, 8, 2, data).unwrap(), [8, 12, 9, 13]);
    assert_eq!(unpredict(2, 1, 8, 3, vec![5, 1, 1]).unwrap(), [5, 6, 7]);
    let samples_of_16_bits = vec![0x01, 0xFF, 0x00, 0x01, 0x10, 0x00];
    assert_eq!(
        unpredict(2, 1, 16, 3, samples_of_16_bits).unwrap(),
        [0x01, 0xFF, 0x02, 0x00, 0x12, 0x00]
    );
}

fn png_filtered(kind: u8, line: &[u8], above: &[u8], pixel: usize) -> Vec<u8> {
    let filtered = line.iter().enumerate().map(|(i, &x)| {
        let left = |line: &[u8]| i.checked_sub(pixel).map_or(0, |i| i32::from(line[i]));
        let (a, b, c) = (left(line), i32::from(above[i]), left(above));
        let predicted = match kind {
            1 => a,
            2 => b,
            3 => (a + b) / 2,
            4 => {
                let p = a + b - c;
                *[a, b, c].iter().min_by_key(|v| (p - **v).abs()).unwrap()
            }
            _ => 0,
        };
        x.wrapping_sub(predicted as u8)
    });
    std::iter::once(kind).chain(filtered).collect()
}

#[test]
fn undoes_each_png_filter_of_a_colour_image() {
    const COLUMNS: usize = 7;
    let line: Vec<u8> = (0..3 * COLUMNS).map(|i| (i * i * 37 + i) as u8).collect();
    let above: Vec<u8> = (0..3 * COLUMNS).map(|i| (i * 91 + 13) as u8).collect();
    for kind in 0..=4 {
        let data = [
            png_filtered(0, &above, &[0; 3 * COLUMNS], 3),
            png_filtered(kind, &line, &above, 3),
        ];
        let undone = unpredict(15, 3, 8, COLUMNS, data.concat()).unwrap();
        assert_eq!(
            undone,
            [above.clone(), line.clone()].concat(),
            "filter {kind}"
        );
    }
}

#[test]
fn undoes_the_tiff_predictor_of_samples_smaller_than_a_byte() {
    let undo = |colors, bits, columns, data: &[u8]| {
        unpredict(2, colors, bits, columns, data.to_vec()).unwrap()
    };
    assert_eq!(undo(1, 4, 4, &[0x11, 0x11]), [0x12, 0x34]);
    assert_eq!(undo(1, 4, 2, &[0x9A, 0x12]), [0x93, 0x13]);
    assert_eq!(undo(3, 4, 2, &[0x12, 0x31, 0x11]), [0x12, 0x32, 0x34]);
    assert_eq!(undo(1, 2, 4, &[0b01_01_01_01]), [0b01_10_11_00]);
    assert_eq!(undo(1, 1, 8, &[0b1000_0000]), [0xFF]);
}

#[test]
fn loads_an_object_whose_string_holds_an_object_header() {
    let pdf = b"%PDF-1.4\n1 0 obj << /Title (see 2 0 obj and the trailer) >> endobj\n\
trailer << /Root 1 0 R /Info 1 0 R >>\n%%EOF";
    let doc = Document::load(pdf).unwrap();
    assert_eq!(
        doc.info().and_then(|info| info.get(b"Title")),
        Some(&Object::String(b"see 2 0 obj and the trailer".to_vec()))
    );
    assert!(!doc.objects.contains_key(&2));
}

#[test]
fn sec_unterminated_strings_after_keywords_load_in_linear_time() {
    // A search from each `trailer` to the end of the file is fast, so only many of them show it.
    for (count, strings) in [
        (60, &["1 0 obj (", "1 0 obj <", "1 0 obj << /A ("][..]),
        (400, &["trailer ("]),
    ] {
        ryn_test_rules::cpu::assert_linear(
            &format!("the load of many times {strings:?}"),
            count,
            |count| {
                let strings: Vec<String> = strings.iter().map(|s| s.repeat(count)).collect();
                format!("%PDF-1.4\n{}\n9 0 obj 42 endobj\n", strings.join("\n"))
            },
            |pdf| {
                let limits = LoadLimits {
                    retry_scan: 4 * pdf.len(),
                    ..LoadLimits::of_file(pdf.len())
                };
                let doc = Document::load_within(pdf.as_bytes(), limits).unwrap();
                assert_eq!(doc.object(9), &Object::Int(42), "after {strings:?}");
            },
        );
    }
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
    let row_of_1_gib = unpredict(12, 32, 16, 1 << 24, vec![0]);
    assert!(row_of_1_gib.is_err_and(|error| is_too_large(&error)));
    assert_eq!(unpredict(12, 1, 8, 4, vec![0]).unwrap(), [0; 4]);
    assert_eq!(
        unpredict(12, 1, 8, 3, vec![0, 1, 2, 3, 2, 1]).unwrap(),
        [1, 2, 3, 2, 2, 3]
    );
    let runs: Vec<u8> = std::iter::repeat_n([0x81u8, b'x'], 64).flatten().collect();
    assert_eq!(
        run_length_decode(&runs, MAX_STREAM_SIZE).unwrap().len(),
        64 * 128
    );
}

#[test]
fn a_huge_predictor_row_from_one_byte_stays_small() {
    ryn_test_rules::cpu::within(
        Duration::from_secs(1),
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
