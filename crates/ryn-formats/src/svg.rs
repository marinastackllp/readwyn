//! The check of an SVG image before the window draws it.
//!
//! The window draws an SVG image with resvg, at [`SVG_SCALE`] (GPUI's image loader). The
//! work and the memory of a drawing do not follow from the length of the file:
//!
//! - A filter runs a small program for each pixel of its region: `feTurbulence` once for
//!   each octave, `feConvolveMatrix` once for each cell of its kernel, `feMorphology`
//!   once for each pixel of its radius.
//! - A group with a filter, a mask, a clip path, an opacity, or a blend mode draws into a
//!   layer of its own, and nested groups into nested layers. A filter keeps one more
//!   image of its region for each of its steps.
//! - Each shape fills the pixels of its box.
//!
//! [`check_svg`] parses the image with usvg, as the renderer does, without fonts and
//! without the files that the image names. It walks the tree once, and adds up the work
//! (the pixels that each shape, layer, and filter step touches) and the memory of the
//! nested layers. An image over a limit is refused: the caller shows a placeholder.

use std::io::Read;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::comic::image_size;

/// The scale at which the window draws an SVG image: `SMOOTH_SVG_SCALE_FACTOR` of GPUI.
pub const SVG_SCALE: f32 = 2.0;

/// The most bytes of an SVG image (after the decompression of an SVGZ file) that the
/// check reads. A larger image is refused.
pub const MAX_SVG_BYTES: u64 = 8 * 1024 * 1024;

/// The most elements of a drawing: groups, shapes, images, and the characters of texts.
pub const MAX_SVG_NODES: u64 = 200_000;

/// The most nodes of the XML document of an SVG image (elements, texts, comments).
pub const MAX_SVG_XML_NODES: u32 = 1_000_000;

/// The deepest nesting of the elements of an SVG image. The XML parser of usvg, the
/// conversion of usvg, and the renderer recurse into nested elements, so a deeper image
/// would overflow the stack.
pub const MAX_SVG_DEPTH: usize = 256;

/// The levels of entities inside entities that the XML parser of usvg (roxmltree 0.20)
/// reads as XML. The parser refuses a deeper entity.
const XML_ENTITY_LEVELS: usize = 10;

/// The most work of a drawing: the sum, over each shape, layer, and step of a filter, of
/// the pixels that it touches times the operations for each pixel. 2^30 is about 280
/// passes over a page of 1,600 x 2,400 pixels, and about one second of drawing.
pub const MAX_SVG_WORK: u64 = 1 << 30;

/// The most bytes of the layers that a drawing holds at one time: the nested layers of a
/// group, and the images of the steps of a filter.
pub const MAX_SVG_LAYER_BYTES: u64 = 256 * 1024 * 1024;

/// The most pixels of the PNG that [`svg_to_png`] draws. A cover of 1,600 x 2,400 pixels
/// fits, more than the screen of an e-reader shows. A larger drawing is made smaller.
pub const MAX_SVG_COVER_PIXELS: u64 = 4 * 1024 * 1024;

/// An SVG image drawn to a PNG by [`svg_to_png`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SvgPicture {
    /// The bytes of the PNG file.
    pub png: Vec<u8>,
    /// The width of the PNG in pixels.
    pub width: u32,
    /// The height of the PNG in pixels.
    pub height: u32,
}

/// Why [`check_svg`] refuses an image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SvgRefusal {
    /// The bytes are not an SVG document that parses.
    NotSvg,
    /// The drawing has more pixels than the caller allows.
    TooLarge { width: u32, height: u32 },
    /// The drawing takes more work or memory than [`MAX_SVG_NODES`], [`MAX_SVG_WORK`],
    /// or [`MAX_SVG_LAYER_BYTES`] allow.
    TooComplex,
    /// The image names a file or a URL outside itself, for example the `href` of an
    /// `image`. The renderer of the window would read it: a name of a file of this
    /// computer, or `/dev/zero`, which never ends. A `data:` URL is inside the image.
    NamesFiles,
}

