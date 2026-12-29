use super::*;

const PAGE_PIXELS: u64 = 100_000_000;

fn page(body: &str) -> Vec<u8> {
    format!(
        "<?xml version=\"1.0\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" \
         xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"800\" height=\"1200\">{body}</svg>"
    )
    .into_bytes()
}

#[test]
fn sec_an_image_that_names_a_file_is_refused() {
    for href in [
        "/dev/zero",
        "file:///etc/passwd",
        "../../../../etc/hosts",
        "http://zoo.invalid/p.png",
    ] {
        for name in ["href", "xlink:href"] {
            let svg = page(&format!(
                "<image {name}=\"{href}\" width=\"800\" height=\"400\"/>"
            ));
            let refused = Err(SvgRefusal::NamesFiles);
            assert_eq!(check_svg(&svg, PAGE_PIXELS), refused, "{name}={href}");
            let cover = svg_to_png(&svg).map(|picture| (picture.width, picture.height));
            assert_eq!(cover, refused, "{name}={href} in a cover");
        }
    }
}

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

#[test]
fn an_image_of_a_data_url_passes() {
    let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
    let svg = page(&format!(
        "<image href=\"data:image/png;base64,{png}\" width=\"800\" height=\"400\"/>"
    ));
    assert_eq!(check_svg(&svg, PAGE_PIXELS), Ok((1600, 2400)));

    let inside: String = svg.iter().map(|b| format!("%{b:02X}")).collect();
    let svg = page(&format!(
        "<image href=\"data:image/svg+xml,{inside}\" width=\"800\" height=\"400\"/>"
    ));
    assert_eq!(check_svg(&svg, PAGE_PIXELS), Ok((1600, 2400)));
}
