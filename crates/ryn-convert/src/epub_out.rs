//! Writes an EPUB 3 package: the container, the package document (OPF), the navigation
//! document, an NCX, and the resources. The output is deterministic: the same book gives
//! the same bytes.

use std::collections::{HashMap, HashSet};
use std::io::Write;

use ryn_formats::encode_text_file;
use ryn_formats::safe_markup::FileRules;
use ryn_parse::{escape, percent};
use zip::write::SimpleFileOptions;

use crate::ConvertError;
use crate::html::xml_text;

/// The value of `dcterms:modified`. It is fixed, so a conversion of the same file always
/// gives the same bytes and the same content hash. It changes with the converter.
pub const MODIFIED: &str = "2026-10-08T00:00:00Z";

/// The room for the headers of one entry of a written book beside its name and its data:
/// the local header, the entry of the central directory, a data descriptor, and their
/// extra fields, with a margin.
const ENTRY_HEADERS: usize = 256;

/// A Dublin Core element of the package metadata, with its EPUB 3 refinements.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Dc {
    /// The element name without the prefix, for example `title` or `creator`.
    pub name: String,
    pub value: String,
    /// `(property, value, scheme)` refinements, for example `("role", "aut",
    /// Some("marc:relators"))`.
    pub refines: Vec<(String, String, Option<String>)>,
    pub lang: Option<String>,
}

impl Dc {
    pub fn new(name: &str, value: impl Into<String>) -> Dc {
        Dc {
            name: name.to_owned(),
            value: value.into(),
            ..Dc::default()
        }
    }

    pub fn refine(mut self, property: &str, value: &str, scheme: Option<&str>) -> Dc {
        self.refines.push((
            property.to_owned(),
            value.to_owned(),
            scheme.map(str::to_owned),
        ));
        self
    }
}

#[derive(Debug, Clone, Default)]
pub struct Metadata {
    pub uid: String,
    /// The scheme of the unique identifier (EPUB 2 `opf:scheme`), as its
    /// `identifier-type`.
    pub uid_scheme: Option<String>,
    /// Dublin Core elements other than the unique identifier, in order.
    pub dc: Vec<Dc>,
    /// EPUB 2 style `<meta name content>` entries, for example `calibre:series`.
    pub legacy: Vec<(String, String)>,
    /// EPUB 3 `<meta property>` entries that refine nothing, for example
    /// `belongs-to-collection`, with their refinements.
    pub properties: Vec<Dc>,
    pub lang: Option<String>,
    pub direction: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Item {
    pub id: String,
    /// The path relative to the package document.
    pub href: String,
    pub media_type: String,
    pub properties: Vec<String>,
    pub fallback: Option<String>,
    pub data: Vec<u8>,
}

/// The recorded narration of a content document (an EPUB 3 media overlay).
#[derive(Debug, Clone)]
pub struct Overlay {
    /// The ID of the item of the document.
    pub document: String,
    /// The ID of the item of the SMIL file. Several documents can have one file.
    pub smil: String,
    /// The length of the narration of the SMIL file.
    pub milliseconds: u64,
}

#[derive(Debug, Clone)]
pub struct SpineRef {
    pub idref: String,
    pub linear: bool,
    pub properties: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TocEntry {
    pub label: String,
    /// Relative to the package document.
    pub href: String,
    pub children: Vec<TocEntry>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Landmark {
    /// An EPUB 3 structural semantic, for example `bodymatter`, `toc`, or `cover`.
    pub kind: String,
    pub label: String,
    pub href: String,
}

/// An EPUB 2 `guide` reference, kept for reading systems that use it.
#[derive(Debug, Clone, PartialEq)]
pub struct GuideRef {
    pub kind: String,
    pub title: String,
    pub href: String,
}

#[derive(Debug, Clone, Default)]
pub struct Package {
    /// The folder of the package document in the archive, empty or ending in `/`.
    pub dir: String,
    pub opf_name: String,
    pub metadata: Metadata,
    pub items: Vec<Item>,
    /// The recorded narration of the documents.
    pub overlays: Vec<Overlay>,
    pub spine: Vec<SpineRef>,
    pub toc: Vec<TocEntry>,
    pub landmarks: Vec<Landmark>,
    /// `(label, href)` of each printed page.
    pub page_list: Vec<(String, String)>,
    pub guide: Vec<GuideRef>,
    /// The ID of the cover image item.
    pub cover: Option<String>,
    /// Other files of the archive, by full path, for example `META-INF/encryption.xml`.
    pub extra_files: Vec<(String, Vec<u8>)>,
    pub page_progression: Option<String>,
}

pub fn media_type(name: &str, bytes: &[u8]) -> String {
    if let Some(ext) = ryn_formats::image_extension(bytes) {
        return match ext {
            "jpg" => "image/jpeg",
            "png" => "image/png",
            "gif" => "image/gif",
            "webp" => "image/webp",
            _ => "application/octet-stream",
        }
        .to_owned();
    }
    if let Some(font) = font_media_type(bytes) {
        return font.to_owned();
    }
    let lower = name.to_ascii_lowercase();
    let ext = lower.rsplit('.').next().unwrap_or("");
    match ext {
        "xhtml" | "html" | "htm" | "xml" => "application/xhtml+xml",
        "css" => "text/css",
        "svg" => "image/svg+xml",
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ncx" => "application/x-dtbncx+xml",
        "js" => "text/javascript",
        "mp3" => "audio/mpeg",
        "mp4" | "m4a" => "audio/mp4",
        "smil" => "application/smil+xml",
        "pls" => "application/pls+xml",
        "txt" => "text/plain",
        "bmp" => "image/bmp",
        _ => "application/octet-stream",
    }
    .to_owned()
}

pub fn font_media_type(bytes: &[u8]) -> Option<&'static str> {
    match bytes.get(..4)? {
        b"OTTO" => Some("font/otf"),
        [0, 1, 0, 0] | b"true" => Some("font/ttf"),
        b"wOFF" => Some("font/woff"),
        b"wOF2" => Some("font/woff2"),
        _ => None,
    }
}

pub fn font_extension(bytes: &[u8]) -> &'static str {
    match font_media_type(bytes) {
        Some("font/otf") => "otf",
        Some("font/woff") => "woff",
        Some("font/woff2") => "woff2",
        _ => "ttf",
    }
}

/// A path relative to the folder `from` (empty or ending in `/`), both inside the
/// archive. Its home is `ryn_formats::refs`.
pub use ryn_formats::refs::relative;

/// Writes ` name="value"`, without the characters of `value` that XML cannot hold.
pub(crate) fn attribute(name: &str, value: &str, out: &mut String) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    escape::write_attr(&xml_text(value), out);
    out.push('"');
}