/// Checks the SVG image `bytes` (an SVG or an SVGZ document) for a drawing at
/// [`SVG_SCALE`]. Returns the size of the drawing in pixels. Refuses an image that does
/// not parse, a drawing of more than `max_pixels` pixels, a drawing over the limits of
/// the module, and an image that names a file or a URL outside itself.
pub fn check_svg(bytes: &[u8], max_pixels: u64) -> Result<(u32, u32), SvgRefusal> {
    let text = svg_text(bytes)?;
    // An SVG image inside the image (a data URL) parses with usvg too: it must fit the
    // limits of nodes and nesting before usvg parses it.
    let nested_refused = Arc::new(AtomicBool::new(false));
    let refused = nested_refused.clone();
    // The image names a file or a URL: the window would read it.
    let names_files = Arc::new(AtomicBool::new(false));
    let named = names_files.clone();
    let named_inside = names_files.clone();
    let default_data = usvg::ImageHrefResolver::default_data_resolver();
    let options = usvg::Options {
        resources_dir: None,
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_data: Box::new(
                move |mime: &str, data: Arc<Vec<u8>>, opts: &usvg::Options<'_>| {
                    // Not UI text: the media types that usvg parses as SVG.
                    let parses_svg = mime == "image/svg+xml"
                        || (mime == "text/plain" && image_size(&data).is_none());
                    if parses_svg {
                        match nested_svg(&data) {
                            Ok(()) => {}
                            Err(SvgRefusal::NamesFiles) => {
                                named_inside.store(true, Ordering::Relaxed);
                                return None;
                            }
                            Err(_) => {
                                refused.store(true, Ordering::Relaxed);
                                return None;
                            }
                        }
                    }
                    default_data(mime, data, opts)
                },
            ),
            // The check reads no file that the image names, and refuses the image.
            resolve_string: Box::new(move |_, _| {
                named.store(true, Ordering::Relaxed);
                None
            }),
        },
        ..usvg::Options::default()
    };
    // The text is decompressed already: a second layer of gzip stays text.
    let text = std::str::from_utf8(&text).map_err(|_| SvgRefusal::NotSvg)?;
    // The XML parser of usvg recurses into nested elements: the nesting is measured
    // before it sees the text.
    if xml_nesting(text.as_bytes()) > MAX_SVG_DEPTH {
        return Err(SvgRefusal::TooComplex);
    }
    // The XML parser of usvg, with the options of usvg and a limit of nodes.
    let xml =
        usvg::roxmltree::Document::parse_with_options(text, xml_options()).map_err(
            |e| match e {
                usvg::roxmltree::Error::NodesLimitReached => SvgRefusal::TooComplex,
                _ => SvgRefusal::NotSvg,
            },
        )?;
    // The conversion of usvg and the renderer recurse into nested elements.
    if depth(&xml) > MAX_SVG_DEPTH {
        return Err(SvgRefusal::TooComplex);
    }
    let tree = usvg::Tree::from_xmltree(&xml, &options).map_err(|_| SvgRefusal::NotSvg)?;
    if nested_refused.load(Ordering::Relaxed) {
        return Err(SvgRefusal::TooComplex);
    }
    if names_files.load(Ordering::Relaxed) {
        return Err(SvgRefusal::NamesFiles);
    }
    let size = tree.size();
    let (width, height) = (size.width() * SVG_SCALE, size.height() * SVG_SCALE);
    let pixels = f64::from(width.ceil()) * f64::from(height.ceil());
    if !width.is_finite() || !height.is_finite() || pixels > max_pixels as f64 {
        return Err(SvgRefusal::TooLarge {
            width: saturating_u32(width),
            height: saturating_u32(height),
        });
    }
    let mut walk = Walk {
        // The renderer clips each layer to this box: the canvas, and twice its size on
        // each side.
        max_box: Box2 {
            left: -2.0 * size.width(),
            top: -2.0 * size.height(),
            right: 3.0 * size.width(),
            bottom: 3.0 * size.height(),
        },
        max_pixels,
        nodes: 0,
        work: 0,
    };
    walk.group(tree.root(), 0)?;
    Ok((saturating_u32(width.ceil()), saturating_u32(height.ceil())))
}

