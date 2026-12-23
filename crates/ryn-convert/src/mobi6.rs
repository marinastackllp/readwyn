//! Converts a Mobipocket book (MOBI 1 to 6, and the MOBI 6 part of a combo file) and a
//! PalmDOC book.
//!
//! The text of a Mobipocket book is one HTML document. Links name a byte offset in the
//! decompressed text (`<a filepos="0000012345">`), images name their record
//! (`<img recindex="00003">`), and `<mbp:pagebreak/>` starts a new page. The NCX index,
//! if any, holds the table of contents as byte offsets and labels.
//!
//! The converter puts an empty anchor at each byte offset that a link or a table-of-
//! contents entry names, parses the document, splits it into chapters at the page
//! breaks, cleans each chapter, and points each link at the anchor.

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

/// The prefix of the IDs of the anchors that the converter adds.
pub const ANCHOR: &str = "ryn-fp";

/// A chapter that holds more text than this is split before a block element.
const MAX_CHAPTER_TEXT: usize = 120_000;

/// The most chapters that [`build_parts`] makes of one document (10,000). Each page
/// break starts a chapter, and each chapter is a file of the converted EPUB: a crafted
/// text with a page break after each of 100,000 short paragraphs gives more files than
/// an EPUB reader opens. With more parts, each chapter joins
/// parts that follow one another, so the whole text stays. The books of `corpus/` have
/// at most some hundred chapters; the largest text that a MOBI book holds
/// ([`crate::mobi::MAX_TEXT`]) splits into about 2,200 chapters at [`MAX_CHAPTER_TEXT`].
pub(crate) const MAX_PARTS: usize = 10_000;

#[derive(Debug, Clone, PartialEq)]
pub struct NcxEntry {
    /// `None` for an entry without a place in the text: only its level counts.
    pub offset: Option<usize>,
    pub label: String,
    pub depth: u64,
    pub parent: Option<usize>,
}

/// The longest label of a table-of-contents entry, in bytes of the file (1 KiB), while
/// the labels of the book are within [`MAX_TOC_LABELS`]. A real label is a chapter title
/// of some ten bytes. Many entries can name one CNCX string of megabytes, so a copy of
/// the whole string for each entry fills the memory. A longer label is cut.
pub(crate) const MAX_TOC_LABEL: usize = 1024;

/// The bytes of the labels of one table of contents that are cut at [`MAX_TOC_LABEL`]
/// (8 MiB). After them, each label is cut at [`MIN_TOC_LABEL`]. A Bible with an entry for
/// each verse has about 31,000 labels of some ten bytes: about 1 MB.
pub(crate) const MAX_TOC_LABELS: usize = 8 << 20;

/// The longest label of a table-of-contents entry after the labels of the book have
/// used [`MAX_TOC_LABELS`] (64 bytes).
pub(crate) const MIN_TOC_LABEL: usize = 64;

/// The labels of one table of contents, within [`MAX_TOC_LABEL`] each and
/// [`MAX_TOC_LABELS`] in all.
#[derive(Debug, Default)]
pub(crate) struct TocLabels {
    used: usize,
}

impl TocLabels {
    /// The label of the bytes `bytes` of the file: decoded, cut at a character
    /// boundary, and trimmed. The label does not count against the budget until
    /// [`TocLabels::keep`] keeps it.
    pub(crate) fn label(&self, section: &Section, bytes: &[u8]) -> String {
        let cap = if self.used.saturating_add(MAX_TOC_LABEL) <= MAX_TOC_LABELS {
            MAX_TOC_LABEL
        } else {
            MIN_TOC_LABEL
        };
        let was_cut = bytes.len() > cap;
        let decoded = section.decode(bytes.get(..cap).unwrap_or(bytes));
        // A cut inside a character of UTF-8 decodes to U+FFFD at the end.
        let decoded = if was_cut {
            decoded.trim_end_matches('\u{FFFD}')
        } else {
            decoded.as_str()
        };
        // A character of Windows-1252 can take 3 bytes of UTF-8: cut again.
        cut(decoded.trim(), cap).trim_end().to_owned()
    }

    /// Counts `label`, a label of the table of contents, against the budget.
    pub(crate) fn keep(&mut self, label: &str) {
        self.used = self.used.saturating_add(label.len());
    }
}

