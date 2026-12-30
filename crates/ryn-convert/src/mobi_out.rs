//! The canonical text of each section equals the canonical text of its spine document
//! (`ryn_formats::ChapterText`): the writer adds, loses, and changes no character. Every Kindle
//! reads MOBI 6, also the models of firmware 1 to 4.

use ryn_text::text;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;

use image::{DynamicImage, RgbImage, imageops::FilterType};
use ryn_formats::safe_markup::{Action, css_marks, element_action, split_css, without_comments};
use ryn_formats::{Token, Tokenizer, decode_text_file, local_name, resolve_href};
use ryn_parse::{escape, percent};
use sha2::{Digest, Sha256};

use crate::ConvertError;
use crate::html::is_block;
use crate::mobi::{COMPRESSION_PALMDOC, ENCODING_UTF8, NO_INDEX};
use crate::opf::{MAX_FILES, check_drm, href_path, lookup, opf_path, read_listed};
use crate::xml::{self, XmlElement};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MobiMeta {
    pub title: String,
    pub authors: Vec<String>,
    pub language: Option<String>,
    pub uid: u32,
    /// In seconds since the Unix epoch. The same book needs the same bytes at each send, so that a
    /// second send finds it on the device.
    pub created: u32,
    pub asin: Option<String>,
    pub publisher: Option<String>,
    pub description: Option<String>,
    pub content_type: ryn_api::KindleContentType,
}

/// `start` and `end` are bytes of the uncompressed text of the MOBI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MobiSection {
    pub chapter: String,
    pub start: u32,
    pub end: u32,
}

#[derive(Debug, Clone)]
pub struct MobiOutput {
    pub bytes: Vec<u8>,
    pub sections: Vec<MobiSection>,
}

const RECORD_SIZE: usize = 4096;

/// The largest image record. A larger image becomes a JPEG that fits.
const MAX_IMAGE: usize = if cfg!(test) { 32 * 1024 } else { 127 * 1024 };

const THUMBNAIL: (u32, u32) = (180, 240);

/// The largest Kindle screen is 1448 pixels high.
const LONGEST_SIDE: u32 = 1600;

/// A Palm database counts at most `u16::MAX` records, and 5 of them hold no text (record 0, the
/// padding, FLIS, FCIS, and the end).
const MAX_TEXT: usize = (u16::MAX as usize - 5) * RECORD_SIZE;

/// The CSS rules that the writer reads in one book. The largest book of `corpus/` uses about
/// 23,000.
const MAX_STYLE_RULES: usize = 1_000_000;

/// The largest document of `corpus/` has about 76,000 elements, open and closed.
const MAX_OPEN_ELEMENTS: usize = 200_000;

const MOBI_HEADER_LENGTH: usize = 0xE8;

const FILEPOS_PLACEHOLDER: &str = "0000000000";

/// The void elements of the canonical-text rules (`ryn_formats` `booktext.rs`).
const VOID: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

const EOF_RECORD: &[u8] = b"\xe9\x8e\r\n";

const FLIS: [u8; 36] = [
    b'F', b'L', b'I', b'S', 0, 0, 0, 8, 0, 0x41, 0, 0, 0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0, 1, 0,
    3, 0, 0, 0, 3, 0, 0, 0, 1, 0xFF, 0xFF, 0xFF, 0xFF,
];

impl MobiMeta {
    pub fn from_epub(epub: &Path) -> Result<MobiMeta, ConvertError> {
        let bytes = std::fs::read(epub)?;
        let package = Package::read(&bytes)?;
        Ok(package.metadata(&bytes))
    }
}

pub fn epub_to_mobi6(epub: &Path, meta: &MobiMeta) -> Result<MobiOutput, ConvertError> {
    epub_bytes_to_mobi6(&std::fs::read(epub)?, meta)
}

pub fn epub_bytes_to_mobi6(epub: &[u8], meta: &MobiMeta) -> Result<MobiOutput, ConvertError> {
    let package = Package::read(epub)?;
    let mut writer = Writer::new(&package);
    writer.write_text()?;
    let cover = package
        .cover_path()
        .and_then(|path| writer.images.index(&package, &path))
        .map(|index| {
            let record = &writer.images.records[index - 1];
            let thumbnail = ryn_formats::raster::decode_scaled(record, THUMBNAIL.0, THUMBNAIL.1)
                .map(|image| thumbnail(&image))
                .map(|bytes| {
                    writer.images.records.push(bytes);
                    writer.images.records.len() - 1
                });
            (index - 1, thumbnail)
        });
    let Writer {
        out,
        sections,
        images,
        ..
    } = writer;
    let bytes = assemble(meta, out.as_bytes(), &images.records, cover)?;
    Ok(MobiOutput { bytes, sections })
}

struct Item {
    id: String,
    /// A `\` of the manifest stays in it, as in the paths of `ryn_formats`.
    name: String,
    /// The path in `Package::files`, with `/`.
    href: String,
    media_type: String,
    properties: String,
}

struct SpineDocument {
    name: String,
    path: String,
}

struct Package {
    files: BTreeMap<String, Vec<u8>>,
    opf_path: String,
    opf: XmlElement,
    items: Vec<Item>,
    /// In reading order. Each file is here once, so that a short package cannot repeat a large
    /// document.
    spine: Vec<SpineDocument>,
    by_path: HashMap<String, usize>,
    by_lowercase: HashMap<String, usize>,
    lowercase: HashMap<String, String>,
}

fn lowercase_names(files: &BTreeMap<String, Vec<u8>>) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for name in files.keys() {
        out.entry(name.to_ascii_lowercase())
            .or_insert_with(|| name.clone());
    }
    out
}

/// As `opf::lookup`, but without a search through every entry for each path.
fn find_entry<'a>(
    files: &'a BTreeMap<String, Vec<u8>>,
    lowercase: &HashMap<String, String>,
    path: &str,
) -> Option<(&'a String, &'a Vec<u8>)> {
    files.get_key_value(path).or_else(|| {
        lowercase
            .get(&path.to_ascii_lowercase())
            .and_then(|name| files.get_key_value(name.as_str()))
    })
}

fn directory(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..=i])
}

fn is_external(href: &str) -> bool {
    let lower = href.trim().to_ascii_lowercase();
    ["http:", "https:", "mailto:", "ftp:", "tel:"]
        .iter()
        .any(|s| lower.starts_with(s))
}

fn attribute<'a>(attrs: &'a [(&str, String)], name: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|(n, _)| local_name(n) == name)
        .map(|(_, v)| v.trim())
        .filter(|v| !v.is_empty())
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Target {
    Document(usize),
    Id(usize, String),
}

