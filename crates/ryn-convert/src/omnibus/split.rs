//! Cuts one EPUB book into several EPUB 3 books at entries of its table of contents.

use ryn_text::text;
use std::collections::{HashMap, HashSet};

use ryn_formats::{
    ChapterText, Token, Tokenizer, count_words, decode_text_file, encode_text_file, local_name,
};

use super::refs::{Target, references, rewrite_markup, start_tag};
use super::source::{Source, SourceItem, directory};
use super::{NewBook, overlay};
use crate::ConvertError;
use crate::epub_out::{Item, Overlay, Package, SpineRef, TocEntry, is_own_file, relative};

/// Elements without content. HTML files can write them without a closing slash.
const VOID: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

/// One entry of the table of contents, as the split sheet lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct OutlineEntry {
    pub label: String,
    /// 0 for a top-level entry.
    pub depth: u32,
    /// The words of the book before the place of the entry.
    pub words_before: u64,
    /// The entry points to a document of the reading order, so a new book can start
    /// there.
    pub splittable: bool,
    /// The entry points to a front page: the cover, the title page, or the dedication, as
    /// the guide of the package or the landmarks of the navigation document name them.
    /// A reference without a fragment names the start of its document. The label of the
    /// entry does not count.
    pub front_page: bool,
}

/// The table of contents of a book, flat in its order, and the words of the book.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Outline {
    pub entries: Vec<OutlineEntry>,
    pub words: u64,
}

/// One new book of a split: the entry of [`Outline::entries`] where it starts, and its
/// metadata.
#[derive(Debug, Clone, Default)]
pub struct SplitPart {
    pub entry: usize,
    pub book: NewBook,
}

#[derive(Debug, Clone, Default)]
pub struct SplitOptions {
    pub parts: Vec<SplitPart>,
}

/// The entries of a table of contents in their order, with their depths. The list holds
/// references: a copy of each entry would copy its children too, so a deep table would
/// take memory with the square of its entries.
fn flatten<'a>(entries: &'a [TocEntry], depth: u32, out: &mut Vec<(&'a TocEntry, u32)>) {
    for e in entries {
        out.push((e, depth));
        flatten(&e.children, depth + 1, out);
    }
}

/// The pages of the spine of a book ([`spine_pages`]): the spine item and the decoded text.
/// The text of a page that is no document and no SVG file is empty.
struct Documents<'a> {
    source: &'a Source,
    docs: Vec<(&'a SourceItem, bool, Option<String>, String)>,
    /// The index in `docs` of the first document of each full path, so that a lookup
    /// does not read every document.
    positions: HashMap<String, usize>,
}

/// The pages of the reading order of `source`, with `linear` and the properties of the spine
/// entry of each: the documents, and each other file of the spine, for example an SVG
/// drawing or an image with a fallback. Such a page has no cut and no text. The NCX and the
/// package document are no pages: a new book has its own.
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

/// The index of the first document of each full path in `items`, so that a lookup does
/// not read every document.
fn first_positions<'a>(items: impl IntoIterator<Item = &'a SourceItem>) -> HashMap<String, usize> {
    let mut positions = HashMap::new();
    for (index, item) in items.into_iter().enumerate() {
        positions.entry(item.full.clone()).or_insert(index);
    }
    positions
}

/// The index in `positions` ([`first_positions`]) of the document at `path`.
fn position_of(source: &Source, positions: &HashMap<String, usize>, path: &str) -> Option<usize> {
    let full = source
        .item_at(path)
        .map_or_else(|| path.to_owned(), |i| i.full.clone());
    positions.get(&full).copied()
}

