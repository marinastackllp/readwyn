use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use super::*;

fn pdf_with_stream(entries: &str, body: &[u8]) -> Vec<u8> {
    let mut pdf = format!(
        "%PDF-1.5\n1 0 obj\n<< {entries} /Length {} >>\nstream\n",
        body.len()
    )
    .into_bytes();
    pdf.extend_from_slice(body);
    pdf.extend_from_slice(b"\nendstream\nendobj\n%%EOF\n");
    pdf
}

fn stream_of(doc: &Document, id: u32) -> &Stream {
    match doc.objects.get(&id) {
        Some(Object::Stream(stream)) => stream,
        _ => panic!("object {id} is not a stream"),
    }
}

fn lzw_bits(codes: &[u16]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut acc: u64 = 0;
    let mut bits: u32 = 0;
    let mut table_len = 258usize;
    let mut has_previous = false;
    let mut width: u32 = 9;
    for &code in codes {
        acc = (acc << width) | u64::from(code);
        bits += width;
        while bits >= 8 {
            out.push((acc >> (bits - 8)) as u8);
            bits -= 8;
        }
        acc &= (1u64 << bits) - 1;
        if has_previous && table_len < 4096 {
            table_len += 1;
        }
        has_previous = true;
        let next = table_len + 1;
        width = if next >= 2048 {
            12
        } else if next >= 1024 {
            11
        } else if next >= 512 {
            10
        } else {
            9
        };
    }
    if bits > 0 {
        out.push((acc << (8 - bits)) as u8);
    }
    out
}

#[test]
fn fuzz_lzw_stream_output_is_capped() {
    let mut codes: Vec<u16> = vec![u16::from(b'A')];
    codes.extend(258..=4095u16);
    codes.extend(std::iter::repeat_n(4095u16, 75_000));
    let body = lzw_bits(&codes);
    assert!(body.len() < 200_000);
    let pdf = pdf_with_stream("/Filter /LZWDecode", &body);
    let doc = Document::load(&pdf).unwrap();
    if let Ok(data) = doc.decode_stream(stream_of(&doc, 1)) {
        assert!(
            data.len() as u64 <= MAX_STREAM_SIZE,
            "{} bytes of LZW data decoded to {} bytes",
            body.len(),
            data.len()
        );
    }
}

#[test]
fn fuzz_png_predictor_row_is_capped() {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let result = unpredict(12, 32, 8, 1 << 24, vec![0]).map(|data| data.len());
        let _ = sender.send(result);
    });
    match receiver.recv_timeout(Duration::from_secs(10)) {
        Ok(Ok(len)) => assert!(
            len as u64 <= MAX_STREAM_SIZE,
            "one byte of predicted data decoded to {len} bytes"
        ),
        Ok(Err(_)) => {}
        Err(_) => panic!("unpredict did not return within 10 s"),
    }
}

#[test]
fn fuzz_object_stream_entries_do_not_copy_one_object_many_times() {
    let count = 2_000u32;
    let mut header = String::new();
    for id in 0..count {
        header.push_str(&format!("{} 0 ", id + 10));
    }
    let first = header.len();
    let mut body = header.into_bytes();
    body.push(b'(');
    body.extend(std::iter::repeat_n(b'x', 50_000));
    body.push(b')');
    let pdf = pdf_with_stream(&format!("/Type /ObjStm /N {count} /First {first}"), &body);
    let doc = Document::load(&pdf).unwrap();
    let stream = stream_of(&doc, 1);
    let total: usize = doc
        .objects
        .values()
        .map(|object| match object {
            Object::String(s) => s.len(),
            _ => 0,
        })
        .sum();
    assert!(
        doc.objects
            .get(&10)
            .is_some_and(|object| matches!(object, Object::String(s) if s.len() == 50_000)),
        "the first entry of the object stream loads"
    );
    assert!(
        total <= stream.data.len(),
        "an object stream of {} bytes gave {total} bytes of strings",
        stream.data.len()
    );
}

#[test]
fn stream_lengths_that_end_in_a_long_blank_run_load_in_linear_time() {
    const OBJECTS: u32 = 2_000;
    for blank in [&b"  "[..], b"%\n"] {
        let mut pdf = b"%PDF-1.4\n".to_vec();
        for id in 1..=OBJECTS {
            pdf.extend_from_slice(
                format!("{id} 0 obj<</Length 1000000>>stream\nBT ET\nendstream\n").as_bytes(),
            );
        }
        pdf.extend(blank.repeat(2_000_000));
        let doc = ryn_test_rules::cpu::within(
            Duration::from_secs(10),
            "the load of streams whose lengths end in blanks",
            move || Document::load(&pdf).unwrap(),
        );
        assert_eq!(stream_of(&doc, 1).data, b"BT ET");
        assert_eq!(stream_of(&doc, OBJECTS).data, b"BT ET");
    }
}
