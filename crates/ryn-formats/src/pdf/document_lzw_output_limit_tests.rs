use crate::pdf::document::Document;
use crate::pdf::object::{Dict, Object, Stream};

/// The largest decoded stream that the reader accepts (`MAX_STREAM_SIZE` of
/// `crates/ryn-formats/src/pdf/document.rs`).
const LIMIT: u64 = 256 * 1024 * 1024;

/// Writes LZW codes most significant bit first, as the PDF LZWDecode filter reads
/// them, and keeps the code width in step with the table of the decoder
/// (EarlyChange 1).
struct LzwWriter {
    out: Vec<u8>,
    acc: u64,
    bits: u32,
    table_len: usize,
    width: u32,
    has_previous: bool,
}

impl LzwWriter {
    fn new() -> Self {
        LzwWriter {
            out: Vec::new(),
            acc: 0,
            bits: 0,
            table_len: 258,
            width: 9,
            has_previous: false,
        }
    }

    fn emit(&mut self, code: u32) {
        self.acc = (self.acc << self.width) | u64::from(code);
        self.bits += self.width;
        while self.bits >= 8 {
            self.bits -= 8;
            self.out.push((self.acc >> self.bits) as u8);
        }
        self.acc &= (1u64 << self.bits) - 1;
        if self.has_previous && self.table_len < 4096 {
            self.table_len += 1;
        }
        self.has_previous = true;
        let next = self.table_len + 1;
        self.width = if next >= 2048 {
            12
        } else if next >= 1024 {
            11
        } else if next >= 512 {
            10
        } else {
            9
        };
    }

    fn finish(mut self) -> Vec<u8> {
        if self.bits > 0 {
            self.out.push((self.acc << (8 - self.bits)) as u8);
        }
        self.out
    }
}

#[test]
fn sec_lzw_decode_output_is_capped() {
    // Code 0, then the codes 258..=4095, each one code past the end of the table
    // (the KwKwK case): entry N is N - 256 zero bytes, so entry 4095 is 3,839 bytes.
    // Then code 4095 again and again: each 12-bit code gives 3,839 bytes.
    let repeats = 82_000u32;
    let mut writer = LzwWriter::new();
    writer.emit(0);
    for code in 258..4096u32 {
        writer.emit(code);
    }
    for _ in 0..repeats {
        writer.emit(4095);
    }
    writer.emit(257);
    let encoded = writer.finish();
    assert!(
        encoded.len() < 200 * 1024,
        "the encoded stream must stay small, it is {} bytes",
        encoded.len()
    );

    let document = Document::load(b"%PDF-1.4\n1 0 obj\n<< >>\nendobj\ntrailer\n<< >>\n%%EOF\n")
        .expect("a minimal PDF loads");
    let stream = Stream {
        dict: Dict(vec![(
            b"Filter".to_vec(),
            Object::Name(b"LZWDecode".to_vec()),
        )]),
        data: encoded.clone(),
    };

    match document.decode_stream(&stream) {
        Err(_) => {}
        Ok(data) => {
            let len = data.len() as u64;
            drop(data);
            assert!(
                len <= LIMIT,
                "LZWDecode turned {} input bytes into {len} bytes, more than the {LIMIT} \
                 bytes that FlateDecode allows: the LZW output has no size limit",
                encoded.len()
            );
        }
    }
}
