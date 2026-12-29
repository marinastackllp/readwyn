use ryn_text::text;
use std::collections::{HashMap, HashSet};
use std::ops::Range;

use ryn_formats::{
    ChapterText, Token, Tokenizer, count_words, decode_text_file, encode_text_file, local_name,
};

use super::refs::{NewPaths, Target, references, rewrite_markup, start_tag};
use super::source::{Source, SourceItem, anchor_name, directory};
use super::{NewBook, overlay};
use crate::ConvertError;
use crate::epub_out::{Item, Overlay, Package, SpineRef, TocEntry, is_own_file, relative};

const VOID: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

#[derive(Debug, Clone, PartialEq)]
pub struct OutlineEntry {
    pub label: String,
    pub depth: u32,
    pub words_before: u64,
    pub splittable: bool,
    pub front_page: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Outline {
    pub entries: Vec<OutlineEntry>,
    pub words: u64,
}

/// `entry` is the index in [`Outline::entries`] where the book starts.
#[derive(Debug, Clone, Default)]
pub struct SplitPart {
    pub entry: usize,
    pub book: NewBook,
}

#[derive(Debug, Clone, Default)]
pub struct SplitOptions {
    pub parts: Vec<SplitPart>,
}

/// References, because a copy of each entry would copy its children too: a deep table would take
/// memory with the square of its entries.
fn flatten<'a>(entries: &'a [TocEntry], depth: u32, out: &mut Vec<(&'a TocEntry, u32)>) {
    for e in entries {
        out.push((e, depth));
        flatten(&e.children, depth + 1, out);
    }
}

struct Documents<'a> {
    source: &'a Source,
    /// Only the first page of a file has the text: a spine can name one file many times.
    docs: Vec<(&'a SourceItem, bool, Option<String>, String)>,
    positions: HashMap<String, usize>,
}

/// A spine can also name an SVG drawing or an image with a fallback. The NCX is no page: a new book
/// has its own.
fn spine_pages(source: &Source) -> Vec<(&SourceItem, bool, Option<String>)> {
    source
        .spine_items()
        .into_iter()
        .filter(|(_, item)| {
            item.is_document()
                || (source.ncx.as_ref() != Some(&item.full)
                    && !is_own_file(&item.full, &source.opf)
                    && source.data(&item.full).is_some())
        })
        .map(|(s, item)| (item, s.linear, s.properties.clone()))
        .collect()
}

fn first_positions<'a>(items: impl IntoIterator<Item = &'a SourceItem>) -> HashMap<String, usize> {
    let mut positions = HashMap::new();
    for (index, item) in items.into_iter().enumerate() {
        positions.entry(item.full.clone()).or_insert(index);
    }
    positions
}

fn position_of(source: &Source, positions: &HashMap<String, usize>, path: &str) -> Option<usize> {
    let full = source
        .item_at(path)
        .map_or_else(|| path.to_owned(), |i| i.full.clone());
    positions.get(&full).copied()
}

