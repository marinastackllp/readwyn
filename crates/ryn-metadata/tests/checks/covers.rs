use std::sync::Arc;
use std::time::Duration;

use ryn_http::{FakeHttp, HttpClient, HttpError, Method, Request, Response};
use ryn_metadata::{
    Cover, GoogleBooksSource, LookupQuery, MAX_COVER_SIDE, MetadataSource, OpenLibrarySource,
    Paced, cap_cover, download_cover, fetch_all,
};

const EDITION: &str = include_str!("../fixtures/openlibrary_edition.json");
const WORK: &str = include_str!("../fixtures/openlibrary_work.json");
const VOLUMES: &str = include_str!("../fixtures/google_volumes.json");

const ISBN_URL: &str = "https://openlibrary.org/isbn/9780441172719.json";
const WORK_URL: &str = "https://openlibrary.org/works/OL893414W.json";
const VOLUMES_URL: &str = "https://www.googleapis.com/books/v1/volumes?q=";
const VOLUME_URL: &str = "https://www.googleapis.com/books/v1/volumes/B1hSG45JCX4C";
const OPEN_LIBRARY_ORIGINAL: &str = "https://covers.openlibrary.org/b/id/15166231.jpg";
const OPEN_LIBRARY_LARGE: &str = "https://covers.openlibrary.org/b/id/15166231-L.jpg";
const GOOGLE_THUMBNAIL: &str =
    "https://books.google.com/books/content?id=B1hSG45JCX4C&printsec=frontcover&img=1&zoom=1";
const GOOGLE_EXTRA_LARGE: &str =
    "https://books.google.com/books/content?id=B1hSG45JCX4C&printsec=frontcover&img=1&zoom=6";

const VOLUME: &str = r#"{"id": "B1hSG45JCX4C", "volumeInfo": {"imageLinks": {
  "thumbnail": "http://books.google.com/books/content?id=B1hSG45JCX4C&printsec=frontcover&img=1&zoom=1&edge=curl&source=gbs_api",
  "extraLarge": "http://books.google.com/books/content?id=B1hSG45JCX4C&printsec=frontcover&img=1&zoom=6&edge=curl&source=gbs_api"
}}}"#;

fn sources(http: &Arc<FakeHttp>) -> Vec<Arc<dyn MetadataSource>> {
    vec![
        Arc::new(OpenLibrarySource::new(http.clone())),
        Arc::new(GoogleBooksSource::new(http.clone(), None)),
    ]
}

fn dune(http: &FakeHttp) {
    http.on(Method::Get, ISBN_URL, Response::ok(EDITION));
    http.on(Method::Get, WORK_URL, Response::ok(WORK));
    http.on(Method::Get, VOLUMES_URL, Response::ok(VOLUMES));
}

fn query() -> LookupQuery {
    LookupQuery {
        title: "Dune".into(),
        authors: vec!["Frank Herbert".into()],
        identifiers: [("isbn".to_owned(), "9780441172719".to_owned())].into(),
    }
}

fn jpeg(width: u16, height: u16) -> Vec<u8> {
    ryn_fixtures::books::cover_jpeg_sized([200, 120, 40], [20, 20, 80], width, height)
}

