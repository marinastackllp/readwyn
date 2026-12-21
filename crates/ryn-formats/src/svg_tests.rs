//! The check of an SVG image: a plain page passes; filters, nested layers, and sizes
//! over the limits are refused before a renderer draws them.

use std::io::Write;

use super::*;

const PAGE_PIXELS: u64 = 100_000_000;

fn page(body: &str) -> Vec<u8> {
    format!(
        "<?xml version=\"1.0\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"800\" \
         height=\"1200\">{body}</svg>"
    )
    .into_bytes()
}

#[test]
fn a_plain_page_passes_with_its_size_at_the_scale_of_the_window() {
    let svg = page(
        "<rect width=\"800\" height=\"1200\" fill=\"#fff\"/>\
         <circle cx=\"400\" cy=\"600\" r=\"300\" fill=\"#888\" stroke=\"#000\"/>\
         <g opacity=\"0.5\"><rect x=\"10\" y=\"10\" width=\"100\" height=\"100\"/></g>\
         <filter id=\"s\"><feGaussianBlur stdDeviation=\"3\"/></filter>\
         <rect width=\"200\" height=\"200\" filter=\"url(#s)\"/>",
    );
    assert_eq!(check_svg(&svg, PAGE_PIXELS), Ok((1600, 2400)));
}

#[test]
fn turbulence_with_a_million_octaves_is_too_complex() {
    let svg = page(
        "<filter id=\"t\" x=\"0\" y=\"0\" width=\"100%\" height=\"100%\">\
         <feTurbulence baseFrequency=\"0.9\" numOctaves=\"1000000\"/></filter>\
         <rect width=\"800\" height=\"1200\" filter=\"url(#t)\"/>",
    );
    assert_eq!(check_svg(&svg, PAGE_PIXELS), Err(SvgRefusal::TooComplex));
    // A few octaves are a real texture.
    let svg = page(
        "<filter id=\"t\" x=\"0\" y=\"0\" width=\"100%\" height=\"100%\">\
         <feTurbulence baseFrequency=\"0.9\" numOctaves=\"4\"/></filter>\
         <rect width=\"800\" height=\"1200\" filter=\"url(#t)\"/>",
    );
    assert!(check_svg(&svg, PAGE_PIXELS).is_ok());
}

#[test]
fn a_convolution_of_order_255_is_too_complex() {
    let kernel = "1 ".repeat(255 * 255);
    let svg = page(&format!(
        "<filter id=\"m\"><feConvolveMatrix order=\"255\" kernelMatrix=\"{kernel}\"/>\
         </filter><rect width=\"800\" height=\"1200\" filter=\"url(#m)\"/>"
    ));
    assert_eq!(check_svg(&svg, PAGE_PIXELS), Err(SvgRefusal::TooComplex));
}

#[test]
fn nested_filtered_layers_are_too_complex() {
    let mut body = String::new();
    for i in 0..200 {
        body.push_str(&format!(
            "<filter id=\"b{i}\"><feGaussianBlur stdDeviation=\"10000\"/></filter>"
        ));
    }
    for i in 0..200 {
        body.push_str(&format!("<g filter=\"url(#b{i})\">"));
    }
    body.push_str("<rect width=\"800\" height=\"1200\" fill=\"#888\"/>");
    body.push_str(&"</g>".repeat(200));
    assert_eq!(
        check_svg(&page(&body), PAGE_PIXELS),
        Err(SvgRefusal::TooComplex)
    );
}

#[test]
fn many_shapes_over_the_page_are_too_complex() {
    let body = "<rect width=\"800\" height=\"1200\" fill=\"#888\"/>".repeat(2_000);
    assert_eq!(
        check_svg(&page(&body), PAGE_PIXELS),
        Err(SvgRefusal::TooComplex)
    );
}

#[test]
fn a_drawing_over_the_pixel_limit_is_too_large() {
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100000\" height=\"100000\"/>";
    assert_eq!(
        check_svg(svg, PAGE_PIXELS),
        Err(SvgRefusal::TooLarge {
            width: 200_000,
            height: 200_000
        })
    );
}

