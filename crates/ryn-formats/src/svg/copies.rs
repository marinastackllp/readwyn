//! usvg converts the content of a pattern, a mask, a clip path, a marker, or a `use` again for
//! each reference to it, with no limit on the copies and on the depth of the references. This walk
//! takes the same steps as its conversion, but only counts the copies.

use std::collections::HashMap;
use std::rc::Rc;

use usvg::roxmltree::{Document, Node, NodeId};

use super::nodes::{
    Lines, SVG, XLINK, attribute, element, is_text_part, placed, read_children, text_bytes,
    vertices,
};
use super::{MAX_SVG_BYTES, MAX_SVG_DEPTH, MAX_SVG_NODES, MAX_SVG_XML_NODES, SvgRefusal};

/// The attributes and the characters of all copies.
const MAX_COPIED_BYTES: u64 = 16 * MAX_SVG_BYTES;

/// Besides the text of its value.
const ATTRIBUTE_BYTES: u64 = 32;

/// A list that each shape or text inherits costs nothing up to this length. The bytes for each
/// character above it: a font family of one letter is a string of its own.
const SHORT_LIST: usize = 64;
const FONTS_BYTES: u64 = 32;
const DASHES_BYTES: u64 = 16;

/// For each byte of the path of a `textPath`.
const FLOW_BYTES: u64 = 4;

/// The spans, their layout, and their outlines each hold the paints of a text.
const TEXT_PAINTS: u64 = 3;

/// In nested elements. usvg takes up to two times the stack for a pattern or a marker with a shape
/// that it takes for two nested groups.
const REFERENCE_DEPTH: usize = 3;

/// After the first five, a property that an element inherits only with the value `inherit`.
const PROPERTIES: [&str; 10] = [
    "fill",
    "stroke",
    "marker-start",
    "marker-mid",
    "marker-end",
    "clip-path",
    "mask",
    "filter",
    "display",
    "text-decoration",
];
const MARKERS: std::ops::Range<usize> = 2..5;
const MARKER_MID: usize = 3;
const INHERITED: usize = 5;
const CLIP_PATH: usize = 5;
const MASK: usize = 6;
const FILTER: usize = 7;
const DISPLAY: usize = 8;
const DECORATION: usize = 9;

/// A value, and if it is `!important`.
type Value<'a> = (&'a str, bool);

struct Declared<'a> {
    values: Vec<(usize, Value<'a>, Source)>,
    bytes: u64,
    long: Long,
}

/// The characters above [`SHORT_LIST`] in the values that the content inherits.
#[derive(Clone, Copy, Default)]
struct Long {
    fonts: u64,
    others: u64,
}

