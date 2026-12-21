//! An SVG image that names a file or a URL outside itself: the renderer of the window
//! would read it.

use super::*;

const PAGE_PIXELS: u64 = 100_000_000;

fn page(body: &str) -> Vec<u8> {
    format!(
        "<?xml version=\"1.0\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" \
         xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"800\" height=\"1200\">{body}</svg>"
    )
    .into_bytes()
}

/// An SVG page with remote and local images: the page names
/// `/dev/zero`, which never ends, and a file of this computer. The renderer of the window
/// reads each `href` of an `image` as a file.
#[test]
fn sec_an_image_that_names_a_file_is_refused() {
    for href in [
        "/dev/zero",
        "file:///etc/passwd",
        "../../../../etc/hosts",
        "http://zoo.invalid/p.png",
    ] {
        let svg = page(&format!(
            "<image href=\"{href}\" width=\"800\" height=\"400\"/>"
        ));
        assert_eq!(
            check_svg(&svg, PAGE_PIXELS),
            Err(SvgRefusal::NamesFiles),
            "{href}"
        );
        let svg = page(&format!(
            "<image xlink:href=\"{href}\" width=\"800\" height=\"400\"/>"
        ));
        assert_eq!(
            check_svg(&svg, PAGE_PIXELS),
            Err(SvgRefusal::NamesFiles),
            "xlink {href}"
        );
    }
}

/// A file named inside an SVG image of a `data:` URL is refused too.
#[test]
fn sec_a_file_named_inside_an_embedded_image_is_refused() {
    let inner = "<svg xmlns='http://www.w3.org/2000/svg' width='10' height='10'>\
                 <image href='/dev/zero' width='10' height='10'/></svg>";
    let encoded: String = inner.bytes().map(|b| format!("%{b:02X}")).collect();
    let svg = page(&format!(
        "<image width=\"10\" height=\"10\" href=\"data:image/svg+xml,{encoded}\"/>"
    ));
    assert_eq!(check_svg(&svg, PAGE_PIXELS), Err(SvgRefusal::NamesFiles));
}

/// A picture of a `data:` URL is inside the image: the page passes.
#[test]
fn an_image_of_a_data_url_passes() {
    // A PNG of 1 x 1 pixel.
    let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
    let svg = page(&format!(
        "<image href=\"data:image/png;base64,{png}\" width=\"800\" height=\"400\"/>"
    ));
    assert_eq!(check_svg(&svg, PAGE_PIXELS), Ok((1600, 2400)));
}
