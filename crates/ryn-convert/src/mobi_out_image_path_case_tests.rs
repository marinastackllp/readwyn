use std::io::Write;

use super::*;

/// A PNG of noise that is larger than `MAX_IMAGE`, so that `prepare_image` decodes it.
fn large_png() -> Vec<u8> {
    let mut state: u32 = 0x1234_5678;
    let image = RgbImage::from_fn(400, 400, |_, _| {
        let mut next = || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        };
        image::Rgb([next(), next(), next()])
    });
    let mut out = std::io::Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(image)
        .write_to(&mut out, image::ImageFormat::Png)
        .unwrap();
    let bytes = out.into_inner();
    assert!(bytes.len() > MAX_IMAGE, "the PNG must take the decode path");
    bytes
}

/// An EPUB with one image `OPS/a.png` and one document that names it in several cases.
fn epub_with_case_variants(png: &[u8], variants: &[&str]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", stored).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    )
    .unwrap();
    let mut body = String::new();
    for variant in variants {
        body.push_str(&format!(r#"<p><img src="{variant}" alt=""/></p>"#));
    }
    zip.start_file("OPS/text.xhtml", stored).unwrap();
    write!(
        zip,
        r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>T</title></head><body>{body}</body></html>"#
    )
    .unwrap();
    zip.start_file("OPS/a.png", stored).unwrap();
    zip.write_all(png).unwrap();
    zip.start_file("OPS/package.opf", stored).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">x</dc:identifier><dc:title>T</dc:title><dc:language>en</dc:language></metadata><manifest><item id="t" href="text.xhtml" media-type="application/xhtml+xml"/><item id="i" href="a.png" media-type="image/png"/></manifest><spine><itemref idref="t"/></spine></package>"#,
    )
    .unwrap();
    zip.finish().unwrap().into_inner()
}

#[test]
fn sec_case_variants_of_one_image_share_one_record() {
    let variants = ["a.png", "A.png", "a.PNG", "A.PNG", "a.Png"];
    let epub = epub_with_case_variants(&large_png(), &variants);
    let package = Package::read(&epub).unwrap();

    // Each variant resolves to the same entry of the ZIP.
    for variant in variants {
        assert!(
            package.file(&format!("OPS/{variant}")).is_some(),
            "{variant} resolves to OPS/a.png"
        );
    }

    let mut images = Images::default();
    let indices: Vec<Option<usize>> = variants
        .iter()
        .map(|variant| images.index(&package, &format!("OPS/{variant}")))
        .collect();
    assert_eq!(
        indices,
        vec![Some(1); variants.len()],
        "every case variant of one file gives the record of that file"
    );
    assert_eq!(
        images.records.len(),
        1,
        "one file is decoded and stored once, not once for each case variant of its path"
    );
}
