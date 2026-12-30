use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::ConvertError;
use crate::book::{
    Book, CLEANER_SHEET, Chapter, DIR, Resource, TEXT, cleaner_sheet, image_path, image_records,
    mobi_metadata, title_of,
};
use crate::epub_out::{GuideRef, Landmark, TocEntry, relative};
use crate::html::{self, Cleaner, Document, Element, Node};
use crate::indx::Index;
use crate::mobi::{NO_INDEX, Section};

pub const ANCHOR: &str = "ryn-fp";

/// A longer chapter is split before a block element.
const MAX_CHAPTER_TEXT: usize = if cfg!(test) { 12_000 } else { 120_000 };

/// With more parts, a chapter joins parts that follow one another. A crafted text can ask for more
/// files than a reader opens; the longest MOBI text splits into about 2,200 chapters.
pub(crate) const MAX_PARTS: usize = 10_000;

#[derive(Debug, Clone, PartialEq)]
pub struct NcxEntry {
    /// `None` for an entry without a place in the text: only its level counts.
    pub offset: Option<usize>,
    pub label: String,
    pub depth: u64,
    pub parent: Option<usize>,
}

/// In bytes. A longer label is cut: many entries can name one string of megabytes.
pub(crate) const MAX_TOC_LABEL: usize = 1024;

/// The bytes of the labels of a book before the cut goes to [`MIN_TOC_LABEL`]. A Bible with an
/// entry for each verse has about 1 MB.
pub(crate) const MAX_TOC_LABELS: usize = if cfg!(test) { 1 << 20 } else { 8 << 20 };

pub(crate) const MIN_TOC_LABEL: usize = 64;

#[derive(Debug, Default)]
pub(crate) struct TocLabels {
    used: usize,
}

impl TocLabels {
    pub(crate) fn label(&self, section: &Section, bytes: &[u8]) -> String {
        let cap = if self.used.saturating_add(MAX_TOC_LABEL) <= MAX_TOC_LABELS {
            MAX_TOC_LABEL
        } else {
            MIN_TOC_LABEL
        };
        let was_cut = bytes.len() > cap;
        let decoded = section.decode(bytes.get(..cap).unwrap_or(bytes));
        let decoded = if was_cut {
            decoded.trim_end_matches('\u{FFFD}')
        } else {
            decoded.as_str()
        };
        // A character of Windows-1252 can take 3 bytes of UTF-8: cut again.
        cut(decoded.trim(), cap).trim_end().to_owned()
    }

    pub(crate) fn keep(&mut self, label: &str) {
        self.used = self.used.saturating_add(label.len());
    }
}

pub fn read_ncx(section: &Section) -> Result<Vec<NcxEntry>, ConvertError> {
    let Some(mobi) = &section.header.mobi else {
        return Ok(Vec::new());
    };
    if mobi.ncx_index == NO_INDEX {
        return Ok(Vec::new());
    }
    let index = Index::read(section, mobi.ncx_index)?;
    Ok(ncx_entries(section, &index, |entry| {
        entry.tag(1).and_then(|o| usize::try_from(o).ok())
    }))
}

