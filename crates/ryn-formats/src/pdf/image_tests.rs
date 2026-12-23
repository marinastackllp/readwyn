use super::*;

fn decode(source: &str) -> Result<PdfImage, FormatError> {
    let doc = Document::load(source.as_bytes()).unwrap();
    let Object::Stream(stream) = doc.resolve(&Object::Ref(1, 0)).clone() else {
        panic!("a stream");
    };
    doc.image(&stream)
}

#[test]
fn passes_jpeg_data_through() {
    let image = decode(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 2 /Height 3 /ColorSpace /DeviceRGB \
             /BitsPerComponent 8 /Filter /DCTDecode /Length 4 >>\nstream\n\u{ff}\u{d8}xy\nendstream endobj",
    )
    .unwrap();
    let PdfImage::Jpeg {
        data,
        width,
        height,
        cmyk,
    } = image
    else {
        panic!("a JPEG");
    };
    assert_eq!(data, "\u{ff}\u{d8}xy".as_bytes());
    assert_eq!((width, height, cmyk), (2, 3, false));
}

#[test]
fn unpacks_indexed_and_gray_images() {
    let image = decode(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 3 /Height 1 /BitsPerComponent 2 \
             /ColorSpace [/Indexed /DeviceRGB 2 <FF000000FF000000FF>] /Length 1 >>\nstream\n\u{0}\nendstream endobj",
    );
    assert!(image.is_ok());
    let image = decode(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 4 /Height 1 /BitsPerComponent 1 \
             /ColorSpace /DeviceGray /Decode [1 0] /Length 1 >>\nstream\n\u{50}\nendstream endobj",
    )
    .unwrap();
    assert_eq!(
        image,
        PdfImage::Pixels {
            width: 4,
            height: 1,
            channels: 1,
            data: vec![255, 0, 255, 0]
        }
    );
}

#[test]
fn keeps_an_indexed_image_packed() {
    let image = decode(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 3 /Height 2 /BitsPerComponent 2 \
             /ColorSpace [/Indexed /DeviceRGB 2 <FF000000FF000000FF>] /Length 2 >>\nstream\n\u{18}\u{24}\nendstream endobj",
    )
    .unwrap();
    let PdfImage::Indexed {
        width: 3,
        height: 2,
        bits: 2,
        channels: 3,
        palette,
        data,
    } = &image
    else {
        panic!("an indexed image: {image:?}");
    };
    assert_eq!(data, &[0x18, 0x24]);
    assert_eq!(palette, &[255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0]);
    assert_eq!(
        image.into_pixels(),
        PdfImage::Pixels {
            width: 3,
            height: 2,
            channels: 3,
            data: vec![
                255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 0, 0, 0, 0, 255, 0, 255, 0
            ],
        }
    );
}

#[test]
fn refuses_a_large_image_with_far_too_little_data() {
    let image = decode(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 1024 /Height 1024 \
             /ColorSpace /DeviceGray /BitsPerComponent 8 /Length 1 >>\nstream\n\u{0}\nendstream endobj",
    );
    assert!(image.is_err(), "{image:?}");
    let image = decode(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 8192 /Height 8192 /ImageMask true \
             /Length 1 >>\nstream\n\u{0}\nendstream endobj",
    );
    assert!(image.is_err(), "{image:?}");
    let image = decode(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 1024 /Height 1024 /BitsPerComponent 8 \
             /ColorSpace [/Indexed /DeviceRGB 1 <FF000000FF00>] /Length 1 >>\nstream\n\u{0}\nendstream endobj",
    );
    assert!(image.is_err(), "{image:?}");
}

#[test]
fn pads_a_small_short_image() {
    let image = decode(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 2 /Height 2 \
             /ColorSpace /DeviceGray /BitsPerComponent 8 /Length 1 >>\nstream\n\u{7f}\nendstream endobj",
    )
    .unwrap();
    let PdfImage::Pixels { data, .. } = image else {
        panic!("pixels: {image:?}");
    };
    assert_eq!(data.len(), 4);
    assert_eq!(data[0], 127);
}

#[test]
fn writes_indexed_colors() {
    let space = ColorSpace::Indexed(Box::new(ColorSpace::Rgb), vec![255, 0, 0, 0, 0, 255], 3);
    let mut out = Vec::new();
    space.write(&[1], &mut out);
    space.write(&[0], &mut out);
    assert_eq!(out, [0, 0, 255, 255, 0, 0]);
    let mut out = Vec::new();
    ColorSpace::Cmyk.write(&[0, 255, 255, 0], &mut out);
    assert_eq!(out, [255, 0, 0]);
}