fn tag(out: &mut String, name: &str, attrs: &[(&str, &str)], text: Option<&str>) {
    out.push('<');
    out.push_str(name);
    for (n, v) in attrs {
        attribute(n, v, out);
    }
    match text {
        Some(t) => {
            out.push('>');
            escape::write_text(&xml_text(t), out);
            out.push_str("</");
            out.push_str(name);
            out.push('>');
        }
        None => out.push_str("/>"),
    }
    out.push('\n');
}

/// Cleans a content document, an SVG file, another XML file, or a style sheet of the
/// package in the folder `dir` with the rules of `ryn_formats::safe_markup`. An item that
/// the rules do not change keeps its bytes; a changed item becomes UTF-8. A cleaned item
/// holds no script and no remote resource, so it loses the properties `scripted` and
/// `remote-resources`.
fn clean_item(dir: &str, item: &mut Item) {
    let path = format!("{dir}{}", item.href);
    let media = item.media_type.to_ascii_lowercase();
    let rules = FileRules::of([media.as_str()], &path, &item.data);
    if !rules.css && !rules.markup {
        return;
    }
    let text = ryn_formats::decode_text_file(&item.data);
    item.properties
        .retain(|p| p != "scripted" && p != "remote-resources");
    let cleaned = rules.clean(&text, &path);
    if cleaned != text {
        item.data = encode_text_file(cleaned);
    }
}

/// A SMIL clock value in seconds, for example `98.979s`.
fn clock(milliseconds: u64) -> String {
    format!("{}.{:03}s", milliseconds / 1_000, milliseconds % 1_000)
}

fn zip_error(error: zip::result::ZipError) -> ConvertError {
    // Not UI text: a detail of the converter, for developers.
    ConvertError::corrupt(format!("the EPUB cannot be written: {error}"))
}

