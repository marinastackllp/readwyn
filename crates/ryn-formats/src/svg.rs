//! The window draws an SVG image with resvg. The work and the memory of a drawing do not follow
//! from the length of the file: a filter runs for each pixel of its region, and each nested group
//! can draw into a layer of its own.

use std::io::Read;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::comic::image_size;

/// `SMOOTH_SVG_SCALE_FACTOR` of GPUI.
pub const SVG_SCALE: f32 = 2.0;

/// After the decompression of an SVGZ file.
pub const MAX_SVG_BYTES: u64 = 8 * 1024 * 1024;

/// Groups, shapes, images, and the characters of texts.
pub const MAX_SVG_NODES: u64 = 200_000;

/// Elements, texts, and comments of the XML document.
pub const MAX_SVG_XML_NODES: u32 = 1_000_000;

/// The XML parser, the conversion of usvg, and the renderer recurse into nested elements, so a
/// deeper image would overflow the stack.
pub const MAX_SVG_DEPTH: usize = 256;

/// The levels of entities inside entities that the XML parser of usvg (roxmltree 0.20) reads. It
/// refuses a deeper one.
const XML_ENTITY_LEVELS: usize = 10;

/// In pixels times the operations for each pixel. 2^30 is about 280 passes over a page of 1,600 x
/// 2,400 pixels, and about one second of drawing.
pub const MAX_SVG_WORK: u64 = 1 << 30;

/// The nested layers and the images of the filter steps that a drawing holds at one time.
pub const MAX_SVG_LAYER_BYTES: u64 = 256 * 1024 * 1024;

/// For [`svg_to_png`]. A cover of 1,600 x 2,400 pixels fits, more than the screen of an e-reader
/// shows. A larger drawing is made smaller.
pub const MAX_SVG_COVER_PIXELS: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SvgPicture {
    pub png: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SvgRefusal {
    NotSvg,
    TooLarge {
        width: u32,
        height: u32,
    },
    TooComplex,
    /// The renderer of the window would read the file, also `/dev/zero`, which never ends. A
    /// `data:` URL is inside the image.
    NamesFiles,
}

pub fn check_svg(bytes: &[u8], max_pixels: u64) -> Result<(u32, u32), SvgRefusal> {
    let text = svg_text(bytes)?;
    let nested_refused = Arc::new(AtomicBool::new(false));
    let refused = nested_refused.clone();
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
            resolve_string: Box::new(move |_, _| {
                named.store(true, Ordering::Relaxed);
                None
            }),
        },
        ..usvg::Options::default()
    };
    // The text is decompressed already: a second layer of gzip stays text.
    let text = std::str::from_utf8(&text).map_err(|_| SvgRefusal::NotSvg)?;
    // Before the parse: the XML parser of usvg recurses into nested elements.
    if xml_nesting(text.as_bytes()) > MAX_SVG_DEPTH {
        return Err(SvgRefusal::TooComplex);
    }
    let xml =
        usvg::roxmltree::Document::parse_with_options(text, xml_options()).map_err(
            |e| match e {
                usvg::roxmltree::Error::NodesLimitReached => SvgRefusal::TooComplex,
                _ => SvgRefusal::NotSvg,
            },
        )?;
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
        // The renderer clips each layer to this box: the canvas, and twice its size on each side.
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

/// A formula of MathJax gives its units (1000 to the em) as pixels: its file is thousands of pixels
/// wide, but the book shows it a few ems wide.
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
    // `fit` has a margin for rounding.
    let scale = f64::from(SVG_SCALE);
    let (old_width, old_height) = (width / scale, height / scale);
    let fit = (max_pixels as f64 / (width * height)).sqrt() * 0.99;
    let new_width = (old_width * fit).max(1.0);
    let new_height = (old_height * fit).max(1.0);
    let mut cut: Vec<std::ops::Range<usize>> = root
        .attributes()
        .filter(|a| a.namespace().is_none() && matches!(a.name(), "width" | "height"))
        .map(|a| a.range())
        .collect();
    cut.sort_by_key(|range| range.start);
    let has_view_box = root.attributes().any(|a| a.name() == "viewBox");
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

/// The options of usvg, with a limit of nodes.
fn xml_options() -> usvg::roxmltree::ParsingOptions {
    usvg::roxmltree::ParsingOptions {
        allow_dtd: true,
        nodes_limit: MAX_SVG_XML_NODES,
    }
}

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

/// The deepest recursion of roxmltree, or more. The parser calls itself for each start tag, and
/// reads the value of an entity as XML with the same recursion.
/// The scan must read comments, CDATA sections, instructions, the document type, and quoted values
/// as the parser does.
fn xml_nesting(text: &[u8]) -> usize {
    let (deepest, entity) = tag_nesting(text, true);
    deepest.saturating_add(XML_ENTITY_LEVELS.saturating_mul(entity))
}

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

fn after(text: &[u8], from: usize, needle: &[u8]) -> usize {
    text.get(from..)
        .and_then(|rest| rest.windows(needle.len()).position(|w| w == needle))
        .map_or(text.len(), |found| from + found + needle.len())
}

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

/// As the parser reads it: a declaration of the internal subset that is no entity ends at its first
/// `>`, without quotes.
fn doctype_end(text: &[u8], from: usize) -> (usize, usize) {
    let mut at = from;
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
        value as u32
    } else {
        0
    }
}

#[derive(Debug, Clone, Copy)]
struct Box2 {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

impl Box2 {
    fn pixels_in(self, clip: Box2) -> u64 {
        let width = self.right.min(clip.right) - self.left.max(clip.left);
        let height = self.bottom.min(clip.bottom) - self.top.max(clip.top);
        if width.is_nan() || height.is_nan() || width <= 0.0 || height <= 0.0 {
            return 0;
        }
        let pixels = f64::from(width * SVG_SCALE).ceil() * f64::from(height * SVG_SCALE).ceil();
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

    /// `layers` is the bytes of the layers that the groups around it hold while it draws.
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
            let masks = u64::from(group.mask().is_some()) + u64::from(group.clip_path().is_some());
            let (scale_x, scale_y) = group.abs_transform().get_scale();
            let scale = scale_x.abs().max(scale_y.abs()) * SVG_SCALE;
            let (steps, per_pixel) = filter_cost(group.filters(), scale, layer, self.max_box);
            let held = layers.saturating_add(bytes.saturating_mul(masks.saturating_add(steps)));
            if held > MAX_SVG_LAYER_BYTES {
                return Err(SvgRefusal::TooComplex);
            }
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
