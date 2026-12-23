use ryn_parse::bytes::{be_u16, be_u32, le_u16};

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

/// The XML declaration, a document type, and comments can come before the `svg` element.
const SVG_HEAD: usize = 64 * 1024;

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

fn is_picture(bytes: &[u8]) -> bool {
    ryn_formats::image_extension(bytes).is_some()
        || bytes.starts_with(b"BM")
        || bytes.starts_with(b"II*\0")
        || bytes.starts_with(b"MM\0*")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Drawable {
    Picture,
    /// The size is in CSS pixels.
    Svg {
        bytes: Vec<u8>,
        width: u32,
        height: u32,
    },
}

/// The window draws an SVG image with resvg, which recurses into nested elements and reads each
/// file that the image names: only a checked SVG passes.
/// A file named `.jpg` is a JPEG, not an SVG image that the window would draw at any size.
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