impl Package {
    pub fn opf_path(&self) -> String {
        format!("{}{}", self.dir, self.opf_name)
    }

    /// A file name in the package folder that no item uses.
    fn free_name(&self, wanted: &str) -> String {
        let used: HashSet<String> = self
            .items
            .iter()
            .map(|i| i.href.to_ascii_lowercase())
            .collect();
        if !used.contains(&wanted.to_ascii_lowercase()) {
            return wanted.to_owned();
        }
        let (stem, ext) = wanted.rsplit_once('.').unwrap_or((wanted, ""));
        (1..)
            .map(|n| format!("{stem}-{n}.{ext}"))
            .find(|name| !used.contains(&name.to_ascii_lowercase()))
            .expect("`used` is finite and the range has no end")
    }

    fn free_id(&self, wanted: &str) -> String {
        let used: HashSet<&str> = self.items.iter().map(|i| i.id.as_str()).collect();
        if !used.contains(wanted) {
            return wanted.to_owned();
        }
        (1..)
            .map(|n| format!("{wanted}-{n}"))
            .find(|id| !used.contains(id.as_str()))
            .expect("`used` is finite and the range has no end")
    }

    /// Writes the EPUB. An archive cannot hold two files with one name: if the package
    /// has two (for example an item for which [`is_own_file`] is true), this gives an error.
    pub fn write(mut self) -> Result<Vec<u8>, ConvertError> {
        let title = self
            .metadata
            .dc
            .iter()
            .find(|d| d.name == "title")
            .map(|d| d.value.clone())
            // Not UI text: a text of the converted book file, not of the UI.
            .unwrap_or_else(|| "Untitled".to_owned());
        let lang = self.metadata.lang.clone();

        let nav_name = self.free_name("nav.xhtml");
        let nav_id = self.free_id("nav");
        let nav = self.nav_document(&title, lang.as_deref());
        let ncx_name = self.free_name("toc.ncx");
        let ncx_id = self.free_id("ncx");
        let ncx = self.ncx(&title, lang.as_deref());
        self.items.push(Item {
            id: nav_id,
            href: nav_name,
            media_type: "application/xhtml+xml".into(),
            properties: vec!["nav".into()],
            fallback: None,
            data: nav.into_bytes(),
        });
        self.items.push(Item {
            id: ncx_id.clone(),
            href: ncx_name,
            media_type: "application/x-dtbncx+xml".into(),
            properties: Vec::new(),
            fallback: None,
            data: ncx.into_bytes(),
        });
        // The converters, the merge, and the split write their books here, so each book
        // that the app writes goes through the rules of `ryn_formats::safe_markup`.
        let dir = self.dir.clone();
        for item in &mut self.items {
            clean_item(&dir, item);
        }
        let opf = self.opf(&ncx_id);

        // The time and the system are fixed, so one book gives the same bytes on every
        // computer: the zip crate names DOS on Windows and Unix elsewhere.
        let stored = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored)
            .last_modified_time(zip::DateTime::default())
            .system(zip::System::Unix);
        let deflated = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .last_modified_time(zip::DateTime::default())
            .system(zip::System::Unix);
        let put = |zip: &mut zip::ZipWriter<_>,
                   name: &str,
                   data: &[u8],
                   compress: bool|
         -> Result<(), ConvertError> {
            zip.start_file(name, if compress { deflated } else { stored })
                .map_err(zip_error)?;
            zip.write_all(data)?;
            Ok(())
        };
        let container = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\n<rootfiles>\n<rootfile full-path=\"{}\" media-type=\"application/oebps-package+xml\"/>\n</rootfiles>\n</container>\n",
            encode_attr(&self.opf_path())
        );
        let mut entries: Vec<(String, &[u8], bool)> = Vec::new();
        for (name, data) in &self.extra_files {
            entries.push((name.clone(), data, true));
        }
        entries.push((self.opf_path(), opf.as_bytes(), true));
        for item in &self.items {
            let compress = !item.media_type.starts_with("image/jpeg")
                && !item.media_type.starts_with("image/png");
            // The entry name is the resolved path: an href `../Text/ch2.xhtml` of a file
            // outside the folder of the package file names the entry `Text/ch2.xhtml`.
            entries.push((join(&self.dir, &item.href), &item.data, compress));
        }
        // `merge_archive` (below) does not check the names, so two entries of one name are
        // refused here.
        let mut names: HashSet<&str> = HashSet::from(OWN_FILES);
        if let Some((name, ..)) = entries.iter().find(|(name, ..)| !names.insert(name)) {
            // Not UI text: a detail of the converter, for developers.
            return Err(zip_error(zip::result::ZipError::InvalidArchive(
                // Not UI text: the message of an internal error of the zip writer.
                format!("two files named {name}").into(),
            )));
        }
        // Each entry to compress is compressed on its own, on several threads, into a
        // one-entry zip; the entries are then copied in order without compressing them
        // again. An entry that is stored goes into the book directly: a copy in a one-entry
        // zip would hold a large image twice.
        let compressed = crate::parallel::parallel_map(
            &entries,
            |(name, data, compress)| -> Result<Option<Vec<u8>>, ConvertError> {
                if !*compress {
                    return Ok(None);
                }
                let mut one = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
                put(&mut one, name, data, true)?;
                Ok(Some(one.finish().map_err(zip_error)?.into_inner()))
            },
        );
        // The archive gets room for all its entries at once: a buffer that grows as the
        // entries come takes up to twice the size of the book.
        let room = entries
            .iter()
            .zip(&compressed)
            .map(|((name, data, _), one)| {
                let bytes = match one {
                    Ok(Some(one)) => one.len(),
                    _ => data.len(),
                };
                bytes.saturating_add(2 * name.len() + ENTRY_HEADERS)
            })
            .fold(container.len() + 2 * ENTRY_HEADERS, usize::saturating_add);
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::with_capacity(room)));
        put(&mut zip, "mimetype", b"application/epub+zip", false)?;
        put(
            &mut zip,
            "META-INF/container.xml",
            container.as_bytes(),
            true,
        )?;
        for ((name, data, _), one) in entries.iter().zip(compressed) {
            let Some(one) = one? else {
                put(&mut zip, name, data, false)?;
                continue;
            };
            // `merge_archive` keeps the entry as it is. `raw_copy_file` writes it again from
            // its options, and these drop the system.
            let archive = zip::ZipArchive::new(std::io::Cursor::new(one)).map_err(zip_error)?;
            zip.merge_archive(archive).map_err(zip_error)?;
        }
        Ok(zip.finish().map_err(zip_error)?.into_inner())
    }

    fn opf(&self, ncx_id: &str) -> String {
        let m = &self.metadata;
        let mut out = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
        out.push_str("<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"uid\"");
        if let Some(lang) = &m.lang {
            attribute("xml:lang", lang, &mut out);
        }
        if let Some(dir) = &m.direction {
            attribute("dir", dir, &mut out);
        }
        out.push_str(">\n<metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n");
        tag(&mut out, "dc:identifier", &[("id", "uid")], Some(&m.uid));
        if let Some(scheme) = &m.uid_scheme {
            tag(
                &mut out,
                "meta",
                &[("refines", "#uid"), ("property", "identifier-type")],
                Some(scheme),
            );
        }
        let has = |name: &str| m.dc.iter().any(|d| d.name == name);
        let mut counter = 0usize;
        let mut refines = String::new();
        let write_dc = |out: &mut String, refines: &mut String, d: &Dc, counter: &mut usize| {
            let mut attrs: Vec<(&str, String)> = Vec::new();
            let id = if d.refines.is_empty() {
                None
            } else {
                *counter += 1;
                Some(format!("{}{}", d.name, counter))
            };
            if let Some(id) = &id {
                attrs.push(("id", id.clone()));
            }
            if let Some(lang) = &d.lang {
                attrs.push(("xml:lang", lang.clone()));
            }
            let attrs: Vec<(&str, &str)> = attrs.iter().map(|(n, v)| (*n, v.as_str())).collect();
            // Not UI text: a name or a key inside the converted book file.
            tag(out, &format!("dc:{}", d.name), &attrs, Some(&d.value));
            if let Some(id) = &id {
                let target = format!("#{id}");
                for (property, value, scheme) in &d.refines {
                    let mut a = vec![
                        ("refines", target.as_str()),
                        ("property", property.as_str()),
                    ];
                    if let Some(s) = scheme {
                        a.push(("scheme", s.as_str()));
                    }
                    tag(refines, "meta", &a, Some(value));
                }
            }
        };
        for d in &m.dc {
            write_dc(&mut out, &mut refines, d, &mut counter);
        }
        if !has("title") {
            // Not UI text: a text of the converted book file, not of the UI.
            tag(&mut out, "dc:title", &[], Some("Untitled"));
        }
        if !has("language") {
            tag(&mut out, "dc:language", &[], Some("und"));
        }
        out.push_str(&refines);
        for p in &m.properties {
            counter += 1;
            // Not UI text: a name or a key inside the converted book file.
            let id = format!("meta{counter}");
            tag(
                &mut out,
                "meta",
                &[("property", p.name.as_str()), ("id", id.as_str())],
                Some(&p.value),
            );
            let target = format!("#{id}");
            for (property, value, scheme) in &p.refines {
                let mut a = vec![
                    ("refines", target.as_str()),
                    ("property", property.as_str()),
                ];
                if let Some(s) = scheme {
                    a.push(("scheme", s.as_str()));
                }
                tag(&mut out, "meta", &a, Some(value));
            }
        }
        tag(
            &mut out,
            "meta",
            &[("property", "dcterms:modified")],
            Some(MODIFIED),
        );
        if let Some(cover) = &self.cover {
            tag(
                &mut out,
                "meta",
                &[("name", "cover"), ("content", cover)],
                None,
            );
        }
        // EPUB 3 asks for the length of each SMIL file and of the whole narration.
        let mut lengths: HashSet<&str> = HashSet::new();
        let mut total = 0u64;
        for overlay in &self.overlays {
            if lengths.insert(&overlay.smil) {
                total = total.saturating_add(overlay.milliseconds);
                let smil = format!("#{}", overlay.smil);
                tag(
                    &mut out,
                    "meta",
                    &[("refines", &smil), ("property", "media:duration")],
                    Some(&clock(overlay.milliseconds)),
                );
            }
        }
        if !lengths.is_empty() {
            tag(
                &mut out,
                "meta",
                &[("property", "media:duration")],
                Some(&clock(total)),
            );
        }
        for (name, content) in &m.legacy {
            if name == "cover" {
                continue;
            }
            tag(
                &mut out,
                "meta",
                &[("name", name), ("content", content)],
                None,
            );
        }
        out.push_str("</metadata>\n<manifest>\n");
        let overlays: HashMap<&str, &str> = self
            .overlays
            .iter()
            .map(|o| (o.document.as_str(), o.smil.as_str()))
            .collect();
        for item in &self.items {
            let href = percent::encode_file_path(&item.href);
            let mut attrs = vec![
                ("id", item.id.as_str()),
                ("href", href.as_str()),
                ("media-type", item.media_type.as_str()),
            ];
            let mut properties = item.properties.clone();
            if self.cover.as_deref() == Some(item.id.as_str())
                && !properties.iter().any(|p| p == "cover-image")
            {
                properties.push("cover-image".into());
            }
            let properties = properties.join(" ");
            if !properties.is_empty() {
                attrs.push(("properties", properties.as_str()));
            }
            if let Some(f) = &item.fallback {
                attrs.push(("fallback", f.as_str()));
            }
            if let Some(smil) = overlays.get(item.id.as_str()) {
                attrs.push(("media-overlay", smil));
            }
            tag(&mut out, "item", &attrs, None);
        }
        out.push_str("</manifest>\n<spine toc=\"");
        escape::write_attr(ncx_id, &mut out);
        out.push('"');
        if let Some(p) = &self.page_progression {
            attribute("page-progression-direction", p, &mut out);
        }
        out.push_str(">\n");
        for s in &self.spine {
            let mut attrs = vec![("idref", s.idref.as_str())];
            if !s.linear {
                attrs.push(("linear", "no"));
            }
            if let Some(p) = &s.properties {
                attrs.push(("properties", p.as_str()));
            }
            tag(&mut out, "itemref", &attrs, None);
        }
        out.push_str("</spine>\n");
        let references = References::new(&self.items);
        if !self.guide.is_empty() {
            out.push_str("<guide>\n");
            for g in &self.guide {
                let href = references.encode(&g.href);
                tag(
                    &mut out,
                    "reference",
                    &[
                        ("type", g.kind.as_str()),
                        ("title", g.title.as_str()),
                        ("href", href.as_str()),
                    ],
                    None,
                );
            }
            out.push_str("</guide>\n");
        }
        out.push_str("</package>\n");
        out
    }

    fn nav_document(&self, title: &str, lang: Option<&str>) -> String {
        let mut out = String::from(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\"",
        );
        if let Some(lang) = lang {
            attribute("xml:lang", lang, &mut out);
            attribute("lang", lang, &mut out);
        }
        out.push_str(">\n<head>\n<meta charset=\"utf-8\"/>\n<title>");
        escape::write_text(&xml_text(title), &mut out);
        out.push_str(
            "</title>\n</head>\n<body>\n<nav epub:type=\"toc\" id=\"toc\">\n<h1>Contents</h1>\n",
        );
        let toc = if self.toc.is_empty() {
            self.default_toc(title)
        } else {
            self.toc.clone()
        };
        let references = References::new(&self.items);
        nav_list(&toc, &references, &mut out);
        out.push_str("</nav>\n");
        if !self.landmarks.is_empty() {
            out.push_str("<nav epub:type=\"landmarks\" id=\"landmarks\" hidden=\"\">\n<h1>Landmarks</h1>\n<ol>\n");
            for l in &self.landmarks {
                out.push_str("<li><a epub:type=\"");
                escape::write_attr(&l.kind, &mut out);
                out.push_str("\" href=\"");
                escape::write_attr(&references.encode(&l.href), &mut out);
                out.push_str("\">");
                escape::write_text(&label(&l.label), &mut out);
                out.push_str("</a></li>\n");
            }
            out.push_str("</ol>\n</nav>\n");
        }
        if !self.page_list.is_empty() {
            out.push_str("<nav epub:type=\"page-list\" id=\"page-list\" hidden=\"\">\n<h1>Pages</h1>\n<ol>\n");
            for (l, href) in &self.page_list {
                out.push_str("<li><a href=\"");
                escape::write_attr(&references.encode(href), &mut out);
                out.push_str("\">");
                escape::write_text(&label(l), &mut out);
                out.push_str("</a></li>\n");
            }
            out.push_str("</ol>\n</nav>\n");
        }
        out.push_str("</body>\n</html>\n");
        out
    }

    /// One entry for the first document, for a book without a table of contents. Both
    /// the navigation document and the NCX need at least one entry.
    fn default_toc(&self, title: &str) -> Vec<TocEntry> {
        let first = self
            .spine
            .iter()
            .find_map(|s| self.items.iter().find(|i| i.id == s.idref))
            .map(|i| i.href.clone())
            .unwrap_or_default();
        vec![TocEntry {
            label: title.to_owned(),
            href: first,
            children: Vec::new(),
        }]
    }

    fn ncx(&self, title: &str, lang: Option<&str>) -> String {
        let toc = if self.toc.is_empty() {
            self.default_toc(title)
        } else {
            self.toc.clone()
        };
        fn depth(entries: &[TocEntry]) -> usize {
            entries
                .iter()
                .map(|e| 1 + depth(&e.children))
                .max()
                .unwrap_or(0)
        }
        let mut out = String::from(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<ncx xmlns=\"http://www.daisy.org/z3986/2005/ncx/\" version=\"2005-1\"",
        );
        if let Some(lang) = lang {
            attribute("xml:lang", lang, &mut out);
        }
        out.push_str(">\n<head>\n");
        tag(
            &mut out,
            "meta",
            &[("name", "dtb:uid"), ("content", &self.metadata.uid)],
            None,
        );
        let d = depth(&toc).to_string();
        tag(
            &mut out,
            "meta",
            &[("name", "dtb:depth"), ("content", &d)],
            None,
        );
        tag(
            &mut out,
            "meta",
            &[("name", "dtb:totalPageCount"), ("content", "0")],
            None,
        );
        tag(
            &mut out,
            "meta",
            &[("name", "dtb:maxPageNumber"), ("content", "0")],
            None,
        );
        out.push_str("</head>\n<docTitle><text>");
        escape::write_text(&xml_text(title), &mut out);
        out.push_str("</text></docTitle>\n<navMap>\n");
        let (mut order, mut id) = (0usize, 0usize);
        let references = References::new(&self.items);
        ncx_points(
            &toc,
            &references,
            &mut out,
            &mut order,
            &mut HashMap::new(),
            &mut id,
        );
        out.push_str("</navMap>\n</ncx>\n");
        out
    }
}