impl<'a> Documents<'a> {
    fn new(source: &'a Source) -> Documents<'a> {
        let pages = spine_pages(source);
        let positions = first_positions(pages.iter().map(|(item, ..)| *item));
        let docs = pages
            .into_iter()
            .enumerate()
            .map(|(index, (item, linear, properties))| {
                let first = positions.get(&item.full) == Some(&index);
                let text = source
                    .data(&item.full)
                    .filter(|_| first && (item.is_document() || item.is_svg()))
                    .map(|d| decode_text_file(d))
                    .unwrap_or_default();
                (item, linear, properties, text)
            })
            .collect();
        Documents {
            source,
            docs,
            positions,
        }
    }

    fn index(&self, path: &str) -> Option<usize> {
        position_of(self.source, &self.positions, path)
    }

    fn text(&self, doc: usize) -> &str {
        let first = self.positions.get(&self.docs[doc].0.full);
        first.map_or("", |&first| &self.docs[first].3)
    }
}

/// Each document goes before the next one is read. With the text of all in memory, a book of
/// 100,000 entries in 2,000 documents took more than 1 GiB.
pub fn outline(epub: &[u8]) -> Result<Outline, ConvertError> {
    let source = Source::read(epub)?;
    let items = spine_pages(&source);
    let positions = first_positions(items.iter().map(|(item, ..)| *item));
    let mut flat = Vec::new();
    flatten(&source.toc, 0, &mut flat);
    let targets: Vec<(Option<usize>, Option<&str>)> = flat
        .iter()
        .map(|(e, _)| {
            let (path, fragment) = source.split_href(&e.href);
            (position_of(&source, &positions, path), fragment)
        })
        .collect();
    let mut entries_of: Vec<Vec<usize>> = vec![Vec::new(); items.len()];
    for (entry, (doc, _)) in targets.iter().enumerate() {
        if let Some(list) = doc.and_then(|d| entries_of.get_mut(d)) {
            list.push(entry);
        }
    }
    let mut found: Vec<Option<(usize, u64)>> = vec![None; flat.len()];
    let mut words = 0;
    for ((item, ..), entries) in items.iter().zip(&entries_of) {
        let chapter = {
            let text = source
                .data(&item.full)
                .filter(|_| item.is_document())
                .map(|d| decode_text_file(d))
                .unwrap_or_default();
            ChapterText::parse_for_reading(&text)
        };
        for &entry in entries {
            let position = targets[entry]
                .1
                .and_then(|f| chapter.element(f))
                .map_or(0, |r| r.start);
            found[entry] = Some((position, words + count_words(&chapter.slice(0..position))));
        }
        words += count_words(&chapter.text());
    }
    // Two books cannot start at one place (`convert-same-place`), so a later entry at the same
    // place is not splittable.
    let mut places: HashSet<(usize, usize)> = HashSet::new();
    let entries = flat
        .iter()
        .zip(&targets)
        .zip(found)
        .map(|(((e, depth), (doc, fragment)), found)| {
            let place = doc.zip(found);
            let front_page = place.is_some_and(|(doc, (position, _))| {
                items.get(doc).is_some_and(|(item, ..)| {
                    source.is_front_page(&item.id, *fragment, position == 0)
                })
            });
            OutlineEntry {
                label: if e.label.is_empty() {
                    "\u{2014}".into()
                } else {
                    e.label.clone()
                },
                depth: *depth,
                words_before: place.map_or(0, |(_, (_, before))| before),
                splittable: place
                    .is_some_and(|(doc, (position, _))| places.insert((doc, position))),
                front_page,
            }
        })
        .collect();
    Ok(Outline { entries, words })
}

#[derive(Debug, Clone, Default)]
struct Cut {
    /// The byte offset of the start tag of the element. 0 is the start of the document.
    offset: usize,
    open: Vec<String>,
    reopen: Vec<String>,
}

struct Scan {
    body_end: Option<usize>,
    cuts: HashMap<String, Cut>,
    ids: Vec<(usize, String)>,
}

fn scan(html: &str, wanted: &HashSet<&str>) -> Scan {
    let mut out = Scan {
        body_end: None,
        cuts: HashMap::new(),
        ids: Vec::new(),
    };
    let mut names: Vec<(usize, String, Option<Cut>)> = Vec::new();
    let mut seen_names: HashSet<String> = HashSet::new();
    let mut stack: Vec<(String, String)> = Vec::new();
    let mut in_body = false;
    let mut tokens = Tokenizer::new(html);
    while let Some(token) = tokens.next() {
        let range = tokens.token_range();
        match token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => {
                let local = local_name(name);
                let id = attrs
                    .iter()
                    .find(|(n, _)| local_name(n) == "id")
                    .map(|(_, v)| v.trim().to_owned());
                if !in_body {
                    if local == "body" && !self_closing {
                        in_body = true;
                        out.body_end = Some(range.end);
                        if let Some(id) = id {
                            if wanted.contains(id.as_str()) {
                                out.cuts.insert(id.clone(), Cut::default());
                            }
                            out.ids.push((range.start, id));
                        }
                    }
                    continue;
                }
                let cut = |id: &str| {
                    wanted.contains(id).then(|| Cut {
                        offset: range.start,
                        open: stack.iter().map(|(n, _)| n.clone()).collect(),
                        reopen: stack.iter().map(|(_, t)| t.clone()).collect(),
                    })
                };
                // A cut copies each open tag, and a book can repeat one name many times.
                if let Some(name) = anchor_name(name, &attrs)
                    && seen_names.insert(name.clone())
                {
                    let cut = cut(&name);
                    names.push((range.start, name, cut));
                }
                if let Some(id) = id {
                    if !out.cuts.contains_key(&id)
                        && let Some(cut) = cut(&id)
                    {
                        out.cuts.insert(id.clone(), cut);
                    }
                    out.ids.push((range.start, id));
                }
                if !self_closing && !VOID.contains(&local.as_str()) {
                    let kept: Vec<(String, String)> = attrs
                        .iter()
                        .filter(|(n, _)| match local_name(n).as_str() {
                            "id" => false,
                            "name" => local != "a",
                            _ => true,
                        })
                        .map(|(n, v)| ((*n).to_owned(), v.clone()))
                        .collect();
                    stack.push((name.to_owned(), start_tag(name, &kept, false)));
                }
            }
            Token::End { name } if in_body => {
                let local = local_name(name);
                if local == "body" {
                    break;
                }
                if let Some(i) = stack.iter().rposition(|(n, _)| local_name(n) == local) {
                    stack.truncate(i);
                }
            }
            _ => {}
        }
    }
    let mut known: HashSet<String> = out.ids.iter().map(|(_, id)| id.clone()).collect();
    for (at, name, cut) in names {
        if known.insert(name.clone()) {
            if let Some(cut) = cut {
                out.cuts.insert(name.clone(), cut);
            }
            out.ids.push((at, name));
        }
    }
    out
}