impl Long {
    fn add(&mut self, name: &str, value: &str) {
        let long = value.len().saturating_sub(SHORT_LIST) as u64;
        if name.starts_with("font") {
            self.fonts += long;
        } else if ["fill", "stroke", "marker"]
            .iter()
            .any(|start| name.starts_with(start))
        {
            self.others += long;
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Source {
    Attribute,
    Css,
}

#[derive(Debug, Default)]
pub(super) struct Copied {
    elements: u64,
    bytes: u64,
    /// Before its conversion, usvg copies the target of each `use`, also of one that it does not
    /// draw.
    read_elements: u64,
    read_bytes: u64,
}

impl Copied {
    fn add(&mut self, elements: u64, bytes: u64) -> Result<(), SvgRefusal> {
        self.elements = self.elements.saturating_add(elements);
        self.bytes = self.bytes.saturating_add(bytes);
        if self.elements > MAX_SVG_NODES || self.bytes > MAX_COPIED_BYTES {
            return Err(SvgRefusal::TooComplex);
        }
        Ok(())
    }

    fn add_read(&mut self, elements: u64, bytes: u64) -> Result<(), SvgRefusal> {
        self.read_elements = self.read_elements.saturating_add(elements);
        self.read_bytes = self.read_bytes.saturating_add(bytes);
        if self.read_elements > u64::from(MAX_SVG_XML_NODES) || self.read_bytes > MAX_COPIED_BYTES {
            return Err(SvgRefusal::TooComplex);
        }
        Ok(())
    }

    pub(super) fn add_all(&mut self, other: &Copied) -> Result<(), SvgRefusal> {
        self.add(other.elements, other.bytes)?;
        self.add_read(other.read_elements, other.read_bytes)
    }
}

pub(super) fn copied(xml: &Document<'_>) -> Result<Copied, SvgRefusal> {
    let mut walk = Walk::new(xml);
    walk.read()?;
    walk.wait(Copy {
        node: xml.root_element(),
        role: Role::Drawn,
        style: Rc::default(),
        depth: 1,
        times: 1,
    })?;
    while let Some(copy) = walk.waiting.pop() {
        if copy.depth > MAX_SVG_DEPTH {
            return Err(SvgRefusal::TooComplex);
        }
        match copy.role {
            Role::Drawn | Role::Used => walk.drawn(&copy)?,
            Role::Content => walk.content(&copy)?,
            Role::Text => walk.text(&copy)?,
            Role::Characters => walk.characters(&copy)?,
        }
    }
    Ok(walk.copied)
}

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Drawn,
    /// The target of a `use`: only there, a `symbol` is drawn.
    Used,
    /// The target of a paint, a marker, a clip path, a mask, or a filter.
    Content,
    Text,
    /// The target of a `tref`: only its characters count.
    Characters,
}

struct Copy<'a, 'i> {
    node: Node<'a, 'i>,
    role: Role,
    /// Of the parent.
    style: Rc<Style<'a>>,
    depth: usize,
    times: u64,
}

#[derive(Clone, Default)]
struct Style<'a> {
    values: [Option<Value<'a>>; PROPERTIES.len()],
    links: [Option<Link>; INHERITED],
    /// The paints of the underline, the overline, and the line through a text.
    decorations: [[Option<Link>; 2]; DECORATIONS.len()],
    decorated: [bool; DECORATIONS.len()],
    context: Option<Rc<Context>>,
    long: Long,
    placed: u64,
    /// The bytes of the path of a `textPath`.
    flow: u64,
    /// usvg removes a reference to the element whose content holds it.
    owner: Option<NodeId>,
    /// usvg draws no marker inside itself.
    markers: Vec<NodeId>,
    /// The content of a clip path has no paint, marker, mask, or filter.
    clips: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Link {
    To(NodeId),
    /// `context-fill` or `context-stroke`.
    Context(usize),
}

/// The fill and the stroke of the shape with the marker, or of the `use`.
struct Context {
    paints: [Option<(NodeId, Option<Rc<Context>>)>; 2],
}

const DECORATIONS: [&str; 3] = ["underline", "overline", "line-through"];

struct Walk<'a, 'i> {
    xml: &'a Document<'i>,
    sheet: simplecss::StyleSheet<'a>,
    /// If two elements have the same ID, `use` and `tref` take the first one, and the other
    /// references the last one that usvg reads.
    first: HashMap<&'a str, NodeId>,
    last: HashMap<&'a str, NodeId>,
    declared: HashMap<NodeId, Rc<Declared<'a>>>,
    vertices: HashMap<NodeId, u64>,
    lines: HashMap<NodeId, u64>,
    used: HashMap<NodeId, Option<NodeId>>,
    places: HashMap<NodeId, Style<'a>>,
    waiting: Vec<Copy<'a, 'i>>,
    steps: u32,
    copied: Copied,
}

impl<'a, 'i> Walk<'a, 'i> {
    fn new(xml: &'a Document<'i>) -> Self {
        let mut sheet = simplecss::StyleSheet::new();
        for node in xml.descendants().filter(|n| n.has_tag_name("style")) {
            if node.attribute("type").is_none_or(|kind| kind == "text/css")
                && let Some(text) = node.text()
            {
                sheet.parse_more(text);
            }
        }
        let mut first = HashMap::new();
        for node in xml.descendants() {
            if let Some(id) = node.attribute("id") {
                first.entry(id).or_insert(node.id());
            }
        }
        let mut last = HashMap::new();
        let mut waiting = vec![(xml.root_element(), false)];
        while let Some((node, in_text)) = waiting.pop() {
            let Some(tag) = element(node) else { continue };
            if let Some(id) = attribute(node, "id") {
                last.insert(id, node.id());
            }
            if tag == if in_text { "tref" } else { "use" } {
                continue;
            }
            let first_waiting = waiting.len();
            let text = in_text || tag == "text";
            waiting.extend(read_children(node, tag, in_text).map(|child| (child, text)));
            waiting[first_waiting..].reverse();
        }
        Self {
            xml,
            sheet,
            first,
            last,
            declared: HashMap::new(),
            vertices: HashMap::new(),
            lines: HashMap::new(),
            used: HashMap::new(),
            places: HashMap::new(),
            waiting: Vec::new(),
            steps: 0,
            copied: Copied::default(),
        }
    }

    fn read(&mut self) -> Result<(), SvgRefusal> {
        let mut linked_texts = HashMap::new();
        let mut waiting = vec![(self.xml.root_element(), false, 1)];
        while let Some((node, in_text, depth)) = waiting.pop() {
            if depth > MAX_SVG_DEPTH {
                return Err(SvgRefusal::TooComplex);
            }
            let Some(tag) = element(node) else {
                self.copied
                    .add_read(1, node.text().map_or(0, |text| text.len() as u64))?;
                continue;
            };
            let bytes = self.declared(node).bytes;
            self.copied.add_read(1, bytes)?;
            match tag {
                "use" if !in_text => {
                    waiting.extend(self.used(node).map(|link| (link, false, depth + 1)));
                }
                "tref" if in_text => {
                    if let Some(link) = self.copy_of(node) {
                        let text = linked_texts.entry(link.id());
                        self.copied
                            .add_read(1, *text.or_insert_with(|| text_bytes(link)))?;
                    }
                }
                _ => {
                    let text = in_text || tag == "text";
                    let children = read_children(node, tag, in_text);
                    waiting.extend(children.map(|child| (child, text, depth + 1)));
                }
            }
        }
        Ok(())
    }

    fn wait(&mut self, copy: Copy<'a, 'i>) -> Result<(), SvgRefusal> {
        self.steps += 1;
        if self.steps > MAX_SVG_XML_NODES {
            return Err(SvgRefusal::TooComplex);
        }
        self.waiting.push(copy);
        Ok(())
    }

    fn wait_for_children(
        &mut self,
        node: Node<'a, 'i>,
        role: Role,
        style: &Rc<Style<'a>>,
        copy: &Copy<'a, 'i>,
    ) -> Result<(), SvgRefusal> {
        for child in node.children() {
            self.wait(Copy {
                node: child,
                role,
                style: style.clone(),
                depth: copy.depth + 1,
                times: copy.times,
            })?;
        }
        Ok(())
    }

    fn drawn(&mut self, copy: &Copy<'a, 'i>) -> Result<(), SvgRefusal> {
        let Some(tag) = element(copy.node) else {
            return Ok(());
        };
        let container = matches!(tag, "a" | "g" | "svg" | "switch")
            || (tag == "symbol" && copy.role == Role::Used);
        let shape = matches!(
            tag,
            "circle" | "ellipse" | "line" | "path" | "polygon" | "polyline" | "rect"
        );
        if !(container || shape || matches!(tag, "image" | "text" | "use")) {
            return Ok(());
        }
        let style = self.copy_element(copy, tag)?;
        if style.value(DISPLAY) == Some("none") {
            return Ok(());
        }
        // usvg converts the clip path, the mask, and the filter of a nested `svg` two times.
        let groups = if tag == "svg" { 2 } else { 1 };
        self.group(copy, &style, groups)?;
        if container {
            return self.wait_for_children(copy.node, Role::Drawn, &style, copy);
        }
        if !matches!(tag, "image" | "text") {
            let long = copy.times.saturating_mul(style.long.others);
            self.copied.add(0, long.saturating_mul(DASHES_BYTES))?;
        }
        match tag {
            "use" => {
                self.paints(copy, &style, 1)?;
                let style = in_context(&style);
                if let Some(node) = self.used(copy.node) {
                    self.wait(Copy {
                        node,
                        role: Role::Used,
                        style,
                        depth: copy.depth + 1,
                        times: copy.times,
                    })?;
                }
            }
            "image" => {}
            "text" => {
                let work = self.lines(copy.node);
                self.copied.add(0, copy.times.saturating_mul(work))?;
                self.wait_for_children(copy.node, Role::Text, &style, copy)?;
            }
            _ => {
                self.paints(copy, &style, 1)?;
                if style.clips || style.links[MARKERS].iter().all(Option::is_none) {
                    return Ok(());
                }
                let marked = in_context(&style);
                for i in MARKERS {
                    let Some(Link::To(marker)) = style.links[i] else {
                        continue;
                    };
                    let times = if i == MARKER_MID {
                        let vertices = || vertices(copy.node, tag);
                        *self.vertices.entry(copy.node.id()).or_insert_with(vertices)
                    } else {
                        1
                    };
                    self.reference(copy, &marked, Some(marker), &["marker"], times)?;
                }
            }
        }
        Ok(())
    }

    fn text(&mut self, copy: &Copy<'a, 'i>) -> Result<(), SvgRefusal> {
        if let Some(text) = copy.node.text().filter(|_| copy.node.is_text()) {
            self.count_text(text, copy.times)?;
            return self.spans(copy, &copy.style, text.len() as u64);
        }
        let Some(tag) = element(copy.node).filter(|tag| is_text_part(tag)) else {
            return Ok(());
        };
        let style = self.copy_element(copy, tag)?;
        if tag != "tref" {
            return self.wait_for_children(copy.node, Role::Text, &style, copy);
        }
        self.spans(copy, &style, u64::MAX)?;
        match self.copy_of(copy.node) {
            Some(node) => self.wait_for_children(node, Role::Characters, &style, copy),
            None => Ok(()),
        }
    }

    fn copy_element(
        &mut self,
        copy: &Copy<'a, 'i>,
        tag: &str,
    ) -> Result<Rc<Style<'a>>, SvgRefusal> {
        let declared = self.declared(copy.node);
        self.copied
            .add(copy.times, copy.times.saturating_mul(declared.bytes))?;
        Ok(Rc::new(self.style(&copy.style, copy.node, tag, &declared)))
    }

    fn characters(&mut self, copy: &Copy<'a, 'i>) -> Result<(), SvgRefusal> {
        match copy.node.text().filter(|_| copy.node.is_text()) {
            Some(text) => self.count_text(text, copy.times),
            None => self.wait_for_children(copy.node, Role::Characters, &copy.style, copy),
        }
    }

    fn count_text(&mut self, text: &str, times: u64) -> Result<(), SvgRefusal> {
        let letters: usize = text.split_whitespace().map(|word| word.len() + 1).sum();
        self.copied.add(
            times.saturating_mul(letters as u64),
            times.saturating_mul(text.len() as u64),
        )
    }

    fn lines(&mut self, text: Node<'a, 'i>) -> u64 {
        if let Some(work) = self.lines.get(&text.id()) {
            return *work;
        }
        let mut lines = Lines::default();
        lines.read(text, "text", &|tref| {
            self.copy_of(tref).map_or(0, text_bytes)
        });
        self.lines.insert(text.id(), lines.work());
        lines.work()
    }

    /// The copies of the style of a text: one for each line that starts in it.
    fn spans(
        &mut self,
        copy: &Copy<'a, 'i>,
        style: &Rc<Style<'a>>,
        letters: u64,
    ) -> Result<(), SvgRefusal> {
        let times = (style.placed.min(letters) + 1) * TEXT_PAINTS;
        let bytes = (style.long.fonts.saturating_mul(FONTS_BYTES))
            .saturating_add(style.long.others.saturating_mul(DASHES_BYTES))
            .saturating_add(style.flow.saturating_mul(FLOW_BYTES));
        let copies = copy.times.saturating_mul(times);
        self.copied.add(0, copies.saturating_mul(bytes))?;
        self.paints(copy, style, times)?;
        for (links, decorated) in style.decorations.iter().zip(style.decorated) {
            if decorated {
                self.links(copy, style, links, times)?;
            }
        }
        Ok(())
    }

    fn paints(
        &mut self,
        copy: &Copy<'a, 'i>,
        style: &Rc<Style<'a>>,
        times: u64,
    ) -> Result<(), SvgRefusal> {
        self.links(copy, style, &style.links[..MARKERS.start], times)
    }

    fn links(
        &mut self,
        copy: &Copy<'a, 'i>,
        style: &Rc<Style<'a>>,
        links: &[Option<Link>],
        times: u64,
    ) -> Result<(), SvgRefusal> {
        if style.clips {
            return Ok(());
        }
        for link in links.iter().flatten() {
            let Some((node, context)) = style.paint(*link) else {
                continue;
            };
            if let Link::To(_) = link {
                self.reference(copy, style, Some(node), PAINTS, times)?;
            } else {
                let mut outer = Style::clone(style);
                outer.context = context;
                self.reference(copy, &Rc::new(outer), Some(node), PAINTS, times)?;
            }
        }
        Ok(())
    }

    fn group(
        &mut self,
        copy: &Copy<'a, 'i>,
        style: &Rc<Style<'a>>,
        times: u64,
    ) -> Result<(), SvgRefusal> {
        self.group_link(copy, style, CLIP_PATH, &["clipPath"], times)?;
        if !style.clips {
            self.group_link(copy, style, MASK, &["mask"], times)?;
            self.group_link(copy, style, FILTER, &["filter"], times)?;
        }
        Ok(())
    }

    fn group_link(
        &mut self,
        copy: &Copy<'a, 'i>,
        style: &Rc<Style<'a>>,
        property: usize,
        tags: &[&str],
        times: u64,
    ) -> Result<(), SvgRefusal> {
        let Some(value) = style.value(property) else {
            return Ok(());
        };
        if property != FILTER {
            let id = svgtypes::FuncIRI::from_str(value).ok().map(|link| link.0);
            return self.owned_link(copy, style, id, tags, times);
        }
        for value in svgtypes::FilterValueListParser::from(value).map_while(Result::ok) {
            self.copied.add(copy.times.saturating_mul(times), 0)?;
            if let svgtypes::FilterValue::Url(id) = value {
                self.owned_link(copy, style, Some(id), tags, times)?;
            }
        }
        Ok(())
    }

    fn owned_link(
        &mut self,
        copy: &Copy<'a, 'i>,
        style: &Rc<Style<'a>>,
        id: Option<&str>,
        tags: &[&str],
        times: u64,
    ) -> Result<(), SvgRefusal> {
        let link = id.and_then(|id| self.last.get(id).copied());
        if link == style.owner {
            return Ok(());
        }
        self.reference(copy, style, link, tags, times)
    }

    fn reference(
        &mut self,
        copy: &Copy<'a, 'i>,
        style: &Rc<Style<'a>>,
        link: Option<NodeId>,
        tags: &[&str],
        times: u64,
    ) -> Result<(), SvgRefusal> {
        let Some(node) = link.and_then(|id| self.xml.get_node(id)) else {
            return Ok(());
        };
        if !element(node).is_some_and(|tag| tags.contains(&tag))
            || style.markers.contains(&node.id())
        {
            return Ok(());
        }
        self.wait(Copy {
            node,
            role: Role::Content,
            style: style.clone(),
            depth: copy.depth + REFERENCE_DEPTH,
            times: copy.times.saturating_mul(times),
        })
    }

    fn content(&mut self, copy: &Copy<'a, 'i>) -> Result<(), SvgRefusal> {
        let Some(tag) = element(copy.node) else {
            return Ok(());
        };
        let Some(node) = self.holder(copy.node, tag)? else {
            return Ok(());
        };
        if GRADIENTS.contains(&tag) {
            for stop in node.children().filter(Node::is_element) {
                let bytes = self.declared(stop).bytes;
                self.copied.add(0, copy.times.saturating_mul(bytes))?;
            }
            return Ok(());
        }
        let declared = self.declared(node);
        self.copied
            .add(copy.times, copy.times.saturating_mul(declared.bytes))?;
        let mut style = self.place(node);
        style.owner = Some(node.id());
        style.markers.clone_from(&copy.style.markers);
        style.context.clone_from(&copy.style.context);
        style.clips = copy.style.clips || tag == "clipPath";
        if tag == "marker" {
            style.markers.push(node.id());
        }
        let style = Rc::new(self.style(&style, node, tag, &declared));
        match tag {
            "clipPath" => self.group_link(copy, &style, CLIP_PATH, &["clipPath"], 1)?,
            "mask" => self.group_link(copy, &style, MASK, &["mask"], 1)?,
            "filter" => return self.filter(copy, node, &style),
            _ => {}
        }
        self.wait_for_children(node, Role::Drawn, &style, copy)
    }

    fn filter(
        &mut self,
        copy: &Copy<'a, 'i>,
        filter: Node<'a, 'i>,
        style: &Rc<Style<'a>>,
    ) -> Result<(), SvgRefusal> {
        for step in filter.descendants().skip(1).filter(Node::is_element) {
            let bytes = self.declared(step).bytes;
            self.copied
                .add(copy.times, copy.times.saturating_mul(bytes))?;
            if element(step) == Some("feImage")
                && let Some(node) = self.linked(step)
            {
                let mut place = self.place(node);
                place.markers.clone_from(&style.markers);
                place.context.clone_from(&style.context);
                self.wait(Copy {
                    node,
                    role: Role::Drawn,
                    style: Rc::new(place),
                    depth: copy.depth + 1,
                    times: copy.times,
                })?;
            }
        }
        Ok(())
    }

    /// A pattern, a gradient, or a filter takes its attributes, and its content if it has none,
    /// from the element of its `href`. usvg follows a circle of these links without an end.
    fn holder(&self, node: Node<'a, 'i>, tag: &str) -> Result<Option<Node<'a, 'i>>, SvgRefusal> {
        let family: &[&str] = match tag {
            "pattern" => &["pattern"],
            "filter" => &["filter"],
            "linearGradient" | "radialGradient" => GRADIENTS,
            _ => return Ok(Some(node)),
        };
        let mut holder = None;
        let mut at = node;
        for _ in 0..MAX_SVG_DEPTH {
            if holder.is_none() && at.children().any(|child| element(child).is_some()) {
                holder = Some(at);
            }
            match self.linked(at) {
                Some(next)
                    if next != at
                        && next != node
                        && element(next).is_some_and(|tag| family.contains(&tag)) =>
                {
                    at = next;
                }
                _ => return Ok(holder),
            }
        }
        Err(SvgRefusal::TooComplex)
    }

    fn linked(&self, node: Node<'a, 'i>) -> Option<Node<'a, 'i>> {
        let link = svgtypes::IRI::from_str(attribute(node, "href")?).ok()?;
        self.xml.get_node(*self.last.get(link.0)?)
    }

    fn copy_of(&self, node: Node<'a, 'i>) -> Option<Node<'a, 'i>> {
        let href = node
            .attribute((XLINK, "href"))
            .or_else(|| node.attribute("href"))?;
        let link = svgtypes::IRI::from_str(href).ok()?;
        self.xml.get_node(*self.first.get(link.0)?)
    }

    /// `None` for each `use` that usvg skips because its target uses it, or itself, again.
    fn used(&mut self, node: Node<'a, 'i>) -> Option<Node<'a, 'i>> {
        if let Some(used) = self.used.get(&node.id()) {
            return used.and_then(|used| self.xml.get_node(used));
        }
        let used = self.copy_of(node).filter(|link| {
            let inside = link.descendants().skip(1);
            let mut uses = inside.filter(|n| n.has_tag_name((SVG, "use")));
            *link != node
                && !uses.any(|again| {
                    let again = self.copy_of(again);
                    again == Some(node) || again == Some(*link)
                })
        });
        self.used.insert(node.id(), used.map(|used| used.id()));
        used
    }

    fn place(&mut self, node: Node<'a, 'i>) -> Style<'a> {
        if let Some(style) = self.places.get(&node.id()) {
            return style.clone();
        }
        let mut above: Vec<_> = node.ancestors().skip(1).filter(Node::is_element).collect();
        let mut style = Style::default();
        while let Some(node) = above.pop() {
            let declared = self.declared(node);
            style = self.style(&style, node, element(node).unwrap_or_default(), &declared);
        }
        self.places.insert(node.id(), style.clone());
        style
    }

    fn style(
        &self,
        parent: &Style<'a>,
        node: Node<'a, 'i>,
        tag: &str,
        declared: &Declared<'a>,
    ) -> Style<'a> {
        let mut own: [Option<Value<'a>>; PROPERTIES.len()] = [None; PROPERTIES.len()];
        for &(property, value, source) in &declared.values {
            // As usvg: an inherited value also brings its `!important`.
            let value = match value.0 {
                "inherit" => parent.values[property].unwrap_or_default(),
                _ => value,
            };
            let replaces = match own[property] {
                None => true,
                Some((_, important)) => source == Source::Css && !important,
            };
            if replaces {
                own[property] = Some(value);
            }
        }
        let mut style = parent.clone();
        for (property, value) in own.into_iter().enumerate() {
            if property >= INHERITED || value.is_some() {
                style.values[property] = value;
            }
            if let (Some((value, _)), Some(link)) = (value, style.links.get_mut(property)) {
                let id = if MARKERS.contains(&property) {
                    svgtypes::FuncIRI::from_str(value).ok().map(|link| link.0)
                } else {
                    match svgtypes::Paint::from_str(value) {
                        Ok(svgtypes::Paint::FuncIRI(id, _)) => Some(id),
                        Ok(svgtypes::Paint::ContextFill) => {
                            *link = Some(Link::Context(0));
                            continue;
                        }
                        Ok(svgtypes::Paint::ContextStroke) => {
                            *link = Some(Link::Context(1));
                            continue;
                        }
                        _ => None,
                    }
                };
                *link = id
                    .and_then(|id| self.last.get(id).copied())
                    .filter(|link| Some(*link) != style.owner)
                    .map(Link::To);
            }
        }
        let named = style.value(DECORATION).unwrap_or_default();
        for (i, name) in DECORATIONS.into_iter().enumerate() {
            let names = named.split(' ').any(|word| word == name);
            style.decorated[i] |= names;
            if names || tag == "text" {
                style.decorations[i] = [style.links[0], style.links[1]];
            }
        }
        style.long.fonts += declared.long.fonts;
        style.long.others += declared.long.others;
        if tag == "text" {
            style.placed = 0;
        }
        if tag == "text" || is_text_part(tag) {
            style.placed += placed(node);
        }
        if tag == "textPath" {
            let bytes = |path| {
                let data = ["d", "points"].map(|name| attribute(path, name));
                data.into_iter().flatten().map(|data| data.len() as u64)
            };
            style.flow = self.linked(node).map_or(0, |path| bytes(path).sum());
        }
        style
    }

    fn declared(&mut self, node: Node<'a, 'i>) -> Rc<Declared<'a>> {
        if let Some(declared) = self.declared.get(&node.id()) {
            return declared.clone();
        }
        let mut bytes = 0;
        let mut long = Long::default();
        for attribute in node.attributes() {
            bytes += ATTRIBUTE_BYTES + attribute.value().len() as u64;
            long.add(attribute.name(), attribute.value());
        }
        let mut values = Vec::new();
        for (property, name) in PROPERTIES.into_iter().enumerate() {
            if let Some(value) = attribute(node, name) {
                values.push((property, (value, false), Source::Attribute));
            }
        }
        let mut declare = |declaration: &simplecss::Declaration<'a>| {
            bytes += ATTRIBUTE_BYTES + declaration.value.len() as u64;
            long.add(declaration.name, declaration.value);
            for (property, name) in PROPERTIES.into_iter().enumerate() {
                if declaration.name == name
                    || (declaration.name == "marker" && MARKERS.contains(&property))
                {
                    let value = (declaration.value, declaration.important);
                    values.push((property, value, Source::Css));
                }
            }
        };
        for rule in &self.sheet.rules {
            if rule.selector.matches(&Selected(node)) {
                rule.declarations.iter().for_each(&mut declare);
            }
        }
        if let Some(style) = node.attribute("style") {
            for declaration in simplecss::DeclarationTokenizer::from(style) {
                declare(&declaration);
            }
        }
        let declared = Rc::new(Declared {
            values,
            bytes,
            long,
        });
        self.declared.insert(node.id(), declared.clone());
        declared
    }
}

