//! The navigation of a PDF: the outline (bookmarks), the link annotations of the pages,
//! and the destinations they point to.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};

use super::content::Matrix;
use super::document::{Document, Page};
use super::encoding::decode_text_string;
use super::object::{Dict, Object};

/// The most items of the outline (the bookmarks) of one document, over all levels. The
/// items after this limit are left out.
const MAX_OUTLINE_ITEMS: usize = 100_000;

/// The maximum number of annotations that the link reader of one document examines,
/// over all its pages. Pages can share one `Annots` array, so without a limit the links
/// grow as pages times annotations (docs/security.md). The PDF of the corpus with the
/// most annotations has about 1,700.
const MAX_ANNOTATIONS: usize = 500_000;

/// The maximum number of bytes of web addresses that the targets of one document hold
/// in total. Many links can name one long `URI` string (docs/security.md). The web
/// addresses of a real book take a few hundred KB at most.
const MAX_URI_BYTES: usize = 64 << 20;

/// The maximum number of kids and name pairs of the name tree of the destinations that
/// the reader examines. The walk reads each object at most once, and the limit is a
/// backstop: a tree of a million names is far above a real book (docs/security.md).
const MAX_NAME_TREE_STEPS: usize = 1_000_000;

/// The maximum length in bytes of the name of a destination. A longer name in the name
/// tree is skipped, and a link to a longer name has no target, so that many links that
/// share one long string do not each hash it (docs/security.md). The longest name of a
/// destination in the PDFs of the corpus has 174 bytes.
const MAX_NAME_BYTES: usize = 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct Destination {
    /// The index of the page, from 0.
    pub page: usize,
    /// The top of the view in page viewing space (points from the top), if the
    /// destination gives one.
    pub top: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LinkTarget {
    Internal(Destination),
    Uri(String),
}

/// A link annotation of a page, in page viewing space.
#[derive(Debug, Clone, PartialEq)]
pub struct PageLink {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub target: LinkTarget,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OutlineItem {
    pub title: String,
    pub destination: Option<Destination>,
    pub children: Vec<OutlineItem>,
}

/// Resolves destinations: page objects to page indexes, and named destinations.
pub struct Navigator<'d> {
    doc: &'d Document,
    /// Page object numbers to `(index, view matrix)`.
    pages: HashMap<u32, (usize, Matrix)>,
    /// The view matrix of each page index that `pages` holds, for a destination that
    /// names its page by number.
    by_index: Vec<Option<Matrix>>,
    names: HashMap<Vec<u8>, &'d Object>,
    /// The annotations that [`Navigator::links`] examined, over all pages.
    annotations: AtomicUsize,
    /// The bytes of the web addresses that [`Navigator::target`] gave, and of those it
    /// refused.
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
            uri_bytes: AtomicUsize::new(0),
        }
    }

    /// Resolves a destination: an explicit array, a name, a string, or a dictionary
    /// with `D`.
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
                let user_top = match kind {
                    b"XYZ" => number(3),
                    b"FitH" | b"FitBH" => number(2),
                    b"FitR" => number(5),
                    _ => None,
                };
                let top = user_top.map(|y| matrix.apply(number(2).unwrap_or(0.0), y).1);
                Some(Destination { page: index, top })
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

    /// The target of a link annotation or an outline entry: its `Dest`, or its `A`
    /// action (`GoTo` or `URI`).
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
            // A rectangle has four numbers. The length is checked first: annotations can
            // share one long array by reference (docs/security.md).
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
            let (ax, ay) = matrix.apply(r[0], r[1]);
            let (bx, by) = matrix.apply(r[2], r[3]);
            out.push(PageLink {
                x0: ax.min(bx),
                y0: ay.min(by),
                x1: ax.max(bx),
                y1: ay.max(by),
                target,
            });
        }
        out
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
    /// The objects that the walk read: nodes, `Kids` arrays, and `Names` arrays, by
    /// their address in the document after the references are resolved. An object that
    /// several nodes or several chains of references share is read once.
    seen: HashSet<*const Object>,
    /// The kids and the name pairs that the walk examined.
    steps: usize,
}

impl NameWalk {
    /// The object that `value` resolves to, if the walk did not read it yet.
    fn first_visit<'d>(&mut self, doc: &'d Document, value: &'d Object) -> Option<&'d Object> {
        let target = doc.resolve(value);
        self.seen
            .insert(std::ptr::from_ref(target))
            .then_some(target)
    }

    /// Counts one kid or one name pair: false when the budget is spent.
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
