use std::io::Write;

use flate2::Compression;
use flate2::write::ZlibEncoder;

/// The size of the "JPEG" data of each image after the two Flate stages.
const PAYLOAD: usize = 64 * 1024 * 1024;
const IMAGES: usize = 3;
/// A JPEG of 1 x 1 pixels is never near this size.
const LIMIT: usize = 16 * 1024 * 1024;

fn zlib(data: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(data).expect("compress");
    encoder.finish().expect("compress")
}

/// The stream of one image: a JPEG start marker, zeros, and a JPEG end marker,
/// compressed twice with zlib.
fn bomb_stream() -> Vec<u8> {
    let mut payload = vec![0u8; PAYLOAD];
    payload[0] = 0xFF;
    payload[1] = 0xD8;
    payload[PAYLOAD - 2] = 0xFF;
    payload[PAYLOAD - 1] = 0xD9;
    let once = zlib(&payload);
    drop(payload);
    zlib(&once)
}

/// A PDF of one page with a line of text and `IMAGES` image XObjects of 1 x 1 pixels,
/// each with the filter chain `[/FlateDecode /FlateDecode /DCTDecode]`.
fn bomb_pdf() -> Vec<u8> {
    let stream = bomb_stream();
    let widths = vec!["500"; 224].join(" ");
    let first_image = 6;
    let xobjects: String = (0..IMAGES)
        .map(|k| format!("/Im{k} {} 0 R ", first_image + k))
        .collect();
    let mut content = String::from("BT /F1 12 Tf 72 720 Td (A page with small images) Tj ET\n");
    for k in 0..IMAGES {
        content.push_str(&format!(
            "q 100 0 0 100 {} 400 cm /Im{k} Do Q\n",
            72 + 150 * k
        ));
    }
    let objects = [
        (1, "<< /Type /Catalog /Pages 2 0 R >>".to_owned()),
        (
            2,
            "<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 612 792] >>".to_owned(),
        ),
        (
            3,
            format!(
                "<< /Type /Page /Parent 2 0 R /Resources << /Font << /F1 4 0 R >> /XObject << {xobjects}>> >> /Contents 5 0 R >>"
            ),
        ),
        (
            4,
            format!(
                "<< /Type /Font /Subtype /Type1 /BaseFont /Times-Roman /FirstChar 32 /LastChar 255 /Widths [{widths}] /Encoding /WinAnsiEncoding >>"
            ),
        ),
        (
            5,
            format!(
                "<< /Length {} >>\nstream\n{content}\nendstream",
                content.len()
            ),
        ),
    ];
    let mut out = b"%PDF-1.4\n".to_vec();
    for (id, body) in &objects {
        out.extend_from_slice(format!("{id} 0 obj\n{body}\nendobj\n").as_bytes());
    }
    for k in 0..IMAGES {
        out.extend_from_slice(
            format!(
                "{} 0 obj\n<< /Type /XObject /Subtype /Image /Width 1 /Height 1 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter [/FlateDecode /FlateDecode /DCTDecode] /Length {} >>\nstream\n",
                first_image + k,
                stream.len()
            )
            .as_bytes(),
        );
        out.extend_from_slice(&stream);
        out.extend_from_slice(b"\nendstream\nendobj\n");
    }
    out.extend_from_slice(b"trailer\n<< /Root 1 0 R >>\n%%EOF\n");
    out
}

#[test]
fn sec_pass_through_jpeg_of_a_filter_chain_bomb_is_not_kept() {
    let pdf = bomb_pdf();
    assert!(
        pdf.len() < 64 * 1024,
        "the crafted PDF is small: {} bytes",
        pdf.len()
    );
    let converted = match super::convert(&pdf) {
        Ok(converted) => converted,
        // A conversion that fails holds no image data: that is safe.
        Err(_) => return,
    };
    let images: Vec<(&str, usize)> = converted
        .book
        .resources
        .iter()
        .filter(|r| r.path.starts_with("images/"))
        .map(|r| (r.path.as_str(), r.bytes.len()))
        .collect();
    let total: usize = images.iter().map(|(_, len)| len).sum();
    for (path, len) in &images {
        assert!(
            *len <= LIMIT,
            "a PDF of {} bytes made the converter keep {len} bytes of JPEG data for \
             {path}, an image of 1 x 1 pixels ({total} bytes for {} images): the \
             pass-through JPEG data of a filter chain has no limit",
            pdf.len(),
            images.len()
        );
    }
}
