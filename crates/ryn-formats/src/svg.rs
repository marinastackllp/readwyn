//! The window draws an SVG image with resvg. The work and the memory of a drawing do not follow
//! from the length of the file: a filter runs for each pixel of its region, and each nested group
//! can draw into a layer of its own.

use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};

use ryn_parse::xml_nesting::xml_nesting;

use crate::comic::image_size;

mod copies;
mod dashes;
mod nodes;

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
    /// Only from [`svg_to_png`]: the system has no font for a text, so the PNG would lose it.
    NoFont,
}

type LoadFonts = fn() -> Arc<usvg::fontdb::Database>;

#[derive(Clone, Copy)]
struct Fonts {
    load: LoadFonts,
    /// The window does not draw a text whose fonts, and whose default font, are not installed.
    /// Many Linux systems name a default font that they do not have.
    any_face: bool,
}

/// The fonts with which GPUI draws the texts of an SVG image. The load reads each font file of the
/// system.
fn system_fonts() -> Arc<usvg::fontdb::Database> {
    static FONTS: LazyLock<Arc<usvg::fontdb::Database>> = LazyLock::new(|| {
        let mut fonts = usvg::fontdb::Database::new();
        fonts.load_system_fonts();
        Arc::new(fonts)
    });
    FONTS.clone()
}

fn font_resolver(fonts: Fonts) -> usvg::FontResolver<'static> {
    let select_font = usvg::FontResolver::default_font_selector();
    usvg::FontResolver {
        select_font: Box::new(move |font, database| {
            if database.is_empty() {
                *database = (fonts.load)();
            }
            select_font(font, database).or_else(|| {
                let upright = |face: &&usvg::fontdb::FaceInfo| {
                    let slanted = face.style != usvg::fontdb::Style::Normal;
                    (slanted, face.weight.0.abs_diff(font.weight()))
                };
                let faces = database.faces().filter(|_| fonts.any_face);
                faces.min_by_key(upright).map(|face| face.id)
            })
        }),
        select_fallback: usvg::FontResolver::default_fallback_selector(),
    }
}

pub fn check_svg(bytes: &[u8], max_pixels: u64) -> Result<(u32, u32), SvgRefusal> {
    let fonts = Fonts {
        load: system_fonts,
        any_face: false,
    };
    let (width, height) = check_svg_with(bytes, max_pixels, fonts)?;
    if width.max(height) > crate::raster::MAX_WINDOW_SIDE {
        return Err(SvgRefusal::TooLarge { width, height });
    }
    Ok((width, height))
}

fn check_svg_with(bytes: &[u8], max_pixels: u64, fonts: Fonts) -> Result<(u32, u32), SvgRefusal> {
    let text = svg_text(bytes)?;
    let nested_refused = Arc::new(AtomicBool::new(false));
    let refused = nested_refused.clone();
    let names_files = Arc::new(AtomicBool::new(false));
    let named = names_files.clone();
    let named_inside = names_files.clone();
    let nested = parking_lot::Mutex::new(copies::Copied::default());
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
                        match nested_svg(&data).and_then(|copied| nested.lock().add_all(&copied)) {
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
        font_resolver: font_resolver(fonts),
        ..usvg::Options::default()
    };
    // The text is decompressed already: a second layer of gzip stays text.
    let text = std::str::from_utf8(&text).map_err(|_| SvgRefusal::NotSvg)?;
    let (xml, _) = limited_xml(text)?;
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
    // The renderer clips each layer to this box: the canvas, and twice its size on each side.
    let max_box = Box2 {
        left: -2.0 * width,
        top: -2.0 * height,
        right: 3.0 * width,
        bottom: 3.0 * height,
    };
    let mut walk = Walk {
        max_box,
        max_pixels,
        nodes: 0,
        work: 0,
    };
    walk.group(
        tree.root(),
        Canvas {
            transform: usvg::Transform::from_scale(SVG_SCALE, SVG_SCALE),
            clip: max_box,
            layers: 0,
        },
    )?;
    Ok((saturating_u32(width.ceil()), saturating_u32(height.ceil())))
}