/// The files that [`Package::write`] makes for each book, beside the package document.
pub(crate) const OWN_FILES: [&str; 2] = ["mimetype", "META-INF/container.xml"];

/// Whether [`Package::write`] makes the file `path` itself in a book with the package
/// document `opf`. The manifest of some books lists such a file: it cannot be an item.
pub(crate) fn is_own_file(path: &str, opf: &str) -> bool {
    path == opf || OWN_FILES.iter().any(|own| own.eq_ignore_ascii_case(path))
}

/// Joins a folder and a relative path, and resolves `.` and `..` segments.
pub fn join(dir: &str, href: &str) -> String {
    let mut parts: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
    for p in href.split('/') {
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

/// The most `#` of a reference at which [`split_reference`] looks for a file: each look hashes
/// the text before it, so a fragment of a million `#` would take hours. A real name has one
/// or two.
const MAX_PATH_HASHES: usize = 16;

/// Splits a reference `path#fragment` that is not encoded. A file name can hold `#`
/// (`C#.xhtml`): the path ends at the first `#` before which `is_file` knows a file, else
/// at the first `#`.
pub(crate) fn split_reference(href: &str, is_file: impl Fn(&str) -> bool) -> (&str, Option<&str>) {
    if is_file(href) {
        return (href, None);
    }
    href.match_indices('#')
        .take(MAX_PATH_HASHES)
        .map(|(i, _)| i)
        .find(|&i| is_file(&href[..i]))
        .or_else(|| href.find('#'))
        .map_or((href, None), |i| (&href[..i], Some(&href[i + 1..])))
}

/// Encodes the references of the package documents (the table of contents, the
/// landmarks, the page list, and the guide). Each is a `path#fragment` relative to the
/// package document, not encoded.
struct References<'a> {
    files: HashSet<&'a str>,
}

impl<'a> References<'a> {
    fn new(items: &'a [Item]) -> References<'a> {
        References {
            files: items.iter().map(|i| i.href.as_str()).collect(),
        }
    }

    fn encode(&self, href: &str) -> String {
        match split_reference(href, |p| self.files.contains(p)) {
            (path, Some(fragment)) => format!(
                "{}#{}",
                percent::encode_file_path(path),
                percent::encode_path(fragment)
            ),
            (path, None) => percent::encode_file_path(path),
        }
    }
}

fn encode_attr(text: &str) -> String {
    let mut out = String::new();
    escape::write_attr(&percent::encode_file_path(text), &mut out);
    out
}

/// A label that is never empty.
fn label(text: &str) -> String {
    let t = xml_text(text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if t.is_empty() {
        "\u{2014}".to_owned()
    } else {
        t
    }
}

fn nav_list(entries: &[TocEntry], references: &References<'_>, out: &mut String) {
    out.push_str("<ol>\n");
    for e in entries {
        out.push_str("<li><a href=\"");
        escape::write_attr(&references.encode(&e.href), out);
        out.push_str("\">");
        escape::write_text(&label(&e.label), out);
        out.push_str("</a>");
        if !e.children.is_empty() {
            out.push('\n');
            nav_list(&e.children, references, out);
        }
        out.push_str("</li>\n");
    }
    out.push_str("</ol>\n");
}

/// Writes the navigation points. Points with the same target share their `playOrder`.
fn ncx_points(
    entries: &[TocEntry],
    references: &References<'_>,
    out: &mut String,
    order: &mut usize,
    orders: &mut HashMap<String, usize>,
    id: &mut usize,
) {
    for e in entries {
        let play = *orders.entry(e.href.clone()).or_insert_with(|| {
            *order += 1;
            *order
        });
        *id += 1;
        out.push_str(&format!(
            "<navPoint id=\"navpoint-{id}\" playOrder=\"{play}\"><navLabel><text>"
        ));
        escape::write_text(&label(&e.label), out);
        out.push_str("</text></navLabel><content src=\"");
        escape::write_attr(&references.encode(&e.href), out);
        out.push_str("\"/>\n");
        ncx_points(&e.children, references, out, order, orders, id);
        out.push_str("</navPoint>\n");
    }
}

#[cfg(test)]
#[path = "epub_out_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "epub_out_active_content_tests.rs"]
mod active_content_tests;
