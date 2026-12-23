use usvg::roxmltree::Node;

pub(super) const SVG: &str = "http://www.w3.org/2000/svg";
pub(super) const XLINK: &str = "http://www.w3.org/1999/xlink";
const XML: &str = "http://www.w3.org/XML/1998/namespace";

/// The elements that usvg reads. It skips the content of each other element, with its IDs.
const ELEMENTS: &[&str] = &[
    "a",
    "circle",
    "clipPath",
    "defs",
    "ellipse",
    "feBlend",
    "feColorMatrix",
    "feComponentTransfer",
    "feComposite",
    "feConvolveMatrix",
    "feDiffuseLighting",
    "feDisplacementMap",
    "feDistantLight",
    "feDropShadow",
    "feFlood",
    "feFuncA",
    "feFuncB",
    "feFuncG",
    "feFuncR",
    "feGaussianBlur",
    "feImage",
    "feMerge",
    "feMergeNode",
    "feMorphology",
    "feOffset",
    "fePointLight",
    "feSpecularLighting",
    "feSpotLight",
    "feTile",
    "feTurbulence",
    "filter",
    "g",
    "image",
    "line",
    "linearGradient",
    "marker",
    "mask",
    "path",
    "pattern",
    "polygon",
    "polyline",
    "radialGradient",
    "rect",
    "stop",
    "svg",
    "switch",
    "symbol",
    "text",
    "textPath",
    "tref",
    "tspan",
    "use",
];

pub(super) fn element<'a>(node: Node<'a, '_>) -> Option<&'a str> {
    let name = node.tag_name();
    let read = matches!(name.namespace(), None | Some(SVG)) && ELEMENTS.contains(&name.name());
    read.then_some(name.name())
}

pub(super) fn is_text_part(tag: &str) -> bool {
    matches!(tag, "a" | "textPath" | "tref" | "tspan")
}

pub(super) fn attribute<'a>(node: Node<'a, '_>, name: &str) -> Option<&'a str> {
    node.attributes()
        .find(|a| {
            a.name() == name && matches!(a.namespace(), None | Some(SVG) | Some(XLINK) | Some(XML))
        })
        .map(|a| a.value())
}

/// The vertices of a shape, or more.
pub(super) fn vertices(shape: Node<'_, '_>, tag: &str) -> u64 {
    match tag {
        "path" => attribute(shape, "d").map_or(0, path_vertices),
        "polygon" | "polyline" => attribute(shape, "points").map_or(0, |points| {
            svgtypes::PointsParser::from(points).count() as u64
        }),
        _ => {
            let radii = ["r", "rx", "ry"].into_iter();
            let curves = radii
                .filter_map(|name| attribute(shape, name)?.parse::<svgtypes::Length>().ok())
                .map(|radius| arc_curves(pixels(radius)))
                .max();
            curves.unwrap_or(0).saturating_mul(4).saturating_add(5)
        }
    }
}

fn path_vertices(data: &str) -> u64 {
    let mut vertices = 0u64;
    // No point of the path is farther from the origin.
    let mut reach = 0.0;
    for segment in svgtypes::PathParser::from(data).map_while(Result::ok) {
        use svgtypes::PathSegment as Segment;
        let (x, y) = match segment {
            Segment::MoveTo { x, y, .. }
            | Segment::LineTo { x, y, .. }
            | Segment::CurveTo { x, y, .. }
            | Segment::SmoothCurveTo { x, y, .. }
            | Segment::Quadratic { x, y, .. }
            | Segment::SmoothQuadratic { x, y, .. }
            | Segment::EllipticalArc { x, y, .. } => (x, y),
            Segment::HorizontalLineTo { x, .. } => (x, 0.0),
            Segment::VerticalLineTo { y, .. } => (0.0, y),
            // The next segment can begin with a vertex of its own.
            Segment::ClosePath { .. } => (0.0, 0.0),
        };
        reach += x.abs() + y.abs();
        let more = match segment {
            Segment::EllipticalArc { rx, ry, .. } => {
                let (small, large) = (rx.abs().min(ry.abs()), rx.abs().max(ry.abs()));
                if small <= 1e-5 {
                    1 // A line.
                } else {
                    // An arc grows if its radii are too small to reach its end.
                    arc_curves(large * (reach / small).max(1.0))
                }
            }
            _ => 1,
        };
        vertices = vertices.saturating_add(more);
    }
    vertices
}

