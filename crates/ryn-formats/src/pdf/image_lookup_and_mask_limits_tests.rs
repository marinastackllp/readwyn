use std::io::Write as _;
use std::sync::mpsc;
use std::time::Duration;

use super::*;

fn zlib(data: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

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
    assert_eq!(
        first_colour(&vec![0xFF; 1024 * 1024]),
        [0, 0, 0],
        "the lookup stream decoded past the size of a table"
    );
}

#[test]
fn sec_soft_mask_of_another_size_does_not_decode_for_each_image() {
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

fn masked(image: &str, data: &[u8], mask: Option<(&str, &[u8])>) -> PdfImage {
    let mut objects = vec![(
        1,
        format!(
            "<< /Subtype /Image /Width 2 /Height 1 {image} /Length {} >>",
            data.len()
        ),
        Some(data.to_vec()),
    )];
    if let Some((entries, data)) = mask {
        objects.push((
            2,
            format!("<< /Subtype /Image {entries} /Length {} >>", data.len()),
            Some(data.to_vec()),
        ));
    }
    let doc = Document::load(&pdf(&objects)).unwrap();
    doc.image(&stream_of(&doc, 1), &mut 0).unwrap()
}

fn two_pixels(channels: u8, data: &[u8]) -> PdfImage {
    PdfImage::Pixels {
        width: 2,
        height: 1,
        channels,
        data: data.to_vec(),
    }
}

#[test]
fn an_explicit_mask_hides_its_pixels() {
    let rgb = "/BitsPerComponent 8 /ColorSpace /DeviceRGB /Mask 2 0 R";
    let stencil = "/Width 2 /Height 1 /ImageMask true";
    let data = [1, 2, 3, 4, 5, 6];
    assert_eq!(
        masked(rgb, &data, Some((stencil, &[0x40]))),
        two_pixels(4, &[1, 2, 3, 255, 4, 5, 6, 0])
    );
    assert_eq!(
        masked(
            rgb,
            &data,
            Some((&format!("{stencil} /Decode [1 0]"), &[0x40]))
        ),
        two_pixels(4, &[1, 2, 3, 0, 4, 5, 6, 255])
    );
    let indexed = "/BitsPerComponent 1 /ColorSpace [/Indexed /DeviceGray 1 <0AC8>] /Mask 2 0 R";
    assert_eq!(
        masked(indexed, &[0x40], Some((stencil, &[0x80]))),
        two_pixels(2, &[10, 0, 200, 255])
    );
}

#[test]
fn a_colour_key_hides_the_samples_of_its_range() {
    let rgb = "/BitsPerComponent 8 /ColorSpace /DeviceRGB /Mask [0 9 0 9 0 9]";
    assert_eq!(
        masked(rgb, &[5, 0, 9, 5, 0, 10], None),
        two_pixels(4, &[5, 0, 9, 0, 5, 0, 10, 255])
    );
    let indexed = "/BitsPerComponent 4 /ColorSpace [/Indexed /DeviceGray 3 <0A141EC8>] /Mask [3 3]";
    assert_eq!(
        masked(indexed, &[0x13], None),
        two_pixels(2, &[20, 255, 200, 0])
    );
    let gray = "/BitsPerComponent 4 /ColorSpace /DeviceGray /Decode [1 0] /Mask [2 3]";
    assert_eq!(
        masked(gray, &[0x14], None),
        two_pixels(2, &[238, 255, 187, 255])
    );
    assert_eq!(
        masked(gray, &[0x32], None),
        two_pixels(2, &[204, 0, 221, 0])
    );
}

#[test]
fn a_soft_mask_stands_in_for_a_mask() {
    let image = "/BitsPerComponent 8 /ColorSpace /DeviceGray /SMask 2 0 R /Mask [0 255]";
    let soft = "/Width 2 /Height 1 /BitsPerComponent 8 /ColorSpace /DeviceGray";
    assert_eq!(
        masked(image, &[7, 8], Some((soft, &[90, 0]))),
        two_pixels(2, &[7, 90, 8, 0])
    );
}

#[test]
fn declared_pixels_count_a_mask_of_the_same_size() {
    let mask = |entries: &str| {
        let image = format!("<< /Subtype /Image /Width 100 /Height 50 {entries} /Length 0 >>");
        let stencil = "<< /Subtype /Image /Width 100 /Height 50 /ImageMask true /Length 0 >>";
        let file = pdf(&[
            (1, image, Some(Vec::new())),
            (2, stencil.to_owned(), Some(Vec::new())),
        ]);
        let doc = Document::load(&file).unwrap();
        doc.declared_pixels(&stream_of(&doc, 1).dict)
    };
    assert_eq!(mask(""), 5_000);
    assert_eq!(mask("/Mask 2 0 R"), 10_000);
    assert_eq!(mask("/Mask [0 1]"), 10_000);
}
