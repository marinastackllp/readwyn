use super::*;

/// The colorants of the test image: far more than the 32 of the PDF specification.
const COLORANTS: usize = 1100;

/// The side of the test image, in pixels. 512 x 512 x 1100 is 288,358,400 samples:
/// more than the samples of the largest CMYK image (`MAX_PIXELS` x 4).
const SIDE: usize = 512;

#[test]
fn sec_devicen_colorant_count_is_bounded() {
    let names = "/a ".repeat(COLORANTS);
    let source = format!(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width {SIDE} /Height {SIDE} \
         /BitsPerComponent 8 /ColorSpace [/DeviceN [{names}] /DeviceGray 0] \
         /Length 1 >>\nstream\n\u{0}\nendstream endobj"
    );
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let doc = Document::load(source.as_bytes()).unwrap();
        let Object::Stream(stream) = doc.resolve(&Object::Ref(1, 0)).clone() else {
            panic!("object 1 must load as a stream");
        };
        let result = doc.image(&stream, &mut 0);
        let _ = tx.send(result.map(|_| ()));
    });
    let result = rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("Document::image of a DeviceN image did not end in 10 s, or it panicked");
    assert!(
        result.is_err(),
        "Document::image accepted a DeviceN image of {COLORANTS} colorants and \
         {SIDE} x {SIDE} pixels: it unpacked {} samples from a stream of one byte. The \
         colorant count is not bounded, so a hostile file makes the decoder allocate \
         terabytes and abort the process",
        SIDE * SIDE * COLORANTS
    );
}
