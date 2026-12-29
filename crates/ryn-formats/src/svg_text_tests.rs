use super::*;

const LEXEND: &[u8] = include_bytes!("../../ryn-ui/assets/fonts/Lexend-Regular.ttf");

fn lexend() -> Arc<usvg::fontdb::Database> {
    let mut fonts = usvg::fontdb::Database::new();
    fonts.load_font_data(LEXEND.to_vec());
    fonts.set_serif_family("Lexend");
    Arc::new(fonts)
}

fn check(svg: &str) -> Result<(u32, u32), SvgRefusal> {
    size_in_window(svg.as_bytes(), crate::MAX_COVER_PIXELS, lexend)
}

const NOISE: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"400\" height=\"400\">\
    <filter id=\"f\"><feTurbulence baseFrequency=\"0.01\" numOctaves=\"1000000000\"/></filter>\
    <text y=\"300\" font-size=\"300\" filter=\"url(#f)\">W</text></svg>";

#[test]
fn sec_svg_text_with_a_costly_filter_is_too_complex() {
    assert_eq!(check(NOISE), Err(SvgRefusal::TooComplex));
    let no_fonts = || Arc::new(usvg::fontdb::Database::new());
    assert_eq!(
        size_in_window(NOISE.as_bytes(), crate::MAX_COVER_PIXELS, no_fonts),
        Err(SvgRefusal::TooComplex)
    );
    let inner: String = NOISE.bytes().map(|b| format!("%{b:02X}")).collect();
    let outer = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"400\" height=\"400\">\
         <image width=\"400\" height=\"400\" href=\"data:image/svg+xml,{inner}\"/></svg>"
    );
    assert_eq!(check(&outer), Err(SvgRefusal::TooComplex));
    assert_eq!(
        check(&NOISE.replace("1000000000", "2")),
        Ok((800, 800)),
        "a filter with little work"
    );
}

#[test]
fn sec_svg_without_a_size_is_as_large_as_its_text() {
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\"><rect width=\"9\" height=\"9\"/>\
        <text font-size=\"100000000\">W</text></svg>";
    assert!(matches!(check(svg), Err(SvgRefusal::TooLarge { .. })));
}

const COVER: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"150\" \
    viewBox=\"0 0 600 900\">\
    <rect width=\"600\" height=\"900\" fill=\"#fff\"/>\
    <text x=\"50\" y=\"200\" font-size=\"60\">My Title</text></svg>";

fn dark_pixels(png: &[u8]) -> usize {
    let decoded = image::load_from_memory(png).unwrap().into_luma8();
    decoded.pixels().filter(|pixel| pixel.0[0] < 64).count()
}

#[test]
fn an_svg_cover_keeps_its_text() {
    let default_not_installed: LoadFonts = || {
        let mut fonts = Arc::unwrap_or_clone(lexend());
        fonts.set_serif_family("Not Installed");
        Arc::new(fonts)
    };
    for fonts in [lexend, default_not_installed] {
        let (cover, _) = cover_png(COVER, crate::MAX_COVER_PIXELS, fonts).unwrap();
        assert!(dark_pixels(&cover) > 50, "{}", dark_pixels(&cover));
    }
}

#[test]
fn an_svg_cover_is_refused_if_no_font_can_draw_its_text() {
    let no_fonts = || Arc::new(usvg::fontdb::Database::new());
    let cover = cover_png(COVER, crate::MAX_COVER_PIXELS, no_fonts);
    assert_eq!(cover, Err(SvgRefusal::NoFont));
    let drawing = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"6\" height=\"9\">\
        <rect width=\"6\" height=\"9\"/></svg>";
    assert!(cover_png(drawing, crate::MAX_COVER_PIXELS, no_fonts).is_ok());
}
