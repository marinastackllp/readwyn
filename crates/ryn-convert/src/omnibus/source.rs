//! Reads an EPUB (version 2 or 3) for merge and split: the files, the manifest, the
//! spine, and the table of contents. It changes nothing but the path of a file that is
//! not clean, and the references to it (`clean_names`).

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};

use ryn_formats::overlay::clock_value;
use ryn_formats::refs::Renamed;
use ryn_formats::{
    Token, Tokenizer, decode_text_file, encode_text_file, is_binary_document, is_html_document,
    local_name, resolve_href,
};
use sha1::{Digest, Sha1};

use super::refs::{rewrite_css, rewrite_markup};
use super::rendition::{self, Rendition};
use crate::ConvertError;
use crate::epub_out::{self, TocEntry, media_type, split_reference};
use crate::mobi6::MAX_TOC_ENTRIES;
use crate::opf::{self, Paths};
use crate::xml::{self, XmlElement};

#[derive(Debug, Clone)]
pub(crate) struct SourceItem {
    pub id: String,
    /// The full path in the archive.
    pub full: String,
    /// The media type of the file, not always the one of the manifest ([`item_media_type`]).
    pub media_type: String,
    pub properties: Vec<String>,
    pub fallback: Option<String>,
    /// The ID of the item of the SMIL file with the narration of the document.
    pub media_overlay: Option<String>,
}

impl SourceItem {
    pub fn is_document(&self) -> bool {
        self.media_type == "application/xhtml+xml" || self.media_type == "text/html"
    }

    pub fn is_svg(&self) -> bool {
        self.media_type == "image/svg+xml"
    }

    pub fn is_css(&self) -> bool {
        self.media_type == "text/css"
    }

    /// A SMIL file: the narration of documents (EPUB 3 media overlays).
    pub fn is_smil(&self) -> bool {
        self.media_type == "application/smil+xml"
    }

    /// An old book can give its NCX another media type, for example `text/xml`.
    fn may_be_ncx(&self) -> bool {
        self.media_type == "application/x-dtbncx+xml"
            || !(self.is_document()
                || self.is_svg()
                || self.is_shared_kind()
                || self.properties.iter().any(|p| p == "nav"))
    }

    /// A font by its media type.
    pub fn is_font(&self) -> bool {
        let m = self.media_type.as_str();
        m.starts_with("font/")
            || m.starts_with("application/font")
            || m.starts_with("application/x-font")
            || m == "application/vnd.ms-opentype"
    }

    /// An image or a font: a file that two books can share.
    pub fn is_shared_kind(&self) -> bool {
        let m = self.media_type.as_str();
        (m.starts_with("image/") && m != "image/svg+xml") || self.is_font()
    }
}

#[derive(Debug, Clone)]
pub(crate) struct SourceSpine {
    pub idref: String,
    pub linear: bool,
    pub properties: Option<String>,
}

#[derive(Debug)]
pub(crate) struct Source {
    pub files: BTreeMap<String, Vec<u8>>,
    pub opf: String,
    pub items: Vec<SourceItem>,
    pub spine: Vec<SourceSpine>,
    /// The table of contents: the entries of the navigation document, else (no navigation
    /// document, or no entry in it) the entries of the NCX. Each href is a full path, with
    /// `#` and the decoded fragment if it has one.
    pub toc: Vec<TocEntry>,
    pub languages: Vec<String>,
    pub page_progression: Option<String>,
    /// The ID of the cover image item.
    pub cover: Option<String>,
    /// The length of the narration of each SMIL file in milliseconds, by its item ID, as the
    /// package gives it (`media:duration`).
    overlay_lengths: HashMap<String, u64>,
    /// The names of the CSS classes of the text that the narration reads
    /// (`media:active-class` and `media:playback-active-class`), each with its property.
    pub overlay_classes: Vec<(String, String)>,
    /// The rendition properties of the whole book.
    pub rendition: Vec<Rendition>,
    /// The full path of the EPUB 3 navigation document.
    pub nav: Option<String>,
    /// The full path of the NCX.
    pub ncx: Option<String>,
    /// The front pages of the book: the cover, the title page, and the dedication, as the
    /// guide of the package and the landmarks of the navigation document name them. Each
    /// is the item ID of its document, with the fragment of the reference if it has one.
    front_pages: HashSet<(String, Option<String>)>,
    /// The paths of `files` by their lowercase path.
    paths: Paths,
    /// The index in `items` of the first item of each ID, of each full path, and of each
    /// full path in ASCII lowercase: a lookup does not read the whole manifest, so a book
    /// of many files takes linear time.
    by_id: HashMap<String, usize>,
    by_full: HashMap<String, usize>,
    by_lower: HashMap<String, usize>,
    /// The element IDs of each document that [`Source::has_id`] read, by its path in the
    /// archive.
    ids: RefCell<HashMap<String, HashSet<String>>>,
}

