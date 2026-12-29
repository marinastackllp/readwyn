use ryn_http::{FakeHttp, Method, Response};
use ryn_metadata::{MetadataError, download_cover};

const URL: &str = "https://images.example.test/dune.jpg";

#[test]
fn downloads_a_jpeg_cover() {
    let jpeg = ryn_fixtures::books::cover_jpeg([200, 120, 40], [20, 20, 80]);
    assert!(jpeg.len() >= 1000, "the fixture cover is large enough");
    let http = FakeHttp::new();
    http.on(Method::Get, URL, Response::ok(jpeg.clone()));

    let cover = download_cover(&http, URL).unwrap();

    assert_eq!(cover.extension, "jpg");
    assert_eq!(cover.bytes, jpeg);
    assert_eq!((cover.width, cover.height), (120, 180));
    assert_eq!(http.requests_to(Method::Get, URL).len(), 1);
}

#[test]
fn detects_png_gif_and_webp() {
    for (format, extension) in [
        (image::ImageFormat::Png, "png"),
        (image::ImageFormat::Gif, "gif"),
        (image::ImageFormat::WebP, "webp"),
    ] {
        let image = image::RgbaImage::from_fn(40, 60, |x, y| {
            let v = ((x * 7919 + y * 104_729) % 251) as u8;
            image::Rgba([v, v.wrapping_mul(3), v.wrapping_mul(7), 255])
        });
        let mut body = std::io::Cursor::new(Vec::new());
        image.write_to(&mut body, format).unwrap();
        let http = FakeHttp::new();
        http.on(Method::Get, URL, Response::ok(body.into_inner()));
        let cover = download_cover(&http, URL).unwrap();
        assert_eq!(cover.extension, extension);
        assert_eq!((cover.width, cover.height), (40, 60), "{extension}");
    }
}

#[test]
fn rejects_a_body_that_is_not_an_image() {
    let mut magic_without_a_size = b"\x89PNG\r\n\x1a\n".to_vec();
    magic_without_a_size.resize(2000, 0);
    for (what, body) in [
        ("a text", b"not an image ".repeat(200)),
        ("the magic of a PNG and no size", magic_without_a_size),
    ] {
        let http = FakeHttp::new();
        http.on(Method::Get, URL, Response::ok(body));
        let result = download_cover(&http, URL);
        assert!(
            matches!(result, Err(MetadataError::Parse(_))),
            "{what}: {result:?}"
        );
    }
}

#[test]
fn reports_an_error_status() {
    let http = FakeHttp::new();
    assert!(matches!(
        download_cover(&http, URL),
        Err(MetadataError::Status(404))
    ));
}
