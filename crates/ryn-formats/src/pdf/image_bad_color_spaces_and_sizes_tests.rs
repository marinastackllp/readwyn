use super::*;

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

#[test]
fn fuzz_an_image_in_a_space_without_colorants_is_an_error() {
    for space in [
        "[/DeviceN [] /DeviceGray]",
        "[/Indexed [/DeviceN [] /DeviceGray] 1 <00FF>]",
    ] {
        let pdf = pdf_with_stream(
            &format!("/Subtype /Image /Width 2 /Height 2 /BitsPerComponent 8 /ColorSpace {space}"),
            &[0, 1, 0, 1],
        );
        let result = decode_image(&pdf);
        assert!(
            matches!(result, Err(FormatError::Unsupported(_))),
            "{space}: {result:?}"
        );
    }
}

#[test]
fn fuzz_an_image_whose_pixel_count_overflows_is_an_error() {
    let pdf = pdf_with_stream(
        "/Subtype /Image /Width 4611686018427387904 /Height 4 /BitsPerComponent 8 \
         /ColorSpace /DeviceGray",
        &[0, 0, 0, 0],
    );
    let result = decode_image(&pdf);
    assert!(
        matches!(result, Err(FormatError::Unsupported(_))),
        "{result:?}"
    );
}

#[test]
fn fuzz_an_image_in_a_devicen_space_of_two_colorants_still_decodes() {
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