/// A repeat of a CNCX string at one offset is found before its label is cut: else the repeats use
/// up [`MAX_TOC_LABELS`], and the later ones get a shorter label that differs from the first.
pub(crate) fn ncx_entries(
    section: &Section,
    index: &Index<'_>,
    place: impl Fn(&crate::indx::Entry) -> Option<usize>,
) -> Vec<NcxEntry> {
    let mut out: Vec<NcxEntry> = Vec::new();
    let mut labels = TocLabels::default();
    let mut places: Vec<Option<usize>> = Vec::with_capacity(index.entries.len());
    let mut seen_strings: HashMap<(usize, Option<u64>), usize> = HashMap::new();
    let mut seen: HashMap<(usize, String), usize> = HashMap::new();
    for entry in &index.entries {
        if out.len() >= MAX_TOC_ENTRIES {
            break;
        }
        let parent = entry
            .tag(21)
            .and_then(|p| usize::try_from(p).ok())
            .and_then(|p| places.get(p).copied().flatten());
        let depth = entry.tag(4).unwrap_or(0);
        let Some(offset) = place(entry) else {
            places.push(Some(out.len()));
            out.push(NcxEntry {
                offset: None,
                label: String::new(),
                depth,
                parent,
            });
            continue;
        };
        let string = entry.tag(3);
        if let Some(&earlier) = seen_strings.get(&(offset, string)) {
            places.push(Some(earlier));
            continue;
        }
        let label = string
            .and_then(|o| index.cncx(o))
            .map(|b| labels.label(section, b))
            .unwrap_or_default();
        let key = (offset, label);
        if let Some(&earlier) = seen.get(&key) {
            seen_strings.insert((offset, string), earlier);
            places.push(Some(earlier));
            continue;
        }
        let (offset, label) = key;
        labels.keep(&label);
        seen_strings.insert((offset, string), out.len());
        seen.insert((offset, label.clone()), out.len());
        places.push(Some(out.len()));
        out.push(NcxEntry {
            offset: Some(offset),
            label,
            depth,
            parent,
        });
    }
    out
}

pub fn filepos_targets(text: &[u8]) -> BTreeSet<usize> {
    let mut out = BTreeSet::new();
    let lower = text.to_ascii_lowercase();
    let mut at = 0;
    while let Some(i) = find(&lower[at..], b"filepos") {
        let mut p = at + i + 7;
        at = p;
        while p < text.len() && (text[p] == b' ' || text[p] == b'=') {
            p += 1;
        }
        while p < text.len() && (text[p] == b'"' || text[p] == b'\'') {
            p += 1;
        }
        let start = p;
        while p < text.len() && text[p].is_ascii_digit() {
            p += 1;
        }
        if p > start
            && let Ok(n) = std::str::from_utf8(&text[start..p])
                .unwrap_or("")
                .parse::<usize>()
        {
            out.insert(n);
        }
    }
    out
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

pub(crate) fn anchor_place(text: &[u8], tags: &[(usize, usize)], target: usize) -> usize {
    let mut at = target.min(text.len());
    let i = tags.partition_point(|&(start, _)| start <= at);
    if i > 0 {
        let (start, end) = tags[i - 1];
        if at > start && at < end {
            at = start;
        }
    }
    loop {
        let rest = &text[at..];
        let lower: Vec<u8> = rest.iter().take(16).map(u8::to_ascii_lowercase).collect();
        if lower.starts_with(b"<mbp:pagebreak") {
            let i = tags.partition_point(|&(start, _)| start <= at);
            if i > 0 && tags[i - 1].0 == at {
                at = tags[i - 1].1;
                continue;
            }
        }
        break;
    }
    while at < text.len() && (text[at] & 0xC0) == 0x80 {
        at += 1;
    }
    at
}

pub(crate) fn tag_ranges(text: &[u8]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        if text[i] == b'<' {
            let start = i;
            i += 1;
            let mut quote = None;
            while i < text.len() {
                match (quote, text[i]) {
                    (Some(q), c) if c == q => quote = None,
                    (Some(_), _) => {}
                    (None, b'"' | b'\'') if text[i - 1] == b'=' || text[i - 1] == b' ' => {
                        quote = Some(text[i])
                    }
                    (None, b'>') => break,
                    (None, b'<') => {
                        i -= 1;
                        break;
                    }
                    _ => {}
                }
                i += 1;
            }
            out.push((start, (i + 1).min(text.len())));
        }
        i += 1;
    }
    out
}

fn head_ranges(text: &[u8], tags: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut open = None;
    for &(start, end) in tags {
        let name = text[start + 1..end]
            .split(|b| b.is_ascii_whitespace() || *b == b'>')
            .next()
            .unwrap_or_default();
        if name.eq_ignore_ascii_case(b"head") {
            open = open.or(Some(start));
        } else if (name.eq_ignore_ascii_case(b"/head") || name.eq_ignore_ascii_case(b"body"))
            && let Some(from) = open.take()
        {
            out.push((from, end));
        }
    }
    out
}

