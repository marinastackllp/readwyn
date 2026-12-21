use super::*;

#[test]
fn reads_jpeg_png_and_gif_sizes() {
    let jpeg = ryn_fixtures::books::cover_jpeg([1, 2, 3], [4, 5, 6]);
    assert!(dimensions(&jpeg).is_some_and(|(w, h)| w > 0 && h > 0));
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    png.extend(640u32.to_be_bytes());
    png.extend(480u32.to_be_bytes());
    assert_eq!(dimensions(&png), Some((640, 480)));
    let gif = b"GIF89a\x20\x00\x10\x00";
    assert_eq!(dimensions(gif), Some((32, 16)));
    assert_eq!(dimensions(b"not an image"), None);
}
