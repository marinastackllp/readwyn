//! Joins several EPUB books into one EPUB 3 book.

use ryn_text::text;
use std::collections::{HashMap, HashSet};

use ryn_formats::{ChapterText, Token, Tokenizer, decode_text_file, encode_text_file, local_name};
use ryn_parse::{escape, percent};
use sha2::{Digest, Sha256};

use super::refs::{Target, references, rewrite_css, rewrite_markup};
use super::source::{Source, SourceItem};
use super::{NewBook, overlay, rendition};
use crate::ConvertError;
use crate::epub_out::{
    Item, Metadata, Overlay, Package, SpineRef, TocEntry, attribute, media_type,
};
use crate::html::xml_text;

#[derive(Debug, Clone, Default)]
pub struct MergeBook {
    pub epub: Vec<u8>,
    /// The label of the entry of the book in the table of contents.
    pub title: String,
    /// The image of the cover page of the book. Without it, the cover that the EPUB
    /// marks.
    pub cover: Option<Vec<u8>>,
}

/// The choices of the merge sheet.
#[derive(Debug, Clone, Default)]
pub struct MergeOptions {
    pub book: NewBook,
    pub cover: Option<Vec<u8>>,
    /// "Start each book with its cover": each book starts with a page with its cover.
    /// Off, a page at the start of a book that holds only one image goes.
    pub cover_pages: bool,
}

/// A valid XML ID that no other item has.
fn unique_id(wanted: &str, used: &mut HashSet<String>) -> String {
    let mut base: String = wanted
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, '_' | '-' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if !base.starts_with(|c: char| c.is_alphabetic() || c == '_') {
        base.insert(0, '_');
    }
    let mut id = base.clone();
    let mut n = 1;
    while !used.insert(id.clone()) {
        n += 1;
        id = format!("{base}-{n}");
    }
    id
}

/// A page with nothing but one image: a cover page. It has no canonical text, it names one
/// image file, and it shows one picture (`one_picture_at_most`). A page of several images
/// is a page of the book, for example of an art book or a scanned book.
pub(crate) fn is_cover_page(html: &str, full: &str) -> bool {
    let images: HashSet<String> = references(html, full, false)
        .into_iter()
        .map(|(path, _)| path)
        .filter(|path| {
            let lower = path.to_ascii_lowercase();
            [".jpg", ".jpeg", ".png", ".gif", ".webp", ".svg"]
                .iter()
                .any(|e| lower.ends_with(e))
        })
        .collect();
    images.len() == 1 && one_picture_at_most(html) && ChapterText::parse(html).is_empty()
}

/// True if a page has one picture or none, and no film, sound, or other embedded page. A
/// page can show its one image with CSS, so it can have no picture element. An `svg` and
/// the first `image` in it are one picture.
fn one_picture_at_most(html: &str) -> bool {
    let mut pictures = 0;
    // An `svg` is open that has no `image` yet.
    let mut empty_svg = false;
    for token in Tokenizer::new(html) {
        match token {
            Token::Start {
                name, self_closing, ..
            } => match local_name(name).as_str() {
                "svg" if !empty_svg => {
                    pictures += 1;
                    empty_svg = !self_closing;
                }
                "image" if empty_svg => empty_svg = false,
                "img" | "image" | "object" => pictures += 1,
                "audio" | "video" | "embed" | "iframe" => return false,
                _ => {}
            },
            Token::End { name } if local_name(name) == "svg" => empty_svg = false,
            _ => {}
        }
    }
    pictures <= 1
}

fn hash(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn cover_page(title: &str, image: &str, lang: Option<&str>) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\"",
    );
    if let Some(lang) = lang {
        // The language comes from a source book: it is escaped like any value of a book.
        attribute("xml:lang", lang, &mut out);
        attribute("lang", lang, &mut out);
    }
    out.push_str(">\n<head>\n<meta charset=\"utf-8\"/>\n<title>");
    escape::write_text(&xml_text(title), &mut out);
    // Not UI text: a text of the converted book file, not of the UI.
    out.push_str("</title>\n<style>html, body { margin: 0; padding: 0; height: 100%; text-align: center; } img { max-width: 100%; max-height: 100%; }</style>\n</head>\n<body epub:type=\"cover\">\n<img src=\"");
    out.push_str(&percent::encode_file_path(image));
    out.push_str("\" alt=\"\"/>\n</body>\n</html>\n");
    out
}