/// The folder of a full path, and the full path of an href, as the rewrite of the
/// references reads them (`ryn_formats::refs`).
pub(crate) use ryn_formats::refs::{directory, full_href};

/// Gives each file of the manifest whose path is not clean a clean path
/// (`ryn_formats::clean_archive_path`), or a twin of it if another file has that path
/// (`ryn_formats::twin_path`). The references of the documents, the SVG files, the style
/// sheets, the SMIL files, and the NCX, the entries of the table of contents, and the paths
/// of the navigation document and the NCX follow. So a book that the merge or the split
/// writes has no file name that hides letters, shows them in a false order, or breaks a line.
fn clean_names(
    files: &mut BTreeMap<String, Vec<u8>>,
    items: &mut [SourceItem],
    toc: &mut [TocEntry],
    nav: &mut Option<String>,
    ncx: &mut Option<String>,
) {
    let mut taken: HashSet<String> = files.keys().map(|k| k.to_ascii_lowercase()).collect();
    let present = items
        .iter()
        .map(|item| item.full.as_str())
        .filter(|full| files.contains_key(*full));
    let renamed = Renamed::clean(present, &mut taken);
    if renamed.is_empty() {
        return;
    }
    // A reference in another ASCII case finds the file too, as `Source::item_at` finds it.
    let mut resolve = |path: &str, fragment: Option<&str>| renamed.target(path, fragment);
    for item in items.iter() {
        let markup = item.is_document()
            || item.is_svg()
            || item.is_smil()
            || item.media_type == "application/x-dtbncx+xml";
        if !markup && !item.is_css() {
            continue;
        }
        let Some(bytes) = files.get_mut(&item.full) else {
            continue;
        };
        let text = decode_text_file(bytes.as_slice());
        let new = renamed.get_exact(&item.full).unwrap_or(&item.full);
        let changed = if markup {
            rewrite_markup(&text, &item.full, new, &mut resolve)
        } else {
            rewrite_css(&text, &item.full, new, &mut resolve)
        };
        if changed != text {
            *bytes = encode_text_file(changed);
        }
    }
    for (old, new) in renamed.iter() {
        if let Some(bytes) = files.remove(old) {
            files.insert(new.clone(), bytes);
        }
    }
    for item in items.iter_mut() {
        if let Some(new) = renamed.get_exact(&item.full) {
            item.full = new.clone();
        }
    }
    for path in [nav.as_mut(), ncx.as_mut()].into_iter().flatten() {
        if let Some(new) = renamed.get_exact(path.as_str()) {
            *path = new.clone();
        }
    }
    rename_toc(toc, &renamed);
}

/// The entries of `toc` with the new path of each renamed file ([`clean_names`]).
fn rename_toc(toc: &mut [TocEntry], renamed: &Renamed) {
    for entry in toc {
        // A file name can hold `#` ([`split_reference`]).
        let (path, fragment) = split_reference(&entry.href, |p| renamed.get_exact(p).is_some());
        if let Some(new) = renamed.get_exact(path) {
            entry.href = match fragment {
                Some(fragment) => format!("{new}#{fragment}"),
                None => new.clone(),
            };
        }
        rename_toc(&mut entry.children, renamed);
    }
}

/// The media type of the manifest item `full`, in lowercase and without parameters. A
/// document that the reader shows (`ryn_formats::is_html_document`) is XHTML, also if the
/// manifest gives it another type (`application/xml`) or none; `text/html` stays. So a merge
/// and a split know each chapter, and the new book names it with a type of EPUB 3. A file
/// of binary bytes is no document.
fn item_media_type(declared: Option<&str>, full: &str, data: Option<&Vec<u8>>) -> String {
    let declared = declared.unwrap_or("application/octet-stream");
    let essence = declared.split(';').next().unwrap_or_default();
    let media_type = essence.trim().to_ascii_lowercase();
    if media_type != "text/html"
        && is_html_document(&media_type, full)
        && !data.is_some_and(|data| is_binary_document(data))
    {
        return "application/xhtml+xml".to_owned();
    }
    media_type
}