fn png(width: u32, height: u32, alpha: u8) -> Vec<u8> {
    let image = image::RgbaImage::from_pixel(width, height, image::Rgba([30, 90, 160, alpha]));
    let mut out = std::io::Cursor::new(Vec::new());
    image.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

fn size_of(bytes: &[u8]) -> (u32, u32) {
    let image = image::load_from_memory(bytes).unwrap();
    (image.width(), image.height())
}

fn cover(bytes: Vec<u8>, extension: &str) -> Cover {
    let (width, height) = size_of(&bytes);
    Cover {
        bytes,
        extension: extension.into(),
        width,
        height,
    }
}

#[test]
fn the_open_library_original_comes_before_the_large_size() {
    let http = Arc::new(FakeHttp::new());
    dune(&http);
    let original = jpeg(400, 608);
    http.on(
        Method::Get,
        OPEN_LIBRARY_ORIGINAL,
        Response::ok(original.clone()),
    );
    http.on(
        Method::Get,
        OPEN_LIBRARY_LARGE,
        Response::ok(jpeg(329, 500)),
    );

    let (merged, errors) = fetch_all(&sources(&http), http.as_ref(), &query()).unwrap();

    assert!(
        !errors.iter().any(|e| e.contains("Open Library")),
        "{errors:?}"
    );
    let cover = merged.cover.unwrap();
    assert_eq!(cover.bytes, original);
    assert_eq!((cover.width, cover.height), (400, 608));
    assert!(
        http.requests_to(Method::Get, OPEN_LIBRARY_LARGE).is_empty(),
        "the large size is the fallback only"
    );
}

#[test]
fn the_large_size_is_the_fallback_of_a_failing_original() {
    let http = Arc::new(FakeHttp::new());
    dune(&http);
    http.on(
        Method::Get,
        OPEN_LIBRARY_ORIGINAL,
        Response::new(500, "oops"),
    );
    let large = jpeg(329, 500);
    http.on(Method::Get, OPEN_LIBRARY_LARGE, Response::ok(large.clone()));

    let (merged, errors) = fetch_all(&sources(&http), http.as_ref(), &query()).unwrap();

    assert!(
        !errors.iter().any(|e| e.contains("Open Library")),
        "{errors:?}"
    );
    assert_eq!(merged.cover.unwrap().bytes, large);
    assert_eq!(merged.field_sources["cover"], "openlibrary");
}

#[test]
fn the_tallest_cover_of_the_sources_wins() {
    let http = Arc::new(FakeHttp::new());
    dune(&http);
    http.on(Method::Get, VOLUME_URL, Response::ok(VOLUME));
    http.on(
        Method::Get,
        OPEN_LIBRARY_LARGE,
        Response::ok(jpeg(329, 500)),
    );
    let extra_large = jpeg(640, 1000);
    http.on(
        Method::Get,
        GOOGLE_EXTRA_LARGE,
        Response::ok(extra_large.clone()),
    );
    http.on(Method::Get, GOOGLE_THUMBNAIL, Response::ok(jpeg(128, 196)));

    let (merged, _) = fetch_all(&sources(&http), http.as_ref(), &query()).unwrap();

    assert_eq!(merged.cover.unwrap().bytes, extra_large);
    assert_eq!(merged.field_sources["cover"], "google");
    assert!(http.requests_to(Method::Get, GOOGLE_THUMBNAIL).is_empty());
    assert_eq!(merged.field_sources["description"], "openlibrary");
}

#[test]
fn google_books_out_of_quota_gives_no_cover_and_the_fetch_goes_on() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, ISBN_URL, Response::ok(EDITION));
    http.on(Method::Get, WORK_URL, Response::ok(WORK));
    http.on(Method::Get, VOLUMES_URL, Response::new(429, "quota"));
    let large = jpeg(329, 500);
    http.on(Method::Get, OPEN_LIBRARY_LARGE, Response::ok(large.clone()));

    let (merged, errors) = fetch_all(&sources(&http), http.as_ref(), &query()).unwrap();

    assert_eq!(merged.cover.unwrap().bytes, large);
    assert_eq!(merged.sources_used, ["openlibrary"]);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("Google Books"), "{errors:?}");
    assert!(errors[0].contains("429"), "{errors:?}");
}

#[test]
fn a_fetched_cover_over_the_cap_is_scaled_down_to_a_jpeg() {
    let http = Arc::new(FakeHttp::new());
    dune(&http);
    http.on(
        Method::Get,
        OPEN_LIBRARY_ORIGINAL,
        Response::ok(jpeg(1600, 2400)),
    );

    let (merged, _) = fetch_all(&sources(&http), http.as_ref(), &query()).unwrap();

    let cover = merged.cover.unwrap();
    assert_eq!(cover.extension, "jpg");
    assert_eq!((cover.width, cover.height), (800, 1200));
    assert_eq!(size_of(&cover.bytes), (800, 1200));
    assert!(cover.bytes.starts_with(b"\xFF\xD8\xFF"));
}

