use ryn_text::text;
use std::collections::{HashMap, HashSet};

use ryn_formats::{ChapterText, Token, Tokenizer, decode_text_file, encode_text_file, local_name};
use ryn_parse::{escape, percent};
use sha2::{Digest, Sha256};

use super::refs::{NewPaths, Target, references, rewrite_css, rewrite_markup};
use super::source::{Source, SourceItem};
use super::{NewBook, overlay, rendition};
use crate::ConvertError;
use crate::epub_out::{
    Item, Metadata, Overlay, Package, SpineRef, TocEntry, attribute, media_type,
};
use crate::html::xml_text;
use crate::opf::{UsedIds, item_id};

#[derive(Debug, Clone, Default)]
pub struct MergeBook {
    pub epub: Vec<u8>,
    pub title: String,
    /// `None` takes the cover that the EPUB marks.
    pub cover: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Default)]
pub struct MergeOptions {
    pub book: NewBook,
    pub cover: Option<Vec<u8>>,
    /// If it is off, a page at the start of a book that holds only one image goes.
    pub cover_pages: bool,
}

pub(crate) fn is_cover_page(html: &str, full: &str) -> bool {
    let mut image: Option<String> = None;
    let mut more = false;
    references(html, full, false, &mut |path, _| {
        let lower = path.to_ascii_lowercase();
        let is_image = [".jpg", ".jpeg", ".png", ".gif", ".webp", ".svg"]
            .iter()
            .any(|e| lower.ends_with(e));
        if is_image {
            more |= image.get_or_insert_with(|| path.to_owned()) != path;
        }
    });
    image.is_some() && !more && one_picture_at_most(html) && ChapterText::parse(html).is_empty()
}

fn one_picture_at_most(html: &str) -> bool {
    let mut pictures = 0;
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

pub fn merge(books: &[MergeBook], options: &MergeOptions) -> Result<Vec<u8>, ConvertError> {
    merge_within(books, options, &NewPaths::new())
}

fn merge_within(
    books: &[MergeBook],
    options: &MergeOptions,
    new_paths: &NewPaths,
) -> Result<Vec<u8>, ConvertError> {
    if books.len() < 2 {
        return Err(ConvertError::Unsupported(
            // Not UI text: a detail of the converter, for developers.
            "a merge needs two or more books".into(),
        ));
    }
    let mut sources = books
        .iter()
        .map(|b| Source::read_with(&b.epub, new_paths))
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
    let mut ids = UsedIds::default();
    let mut stored: HashMap<[u8; 32], (String, String)> = HashMap::new();
    let mut languages = Vec::new();
    let mut classes = Metadata::default();
    let lang = sources
        .iter()
        .flat_map(|s| s.languages.first())
        .next()
        .cloned();

    // The merge moves the bytes of these files after the loop, so it holds one copy of a large
    // image or font, not two.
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
        let mut alias: HashMap<String, (String, String)> = HashMap::new();
        let mut emitted: Vec<(&SourceItem, String, String)> = Vec::new();
        let mut id_map: HashMap<String, String> = HashMap::new();
        // A manifest can list one file twice: the first item is the file, and the ID of a later
        // item names it too.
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
                    let id = item_id(&format!("b{number}-{}", item.id), &mut ids);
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
        let mut resolve = |path: &str, fragment: Option<&str>| -> Target {
            let Some(path) = path.strip_prefix(prefix.as_str()) else {
                return Target::Keep;
            };
            let full = source
                .item_at(path)
                .map_or_else(|| path.to_owned(), |i| i.full.clone());
            if dropped.contains(&full) {
                Target::Gone
            } else if let Some((to, _)) = alias.get(&full)
                && new_paths.left() > 0
            {
                Target::Moved(to.clone(), fragment.map(str::to_owned))
            } else {
                Target::Keep
            }
        };
        let rewrite = !alias.is_empty() || dropped.len() > usize::from(source.ncx.is_some());
        let mut lengths: HashMap<&str, u64> = HashMap::new();
        for (item, new_full, id) in &emitted {
            let rewritten = if rewrite && item.is_smil() {
                let text = decode_text_file(source.data(&item.full).map_or(&[][..], |d| d));
                let mut keep =
                    |path: &str, fragment: Option<&str>| resolve(path, fragment) != Target::Gone;
                let Some(kept) = overlay::kept(&text, new_full, &mut keep, new_paths) else {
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
                new_paths.count(&text, &changed);
                (changed != text).then(|| encode_text_file(changed))
            } else {
                None
            };
            if item.is_smil() {
                lengths
                    .entry(&item.full)
                    .or_insert_with(|| source.overlay_length(item));
            }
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
                        let id = item_id(&format!("cover-image-{number}"), &mut ids);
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
                let id = item_id(&format!("cover-page-{number}"), &mut ids);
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
                let id = item_id("cover", &mut ids);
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

#[cfg(test)]
#[path = "merge_long_path_in_many_pages_tests.rs"]
mod long_path_in_many_pages_tests;

#[cfg(test)]
#[path = "merge_many_items_of_one_id_tests.rs"]
mod many_items_of_one_id_tests;
