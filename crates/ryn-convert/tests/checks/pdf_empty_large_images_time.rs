// The safe behavior: the conversion time stays in proportion to the size of the file. A
// PDF of some tens of kilobytes converts (or is refused, or drops its images) within
// seconds.
//
// The test uses 400 gray images of 8192 x 8192 with empty streams, all drawn small on
// one page: about 27 Gpx of declared pixels from a file of about 70 KB. The images are
// gray at 8 bits and have no soft mask, so that each one holds only about 140 MB at a
// time while it decodes.

use std::sync::mpsc;
use std::time::Duration;

const IMAGES: usize = 400;
/// The width and the height of each image (64 Mpx, the limit of one image).
const SIDE: usize = 8192;

/// A PDF of one page that draws `IMAGES` image XObjects. Each image declares
/// `SIDE` x `SIDE` 8-bit gray pixels and has an empty stream. Object 1 is the catalog,
/// 2 the page tree, 3 the page, 4 its content, and 100, 101, ... the images.
fn pdf_with_empty_large_images() -> Vec<u8> {
    let mut objects: Vec<(usize, String)> = Vec::new();
    objects.push((1, "<< /Type /Catalog /Pages 2 0 R >>".to_owned()));
    objects.push((
        2,
        "<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 400 600] >>".to_owned(),
    ));
    let mut xobjects = String::new();
    let mut content = String::new();
    for i in 0..IMAGES {
        xobjects.push_str(&format!("/I{i} {} 0 R ", 100 + i));
        let x = (i % 30) * 12;
        let y = (i / 30) * 12;
        content.push_str(&format!("q 10 0 0 10 {x} {y} cm /I{i} Do Q\n"));
    }
    objects.push((
        3,
        format!(
            "<< /Type /Page /Parent 2 0 R /Resources << /XObject << {xobjects}>> >> /Contents 4 0 R >>"
        ),
    ));
    objects.push((
        4,
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ),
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
fn sec_pdf_with_many_empty_large_images_converts_in_bounded_time() {
    let pdf = pdf_with_empty_large_images();
    let size = pdf.len();
    let declared = IMAGES as u64 * (SIDE * SIDE) as u64;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = ryn_convert::convert(&pdf).map(|c| c.epub.len());
        let _ = tx.send(result);
    });
    match rx.recv_timeout(Duration::from_secs(10)) {
        // A conversion or a refusal within the time is safe.
        Ok(_) => {}
        Err(mpsc::RecvTimeoutError::Timeout) => panic!(
            "the conversion of a PDF of {size} bytes with {IMAGES} empty image streams that \
             declare {declared} pixels in total did not end within 10 s: each image is \
             decoded and PNG-encoded at its declared size, with no limit on the count of \
             images or the sum of their pixels (pdf/mod.rs convert_with, pdf/png.rs encode)"
        ),
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            panic!("the conversion thread ended without a result (it panicked)")
        }
    }
}