impl<'a> Documents<'a> {
    fn new(source: &'a Source) -> Documents<'a> {
        let docs: Vec<(&'a SourceItem, bool, Option<String>, String)> = spine_pages(source)
            .into_iter()
            .map(|(item, linear, properties)| {
                let text = source
                    .data(&item.full)
                    .filter(|_| item.is_document() || item.is_svg())
                    .map(|d| decode_text_file(d))
                    .unwrap_or_default();
                (item, linear, properties, text)
            })
            .collect();
        let positions = first_positions(docs.iter().map(|(item, ..)| *item));
        Documents {
            source,
            docs,
            positions,
        }
    }

    fn index(&self, path: &str) -> Option<usize> {
        position_of(self.source, &self.positions, path)
    }
}

/// The table of contents of the EPUB `epub`, for the split sheet.
///
/// The documents are read one at a time, in the reading order: each one is decoded and
/// parsed into its canonical text only (`ChapterText::parse_for_reading`), the entries
/// that point into it take their places, and it goes before the next one. A book of
/// 100,000 entries in 2,000 documents held the
/// parsed text of every document, with the text as the file has it, and took more than
/// 1 GiB.
pub fn outline(epub: &[u8]) -> Result<Outline, ConvertError> {
    let source = Source::read(epub)?;
    let items = spine_pages(&source);
    let positions = first_positions(items.iter().map(|(item, ..)| *item));
    let mut flat = Vec::new();
    flatten(&source.toc, 0, &mut flat);
    // The document and the fragment of each entry, and the entries of each document.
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
    // For each entry in a document: the position in the text of its document, and the
    // words of the book before it.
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
    // The places (document, position in its text) where a splittable entry starts. A
    // later entry at the same place is not splittable: two books cannot start at one place
    // (`convert-same-place`), so the sheet does not offer it.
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

/// A place in a document where a new book starts.
#[derive(Debug, Clone, Default)]
struct Cut {
    /// The byte offset of the start tag of the element. 0 is the start of the document.
    offset: usize,
    /// The elements that are open at the cut, inside `body`: the name as written.
    open: Vec<String>,
    /// The start tags of these elements, without their IDs.
    reopen: Vec<String>,
}

/// What one pass over a document finds: the end of the start tag of `body`, the cuts at
/// the elements with the IDs of `wanted`, and the byte offset of every ID.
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
                        // The ID of `body` belongs to the piece at the top of the
                        // document, so a link or an entry that names it stays.
                        if let Some(id) = id {
                            if wanted.contains(id.as_str()) {
                                out.cuts.insert(id.clone(), Cut::default());
                            }
                            out.ids.push((range.start, id));
                        }
                    }
                    continue;
                }
                if let Some(id) = id {
                    if wanted.contains(id.as_str()) && !out.cuts.contains_key(&id) {
                        out.cuts.insert(
                            id.clone(),
                            Cut {
                                offset: range.start,
                                open: stack.iter().map(|(n, _)| n.clone()).collect(),
                                reopen: stack.iter().map(|(_, t)| t.clone()).collect(),
                            },
                        );
                    }
                    out.ids.push((range.start, id));
                }
                if !self_closing && !VOID.contains(&local.as_str()) {
                    let kept: Vec<(String, String)> = attrs
                        .iter()
                        .filter(|(n, _)| local_name(n) != "id")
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
    out
}

/// The part of a document from the cut `from` to the cut `to`. A cut gives two documents
/// with the path of the source document, one in each new book. The first one ends before
/// the cut element and closes the elements that are open there. The second one repeats
/// the document up to and including the start tag of `body`, and the start tags of the
/// open parent elements of the cut element without their `id`, so the CSS still applies.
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

/// One document of a new book.
struct Piece {
    doc: usize,
    starts_at_top: bool,
    ids: HashSet<String>,
    html: String,
}

/// The manifest properties of a content document that depend on its content: `svg`,
/// `mathml`, and `scripted` come and go with the content; `switch` and `remote-resources`
/// stay only if the document still holds them; `nav` and `cover-image` go. A new book holds
/// no script and no remote resource, so `Package::write` removes `scripted` and
/// `remote-resources` afterwards.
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

/// The manifest properties of a file of a new book that is not one of its documents: `nav`
/// and `cover-image` go.
fn file_properties(item: &SourceItem) -> Vec<String> {
    let properties = item.properties.iter();
    properties
        .filter(|p| *p != "nav" && *p != "cover-image")
        .cloned()
        .collect()
}

/// Cuts the EPUB `epub` into one EPUB 3 book for each part, in the order of `parts`.
/// The part of the book before the first part goes into no book. A part runs to the next
/// part in the order of the book, or to the end.
///
/// - A part starts at the element that its entry points to (the fragment), or at the start
///   of the document if the entry has no fragment or the document has no element with that
///   ID, so a part can start in the middle of a document (`piece`). Two parts at the same
///   place give the error `convert-same-place`.
/// - A cut at a block element keeps the canonical text: the text of the parts, joined
///   with a space, is the text of the source book from the first part. A cut at an inline
///   element puts a block boundary where the source had none.
/// - A page of the reading order that is no document, for example an SVG drawing, goes whole
///   into its part (`spine_pages`). A part can start at it.
/// - Each new book holds its documents and the files that they use: images, CSS, fonts,
///   linked pages that the reading order does not list, and the files that those pages and
///   the CSS and SVG files use, with the fallback of each (`write_part`).
/// - A document keeps its recorded narration (the attribute `media-overlay`): the SMIL file
///   with the narration of the texts of the new book (`overlay::kept`), and its audio.
/// - The package document keeps the folder and the name of the source package document.
///   The metadata: the title of the part, the authors of the source book, the languages of
///   the source book, its rendition properties, and the new UUID. The page progression direction is the direction
///   of the source book. The NCX is new, and a new book has no page list.
pub fn split(epub: &[u8], options: &SplitOptions) -> Result<Vec<Vec<u8>>, ConvertError> {
    if options.parts.is_empty() {
        return Err(ConvertError::Unsupported(
            // Not UI text: a detail of the converter, for developers.
            "a split needs one or more parts".into(),
        ));
    }
    let source = Source::read(epub)?;
    let docs = Documents::new(&source);
    let mut flat = Vec::new();
    flatten(&source.toc, 0, &mut flat);

    // The place of each part: the document and the ID.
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
            (doc, scan(&docs.docs[doc].3, &ids))
        })
        .collect();
    // Each part: (document, cut, index of the part).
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
            None => scan(&docs.docs[doc].3, &HashSet::new()).ids,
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
        let mut whole: HashSet<&str> = HashSet::new();
        for d in *doc..end_doc {
            let (item, _, _, html) = &docs.docs[d];
            if !item.is_document() {
                // A spine can name one page twice, and a book holds one file of it.
                if whole.insert(item.full.as_str()) {
                    pieces.push(Piece {
                        doc: d,
                        starts_at_top: true,
                        ids: HashSet::new(),
                        html: html.clone(),
                    });
                }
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
            write_part(&source, &docs, pieces, &options.parts[*k].book)?,
        ));
    }
    books.sort_by_key(|(k, _)| *k);
    Ok(books.into_iter().map(|(_, b)| b).collect())
}