/// The curves that usvg makes of an ellipse, or more: with the tolerance of 0.1, the sixth root of
/// about 11 times the radius.
fn arc_curves(radius: f64) -> u64 {
    (24.0 * radius.abs()).powf(1.0 / 6.0).max(4.0).ceil() as u64
}

/// Without the size of the font and of the canvas, a relative length counts as endless.
fn pixels(length: svgtypes::Length) -> f64 {
    use svgtypes::LengthUnit as Unit;
    match length.unit {
        Unit::Em | Unit::Ex | Unit::Percent => f64::INFINITY,
        Unit::None | Unit::Px => length.number,
        Unit::In | Unit::Cm | Unit::Mm | Unit::Pt | Unit::Pc => length.number * 96.0,
    }
}

/// The children that usvg reads. In a text, it reads only the parts of a text.
pub(super) fn read_children<'a, 'i>(
    node: Node<'a, 'i>,
    tag: &'a str,
    in_text: bool,
) -> impl DoubleEndedIterator<Item = Node<'a, 'i>> {
    let text = in_text || tag == "text";
    node.children().filter(move |child| match element(*child) {
        Some("textPath") if text => tag == "text",
        Some(part) => !text || is_text_part(part),
        None => text && child.is_text(),
    })
}

/// The characters of a text that have a position of their own: usvg starts a new line at each.
pub(super) fn placed(part: Node<'_, '_>) -> u64 {
    let numbers = |name| {
        let list = svgtypes::LengthListParser::from(attribute(part, name)?);
        Some(list.flatten().count() as u64)
    };
    ["x", "y"].into_iter().filter_map(numbers).sum()
}

pub(super) fn text_bytes(node: Node<'_, '_>) -> u64 {
    let texts = node.descendants().filter(Node::is_text);
    texts.filter_map(|n| n.text()).map(|t| t.len() as u64).sum()
}

/// usvg shapes the whole line again for each span in it, and searches the glyphs of the line for
/// each glyph that it replaces.
#[derive(Default)]
pub(super) struct Lines {
    letters: u64,
    spans: u64,
    starts: bool,
    ended: u64,
}

impl Lines {
    pub(super) fn work(&self) -> u64 {
        let shaped = self.letters.saturating_mul(self.spans).saturating_mul(16);
        let searched = if self.spans > 1 {
            self.letters.saturating_mul(self.letters) / 64
        } else {
            0
        };
        self.ended.saturating_add(shaped).saturating_add(searched)
    }

    /// `true` if the part has a letter. `linked` gives the text of a `tref`.
    pub(super) fn read<'a, 'i>(
        &mut self,
        part: Node<'a, 'i>,
        tag: &'a str,
        linked: &dyn Fn(Node<'a, 'i>) -> u64,
    ) -> bool {
        let before = self.starts;
        self.starts |= tag == "textPath" || placed(part) > 0;
        let mut has_letter = false;
        if tag == "tref" {
            has_letter |= self.span(linked(part), false);
        } else {
            for child in read_children(part, tag, true) {
                has_letter |= match element(child) {
                    Some(tag) => self.read(child, tag, linked),
                    None => {
                        let text = child.text().unwrap_or_default();
                        self.span(text.len() as u64, text.trim().is_empty())
                    }
                };
            }
        }
        if !has_letter {
            self.starts = before;
        } else if tag == "textPath" {
            self.starts = true;
        }
        has_letter
    }

    fn span(&mut self, letters: u64, blank: bool) -> bool {
        let has_letter = letters > 0 && !blank;
        if self.starts && has_letter {
            *self = Self {
                ended: self.work(),
                ..Self::default()
            };
        }
        self.letters += letters;
        self.spans += 1;
        has_letter
    }
}
