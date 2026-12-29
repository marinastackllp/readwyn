use super::*;
use crate::test_book::Book;

fn shows(name: &str, image: &[u8]) -> bool {
    let book = Book::of_picture(name, image);
    let shows = book.image(name).is_some();
    assert_eq!(
        book.image_files() > 0,
        shows,
        "only an image that shows goes into the image folder"
    );
    shows
}

fn svg(body: &str) -> Vec<u8> {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" \
         xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"400\" height=\"300\">{body}</svg>"
    )
    .into_bytes()
}

#[test]
fn sec_svg_100000_nested_groups_do_not_show() {
    let depth = 100_000;
    let body = format!(
        "{}<rect width=\"10\" height=\"10\"/>{}",
        "<g>".repeat(depth),
        "</g>".repeat(depth)
    );
    assert!(!shows("deep.svg", &svg(&body)));
}

#[test]
fn sec_svg_noise_of_a_billion_octaves_does_not_show() {
    let noise = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4096\" height=\"4096\" \
        viewBox=\"0 0 4096 4096\">\
        <filter id=\"f\" x=\"0\" y=\"0\" width=\"1\" height=\"1\" filterUnits=\"objectBoundingBox\">\
        <feTurbulence type=\"fractalNoise\" baseFrequency=\"0.01\" numOctaves=\"1000000000\" seed=\"7\"/>\
        <feGaussianBlur stdDeviation=\"100000\"/></filter>\
        <rect width=\"4096\" height=\"4096\" filter=\"url(#f)\"/></svg>";
    assert!(!shows("noise.svg", noise));
}

#[test]
fn sec_svg_that_names_local_files_does_not_show() {
    let body = "<image xlink:href=\"file:///etc/passwd\" width=\"100\" height=\"100\"/>\
        <image href=\"/dev/zero\" x=\"100\" y=\"100\" width=\"100\" height=\"100\"/>\
        <image href=\"../../../../../../../../../../root/.ssh/id_rsa\" width=\"100\" height=\"100\"/>\
        <rect y=\"200\" width=\"400\" height=\"100\" fill=\"#4a6\"/>";
    assert!(!shows("peek.svg", &svg(body)));
}

#[test]
fn sec_svg_named_jpeg_does_not_show() {
    let image = svg("<rect width=\"400\" height=\"300\" fill=\"#795\"/>");
    assert!(!shows("photo.jpg", &image));
    let large = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8000\" height=\"8000\" \
        viewBox=\"0 0 8000 8000\"><rect width=\"8000\" height=\"8000\" fill=\"#795\"/></svg>";
    assert!(!shows("photo.jpg", large));
    assert!(shows("photo.svg", large));
}

#[test]
fn an_svg_image_has_its_size_and_a_formula_too_large_shows_as_a_smaller_copy() {
    let plain = svg("<rect width=\"400\" height=\"300\" fill=\"#4a6\"/>");
    let book = Book::of_picture("fig.svg", &plain);
    let info = book.image("fig.svg").unwrap();
    assert_eq!((info.width, info.height), (Some(400), Some(300)));
    assert_eq!(info.path.extension().unwrap(), "svg");
    assert_eq!(book.image_files(), 1);

    let formula = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"15000px\" \
                    height=\"3000px\" viewBox=\"0 -750 15000 3000\">\
                    <path d=\"M0 0H15000V2250H0Z\"/></svg>";
    let book = Book::of_picture("eq.svg", formula);
    let info = book.image("eq.svg").unwrap();
    let (width, height) = (info.width.unwrap(), info.height.unwrap());
    assert!(
        (width as f32 / height as f32 - 5.0).abs() < 0.05,
        "{width} x {height}"
    );
    let scale = f64::from(ryn_formats::svg::SVG_SCALE);
    let pixels = f64::from(width) * f64::from(height) * scale * scale;
    assert!(pixels <= ryn_formats::MAX_COVER_PIXELS as f64);
    let copy = fs::read(&info.path).unwrap();
    assert!(ryn_formats::svg::check_svg(&copy, ryn_formats::MAX_COVER_PIXELS).is_ok());
}

#[test]
fn a_tall_svg_image_shows_within_the_largest_side_of_the_window() {
    let tall = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"10000\">\
                 <rect width=\"100\" height=\"10000\"/></svg>";
    let book = Book::of_picture("tall.svg", tall);
    let info = book.image("tall.svg").unwrap();
    let height = info.height.unwrap() as f32 * ryn_formats::svg::SVG_SCALE;
    assert!((16_000.0..=16_384.0).contains(&height), "{height}");
}
