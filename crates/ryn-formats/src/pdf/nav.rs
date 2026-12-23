use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};

use super::content::Matrix;
use super::document::{Document, Page};
use super::encoding::decode_text_string;
use super::object::{Dict, Object};

/// The outline items of one document, over all levels. The rest is left out.
const MAX_OUTLINE_ITEMS: usize = 100_000;

/// The annotations that one document examines, over all its pages: pages can share one `Annots`
/// array. The largest real count is about 1,700.
const MAX_ANNOTATIONS: usize = 500_000;

/// The quadrilaterals of all links of one document: many links can name one long `QuadPoints` array.
/// A link after the limit uses its `Rect`.
const MAX_QUADRILATERALS: usize = 500_000;

/// ISO 32000 ignores `QuadPoints` outside `Rect`, but a writer can round the two differently.
const QUADRILATERAL_MARGIN: f64 = 2.0;

/// The bytes of all web addresses of one document: many links can name one long `URI` string.
const MAX_URI_BYTES: usize = 64 << 20;

/// The kids and name pairs that the walk of the destination names examines: a backstop, far above a
/// real book.
const MAX_NAME_TREE_STEPS: usize = 1_000_000;

/// The bytes of a destination name: many links can share one long name, and each hashes it. The
/// longest real name has 174 bytes.
const MAX_NAME_BYTES: usize = 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct Destination {
    pub page: usize,
    /// In points from the left side and the top of the page.
    pub left: Option<f64>,
    pub top: Option<f64>,
    /// Only a destination that is a rectangle has it.
    pub lower_right: Option<(f64, f64)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LinkTarget {
    Internal(Destination),
    Uri(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Area {
    pub(super) fn turned(self, turn: impl Fn(f64, f64) -> (f64, f64)) -> Area {
        let (ax, ay) = turn(self.x0, self.y0);
        let (bx, by) = turn(self.x1, self.y1);
        Area {
            x0: ax.min(bx),
            y0: ay.min(by),
            x1: ax.max(bx),
            y1: ay.max(by),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PageLink {
    pub areas: Vec<Area>,
    pub target: LinkTarget,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OutlineItem {
    pub title: String,
    pub destination: Option<Destination>,
    pub children: Vec<OutlineItem>,
}

pub struct Navigator<'d> {
    doc: &'d Document,
    pages: HashMap<u32, (usize, Matrix)>,
    by_index: Vec<Option<Matrix>>,
    names: HashMap<Vec<u8>, &'d Object>,
    annotations: AtomicUsize,
    quadrilaterals: AtomicUsize,
    uri_bytes: AtomicUsize,
}

fn view(page: &Page<'_>) -> Matrix {
    let [x0, y0, x1, y1] = page.area.unwrap_or([0.0, 0.0, 612.0, 792.0]);
    match page.rotate {
        90 => Matrix([0.0, 1.0, 1.0, 0.0, -y0, -x0]),
        180 => Matrix([-1.0, 0.0, 0.0, 1.0, x1, -y0]),
        270 => Matrix([0.0, -1.0, -1.0, 0.0, y1, x1]),
        _ => Matrix([1.0, 0.0, 0.0, -1.0, -x0, y1]),
    }
}

fn viewed_point(matrix: &Matrix, x: Option<f64>, y: Option<f64>) -> (Option<f64>, Option<f64>) {
    let (left, top) = matrix.apply(x.unwrap_or(0.0), y.unwrap_or(0.0));
    let sideways = matrix.0[0] == 0.0;
    let (from_x, from_y) = if sideways { (y, x) } else { (x, y) };
    (from_x.map(|_| left), from_y.map(|_| top))
}

fn viewed(matrix: &Matrix, [x0, y0, x1, y1]: [f64; 4]) -> Area {
    Area { x0, y0, x1, y1 }.turned(|x, y| matrix.apply(x, y))
}

impl<'d> Navigator<'d> {
    pub fn new(doc: &'d Document, pages: &[Page<'d>]) -> Navigator<'d> {
        let mut by_id = HashMap::new();
        let mut by_index = vec![None; pages.len()];
        for (index, page) in pages.iter().enumerate() {
            if let Some(id) = page.id
                && let Entry::Vacant(entry) = by_id.entry(id)
            {
                let matrix = view(page);
                entry.insert((index, matrix));
                by_index[index] = Some(matrix);
            }
        }
        let mut names = HashMap::new();
        if let Some(catalog) = doc.catalog() {
            if let Some(dests) = doc.get(catalog, b"Dests").and_then(Object::as_dict) {
                for (k, v) in &dests.0 {
                    names.insert(k.clone(), v);
                }
            }
            if let Some(tree) = doc
                .get(catalog, b"Names")
                .and_then(Object::as_dict)
                .and_then(|n| doc.get(n, b"Dests"))
            {
                let mut walk = NameWalk {
                    seen: HashSet::new(),
                    steps: 0,
                };
                collect_names(doc, tree, &mut names, &mut walk, 0);
            }
        }
        Navigator {
            doc,
            pages: by_id,
            by_index,
            names,
            annotations: AtomicUsize::new(0),
            quadrilaterals: AtomicUsize::new(0),
            uri_bytes: AtomicUsize::new(0),
        }
    }

    pub fn destination(&self, object: &Object) -> Option<Destination> {
        self.destination_depth(object, 0)
    }

    fn destination_depth(&self, object: &Object, depth: usize) -> Option<Destination> {
        if depth > 4 {
            return None;
        }
        match self.doc.resolve(object) {
            Object::Array(items) => {
                let page_ref = items.first()?;
                let (index, matrix) = match page_ref {
                    Object::Ref(id, _) => *self.pages.get(id)?,
                    // Some writers give the page index as a number.
                    Object::Int(n) => {
                        let n = usize::try_from(*n).ok()?;
                        (n, self.by_index.get(n).copied().flatten()?)
                    }
                    _ => return None,
                };
                let kind = items.get(1).and_then(Object::as_name).unwrap_or(b"Fit");
                let number = |i: usize| items.get(i).and_then(|o| self.doc.resolve(o).as_f64());
                let mut lower_right = None;
                let (left, top) = match kind {
                    b"XYZ" => viewed_point(&matrix, number(2), number(3)),
                    b"FitH" | b"FitBH" => viewed_point(&matrix, None, number(2)),
                    b"FitV" | b"FitBV" => viewed_point(&matrix, number(2), None),
                    b"FitR" => match [number(2), number(3), number(4), number(5)] {
                        [Some(x0), Some(y0), Some(x1), Some(y1)] => {
                            let area = viewed(&matrix, [x0, y0, x1, y1]);
                            lower_right = Some((area.x1, area.y1));
                            (Some(area.x0), Some(area.y0))
                        }
                        _ => (None, None),
                    },
                    _ => (None, None),
                };
                Some(Destination {
                    page: index,
                    left,
                    top,
                    lower_right,
                })
            }
            Object::Name(name) | Object::String(name) => {
                if name.len() > MAX_NAME_BYTES {
                    return None;
                }
                let target = self.names.get(name)?;
                self.destination_depth(target, depth + 1)
            }
            Object::Dict(dict) => self.destination_depth(dict.get(b"D")?, depth + 1),
            _ => None,
        }
    }

    pub fn target(&self, dict: &Dict) -> Option<LinkTarget> {
        if let Some(dest) = self.doc.get(dict, b"Dest") {
            return self.destination(dest).map(LinkTarget::Internal);
        }
        let action = self.doc.get(dict, b"A")?.as_dict()?;
        match self.doc.get(action, b"S").and_then(Object::as_name)? {
            b"GoTo" => self
                .destination(self.doc.get(action, b"D")?)
                .map(LinkTarget::Internal),
            b"URI" => {
                let uri = self.doc.get(action, b"URI")?.as_bytes()?;
                let before = self.uri_bytes.fetch_add(uri.len(), Ordering::Relaxed);
                if before.saturating_add(uri.len()) > MAX_URI_BYTES {
                    return None;
                }
                Some(LinkTarget::Uri(
                    String::from_utf8_lossy(uri).trim().to_owned(),
                ))
            }
            _ => None,
        }
    }

    pub fn links(&self, page: &Page<'_>) -> Vec<PageLink> {
        let matrix = view(page);
        let mut out = Vec::new();
        for annot in self
            .doc
            .get(page.dict, b"Annots")
            .and_then(Object::as_array)
            .unwrap_or_default()
        {
            if self.annotations.fetch_add(1, Ordering::Relaxed) >= MAX_ANNOTATIONS {
                break;
            }
            let Some(dict) = self.doc.resolve(annot).as_dict() else {
                continue;
            };
            if dict.get(b"Subtype").and_then(Object::as_name) != Some(b"Link") {
                continue;
            }
            // Check the length first: annotations can share one long array by reference.
            let Some(rect) = self
                .doc
                .get(dict, b"Rect")
                .and_then(Object::as_array)
                .filter(|rect| rect.len() == 4)
            else {
                continue;
            };
            let r: Vec<f64> = rect
                .iter()
                .filter_map(|o| self.doc.resolve(o).as_f64())
                .collect();
            if r.len() != 4 {
                continue;
            }
            let Some(target) = self.target(dict) else {
                continue;
            };
            let rect = viewed(&matrix, [r[0], r[1], r[2], r[3]]);
            let areas = self
                .quadrilaterals(dict, &matrix, rect)
                .unwrap_or_else(|| vec![rect]);
            out.push(PageLink { areas, target });
        }
        out
    }

    fn quadrilaterals(&self, dict: &Dict, matrix: &Matrix, rect: Area) -> Option<Vec<Area>> {
        let points = self
            .doc
            .get(dict, b"QuadPoints")
            .and_then(Object::as_array)
            .filter(|points| !points.is_empty() && points.len().is_multiple_of(8))?;
        let count = points.len() / 8;
        let before = self.quadrilaterals.fetch_add(count, Ordering::Relaxed);
        if before.saturating_add(count) > MAX_QUADRILATERALS {
            return None;
        }
        let area = |quadrilateral: &[Object]| {
            let mut bounds = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
            for point in quadrilateral.chunks_exact(2) {
                let x = self.doc.resolve(&point[0]).as_f64()?;
                let y = self.doc.resolve(&point[1]).as_f64()?;
                bounds = [
                    bounds[0].min(x),
                    bounds[1].min(y),
                    bounds[2].max(x),
                    bounds[3].max(y),
                ];
            }
            let area = viewed(matrix, bounds);
            let inside = area.x0 >= rect.x0 - QUADRILATERAL_MARGIN
                && area.y0 >= rect.y0 - QUADRILATERAL_MARGIN
                && area.x1 <= rect.x1 + QUADRILATERAL_MARGIN
                && area.y1 <= rect.y1 + QUADRILATERAL_MARGIN;
            inside.then_some(area)
        };
        points.chunks_exact(8).map(area).collect()
    }

    pub fn outline(&self) -> Vec<OutlineItem> {
        let Some(outlines) = self
            .doc
            .catalog()
            .and_then(|c| self.doc.get(c, b"Outlines"))
            .and_then(Object::as_dict)
        else {
            return Vec::new();
        };
        let mut seen = HashSet::new();
        let mut count = 0;
        self.items(outlines.get(b"First"), &mut seen, &mut count, 0)
    }

    fn items(
        &self,
        first: Option<&Object>,
        seen: &mut HashSet<u32>,
        count: &mut usize,
        depth: usize,
    ) -> Vec<OutlineItem> {
        let mut out = Vec::new();
        let mut next = first;
        while let Some(Object::Ref(id, _)) = next {
            if depth > 32 || !seen.insert(*id) || *count >= MAX_OUTLINE_ITEMS {
                break;
            }
            *count += 1;
            let Some(dict) = self.doc.object(*id).as_dict() else {
                break;
            };
            let title = self
                .doc
                .get(dict, b"Title")
                .and_then(Object::as_bytes)
                .map(decode_text_string)
                .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
                .unwrap_or_default();
            let destination = match self.target(dict) {
                Some(LinkTarget::Internal(d)) => Some(d),
                _ => None,
            };
            let children = self.items(dict.get(b"First"), seen, count, depth + 1);
            out.push(OutlineItem {
                title,
                destination,
                children,
            });
            next = dict.get(b"Next");
        }
        out
    }
}

struct NameWalk {
    seen: HashSet<*const Object>,
    steps: usize,
}

impl NameWalk {
    fn first_visit<'d>(&mut self, doc: &'d Document, value: &'d Object) -> Option<&'d Object> {
        let target = doc.resolve(value);
        self.seen
            .insert(std::ptr::from_ref(target))
            .then_some(target)
    }

    fn step(&mut self) -> bool {
        if self.steps >= MAX_NAME_TREE_STEPS {
            return false;
        }
        self.steps += 1;
        true
    }
}

fn collect_names<'d>(
    doc: &'d Document,
    node: &'d Object,
    out: &mut HashMap<Vec<u8>, &'d Object>,
    walk: &mut NameWalk,
    depth: usize,
) {
    if depth > 32 {
        return;
    }
    let Some(dict) = walk.first_visit(doc, node).and_then(Object::as_dict) else {
        return;
    };
    if let Some(names) = dict
        .get(b"Names")
        .and_then(|names| walk.first_visit(doc, names))
        .and_then(Object::as_array)
    {
        for pair in names.chunks(2) {
            if !walk.step() {
                return;
            }
            if let [key, value] = pair
                && let Some(key) = doc
                    .resolve(key)
                    .as_bytes()
                    .or_else(|| doc.resolve(key).as_name())
                && key.len() <= MAX_NAME_BYTES
                && !out.contains_key(key)
            {
                out.insert(key.to_vec(), value);
            }
        }
    }
    if let Some(kids) = dict
        .get(b"Kids")
        .and_then(|kids| walk.first_visit(doc, kids))
        .and_then(Object::as_array)
    {
        for kid in kids {
            if !walk.step() {
                return;
            }
            collect_names(doc, kid, out, walk, depth + 1);
        }
    }
}

#[cfg(test)]
#[path = "nav_tests.rs"]
mod tests;
