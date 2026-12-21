//! A fetched cover with large sides or more pixels than a cover is refused before its
//! decode, and a cover that takes more than `MAX_DECODE_BYTES` in full decodes at a reduced
//! size (`docs/security.md`). The PNG files are small: their pixels are zeros, which compress
//! well.

use std::io::Write;
use std::sync::mpsc;
use std::time::Duration;

use flate2::Compression;
use flate2::write::ZlibEncoder;
use ryn_metadata::{Cover, MAX_DECODE_BYTES, MAX_SOURCE_SIDE, cap_cover};

/// The color types of PNG.
const GRAY: u8 = 0;
const RGBA: u8 = 6;

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc = flate2::Crc::new();
    crc.update(kind);
    crc.update(data);
    out.extend_from_slice(&crc.sum().to_be_bytes());
}

/// A PNG of `width` × `height` zero pixels, with rows of `row_bytes` bytes.
fn png(width: u32, height: u32, depth: u8, color: u8, row_bytes: usize) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::new();
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[depth, color, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &header);
    let mut zlib = ZlibEncoder::new(Vec::new(), Compression::fast());
    // A filter byte, then the row.
    let row = vec![0u8; row_bytes + 1];
    for _ in 0..height {
        zlib.write_all(&row).unwrap();
    }
    chunk(&mut out, b"IDAT", &zlib.finish().unwrap());
    chunk(&mut out, b"IEND", &[]);
    out
}

/// `cap_cover` of `bytes` in a thread: the answer, or None after `seconds`.
fn cap(bytes: Vec<u8>, seconds: u64) -> Option<Result<(u32, u32), String>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let cover = Cover {
            bytes,
            extension: "png".to_owned(),
            width: 0,
            height: 0,
        };
        let _ = tx.send(
            cap_cover(cover)
                .map(|c| (c.width, c.height))
                .map_err(|e| e.to_string()),
        );
    });
    rx.recv_timeout(Duration::from_secs(seconds)).ok()
}

#[test]
fn sec_a_cover_with_a_side_over_the_limit_is_refused_before_its_decode() {
    let side = MAX_SOURCE_SIDE.min(10_000) + 1;
    // 1 bit per pixel: the rows of the file are small, the decoded image is not.
    let bytes = png(side, side, 1, GRAY, (side as usize).div_ceil(8));
    assert!(bytes.len() < 1 << 20, "{} bytes", bytes.len());
    let answer = cap(bytes, 60).expect("cap_cover answers within 60 s");
    assert!(
        answer.as_ref().is_err_and(|e| e.contains("on a side")),
        "a cover of {side} × {side} was decoded: {answer:?}"
    );
    // A wide cover inside the limit still comes in, scaled down.
    let wide = png(MAX_SOURCE_SIDE.min(10_000), 16, 1, GRAY, 10_000 / 8);
    assert_eq!(cap(wide, 60), Some(Ok((1200, 2))));
}

#[test]
fn sec_a_cover_over_the_pixels_of_a_cover_is_refused_before_its_decode() {
    // 9000 × 9000: 81 megapixels, over `MAX_COVER_PIXELS` and inside the side limit.
    let side = 9000;
    assert!(u64::from(side) * u64::from(side) > ryn_formats::MAX_COVER_PIXELS);
    // 1 bit per pixel: the rows of the file are small, the decoded image is not.
    let bytes = png(side, side, 1, GRAY, (side as usize).div_ceil(8));
    let answer = cap(bytes, 60).expect("cap_cover answers within 60 s");
    assert!(
        answer.as_ref().is_err_and(|e| e.contains("pixels, over")),
        "a cover of {side} × {side} was decoded: {answer:?}"
    );
}

#[test]
fn sec_a_cover_over_the_decode_limit_decodes_at_a_reduced_size() {
    // 8192 × 8192 in RGBA: 256 MiB in full, over `MAX_DECODE_BYTES`, and exactly
    // `MAX_COVER_PIXELS`. The PNG decodes row by row into a picture near the cap.
    let side = 8192;
    assert!(u64::from(side) * u64::from(side) * 4 > MAX_DECODE_BYTES);
    assert_eq!(
        u64::from(side) * u64::from(side),
        ryn_formats::MAX_COVER_PIXELS
    );
    let bytes = png(side, side, 8, RGBA, side as usize * 4);
    let answer = cap(bytes, 60).expect("cap_cover answers within 60 s");
    assert_eq!(answer, Ok((1200, 1200)));
}
