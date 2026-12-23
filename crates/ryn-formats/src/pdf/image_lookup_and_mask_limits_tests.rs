//! The lookup stream of an `Indexed` colour space decodes only the bytes of a table, a
//! soft mask of another size does not decode, and the declared pixels of an image count
//! its soft mask.

use std::io::Write as _;
use std::sync::mpsc;
use std::time::Duration;

use super::*;

fn zlib(data: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

/// A PDF of the objects `(id, dictionary, stream data)`; an object without data is no
/// stream.
fn pdf(objects: &[(u32, String, Option<Vec<u8>>)]) -> Vec<u8> {
    let mut out = b"%PDF-1.4\n".to_vec();
    for (id, dict, data) in objects {
        out.extend_from_slice(format!("{id} 0 obj\n{dict}\n").as_bytes());
        if let Some(data) = data {
            out.extend_from_slice(b"stream\n");
            out.extend_from_slice(data);
            out.extend_from_slice(b"\nendstream\n");
        }
        out.extend_from_slice(b"endobj\n");
    }
    out
}

fn stream_of(doc: &Document, id: u32) -> Stream {
    match doc.resolve(&Object::Ref(id, 0)) {
        Object::Stream(stream) => stream.clone(),
        _ => panic!("object {id} is not a stream"),
    }
}

/// The first colour of the palette of a 1 x 1 indexed image whose lookup stream decodes
/// to `table`.
fn first_colour(table: &[u8]) -> Vec<u8> {
    let lookup = zlib(table);
    let file = pdf(&[
        (
            1,
            "<< /Subtype /Image /Width 1 /Height 1 /BitsPerComponent 8 \
             /ColorSpace [/Indexed /DeviceRGB 255 2 0 R] /Length 1 >>"
                .to_owned(),
            Some(vec![0]),
        ),
        (
            2,
            format!("<< /Filter /FlateDecode /Length {} >>", lookup.len()),
            Some(lookup),
        ),
    ]);
    let doc = Document::load(&file).unwrap();
    match doc.image(&stream_of(&doc, 1), &mut 0).unwrap() {
        PdfImage::Indexed { palette, .. } => palette[..3].to_vec(),
        other => panic!("an indexed image, not {other:?}"),
    }
}

#[test]
fn indexed_lookup_stream_gives_its_colours() {
    assert_eq!(first_colour(&[0xFF; 768]), [0xFF, 0xFF, 0xFF]);
}

#[test]
fn sec_indexed_lookup_stream_larger_than_a_table_gives_no_table() {
    // A lookup stream that decodes to 1 MiB is no table of 256 colours. (A hostile file
    // shares a stream of 250 MiB between 1,000 images, and each image decodes it.)
    assert_eq!(
        first_colour(&vec![0xFF; 1024 * 1024]),
        [0, 0, 0],
        "the lookup stream decoded past the size of a table"
    );
}

#[test]
fn sec_soft_mask_of_another_size_does_not_decode_for_each_image() {
    // An image of 1 x 1 pixels names a soft mask of 8192 x 8192 pixels that holds all of
    // its data. The mask cannot be the alpha of the image, so its decode is waste: 100
    // decodes inflate 6.4 GB.
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let mask = zlib(&vec![0; 8192 * 8192]);
        let file = pdf(&[
            (
                1,
                "<< /Subtype /Image /Width 1 /Height 1 /BitsPerComponent 8 \
                 /ColorSpace /DeviceRGB /SMask 2 0 R /Length 3 >>"
                    .to_owned(),
                Some(vec![1, 2, 3]),
            ),
            (
                2,
                format!(
                    "<< /Subtype /Image /Width 8192 /Height 8192 /BitsPerComponent 8 \
                     /ColorSpace /DeviceGray /Filter /FlateDecode /Length {} >>",
                    mask.len()
                ),
                Some(mask),
            ),
        ]);
        let doc = Document::load(&file).unwrap();
        let image = stream_of(&doc, 1);
        let mut last = None;
        for _ in 0..100 {
            last = Some(doc.image(&image, &mut 0).unwrap());
        }
        let _ = sender.send(last);
    });
    let image = receiver.recv_timeout(Duration::from_secs(10)).expect(
        "100 decodes of an image of one pixel did not finish in 10 s: each decodes a soft \
         mask of 64 Mi pixels that it cannot use",
    );
    assert_eq!(
        image,
        Some(PdfImage::Pixels {
            width: 1,
            height: 1,
            channels: 3,
            data: vec![1, 2, 3],
        })
    );
}

#[test]
fn declared_pixels_count_a_soft_mask_of_the_same_size() {
    let file = pdf(&[
        (
            1,
            "<< /Subtype /Image /Width 100 /Height 50 /SMask 3 0 R /Length 0 >>".to_owned(),
            Some(Vec::new()),
        ),
        (
            2,
            "<< /Subtype /Image /Width 100 /Height 50 /SMask 4 0 R /Length 0 >>".to_owned(),
            Some(Vec::new()),
        ),
        (
            3,
            "<< /Subtype /Image /Width 100 /Height 50 /Length 0 >>".to_owned(),
            Some(Vec::new()),
        ),
        (
            4,
            "<< /Subtype /Image /Width 8 /Height 8 /Length 0 >>".to_owned(),
            Some(Vec::new()),
        ),
        (
            5,
            "<< /Subtype /Image /Width 100000 /Height 100000 /Length 0 >>".to_owned(),
            Some(Vec::new()),
        ),
        (
            6,
            "<< /Subtype /Image /Length 0 >>".to_owned(),
            Some(Vec::new()),
        ),
    ]);
    let doc = Document::load(&file).unwrap();
    let pixels = |id| doc.declared_pixels(&stream_of(&doc, id).dict);
    assert_eq!(pixels(1), 10_000);
    assert_eq!(pixels(2), 5_000);
    assert_eq!(pixels(5), MAX_PIXELS);
    assert_eq!(pixels(6), 0);
}