fn join_fragment(path: String, fragment: Option<String>) -> String {
    match fragment {
        Some(f) => format!("{path}#{f}"),
        None => path,
    }
}

impl Source {
    pub fn read(bytes: &[u8]) -> Result<Source, ConvertError> {
        // Only the files that the book names: an entry that the manifest does not list
        // is not decompressed.
        let mut files = opf::read_listed(bytes)?;
        opf::check_drm(&files)?;
        let paths = Paths::new(&files);
        let opf_full =
            // Not UI text: a detail of the converter, for developers.
            opf::opf_path(&files).ok_or_else(|| ConvertError::corrupt("no package document"))?;
        let (opf_full, opf_bytes) = paths
            .get(&files, &opf_full)
            .map(|(k, v)| (k.clone(), v.clone()))
            // Not UI text: a detail of the converter, for developers.
            .ok_or_else(|| ConvertError::corrupt("no package document"))?;
        let doc = xml::parse(&decode_text_file(&opf_bytes));
        let package = doc
            .find("package")
            // Not UI text: a detail of the converter, for developers.
            .ok_or_else(|| ConvertError::corrupt("no package element"))?;
        let base = directory(&opf_full).to_owned();

        let mut items = Vec::new();
        if let Some(manifest) = package.find("manifest") {
            for e in manifest.elements().filter(|e| e.local() == "item") {
                let (Some(id), Some(href)) = (e.attr("id"), e.attr("href")) else {
                    continue;
                };
                let full = resolve_href(&base, href);
                // One map of the folded paths: a manifest of many items that name no file
                // of the archive costs one lookup for each item, not a search of all files.
                let (full, data) = match paths.get(&files, &full) {
                    Some((name, data)) => (name.clone(), Some(data)),
                    None => (full, None),
                };
                items.push(SourceItem {
                    id: id.trim().to_owned(),
                    media_type: item_media_type(e.attr("media-type"), &full, data),
                    full,
                    properties: e
                        .attr("properties")
                        .unwrap_or("")
                        .split_whitespace()
                        .map(str::to_owned)
                        .collect(),
                    fallback: e.attr("fallback").map(|f| f.trim().to_owned()),
                    media_overlay: e.attr("media-overlay").map(|o| o.trim().to_owned()),
                });
            }
        }
        // An image or a font of the archive that the manifest forgot is an item too, so
        // a merge and a split keep it.
        let listed: HashSet<String> = items.iter().map(|i| i.full.to_ascii_lowercase()).collect();
        let mut used_ids: HashSet<String> = items.iter().map(|i| i.id.clone()).collect();
        let mut n = 0;
        for (path, data) in opf::unlisted_resources(&files, &listed) {
            let id = loop {
                n += 1;
                let id = format!("unlisted-{n}");
                if used_ids.insert(id.clone()) {
                    break id;
                }
            };
            items.push(SourceItem {
                id,
                full: path.clone(),
                media_type: media_type(path, data),
                properties: Vec::new(),
                fallback: None,
                media_overlay: None,
            });
        }
        let ids: HashSet<&str> = items.iter().map(|i| i.id.as_str()).collect();
        let spine_el = package.find("spine");
        let spine: Vec<SourceSpine> = spine_el
            .map(|s| {
                s.elements()
                    .filter(|e| e.local() == "itemref")
                    .filter_map(|e| {
                        Some(SourceSpine {
                            idref: e.attr("idref")?.trim().to_owned(),
                            linear: e.attr("linear").map(str::trim) != Some("no"),
                            properties: e.attr("properties").map(str::to_owned),
                        })
                    })
                    .filter(|s| ids.contains(s.idref.as_str()))
                    .collect()
            })
            .unwrap_or_default();
        let page_progression = spine_el
            .and_then(|s| s.attr("page-progression-direction"))
            .map(str::to_owned);

        let metadata = package.find("metadata");
        let languages = metadata
            .map(|m| {
                m.descendants()
                    .into_iter()
                    .filter(|e| e.local() == "language")
                    .map(|e| e.text())
                    .filter(|l| !l.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let cover = items
            .iter()
            .find(|i| i.properties.iter().any(|p| p == "cover-image"))
            .map(|i| i.id.clone())
            .or_else(|| {
                let id = metadata?
                    .descendants()
                    .into_iter()
                    .find(|e| e.local() == "meta" && e.attr("name") == Some("cover"))?
                    .attr("content")?
                    .trim()
                    .to_owned();
                items
                    .iter()
                    .find(|i| i.id == id && i.media_type.starts_with("image/"))
                    .map(|i| i.id.clone())
            });

        let (overlay_lengths, overlay_classes) = narration(metadata);

        let mut nav = items
            .iter()
            .find(|i| i.properties.iter().any(|p| p == "nav"))
            .map(|i| i.full.clone());
        let mut ncx = spine_el
            .and_then(|s| s.attr("toc"))
            .and_then(|id| items.iter().find(|i| i.id == id.trim()))
            .filter(|i| i.may_be_ncx())
            .or_else(|| {
                items
                    .iter()
                    .find(|i| i.media_type == "application/x-dtbncx+xml")
            })
            .map(|i| i.full.clone());

        let nav_doc = nav
            .as_ref()
            .and_then(|nav| paths.get(&files, nav))
            .map(|(_, bytes)| xml::parse(&decode_text_file(bytes)));
        let mut toc = Vec::new();
        if let Some(nav) = &nav
            && let Some(doc) = &nav_doc
        {
            toc = nav_toc(doc, nav);
        }
        if toc.is_empty()
            && let Some(ncx) = &ncx
            && let Some((_, bytes)) = paths.get(&files, ncx)
        {
            toc = ncx_toc(&xml::parse(&decode_text_file(bytes)), ncx);
        }
        // Before `clean_names`: the references hold the paths of the archive. The item IDs
        // stay.
        let mut references = guide_front_pages(package, &opf_full);
        if let Some(nav) = &nav
            && let Some(doc) = &nav_doc
        {
            references.extend(landmark_front_pages(doc, nav));
        }
        let front_pages = front_page_items(&items, references);

        deobfuscate_fonts(&mut files, &paths, &doc, &items);
        clean_names(&mut files, &mut items, &mut toc, &mut nav, &mut ncx);
        // `clean_names` renames files, and `deobfuscate_fonts` can drop one: the map of the
        // folded paths is made again.
        let paths = Paths::new(&files);
        let mut by_id = HashMap::with_capacity(items.len());
        let mut by_full = HashMap::with_capacity(items.len());
        let mut by_lower = HashMap::with_capacity(items.len());
        for (index, item) in items.iter().enumerate() {
            by_id.entry(item.id.clone()).or_insert(index);
            by_full.entry(item.full.clone()).or_insert(index);
            by_lower
                .entry(item.full.to_ascii_lowercase())
                .or_insert(index);
        }
        Ok(Source {
            files,
            opf: opf_full,
            items,
            spine,
            toc,
            languages,
            page_progression,
            cover,
            overlay_lengths,
            overlay_classes,
            rendition: rendition::read(metadata),
            nav,
            ncx,
            front_pages,
            paths,
            by_id,
            by_full,
            by_lower,
            ids: RefCell::default(),
        })
    }

    /// The first item with the ID `id`.
    pub fn item(&self, id: &str) -> Option<&SourceItem> {
        self.items.get(*self.by_id.get(id)?)
    }

    /// The position of the first item with the ID `id` in the manifest.
    pub fn position(&self, id: &str) -> Option<usize> {
        self.by_id.get(id).copied()
    }

    /// The first item with the full path `full`, else the first one whose path differs
    /// only in ASCII case.
    pub fn item_at(&self, full: &str) -> Option<&SourceItem> {
        let index = self
            .by_full
            .get(full)
            .or_else(|| self.by_lower.get(&full.to_ascii_lowercase()))?;
        self.items.get(*index)
    }

    /// The path and the fragment of an entry of [`Source::toc`]. The entry is not
    /// encoded, and a file name can hold `#` (`C#.xhtml`): the path ends at the first `#`
    /// before which an item of the book ends ([`split_reference`]). An empty fragment is
    /// none.
    pub fn split_href<'h>(&self, href: &'h str) -> (&'h str, Option<&'h str>) {
        let (path, fragment) = split_reference(href, |p| self.item_at(p).is_some());
        (path, fragment.filter(|f| !f.is_empty()))
    }

    pub fn data(&self, full: &str) -> Option<&Vec<u8>> {
        self.paths.get(&self.files, full).map(|(_, v)| v)
    }

    /// Takes the bytes of the file `full` out of the book, as [`Source::data`] finds it.
    /// The file stays in the book with no bytes.
    pub fn take_data(&mut self, full: &str) -> Option<Vec<u8>> {
        let key = self.paths.get(&self.files, full)?.0.clone();
        self.files.get_mut(&key).map(std::mem::take)
    }

    pub fn spine_items(&self) -> Vec<(&SourceSpine, &SourceItem)> {
        self.spine
            .iter()
            .filter_map(|s| Some((s, self.item(&s.idref)?)))
            .collect()
    }

    /// The document at `full` has an element with the ID `id`. The IDs of a document are
    /// read once, on the first question about it: a table of contents and the links of
    /// a book can name the IDs of one long document many times.
    pub fn has_id(&self, full: &str, id: &str) -> bool {
        let Some((name, data)) = self.paths.get(&self.files, full) else {
            return false;
        };
        let mut ids = self.ids.borrow_mut();
        ids.entry(name.clone())
            .or_insert_with(|| element_ids(&decode_text_file(data)))
            .contains(id)
    }

    /// The SMIL file with the narration of the document `item`. An overlay that names no
    /// item, or an item that is not a SMIL file, is none, as the reader takes it.
    pub fn overlay(&self, item: &SourceItem) -> Option<&SourceItem> {
        self.item(item.media_overlay.as_deref()?)
            .filter(|smil| smil.is_smil())
    }

    /// The length of the narration of the whole SMIL file `smil` in milliseconds: the length
    /// that the package gives, else the length of its clips.
    pub fn overlay_length(&self, smil: &SourceItem) -> u64 {
        self.overlay_lengths
            .get(&smil.id)
            .copied()
            .unwrap_or_else(|| {
                let text = self.data(&smil.full).map(|d| decode_text_file(d));
                super::overlay::length(&text.unwrap_or_default(), &smil.full)
            })
    }

    pub fn cover_bytes(&self) -> Option<&Vec<u8>> {
        let item = self.item(self.cover.as_deref()?)?;
        self.data(&item.full)
    }

    /// An entry of the contents that points to `fragment` of the document with the item
    /// ID `item` points to a front page ([`Source::front_pages`]). A reference without a
    /// fragment names the start of its document: `at_start` tells if the entry is there.
    pub fn is_front_page(&self, item: &str, fragment: Option<&str>, at_start: bool) -> bool {
        (at_start && self.front_pages.contains(&(item.to_owned(), None)))
            || fragment.is_some_and(|f| {
                self.front_pages
                    .contains(&(item.to_owned(), Some(f.to_owned())))
            })
    }
}

/// The lengths and the class names of the narration that `metadata` of a package gives
/// ([`Source::overlay_classes`]).
fn narration(metadata: Option<&XmlElement>) -> (HashMap<String, u64>, Vec<(String, String)>) {
    let mut lengths = HashMap::new();
    let mut classes = Vec::new();
    let metas = metadata.map(XmlElement::descendants).unwrap_or_default();
    for meta in metas.into_iter().filter(|e| e.local() == "meta") {
        match (meta.attr("property").map(str::trim), meta.attr("refines")) {
            (Some("media:duration"), Some(smil)) => {
                if let Some(length) = clock_value(&meta.text()) {
                    let id = smil.trim().trim_start_matches('#');
                    lengths.insert(id.to_owned(), length);
                }
            }
            (Some(property @ ("media:active-class" | "media:playback-active-class")), None) => {
                classes.push((property.to_owned(), meta.text()))
            }
            _ => {}
        }
    }
    (lengths, classes)
}

/// A guide type or a landmark type of a front page: the cover, the title page, or the
/// dedication. The guide of EPUB 2 writes `title-page`; the structural semantics of EPUB 3
/// write `titlepage`.
fn is_front_page_kind(kind: &str) -> bool {
    matches!(
        kind.to_ascii_lowercase().as_str(),
        "cover" | "title-page" | "titlepage" | "dedication"
    )
}

/// The full path and the fragment of each reference of the guide of the package
/// document that names a front page.
fn guide_front_pages(package: &XmlElement, opf_full: &str) -> Vec<(String, Option<String>)> {
    let Some(guide) = package.elements().find(|e| e.local() == "guide") else {
        return Vec::new();
    };
    guide
        .elements()
        .filter(|r| r.local() == "reference")
        .filter(|r| r.attr("type").is_some_and(|t| is_front_page_kind(t.trim())))
        .filter_map(|r| Some(full_href(opf_full, r.attr("href")?)))
        .collect()
}

/// The full path and the fragment of each link of the landmarks of the navigation
/// document whose type names a front page.
fn landmark_front_pages(doc: &XmlElement, nav_full: &str) -> Vec<(String, Option<String>)> {
    let Some(landmarks) = doc.descendants().into_iter().find(|e| {
        e.local() == "nav"
            && e.attr("type")
                .is_some_and(|t| t.split_whitespace().any(|t| t == "landmarks"))
    }) else {
        return Vec::new();
    };
    landmarks
        .descendants()
        .into_iter()
        .filter(|a| a.local() == "a")
        .filter(|a| {
            a.attr("type")
                .is_some_and(|t| t.split_whitespace().any(is_front_page_kind))
        })
        .filter_map(|a| Some(full_href(nav_full, a.attr("href")?)))
        .collect()
}

/// The item ID of the document of each reference, with its fragment. The path of a
/// reference finds its item in any ASCII case, as [`Source::item_at`] finds it. A
/// reference to a file that the manifest does not list names no front page.
fn front_page_items(
    items: &[SourceItem],
    references: Vec<(String, Option<String>)>,
) -> HashSet<(String, Option<String>)> {
    if references.is_empty() {
        return HashSet::new();
    }
    // One map of the paths: a long guide costs one lookup for each reference.
    let mut ids: HashMap<String, &str> = HashMap::with_capacity(items.len());
    for item in items {
        ids.entry(item.full.to_ascii_lowercase())
            .or_insert(item.id.as_str());
    }
    references
        .into_iter()
        .filter_map(|(full, fragment)| {
            let id = ids.get(&full.to_ascii_lowercase())?;
            Some(((*id).to_owned(), fragment))
        })
        .collect()
}

/// An entry with the entries under it, which takes one of the entries that are `left`. A
/// heading has no `href`: it points to the first entry under it, as the reader shows it. A
/// heading without a label, or with no entry under it, gives its place to its children.
fn with_children(
    label: String,
    href: Option<String>,
    left: &mut usize,
    children: impl FnOnce(&mut usize) -> Vec<TocEntry>,
) -> Vec<TocEntry> {
    if href.is_none() && label.is_empty() {
        return children(left);
    }
    *left -= 1;
    let children = children(left);
    match href.or_else(|| children.first().map(|c| c.href.clone())) {
        Some(href) => vec![TocEntry {
            label,
            href,
            children,
        }],
        None => {
            *left += 1;
            children
        }
    }
}

/// The table of contents of a navigation document: at most `MAX_TOC_ENTRIES` entries, in
/// document order; the later entries are left out.
fn nav_toc(doc: &XmlElement, nav_full: &str) -> Vec<TocEntry> {
    fn list(ol: &XmlElement, base: &str, left: &mut usize) -> Vec<TocEntry> {
        let mut out = Vec::new();
        for li in ol.elements().filter(|e| e.local() == "li") {
            if *left == 0 {
                break;
            }
            let link = li
                .elements()
                .find(|e| e.local() == "a" || e.local() == "span");
            let href = link.and_then(|a| a.attr("href"));
            let href = href.map(|href| {
                let (full, fragment) = full_href(base, href);
                join_fragment(full, fragment)
            });
            let label = link.map(|a| words(&a.text())).unwrap_or_default();
            out.extend(with_children(label, href, left, |left| {
                let children = li.elements().find(|e| e.local() == "ol");
                children.map(|o| list(o, base, left)).unwrap_or_default()
            }));
        }
        out
    }
    let toc_nav = doc.descendants().into_iter().find(|e| {
        e.local() == "nav"
            && e.attr("type")
                .is_some_and(|t| t.split_whitespace().any(|t| t == "toc"))
    });
    let mut left = MAX_TOC_ENTRIES;
    toc_nav
        .and_then(|n| n.elements().find(|e| e.local() == "ol"))
        .map(|ol| list(ol, nav_full, &mut left))
        .unwrap_or_default()
}

/// The table of contents of an NCX: at most `MAX_TOC_ENTRIES` entries, in document order;
/// the later entries are left out.
fn ncx_toc(doc: &XmlElement, ncx_full: &str) -> Vec<TocEntry> {
    fn points(e: &XmlElement, base: &str, left: &mut usize) -> Vec<TocEntry> {
        let mut out = Vec::new();
        for p in e.elements().filter(|c| c.local() == "navpoint") {
            if *left == 0 {
                break;
            }
            let label = p
                .elements()
                .find(|c| c.local() == "navlabel")
                .map(|l| l.text())
                .unwrap_or_default();
            let src = p
                .elements()
                .find(|c| c.local() == "content")
                .and_then(|c| c.attr("src"));
            let href = src.map(|src| {
                let (full, fragment) = full_href(base, src);
                join_fragment(full, fragment)
            });
            out.extend(with_children(words(&label), href, left, |left| {
                points(p, base, left)
            }));
        }
        out
    }
    let mut left = MAX_TOC_ENTRIES;
    doc.find("navmap")
        .map(|m| points(m, ncx_full, &mut left))
        .unwrap_or_default()
}

/// The label of an entry of the table of contents: on one line, and under the clean text
/// rule of `ryn_parse::clean`, as the reader shows it.
fn words(text: &str) -> String {
    let clean = ryn_parse::clean::clean_text(text);
    clean.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The algorithm of font obfuscation of the EPUB specification (OCF, "Font obfuscation"):
/// it obfuscates the first `IDPF_LENGTH` bytes of a font.
const IDPF_ALGORITHM: &str = "http://www.idpf.org/2008/embedding";
const IDPF_LENGTH: usize = 1040;

/// The older Adobe algorithm of font obfuscation: it obfuscates the first `ADOBE_LENGTH`
/// bytes of a font.
const ADOBE_ALGORITHM: &str = "http://ns.adobe.com/pdf/enc#RC";
const ADOBE_LENGTH: usize = 1024;

/// The most keys of the Adobe algorithm that the read tries on a font: a package can hold
/// any number of identifiers, and each font tries each key.
const MAX_ADOBE_KEYS: usize = 16;

/// The key of the Adobe algorithm that an identifier gives: the 16 bytes of its UUID.
/// `None` if the identifier is not a UUID.
fn adobe_key(identifier: &str) -> Option<Vec<u8>> {
    let hex: String = identifier
        .trim()
        .trim_start_matches("urn:uuid:")
        .chars()
        .filter(|c| *c != '-')
        .collect();
    (hex.len() == 32 && hex.chars().all(|c| c.is_ascii_hexdigit())).then(|| {
        (0..16)
            .map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap_or(0))
            .collect()
    })
}

/// The first `length` bytes of `data`, made plain with `key`.
fn plain_head(data: &[u8], length: usize, key: &[u8]) -> Vec<u8> {
    data.iter()
        .take(length)
        .zip(key.iter().cycle())
        .map(|(b, k)| b ^ k)
        .collect()
}

/// The white space that the key of the IDPF algorithm leaves out of the unique identifier:
/// the XML white space that the OCF specification names (space, tab, CR, and LF). Other
/// white space, for example U+00A0, stays in the key.
fn is_key_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\r' | '\n')
}

/// A file that the merge or the split may make plain: a font by its media type, or a file
/// of the generic type `application/octet-stream`, which some books give their fonts.
fn may_be_font(item: &SourceItem) -> bool {
    item.is_font() || item.media_type == "application/octet-stream"
}

/// The IDs of the elements of a document (also `xml:id`).
fn element_ids(html: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    for token in Tokenizer::new(html) {
        if let Token::Start { attrs, .. } = token {
            out.extend(
                attrs
                    .into_iter()
                    .filter(|(n, _)| local_name(n) == "id")
                    .map(|(_, v)| v.trim().to_owned()),
            );
        }
    }
    out
}

/// The fonts that `META-INF/encryption.xml` obfuscates, made plain again. Obfuscation
/// depends on the unique identifier of the package, and a new book has a new one. The
/// two algorithms are the IDPF algorithm of the EPUB specification (OCF, "Font
/// obfuscation") and the older Adobe algorithm:
///
/// - The read of `encryption.xml` streams its tokens and stops after
///   `opf::MAX_ENCRYPTION_TOKENS` ([`opf::encrypted_files`]).
/// - Only a font of the manifest ([`may_be_font`]) is made plain: `encryption.xml` can
///   name a chapter or the package document.
/// - Each font is made plain once: a font that the file names twice, also in other ASCII
///   case or through `.` segments, is found by one map of the folded paths.
/// - The Adobe key is the UUID of an identifier, and the book does not name the identifier.
///   The UUID of the unique identifier comes first, then the UUIDs of the other
///   identifiers in document order, at most `MAX_ADOBE_KEYS`. The first key that gives a
///   font is the key of that font.
/// - A font whose plain bytes are no font (`epub_out::font_media_type`) is dropped, so the
///   new book holds no page or script that the obfuscation hid. A font that the file names
///   but that is not obfuscated (its bytes are a font as they are) keeps its bytes.
fn deobfuscate_fonts(
    files: &mut BTreeMap<String, Vec<u8>>,
    paths: &Paths,
    opf: &XmlElement,
    items: &[SourceItem],
) {
    let Some((_, encryption)) = paths.get(files, "META-INF/encryption.xml") else {
        return;
    };
    let encrypted = opf::encrypted_files(encryption);
    if encrypted.is_empty() {
        return;
    }
    let package = opf.find("package");
    let uid_id = package.and_then(|p| p.attr("unique-identifier"));
    let identifiers: Vec<&XmlElement> = opf
        .descendants()
        .into_iter()
        .filter(|e| e.local() == "identifier")
        .collect();
    let unique = uid_id
        .and_then(|id| identifiers.iter().find(|e| e.attr("id") == Some(id)))
        .or(identifiers.first());
    let idpf_keys: Vec<Vec<u8>> = {
        let uid = unique.map(|e| e.raw_text()).unwrap_or_default();
        let compact: String = uid.chars().filter(|c| !is_key_space(*c)).collect();
        vec![Sha1::digest(compact.as_bytes()).to_vec()]
    };
    let mut known: HashSet<Vec<u8>> = HashSet::new();
    let adobe_keys: Vec<Vec<u8>> = unique
        .into_iter()
        .chain(&identifiers)
        .filter_map(|e| adobe_key(&e.text()))
        .filter(|key| known.insert(key.clone()))
        .take(MAX_ADOBE_KEYS)
        .collect();
    // The fonts of the manifest, by their path in the archive.
    let fonts: HashSet<&str> = items
        .iter()
        .filter(|i| may_be_font(i))
        .map(|i| i.full.as_str())
        .collect();
    // For each font to make plain, once: its path in the archive, the length that the
    // algorithm obfuscates, and the keys to try.
    let mut fonts_to_open: Vec<(String, usize, &[Vec<u8>])> = Vec::new();
    {
        let mut seen: HashSet<&str> = HashSet::new();
        for file in &encrypted {
            let (length, keys) = match file.algorithm.trim() {
                IDPF_ALGORITHM => (IDPF_LENGTH, idpf_keys.as_slice()),
                ADOBE_ALGORITHM if !adobe_keys.is_empty() => (ADOBE_LENGTH, adobe_keys.as_slice()),
                _ => continue,
            };
            let Some((name, _)) = paths.get(files, &resolve_href("", &file.uri)) else {
                continue;
            };
            if !fonts.contains(name.as_str()) || !seen.insert(name.as_str()) {
                continue;
            }
            fonts_to_open.push((name.clone(), length, keys));
        }
    }
    for (name, length, keys) in fonts_to_open {
        let Some(data) = files.get_mut(&name) else {
            continue;
        };
        let head = keys
            .iter()
            .map(|key| plain_head(data, length, key))
            .find(|head| epub_out::font_media_type(head).is_some());
        if let Some(head) = head {
            data[..head.len()].copy_from_slice(&head);
        } else if epub_out::font_media_type(data).is_none() {
            files.remove(&name);
        }
    }
}

#[cfg(test)]
#[path = "source_clean_text_tests.rs"]
mod clean_text_tests;

#[cfg(test)]
#[path = "source_lookup_time_tests.rs"]
mod lookup_time_tests;

#[cfg(test)]
#[path = "source_font_obfuscation_tests.rs"]
mod font_obfuscation_tests;