/// Draws the SVG image `bytes` (an SVG or an SVGZ document) to a PNG: the safe form of an
/// SVG cover. The image must pass [`check_svg`] within
/// [`crate::MAX_COVER_PIXELS`]. The drawing reads no file and no URL that the image names,
/// draws no image inside it, and runs no script. It is at [`SVG_SCALE`], or smaller to
/// fit [`MAX_SVG_COVER_PIXELS`].
pub fn svg_to_png(bytes: &[u8]) -> Result<SvgPicture, SvgRefusal> {
    check_svg(bytes, crate::MAX_COVER_PIXELS)?;
    let text = svg_text(bytes)?;
    let text = std::str::from_utf8(&text).map_err(|_| SvgRefusal::NotSvg)?;
    let xml = usvg::roxmltree::Document::parse_with_options(text, xml_options())
        .map_err(|_| SvgRefusal::NotSvg)?;
    let options = usvg::Options {
        resources_dir: None,
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_data: Box::new(
                |_: &str, _: Arc<Vec<u8>>, _: &usvg::Options<'_>| -> Option<usvg::ImageKind> {
                    None
                },
            ),
            resolve_string: Box::new(
                |_: &str, _: &usvg::Options<'_>| -> Option<usvg::ImageKind> { None },
            ),
        },
        ..usvg::Options::default()
    };
    let tree = usvg::Tree::from_xmltree(&xml, &options).map_err(|_| SvgRefusal::NotSvg)?;
    let size = tree.size();
    let (width, height) = (f64::from(size.width()), f64::from(size.height()));
    let fit = (MAX_SVG_COVER_PIXELS as f64 / (width * height)).sqrt();
    let scale = f64::from(SVG_SCALE).min(fit);
    let side = |units: f64| {
        let pixels = (units * scale).floor();
        if pixels.is_finite() && pixels >= 1.0 {
            // `as` saturates at the bounds of `u32`; `fit` keeps the side small.
            pixels as u32
        } else {
            1
        }
    };
    let (png_width, png_height) = (side(width), side(height));
    let mut pixmap =
        resvg::tiny_skia::Pixmap::new(png_width, png_height).ok_or(SvgRefusal::NotSvg)?;
    let scale = scale as f32;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let png = pixmap.encode_png().map_err(|_| SvgRefusal::NotSvg)?;
    Ok(SvgPicture {
        png,
        width: png_width,
        height: png_height,
    })
}

/// Makes the SVG image `bytes` small enough for the window: a drawing of more than
/// `max_pixels` pixels at [`SVG_SCALE`] gets a copy with a smaller `width` and `height`
/// of its `svg` element, in the same proportions, and the view box of its old size. The
/// drawing is the same at a smaller scale. A formula of MathJax gives its units (1000 to
/// the em) as pixels: its file is thousands of pixels wide, but the book shows it in the
/// line, a few ems wide. Returns `bytes` if they fit. The copy must pass [`check_svg`]
/// within `max_pixels`; another refusal of [`check_svg`] stays. Returns the bytes with the
/// size that [`check_svg`] gives them.
pub fn shrink_svg(bytes: &[u8], max_pixels: u64) -> Result<(Vec<u8>, (u32, u32)), SvgRefusal> {
    let (width, height) = match check_svg(bytes, max_pixels) {
        Ok(size) => return Ok((bytes.to_vec(), size)),
        Err(SvgRefusal::TooLarge { width, height }) => (f64::from(width), f64::from(height)),
        Err(refusal) => return Err(refusal),
    };
    let text = svg_text(bytes)?;
    let text = std::str::from_utf8(&text).map_err(|_| SvgRefusal::NotSvg)?;
    let xml = usvg::roxmltree::Document::parse_with_options(text, xml_options())
        .map_err(|_| SvgRefusal::NotSvg)?;
    let root = xml.root_element();
    if root.tag_name().name() != "svg" || width < 1.0 || height < 1.0 {
        return Err(SvgRefusal::TooLarge {
            width: saturating_u32(width as f32),
            height: saturating_u32(height as f32),
        });
    }
    // The size in CSS pixels, and the scale that fits it, with a margin for rounding.
    let scale = f64::from(SVG_SCALE);
    let (old_width, old_height) = (width / scale, height / scale);
    let fit = (max_pixels as f64 / (width * height)).sqrt() * 0.99;
    let new_width = (old_width * fit).max(1.0);
    let new_height = (old_height * fit).max(1.0);
    // The attributes without a namespace that the copy sets again.
    let mut cut: Vec<std::ops::Range<usize>> = root
        .attributes()
        .filter(|a| a.namespace().is_none() && matches!(a.name(), "width" | "height"))
        .map(|a| a.range())
        .collect();
    cut.sort_by_key(|range| range.start);
    let has_view_box = root.attributes().any(|a| a.name() == "viewBox");
    // The new attributes go after the name of the element.
    let start = root.range().start + 1;
    let name_end = text[start..]
        .find(|c: char| c.is_whitespace() || c == '/' || c == '>')
        .map_or(text.len(), |at| start + at);
    let mut added = format!(" width=\"{new_width:.3}\" height=\"{new_height:.3}\"");
    if !has_view_box {
        added.push_str(&format!(" viewBox=\"0 0 {old_width} {old_height}\""));
    }
    let mut copy = String::with_capacity(text.len() + added.len());
    copy.push_str(&text[..name_end]);
    copy.push_str(&added);
    let mut at = name_end;
    for range in cut {
        copy.push_str(&text[at..range.start]);
        at = range.end;
    }
    copy.push_str(&text[at..]);
    let size = check_svg(copy.as_bytes(), max_pixels)?;
    Ok((copy.into_bytes(), size))
}