#[test]
fn other_bytes_are_no_svg() {
    assert_eq!(
        check_svg(b"\x00\x01random", PAGE_PIXELS),
        Err(SvgRefusal::NotSvg)
    );
    assert_eq!(check_svg(b"<html/>", PAGE_PIXELS), Err(SvgRefusal::NotSvg));
}

#[test]
fn an_svgz_page_is_checked_after_its_decompression() {
    let svg = page("<rect width=\"800\" height=\"1200\" fill=\"#fff\"/>");
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    gz.write_all(&svg).unwrap();
    let bytes = gz.finish().unwrap();
    assert_eq!(check_svg(&bytes, PAGE_PIXELS), Ok((1600, 2400)));
    // A gzip of zeros over the limit is refused without its whole decompression.
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    gz.write_all(&vec![b' '; MAX_SVG_BYTES as usize + 10])
        .unwrap();
    let bomb = gz.finish().unwrap();
    assert_eq!(check_svg(&bomb, PAGE_PIXELS), Err(SvgRefusal::TooComplex));
}

/// `depth` nested groups around a rectangle.
fn nested(depth: usize) -> String {
    format!(
        "{}<rect width=\"10\" height=\"10\"/>{}",
        "<g>".repeat(depth),
        "</g>".repeat(depth)
    )
}

#[test]
fn deep_nesting_is_too_complex_also_inside_an_embedded_image() {
    assert!(check_svg(&page(&nested(100)), PAGE_PIXELS).is_ok());
    assert_eq!(
        check_svg(&page(&nested(MAX_SVG_DEPTH + 10)), PAGE_PIXELS),
        Err(SvgRefusal::TooComplex)
    );
    // The same nesting in an SVG image inside the page, as a data URL.
    let inner = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\">{}</svg>",
        nested(MAX_SVG_DEPTH + 10)
    );
    let encoded: String = inner.bytes().map(|b| format!("%{b:02X}")).collect();
    let svg = page(&format!(
        "<image width=\"10\" height=\"10\" href=\"data:image/svg+xml,{encoded}\"/>"
    ));
    assert_eq!(check_svg(&svg, PAGE_PIXELS), Err(SvgRefusal::TooComplex));
}

#[test]
fn a_formula_too_large_for_the_window_gets_a_smaller_copy_of_the_same_drawing() {
    // MathJax draws a formula in units of 1000 to the em, and gives those units as
    // pixels: 15,000 x 3,000 px is 180,000,000 pixels at the scale of the window.
    let formula = "<svg xmlns=\"http://www.w3.org/2000/svg\" style=\"vertical-align: -0.5ex\" \
                   width=\"15000px\" height=\"3000px\" viewBox=\"0 -750 15000 3000\">\
                   <path d=\"M0 0H15000V2250H0Z\"/></svg>";
    let limit = crate::MAX_COVER_PIXELS;
    assert!(matches!(
        check_svg(formula.as_bytes(), limit),
        Err(SvgRefusal::TooLarge { .. })
    ));
    let (copy, (width, height)) = shrink_svg(formula.as_bytes(), limit).unwrap();
    assert_eq!(check_svg(&copy, limit), Ok((width, height)));
    assert!(u64::from(width) * u64::from(height) <= limit);
    // The proportions stay, and the drawing keeps its view box.
    assert_eq!(width / height, 5);
    let text = String::from_utf8(copy).unwrap();
    assert!(text.contains("viewBox=\"0 -750 15000 3000\""), "{text}");
    assert!(!text.contains("15000px"), "{text}");

    // A drawing without a view box gets one of its old size.
    let plain = "<svg xmlns=\"http://www.w3.org/2000/svg\" height=\"3000\" width=\"15000\">\
                 <rect width=\"15000\" height=\"3000\"/></svg>";
    let text = String::from_utf8(shrink_svg(plain.as_bytes(), limit).unwrap().0).unwrap();
    assert!(text.contains("viewBox=\"0 0 15000 3000\""), "{text}");
    assert!(check_svg(text.as_bytes(), limit).is_ok());

    // A drawing that fits stays as it is; a refusal of another kind stays.
    let small = page("<rect width=\"800\" height=\"1200\"/>");
    assert_eq!(shrink_svg(&small, limit), Ok((small.clone(), (1600, 2400))));
    assert_eq!(shrink_svg(b"not svg", limit), Err(SvgRefusal::NotSvg));
}
