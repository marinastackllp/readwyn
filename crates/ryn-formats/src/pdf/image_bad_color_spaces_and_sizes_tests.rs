use super::*;

/// A PDF with one stream object, number 1, that has `entries` in its dictionary and
/// `body` as its data.
fn pdf_with_stream(entries: &str, body: &[u8]) -> Vec<u8> {
    let mut pdf = format!(
        "%PDF-1.4\n1 0 obj\n<< {entries} /Length {} >>\nstream\n",
        body.len()
    )
    .into_bytes();
    pdf.extend_from_slice(body);
    pdf.extend_from_slice(b"\nendstream\nendobj\n%%EOF\n");
    pdf
}

fn decode_image(pdf: &[u8]) -> Result<PdfImage, FormatError> {
    let doc = Document::load(pdf).unwrap();
    let Object::Stream(stream) = doc.resolve(&Object::Ref(1, 0)).clone() else {
        panic!("object 1 is not a stream");
    };
    doc.image(&stream, &mut 0)
}

/// An error, or pixels whose data has exactly `width * height * channels` bytes.
fn assert_bounded(result: &Result<PdfImage, FormatError>) {
    if let Ok(PdfImage::Pixels {
        width,
        height,
        channels,
        data,
    }) = result
    {
        let expected = *width as usize * *height as usize * usize::from(*channels);
        assert_eq!(data.len(), expected, "the pixel data has the wrong size");
    }
}

#[test]
fn fuzz_an_image_in_a_devicen_space_without_colorants_does_not_panic() {
    // `[/DeviceN [] /DeviceGray]` has no components: the conversion to gray takes
    // chunks of 0 samples.
    let pdf = pdf_with_stream(
        "/Subtype /Image /Width 2 /Height 2 /BitsPerComponent 8 \
         /ColorSpace [/DeviceN [] /DeviceGray]",
        &[0, 0, 0, 0],
    );
    let result = decode_image(&pdf);
    assert_bounded(&result);
}

#[test]
fn fuzz_an_indexed_image_over_a_devicen_space_without_colorants_does_not_panic() {
    // The base space of the palette has no components: the color of a palette entry
    // has no first component.
    let pdf = pdf_with_stream(
        "/Subtype /Image /Width 2 /Height 1 /BitsPerComponent 8 \
         /ColorSpace [/Indexed [/DeviceN [] /DeviceGray] 1 <00FF>]",
        &[0, 1],
    );
    let result = decode_image(&pdf);
    assert_bounded(&result);
}

#[test]
fn fuzz_an_image_whose_pixel_count_overflows_is_an_error() {
    // 2^62 × 4 pixels does not fit in 64 bits.
    let pdf = pdf_with_stream(
        "/Subtype /Image /Width 4611686018427387904 /Height 4 /BitsPerComponent 8 \
         /ColorSpace /DeviceGray",
        &[0, 0, 0, 0],
    );
    assert!(decode_image(&pdf).is_err());
}

#[test]
fn fuzz_ccitt_columns_beyond_the_address_space_are_an_error() {
    // A small image whose DecodeParms give 2^62 columns and 31 rows: the output buffer
    // would need more than isize::MAX bytes.
    let pdf = pdf_with_stream(
        "/Subtype /Image /Width 8 /Height 8 /ImageMask true /Filter /CCITTFaxDecode \
         /DecodeParms << /K -1 /Columns 4611686018427387904 /Rows 31 >>",
        &[],
    );
    let result = decode_image(&pdf);
    assert!(result.is_err(), "{result:?}");
}

#[test]
fn fuzz_ccitt_columns_and_rows_whose_product_overflows_are_an_error() {
    let doc = Document::load(
        b"%PDF-1.4\n1 0 obj << /K -1 /Columns 4611686018427387904 \
          /Rows 4611686018427387904 >> endobj",
    )
    .unwrap();
    let params = doc.resolve(&Object::Ref(1, 0)).as_dict();
    let result = crate::pdf::ccitt::decode(&doc, &[], params, 8, 8);
    assert!(result.is_err(), "{result:?}");
}

#[test]
fn fuzz_an_image_in_a_devicen_space_of_two_colorants_still_decodes() {
    // The limits of the colorant count keep a valid DeviceN space: two colorants
    // shown as a tint of the first one in the gray alternate space.
    let pdf = pdf_with_stream(
        "/Subtype /Image /Width 2 /Height 1 /BitsPerComponent 8 \
         /ColorSpace [/DeviceN [/a /b] /DeviceGray 0]",
        &[0, 0, 255, 0],
    );
    assert_eq!(
        decode_image(&pdf).unwrap(),
        PdfImage::Pixels {
            width: 2,
            height: 1,
            channels: 1,
            data: vec![255, 0],
        }
    );
}
