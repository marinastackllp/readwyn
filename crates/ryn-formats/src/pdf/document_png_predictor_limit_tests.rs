use std::io::Write;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use flate2::Compression;
use flate2::write::ZlibEncoder;

use super::*;

/// The PNG predictor parameters of a stream (32 colours of 16 bits and 2^24 columns) make
/// one row of 1 GiB. A zlib body that inflates to one byte (the predictor byte of one row)
/// must not decode to a whole row, past `MAX_STREAM_SIZE`.
/// `Document::load` decodes every object stream with such parameters at import.
#[test]
fn sec_png_predictor_row_does_not_bypass_stream_cap() {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&[0u8]).unwrap();
    let body = encoder.finish().unwrap();

    let mut pdf = format!(
        "%PDF-1.5\n1 0 obj\n<< /Type /ObjStm /N 1 /First 4 /Filter /FlateDecode \
         /DecodeParms << /Predictor 10 /Colors 32 /BitsPerComponent 16 \
         /Columns 16777216 >> /Length {} >>\nstream\n",
        body.len()
    )
    .into_bytes();
    pdf.extend_from_slice(&body);
    pdf.extend_from_slice(b"\nendstream\nendobj\n%%EOF\n");
    let file_len = pdf.len();

    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let result = Document::load(&pdf).map(|doc| {
            let Some(Object::Stream(stream)) = doc.objects.get(&1) else {
                return None;
            };
            Some(doc.decode_stream(stream).map(|data| data.len()))
        });
        let _ = sender.send(result);
    });
    match receiver.recv_timeout(Duration::from_secs(10)) {
        Ok(Ok(Some(Ok(len)))) => assert!(
            len as u64 <= MAX_STREAM_SIZE,
            "a stream of {file_len} bytes of file decoded to {len} bytes, \
             over the cap of {MAX_STREAM_SIZE} bytes"
        ),
        Ok(_) => {}
        Err(_) => panic!(
            "loading and decoding a PDF of {file_len} bytes with one predicted stream \
             did not finish within 10 s"
        ),
    }
}
