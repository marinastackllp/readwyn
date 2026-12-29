use super::*;

fn white_pixel(colorants: usize) -> Result<PdfImage, FormatError> {
    let source = format!(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 1 /Height 1 /BitsPerComponent 8 \
         /ColorSpace [/DeviceN [{}] /DeviceGray 0] /Length {colorants} >>\nstream\n{}\n\
         endstream endobj",
        "/a ".repeat(colorants),
        "\0".repeat(colorants)
    );
    let doc = Document::load(source.as_bytes()).unwrap();
    let Object::Stream(stream) = doc.object(1) else {
        panic!("object 1 must load as a stream");
    };
    doc.image(stream, &mut 0)
}

#[test]
fn sec_an_image_has_at_most_the_colorants_of_the_specification() {
    const MOST: usize = 32;
    assert_eq!(
        white_pixel(MOST).unwrap(),
        PdfImage::Pixels {
            width: 1,
            height: 1,
            channels: 1,
            data: vec![255],
        }
    );
    let over = white_pixel(MOST + 1);
    assert!(
        matches!(over, Err(FormatError::Unsupported(_))),
        "an image of {} colorants: {over:?}",
        MOST + 1
    );
}