/// Joins `books` (two or more) into one EPUB 3 book:
///
/// - Each source book keeps all its files in its own folder, `book-1/`, `book-2/`, and so
///   on, with the paths of its archive under it. No two paths collide, the relative links
///   of a book stay valid, and the CSS of a book stays with its documents.
/// - A file that the manifest of a source book lists twice (two items, one path) is one
///   item: the first one. The ID of the other item names it too, in the spine and in a
///   fallback.
/// - An image or a font with the same bytes in two books is stored once, at the place of
///   the first book that has it. The references of the later books point to it
///   (`ryn_formats::refs`).
/// - The package document is `content.opf` at the root of the archive. The manifest keeps
///   the media type, the properties, and the fallback of each item, except the properties
///   `nav` and `cover-image`. An item ID gets the prefix `b<n>-`.
/// - A document keeps its recorded narration (the attribute `media-overlay`), with the
///   length of each SMIL file and of the whole narration. A text that goes takes its
///   narration with it (`overlay::kept`). The class of the active text is the one of the
///   first book with a narration, because a package has one.
/// - The spine is the spine of each book in order, with `linear` and the spine properties
///   of each item. A rendition property that all books have is one of the merged book, and
///   each other one goes to the pages of its book (`rendition::of_page`). The page progression direction is the direction of the first book. A
///   book without a document in its spine stops the merge with an error.
/// - The table of contents has one book entry for each source book, labelled with
///   [`MergeBook::title`], with the table of that book under it (`book_toc`); the NCX has
///   the same entries. A book entry points to the first linear document of its book, or
///   to its cover page. The merged book has no page list.
/// - The navigation document and the NCX of a source book go. A navigation document in
///   the spine of its book stays as a content document without the property `nav`. A link
///   to a removed file loses its `href`.
/// - With [`MergeOptions::cover_pages`], each book starts with a page that holds its cover:
///   `cover-<n>.xhtml` at the root, with an `img` with an empty `alt` and no text, so it
///   adds no canonical text. The image is [`MergeBook::cover`], else the cover that the EPUB
///   marks; if no stored image has its bytes, it is a new file `cover-<n>.<ext>` at the
///   root. A book without a cover gets no cover page. A book whose first spine document is
///   already a cover page (`is_cover_page`) keeps it and gets no second one. Without the
///   option, a cover page at the start of a book goes.
/// - The cover of the new book ([`MergeOptions::cover`]) is the `cover-image` item: the
///   item of a source book with its bytes, else a new file `cover.<ext>`.
pub fn merge(books: &[MergeBook], options: &MergeOptions) -> Result<Vec<u8>, ConvertError> {
    if books.len() < 2 {
        return Err(ConvertError::Unsupported(
            // Not UI text: a detail of the converter, for developers.
            "a merge needs two or more books".into(),
        ));
    }
    let mut sources = books
        .iter()
        .map(|b| Source::read(&b.epub))
        .collect::<Result<Vec<_>, _>>()?;
    let mut package = Package {
        dir: String::new(),
        opf_name: "content.opf".into(),
        page_progression: sources[0].page_progression.clone(),
        ..Package::default()
    };
    let shared = rendition::common(&sources);
    // A new cover page names no size, and each page of a fixed layout must name one.
    let cover_properties = shared
        .contains(&("rendition:layout", "pre-paginated"))
        .then(|| "rendition:layout-reflowable".to_owned());
    let mut ids: HashSet<String> = HashSet::new();
    // The new full path of each image and font, by its bytes.
    let mut stored: HashMap<[u8; 32], (String, String)> = HashMap::new();
    let mut languages = Vec::new();
    // The class names of the narration, for the metadata of the merged book.
    let mut classes = Metadata::default();
    let lang = sources
        .iter()
        .flat_map(|s| s.languages.first())
        .next()
        .cloned();

    // The files that keep their bytes: the source book, the index of the item of the merged
    // book, and the full path in the source. The merge moves each one, so it holds one
    // copy of a large image or font, not two.
    let mut moves: Vec<(usize, usize, String)> = Vec::new();
    for (n, (book, source)) in books.iter().zip(&sources).enumerate() {
        let number = n + 1;
        let prefix = format!("book-{number}/");
        languages.extend(source.languages.iter().cloned());
        let spine = source.spine_items();
        let leading_cover = spine.first().is_some_and(|(_, item)| {
            item.is_document()
                && source
                    .data(&item.full)
                    .is_some_and(|d| is_cover_page(&decode_text_file(d), &item.full))
        });
        let mut dropped: HashSet<String> = HashSet::new();
        if let Some(ncx) = &source.ncx {
            dropped.insert(ncx.clone());
        }
        if let Some(nav) = &source.nav
            && !spine.iter().any(|(_, i)| &i.full == nav)
        {
            dropped.insert(nav.clone());
        }
        if leading_cover && !options.cover_pages {
            dropped.insert(spine[0].1.full.clone());
        }
        // A SMIL file whose documents all go goes with them.
        let narrations = |gone: bool| {
            let items = source.items.iter();
            items
                .filter(|item| dropped.contains(&item.full) == gone)
                .filter_map(|item| source.overlay(item))
                .map(|smil| &smil.full)
                .collect::<HashSet<_>>()
        };
        let silent: Vec<String> = narrations(true)
            .difference(&narrations(false))
            .map(|full| (*full).clone())
            .collect();
        dropped.extend(silent);
        // The images and fonts that another book already stores.
        let mut alias: HashMap<String, (String, String)> = HashMap::new();
        let mut emitted: Vec<(&SourceItem, String, String)> = Vec::new();
        let mut id_map: HashMap<String, String> = HashMap::new();
        // The new ID of each file. A manifest can list one file twice: the first item
        // is the file, and the ID of a later item names it too.
        let mut by_full: HashMap<&str, String> = HashMap::new();
        for item in &source.items {
            if dropped.contains(&item.full) {
                continue;
            }
            if let Some(id) = by_full.get(item.full.as_str()) {
                id_map.insert(item.id.clone(), id.clone());
                continue;
            }
            let Some(data) = source.data(&item.full) else {
                continue;
            };
            let new_full = format!("{prefix}{}", item.full);
            let h = item.is_shared_kind().then(|| hash(data));
            let id = match h.as_ref().and_then(|h| stored.get(h)).cloned() {
                Some((full, id)) => {
                    alias.insert(item.full.clone(), (full, id.clone()));
                    id
                }
                None => {
                    let id = unique_id(&format!("b{number}-{}", item.id), &mut ids);
                    if let Some(h) = h {
                        stored.insert(h, (new_full.clone(), id.clone()));
                    }
                    emitted.push((item, new_full, id.clone()));
                    id
                }
            };
            id_map.insert(item.id.clone(), id.clone());
            by_full.insert(&item.full, id);
        }
        // The references are read at the new place of each file, so a path that does
        // not start with the folder of the book points out of the book.
        let mut resolve = |path: &str, fragment: Option<&str>| -> Target {
            let Some(path) = path.strip_prefix(prefix.as_str()) else {
                return Target::Keep;
            };
            let full = source
                .item_at(path)
                .map_or_else(|| path.to_owned(), |i| i.full.clone());
            if dropped.contains(&full) {
                Target::Gone
            } else if let Some((to, _)) = alias.get(&full) {
                Target::Moved(to.clone(), fragment.map(str::to_owned))
            } else {
                Target::Keep
            }
        };
        let rewrite = !alias.is_empty() || dropped.len() > usize::from(source.ncx.is_some());
        // The length of the narration of each SMIL file of the merged book.
        let mut lengths: HashMap<&str, u64> = HashMap::new();
        for (item, new_full, id) in &emitted {
            let rewritten = if rewrite && item.is_smil() {
                let text = decode_text_file(source.data(&item.full).map_or(&[][..], |d| d));
                let mut keep =
                    |path: &str, fragment: Option<&str>| resolve(path, fragment) != Target::Gone;
                let Some(kept) = overlay::kept(&text, new_full, &mut keep) else {
                    continue;
                };
                (kept != text).then(|| {
                    lengths.insert(&item.full, overlay::length(&kept, new_full));
                    encode_text_file(kept)
                })
            } else if rewrite && (item.is_document() || item.is_svg() || item.is_css()) {
                let text = decode_text_file(source.data(&item.full).map_or(&[][..], |d| d));
                let changed = if item.is_css() {
                    rewrite_css(&text, new_full, new_full, &mut resolve)
                } else {
                    rewrite_markup(&text, new_full, new_full, &mut resolve)
                };
                (changed != text).then(|| encode_text_file(changed))
            } else {
                None
            };
            if item.is_smil() {
                lengths
                    .entry(&item.full)
                    .or_insert_with(|| source.overlay_length(item));
            }
            // A file that keeps its bytes moves into the merged book after the loop, when
            // no part of the merge reads the sources any more.
            let data = match rewritten {
                Some(data) => data,
                None => {
                    moves.push((n, package.items.len(), item.full.clone()));
                    Vec::new()
                }
            };
            package.items.push(Item {
                id: id.clone(),
                href: new_full.clone(),
                media_type: item.media_type.clone(),
                properties: item
                    .properties
                    .iter()
                    .filter(|p| *p != "nav" && *p != "cover-image")
                    .cloned()
                    .collect(),
                fallback: item.fallback.as_ref().and_then(|f| id_map.get(f).cloned()),
                data,
            });
        }

        let narrated = package.overlays.len();
        for (item, _, id) in &emitted {
            if let Some(smil) = source.overlay(item)
                && let Some(smil_id) = id_map.get(&smil.id)
                && let Some(&milliseconds) = lengths.get(smil.full.as_str())
            {
                package.overlays.push(Overlay {
                    document: id.clone(),
                    smil: smil_id.clone(),
                    milliseconds,
                });
            }
        }
        if package.overlays.len() > narrated {
            overlay::add_classes(&mut classes, source);
        }

        // The spine of the book, with its cover page first.
        let mut first_doc: Option<String> = None;
        if options.cover_pages && !leading_cover {
            let image = book.cover.clone().or_else(|| source.cover_bytes().cloned());
            if let Some(image) = image.filter(|i| ryn_formats::image_extension(i).is_some()) {
                let h = hash(&image);
                let image_full = match stored.get(&h) {
                    Some((full, _)) => full.clone(),
                    None => {
                        let ext = ryn_formats::image_extension(&image).unwrap_or("jpg");
                        let full = format!("cover-{number}.{ext}");
                        let id = unique_id(&format!("cover-image-{number}"), &mut ids);
                        stored.insert(h, (full.clone(), id.clone()));
                        package.items.push(Item {
                            id,
                            media_type: media_type(&full, &image),
                            href: full.clone(),
                            properties: Vec::new(),
                            fallback: None,
                            data: image,
                        });
                        full
                    }
                };
                let page_full = format!("cover-{number}.xhtml");
                let id = unique_id(&format!("cover-page-{number}"), &mut ids);
                package.items.push(Item {
                    id: id.clone(),
                    href: page_full.clone(),
                    media_type: "application/xhtml+xml".into(),
                    properties: Vec::new(),
                    fallback: None,
                    data: cover_page(&book.title, &image_full, lang.as_deref()).into_bytes(),
                });
                package.spine.push(SpineRef {
                    idref: id,
                    linear: true,
                    properties: cover_properties.clone(),
                });
                first_doc = Some(page_full);
            }
        }
        let mut own = source.rendition.clone();
        own.retain(|r| !shared.contains(r));
        let mut documents: HashSet<String> = HashSet::new();
        for (s, item) in &spine {
            if dropped.contains(&item.full) {
                continue;
            }
            let Some(id) = id_map.get(&item.id) else {
                continue;
            };
            let full = format!("{prefix}{}", item.full);
            documents.insert(full.clone());
            if first_doc.is_none() && s.linear {
                first_doc = Some(full.clone());
            }
            package.spine.push(SpineRef {
                idref: id.clone(),
                linear: s.linear,
                properties: rendition::of_page(s.properties.as_deref(), &own),
            });
        }
        let Some(first) = first_doc.or_else(|| documents.iter().min().cloned()) else {
            return Err(ConvertError::corrupt(text!(
                "convert-no-spine-document",
                title = book.title.as_str()
            )));
        };
        let children = book_toc(&source.toc, &prefix, &documents, source);
        package.toc.push(TocEntry {
            label: book.title.clone(),
            href: first,
            children,
        });
    }

    // Two items of one book can name the same file: the second gets a copy of the bytes
    // that the first took.
    let mut taken: HashMap<(usize, String), usize> = HashMap::new();
    for (n, at, full) in moves {
        let data = match taken.get(&(n, full.clone())) {
            Some(&earlier) => package
                .items
                .get(earlier)
                .map(|item| item.data.clone())
                .unwrap_or_default(),
            None => {
                taken.insert((n, full.clone()), at);
                sources
                    .get_mut(n)
                    .and_then(|source| source.take_data(&full))
                    .unwrap_or_default()
            }
        };
        if let Some(item) = package.items.get_mut(at) {
            item.data = data;
        }
    }
    drop(sources);

    if let Some(cover) = options
        .cover
        .as_ref()
        .filter(|c| ryn_formats::image_extension(c).is_some())
    {
        let id = match stored.get(&hash(cover)) {
            Some((_, id)) => id.clone(),
            None => {
                let ext = ryn_formats::image_extension(cover).unwrap_or("jpg");
                // Not UI text: a name or a key inside the converted book file.
                let full = format!("cover.{ext}");
                let id = unique_id("cover", &mut ids);
                package.items.push(Item {
                    id: id.clone(),
                    media_type: media_type(&full, cover),
                    href: full,
                    properties: Vec::new(),
                    fallback: None,
                    data: cover.clone(),
                });
                id
            }
        };
        package.cover = Some(id);
    }
    package.metadata = super::metadata(&options.book, &languages, &shared);
    package.metadata.properties.append(&mut classes.properties);
    package.write()
}