/// The XML options of the check: the options of usvg, with [`MAX_SVG_XML_NODES`].
fn xml_options() -> usvg::roxmltree::ParsingOptions {
    usvg::roxmltree::ParsingOptions {
        allow_dtd: true,
        nodes_limit: MAX_SVG_XML_NODES,
    }
}

/// Checks the SVG image `data` inside an image. Refuses text that does not parse within
/// [`MAX_SVG_XML_NODES`] and [`MAX_SVG_DEPTH`] ([`SvgRefusal::TooComplex`]), and an
/// image whose `image` elements name a file or a URL outside it
/// ([`SvgRefusal::NamesFiles`]). A `data:` URL is inside the image.
fn nested_svg(data: &[u8]) -> Result<(), SvgRefusal> {
    let text = std::str::from_utf8(data).map_err(|_| SvgRefusal::TooComplex)?;
    if xml_nesting(text.as_bytes()) > MAX_SVG_DEPTH {
        return Err(SvgRefusal::TooComplex);
    }
    let xml = usvg::roxmltree::Document::parse_with_options(text, xml_options())
        .map_err(|_| SvgRefusal::TooComplex)?;
    if depth(&xml) > MAX_SVG_DEPTH {
        return Err(SvgRefusal::TooComplex);
    }
    let names_files = xml
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "image")
        .flat_map(|node| node.attributes())
        .filter(|attr| attr.name() == "href")
        .any(|attr| {
            let href = attr.value().trim();
            !href.is_empty()
                && !href
                    .get(..5)
                    .is_some_and(|s| s.eq_ignore_ascii_case("data:"))
        });
    if names_files {
        return Err(SvgRefusal::NamesFiles);
    }
    Ok(())
}

/// The deepest nesting of the elements of `xml`, without a recursion.
fn depth(xml: &usvg::roxmltree::Document<'_>) -> usize {
    let mut deepest = 0;
    let mut stack = vec![(xml.root(), 0usize)];
    while let Some((node, depth)) = stack.pop() {
        deepest = deepest.max(depth);
        stack.extend(
            node.children()
                .filter(|child| child.is_element())
                .map(|child| (child, depth + 1)),
        );
    }
    deepest
}

/// The deepest recursion of the XML parser of usvg (roxmltree) into the elements of
/// `text`, or more, without a recursion. The parser calls itself for each start tag that
/// it reads, and returns at each end tag. It also reads the value of an entity as XML,
/// with the same recursion, at most [`XML_ENTITY_LEVELS`] entities deep. So the result is
/// the deepest nesting of the start tags of the document, plus [`XML_ENTITY_LEVELS`]
/// times the deepest nesting of the value of an entity.
///
/// The scan reads comments, CDATA sections, processing instructions, the document type,
/// and the quoted values of a tag as the parser does, so up to the first error of the
/// parser both see the same tags. After an error the parser stops.
fn xml_nesting(text: &[u8]) -> usize {
    let (deepest, entity) = tag_nesting(text, true);
    deepest.saturating_add(XML_ENTITY_LEVELS.saturating_mul(entity))
}