#[test]
fn the_cap_keeps_the_aspect_ratio_of_a_wide_or_a_tall_cover() {
    assert_eq!(MAX_COVER_SIDE, 1200);
    for ((width, height), expected) in [
        ((2000, 1000), (1200, 600)),
        ((1000, 3000), (400, 1200)),
        ((1201, 1201), (1200, 1200)),
    ] {
        let capped = cap_cover(cover(jpeg(width, height), "jpg")).unwrap();
        assert_eq!((capped.width, capped.height), expected);
        assert_eq!(size_of(&capped.bytes), expected);
    }
}

#[test]
fn a_cover_inside_the_cap_keeps_its_bytes() {
    for (bytes, extension) in [
        (jpeg(800, 1200), "jpg"),
        (jpeg(1200, 900), "jpg"),
        (png(300, 450, 255), "png"),
    ] {
        let capped = cap_cover(cover(bytes.clone(), extension)).unwrap();
        assert_eq!(capped.bytes, bytes);
        assert_eq!(capped.extension, extension);
    }
}

#[test]
fn a_png_over_the_cap_becomes_a_jpeg_on_white() {
    let capped = cap_cover(cover(png(1300, 1950, 0), "png")).unwrap();
    assert_eq!(capped.extension, "jpg");
    let image = image::load_from_memory(&capped.bytes).unwrap().into_rgb8();
    assert_eq!((image.width(), image.height()), (800, 1200));
    let pixel = image.get_pixel(400, 600);
    assert!(pixel.0.iter().all(|&c| c > 240), "{pixel:?}");
}

#[test]
fn cover_requests_name_the_app() {
    let http = Arc::new(FakeHttp::new());
    dune(&http);
    http.on(
        Method::Get,
        OPEN_LIBRARY_ORIGINAL,
        Response::ok(jpeg(400, 600)),
    );

    fetch_all(&sources(&http), http.as_ref(), &query()).unwrap();

    let request = &http.requests_to(Method::Get, OPEN_LIBRARY_ORIGINAL)[0];
    let agent = request.header_value("User-Agent").unwrap();
    assert!(agent.starts_with("Readwyn/"), "{agent}");
    assert!(agent.ends_with("(https://readwyn.com)"), "{agent}");
}

#[test]
fn a_cover_of_open_library_follows_its_redirects_to_the_internet_archive() {
    let http = FakeHttp::new();
    http.on(
        Method::Get,
        OPEN_LIBRARY_LARGE,
        Response::ok(jpeg(329, 500)),
    );
    download_cover(&http, OPEN_LIBRARY_LARGE).unwrap();
    let request = &http.requests()[0];
    let allowed = |hop, url| ryn_http::redirect_allowed(request, hop, url);

    let archive =
        "https://archive.org/download/l_covers_0015/l_covers_0015_16.zip/0015166231-L.jpg";
    let storage = "https://ia802809.us.archive.org/view_archive.php?file=0015166231-L.jpg";
    assert_eq!(allowed(1, archive), Ok(()));
    assert_eq!(allowed(2, storage), Ok(()));
    assert!(allowed(1, "https://evilarchive.org/x.jpg").is_err());
}

#[test]
fn paced_requests_to_open_library_wait_for_the_interval() {
    let http = Arc::new(FakeHttp::new());
    let clock = Arc::new(ryn_http::FakePaceClock::default());
    let interval = Duration::from_millis(150);
    let paced = Paced::with_clock(http.clone(), interval, clock.clone());
    for url in [
        "https://openlibrary.org/isbn/1.json",
        "https://covers.openlibrary.org/b/id/1.jpg",
        "https://openlibrary.org/works/OL1W.json",
    ] {
        paced.send(&Request::get(url)).unwrap();
    }
    assert_eq!(clock.waits(), [interval, interval]);

    for _ in 0..3 {
        paced
            .send(&Request::get(
                "https://www.googleapis.com/books/v1/volumes?q=x",
            ))
            .unwrap();
    }
    assert_eq!(clock.waits().len(), 2);
    assert_eq!(http.requests().len(), 6);
}