/// Reads the NCX index: the byte offset (tag 1), the label (tag 3), the depth (tag 4),
/// and the parent (tag 21) of each entry. At most [`MAX_TOC_ENTRIES`] entries, and
/// labels within [`TocLabels`]. An entry with the offset and the label of an earlier
/// entry is left out, and a child of it becomes a child of the earlier entry: a crafted
/// index can repeat one entry 100,000 times.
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

/// The entries of the NCX index `index` of a MOBI 6 or a KF8 book. `place` gives the
/// offset of an entry in the text, or `None` for an entry without a place. Such an entry
/// stays without a label, because [`nest`] needs its level. At most [`MAX_TOC_ENTRIES`] entries, and labels within [`TocLabels`].
///
/// An entry with the offset and the label of an earlier entry is left out, and a child of
/// it becomes a child of the earlier entry. An entry that names the CNCX string of an
/// earlier entry at the same offset repeats that entry before its label is cut: else the
/// labels of the repeats use up [`MAX_TOC_LABELS`], and the later repeats get a shorter
/// label that differs from the first one.
pub(crate) fn ncx_entries(
    section: &Section,
    index: &Index<'_>,
    place: impl Fn(&crate::indx::Entry) -> Option<usize>,
) -> Vec<NcxEntry> {
    let mut out: Vec<NcxEntry> = Vec::new();
    let mut labels = TocLabels::default();
    // For each entry of the index: its place in `out`, or the place of the earlier entry
    // that it repeats.
    let mut places: Vec<Option<usize>> = Vec::with_capacity(index.entries.len());
    // The entry of `out` for each offset and CNCX string (tag 3), and for each offset and
    // label.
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

/// Where an anchor for the byte offset `target` goes: at the start of the tag that holds
/// the offset, after a page break that starts at the offset, and never inside a UTF-8
/// sequence.
pub(crate) fn anchor_place(text: &[u8], tags: &[(usize, usize)], target: usize) -> usize {
    let mut at = target.min(text.len());
    let i = tags.partition_point(|&(start, _)| start <= at);
    if i > 0 {
        let (start, end) = tags[i - 1];
        if at > start && at < end {
            at = start;
        }
    }
    // A page break at the offset: after it, so the anchor starts the next chapter.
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

/// The byte ranges of the tags of the text: from `<` to after `>`, with quoted attribute
/// values skipped.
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
                        // A `<` that starts another tag: this was not a tag.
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
        } else if name.eq_ignore_ascii_case(b"/head")
            && let Some(from) = open.take()
        {
            out.push((from, end));
        }
    }
    out
}

/// The place of each offset of `offsets` ([`anchor_place`]): each place with its offsets
/// in order. An offset in a `head`, which `html::take_head` drops, goes after it.
///
/// An offset moves forward only over a run of page breaks, the rest of a character, or a
/// `head`, and every offset from that offset up to its place has the same place.
/// The offsets come in order, so an offset before the last place shares it. A place for
/// each offset of a run of 65,000 page breaks would take quadratic time.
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

/// Puts an empty anchor `<a id="ryn-fp<offset>"></a>` at each target offset.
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

/// What a page break or a size limit does to the chapters.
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

/// Marks block elements where a chapter that is too long is split. A chapter starts
/// before a block element, which has a gap at its start, so the split adds no gap. A row
/// of two or more cells stays whole: after a split, its later cells would start again at
/// the first column.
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

/// The most bytes of head data that the chapters of one document repeat in all (16 MiB):
/// the copies of the `style` elements, and the copies of the title, the language, and
/// the `body` attributes. Each chapter repeats them, so a crafted book with a large
/// value and many page breaks would make a copy of it for each chapter: a file of 2 MB
/// could ask for many GB. No MOBI 6 book of `corpus/` has a `style`
/// element, and its titles have fewer than 200 bytes.
const MAX_HEAD_COPIES: usize = 16 << 20;

/// The shared style sheet of the `style` elements, relative to [`DIR`].
pub(crate) const SHARED_STYLES: &str = "styles/book.css";

/// The most bytes of one value (the title, the language, or a `body` attribute) that
/// each chapter of a document repeats, if the chapters are few (4 KiB).
const MAX_HEAD_VALUE: usize = 4096;

/// The least cap of one value that each chapter repeats, if the chapters are many (64
/// bytes). With a title of 200 bytes, the cap cuts the title only in a document of more
/// than 80,000 chapters.
const MIN_HEAD_VALUE: usize = 64;

