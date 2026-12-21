// `image_extension` is private: `download_cover` calls it only for bodies of at least
// `MIN_COVER_BYTES`, and it rejects a body that the image crate does not decode, so the
// public API cannot tell the WebP check apart from a weaker one.

use super::image_extension;

/// A body shorter than a WebP header is no image. The check of the length comes first, so
/// the function never reads past the end of the body.
#[test]
fn mut_a_short_body_is_no_image() {
    for body in [
        &b""[..],
        b"abc",
        b"RIFF",
        b"RIFF\0\0\0\0",
        b"RIFF\0\0\0\0WEB",
        b"abcdefghij",
    ] {
        assert_eq!(image_extension(body), None, "{body:?}");
    }
}

/// A body of 12 bytes or more without the magic bytes of an image is no image: the length
/// alone does not make it a WebP image.
#[test]
fn mut_a_long_body_without_magic_bytes_is_no_image() {
    assert_eq!(image_extension(b"hello, world"), None);
    assert_eq!(image_extension(&[0u8; 64]), None);
}

/// A WebP image needs both parts of its header: "RIFF" at the start and "WEBP" at byte 8.
#[test]
fn mut_a_webp_needs_riff_and_webp() {
    assert_eq!(image_extension(b"RIFF\0\0\0\0WEBP"), Some("webp"));
    assert_eq!(image_extension(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
    assert_eq!(image_extension(b"XXXX\0\0\0\0WEBP"), None);
    assert_eq!(image_extension(b"RIFF\0\0\0\0AVI "), None);
}
