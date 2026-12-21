//! The end of the image in the bytes of a fetched cover, and the scans of a JPEG
//! (`docs/security.md`, "Outbound connections"). `ryn_formats::image_end` finds the end;
//! its own tests are in `crates/ryn-formats/src/image_end_tests.rs`.

use super::*;

fn jpeg(width: u16, height: u16) -> Vec<u8> {
    ryn_fixtures::books::cover_jpeg_sized([200, 120, 40], [20, 20, 80], width, height)
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let image = image::RgbImage::from_pixel(width, height, image::Rgb([30, 90, 160]));
    let mut out = std::io::Cursor::new(Vec::new());
    image.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

fn cover(bytes: Vec<u8>, extension: &str, width: u32, height: u32) -> Cover {
    Cover {
        bytes,
        extension: extension.to_owned(),
        width,
        height,
    }
}

#[test]
fn sec_a_cover_keeps_no_bytes_after_its_image() {
    let image = jpeg(600, 900);
    let mut polyglot = image.clone();
    polyglot.extend_from_slice(b"PK\x03\x04POLYGLOT-HIDDEN-ENTRY");
    let stored = cap_cover(cover(polyglot, "jpg", 600, 900)).unwrap();
    assert_eq!(stored.bytes, image);

    let image = png(60, 90);
    let mut polyglot = image.clone();
    polyglot.extend_from_slice(b"PK\x03\x04POLYGLOT-HIDDEN-ENTRY");
    let stored = cap_cover(cover(polyglot, "png", 60, 90)).unwrap();
    assert_eq!(stored.bytes, image);
}

#[test]
fn sec_a_cover_that_does_not_decode_is_refused_also_inside_the_cap() {
    // A PNG cut inside its image data: the header reads, the data ends early.
    let whole = png(800, 1200);
    let cut = whole[..whole.len() / 2].to_vec();
    assert!(cap_cover(cover(cut, "png", 800, 1200)).is_err());
}

/// A progressive grayscale JPEG of 16 x 16 pixels with `scans` AC scans after its DC scan.
fn jpeg_of_scans(scans: usize) -> Vec<u8> {
    let mut b = vec![0xFF, 0xD8];
    b.extend_from_slice(&[0xFF, 0xDB, 0x00, 0x43, 0x00]);
    b.extend_from_slice(&[1u8; 64]);
    // SOF2: 8 bit, 16 x 16, one component, 1x1, table 0.
    b.extend_from_slice(&[
        0xFF, 0xC2, 0x00, 0x0B, 0x08, 0x00, 0x10, 0x00, 0x10, 0x01, 0x01, 0x11, 0x00,
    ]);
    // DHT DC 0 and AC 0: one code of length 1 each.
    for (class, value) in [(0x00, 0x00), (0x10, 0x00)] {
        b.extend_from_slice(&[0xFF, 0xC4, 0x00, 0x14, class]);
        let mut counts = [0u8; 16];
        counts[0] = 1;
        b.extend_from_slice(&counts);
        b.push(value);
    }
    // The DC scan, then the AC scans: each with one byte of data.
    b.extend_from_slice(&[
        0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
    ]);
    for _ in 0..scans {
        b.extend_from_slice(&[
            0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x01, 0x3F, 0x00, 0x00,
        ]);
    }
    b.extend_from_slice(&[0xFF, 0xD9]);
    b
}

#[test]
fn sec_a_jpeg_of_too_many_scans_is_refused_before_its_decode() {
    let many = jpeg_of_scans(4_000);
    assert!(cap_cover(cover(many, "jpg", 16, 16)).is_err());
}