/// The longest language tag (the language, and the `lang`, `xml:lang`, and `dir` of the
/// `body`) that each chapter repeats (64 bytes). BCP 47 (RFC 5646, 4.4.1) asks for room
/// for tags of 35 characters; the tags of the books of `corpus/` have a few characters.
/// A longer value is no tag that a reading system knows: the chapters leave it out. The
/// metadata of the book keeps the language.
pub(crate) const MAX_LANG_TAG: usize = 64;

/// The longest `class` of the `body` that each chapter repeats (256 bytes). A real
/// `body` names a few classes. A longer class list is left out, not cut, so that no
/// chapter gets a part of a class name.
const MAX_BODY_CLASS: usize = 256;

/// Whether the chapters of a document link one shared style sheet
/// ([`shared_style_sheet`]) instead of a copy each of these `style` elements.
pub(crate) fn shares_styles(styles: &[String], chapters: usize) -> bool {
    let bytes: usize = styles.iter().map(String::len).sum();
    bytes.saturating_mul(chapters) > MAX_HEAD_COPIES
}

/// The shared style sheet that holds these `style` elements, cleaned as the writer of a
/// chapter cleans a `style` element.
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

/// The shared style sheet of the `style` elements of `head`, if the chapters of `parts`
/// link it. Each caller of [`build_parts`] adds it to the resources of the book. It
/// follows from the links of the chapters, so the link and the file cannot disagree.
pub(crate) fn shared_styles(parts: &Parts, head: &html::Head) -> Option<Resource> {
    let link = shared_styles_link();
    parts
        .chapters
        .iter()
        .any(|c| c.doc.stylesheets.contains(&link))
        .then(|| shared_style_sheet(&head.styles))
}

/// The cap of one value that each of `chapters` chapters repeats: [`MAX_HEAD_COPIES`]
/// shared by the chapters, at least [`MIN_HEAD_VALUE`] and at most
/// [`MAX_HEAD_VALUE`].
pub(crate) fn head_cap(chapters: usize) -> usize {
    (MAX_HEAD_COPIES / chapters.max(1)).clamp(MIN_HEAD_VALUE, MAX_HEAD_VALUE)
}

/// At most `cap` bytes of `text`, cut at a character boundary.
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

/// At most [`MAX_PARTS`] parts. With more parts, each chapter joins the same count of parts
/// that follow one another, so that the whole text stays: `join` adds a part to the end of
/// a chapter.
pub(crate) fn join_parts<T>(parts: Vec<T>, join: impl Fn(&mut T, T)) -> Vec<T> {
    let group = parts.len().div_ceil(MAX_PARTS);
    if group <= 1 {
        return parts;
    }
    let mut chapters: Vec<T> = Vec::with_capacity(MAX_PARTS);
    for (i, part) in parts.into_iter().enumerate() {
        match chapters.last_mut() {
            Some(chapter) if i % group != 0 => join(chapter, part),
            _ => chapters.push(part),
        }
    }
    chapters
}

/// The parts of a document after the split, with the chapter path of each.
pub(crate) struct Parts {
    pub chapters: Vec<Chapter>,
    /// Anchor or element ID before cleaning -> (chapter index, ID after cleaning).
    pub ids: HashMap<String, (usize, String)>,
}