pub fn svg_to_png(bytes: &[u8]) -> Result<SvgPicture, SvgRefusal> {
    svg_to_png_with(bytes, system_fonts)
}

fn svg_to_png_with(bytes: &[u8], load: LoadFonts) -> Result<SvgPicture, SvgRefusal> {
    let fonts = Fonts {
        load,
        any_face: true,
    };
    check_svg_with(bytes, crate::MAX_COVER_PIXELS, fonts)?;
    let text = svg_text(bytes)?;
    let text = std::str::from_utf8(&text).map_err(|_| SvgRefusal::NotSvg)?;
    let xml = usvg::roxmltree::Document::parse_with_options(text, xml_options())
        .map_err(|_| SvgRefusal::NotSvg)?;
    let no_font = Arc::new(AtomicBool::new(false));
    let without_font = no_font.clone();
    let resolver = font_resolver(fonts);
    let options = usvg::Options {
        resources_dir: None,
        font_resolver: usvg::FontResolver {
            select_font: Box::new(move |font, database| {
                let found = (resolver.select_font)(font, database);
                if found.is_none() {
                    without_font.store(true, Ordering::Relaxed);
                }
                found
            }),
            select_fallback: resolver.select_fallback,
        },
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
    if no_font.load(Ordering::Relaxed) {
        return Err(SvgRefusal::NoFont);
    }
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
    let side = f64::from(crate::raster::MAX_WINDOW_SIDE) / width.max(height);
    let fit = (max_pixels as f64 / (width * height)).sqrt().min(side) * 0.99;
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

fn limited_xml(text: &str) -> Result<(usvg::roxmltree::Document<'_>, copies::Copied), SvgRefusal> {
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
    let copied = copies::copied(&xml)?;
    Ok((xml, copied))
}

fn nested_svg(data: &[u8]) -> Result<copies::Copied, SvgRefusal> {
    let text = std::str::from_utf8(data).map_err(|_| SvgRefusal::TooComplex)?;
    let (xml, copied) = limited_xml(text).map_err(|_| SvgRefusal::TooComplex)?;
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
    Ok(copied)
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

/// The XML declaration, a document type, and comments can come before the `svg` element.
const SVG_HEAD: usize = 64 * 1024;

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
    fn of(bounds: usvg::Rect, transform: usvg::Transform) -> Self {
        // `None` is a box past the range of `f32`: it counts as the whole canvas.
        bounds.transform(transform).map_or(
            Self {
                left: f32::MIN,
                top: f32::MIN,
                right: f32::MAX,
                bottom: f32::MAX,
            },
            |bounds| Self {
                left: bounds.left(),
                top: bounds.top(),
                right: bounds.right(),
                bottom: bounds.bottom(),
            },
        )
    }

    fn rows_in(self, clip: Box2) -> f32 {
        self.bottom.min(clip.bottom) - self.top.max(clip.top)
    }

    fn pixels_in(self, clip: Box2) -> u64 {
        let width = self.right.min(clip.right) - self.left.max(clip.left);
        let height = self.rows_in(clip);
        if width.is_nan() || height.is_nan() || width <= 0.0 || height <= 0.0 {
            return 0;
        }
        let pixels = f64::from(width).ceil() * f64::from(height).ceil();
        pixels as u64
    }
}

#[derive(Debug, Clone, Copy)]
struct Canvas {
    transform: usvg::Transform,
    clip: Box2,
    /// The bytes of the layers and of the patterns around the group, which stay while it draws.
    layers: u64,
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

    fn group(&mut self, group: &usvg::Group, canvas: Canvas) -> Result<(), SvgRefusal> {
        self.count(1)?;
        let mut canvas = Canvas {
            transform: canvas.transform.pre_concat(group.transform()),
            ..canvas
        };
        if group.should_isolate() {
            let layer = Box2::of(group.layer_bounding_box().to_rect(), canvas.transform);
            let pixels = layer.pixels_in(self.max_box);
            let bytes = pixels.saturating_mul(4);
            canvas.layers = canvas.layers.saturating_add(bytes);
            canvas.clip = self.max_box;
            let masks = u64::from(group.mask().is_some()) + u64::from(group.clip_path().is_some());
            let (scale_x, scale_y) = canvas.transform.get_scale();
            let scale = scale_x.abs().max(scale_y.abs());
            let (steps, per_pixel) = filter_cost(group.filters(), scale, layer, self.max_box);
            let steps = bytes.saturating_mul(masks.saturating_add(steps));
            if canvas.layers.saturating_add(steps) > MAX_SVG_LAYER_BYTES {
                return Err(SvgRefusal::TooComplex);
            }
            self.add_work(pixels.saturating_mul(per_pixel.saturating_add(2 + masks)))?;
        }
        for node in group.children() {
            match node {
                usvg::Node::Group(child) => {
                    self.group(child, canvas)?;
                    self.subroots(
                        node,
                        Canvas {
                            transform: canvas.transform.pre_concat(child.transform()),
                            clip: self.max_box,
                            ..canvas
                        },
                    )?;
                }
                usvg::Node::Path(path) => {
                    self.count(1)?;
                    let drawn = Box2::of(path.stroke_bounding_box(), canvas.transform);
                    let area = drawn.pixels_in(canvas.clip);
                    let paints = [
                        path.fill().map(usvg::Fill::paint),
                        path.stroke().map(usvg::Stroke::paint),
                    ];
                    for paint in paints.into_iter().flatten() {
                        self.add_work(area)?;
                        if let usvg::Paint::Pattern(pattern) = paint {
                            self.pattern(pattern, canvas)?;
                        }
                    }
                    if let Some(stroke) = path.stroke() {
                        let (scale_x, scale_y) = canvas.transform.get_scale();
                        let rows = f64::from(drawn.rows_in(canvas.clip).max(0.0));
                        let scale = scale_x.max(scale_y);
                        self.add_work(dashes::dash_work(path.data(), stroke, scale, rows))?;
                    }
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
                    let area =
                        Box2::of(image.bounding_box(), canvas.transform).pixels_in(canvas.clip);
                    self.add_work(area)?;
                    self.subroots(node, canvas)?;
                }
                usvg::Node::Text(_) => self.subroots(node, canvas)?,
            }
        }
        Ok(())
    }

    fn subroots(&mut self, node: &usvg::Node, canvas: Canvas) -> Result<(), SvgRefusal> {
        let mut result = Ok(());
        node.subroots(|root| {
            if result.is_ok() {
                result = self.group(root, canvas);
            }
        });
        result
    }

    /// The renderer draws the whole tile of a pattern again for each shape, also if the tile is
    /// larger than the canvas.
    fn pattern(&mut self, pattern: &usvg::Pattern, canvas: Canvas) -> Result<(), SvgRefusal> {
        let (scale_x, scale_y) = canvas.transform.pre_concat(pattern.transform()).get_scale();
        let tile = Box2 {
            left: 0.0,
            top: 0.0,
            right: pattern.rect().width() * scale_x,
            bottom: pattern.rect().height() * scale_y,
        };
        let pixels = tile.pixels_in(tile);
        let layers = canvas.layers.saturating_add(pixels.saturating_mul(4));
        if layers > MAX_SVG_LAYER_BYTES {
            return Err(SvgRefusal::TooComplex);
        }
        self.add_work(pixels)?;
        let tile = Canvas {
            transform: usvg::Transform::from_scale(scale_x, scale_y),
            clip: tile,
            layers,
        };
        self.group(pattern.root(), tile)
    }
}

fn filter_cost(
    filters: &[std::sync::Arc<usvg::filter::Filter>],
    scale: f32,
    layer: Box2,
    max_box: Box2,
) -> (u64, u64) {
    use usvg::filter::Kind;
    let side = |a: f32, b: f32| f64::from(b - a).max(1.0);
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
#[path = "svg_text_tests.rs"]
mod svg_text_tests;

#[cfg(test)]
#[path = "svg_xml_nesting_tests.rs"]
mod svg_xml_nesting_tests;