/// Every offset between an offset and its place has the same place. A search for each offset of a
/// run of 65,000 page breaks would take quadratic time.
/// An offset in a `head`, which `html::take_head` drops, goes after it.
pub(crate) fn anchor_places(text: &[u8], offsets: &BTreeSet<usize>) -> BTreeMap<usize, Vec<usize>> {
    let tags = tag_ranges(text);
    let heads = head_ranges(text, &tags);
    let mut places: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut last_place: Option<usize> = None;
    for &o in offsets {
        let place = match last_place {
            Some(p) if o < p => p,
            _ => {
                let place = anchor_place(text, &tags, o);
                let i = heads.partition_point(|&(from, _)| from <= place);
                match heads[..i].last() {
                    Some(&(_, end)) if place < end => anchor_place(text, &tags, end),
                    _ => place,
                }
            }
        };
        last_place = Some(place);
        places.entry(place).or_default().push(o);
    }
    places
}

pub fn insert_anchors(text: &[u8], targets: &BTreeSet<usize>) -> Vec<u8> {
    let places = anchor_places(text, targets);
    let mut out = Vec::with_capacity(text.len() + targets.len() * 32);
    let mut last = 0;
    for (place, offsets) in places {
        out.extend_from_slice(&text[last..place]);
        for t in offsets {
            out.extend_from_slice(format!("<a id=\"{ANCHOR}{t}\"></a>").as_bytes());
        }
        last = place;
    }
    out.extend_from_slice(&text[last..]);
    out
}

fn split_kind(e: &Element) -> html::Split {
    if e.name == "pagebreak" && e.start_safe {
        html::Split::Marker
    } else if e.attr(SIZE_SPLIT).is_some() {
        html::Split::Before
    } else {
        html::Split::No
    }
}

// Not UI text: a detail of the converter, for developers.
const SIZE_SPLIT: &str = "\u{0}size-split";

/// Split only before a block element: it has a gap at its start, so the split adds none. After a
/// split in a row of two or more cells, its later cells would start again at the first column.
fn mark_size_splits(nodes: &mut [Node]) {
    let mut count = 0usize;
    fn walk(nodes: &mut [Node], count: &mut usize, whole: bool) {
        for node in nodes {
            match node {
                Node::Text(t) => *count += t.len(),
                Node::Element(e) => {
                    if e.name == "pagebreak" && e.start_safe {
                        *count = 0;
                    }
                    if !whole
                        && html::is_block(&e.name)
                        && e.name != "br"
                        && *count >= MAX_CHAPTER_TEXT
                    {
                        e.attrs.push((SIZE_SPLIT.to_owned(), String::new()));
                        *count = 0;
                    }
                    let cells = e.children.iter().filter(
                        |c| matches!(c, Node::Element(c) if matches!(c.name.as_str(), "td" | "th")),
                    );
                    let whole = whole || cells.count() > 1;
                    walk(&mut e.children, count, whole);
                }
                Node::Raw(_) => {}
            }
        }
    }
    walk(nodes, &mut count, false);
}

/// The bytes of styles, title, language, and `body` attributes that all chapters repeat. A crafted
/// file of 2 MB could ask for many GB.
pub(crate) const MAX_HEAD_COPIES: usize = if cfg!(test) { 1 << 20 } else { 16 << 20 };

pub(crate) const SHARED_STYLES: &str = "styles/book.css";

/// The bytes of one title, language, or `body` attribute that each chapter repeats.
const MAX_HEAD_VALUE: usize = 4096;

const MIN_HEAD_VALUE: usize = 64;

/// A longer tag is left out of the chapters. BCP 47 (RFC 5646, 4.4.1) asks for room for 35
/// characters.
pub(crate) const MAX_LANG_TAG: usize = 64;