/// Where a reference of a new book points: a document of the book keeps its path; a
/// document or a fragment of another book is gone, and the link loses its `href`. A link
/// without a fragment is gone too if the start of the document is in another book. The ID
/// of `body` belongs to the part at the start of the document. A fragment names the
/// element with that `id` (or `xml:id`); a fragment that no element of the source document
/// has keeps its `href`. A link to a page that is no document of the reading order stays:
/// the page is a file of each book that uses it (`take_files`).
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
            // A fragment that the source does not have either stays as it is.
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

/// Takes the files `wanted` into the files of a new book, and the files that those files
/// use, with the fallback of each. `taken` holds the paths that the book has. A document of
/// the reading order comes only from its piece.
fn take_files<'a>(
    source: &'a Source,
    spine_docs: &HashSet<&str>,
    mut wanted: Vec<String>,
    taken: &mut HashSet<String>,
    resources: &mut Vec<&'a SourceItem>,
) {
    while let Some(path) = wanted.pop() {
        let Some(item) = source.item_at(&path) else {
            continue;
        };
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
            wanted.extend(
                references(&text, &item.full, item.is_css())
                    .into_iter()
                    .map(|(p, _)| p),
            );
        }
        if let Some(f) = item.fallback.as_ref().and_then(|f| source.item(f)) {
            wanted.push(f.full.clone());
        }
        resources.push(item);
    }
}

fn write_part(
    source: &Source,
    docs: &Documents<'_>,
    mut pieces: Vec<Piece>,
    book: &NewBook,
) -> Result<Vec<u8>, ConvertError> {
    // The markup of each piece leaves the piece, and goes once it is rewritten, so the part
    // holds one copy of its documents, not two.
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
    // A document outside the reading order that no document of the book links to joins
    // the reading order: the links to it were in another book. It keeps its text.
    let mut linked: HashSet<String> = HashSet::new();
    for (p, html) in &rewritten {
        let full = full_of(p);
        linked.extend(
            references(html, full, false)
                .into_iter()
                .map(|(path, _)| path)
                .filter(|path| path != full),
        );
    }
    let mut items: Vec<Item> = Vec::new();
    let mut spine = Vec::new();
    let mut wanted: Vec<String> = Vec::new();
    let dir = directory(&source.opf).to_owned();
    for (p, html) in rewritten {
        let (item, linear, properties, text) = &docs.docs[p.doc];
        if !item.is_document()
            && let Some(f) = item.fallback.as_ref().and_then(|f| source.item(f))
        {
            wanted.push(f.full.clone());
        }
        wanted.extend(
            references(&html, &item.full, false)
                .into_iter()
                .map(|(path, _)| path),
        );
        spine.push(SpineRef {
            idref: item.id.clone(),
            linear: *linear || !linked.contains(item.full.as_str()),
            properties: properties.clone(),
        });
        // A page that is no document keeps its bytes, if no link of it changed.
        let whole = source
            .data(&item.full)
            .filter(|_| !item.is_document() && html == *text);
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
    // The files that the documents use, and the files that those files use.
    let mut taken: HashSet<String> = in_book.keys().map(|k| (*k).to_owned()).collect();
    let mut resources: Vec<&SourceItem> = Vec::new();
    take_files(source, &spine_docs, wanted, &mut taken, &mut resources);
    // The narration of the documents, with its audio files.
    let mut overlays: Vec<Overlay> = Vec::new();
    // The length of each SMIL file of the book in milliseconds. `None`: it narrates no text
    // of this book.
    let mut lengths: HashMap<&str, Option<u64>> = HashMap::new();
    let mut cut: HashMap<&str, String> = HashMap::new();
    let mut wanted: Vec<String> = Vec::new();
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
            let kept = overlay::kept(&text, &smil.full, &mut keep)?;
            wanted.push(smil.full.clone());
            wanted.extend(
                references(&kept, &smil.full, false)
                    .into_iter()
                    .map(|(path, _)| path),
            );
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
        // A linked page or a drawing can link to a chapter of another book. It keeps its
        // bytes, if no link of it changed.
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

/// The table of contents of a new book: the entries whose targets are in the book. An
/// entry whose target is not gives its place to its children.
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
            // A fragment that the document does not have points to the document.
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
