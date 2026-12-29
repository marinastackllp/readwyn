use ryn_api::conversion::ConversionNote;

const IMAGES: usize = 3;
/// 64 Mpx, the limit of one image.
const SIDE: usize = 8192;

fn pdf_with_empty_large_images() -> Vec<u8> {
    let mut objects: Vec<(usize, String)> = Vec::new();
    objects.push((1, "<< /Type /Catalog /Pages 2 0 R >>".to_owned()));
    objects.push((
        2,
        "<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 400 600] >>".to_owned(),
    ));
    let mut xobjects = String::new();
    let mut content =
        String::from("BT /F1 12 Tf 72 500 Td (words that a reader can search) Tj ET\n");
    for i in 0..IMAGES {
        xobjects.push_str(&format!("/I{i} {} 0 R ", 100 + i));
        let x = (i % 30) * 12;
        let y = (i / 30) * 12;
        content.push_str(&format!("q 10 0 0 10 {x} {y} cm /I{i} Do Q\n"));
    }
    objects.push((
        3,
        format!(
            "<< /Type /Page /Parent 2 0 R /Resources << /Font << /F1 5 0 R >> /XObject << {xobjects}>> >> /Contents 4 0 R >>"
        ),
    ));
    objects.push((
        4,
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ),
    ));
    objects.push((
        5,
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_owned(),
    ));
    for i in 0..IMAGES {
        objects.push((
            100 + i,
            format!(
                "<< /Type /XObject /Subtype /Image /Width {SIDE} /Height {SIDE} /ColorSpace /DeviceGray /BitsPerComponent 8 /Length 0 >>\nstream\n\nendstream"
            ),
        ));
    }
    let mut out = b"%PDF-1.4\n".to_vec();
    for (id, body) in &objects {
        out.extend_from_slice(format!("{id} 0 obj\n{body}\nendobj\n").as_bytes());
    }
    out.extend_from_slice(b"trailer\n<< /Root 1 0 R >>\n%%EOF\n");
    out
}

#[test]
fn sec_empty_large_images_are_left_out_and_not_made() {
    let converted = ryn_convert::convert(&pdf_with_empty_large_images()).expect("a PDF with text");
    let book = zip::ZipArchive::new(std::io::Cursor::new(converted.epub)).expect("open the book");
    let images: Vec<&str> = book
        .file_names()
        .filter(|name| name.contains("images/"))
        .collect();
    assert!(images.is_empty(), "{images:?}");
    assert_eq!(
        converted.notes,
        vec![ConversionNote::ImageLeftOut { page: 1 }; IMAGES]
    );
}