/// A longer class list is left out, not cut, so that no chapter gets a part of a class name.
const MAX_BODY_CLASS: usize = 256;

pub(crate) fn shares_styles(styles: &[String], chapters: usize) -> bool {
    let bytes: usize = styles.iter().map(String::len).sum();
    bytes.saturating_mul(chapters) > MAX_HEAD_COPIES
}

pub(crate) fn shared_style_sheet(styles: &[String]) -> Resource {
    let mut css = String::new();
    for style in styles {
        css.push_str(&crate::css::clean(style));
        css.push('\n');
    }
    Resource {
        path: SHARED_STYLES.to_owned(),
        bytes: css.into_bytes(),
        media_type: Some("text/css".into()),
    }
}

fn shared_styles_link() -> String {
    relative(&format!("{DIR}{TEXT}"), &format!("{DIR}{SHARED_STYLES}"))
}

pub(crate) fn shared_styles(parts: &Parts, head: &html::Head) -> Option<Resource> {
    let link = shared_styles_link();
    parts
        .chapters
        .iter()
        .any(|c| c.doc.stylesheets.contains(&link))
        .then(|| shared_style_sheet(&head.styles))
}

pub(crate) fn head_cap(chapters: usize) -> usize {
    (MAX_HEAD_COPIES / chapters.max(1)).clamp(MIN_HEAD_VALUE, MAX_HEAD_VALUE)
}

