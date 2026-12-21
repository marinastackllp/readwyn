use ryn_parse::bytes::{be_u16, be_u32, le_u16};

/// The width and height of a PNG, JPEG, or GIF image. `None` for other files.
pub fn dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let be16 = |at: usize| be_u16(bytes, at).map(u32::from);
    let le16 = |at: usize| le_u16(bytes, at).map(u32::from);
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some((be_u32(bytes, 16)?, be_u32(bytes, 20)?));
    }
    if bytes.starts_with(b"GIF8") {
        return Some((le16(6)?, le16(8)?));
    }
    if bytes.starts_with(&[0xFF, 0xD8]) {
        // Walk the JPEG segments to a start-of-frame marker.
        let mut at = 2;
        while at + 4 <= bytes.len() {
            if bytes[at] != 0xFF {
                at += 1;
                continue;
            }
            let marker = bytes[at + 1];
            if marker == 0xFF {
                at += 1;
                continue;
            }
            let length = be16(at + 2)? as usize;
            let frame = matches!(marker, 0xC0..=0xCF) && !matches!(marker, 0xC4 | 0xC8 | 0xCC);
            if frame {
                return Some((be16(at + 7)?, be16(at + 5)?));
            }
            at += 2 + length;
        }
    }
    None
}

/// The bytes at the start of an image that [`is_image`] reads to find an SVG document: the
/// XML declaration, a document type, and comments can come before the `svg` element.
const SVG_HEAD: usize = 64 * 1024;

/// True if `bytes` are an image that the reader can show: a JPEG, PNG, GIF, WebP, BMP,
/// or TIFF by its signature, or an SVG document (an `svg` element in its first
/// [`SVG_HEAD`] bytes, after optional whitespace and a byte order mark). Bytes of any
/// other kind, for example zeros, are no image and do not go into the image folder.
pub fn is_image(bytes: &[u8]) -> bool {
    if is_picture(bytes) {
        return true;
    }
    let text = ryn_parse::bytes::without_utf8_bom(bytes);
    let start = text
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(text.len());
    let head = &text[start..text.len().min(start.saturating_add(SVG_HEAD))];
    let svg = head
        .windows(4)
        .any(|window| window == b"<svg" || window == b":svg");
    head.starts_with(b"<") && svg
}

/// True if `bytes` are a JPEG, PNG, GIF, WebP, BMP, or TIFF image by its signature.
fn is_picture(bytes: &[u8]) -> bool {
    ryn_formats::image_extension(bytes).is_some()
        || bytes.starts_with(b"BM")
        || bytes.starts_with(b"II*\0")
        || bytes.starts_with(b"MM\0*")
}

/// What the window gets for an image of a book, from [`drawable`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Drawable {
    /// A picture by its signature (JPEG, PNG, GIF, WebP, BMP, or TIFF): its own bytes.
    Picture,
    /// An SVG image: the bytes that the window draws, and the size of the drawing in CSS
    /// pixels.
    Svg {
        bytes: Vec<u8>,
        width: u32,
        height: u32,
    },
}

/// What the window may draw of the image `bytes` of the entry `path`, or `None`. The
/// window draws an SVG image with resvg, which recurses into nested elements and reads
/// each file that the image names (`docs/security.md`). An SVG image passes only if:
///
/// - the name of its entry ends in `.svg`: a file named `.jpg` is a JPEG, not an SVG
///   image that the window would draw at any size;
/// - it passes `ryn_formats::svg::check_svg` within `ryn_formats::MAX_COVER_PIXELS`: its
///   nesting, its work, and its size are within the limits, and it names no file. A
///   drawing over the size gets a smaller copy (`ryn_formats::svg::shrink_svg`): a
///   formula of MathJax gives its units as pixels.
pub fn drawable(path: &str, bytes: &[u8]) -> Option<Drawable> {
    if is_picture(bytes) {
        return Some(Drawable::Picture);
    }
    let svg_name = path
        .rsplit('/')
        .next()
        .and_then(|name| name.rsplit_once('.'))
        .is_some_and(|(_, extension)| extension.eq_ignore_ascii_case("svg"));
    if !svg_name {
        return None;
    }
    let limit = ryn_formats::MAX_COVER_PIXELS;
    let (bytes, (width, height)) = ryn_formats::svg::shrink_svg(bytes, limit).ok()?;
    // The check gives the pixels at the scale of the window.
    let css = |pixels: u32| ((pixels as f32 / ryn_formats::svg::SVG_SCALE).round() as u32).max(1);
    Some(Drawable::Svg {
        bytes,
        width: css(width),
        height: css(height),
    })
}

#[cfg(test)]
#[path = "image_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "image_is_image_tests.rs"]
mod is_image_tests;
