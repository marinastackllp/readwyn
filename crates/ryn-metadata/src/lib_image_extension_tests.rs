use super::image_extension;

#[test]
fn mut_a_body_without_magic_bytes_is_no_image() {
    for body in [
        &b""[..],
        b"abc",
        b"RIFF",
        b"RIFF\0\0\0\0",
        b"RIFF\0\0\0\0WEB",
        b"abcdefghij",
        b"hello, world",
        &[0; 64],
    ] {
        assert_eq!(image_extension(body), None, "{body:?}");
    }
}

#[test]
fn mut_a_webp_needs_riff_and_webp() {
    assert_eq!(image_extension(b"RIFF\0\0\0\0WEBP"), Some("webp"));
    assert_eq!(image_extension(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
    assert_eq!(image_extension(b"XXXX\0\0\0\0WEBP"), None);
    assert_eq!(image_extension(b"RIFF\0\0\0\0AVI "), None);
    assert_eq!(image_extension(b"RIFF\0\0\0\0WAVE"), None);
}