/// The deepest nesting of the start tags of `text`, and the deepest nesting of the values
/// of the entities of its document type. If `doctype` is false, `text` is the value of an
/// entity: a document type in it is no document type (the parser refuses it).
fn tag_nesting(text: &[u8], doctype: bool) -> (usize, usize) {
    let mut depth = 0usize;
    let mut deepest = 0usize;
    let mut entity = 0usize;
    let mut at = 0usize;
    while let Some(rest) = text.get(at..) {
        let Some(open) = rest.iter().position(|&b| b == b'<') else {
            break;
        };
        at += open;
        let rest = &text[at..];
        if rest.starts_with(b"<!--") {
            at = after(text, at + 4, b"-->");
        } else if rest.starts_with(b"<![CDATA[") {
            at = after(text, at + 9, b"]]>");
        } else if rest.starts_with(b"<?") {
            at = after(text, at + 2, b"?>");
        } else if doctype && rest.starts_with(b"<!DOCTYPE") {
            let (end, values) = doctype_end(text, at + 9);
            entity = entity.max(values);
            at = end;
        } else if rest.starts_with(b"<!") {
            // The parser refuses another declaration in the content.
            at = after(text, at + 2, b">");
        } else if rest.starts_with(b"</") {
            depth = depth.saturating_sub(1);
            at = after(text, at + 2, b">");
        } else {
            let (end, empty) = start_tag_end(text, at + 1);
            depth = depth.saturating_add(1);
            deepest = deepest.max(depth);
            if empty {
                depth -= 1;
            }
            at = end;
        }
    }
    (deepest, entity)
}

/// The index after the first `needle` in `text` from `from`, or the length of `text`.
fn after(text: &[u8], from: usize, needle: &[u8]) -> usize {
    text.get(from..)
        .and_then(|rest| rest.windows(needle.len()).position(|w| w == needle))
        .map_or(text.len(), |found| from + found + needle.len())
}

/// The index after the `>` of the start tag whose name starts at `from`, and whether the
/// tag is empty (`/>`). A `>` inside a quoted value does not end the tag.
fn start_tag_end(text: &[u8], from: usize) -> (usize, bool) {
    let mut at = from;
    while let Some(&byte) = text.get(at) {
        match byte {
            b'"' | b'\'' => at = after(text, at + 1, &[byte]),
            b'>' => return (at + 1, at > from && text[at - 1] == b'/'),
            _ => at += 1,
        }
    }
    (text.len(), false)
}

/// The index after the document type whose name starts at `from`, and the deepest nesting
/// of the quoted values of its entities. The parser reads the internal subset as a list
/// of entities, comments, processing instructions, and other declarations up to their
/// first `>`, without quotes.
fn doctype_end(text: &[u8], from: usize) -> (usize, usize) {
    let mut at = from;
    // The name and the quoted literals of the external ID, up to `[` or `>`.
    loop {
        match text.get(at).copied() {
            None => return (text.len(), 0),
            Some(quote @ (b'"' | b'\'')) => at = after(text, at + 1, &[quote]),
            Some(b'[') => {
                at += 1;
                break;
            }
            Some(b'>') => return (at + 1, 0),
            Some(_) => at += 1,
        }
    }
    let mut values = 0usize;
    while let Some(rest) = text.get(at..) {
        if rest.is_empty() {
            break;
        }
        if rest.starts_with(b"<!--") {
            at = after(text, at + 4, b"-->");
        } else if rest.starts_with(b"<?") {
            at = after(text, at + 2, b"?>");
        } else if rest.starts_with(b"<!ENTITY") {
            at += 8;
            while let Some(&byte) = text.get(at) {
                match byte {
                    b'"' | b'\'' => {
                        let end = after(text, at + 1, &[byte]);
                        let value = text.get(at + 1..end.saturating_sub(1)).unwrap_or(&[]);
                        values = values.max(tag_nesting(value, false).0);
                        at = end;
                    }
                    b'>' => {
                        at += 1;
                        break;
                    }
                    _ => at += 1,
                }
            }
        } else if rest.starts_with(b"<!") {
            at = after(text, at + 2, b">");
        } else if rest.starts_with(b"]") {
            return (after(text, at + 1, b">"), values);
        } else {
            at += 1;
        }
    }
    (text.len(), values)
}

/// The bytes at the start of a file that [`is_svg`] reads: the XML declaration, a document
/// type, and comments can come before the `svg` element.
const SVG_HEAD: usize = 64 * 1024;