pub(crate) fn cut(text: &str, cap: usize) -> &str {
    if text.len() <= cap {
        return text;
    }
    let mut end = cap;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

pub(crate) fn join_parts<T>(parts: Vec<T>, max_parts: usize, join: impl Fn(&mut T, T)) -> Vec<T> {
    let group = parts.len().div_ceil(max_parts);
    if group <= 1 {
        return parts;
    }
    let mut chapters: Vec<T> = Vec::with_capacity(max_parts);
    for (i, part) in parts.into_iter().enumerate() {
        match chapters.last_mut() {
            Some(chapter) if i % group != 0 => join(chapter, part),
            _ => chapters.push(part),
        }
    }
    chapters
}

pub(crate) struct Parts {
    pub chapters: Vec<Chapter>,
    /// ID before the cleaning -> (chapter index, ID after the cleaning).
    pub ids: HashMap<String, (usize, String)>,
}

/// The caller adds [`shared_styles`] to the resources of the book.
pub(crate) fn build_parts(
    nodes: Vec<Node>,
    head: &html::Head,
    title: &str,
    lang: Option<&str>,
    stylesheets: &[String],
) -> Parts {
    build_parts_within(nodes, head, title, lang, stylesheets, MAX_PARTS)
}

fn build_parts_within(
    nodes: Vec<Node>,
    head: &html::Head,
    title: &str,
    lang: Option<&str>,
    stylesheets: &[String],
    max_parts: usize,
) -> Parts {
    let mut nodes = nodes;
    mark_size_splits(&mut nodes);
    let pieces = html::split(nodes, &split_kind);
    let mut kept: Vec<Vec<Node>> = Vec::new();
    let mut carry: Vec<Node> = Vec::new();
    for piece in pieces {
        let has_content = html::has_text(&piece) || has_media(&piece);
        if !has_content {
            let mut ids = Vec::new();
            html::collect_ids(&piece, &mut ids);
            if !ids.is_empty() {
                carry.extend(piece);
            }
            continue;
        }
        let mut piece = piece;
        if !carry.is_empty() {
            let mut joined = std::mem::take(&mut carry);
            joined.append(&mut piece);
            piece = joined;
        }
        kept.push(piece);
    }
    if !carry.is_empty() {
        match kept.last_mut() {
            Some(last) => last.extend(carry),
            None => kept.push(carry),
        }
    }
    if kept.is_empty() {
        kept.push(Vec::new());
    }
    let kept = join_parts(kept, max_parts, |chapter, mut piece| {
        chapter.append(&mut piece);
    });
    let shared = shares_styles(&head.styles, kept.len());
    let mut stylesheets = stylesheets.to_vec();
    let styles = if shared {
        stylesheets.push(shared_styles_link());
        Vec::new()
    } else {
        head.styles.clone()
    };
    let cap = head_cap(kept.len());
    let title = cut(title, cap);
    let lang = lang.filter(|l| l.len() <= cap.min(MAX_LANG_TAG));
    let body_attrs: Vec<(String, String)> = body_attributes(&head.body_attrs)
        .into_iter()
        .filter(|(name, value)| {
            let most = if name == "class" {
                MAX_BODY_CLASS
            } else {
                MAX_LANG_TAG
            };
            value.len() <= cap.min(most)
        })
        .collect();
    let mut chapters = Vec::new();
    let mut ids = HashMap::new();
    for (index, piece) in kept.into_iter().enumerate() {
        let cleaned = Cleaner::new().clean(piece);
        for (old, new) in &cleaned.id_map {
            ids.entry(old.clone()).or_insert((index, new.clone()));
        }
        // Not UI text: a name or a key inside the converted book file.
        let path = format!("{TEXT}part{index:04}.xhtml");
        chapters.push(Chapter {
            path,
            doc: Document {
                title: title.to_owned(),
                lang: lang.map(str::to_owned),
                stylesheets: stylesheets.clone(),
                styles: styles.clone(),
                body_attrs: body_attrs.clone(),
                nodes: cleaned.nodes,
            },
            has_svg: cleaned.has_svg,
            has_mathml: cleaned.has_mathml,
            linear: true,
        });
    }
    Parts { chapters, ids }
}

pub fn body_attributes(attrs: &[(String, String)]) -> Vec<(String, String)> {
    attrs
        .iter()
        .filter(|(n, v)| {
            matches!(
                n.to_ascii_lowercase().as_str(),
                "class" | "dir" | "xml:lang" | "lang"
            ) && !v.trim().is_empty()
        })
        .map(|(n, v)| (n.to_ascii_lowercase(), v.trim().to_owned()))
        .collect()
}

fn has_media(nodes: &[Node]) -> bool {
    nodes.iter().any(|n| match n {
        Node::Element(e) => html::is_media(&e.name) || has_media(&e.children),
        _ => false,
    })
}

pub(crate) fn link_parts(parts: &mut Parts, resources: &HashSet<String>) {
    let ids = &parts.ids;
    let paths: Vec<String> = parts.chapters.iter().map(|c| c.path.clone()).collect();
    for (index, chapter) in parts.chapters.iter_mut().enumerate() {
        let here = &paths[index];
        let dir = &here[..here.rfind('/').map_or(0, |i| i + 1)];
        html::for_each_element(&mut chapter.doc.nodes, &mut |e| {
            if e.name == "img" || (e.foreign && e.name == "image") {
                let attr = if e.name == "img" { "src" } else { "xlink:href" };
                let src = e.attr(attr).or_else(|| e.attr("href")).map(str::to_owned);
                let exists = src.as_deref().is_some_and(|s| {
                    is_external(s) || resources.contains(&crate::epub_out::join(dir, s))
                });
                if !exists && e.name == "img" {
                    e.name = "span".into();
                    e.raw_name = "span".into();
                    e.attrs.retain(|(n, _)| n == "id" || n == "class");
                } else if !exists {
                    e.remove_attr(attr);
                    e.remove_attr("href");
                }
                return;
            }
            if !matches!(e.name.as_str(), "a" | "area") {
                return;
            }
            let Some(href) = e.attr("href").map(str::to_owned) else {
                return;
            };
            if is_external(&href) {
                return;
            }
            let Some(fragment) = href.strip_prefix('#') else {
                e.remove_attr("href");
                return;
            };
            match ids.get(fragment) {
                Some((target, id)) if *target == index => e.set_attr("href", format!("#{id}")),
                Some((target, id)) => {
                    let to = relative(dir, &paths[*target]);
                    e.set_attr("href", format!("{to}#{id}"));
                }
                None => {
                    e.remove_attr("href");
                }
            }
        });
    }
}

pub(crate) fn is_external(href: &str) -> bool {
    let lower = href.trim().to_ascii_lowercase();
    ["http:", "https:", "mailto:", "ftp:", "tel:"]
        .iter()
        .any(|s| lower.starts_with(s))
}

pub(crate) fn href_of(parts: &Parts, id: &str) -> Option<String> {
    let (index, new) = parts.ids.get(id)?;
    Some(format!("{}#{new}", parts.chapters[*index].path))
}

/// The entries after this count are dropped. A Bible with an entry for each verse has about 31,000.
pub const MAX_TOC_ENTRIES: usize = if cfg!(test) { 5_000 } else { 100_000 };

/// The writers and the drop of the tree recurse for each level, so a crafted chain of entries could
/// overflow the stack.
pub const MAX_TOC_DEPTH: usize = 64;

/// `None` is an entry without a place. Its children go to its parent.
pub fn nest(entries: Vec<(Option<TocEntry>, u64, Option<usize>)>) -> Vec<TocEntry> {
    let mut entries = entries;
    entries.truncate(MAX_TOC_ENTRIES);
    let by_parent = entries.iter().any(|(_, _, p)| p.is_some());
    let count = entries.len();
    let mut parents: Vec<Option<usize>> = Vec::with_capacity(count);
    let mut levels: Vec<usize> = Vec::with_capacity(count);
    if by_parent {
        for (i, (_, _, p)) in entries.iter().enumerate() {
            let mut parent = p.filter(|&p| p < i);
            if let Some(p) = parent
                && levels[p] + 1 >= MAX_TOC_DEPTH
            {
                parent = parents[p];
            }
            levels.push(parent.map_or(0, |p| levels[p] + 1));
            parents.push(parent);
        }
    } else {
        let mut path: Vec<(usize, u64)> = Vec::new();
        for (i, (_, depth, _)) in entries.iter().enumerate() {
            while path.last().is_some_and(|&(_, d)| d >= *depth) {
                path.pop();
            }
            if path.len() >= MAX_TOC_DEPTH {
                path.pop();
            }
            let parent = path.last().map(|&(p, _)| p);
            levels.push(path.len());
            parents.push(parent);
            path.push((i, *depth));
        }
    }
    for i in 0..count {
        if let Some(p) = parents[i]
            && entries[p].0.is_none()
        {
            parents[i] = parents[p];
        }
    }
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); count];
    for (i, parent) in parents.iter().enumerate() {
        if let Some(p) = *parent {
            children[p].push(i);
        }
    }
    // From the end: each child comes after its parent, so it is complete first.
    let mut nodes: Vec<Option<TocEntry>> = entries.into_iter().map(|(e, _, _)| e).collect();
    for i in (0..count).rev() {
        if children[i].is_empty() {
            continue;
        }
        let mut kids: Vec<TocEntry> = children[i]
            .iter()
            .filter_map(|&k| nodes[k].take())
            .collect();
        if let Some(node) = nodes[i].as_mut() {
            kids.append(&mut node.children);
            node.children = kids;
        }
    }
    nodes.into_iter().flatten().collect()
}