/// The second piece repeats the start tags of the open parent elements without their `id`, so the
/// CSS still applies.
fn piece(html: &str, body_end: usize, from: Option<&Cut>, to: Option<&Cut>) -> String {
    let end = to.map_or(html.len(), |c| c.offset);
    let mut out = String::with_capacity(end + 512);
    match from {
        None => out.push_str(&html[..end]),
        Some(cut) => {
            out.push_str(&html[..body_end]);
            for tag in &cut.reopen {
                out.push_str(tag);
            }
            out.push_str(&html[cut.offset..end]);
        }
    }
    if let Some(cut) = to {
        for name in cut.open.iter().rev() {
            out.push_str("</");
            out.push_str(name);
            out.push('>');
        }
        out.push_str("\n</body>\n</html>\n");
    }
    out
}

struct Piece {
    doc: usize,
    starts_at_top: bool,
    ids: HashSet<String>,
    html: String,
}

fn document_properties(html: &str, original: &[String]) -> Vec<String> {
    let mut svg = false;
    let mut math = false;
    let mut script = false;
    let mut switch = false;
    for token in Tokenizer::new(html) {
        if let Token::Start { name, .. } = token {
            match local_name(name).as_str() {
                "svg" => svg = true,
                "math" => math = true,
                "script" | "form" => script = true,
                "switch" => switch = true,
                _ => {}
            }
        }
    }
    let lower = html.to_ascii_lowercase();
    let remote = [
        "src=\"http",
        "src='http",
        "url(http",
        "url(\"http",
        "url('http",
    ]
    .iter()
    .any(|p| lower.contains(p));
    original
        .iter()
        .filter(|p| match p.as_str() {
            "svg" => svg,
            "mathml" => math,
            "scripted" => script,
            "switch" => switch,
            "remote-resources" => remote,
            "nav" | "cover-image" => false,
            _ => true,
        })
        .cloned()
        .chain(
            [("svg", svg), ("mathml", math), ("scripted", script)]
                .into_iter()
                .filter(|(p, on)| *on && !original.iter().any(|o| o == p))
                .map(|(p, _)| p.to_owned()),
        )
        .collect()
}