/// The table of contents of one source book in the merged book. An entry whose target
/// is not a document of the book gives its place to its children. A heading, which points to
/// the first entry under it, points to the first one that stays.
fn book_toc(
    entries: &[TocEntry],
    prefix: &str,
    documents: &HashSet<String>,
    source: &Source,
) -> Vec<TocEntry> {
    let mut out = Vec::new();
    for e in entries {
        let children = book_toc(&e.children, prefix, documents, source);
        let (path, fragment) = source.split_href(&e.href);
        let path = source
            .item_at(path)
            .map_or_else(|| path.to_owned(), |i| i.full.clone());
        let full = format!("{prefix}{path}");
        if documents.contains(&full) {
            // A fragment that the document does not have points to the document.
            let fragment = fragment.filter(|f| source.has_id(&path, f));
            out.push(TocEntry {
                label: e.label.clone(),
                href: match fragment {
                    Some(f) => format!("{full}#{f}"),
                    None => full,
                },
                children,
            });
        } else if e.children.first().is_some_and(|c| c.href == e.href)
            && let Some(first) = children.first()
        {
            out.push(TocEntry {
                label: e.label.clone(),
                href: first.href.clone(),
                children,
            });
        } else {
            out.extend(children);
        }
    }
    out
}

#[cfg(test)]
#[path = "merge_active_content_tests.rs"]
mod active_content_tests;

#[cfg(test)]
#[path = "merge_clean_names_tests.rs"]
mod clean_names_tests;

#[cfg(test)]
#[path = "merge_first_page_of_pictures_tests.rs"]
mod first_page_of_pictures_tests;