struct RedirectsTo(&'static str);

impl HttpClient for RedirectsTo {
    fn send(&self, request: &Request) -> Result<Response, HttpError> {
        self.send_hops(request, &|_| ())
    }

    fn send_hops(
        &self,
        request: &Request,
        before_hop: &dyn Fn(&str),
    ) -> Result<Response, HttpError> {
        before_hop(&request.url);
        before_hop(self.0);
        Ok(Response::ok("{}"))
    }
}

#[test]
fn a_redirect_inside_open_library_waits_for_the_interval() {
    let interval = Duration::from_millis(150);
    for (url, target, waits) in [
        (
            "https://openlibrary.org/isbn/1.json",
            "https://openlibrary.org/books/OL1M.json",
            vec![interval],
        ),
        (
            "https://covers.openlibrary.org/b/id/1.jpg",
            "https://archive.org/download/1.jpg",
            vec![],
        ),
    ] {
        let clock = Arc::new(ryn_http::FakePaceClock::default());
        let paced = Paced::with_clock(Arc::new(RedirectsTo(target)), interval, clock.clone());
        paced.send(&Request::get(url)).unwrap();
        assert_eq!(clock.waits(), waits, "{url}");
    }
}

#[test]
fn a_source_with_another_client_sends_through_it() {
    let first = Arc::new(FakeHttp::new());
    let second = Arc::new(FakeHttp::new());
    dune(&second);
    for source in sources(&first) {
        let source = source.with_http(second.clone());
        source.fetch(&query()).unwrap().unwrap();
    }
    assert!(first.requests().is_empty());
    assert!(!second.requests().is_empty());
}

fn jpeg_turned(width: u16, height: u16, orientation: u8) -> Vec<u8> {
    let plain = jpeg(width, height);
    let mut exif = b"Exif\0\0MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0".to_vec();
    exif.extend([orientation, 0, 0, 0, 0, 0, 0]);
    let length = (exif.len() + 2) as u16;
    let mut out = plain[..2].to_vec();
    out.extend([0xFF, 0xE1]);
    out.extend(length.to_be_bytes());
    out.extend(exif);
    out.extend(&plain[2..]);
    out
}

#[test]
fn a_cover_inside_the_cap_in_another_format_becomes_a_png() {
    let image = image::RgbImage::from_pixel(300, 450, image::Rgb([30, 90, 160]));
    let mut webp = Vec::new();
    image::codecs::webp::WebPEncoder::new_lossless(&mut webp)
        .encode(image.as_raw(), 300, 450, image::ExtendedColorType::Rgb8)
        .unwrap();
    let capped = cap_cover(cover(webp, "webp")).unwrap();
    assert_eq!(capped.extension, "png");
    assert_eq!(
        image::guess_format(&capped.bytes).unwrap(),
        image::ImageFormat::Png
    );
    assert_eq!((capped.width, capped.height), (300, 450));
}

#[test]
fn a_turned_cover_is_measured_and_stored_upright() {
    let bytes = jpeg_turned(1600, 1000, 6);
    assert_eq!(ryn_metadata::upright_size(&bytes), Some((1000, 1600)));
    let capped = cap_cover(Cover {
        bytes,
        extension: "jpg".into(),
        width: 1000,
        height: 1600,
    })
    .unwrap();
    assert_eq!(size_of(&capped.bytes), (750, 1200));
    assert_eq!((capped.width, capped.height), (750, 1200));
    let small = jpeg_turned(400, 300, 6);
    let capped = cap_cover(Cover {
        bytes: small,
        extension: "jpg".into(),
        width: 300,
        height: 400,
    })
    .unwrap();
    assert_eq!(size_of(&capped.bytes), (300, 400));
}

#[test]
fn a_failing_request_for_the_large_covers_of_google_books_is_an_error_of_the_fetch() {
    let http = Arc::new(FakeHttp::new());
    dune(&http);
    http.on(Method::Get, VOLUME_URL, Response::new(429, "quota"));
    http.on(
        Method::Get,
        OPEN_LIBRARY_LARGE,
        Response::ok(jpeg(329, 500)),
    );
    http.on(Method::Get, GOOGLE_THUMBNAIL, Response::ok(jpeg(128, 196)));

    let (merged, errors) = fetch_all(&sources(&http), http.as_ref(), &query()).unwrap();

    assert_eq!(merged.cover.unwrap().height, 500);
    assert_eq!(merged.sources_used, ["openlibrary", "google"]);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].starts_with("Google Books cover: "), "{errors:?}");
    assert!(errors[0].contains("429"), "{errors:?}");
}