pub fn convert(section: &Section, file: &[u8]) -> Result<Book, ConvertError> {
    convert_with(section, file, read_ncx(section).unwrap_or_default())
}

pub(crate) fn convert_with(
    section: &Section,
    file: &[u8],
    ncx: Vec<NcxEntry>,
) -> Result<Book, ConvertError> {
    let text = section.text()?;
    let mut targets = filepos_targets(&text);
    targets.extend(ncx.iter().filter_map(|e| e.offset));
    let marked = insert_anchors(&text, &targets);
    let source = section.decode(&marked);
    convert_html(section, file, &source, &ncx)
}

pub(crate) fn convert_html(
    section: &Section,
    file: &[u8],
    source: &str,
    ncx: &[NcxEntry],
) -> Result<Book, ConvertError> {
    let metadata = mobi_metadata(section, file);
    let title = title_of(&metadata);
    let lang = metadata.lang.clone();

    let first_image = section
        .header
        .mobi
        .as_ref()
        .map(|m| m.first_image)
        .filter(|&f| f != NO_INDEX && f != 0)
        .map(|f| section.base + f as usize);
    let images = first_image
        .map(|f| image_records(section, f))
        .unwrap_or_default();
    let image_paths: HashMap<usize, String> = images
        .iter()
        .map(|(i, bytes)| (*i, image_path(*i, bytes)))
        .collect();

    let (mut nodes, head) = html::take_head(html::parse(source));
    let text_dir = format!("{DIR}{TEXT}");
    html::for_each_element(&mut nodes, &mut |e| match e.name.as_str() {
        "a" => {
            if let Some(pos) = e.remove_attr("filepos")
                && let Ok(n) = pos.trim().trim_matches(['"', '\'']).parse::<usize>()
            {
                e.set_attr("href", format!("#{ANCHOR}{n}"));
            }
        }
        "img" => {
            let index = ["recindex", "hirecindex", "lorecindex"]
                .iter()
                .find_map(|a| e.attr(a).and_then(|v| v.trim().parse::<usize>().ok()));
            for a in ["recindex", "hirecindex", "lorecindex", "mediarecindex"] {
                e.remove_attr(a);
            }
            if let Some(index) = index {
                match image_paths.get(&index) {
                    Some(path) => {
                        e.set_attr("src", relative(&text_dir, &format!("{DIR}{path}")));
                    }
                    None => {
                        e.remove_attr("src");
                    }
                }
            }
        }
        _ => {}
    });

    let sheet = relative(&text_dir, &format!("{DIR}{CLEANER_SHEET}"));
    let mut parts = build_parts(nodes, &head, &title, lang.as_deref(), &[sheet]);
    link_parts(&mut parts, &image_paths.values().cloned().collect());

    let mut toc = Vec::new();
    if ncx.iter().any(|e| e.offset.is_some()) {
        let entries = ncx
            .iter()
            .map(|e| {
                let href = e
                    .offset
                    .and_then(|o| href_of(&parts, &format!("{ANCHOR}{o}")));
                let entry = href.map(|href| TocEntry {
                    label: e.label.clone(),
                    href,
                    children: Vec::new(),
                });
                (entry, e.depth, e.parent)
            })
            .collect();
        toc = nest(entries);
    } else if let Some(toc_ref) = head.guide.iter().find(|g| {
        g.attr("type")
            .is_some_and(|t| t.eq_ignore_ascii_case("toc"))
    }) {
        toc = toc_page_links(&parts, toc_ref);
    }

    let mut landmarks = Vec::new();
    let mut guide = Vec::new();
    for reference in &head.guide {
        let Some(pos) = reference
            .attr("filepos")
            .and_then(|p| p.trim().parse::<usize>().ok())
        else {
            continue;
        };
        let Some(href) = href_of(&parts, &format!("{ANCHOR}{pos}")) else {
            continue;
        };
        let kind = reference
            .attr("type")
            .unwrap_or("text")
            .trim()
            .to_ascii_lowercase();
        let title = reference.attr("title").unwrap_or(&kind).trim().to_owned();
        let landmark = match kind.as_str() {
            "toc" => Some("toc"),
            "text" | "start" => Some("bodymatter"),
            "cover" => Some("cover"),
            _ => None,
        };
        if let Some(l) = landmark {
            landmarks.push(Landmark {
                kind: l.into(),
                label: title.clone(),
                href: href.clone(),
            });
        }
        guide.push(GuideRef {
            kind: if kind == "start" { "text".into() } else { kind },
            title,
            href,
        });
    }

    let mut resources = vec![cleaner_sheet()];
    resources.extend(shared_styles(&parts, &head));
    for (index, bytes) in &images {
        resources.push(Resource {
            path: image_paths[index].clone(),
            bytes: bytes.to_vec(),
            media_type: None,
        });
    }
    let cover = cover_path(section, &image_paths);
    Ok(Book {
        metadata,
        chapters: parts.chapters,
        resources,
        toc,
        landmarks,
        guide,
        cover,
        page_list: Vec::new(),
        page_progression: None,
    })
}