fn file_properties(item: &SourceItem) -> Vec<String> {
    let properties = item.properties.iter();
    properties
        .filter(|p| *p != "nav" && *p != "cover-image")
        .cloned()
        .collect()
}

/// The part of the book before the first part goes into no book. The result has the order of
/// `parts`.
pub fn split(epub: &[u8], options: &SplitOptions) -> Result<Vec<Vec<u8>>, ConvertError> {
    if options.parts.is_empty() {
        return Err(ConvertError::Unsupported(
            // Not UI text: a detail of the converter, for developers.
            "a split needs one or more parts".into(),
        ));
    }
    let new_paths = NewPaths::new();
    let source = Source::read_with(epub, &new_paths)?;
    let docs = Documents::new(&source);
    let mut flat = Vec::new();
    flatten(&source.toc, 0, &mut flat);

    let mut wanted: HashMap<usize, HashSet<String>> = HashMap::new();
    let mut places = Vec::new();
    for part in &options.parts {
        let (entry, _) = flat.get(part.entry).ok_or_else(|| {
            // Not UI text: a detail of the converter, for developers.
            ConvertError::Unsupported(format!("the book has no entry {}", part.entry))
        })?;
        let (path, fragment) = source.split_href(&entry.href);
        let doc = docs.index(path).ok_or_else(|| {
            ConvertError::Unsupported(text!(
                "convert-not-in-reading-order",
                entry = entry.label.as_str()
            ))
        })?;
        if let Some(f) = fragment
            && docs.docs[doc].0.is_document()
        {
            wanted.entry(doc).or_default().insert(f.to_owned());
        }
        places.push((doc, fragment.map(str::to_owned), entry.label.clone()));
    }
    let scans: HashMap<usize, Scan> = wanted
        .iter()
        .map(|(&doc, ids)| {
            let ids: HashSet<&str> = ids.iter().map(String::as_str).collect();
            (doc, scan(docs.text(doc), &ids))
        })
        .collect();
    let mut starts: Vec<(usize, Option<Cut>, usize)> = places
        .iter()
        .enumerate()
        .map(|(k, (doc, fragment, _))| {
            let cut = fragment
                .as_ref()
                .and_then(|f| scans.get(doc)?.cuts.get(f).cloned())
                .filter(|c| c.offset > 0 && scans[doc].body_end.is_some());
            (*doc, cut, k)
        })
        .collect();
    starts.sort_by_key(|(doc, cut, _)| (*doc, cut.as_ref().map_or(0, |c| c.offset)));
    for pair in starts.windows(2) {
        let offset = |c: &Option<Cut>| c.as_ref().map_or(0, |c| c.offset);
        if pair[0].0 == pair[1].0 && offset(&pair[0].1) == offset(&pair[1].1) {
            return Err(ConvertError::Unsupported(text!(
                "convert-same-place",
                first = places[pair[0].2].2.as_str(),
                second = places[pair[1].2].2.as_str()
            )));
        }
    }
    let ids_of = |doc: usize| -> Vec<(usize, String)> {
        match scans.get(&doc) {
            Some(s) => s.ids.clone(),
            None => scan(docs.text(doc), &HashSet::new()).ids,
        }
    };

    let mut books: Vec<(usize, Vec<u8>)> = Vec::new();
    for (i, (doc, cut, k)) in starts.iter().enumerate() {
        let next = starts.get(i + 1);
        let end_doc = next.map_or(
            docs.docs.len(),
            |(d, c, _)| {
                if c.is_some() { d + 1 } else { *d }
            },
        );
        let mut pieces = Vec::new();
        let mut files: HashSet<&str> = HashSet::new();
        for d in *doc..end_doc {
            let (item, ..) = &docs.docs[d];
            let html = docs.text(d);
            // A spine can name one page twice, and a book holds one file of it.
            if !files.insert(item.full.as_str()) {
                continue;
            }
            if !item.is_document() {
                pieces.push(Piece {
                    doc: d,
                    starts_at_top: true,
                    ids: HashSet::new(),
                    html: html.to_owned(),
                });
                continue;
            }
            let from = if d == *doc { cut.as_ref() } else { None };
            let to = next
                .filter(|(nd, _, _)| *nd == d)
                .and_then(|(_, c, _)| c.as_ref());
            let body_end = scans.get(&d).and_then(|s| s.body_end).unwrap_or(0);
            let start = from.map_or(0, |c| c.offset);
            let end = to.map_or(html.len(), |c| c.offset);
            let ids = ids_of(d)
                .into_iter()
                .filter(|(o, _)| *o >= start && *o < end)
                .map(|(_, id)| id)
                .collect();
            pieces.push(Piece {
                doc: d,
                starts_at_top: from.is_none(),
                ids,
                html: piece(html, body_end, from, to),
            });
        }
        books.push((
            *k,
            write_part(
                &source,
                &docs,
                *doc..end_doc,
                pieces,
                &options.parts[*k].book,
                &new_paths,
            )?,
        ));
    }
    books.sort_by_key(|(k, _)| *k);
    Ok(books.into_iter().map(|(_, b)| b).collect())
}