impl Package {
    fn read(bytes: &[u8]) -> Result<Package, ConvertError> {
        let files = read_listed(bytes)?;
        check_drm(&files)?;
        let opf_path =
            // Not UI text: a detail of the converter, for developers.
            opf_path(&files).ok_or_else(|| ConvertError::corrupt("no package document"))?;
        let (_, opf_bytes) = lookup(&files, &opf_path)
            // Not UI text: a detail of the converter, for developers.
            .ok_or_else(|| ConvertError::corrupt("no package document"))?;
        let opf = xml::parse(&decode_text_file(opf_bytes));
        let base = directory(&opf_path).to_owned();
        let items: Vec<Item> = opf
            .find("manifest")
            .map(|manifest| {
                manifest
                    .descendants()
                    .into_iter()
                    .filter(|e| e.local() == "item")
                    .take(MAX_FILES)
                    .map(|e| Item {
                        id: e.attr("id").unwrap_or_default().to_owned(),
                        name: resolve_href(&base, e.attr("href").unwrap_or_default()),
                        href: href_path(&base, e.attr("href").unwrap_or_default()),
                        media_type: e
                            .attr("media-type")
                            .unwrap_or_default()
                            .to_ascii_lowercase(),
                        properties: e.attr("properties").unwrap_or_default().to_owned(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut by_id: HashMap<&str, &Item> = HashMap::new();
        for item in &items {
            by_id.entry(item.id.as_str()).or_insert(item);
        }
        // Read the spine as `ryn_formats::Epub::spine_documents` does.
        let spine: Vec<SpineDocument> = opf
            .find("spine")
            .map(|spine| {
                spine
                    .descendants()
                    .into_iter()
                    .filter(|e| e.local() == "itemref")
                    .take(MAX_FILES)
                    .filter_map(|e| {
                        let idref = e.attr("idref")?;
                        let item = *by_id.get(idref)?;
                        let is_document = item.media_type.contains("html")
                            || [".xhtml", ".html", ".htm"]
                                .iter()
                                .any(|ext| item.href.to_ascii_lowercase().ends_with(ext));
                        is_document.then(|| SpineDocument {
                            name: item.name.clone(),
                            path: item.href.clone(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        drop(by_id);
        let lowercase = lowercase_names(&files);
        if !spine
            .iter()
            .any(|document| find_entry(&files, &lowercase, &document.path).is_some())
        {
            // Not UI text: a detail of the converter, for developers.
            return Err(ConvertError::corrupt("the EPUB has no spine documents"));
        }
        let mut seen: HashSet<String> = HashSet::new();
        let spine: Vec<SpineDocument> = spine
            .into_iter()
            .filter(|SpineDocument { path, .. }| {
                let key = find_entry(&files, &lowercase, path)
                    .map_or_else(|| path.to_ascii_lowercase(), |(entry, _)| entry.clone());
                seen.insert(key)
            })
            .collect();
        let mut by_path = HashMap::new();
        let mut by_lowercase = HashMap::new();
        for (index, SpineDocument { path, .. }) in spine.iter().enumerate() {
            by_path.entry(path.clone()).or_insert(index);
            by_lowercase
                .entry(path.to_ascii_lowercase())
                .or_insert(index);
        }
        Ok(Package {
            files,
            opf_path,
            opf,
            items,
            spine,
            by_path,
            by_lowercase,
            lowercase,
        })
    }

    fn file(&self, path: &str) -> Option<&[u8]> {
        self.entry(path).map(|(_, bytes)| bytes.as_slice())
    }

    fn entry(&self, path: &str) -> Option<(&String, &Vec<u8>)> {
        find_entry(&self.files, &self.lowercase, path)
    }

    fn document_index(&self, path: &str) -> Option<usize> {
        self.by_path
            .get(path)
            .copied()
            .or_else(|| self.by_lowercase.get(&path.to_ascii_lowercase()).copied())
    }

    fn target(&self, from: &str, href: &str) -> Option<Target> {
        let href = href.trim();
        if href.is_empty() || is_external(href) {
            return None;
        }
        let (path, fragment) = match href.split_once('#') {
            Some((p, f)) => (p, Some(f)),
            None => (href, None),
        };
        let path = if path.is_empty() {
            from.to_owned()
        } else {
            href_path(directory(from), path)
        };
        let document = self.document_index(&path)?;
        Some(
            match fragment.map(percent::decode).filter(|f| !f.is_empty()) {
                Some(id) => Target::Id(document, id),
                None => Target::Document(document),
            },
        )
    }

    fn cover_path(&self) -> Option<String> {
        if let Some(item) = self.items.iter().find(|item| {
            item.properties
                .split_whitespace()
                .any(|p| p == "cover-image")
        }) {
            return Some(item.href.clone());
        }
        let content = self
            .opf
            .find("metadata")?
            .descendants()
            .into_iter()
            .find(|e| e.local() == "meta" && e.attr("name").map(str::trim) == Some("cover"))?
            .attr("content")?
            .trim()
            .to_owned();
        self.items
            .iter()
            .find(|item| item.id == content)
            .or_else(|| {
                let is_named = ryn_formats::names_cover_path(&content, directory(&self.opf_path));
                self.items
                    .iter()
                    .find(|item| item.media_type.starts_with("image/") && is_named(&item.href))
            })
            .map(|item| item.href.clone())
    }

    fn guide(&self) -> Vec<(&'static str, String, Target)> {
        let mut found: Vec<(&'static str, String, Target)> = Vec::new();
        let mut add = |kind: &'static str, title: String, target: Option<Target>| {
            if let Some(target) = target
                && !found.iter().any(|(k, _, _)| *k == kind)
            {
                found.push((kind, title, target));
            }
        };
        if let Some(guide) = self.opf.find("guide") {
            for reference in guide
                .descendants()
                .into_iter()
                .filter(|e| e.local() == "reference")
            {
                let kind = match reference
                    .attr("type")
                    .map(|t| t.trim().to_ascii_lowercase())
                    .as_deref()
                {
                    Some("toc") => "toc",
                    Some("text" | "start") => "text",
                    _ => continue,
                };
                let title = reference
                    .attr("title")
                    .unwrap_or_default()
                    .trim()
                    .to_owned();
                let target = reference
                    .attr("href")
                    .and_then(|href| self.target(&self.opf_path, href));
                add(kind, title, target);
            }
        }
        let nav = self
            .items
            .iter()
            .find(|item| item.properties.split_whitespace().any(|p| p == "nav"));
        if let Some(nav) = nav
            && let Some(bytes) = self.file(&nav.href)
        {
            let html = decode_text_file(bytes);
            let mut depth = 0usize;
            let mut landmarks: Option<usize> = None;
            let mut link: Option<(&'static str, String, Option<Target>)> = None;
            for token in Tokenizer::new(&html) {
                match token {
                    Token::Start {
                        name,
                        attrs,
                        self_closing,
                    } => {
                        let name = local_name(name);
                        let types: Vec<&str> = attribute(&attrs, "type")
                            .map(|t| t.split_whitespace().collect())
                            .unwrap_or_default();
                        if name == "nav" && !self_closing {
                            depth += 1;
                            if types.contains(&"landmarks") && landmarks.is_none() {
                                landmarks = Some(depth);
                            }
                        } else if name == "a" && landmarks.is_some() {
                            let kind = if types.contains(&"toc") {
                                "toc"
                            } else if types.contains(&"bodymatter") {
                                "text"
                            } else {
                                continue;
                            };
                            let target = attribute(&attrs, "href")
                                .and_then(|href| self.target(&nav.href, href));
                            link = Some((kind, String::new(), target));
                        }
                    }
                    Token::End { name } => {
                        let name = local_name(name);
                        if name == "nav" {
                            if landmarks == Some(depth) {
                                landmarks = None;
                            }
                            depth = depth.saturating_sub(1);
                        } else if name == "a"
                            && let Some((kind, title, target)) = link.take()
                        {
                            let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
                            add(kind, title, target);
                        }
                    }
                    Token::Text(text) => {
                        if let Some((_, title, _)) = &mut link {
                            title.push_str(&text);
                        }
                    }
                    Token::Raw(_) => {}
                }
            }
        }
        found
    }

    fn metadata(&self, file: &[u8]) -> MobiMeta {
        let elements = self
            .opf
            .find("metadata")
            .map(|m| m.descendants())
            .unwrap_or_default();
        let texts = |local: &str| -> Vec<String> {
            elements
                .iter()
                .filter(|e| e.local() == local)
                .map(|e| e.text())
                .filter(|t| !t.is_empty())
                .collect()
        };
        let names_author = |role: &str| role.trim().eq_ignore_ascii_case("aut");
        let mut author_roles: HashMap<&str, bool> = HashMap::new();
        for meta in elements.iter().filter(|e| e.local() == "meta") {
            if meta.attr("property") == Some("role")
                && let Some(target) = meta.attr("refines")
            {
                *author_roles
                    .entry(target.trim_start_matches('#'))
                    .or_default() |= names_author(&meta.text());
            }
        }
        let is_author = |e: &XmlElement| match e.attr("role") {
            Some(role) => names_author(role),
            None => e
                .attr("id")
                .and_then(|id| author_roles.get(id).copied())
                .unwrap_or(true),
        };
        let creators: Vec<(String, bool)> = elements
            .iter()
            .filter(|e| e.local() == "creator")
            .map(|e| (e.text(), is_author(e)))
            .filter(|(name, _)| !name.is_empty())
            .collect();
        let mut authors: Vec<String> = Vec::new();
        for (name, is_author) in &creators {
            if *is_author && !authors.contains(name) {
                authors.push(name.clone());
            }
        }
        if authors.is_empty() {
            for (name, _) in creators {
                if !authors.contains(&name) {
                    authors.push(name);
                }
            }
        }
        let hash = Sha256::digest(file);
        MobiMeta {
            title: texts("title").into_iter().next().unwrap_or_default(),
            authors,
            language: texts("language").into_iter().next(),
            uid: u32::from_be_bytes(
                hash[..4]
                    .try_into()
                    .expect("`..4` is the length of the array"),
            ),
            created: 0,
            asin: None,
            publisher: texts("publisher").into_iter().next(),
            description: texts("description").into_iter().next(),
            content_type: ryn_api::KindleContentType::Ebok,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Props {
    /// `Some(None)` for left or justified text.
    align: Option<Option<&'static str>>,
    bold: Option<bool>,
    italic: Option<bool>,
    underline: Option<bool>,
    strike: Option<bool>,
}

impl Props {
    fn merge(&mut self, other: Props) {
        self.align = other.align.or(self.align);
        self.bold = other.bold.or(self.bold);
        self.italic = other.italic.or(self.italic);
        self.underline = other.underline.or(self.underline);
        self.strike = other.strike.or(self.strike);
    }

    fn parse(declarations: &str) -> Props {
        let mut props = Props::default();
        for declaration in split_css(declarations, b';') {
            let Some((name, value)) = declaration.split_once(':') else {
                continue;
            };
            let name = name.trim().to_ascii_lowercase();
            let value = value.to_ascii_lowercase().replace("!important", "");
            let value = value.trim();
            match name.as_str() {
                "text-align" => {
                    props.align = match value {
                        "center" => Some(Some("center")),
                        "right" | "end" => Some(Some("right")),
                        "left" | "justify" | "start" => Some(None),
                        _ => props.align,
                    }
                }
                "font-weight" => {
                    props.bold = match value {
                        "bold" | "bolder" | "600" | "700" | "800" | "900" => Some(true),
                        "normal" | "lighter" | "100" | "200" | "300" | "400" | "500" => Some(false),
                        _ => props.bold,
                    }
                }
                "font-style" => {
                    props.italic = match value {
                        "italic" | "oblique" => Some(true),
                        "normal" => Some(false),
                        _ => props.italic,
                    }
                }
                "text-decoration" | "text-decoration-line" => {
                    if value.contains("underline") {
                        props.underline = Some(true);
                    }
                    if value.contains("line-through") {
                        props.strike = Some(true);
                    }
                    if value == "none" {
                        props.underline = Some(false);
                        props.strike = Some(false);
                    }
                }
                _ => {}
            }
        }
        props
    }
}

#[derive(Debug, Clone)]
struct Rule {
    tag: Option<String>,
    class: Option<String>,
    props: Props,
}

impl Rule {
    fn specificity(&self) -> u8 {
        u8::from(self.tag.is_some()) + 2 * u8::from(self.class.is_some())
    }
}

fn too_many_rules() -> ConvertError {
    ConvertError::Unsupported(text!("convert-styles-too-large-mobi").into())
}

fn parse_rules(css: &str, rules: &mut Vec<Rule>, limit: usize) -> Result<(), ConvertError> {
    let css = without_comments(css);
    let css = css.replace("<!--", " ").replace("-->", " ");
    let mut rest = css.as_str();
    while let Some((open, _)) = css_marks(rest).find(|(_, mark)| *mark == b'{') {
        let before = &rest[..open];
        let last = css_marks(before)
            .filter(|(_, mark)| matches!(mark, b';' | b'}'))
            .last();
        let prelude = before[last.map_or(0, |(at, _)| at + 1)..].trim();
        let mut depth = 0usize;
        let mut end = rest.len();
        for (i, mark) in css_marks(&rest[open..]) {
            match mark {
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = open + i;
                        break;
                    }
                }
                _ => {}
            }
        }
        let block = &rest[open + 1..end.max(open + 1)];
        if !prelude.starts_with('@') {
            let props = Props::parse(block);
            if props != Props::default() {
                for selector in split_css(prelude, b',') {
                    if let Some((tag, class)) = simple_selector(selector.trim()) {
                        if rules.len() >= limit {
                            return Err(too_many_rules());
                        }
                        rules.push(Rule { tag, class, props });
                    }
                }
            }
        }
        rest = rest.get(end + 1..).unwrap_or("");
    }
    Ok(())
}

fn simple_selector(selector: &str) -> Option<(Option<String>, Option<String>)> {
    let is_name = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
    };
    let (tag, class) = match selector.split_once('.') {
        Some((tag, class)) => (tag, Some(class)),
        None => (selector, None),
    };
    if !(tag.is_empty() || is_name(tag)) || class.is_some_and(|c| !is_name(c)) {
        return None;
    }
    if tag.is_empty() && class.is_none() {
        return None;
    }
    Some((
        (!tag.is_empty()).then(|| tag.to_ascii_lowercase()),
        class.map(str::to_owned),
    ))
}

#[derive(Debug, Clone, Copy, Default)]
struct Winners {
    align: Option<(usize, Option<&'static str>)>,
    bold: Option<(usize, bool)>,
    italic: Option<(usize, bool)>,
    underline: Option<(usize, bool)>,
    strike: Option<(usize, bool)>,
}

fn later<T: Copy>(a: Option<(usize, T)>, b: Option<(usize, T)>) -> Option<(usize, T)> {
    match (a, b) {
        (Some(a), Some(b)) => Some(if b.0 > a.0 { b } else { a }),
        (a, None) => a,
        (None, b) => b,
    }
}

impl Winners {
    fn set(&mut self, place: usize, props: Props) {
        if let Some(align) = props.align {
            self.align = Some((place, align));
        }
        for (value, slot) in [
            (props.bold, &mut self.bold),
            (props.italic, &mut self.italic),
            (props.underline, &mut self.underline),
            (props.strike, &mut self.strike),
        ] {
            if let Some(value) = value {
                *slot = Some((place, value));
            }
        }
    }

    fn merge(&mut self, other: &Winners) {
        self.align = later(self.align, other.align);
        self.bold = later(self.bold, other.bold);
        self.italic = later(self.italic, other.italic);
        self.underline = later(self.underline, other.underline);
        self.strike = later(self.strike, other.strike);
    }

    fn props(&self) -> Props {
        Props {
            align: self.align.map(|(_, v)| v),
            bold: self.bold.map(|(_, v)| v),
            italic: self.italic.map(|(_, v)| v),
            underline: self.underline.map(|(_, v)| v),
            strike: self.strike.map(|(_, v)| v),
        }
    }
}

#[derive(Default)]
struct Styles {
    by_tag: HashMap<String, Winners>,
    by_class: HashMap<String, Winners>,
    by_tag_class: HashMap<String, HashMap<String, Winners>>,
}

impl Styles {
    fn new(rules: Vec<Rule>) -> Styles {
        let mut styles = Styles::default();
        for (place, rule) in rules.into_iter().enumerate() {
            let winners = match (rule.tag, rule.class) {
                (Some(tag), None) => styles.by_tag.entry(tag).or_default(),
                (None, Some(class)) => styles.by_class.entry(class).or_default(),
                (Some(tag), Some(class)) => styles
                    .by_tag_class
                    .entry(tag)
                    .or_default()
                    .entry(class)
                    .or_default(),
                (None, None) => continue,
            };
            winners.set(place, rule.props);
        }
        styles
    }

    fn props(&self, name: &str, attrs: &[(&str, String)]) -> Props {
        let classes: Vec<&str> = attribute(attrs, "class")
            .map(|c| c.split_whitespace().collect())
            .unwrap_or_default();
        let mut winners = Winners::default();
        if let Some(found) = self.by_tag.get(name) {
            winners.merge(found);
        }
        let by_class_of_tag = self.by_tag_class.get(name);
        for class in classes {
            if let Some(found) = self.by_class.get(class) {
                winners.merge(found);
            }
            if let Some(found) = by_class_of_tag.and_then(|m| m.get(class)) {
                winners.merge(found);
            }
        }
        let mut props = winners.props();
        if let Some(style) = attribute(attrs, "style") {
            props.merge(Props::parse(&without_comments(style)));
        }
        props
    }
}

enum Kind {
    Block(&'static str),
    Inline(&'static str),
    Link,
    Image,
    Unwrap,
}

const MOBI_BLOCKS: [&str; 23] = [
    "p",
    "div",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "blockquote",
    "ul",
    "ol",
    "li",
    "dl",
    "dt",
    "dd",
    "table",
    "tr",
    "td",
    "th",
    "caption",
    "pre",
    "br",
    "hr",
];

fn kind(name: &str) -> Kind {
    if let Some(tag) = MOBI_BLOCKS.iter().find(|&&tag| tag == name) {
        return Kind::Block(tag);
    }
    let kind = match name {
        "b" | "strong" => Kind::Inline("b"),
        "i" | "em" | "cite" | "var" | "dfn" => Kind::Inline("i"),
        "u" | "ins" => Kind::Inline("u"),
        "s" | "strike" | "del" => Kind::Inline("strike"),
        "sup" => Kind::Inline("sup"),
        "sub" => Kind::Inline("sub"),
        "small" => Kind::Inline("small"),
        "big" => Kind::Inline("big"),
        "tt" | "code" | "kbd" | "samp" => Kind::Inline("tt"),
        "font" => Kind::Inline("font"),
        "a" => Kind::Link,
        "img" | "image" => Kind::Image,
        name if is_block(name) => Kind::Block("div"),
        _ => Kind::Unwrap,
    };
    debug_assert!(
        matches!(kind, Kind::Block(_)) == is_block(name),
        "{name} keeps its kind"
    );
    kind
}

struct Open {
    name: String,
    close: String,
    skips: bool,
}

fn close_named(
    name: &str,
    stack: &mut Vec<Open>,
    open: &mut HashMap<String, usize>,
    out: &mut String,
) -> usize {
    if !open.contains_key(name) {
        return 0;
    }
    let mut skipped = 0;
    if let Some(at) = stack.iter().rposition(|o| o.name == name) {
        for element in stack.drain(at..).rev() {
            let left = open.get_mut(&element.name).map(|count| {
                *count -= 1;
                *count
            });
            if left == Some(0) {
                open.remove(&element.name);
            }
            if element.skips {
                skipped += 1;
            } else {
                out.push_str(&element.close);
            }
        }
    }
    skipped
}

#[derive(Default)]
struct Images {
    records: Vec<Vec<u8>>,
    /// Counted from 1. `None` for a path that gives no image that a Kindle shows.
    by_path: HashMap<String, Option<usize>>,
    by_entry: HashMap<String, Option<usize>>,
}

impl Images {
    fn index(&mut self, package: &Package, path: &str) -> Option<usize> {
        if let Some(index) = self.by_path.get(path) {
            return *index;
        }
        let index = package.entry(path).and_then(|(entry, bytes)| {
            if let Some(index) = self.by_entry.get(entry) {
                return *index;
            }
            let index = prepare_image(entry, bytes).map(|bytes| {
                self.records.push(bytes);
                self.records.len()
            });
            self.by_entry.insert(entry.clone(), index);
            index
        });
        self.by_path.insert(path.to_owned(), index);
        index
    }
}

struct Writer<'p> {
    package: &'p Package,
    out: String,
    sections: Vec<MobiSection>,
    starts: Vec<usize>,
    patches: Vec<(usize, Target)>,
    ids: HashMap<(usize, String), usize>,
    images: Images,
    sheets: HashMap<String, Vec<Rule>>,
    styles_by_sources: HashMap<Vec<StyleSource>, Rc<Styles>>,
    style_rules: usize,
    max_style_rules: usize,
    max_open_elements: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum StyleSource {
    Sheet(String),
    Element(String),
}

fn too_long() -> ConvertError {
    ConvertError::Unsupported(text!("convert-too-long-mobi").into())
}

impl<'p> Writer<'p> {
    fn new(package: &'p Package) -> Writer<'p> {
        Writer {
            package,
            out: String::new(),
            sections: Vec::new(),
            starts: Vec::new(),
            patches: Vec::new(),
            ids: HashMap::new(),
            images: Images::default(),
            sheets: HashMap::new(),
            styles_by_sources: HashMap::new(),
            style_rules: 0,
            max_style_rules: MAX_STYLE_RULES,
            max_open_elements: MAX_OPEN_ELEMENTS,
        }
    }

    fn filepos(&mut self, target: Target) {
        self.patches.push((self.out.len(), target));
        self.out.push_str(FILEPOS_PLACEHOLDER);
    }

    fn write_text(&mut self) -> Result<(), ConvertError> {
        let package = self.package;
        self.out.push_str("<html><head><guide>");
        for (kind, title, target) in package.guide() {
            self.out.push_str("<reference type=\"");
            self.out.push_str(kind);
            self.out.push_str("\" title=\"");
            let title = if title.is_empty() {
                if kind == "toc" {
                    // Not UI text: a text of the converted book file, not of the UI.
                    "Table of Contents"
                } else {
                    // Not UI text: a text of the converted book file, not of the UI.
                    "Start"
                }
            } else {
                title.as_str()
            };
            escape::write_attr(title, &mut self.out);
            self.out.push_str("\" filepos=");
            self.filepos(target);
            self.out.push_str(" />");
        }
        self.out.push_str("</guide></head><body>");
        for (index, SpineDocument { name, path }) in package.spine.iter().enumerate() {
            if index > 0 {
                self.out.push_str("<mbp:pagebreak/>");
            }
            let start = self.out.len();
            self.starts.push(start);
            self.out.push_str("<div>");
            if let Some(bytes) = package.file(path) {
                let html = decode_text_file(bytes);
                self.document(index, path, &html)?;
            }
            self.out.push_str("</div>");
            if self.out.len() > MAX_TEXT {
                return Err(too_long());
            }
            self.sections.push(MobiSection {
                chapter: name.clone(),
                start: start as u32,
                end: self.out.len() as u32,
            });
        }
        self.out.push_str("</body></html>");
        for (at, target) in std::mem::take(&mut self.patches) {
            let offset = match &target {
                Target::Id(document, id) => self
                    .ids
                    .get(&(*document, id.clone()))
                    .copied()
                    .unwrap_or(self.starts[*document]),
                Target::Document(document) => self.starts[*document],
            };
            let digits = format!("{offset:010}");
            self.out
                .replace_range(at..at + FILEPOS_PLACEHOLDER.len(), &digits);
        }
        Ok(())
    }

    /// A style sheet that the document links more than once counts at its last link only: its rules
    /// at an earlier link lose to the same rules at the last one.
    fn styles(&mut self, path: &str, html: &str) -> Result<Rc<Styles>, ConvertError> {
        let mut sources: Vec<StyleSource> = Vec::new();
        let mut in_style = false;
        for token in Tokenizer::new(html) {
            match token {
                Token::Start { name, attrs, .. } => {
                    let name = local_name(name);
                    in_style = name == "style";
                    let stylesheet = attribute(&attrs, "rel").is_some_and(|r| {
                        let names =
                            |rel: &str| r.split_whitespace().any(|r| r.eq_ignore_ascii_case(rel));
                        names("stylesheet") && !names("alternate")
                    });
                    if name == "link"
                        && stylesheet
                        && let Some(href) = attribute(&attrs, "href")
                    {
                        let sheet = href_path(directory(path), href);
                        let sheet = self
                            .package
                            .entry(&sheet)
                            .map_or_else(|| sheet.to_ascii_lowercase(), |(entry, _)| entry.clone());
                        sources.push(StyleSource::Sheet(sheet));
                    }
                }
                Token::Raw(css) if in_style => sources.push(StyleSource::Element(css.to_owned())),
                Token::End { name } if local_name(name) == "body" => break,
                _ => {}
            }
        }
        let mut linked: HashSet<String> = HashSet::new();
        let mut keep: Vec<bool> = vec![true; sources.len()];
        for (at, source) in sources.iter().enumerate().rev() {
            if let StyleSource::Sheet(sheet) = source {
                keep[at] = linked.insert(sheet.clone());
            }
        }
        let sources: Vec<StyleSource> = sources
            .into_iter()
            .zip(keep)
            .filter_map(|(source, keep)| keep.then_some(source))
            .collect();
        if let Some(styles) = self.styles_by_sources.get(&sources) {
            return Ok(Rc::clone(styles));
        }
        let room = self.max_style_rules.saturating_sub(self.style_rules);
        let package = self.package;
        let mut rules: Vec<Rule> = Vec::new();
        for source in &sources {
            match source {
                StyleSource::Sheet(sheet) => {
                    if !self.sheets.contains_key(sheet) {
                        let mut parsed = Vec::new();
                        if let Some(bytes) = package.file(sheet) {
                            parse_rules(&decode_text_file(bytes), &mut parsed, room - rules.len())?;
                        }
                        self.sheets.insert(sheet.clone(), parsed);
                    }
                    let parsed = &self.sheets[sheet];
                    if rules.len() + parsed.len() > room {
                        return Err(too_many_rules());
                    }
                    rules.extend(parsed.iter().cloned());
                }
                StyleSource::Element(css) => parse_rules(css, &mut rules, room)?,
            }
        }
        self.style_rules += rules.len();
        // Keep the sort stable: among equal selectors, the later rule wins.
        rules.sort_by_key(Rule::specificity);
        let styles = Rc::new(Styles::new(rules));
        self.styles_by_sources.insert(sources, Rc::clone(&styles));
        Ok(styles)
    }

    fn document(&mut self, index: usize, path: &str, html: &str) -> Result<(), ConvertError> {
        let styles = self.styles(path, html)?;
        let mut stack: Vec<Open> = Vec::new();
        // The count of open elements of each name, so that an end tag of a name that is not open
        // does not search the whole stack.
        let mut open: HashMap<String, usize> = HashMap::new();
        let mut skip = 0usize;
        for token in Tokenizer::new(html) {
            if self.out.len() > MAX_TEXT {
                return Err(too_long());
            }
            match token {
                Token::Start {
                    name,
                    attrs,
                    self_closing,
                } => {
                    let name = local_name(name);
                    while name == "body" && open.contains_key("head") {
                        skip -= close_named("head", &mut stack, &mut open, &mut self.out);
                    }
                    let void = self_closing || VOID.contains(&name.as_str());
                    if !void && stack.len() >= self.max_open_elements {
                        return Err(too_long());
                    }
                    let skips = matches!(name.as_str(), "head" | "title")
                        || element_action(&name, attrs.iter().map(|(n, v)| (*n, v.as_str())))
                            == Action::Remove;
                    if skips || skip > 0 {
                        if !void {
                            skip += usize::from(skips);
                            *open.entry(name.clone()).or_default() += 1;
                            stack.push(Open {
                                name,
                                close: String::new(),
                                skips,
                            });
                        }
                        continue;
                    }
                    for id in [
                        attribute(&attrs, "id"),
                        attribute(&attrs, "name").filter(|_| name == "a"),
                    ]
                    .into_iter()
                    .flatten()
                    {
                        self.ids
                            .entry((index, id.to_owned()))
                            .or_insert(self.out.len());
                    }
                    let close = self.start(path, &name, &attrs, &styles);
                    if void {
                        self.out.push_str(&close);
                    } else {
                        *open.entry(name.clone()).or_default() += 1;
                        stack.push(Open {
                            name,
                            close,
                            skips: false,
                        });
                    }
                }
                Token::End { name } => {
                    let name = local_name(name);
                    skip -= close_named(&name, &mut stack, &mut open, &mut self.out);
                }
                Token::Text(text) => {
                    if skip == 0 {
                        escape::write_text(&text, &mut self.out);
                    }
                }
                Token::Raw(_) => {}
            }
        }
        for element in stack.into_iter().rev() {
            if !element.skips {
                self.out.push_str(&element.close);
            }
        }
        Ok(())
    }

    fn start(
        &mut self,
        path: &str,
        name: &str,
        attrs: &[(&str, String)],
        styles: &Styles,
    ) -> String {
        let props = styles.props(name, attrs);
        let mut close = String::new();
        match kind(name) {
            Kind::Block(tag @ ("br" | "hr")) => {
                self.out.push('<');
                self.out.push_str(tag);
                self.out.push_str("/>");
                return close;
            }
            Kind::Block(tag) => {
                self.out.push('<');
                self.out.push_str(tag);
                self.block_attributes(tag, attrs, props);
                self.out.push('>');
                if !matches!(tag, "ul" | "ol" | "dl" | "table" | "tr") {
                    close = self.wraps(props);
                }
                close.push_str("</");
                close.push_str(tag);
                close.push('>');
            }
            Kind::Inline(tag) => {
                self.out.push('<');
                self.out.push_str(tag);
                if tag == "font" {
                    for name in ["size", "color"] {
                        if let Some(value) = attribute(attrs, name).filter(|v| {
                            v.chars()
                                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '#' | '+' | '-'))
                        }) {
                            self.out.push_str(&format!(" {name}=\"{value}\""));
                        }
                    }
                }
                self.out.push('>');
                close = self.wraps(props);
                close.push_str("</");
                close.push_str(tag);
                close.push('>');
            }
            Kind::Link => {
                let href = attribute(attrs, "href");
                let target = href.and_then(|h| self.package.target(path, h));
                if let Some(href) = href.filter(|h| is_external(h)) {
                    self.out.push_str("<a href=\"");
                    escape::write_attr(href, &mut self.out);
                    self.out.push_str("\">");
                    close = self.wraps(props);
                    close.push_str("</a>");
                } else if let Some(target) = target {
                    self.out.push_str("<a filepos=");
                    self.filepos(target);
                    self.out.push('>');
                    close = self.wraps(props);
                    close.push_str("</a>");
                } else {
                    close = self.wraps(props);
                }
            }
            Kind::Image => {
                let src = if name == "img" {
                    attribute(attrs, "src")
                } else {
                    attribute(attrs, "href")
                };
                let index = src
                    .filter(|s| !is_external(s) && !s.starts_with("data:"))
                    .map(|s| href_path(directory(path), s))
                    .and_then(|file| self.images.index(self.package, &file));
                if let Some(index) = index {
                    self.out
                        .push_str(&format!("<img recindex=\"{index:05}\"/>"));
                }
            }
            Kind::Unwrap => close = self.wraps(props),
        }
        close
    }

    fn block_attributes(&mut self, tag: &str, attrs: &[(&str, String)], props: Props) {
        let digits = |v: &&str| !v.is_empty() && v.chars().all(|c| c.is_ascii_digit());
        if matches!(
            tag,
            "p" | "div" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "td" | "th" | "caption"
        ) {
            let align = match props.align {
                Some(align) => align,
                None => attribute(attrs, "align")
                    .map(str::to_ascii_lowercase)
                    .and_then(|a| match a.as_str() {
                        "center" => Some("center"),
                        "right" => Some("right"),
                        _ => None,
                    }),
            };
            if let Some(align) = align {
                self.out.push_str(&format!(" align=\"{align}\""));
            }
        }
        let keep: &[&str] = match tag {
            "td" | "th" => &["colspan", "rowspan"],
            "ol" => &["start"],
            "li" => &["value"],
            _ => &[],
        };
        for name in keep {
            if let Some(value) = attribute(attrs, name).filter(digits) {
                self.out.push_str(&format!(" {name}=\"{value}\""));
            }
        }
    }

    fn wraps(&mut self, props: Props) -> String {
        let mut close = String::new();
        for (on, tag) in [
            (props.bold, "b"),
            (props.italic, "i"),
            (props.underline, "u"),
            (props.strike, "strike"),
        ] {
            if on == Some(true) {
                self.out.push_str(&format!("<{tag}>"));
                close.insert_str(0, &format!("</{tag}>"));
            }
        }
        close
    }
}

fn prepare_image(name: &str, bytes: &[u8]) -> Option<Vec<u8>> {
    if ryn_formats::image_too_large(bytes) || !ryn_formats::raster::name_fits(name, bytes) {
        return None;
    }
    if matches!(
        ryn_formats::image_extension(bytes),
        Some("jpg" | "gif" | "png")
    ) && bytes.len() <= MAX_IMAGE
    {
        return Some(bytes.to_vec());
    }
    let image = ryn_formats::raster::decode_scaled(bytes, LONGEST_SIDE, LONGEST_SIDE)?;
    Some(fitting_jpeg(&image, MAX_IMAGE))
}

fn flatten(image: &DynamicImage) -> RgbImage {
    let rgba = image.to_rgba8();
    RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let p = rgba.get_pixel(x, y);
        let alpha = u32::from(p[3]);
        let blend = |c: u8| ((u32::from(c) * alpha + 255 * (255 - alpha)) / 255) as u8;
        image::Rgb([blend(p[0]), blend(p[1]), blend(p[2])])
    })
}

fn jpeg(image: &RgbImage, quality: u8) -> Vec<u8> {
    let mut out = Vec::new();
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality);
    // Encoding into memory does not fail for an RGB image.
    let _ = image.write_with_encoder(encoder);
    out
}

fn fitting_jpeg(image: &DynamicImage, limit: usize) -> Vec<u8> {
    let image = if image.width().max(image.height()) > LONGEST_SIDE {
        image.resize(LONGEST_SIDE, LONGEST_SIDE, FilterType::Triangle)
    } else {
        image.clone()
    };
    let mut rgb = flatten(&image);
    loop {
        for quality in [90, 80, 70, 60] {
            let out = jpeg(&rgb, quality);
            if out.len() <= limit {
                return out;
            }
        }
        let (width, height) = (rgb.width() * 3 / 4, rgb.height() * 3 / 4);
        if width < 16 || height < 16 {
            return jpeg(&rgb, 40);
        }
        rgb = image::imageops::resize(&rgb, width, height, FilterType::Triangle);
    }
}

fn thumbnail(cover: &DynamicImage) -> Vec<u8> {
    jpeg(&flatten(&cover.thumbnail(THUMBNAIL.0, THUMBNAIL.1)), 80)
}

pub(crate) fn palmdoc_compress(input: &[u8]) -> Vec<u8> {
    const WINDOW: usize = 2047;
    const SHORTEST: usize = 3;
    const LONGEST: usize = 10;
    const CHAIN: usize = 64;
    const NONE: u32 = u32::MAX;
    let n = input.len();
    let mut out = Vec::with_capacity(n);
    let mut head = vec![NONE; 1 << 12];
    let mut previous = vec![NONE; n];
    fn hash(input: &[u8], i: usize) -> usize {
        ((usize::from(input[i]) << 8)
            ^ (usize::from(input[i + 1]) << 4)
            ^ usize::from(input[i + 2]))
            & 0xFFF
    }
    let insert = |i: usize, head: &mut [u32], previous: &mut [u32]| {
        if i + SHORTEST <= n {
            let h = hash(input, i);
            previous[i] = head[h];
            head[h] = i as u32;
        }
    };
    let needs_run = |b: u8| matches!(b, 0x01..=0x08 | 0x80..=0xFF);
    let mut i = 0;
    while i < n {
        let (mut length, mut distance) = (0, 0);
        if i + SHORTEST <= n {
            let longest = LONGEST.min(n - i);
            let mut candidate = head[hash(input, i)];
            let mut steps = 0;
            while candidate != NONE && i - candidate as usize <= WINDOW && steps < CHAIN {
                let c = candidate as usize;
                let mut l = 0;
                while l < longest && input[c + l] == input[i + l] {
                    l += 1;
                }
                if l > length {
                    length = l;
                    distance = i - c;
                    if l == longest {
                        break;
                    }
                }
                candidate = previous[c];
                steps += 1;
            }
        }
        if length >= SHORTEST {
            let code = 0x8000 | ((distance as u16) << 3) | (length - SHORTEST) as u16;
            out.extend_from_slice(&code.to_be_bytes());
            for k in i..i + length {
                insert(k, &mut head, &mut previous);
            }
            i += length;
            continue;
        }
        let b = input[i];
        if b == b' ' && i + 1 < n && (0x40..=0x7F).contains(&input[i + 1]) {
            out.push(input[i + 1] ^ 0x80);
            insert(i, &mut head, &mut previous);
            insert(i + 1, &mut head, &mut previous);
            i += 2;
        } else if needs_run(b) {
            let mut end = i + 1;
            while end < n && end - i < 8 && needs_run(input[end]) {
                end += 1;
            }
            out.push((end - i) as u8);
            out.extend_from_slice(&input[i..end]);
            for k in i..end {
                insert(k, &mut head, &mut previous);
            }
            i = end;
        } else {
            out.push(b);
            insert(i, &mut head, &mut previous);
            i += 1;
        }
    }
    out
}

/// Each record ends with the multibyte entry, which bit 0 of the extra record data flags of record
/// 0 announces: the bytes of the next record that complete the last character, then their count.
fn text_records(text: &[u8]) -> Vec<Vec<u8>> {
    text.chunks(RECORD_SIZE)
        .enumerate()
        .map(|(k, chunk)| {
            let mut record = palmdoc_compress(chunk);
            let end = k * RECORD_SIZE + chunk.len();
            let extra = text[end..]
                .iter()
                .take(3)
                .take_while(|&&b| b & 0xC0 == 0x80)
                .count();
            record.extend_from_slice(&text[end..end + extra]);
            record.push(extra as u8);
            record
        })
        .collect()
}

fn locale(language: &str) -> u32 {
    let Some(code) = ryn_api::language_code::two_letter_of(language) else {
        return 0;
    };
    let id = match code.as_str() {
        "ar" => 0x01,
        "bg" => 0x02,
        "ca" => 0x03,
        "zh" => 0x04,
        "cs" => 0x05,
        "da" => 0x06,
        "de" => 0x07,
        "el" => 0x08,
        "en" => 0x09,
        "es" => 0x0A,
        "fi" => 0x0B,
        "fr" => 0x0C,
        "he" => 0x0D,
        "hu" => 0x0E,
        "is" => 0x0F,
        "it" => 0x10,
        "ja" => 0x11,
        "ko" => 0x12,
        "nl" => 0x13,
        "nb" | "nn" | "no" => 0x14,
        "pl" => 0x15,
        "pt" => 0x16,
        "ro" => 0x18,
        "ru" => 0x19,
        "hr" => 0x1A,
        "sk" => 0x1B,
        "sq" => 0x1C,
        "sv" => 0x1D,
        "th" => 0x1E,
        "tr" => 0x1F,
        "ur" => 0x20,
        "id" => 0x21,
        "uk" => 0x22,
        "be" => 0x23,
        "sl" => 0x24,
        "et" => 0x25,
        "lv" => 0x26,
        "lt" => 0x27,
        "fa" => 0x29,
        "vi" => 0x2A,
        "hy" => 0x2B,
        "eu" => 0x2D,
        "mk" => 0x2F,
        "af" => 0x36,
        "ka" => 0x37,
        "hi" => 0x39,
        "ms" => 0x3E,
        "sw" => 0x41,
        "bn" => 0x45,
        "pa" => 0x46,
        "gu" => 0x47,
        "ta" => 0x49,
        "te" => 0x4A,
        "kn" => 0x4B,
        "ml" => 0x4C,
        "mr" => 0x4E,
        _ => return 0,
    };
    (1 << 10) | id
}

fn database_name(title: &str) -> Vec<u8> {
    let mut name: Vec<u8> = title
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c as u8
            } else {
                b'_'
            }
        })
        .take(31)
        .collect();
    if name.iter().all(|&b| b == b'_') {
        name = b"book".to_vec();
    }
    name
}

struct Layout {
    text_records: usize,
    first_non_book: u32,
    first_image: u32,
    last_content: u16,
    flis: u32,
    fcis: u32,
}

fn put_u32(record: &mut [u8], at: usize, value: u32) {
    record[at..at + 4].copy_from_slice(&value.to_be_bytes());
}

fn u32_field(value: usize) -> Result<u32, ConvertError> {
    u32::try_from(value).map_err(|_| too_long())
}

/// [`assemble`] has checked the count of records, so the text length, the count of text records,
/// and the cover indexes fit in their fields.
fn record0(
    meta: &MobiMeta,
    text_length: usize,
    layout: &Layout,
    cover: Option<(usize, Option<usize>)>,
) -> Result<Vec<u8>, ConvertError> {
    let mut exth: Vec<(u32, Vec<u8>)> = Vec::new();
    for author in meta
        .authors
        .iter()
        .map(|a| a.trim())
        .filter(|a| !a.is_empty())
    {
        exth.push((100, author.as_bytes().to_vec()));
    }
    let text = |value: &Option<String>| {
        value
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(|v| v.as_bytes().to_vec())
    };
    if let Some(publisher) = text(&meta.publisher) {
        exth.push((101, publisher));
    }
    if let Some(description) = text(&meta.description) {
        exth.push((103, description));
    }
    if let Some(asin) = text(&meta.asin) {
        exth.push((113, asin.clone()));
        exth.push((504, asin));
    }
    if let Some((cover, thumbnail)) = cover {
        exth.push((201, (cover as u32).to_be_bytes().to_vec()));
        if let Some(thumbnail) = thumbnail {
            exth.push((202, (thumbnail as u32).to_be_bytes().to_vec()));
        }
        exth.push((203, 0u32.to_be_bytes().to_vec()));
    }
    exth.push((501, meta.content_type.code().to_vec()));
    exth.push((503, meta.title.as_bytes().to_vec()));
    if let Some(language) = text(&meta.language) {
        exth.push((524, language));
    }
    let mut block = Vec::new();
    for (kind, data) in &exth {
        block.extend_from_slice(&kind.to_be_bytes());
        block.extend_from_slice(&u32_field(data.len() + 8)?.to_be_bytes());
        block.extend_from_slice(data);
    }
    let mut exth_block = b"EXTH".to_vec();
    exth_block.extend_from_slice(&u32_field(block.len() + 12)?.to_be_bytes());
    exth_block.extend_from_slice(&u32_field(exth.len())?.to_be_bytes());
    exth_block.extend_from_slice(&block);
    while !exth_block.len().is_multiple_of(4) {
        exth_block.push(0);
    }

    let mut r = vec![0u8; 16 + MOBI_HEADER_LENGTH];
    r[0..2].copy_from_slice(&COMPRESSION_PALMDOC.to_be_bytes());
    put_u32(&mut r, 4, text_length as u32);
    r[8..10].copy_from_slice(&(layout.text_records as u16).to_be_bytes());
    r[10..12].copy_from_slice(&(RECORD_SIZE as u16).to_be_bytes());
    r[16..20].copy_from_slice(b"MOBI");
    put_u32(&mut r, 0x14, MOBI_HEADER_LENGTH as u32);
    put_u32(&mut r, 0x18, 2);
    put_u32(&mut r, 0x1C, ENCODING_UTF8);
    put_u32(&mut r, 0x20, meta.uid);
    put_u32(&mut r, 0x24, 6);
    for at in (0x28..0x50).step_by(4) {
        put_u32(&mut r, at, NO_INDEX);
    }
    put_u32(&mut r, 0x50, layout.first_non_book);
    let name_offset = 16 + MOBI_HEADER_LENGTH + exth_block.len();
    put_u32(&mut r, 0x54, u32_field(name_offset)?);
    put_u32(&mut r, 0x58, u32_field(meta.title.len())?);
    put_u32(&mut r, 0x5C, meta.language.as_deref().map_or(0, locale));
    put_u32(&mut r, 0x68, 6);
    put_u32(&mut r, 0x6C, layout.first_image);
    put_u32(&mut r, 0x80, 0x40);
    put_u32(&mut r, 0xA4, NO_INDEX);
    put_u32(&mut r, 0xA8, NO_INDEX);
    r[0xC0..0xC2].copy_from_slice(&1u16.to_be_bytes());
    r[0xC2..0xC4].copy_from_slice(&layout.last_content.to_be_bytes());
    put_u32(&mut r, 0xC4, 1);
    put_u32(&mut r, 0xC8, layout.fcis);
    put_u32(&mut r, 0xCC, 1);
    put_u32(&mut r, 0xD0, layout.flis);
    put_u32(&mut r, 0xD4, 1);
    put_u32(&mut r, 0xE0, NO_INDEX);
    put_u32(&mut r, 0xE8, NO_INDEX);
    put_u32(&mut r, 0xEC, NO_INDEX);
    put_u32(&mut r, 0xF0, 1);
    put_u32(&mut r, 0xF4, NO_INDEX);
    r.extend_from_slice(&exth_block);
    r.extend_from_slice(meta.title.as_bytes());
    r.extend_from_slice(&[0, 0]);
    while !r.len().is_multiple_of(4) {
        r.push(0);
    }
    Ok(r)
}

fn fcis(text_length: usize) -> Vec<u8> {
    let mut r = b"FCIS".to_vec();
    for value in [0x14u32, 0x10, 1, 0, text_length as u32, 0, 0x20, 8] {
        r.extend_from_slice(&value.to_be_bytes());
    }
    r.extend_from_slice(&[0, 1, 0, 1, 0, 0, 0, 0]);
    r
}

fn file_size(count: usize, lengths: impl Iterator<Item = usize>) -> Result<usize, ConvertError> {
    let size = 78 + count * 8 + 2 + lengths.sum::<usize>();
    u32_field(size)?;
    Ok(size)
}

fn assemble(
    meta: &MobiMeta,
    text: &[u8],
    images: &[Vec<u8>],
    cover: Option<(usize, Option<usize>)>,
) -> Result<Vec<u8>, ConvertError> {
    let texts = text_records(text);
    let count = 1 + texts.len() + 1 + images.len() + 3;
    if count > usize::from(u16::MAX) {
        return Err(ConvertError::Unsupported(
            text!("convert-too-long-mobi").into(),
        ));
    }
    let padding = texts.len() + 1;
    let layout = Layout {
        text_records: texts.len(),
        first_non_book: padding as u32,
        first_image: (padding + 1) as u32,
        last_content: if images.is_empty() {
            texts.len() as u16
        } else {
            (padding + images.len()) as u16
        },
        flis: (padding + 1 + images.len()) as u32,
        fcis: (padding + 2 + images.len()) as u32,
    };
    let mut records: Vec<Vec<u8>> = Vec::with_capacity(count);
    records.push(record0(meta, text.len(), &layout, cover)?);
    records.extend(texts);
    records.push(vec![0, 0]);
    records.extend(images.iter().cloned());
    records.push(FLIS.to_vec());
    records.push(fcis(text.len()));
    records.push(EOF_RECORD.to_vec());

    let size = file_size(count, records.iter().map(Vec::len))?;
    let mut out = Vec::with_capacity(size);
    let mut name = [0u8; 32];
    let short = database_name(&meta.title);
    name[..short.len()].copy_from_slice(&short);
    out.extend_from_slice(&name);
    out.extend_from_slice(&[0, 0, 0, 0]);
    for value in [meta.created, meta.created, 0, 0, 0, 0] {
        out.extend_from_slice(&value.to_be_bytes());
    }
    out.extend_from_slice(b"BOOKMOBI");
    out.extend_from_slice(&((2 * count - 1) as u32).to_be_bytes());
    out.extend_from_slice(&0u32.to_be_bytes());
    out.extend_from_slice(&(count as u16).to_be_bytes());
    let mut offset = 78 + count * 8 + 2;
    for (index, record) in records.iter().enumerate() {
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&((2 * index) as u32 & 0x00FF_FFFF).to_be_bytes());
        offset += record.len();
    }
    out.extend_from_slice(&[0, 0]);
    for record in &records {
        out.extend_from_slice(record);
    }
    Ok(out)
}

#[cfg(test)]
#[path = "mobi_out_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "mobi_out_image_path_case_tests.rs"]
mod mobi_out_image_path_case_tests;

#[cfg(test)]
#[path = "mobi_out_style_and_spine_limits_tests.rs"]
mod mobi_out_style_and_spine_limits_tests;

#[cfg(test)]
#[path = "mobi_out_u32_fields_refuse_a_huge_book_tests.rs"]
mod mobi_out_u32_fields_refuse_a_huge_book_tests;

#[cfg(test)]
#[path = "mobi_out_active_content_tests.rs"]
mod mobi_out_active_content_tests;

#[cfg(test)]
#[path = "mobi_out_large_image_tests.rs"]
mod large_image_tests;

#[cfg(test)]
#[path = "mobi_out_unlisted_entries_tests.rs"]
mod unlisted_entries_tests;

#[cfg(test)]
#[path = "mobi_out_cover_fallback_tests.rs"]
mod cover_fallback_tests;

#[cfg(test)]
#[path = "mobi_out_backslash_paths_tests.rs"]
mod backslash_paths_tests;