impl<'a> Style<'a> {
    fn value(&self, property: usize) -> Option<&'a str> {
        self.values[property].map(|(value, _)| value)
    }

    fn paint(&self, link: Link) -> Option<(NodeId, Option<Rc<Context>>)> {
        match link {
            Link::To(node) => Some((node, self.context.clone())),
            Link::Context(paint) => self.context.as_ref()?.paints[paint].clone(),
        }
    }
}

fn in_context<'a>(style: &Rc<Style<'a>>) -> Rc<Style<'a>> {
    let paint = |i: usize| style.links[i].and_then(|link| style.paint(link));
    let mut inside = Style::clone(style);
    inside.context = Some(Rc::new(Context {
        paints: [paint(0), paint(1)],
    }));
    Rc::new(inside)
}

const GRADIENTS: &[&str] = &["linearGradient", "radialGradient"];
const PAINTS: &[&str] = &["linearGradient", "pattern", "radialGradient"];

struct Selected<'a, 'i>(Node<'a, 'i>);

impl simplecss::Element for Selected<'_, '_> {
    fn parent_element(&self) -> Option<Self> {
        self.0.parent_element().map(Selected)
    }

    fn prev_sibling_element(&self) -> Option<Self> {
        self.0.prev_sibling_element().map(Selected)
    }

    fn has_local_name(&self, name: &str) -> bool {
        self.0.tag_name().name() == name
    }

    fn attribute_matches(&self, name: &str, operator: simplecss::AttributeOperator<'_>) -> bool {
        self.0
            .attribute(name)
            .is_some_and(|value| operator.matches(value))
    }

    /// As usvg: it knows no other class.
    fn pseudo_class_matches(&self, class: simplecss::PseudoClass<'_>) -> bool {
        class == simplecss::PseudoClass::FirstChild && self.prev_sibling_element().is_none()
    }
}
