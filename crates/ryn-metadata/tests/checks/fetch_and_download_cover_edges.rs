use std::sync::Arc;

use ryn_http::{FakeHttp, Method, Response};
use ryn_metadata::{
    GoogleBooksSource, LookupQuery, MIN_COVER_BYTES, Merged, MetadataError, MetadataSource,
    download_cover, fetch_all,
};

const COVER_URL: &str = "https://images.example.test/mut-m18.jpg";
const VOLUMES_URL: &str = "https://www.googleapis.com/books/v1/volumes?q=";

/// No sources: no source failed, so the result is an empty `Merged` without errors.
#[test]
fn mut_fetch_all_without_sources_is_an_empty_result() {
    let http = FakeHttp::new();
    let sources: Vec<Arc<dyn MetadataSource>> = Vec::new();

    let result = fetch_all(&sources, &http, &LookupQuery::default());

    let (merged, errors) = result.expect("no sources is not a failure");
    assert_eq!(merged, Merged::default());
    assert!(errors.is_empty(), "{errors:?}");
    assert!(http.requests().is_empty());
}

/// A real JPEG of exactly `len` bytes: a small encoded image, padded with a comment
/// segment (COM) before the end of the image. The size of the image is in the headers
/// before the scan, so the comment does not change it.
fn jpeg_of_len(len: usize) -> Vec<u8> {
    let image = image::RgbImage::from_pixel(8, 12, image::Rgb([200, 120, 40]));
    let mut encoded = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut encoded, image::ImageFormat::Jpeg)
        .unwrap();
    let encoded = encoded.into_inner();
    assert!(
        encoded.starts_with(b"\xFF\xD8\xFF") && encoded.ends_with(b"\xFF\xD9"),
        "the encoder writes a whole JPEG"
    );
    // The segment is the marker (2 bytes), the length (2 bytes), and the comment.
    let pad = len
        .checked_sub(encoded.len())
        .filter(|&pad| pad >= 4)
        .expect("the encoded JPEG leaves room for a comment segment");
    let segment_len = u16::try_from(pad - 2).unwrap();
    let end = encoded.len() - 2;
    let mut body = encoded[..end].to_vec();
    body.extend_from_slice(b"\xFF\xFE");
    body.extend_from_slice(&segment_len.to_be_bytes());
    body.resize(end + pad, b' ');
    body.extend_from_slice(&encoded[end..]);
    assert_eq!(body.len(), len);
    body
}

/// A body of exactly `MIN_COVER_BYTES` is large enough. One byte less is not.
#[test]
fn mut_download_cover_accepts_a_body_of_exactly_the_minimum_size() {
    let body = jpeg_of_len(MIN_COVER_BYTES);
    let http = FakeHttp::new();
    http.on(Method::Get, COVER_URL, Response::ok(body.clone()));

    let cover = download_cover(&http, COVER_URL).expect("a body of the minimum size is a cover");

    assert_eq!(cover.extension, "jpg");
    assert_eq!(cover.bytes, body);
    assert_eq!((cover.width, cover.height), (8, 12));

    let short = jpeg_of_len(MIN_COVER_BYTES - 1);
    let expected = format!("has only {} bytes", MIN_COVER_BYTES - 1);
    let http = FakeHttp::new();
    http.on(Method::Get, COVER_URL, Response::ok(short));

    let result = download_cover(&http, COVER_URL);

    assert!(
        matches!(&result, Err(MetadataError::Parse(m)) if m.contains(&expected)),
        "{result:?}"
    );
}

/// WebP needs both "RIFF" at 0 and "WEBP" at 8. One of the two is not enough.
#[test]
fn mut_download_cover_needs_riff_and_webp_for_webp() {
    let cases: [&[u8]; 2] = [b"RIFF\0\0\0\0WAVE", b"JUNK\0\0\0\0WEBP"];
    for magic in cases {
        let mut body = magic.to_vec();
        body.resize(2000, 0);
        let http = FakeHttp::new();
        http.on(Method::Get, COVER_URL, Response::ok(body));

        let result = download_cover(&http, COVER_URL);

        assert!(
            matches!(result, Err(MetadataError::Parse(_))),
            "{:?}: {result:?}",
            String::from_utf8_lossy(magic)
        );
    }
}

#[test]
fn mut_a_page_count_of_zero_is_no_page_count() {
    let http = Arc::new(FakeHttp::new());
    let body = r#"{"items":[{"id":"ZERO","volumeInfo":{"title":"Dune","pageCount":0}}]}"#;
    http.on(Method::Get, VOLUMES_URL, Response::ok(body));
    let query = LookupQuery {
        title: "Dune".into(),
        ..LookupQuery::default()
    };

    let metadata = GoogleBooksSource::new(http, None)
        .fetch(&query)
        .unwrap()
        .expect("the volume is found");

    assert_eq!(metadata.page_count, None);
    assert_eq!(metadata.identifiers["google"], "ZERO");
}