/// True if `bytes` are an SVG document: an `svg` element in the first [`SVG_HEAD`] bytes,
/// after optional whitespace and a byte order mark.
pub fn is_svg(bytes: &[u8]) -> bool {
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

/// The text of an SVG or SVGZ document, at most [`MAX_SVG_BYTES`].
fn svg_text(bytes: &[u8]) -> Result<Vec<u8>, SvgRefusal> {
    let limit = MAX_SVG_BYTES as usize;
    if bytes.starts_with(&[0x1F, 0x8B]) {
        let mut text = Vec::new();
        flate2::read::GzDecoder::new(bytes)
            .take(MAX_SVG_BYTES + 1)
            .read_to_end(&mut text)
            .map_err(|_| SvgRefusal::NotSvg)?;
        if text.len() > limit {
            return Err(SvgRefusal::TooComplex);
        }
        return Ok(text);
    }
    if bytes.len() > limit {
        return Err(SvgRefusal::TooComplex);
    }
    Ok(bytes.to_vec())
}

fn saturating_u32(value: f32) -> u32 {
    if value.is_finite() && value > 0.0 {
        // `as` saturates at the bounds of `u32`.
        value as u32
    } else {
        0
    }
}

/// A box in the units of the canvas.
#[derive(Debug, Clone, Copy)]
struct Box2 {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

impl Box2 {
    /// The pixels of the part of this box inside `clip`, at [`SVG_SCALE`].
    fn pixels_in(self, clip: Box2) -> u64 {
        let width = self.right.min(clip.right) - self.left.max(clip.left);
        let height = self.bottom.min(clip.bottom) - self.top.max(clip.top);
        if width.is_nan() || height.is_nan() || width <= 0.0 || height <= 0.0 {
            return 0;
        }
        let pixels = f64::from(width * SVG_SCALE).ceil() * f64::from(height * SVG_SCALE).ceil();
        // `as` saturates at the bounds of `u64`.
        pixels as u64
    }
}

struct Walk {
    max_box: Box2,
    max_pixels: u64,
    nodes: u64,
    work: u64,
}

impl Walk {
    fn count(&mut self, nodes: u64) -> Result<(), SvgRefusal> {
        self.nodes = self.nodes.saturating_add(nodes);
        if self.nodes > MAX_SVG_NODES {
            return Err(SvgRefusal::TooComplex);
        }
        Ok(())
    }

    fn add_work(&mut self, work: u64) -> Result<(), SvgRefusal> {
        self.work = self.work.saturating_add(work);
        if self.work > MAX_SVG_WORK {
            return Err(SvgRefusal::TooComplex);
        }
        Ok(())
    }

    /// Walks `group` and all that it draws. `layers` is the bytes of the layers that the
    /// groups around it hold while it draws.
    fn group(&mut self, group: &usvg::Group, layers: u64) -> Result<(), SvgRefusal> {
        self.count(1)?;
        let mut layers = layers;
        if group.should_isolate() {
            let bounds = group.abs_layer_bounding_box();
            let layer = Box2 {
                left: bounds.left(),
                top: bounds.top(),
                right: bounds.right(),
                bottom: bounds.bottom(),
            };
            let pixels = layer.pixels_in(self.max_box);
            let bytes = pixels.saturating_mul(4);
            layers = layers.saturating_add(bytes);
            // A mask or a clip path draws into a layer of the same size.
            let masks = u64::from(group.mask().is_some()) + u64::from(group.clip_path().is_some());
            let (scale_x, scale_y) = group.abs_transform().get_scale();
            let scale = scale_x.abs().max(scale_y.abs()) * SVG_SCALE;
            let (steps, per_pixel) = filter_cost(group.filters(), scale, layer, self.max_box);
            let held = layers.saturating_add(bytes.saturating_mul(masks.saturating_add(steps)));
            if held > MAX_SVG_LAYER_BYTES {
                return Err(SvgRefusal::TooComplex);
            }
            // The layer is cleared, filtered, masked, and drawn onto its parent.
            self.add_work(pixels.saturating_mul(per_pixel.saturating_add(2 + masks)))?;
        }
        for node in group.children() {
            match node {
                usvg::Node::Group(child) => self.group(child, layers)?,
                usvg::Node::Path(path) => {
                    self.count(1)?;
                    let bounds = path.abs_stroke_bounding_box();
                    let area = Box2 {
                        left: bounds.left(),
                        top: bounds.top(),
                        right: bounds.right(),
                        bottom: bounds.bottom(),
                    }
                    .pixels_in(self.max_box);
                    let paints =
                        u64::from(path.fill().is_some()) + u64::from(path.stroke().is_some());
                    self.add_work(area.saturating_mul(paints))?;
                    self.add_work(path.data().len() as u64)?;
                }
                usvg::Node::Image(image) => {
                    self.count(1)?;
                    let data = match image.kind() {
                        usvg::ImageKind::JPEG(data)
                        | usvg::ImageKind::PNG(data)
                        | usvg::ImageKind::GIF(data)
                        | usvg::ImageKind::WEBP(data) => Some(data),
                        usvg::ImageKind::SVG(_) => None,
                    };
                    if let Some(data) = data {
                        // The renderer decodes the picture each time that it draws it.
                        let (width, height) = image_size(data).ok_or(SvgRefusal::NotSvg)?;
                        let pixels = u64::from(width) * u64::from(height);
                        if pixels > self.max_pixels {
                            return Err(SvgRefusal::TooComplex);
                        }
                        self.add_work(pixels.saturating_mul(4))?;
                    }
                    let bounds = image.abs_bounding_box();
                    let area = Box2 {
                        left: bounds.left(),
                        top: bounds.top(),
                        right: bounds.right(),
                        bottom: bounds.bottom(),
                    }
                    .pixels_in(self.max_box);
                    self.add_work(area)?;
                }
                usvg::Node::Text(text) => {
                    // Each character becomes a shape when the window has the fonts.
                    let characters: usize = text.chunks().iter().map(|c| c.text().len()).sum();
                    self.count(characters as u64)?;
                }
            }
            // The groups that a node draws besides its children: the clip paths, the
            // masks, the images of filters, the patterns, an SVG image, and the shapes of
            // a text.
            let mut result = Ok(());
            node.subroots(|root| {
                if result.is_ok() {
                    result = self.group(root, layers);
                }
            });
            result?;
        }
        Ok(())
    }
}

/// The images that the filters of a layer hold beside the layer, and the operations for
/// each pixel of the layer that the filters take. `scale` turns the units of the filters
/// into pixels; `layer` and `max_box` give the size of the layer.
fn filter_cost(
    filters: &[std::sync::Arc<usvg::filter::Filter>],
    scale: f32,
    layer: Box2,
    max_box: Box2,
) -> (u64, u64) {
    use usvg::filter::Kind;
    let side = |a: f32, b: f32| f64::from((b - a) * SVG_SCALE).max(1.0);
    let layer_width = side(layer.left.max(max_box.left), layer.right.min(max_box.right));
    let layer_height = side(layer.top.max(max_box.top), layer.bottom.min(max_box.bottom));
    let radius = |r: f32, limit: f64| (f64::from(r * scale).ceil() * 2.0).clamp(1.0, limit);
    let mut steps = 0u64;
    let mut per_pixel = 0u64;
    for filter in filters {
        for primitive in filter.primitives() {
            steps = steps.saturating_add(1);
            let cost: f64 = match primitive.kind() {
                Kind::Turbulence(turbulence) => 4.0 * f64::from(turbulence.num_octaves()),
                Kind::ConvolveMatrix(convolve) => {
                    let matrix = convolve.matrix();
                    f64::from(matrix.columns()) * f64::from(matrix.rows())
                }
                Kind::Morphology(morphology) => {
                    radius(morphology.radius_x().get(), layer_width)
                        * radius(morphology.radius_y().get(), layer_height)
                }
                Kind::GaussianBlur(_) => 8.0,
                Kind::DropShadow(_) => 12.0,
                Kind::DiffuseLighting(_) | Kind::SpecularLighting(_) => 32.0,
                _ => 2.0,
            };
            // `as` saturates at the bounds of `u64`.
            per_pixel = per_pixel.saturating_add(cost.max(1.0) as u64);
        }
    }
    (steps, per_pixel)
}

#[cfg(test)]
#[path = "svg_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "svg_names_files_tests.rs"]
mod svg_names_files_tests;

#[cfg(test)]
#[path = "svg_hostile_images_tests.rs"]
mod svg_hostile_images_tests;

#[cfg(test)]
#[path = "svg_xml_nesting_tests.rs"]
mod svg_xml_nesting_tests;