/// Splits, cleans, and links the chapters of one document. `fix` rewrites the links and
/// images of each element before the cleaning, and `link` turns an href that names an ID
/// of the book (`#id`) into the ID.
///
/// If the `style` elements of `head` are too large to copy into each chapter, the
/// chapters link one shared style sheet: the caller adds [`shared_styles`] to the
/// resources of the book.
pub(crate) fn build_parts(
    nodes: Vec<Node>,
    head: &html::Head,
    title: &str,
    lang: Option<&str>,
    stylesheets: &[String],
) -> Parts {
    let mut nodes = nodes;
    mark_size_splits(&mut nodes);
    let pieces = html::split(nodes, &split_kind);
    // Drop parts with no text, no image, and no ID; move IDs of a part without content
    // into the next part.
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
    let kept = join_parts(kept, |chapter, mut piece| chapter.append(&mut piece));
    // Each chapter holds a copy of the `style` elements, unless the copies would be too
    // large: then each chapter links one shared style sheet (see `shared_styles`).
    let shared = shares_styles(&head.styles, kept.len());
    let mut stylesheets = stylesheets.to_vec();
    let styles = if shared {
        stylesheets.push(shared_styles_link());
        Vec::new()
    } else {
        head.styles.clone()
    };
    // Each chapter also repeats the title, the language, and the `body` attributes: each
    // within a cap that shrinks as the chapters grow (see `MAX_HEAD_COPIES`).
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

/// The `body` attributes that EPUB 3 keeps.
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

/// Points each `#id` link of the chapters at the chapter that holds the ID. A link to an
/// ID that no chapter has, or to a file that the book does not have, loses its href. An
/// image whose file the book does not have (`resources` holds the paths relative to
/// [`DIR`]) becomes an empty `span`.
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

/// A link to another site or a mail address.
pub(crate) fn is_external(href: &str) -> bool {
    let lower = href.trim().to_ascii_lowercase();
    ["http:", "https:", "mailto:", "ftp:", "tel:"]
        .iter()
        .any(|s| lower.starts_with(s))
}

/// The href (relative to [`DIR`]) of an ID before cleaning.
pub(crate) fn href_of(parts: &Parts, id: &str) -> Option<String> {
    let (index, new) = parts.ids.get(id)?;
    Some(format!("{}#{new}", parts.chapters[*index].path))
}

/// The most table-of-contents entries that [`nest`] keeps (100,000). A long real table
/// of contents, for example a Bible with an entry for each verse, has about 31,000
/// entries; the books of `corpus/` have at most a few hundred. An NCX entry takes a few
/// bytes of the file, so a crafted file of a few MB can name millions.
/// The entries after this count are dropped.
pub const MAX_TOC_ENTRIES: usize = 100_000;

/// The deepest nesting of the table of contents that [`nest`] makes (64 levels). Real
/// tables of contents nest a few levels. The writers of the NCX and of the navigation
/// document, and the drop of the tree, recurse once for each level, so a crafted chain
/// of entries could overflow the stack. An entry that would be
/// deeper goes on the deepest level, after the entry before it.
pub const MAX_TOC_DEPTH: usize = 64;

/// Nests flat entries by their parent index, or else by their depth. The time is linear
/// in the count of entries. At most [`MAX_TOC_ENTRIES`] entries and [`MAX_TOC_DEPTH`]
/// levels. The children of a `None`, an entry without a place, go to its parent.
pub fn nest(entries: Vec<(Option<TocEntry>, u64, Option<usize>)>) -> Vec<TocEntry> {
    let mut entries = entries;
    entries.truncate(MAX_TOC_ENTRIES);
    let by_parent = entries.iter().any(|(_, _, p)| p.is_some());
    let count = entries.len();
    // The parent of each entry: always an entry before it.
    let mut parents: Vec<Option<usize>> = Vec::with_capacity(count);
    // The level of each entry: 0 for an entry at the top.
    let mut levels: Vec<usize> = Vec::with_capacity(count);
    if by_parent {
        for (i, (_, _, p)) in entries.iter().enumerate() {
            let mut parent = p.filter(|&p| p < i);
            // Too deep: a child of the parent of the named parent, after it.
            if let Some(p) = parent
                && levels[p] + 1 >= MAX_TOC_DEPTH
            {
                parent = parents[p];
            }
            levels.push(parent.map_or(0, |p| levels[p] + 1));
            parents.push(parent);
        }
    } else {
        // The open path from the top: the index and the depth of each entry on it.
        let mut path: Vec<(usize, u64)> = Vec::new();
        for (i, (_, depth, _)) in entries.iter().enumerate() {
            while path.last().is_some_and(|&(_, d)| d >= *depth) {
                path.pop();
            }
            // Too deep: a sibling of the deepest entry of the path, after it.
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
    // Built from the end: each child comes after its parent, so it is complete first.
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

/// Converts the decoded HTML of a Mobipocket book, with the anchors in place.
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

/// The cover image: the image that EXTH 201 names, else the thumbnail of EXTH 202.
pub fn cover_path(section: &Section, image_paths: &HashMap<usize, String>) -> Option<String> {
    [201, 202].into_iter().find_map(|kind| {
        let offset = section.header.exth_u32(kind)?;
        (offset != NO_INDEX)
            .then(|| image_paths.get(&(offset as usize + 1)).cloned())
            .flatten()
    })
}

/// The links of the table-of-contents page that the guide names, as the table of
/// contents.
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

/// Removes `x/../` segments from a path.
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
#[path = "mobi6_ncx_nesting_time_tests.rs"]
mod mobi6_ncx_nesting_time_tests;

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