fn resolve_in(
    source: &Source,
    in_book: &HashMap<&str, &Piece>,
    spine_docs: &HashSet<&str>,
    path: &str,
    fragment: Option<&str>,
) -> Target {
    let full = source
        .item_at(path)
        .map_or_else(|| path.to_owned(), |i| i.full.clone());
    if !spine_docs.contains(full.as_str()) {
        return Target::Keep;
    }
    match (in_book.get(full.as_str()), fragment) {
        (None, _) => Target::Gone,
        (Some(p), Some(f)) => {
            if p.ids.contains(f) || !source.has_id(&full, f) {
                Target::Keep
            } else {
                Target::Gone
            }
        }
        (Some(p), None) if p.starts_at_top => Target::Keep,
        (Some(_), None) => Target::Gone,
    }
}

fn take_files<'a>(
    source: &'a Source,
    spine_docs: &HashSet<&str>,
    mut wanted: Vec<&'a SourceItem>,
    taken: &mut HashSet<String>,
    resources: &mut Vec<&'a SourceItem>,
) {
    while let Some(item) = wanted.pop() {
        if spine_docs.contains(item.full.as_str())
            || is_own_file(&item.full, &source.opf)
            || !taken.insert(item.full.clone())
        {
            continue;
        }
        if let Some(data) = source.data(&item.full)
            && (item.is_document() || item.is_css() || item.is_svg())
        {
            let text = decode_text_file(data);
            references(&text, &item.full, item.is_css(), &mut |path, _| {
                wanted.extend(source.item_at(path));
            });
        }
        if let Some(f) = item.fallback.as_ref().and_then(|f| source.item(f)) {
            wanted.extend(source.item_at(&f.full));
        }
        resources.push(item);
    }
}

