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
    let check = |octaves: u32| {
        let svg = page(&format!(
            "<filter id=\"t\" x=\"0\" y=\"0\" width=\"100%\" height=\"100%\">\
             <feTurbulence baseFrequency=\"0.9\" numOctaves=\"{octaves}\"/></filter>\
             <rect width=\"800\" height=\"1200\" filter=\"url(#t)\"/>"
        ));
        check_svg(&svg, PAGE_PIXELS)
    };
    assert_eq!(check(4), Ok((1600, 2400)));
    for octaves in [1_000_000, 1_000_000_000] {
        assert_eq!(
            check(octaves),
            Err(SvgRefusal::TooComplex),
            "{octaves} octaves"
        );
    }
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
fn layers_that_take_more_than_256_mib_together_are_too_complex() {
    let check = |layers: usize| {
        let body = format!(
            "{}<rect width=\"800\" height=\"1200\" fill=\"#888\"/>{}",
            "<g opacity=\"0.5\">".repeat(layers),
            "</g>".repeat(layers)
        );
        check_svg(&page(&body), PAGE_PIXELS)
    };
    // A layer of 1600 x 2400 pixels takes 15 MB, and 256 MiB are 268 MB.
    assert_eq!(check(17), Ok((1600, 2400)));
    assert_eq!(check(18), Err(SvgRefusal::TooComplex));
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
    for (side, limit) in [(100_000, PAGE_PIXELS), (8_000, crate::MAX_COVER_PIXELS)] {
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{side}\" height=\"{side}\"/>"
        );
        assert_eq!(
            check_svg(svg.as_bytes(), limit),
            Err(SvgRefusal::TooLarge {
                width: 2 * side,
                height: 2 * side
            })
        );
    }
}

#[test]
fn other_bytes_are_no_svg() {
    for bytes in [&b"\x00\x01random"[..], b"<html/>"] {
        let what = String::from_utf8_lossy(bytes);
        assert_eq!(
            check_svg(bytes, PAGE_PIXELS),
            Err(SvgRefusal::NotSvg),
            "{what}"
        );
        assert_eq!(
            svg_to_png(bytes),
            Err(SvgRefusal::NotSvg),
            "{what} as a cover"
        );
    }
}

#[test]
fn an_svgz_page_is_checked_after_its_decompression() {
    let svg = page("<rect width=\"800\" height=\"1200\" fill=\"#fff\"/>");
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    gz.write_all(&svg).unwrap();
    let bytes = gz.finish().unwrap();
    assert_eq!(check_svg(&bytes, PAGE_PIXELS), Ok((1600, 2400)));
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(&vec![b' '; MAX_SVG_BYTES as usize + 10])
        .unwrap();
    let bomb = gz.finish().unwrap();
    assert_eq!(check_svg(&bomb, PAGE_PIXELS), Err(SvgRefusal::TooComplex));
}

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
    assert!((f64::from(width) / f64::from(height) - 5.0).abs() < 0.01);
    let text = String::from_utf8(copy).unwrap();
    assert!(text.contains("viewBox=\"0 -750 15000 3000\""), "{text}");
    assert!(!text.contains("15000px"), "{text}");

    let plain = "<svg xmlns=\"http://www.w3.org/2000/svg\" height=\"3000\" width=\"15000\">\
                 <rect width=\"15000\" height=\"3000\"/></svg>";
    let text = String::from_utf8(shrink_svg(plain.as_bytes(), limit).unwrap().0).unwrap();
    assert!(text.contains("viewBox=\"0 0 15000 3000\""), "{text}");
    assert!(check_svg(text.as_bytes(), limit).is_ok());

    let small = page("<rect width=\"800\" height=\"1200\"/>");
    assert_eq!(shrink_svg(&small, limit), Ok((small.clone(), (1600, 2400))));
    assert_eq!(shrink_svg(b"not svg", limit), Err(SvgRefusal::NotSvg));
}