pub fn cover_path(section: &Section, image_paths: &HashMap<usize, String>) -> Option<String> {
    [201, 202].into_iter().find_map(|kind| {
        let offset = section.header.exth_u32(kind)?;
        (offset != NO_INDEX)
            .then(|| image_paths.get(&(offset as usize + 1)).cloned())
            .flatten()
    })
}

fn toc_page_links(parts: &Parts, reference: &Element) -> Vec<TocEntry> {
    let Some(pos) = reference
        .attr("filepos")
        .and_then(|p| p.trim().parse::<usize>().ok())
    else {
        return Vec::new();
    };
    let Some((index, id)) = parts.ids.get(&format!("{ANCHOR}{pos}")) else {
        return Vec::new();
    };
    let chapter = &parts.chapters[*index];
    let dir = &chapter.path[..chapter.path.rfind('/').map_or(0, |i| i + 1)];
    let mut out = Vec::new();
    let mut started = false;
    let visit = |nodes: &[Node], out: &mut Vec<TocEntry>, started: &mut bool| {
        fn go(
            nodes: &[Node],
            id: &str,
            dir: &str,
            here: &str,
            out: &mut Vec<TocEntry>,
            started: &mut bool,
        ) {
            for node in nodes {
                let Node::Element(e) = node else { continue };
                if e.attr("id") == Some(id) {
                    *started = true;
                }
                if *started
                    && e.name == "a"
                    && let Some(href) = e.attr("href")
                {
                    let label = e.text().split_whitespace().collect::<Vec<_>>().join(" ");
                    let full = if let Some(f) = href.strip_prefix('#') {
                        format!("{here}#{f}")
                    } else {
                        crate::epub_out::relative("", &format!("{dir}{href}"))
                    };
                    if !label.is_empty() {
                        out.push(TocEntry {
                            label,
                            href: normalize(&full),
                            children: Vec::new(),
                        });
                    }
                    continue;
                }
                go(&e.children, id, dir, here, out, started);
            }
        }
        go(nodes, id, dir, &chapter.path, out, started);
    };
    visit(&chapter.doc.nodes, &mut out, &mut started);
    out
}