fn write_part(
    source: &Source,
    docs: &Documents<'_>,
    pages: Range<usize>,
    mut pieces: Vec<Piece>,
    book: &NewBook,
    new_paths: &NewPaths,
) -> Result<Vec<u8>, ConvertError> {
    // The markup leaves the pieces, so the part holds one copy of its documents, not two.
    let markup: Vec<String> = pieces
        .iter_mut()
        .map(|p| std::mem::take(&mut p.html))
        .collect();
    let documents = docs.docs.iter().filter(|(i, ..)| i.is_document());
    let spine_docs: HashSet<&str> = documents.map(|(i, ..)| i.full.as_str()).collect();
    let full_of = |p: &Piece| docs.docs[p.doc].0.full.as_str();
    let in_book: HashMap<&str, &Piece> = pieces.iter().map(|p| (full_of(p), p)).collect();
    let mut resolve = |path: &str, fragment: Option<&str>| {
        resolve_in(source, &in_book, &spine_docs, path, fragment)
    };
    let rewritten: Vec<(&Piece, String)> = pieces
        .iter()
        .zip(markup)
        .map(|(p, html)| {
            let full = full_of(p);
            (p, rewrite_markup(&html, full, full, &mut resolve))
        })
        .collect();
    // A document outside the reading order that no document of the book links to joins the reading
    // order: the links to it were in another book.
    let mut linked: HashSet<&str> = HashSet::new();
    for (p, html) in &rewritten {
        let full = full_of(p);
        references(html, full, false, &mut |path, _| {
            let item = source.item_at(path).map(|item| item.full.as_str());
            linked.extend(item.filter(|item| *item == path && path != full));
        });
    }
    let mut items: Vec<Item> = Vec::new();
    let spine = docs.docs[pages]
        .iter()
        .filter_map(|(item, linear, properties, _)| {
            let piece = in_book.get(item.full.as_str())?;
            Some(SpineRef {
                idref: docs.docs[piece.doc].0.id.clone(),
                linear: *linear || !linked.contains(item.full.as_str()),
                properties: properties.clone(),
            })
        })
        .collect();
    let mut wanted: Vec<&SourceItem> = Vec::new();
    let dir = directory(&source.opf).to_owned();
    for (p, html) in rewritten {
        let (item, ..) = &docs.docs[p.doc];
        if !item.is_document()
            && let Some(f) = item.fallback.as_ref().and_then(|f| source.item(f))
        {
            wanted.extend(source.item_at(&f.full));
        }
        references(&html, &item.full, false, &mut |path, _| {
            wanted.extend(source.item_at(path));
        });
        let whole = source
            .data(&item.full)
            .filter(|_| !item.is_document() && html == docs.text(p.doc));
        items.push(Item {
            id: item.id.clone(),
            href: relative(&dir, &item.full),
            media_type: item.media_type.clone(),
            properties: if item.is_document() {
                document_properties(&html, &item.properties)
            } else {
                file_properties(item)
            },
            fallback: None,
            data: whole.cloned().unwrap_or_else(|| encode_text_file(html)),
        });
    }
    let mut taken: HashSet<String> = in_book.keys().map(|k| (*k).to_owned()).collect();
    let mut resources: Vec<&SourceItem> = Vec::new();
    take_files(source, &spine_docs, wanted, &mut taken, &mut resources);
    let mut overlays: Vec<Overlay> = Vec::new();
    let mut lengths: HashMap<&str, Option<u64>> = HashMap::new();
    let mut cut: HashMap<&str, String> = HashMap::new();
    let mut wanted: Vec<&SourceItem> = Vec::new();
    let documents = pieces.iter().map(|p| docs.docs[p.doc].0);
    for document in documents.chain(resources.iter().copied()) {
        // The first item of the file: a manifest can list one file twice.
        let Some(smil) = source
            .overlay(document)
            .and_then(|smil| source.item_at(&smil.full))
        else {
            continue;
        };
        let length = *lengths.entry(&smil.full).or_insert_with(|| {
            let text = decode_text_file(source.data(&smil.full)?);
            let mut keep = |path: &str, fragment: Option<&str>| {
                source
                    .item_at(path)
                    .is_some_and(|item| taken.contains(&item.full))
                    && resolve(path, fragment) == Target::Keep
            };
            let kept = overlay::kept(&text, &smil.full, &mut keep, new_paths)?;
            wanted.push(smil);
            references(&kept, &smil.full, false, &mut |path, _| {
                wanted.extend(source.item_at(path));
            });
            if kept == text {
                return Some(source.overlay_length(smil));
            }
            let length = overlay::length(&kept, &smil.full);
            cut.insert(&smil.full, kept);
            Some(length)
        });
        if let Some(milliseconds) = length {
            overlays.push(Overlay {
                document: document.id.clone(),
                smil: smil.id.clone(),
                milliseconds,
            });
        }
    }
    take_files(source, &spine_docs, wanted, &mut taken, &mut resources);
    let kept_fallback = |item: &SourceItem| {
        let in_book = |f: &String| source.item(f).is_some_and(|i| taken.contains(&i.full));
        item.fallback.clone().filter(in_book)
    };
    for (item, p) in items.iter_mut().zip(&pieces) {
        let page = docs.docs[p.doc].0;
        if !page.is_document() {
            item.fallback = kept_fallback(page);
        }
    }
    resources.sort_by_key(|i| source.position(&i.id));
    for item in resources {
        let Some(data) = source.data(&item.full) else {
            continue;
        };
        let rewritten = (item.is_document() || item.is_svg())
            .then(|| decode_text_file(data))
            .and_then(|text| {
                let html = rewrite_markup(&text, &item.full, &item.full, &mut resolve);
                (html != text).then_some(html)
            });
        items.push(Item {
            id: item.id.clone(),
            href: relative(&dir, &item.full),
            media_type: item.media_type.clone(),
            properties: file_properties(item),
            fallback: kept_fallback(item),
            data: match cut.remove(item.full.as_str()).or(rewritten) {
                Some(kept) => encode_text_file(kept),
                None => data.clone(),
            },
        });
    }
    let toc = part_toc(&source.toc, &mut resolve, source, &dir, &in_book);
    let mut metadata = super::metadata(book, &source.languages, &source.rendition);
    if !overlays.is_empty() {
        overlay::add_classes(&mut metadata, source);
    }
    let package = Package {
        dir: dir.clone(),
        opf_name: source
            .opf
            .rsplit('/')
            .next()
            .unwrap_or("content.opf")
            .to_owned(),
        metadata,
        items,
        overlays,
        spine,
        toc,
        page_progression: source.page_progression.clone(),
        ..Package::default()
    };
    package.write()
}

