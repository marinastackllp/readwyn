//! A cover that the user chooses or pastes as an SVG image becomes a PNG of its drawing,
//! without its script and its event attributes (`docs/security.md`).

use super::*;

const COVER: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"600\" height=\"900\" \
    viewBox=\"0 0 600 900\" onload=\"fetch('https://example.com/zoo/chosen')\">\n\
    <script>fetch(\"https://example.com/zoo/chosen-script\");</script>\n\
    <rect width=\"600\" height=\"900\" fill=\"#258\"/>\n</svg>\n";

#[test]
fn sec_svg_cover_with_a_script_becomes_a_png_of_its_drawing() {
    let cover = checked_image(COVER).unwrap();
    assert_eq!(cover.extension, "png");
    assert_eq!(cover.origin, CoverOrigin::Chosen);
    assert_eq!(
        image::guess_format(&cover.bytes).unwrap(),
        image::ImageFormat::Png
    );
    let decoded = image::load_from_memory(&cover.bytes).unwrap();
    assert_eq!(
        (cover.width, cover.height),
        (decoded.width(), decoded.height())
    );
    assert_eq!((cover.width, cover.height), (1200, 1800));
    let stored = String::from_utf8_lossy(&cover.bytes).into_owned();
    assert!(!stored.contains("<script"));
    assert!(!stored.contains("onload="));
}

#[test]
fn sec_svg_cover_that_names_a_file_is_refused() {
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"600\" height=\"900\">\
        <image href=\"/dev/zero\" width=\"600\" height=\"900\"/></svg>";
    let error = checked_image(svg).unwrap_err();
    assert_eq!(error.kind, ryn_api::ErrorKind::Invalid);
}
