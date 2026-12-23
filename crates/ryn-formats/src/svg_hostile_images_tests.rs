use super::*;

#[test]
fn sec_svg_100000_nested_groups_are_refused_without_a_stack_overflow() {
    let depth = 100_000;
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"200\" height=\"200\" \
         viewBox=\"0 0 200 200\">{}<rect width=\"10\" height=\"10\"/>{}</svg>",
        "<g>".repeat(depth),
        "</g>".repeat(depth)
    );
    assert_eq!(
        check_svg(svg.as_bytes(), crate::MAX_COVER_PIXELS),
        Err(SvgRefusal::TooComplex)
    );
    assert_eq!(svg_to_png(svg.as_bytes()), Err(SvgRefusal::TooComplex));
}

#[test]
fn sec_svg_noise_of_a_billion_octaves_is_too_complex() {
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4096\" height=\"4096\" \
        viewBox=\"0 0 4096 4096\">\
        <filter id=\"f\" x=\"0\" y=\"0\" width=\"1\" height=\"1\" filterUnits=\"objectBoundingBox\">\
        <feTurbulence type=\"fractalNoise\" baseFrequency=\"0.01\" numOctaves=\"1000000000\" seed=\"7\"/>\
        <feGaussianBlur stdDeviation=\"100000\"/></filter>\
        <rect width=\"4096\" height=\"4096\" filter=\"url(#f)\"/></svg>";
    assert_eq!(
        check_svg(svg.as_bytes(), crate::MAX_COVER_PIXELS),
        Err(SvgRefusal::TooComplex)
    );
}

fn with_tile(tile: &str, drawing: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"100\">\
         <pattern id=\"p\" patternUnits=\"userSpaceOnUse\" {tile}>\
         <rect width=\"10\" height=\"10\"/></pattern>{drawing}</svg>"
    )
}

#[test]
fn sec_svg_pattern_with_a_tile_larger_than_the_memory_is_too_complex() {
    let filled = "<rect width=\"100\" height=\"100\" fill=\"url(#p)\"/>";
    let small = "width=\"20\" height=\"20\"";
    let large = "width=\"100000000\" height=\"100000000\"";
    let inner: String = with_tile(small, filled)
        .replace(
            "width=\"100\" height=\"100\">",
            "width=\"0.01\" height=\"0.01\">",
        )
        .bytes()
        .map(|b| format!("%{b:02X}"))
        .collect();
    for (case, svg) in [
        ("fill", with_tile(large, filled)),
        (
            "stroke",
            with_tile(large, &filled.replace("fill", "stroke")),
        ),
        (
            "a tile that its transform makes large",
            with_tile(
                &format!("{small} patternTransform=\"scale(10000)\""),
                filled,
            ),
        ),
        (
            "a tile in a tile",
            with_tile(
                large,
                "<pattern id=\"q\" width=\"1\" height=\"1\">\
                 <rect width=\"9\" height=\"9\" fill=\"url(#p)\"/></pattern>\
                 <rect width=\"100\" height=\"100\" fill=\"url(#q)\"/>",
            ),
        ),
        (
            "a tile of a small image that is drawn large",
            with_tile(
                small,
                &format!(
                    "<image width=\"100\" height=\"100\" \
                     href=\"data:image/svg+xml,{inner}\"/>"
                ),
            ),
        ),
        (
            "a tile of 14 GB",
            with_tile("width=\"30000\" height=\"30000\"", filled),
        ),
    ] {
        assert_eq!(
            check_svg(svg.as_bytes(), crate::MAX_COVER_PIXELS),
            Err(SvgRefusal::TooComplex),
            "{case}"
        );
    }
    let svg = with_tile(small, filled);
    assert_eq!(
        check_svg(svg.as_bytes(), crate::MAX_COVER_PIXELS),
        Ok((200, 200))
    );
}

#[test]
fn sec_svg_images_that_name_local_files_are_refused_and_not_drawn() {
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" \
        xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"400\" height=\"300\">\
        <image xlink:href=\"file:///etc/passwd\" width=\"100\" height=\"100\"/>\
        <image href=\"/dev/zero\" x=\"100\" y=\"100\" width=\"100\" height=\"100\"/>\
        <rect y=\"200\" width=\"400\" height=\"100\" fill=\"#4a6\"/></svg>";
    assert_eq!(
        check_svg(svg.as_bytes(), crate::MAX_COVER_PIXELS),
        Err(SvgRefusal::NamesFiles)
    );
    assert_eq!(svg_to_png(svg.as_bytes()), Err(SvgRefusal::NamesFiles));
}

#[test]
fn sec_svg_of_8000_units_is_too_large_for_an_image_of_a_book() {
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8000\" height=\"8000\" \
        viewBox=\"0 0 8000 8000\"><rect width=\"8000\" height=\"8000\" fill=\"#795\"/></svg>";
    assert_eq!(
        check_svg(svg.as_bytes(), crate::MAX_COVER_PIXELS),
        Err(SvgRefusal::TooLarge {
            width: 16_000,
            height: 16_000
        })
    );
}

#[test]
fn sec_svg_cover_with_a_script_is_drawn_to_a_png_without_it() {
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"600\" height=\"900\" \
        viewBox=\"0 0 600 900\" onload=\"fetch('https://example.com/zoo/chosen')\">\
        <script>fetch(\"https://example.com/zoo/chosen-script\");</script>\
        <rect width=\"600\" height=\"900\" fill=\"#258\"/></svg>";
    let picture = svg_to_png(svg.as_bytes()).unwrap();
    assert_eq!((picture.width, picture.height), (1200, 1800));
    assert!(picture.png.starts_with(b"\x89PNG\r\n\x1a\n"));
    let png = String::from_utf8_lossy(&picture.png).into_owned();
    assert!(!png.contains("<script"));
    assert!(!png.contains("onload="));
    let decoded = image::load_from_memory(&picture.png).unwrap().into_rgba8();
    assert_eq!((decoded.width(), decoded.height()), (1200, 1800));
    assert_eq!(decoded.get_pixel(600, 900).0, [0x22, 0x55, 0x88, 0xFF]);
}

#[test]
fn a_large_svg_cover_is_drawn_smaller_within_the_pixels_of_a_cover() {
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"3000\" height=\"4500\">\
        <rect width=\"3000\" height=\"4500\" fill=\"#258\"/></svg>";
    let picture = svg_to_png(svg.as_bytes()).unwrap();
    let pixels = u64::from(picture.width) * u64::from(picture.height);
    assert!(pixels <= MAX_SVG_COVER_PIXELS, "{pixels} pixels");
    assert!(picture.width >= 1600, "{} wide", picture.width);
    let ratio = f64::from(picture.height) / f64::from(picture.width);
    assert!((ratio - 1.5).abs() < 0.01, "{ratio}");
}

#[test]
fn other_bytes_are_no_svg_cover() {
    assert_eq!(svg_to_png(b"\x00\x01random"), Err(SvgRefusal::NotSvg));
    assert_eq!(svg_to_png(b"<html/>"), Err(SvgRefusal::NotSvg));
}