fn part_toc(
    entries: &[TocEntry],
    resolve: &mut dyn FnMut(&str, Option<&str>) -> Target,
    source: &Source,
    dir: &str,
    in_book: &HashMap<&str, &Piece>,
) -> Vec<TocEntry> {
    let mut out = Vec::new();
    for e in entries {
        let children = part_toc(&e.children, resolve, source, dir, in_book);
        let (path, fragment) = source.split_href(&e.href);
        let full = source
            .item_at(path)
            .map_or_else(|| path.to_owned(), |i| i.full.clone());
        if in_book.contains_key(full.as_str()) && resolve(&full, fragment) == Target::Keep {
            let fragment = fragment.filter(|f| source.has_id(&full, f));
            let href = relative(dir, &full);
            out.push(TocEntry {
                label: e.label.clone(),
                href: match fragment {
                    Some(f) => format!("{href}#{f}"),
                    None => href,
                },
                children,
            });
        } else {
            out.extend(children);
        }
    }
    out
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "split_active_content_tests.rs"]
mod active_content_tests;

#[cfg(test)]
#[path = "split_entries_at_one_place_tests.rs"]
mod entries_at_one_place_tests;

#[cfg(test)]
#[path = "split_front_pages_tests.rs"]
mod front_pages_tests;

#[cfg(test)]
#[path = "split_files_of_a_linked_page_tests.rs"]
mod files_of_a_linked_page_tests;

#[cfg(test)]
#[path = "split_many_footnotes_time_tests.rs"]
mod many_footnotes_time_tests;

#[cfg(test)]
#[path = "split_old_anchors_tests.rs"]
mod old_anchors_tests;