fn normalize(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for p in path.split('/') {
        match p {
            ".." => {
                parts.pop();
            }
            "." | "" => {}
            p => parts.push(p),
        }
    }
    parts.join("/")
}

#[cfg(test)]
#[path = "mobi6_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "mobi6_toc_nesting_and_shared_styles_tests.rs"]
mod mobi6_toc_nesting_and_shared_styles_tests;

#[cfg(test)]
#[path = "mobi6_split_of_deep_nesting_time_tests.rs"]
mod mobi6_split_of_deep_nesting_time_tests;

#[cfg(test)]
#[path = "mobi6_anchors_in_a_page_break_run_tests.rs"]
mod mobi6_anchors_in_a_page_break_run_tests;

#[cfg(test)]
#[path = "mobi6_ncx_labels_and_repeats_tests.rs"]
mod mobi6_ncx_labels_and_repeats_tests;

#[cfg(test)]
#[path = "mobi6_part_count_limit_tests.rs"]
mod mobi6_part_count_limit_tests;

#[cfg(test)]
#[path = "mobi6_images_of_the_chapters_tests.rs"]
mod mobi6_images_of_the_chapters_tests;

#[cfg(test)]
#[path = "mobi6_toc_entries_without_a_place_tests.rs"]
mod mobi6_toc_entries_without_a_place_tests;

#[cfg(test)]
#[path = "mobi6_split_lists_and_rows_tests.rs"]
mod mobi6_split_lists_and_rows_tests;
