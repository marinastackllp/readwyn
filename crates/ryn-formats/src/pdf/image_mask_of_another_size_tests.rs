use std::sync::mpsc;
use std::time::Duration;

use super::tests::jpeg_of_full_samples;
use super::*;

const GRAY: &str = "/BitsPerComponent 8 /ColorSpace /DeviceGray";
const STENCIL: &str = "/ImageMask true";

fn object(id: u32, entries: &str, filters: &str, data: &[u8]) -> String {
    let hex: String = data.iter().map(|b| format!("{b:02X}")).collect();
    format!(
        "{id} 0 obj << /Subtype /Image {entries} /Filter [/ASCIIHexDecode {filters}] \
         /Length {} >>\nstream\n{hex}\nendstream endobj\n",
        hex.len()
    )
}

fn image(objects: &[String]) -> PdfImage {
    let doc = Document::load(format!("%PDF-1.4\n{}", objects.concat()).as_bytes()).unwrap();
    let Object::Stream(stream) = doc.object(1) else {
        panic!("a stream");
    };
    doc.image(stream, &mut 0).unwrap()
}

fn alpha_of_white_photo(photo: &[String]) -> Vec<u8> {
    let PdfImage::Pixels {
        width: 8,
        height: 8,
        channels: 2,
        data,
    } = image(photo)
    else {
        panic!("the photo has no transparency");
    };
    data.chunks_exact(2)
        .map(|pixel| {
            assert_eq!(pixel[0], 255);
            pixel[1]
        })
        .collect()
}

fn grid(width: u8, height: u8, value: impl Fn(u8, u8) -> u8) -> Vec<u8> {
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .map(|(x, y)| value(x, y))
        .collect()
}

#[test]
fn a_mask_of_another_size_covers_the_whole_photo() {
    let left_half = [0x00, 0xFF].repeat(16);
    let masks = [
        (
            "/SMask",
            format!("/Width 4 /Height 4 {GRAY}"),
            grid(4, 4, |x, y| 10 * x + 50 * y),
            grid(8, 8, |x, y| 10 * (x / 2) + 50 * (y / 2)),
        ),
        (
            "/SMask",
            format!("/Width 16 /Height 16 {GRAY}"),
            grid(16, 16, |x, y| 20 * (x / 2) + 10 * (x % 2) + 20 * (y % 2)),
            grid(8, 8, |x, _| 20 * x + 15),
        ),
        (
            "/SMask",
            format!("/Width 2 /Height 16 {GRAY}"),
            grid(2, 16, |x, y| 100 * x + 10 * (y / 2) + 4 * (y % 2)),
            grid(8, 8, |x, y| 100 * (x / 4) + 10 * y + 2),
        ),
        (
            "/SMask",
            format!("/Width 3 /Height 1 {GRAY}"),
            vec![1, 2, 3],
            grid(8, 8, |x, _| [1, 1, 1, 2, 2, 2, 3, 3][usize::from(x)]),
        ),
        (
            "/Mask",
            format!("/Width 16 /Height 16 {STENCIL}"),
            left_half,
            grid(8, 8, |x, _| if x < 4 { 255 } else { 0 }),
        ),
        (
            "/Mask",
            format!("/Width 2 /Height 2 {STENCIL}"),
            vec![0x40, 0x80],
            grid(8, 8, |x, y| if (x < 4) == (y < 4) { 255 } else { 0 }),
        ),
    ];
    let jpeg = jpeg_of_full_samples(1);
    for (key, entries, data, alpha) in masks {
        let mask = object(2, &entries, "", &data);
        for (filter, photo) in [("", vec![255; 64]), ("/DCTDecode", jpeg.clone())] {
            let photo = object(
                1,
                &format!("/Width 8 /Height 8 {GRAY} {key} 2 0 R"),
                filter,
                &photo,
            );
            assert_eq!(
                alpha_of_white_photo(&[photo, mask.clone()]),
                alpha,
                "{key} {entries} {filter}"
            );
        }
    }
}

#[test]
fn a_photo_and_a_mask_that_are_jpegs_of_undeclared_sizes_fit_together() {
    let jpeg = jpeg_of_full_samples(1);
    let entries = |side: u32| format!("/Width {side} /Height {side} {GRAY}");
    let photo = object(
        1,
        &format!("{} /SMask 2 0 R", entries(16)),
        "/DCTDecode",
        &jpeg,
    );
    let mask = object(2, &entries(32), "/DCTDecode", &jpeg);
    assert_eq!(alpha_of_white_photo(&[photo, mask]), [255; 64]);
}

#[test]
fn sec_a_long_photo_with_a_tall_mask_takes_linear_time() {
    const LONG: usize = 1 << 20;
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let photo = object(
            1,
            &format!("/Width {LONG} /Height 1 {GRAY} /SMask 2 0 R"),
            "",
            &vec![255; LONG],
        );
        let mask = object(
            2,
            &format!("/Width 1 /Height {LONG} {GRAY}"),
            "",
            &[0, 100].repeat(LONG / 2),
        );
        let _ = sender.send(image(&[photo, mask]));
    });
    let image = receiver
        .recv_timeout(Duration::from_secs(20))
        .expect("the mask of a million pixels did not fit the photo in 20 s");
    let PdfImage::Pixels { data, .. } = image else {
        panic!("pixels");
    };
    assert!(data == [255, 50].repeat(LONG));
}
