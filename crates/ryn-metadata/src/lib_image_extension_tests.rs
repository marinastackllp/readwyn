use super::image_extension;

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

#[test]
fn mut_a_long_body_without_magic_bytes_is_no_image() {
    assert_eq!(image_extension(b"hello, world"), None);
    assert_eq!(image_extension(&[0u8; 64]), None);
}

#[test]
fn mut_a_webp_needs_riff_and_webp() {
    assert_eq!(image_extension(b"RIFF\0\0\0\0WEBP"), Some("webp"));
    assert_eq!(image_extension(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
    assert_eq!(image_extension(b"XXXX\0\0\0\0WEBP"), None);
    assert_eq!(image_extension(b"RIFF\0\0\0\0AVI "), None);
}
