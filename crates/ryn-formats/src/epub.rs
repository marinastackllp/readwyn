use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufReader, Cursor, Read, Seek};
use std::path::Path;

use ryn_api::SeriesRef;
use ryn_parse::clean::clean_value;
use ryn_parse::percent;
use zip::ZipArchive;
use zip::result::ZipError;

use crate::comic::read_failed;
use crate::first_entries::{FirstEntries, is_link_entry, open_zip};
use crate::html::html_to_text;
use crate::markup::{Element, parse_document};
use crate::meta::{
    checked_cover, classify_identifier, decode_text_file, image_extension, image_too_large,
    is_binary_document, normalize_date, publication_date,
};
use crate::{EmbeddedMetadata, FormatError, MAX_COVER_PIXELS};

/// The largest ZIP entry that the reader reads, after decompression.
pub(crate) const MAX_ENTRY_SIZE: u64 = 256 * 1024 * 1024;

/// The largest container and package file, after decompression. A package file of 50,000 chapters
/// is about 7 MB.
const MAX_PACKAGE_SIZE: u64 = 16 * 1024 * 1024;

/// The most bytes of spine documents, after decompression, that [`extract_text`] reads. The largest
/// book of `corpus/` has about 20 MB.
const MAX_SPINE_SIZE: u64 = 512 * 1024 * 1024;

/// The most bytes of text that [`extract_text`] gives. The largest book of `corpus/` has a few MB.
const MAX_TEXT_SIZE: usize = 256 * 1024 * 1024;

/// The most authors, languages, or subjects of a book. A real book has a few of each.
pub const MAX_METADATA_LIST: usize = 1_000;

/// The most bytes of the full path of a file or a manifest item. Each reference copies the path, so
/// long paths take many times the size of the book. The longest one of `corpus/` has 82 bytes.
pub const MAX_HREF_SIZE: usize = 1_024;

/// The most bytes that the search for the cover decompresses, over all candidates: many candidates
/// can name one large entry.
const MAX_COVER_READ: u64 = MAX_ENTRY_SIZE;

/// The longest signature that `image_extension` checks (WebP) has 12 bytes.
const IMAGE_HEAD_SIZE: u64 = 12;

/// As [`MAX_COVER_READ`], for the spine image. A real spine scan has some KB.
const MAX_SPINE_READ: u64 = 64 * 1024 * 1024;

const MIN_SPINE_ASPECT: u32 = 3;

pub fn read_metadata(path: &Path) -> Result<EmbeddedMetadata, FormatError> {
    let mut book = Book::open(path)?;
    let mut meta = book.package_metadata();
    meta.cover = book.cover()?;
    Ok(meta)
}

pub fn full_language(path: &Path, stored: &str) -> String {
    let tags = Book::open(path).map_or_else(|_| Vec::new(), |book| book.languages());
    ryn_api::language_code::full_tag(stored, &tags)
}

pub fn read_spine(path: &Path) -> Result<Option<crate::SpineImage>, FormatError> {
    Book::open(path)?.spine_image()
}

pub fn extract_text(path: &Path) -> Result<String, FormatError> {
    extract_text_within(path, MAX_SPINE_SIZE)
}

fn extract_text_within(path: &Path, limit: u64) -> Result<String, FormatError> {
    text_of(Book::open(path)?, limit)
}

fn text_of(mut book: Book, limit: u64) -> Result<String, FormatError> {
    let mut parts = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut budget = ReadBudget::new(limit);
    let mut text_size: usize = 0;
    for href in book.spine_documents() {
        if !seen.insert(href.clone()) {
            continue;
        }
        let read = book.read_entry_charged(&href, MAX_ENTRY_SIZE, &mut budget);
        if budget.is_spent() {
            return Err(FormatError::Unsupported(format!(
                // Not UI text: an error of the reader of the file format, for developers.
                "the spine documents are larger than {limit} bytes"
            )));
        }
        let bytes = match read {
            Ok(Some(bytes)) if !is_binary_document(&bytes) => bytes,
            Err(FormatError::Io(e)) => return Err(FormatError::Io(e)),
            _ => continue,
        };
        let text = html_to_text(&decode_text_file(&bytes));
        if !text.is_empty() {
            text_size = text_size.saturating_add(text.len() + 1);
            if text_size > MAX_TEXT_SIZE + 1 {
                return Err(FormatError::Unsupported(format!(
                    // Not UI text: an error of the reader of the file format, for developers.
                    "the text of the book is longer than {MAX_TEXT_SIZE} bytes"
                )));
            }
            parts.push(text);
        }
    }
    Ok(parts.join("\n"))
}

#[derive(Debug, Clone)]
pub struct ReadBudget {
    left: u64,
    spent: u64,
    over: bool,
}

impl ReadBudget {
    pub fn new(bytes: u64) -> ReadBudget {
        ReadBudget {
            left: bytes,
            spent: 0,
            over: false,
        }
    }

    pub fn left(&self) -> u64 {
        self.left
    }

    pub fn spent(&self) -> u64 {
        self.spent
    }

    pub fn is_spent(&self) -> bool {
        self.over
    }

    fn take(&mut self, bytes: u64) {
        self.spent = self.spent.saturating_add(bytes);
        if bytes > self.left {
            self.left = 0;
            self.over = true;
        } else {
            self.left -= bytes;
        }
    }
}

/// The values that the `meta` elements of EPUB 3 give to other elements, by the ID of the element.
#[derive(Default)]
struct Refines {
    /// The first value of each property in lowercase.
    first: HashMap<(String, String), String>,
    /// In lowercase. Many elements can have one ID, and one ID can have many roles: a look at each
    /// role for each element would take quadratic time.
    roles: HashMap<String, HashSet<String>>,
}

impl Refines {
    fn of(elements: &[&Element]) -> Refines {
        let mut refines = Refines::default();
        for e in elements {
            if e.name == "meta"
                && let (Some(target), Some(property)) = (e.attr("refines"), e.attr("property"))
            {
                let id = target.trim().trim_start_matches('#').to_owned();
                let property = property.trim().to_ascii_lowercase();
                if property == "role" {
                    let role = e.text().trim().to_ascii_lowercase();
                    refines.roles.entry(id.clone()).or_default().insert(role);
                }
                refines
                    .first
                    .entry((id, property))
                    .or_insert_with(|| e.text());
            }
        }
        refines
    }

    fn first(&self, e: &Element, property: &str) -> Option<&str> {
        let id = e.attr("id")?;
        self.first
            .get(&(id.to_owned(), property.to_owned()))
            .map(String::as_str)
    }

    /// `None`: no `meta` element gives a role to `e`.
    fn has_role(&self, e: &Element, role: &str) -> Option<bool> {
        Some(self.roles.get(e.attr("id")?)?.contains(role))
    }
}

/// What the package file tells of the work, and the library does not keep.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorkDetails {
    /// The unique identifier of the package. It stays the same in a corrected file.
    pub identifier: Option<String>,
    pub subtitle: Option<String>,
    pub translators: Vec<String>,
}

/// `href` is the full path inside the archive.
struct Item {
    id: String,
    href: String,
    media_type: String,
    properties: String,
    media_overlay: Option<String>,
}

impl Item {
    fn is_document(&self) -> bool {
        is_html_document(&self.media_type, &self.href)
    }
}

pub(crate) trait Source: Read + Seek + Send + Sync {}

impl<T: Read + Seek + Send + Sync> Source for T {}

pub struct Book {
    archive: ZipArchive<FirstEntries<Box<dyn Source>>>,
    opf: Element,
    opf_path: String,
    items: Vec<Item>,
    entry_keys: Option<HashMap<String, usize>>,
}

fn zip_error(error: ZipError) -> FormatError {
    match error {
        ZipError::UnsupportedArchive(what) => FormatError::Unsupported(what.to_owned()),
        ZipError::CompressionMethodNotSupported(method) => {
            // Not UI text: an error of the reader of the file format, for developers.
            FormatError::Unsupported(format!("ZIP compression method {method}"))
        }
        // Not UI text: an error of the reader of the file format, for developers.
        ZipError::InvalidPassword => FormatError::Unsupported("encrypted ZIP entry".into()),
        ZipError::Io(e) => read_failed("ZIP", e),
        // Not UI text: an error of the reader of the file format, for developers.
        other => FormatError::Malformed(format!("ZIP: {other}")),
    }
}

impl Book {
    /// Without the package file: its tree can take some hundred MB, so it is parsed once for a book
    /// and not in each thread that reads entries.
    pub(crate) fn open_entries(path: &Path) -> Result<Book, FormatError> {
        Book::entries_of(Box::new(BufReader::new(File::open(path)?)))
    }

    pub(crate) fn entries_of(source: Box<dyn Source>) -> Result<Book, FormatError> {
        let archive = open_zip(source).map_err(zip_error)?;
        Ok(Book {
            archive,
            opf: Element::default(),
            opf_path: String::new(),
            items: Vec::new(),
            entry_keys: None,
        })
    }

    pub fn open(path: &Path) -> Result<Book, FormatError> {
        Book::open_entries(path)?.with_package()
    }

    pub fn from_bytes(bytes: Vec<u8>) -> Result<Book, FormatError> {
        Book::from_reader(Cursor::new(bytes))
    }

    pub fn from_reader(
        source: impl Read + Seek + Send + Sync + 'static,
    ) -> Result<Book, FormatError> {
        Book::entries_of(Box::new(source))?.with_package()
    }

    pub(crate) fn with_package(mut self) -> Result<Book, FormatError> {
        let book = &mut self;
        let opf_path = book.opf_path()?;
        let opf_bytes = book
            .read_entry_limited(&opf_path, MAX_PACKAGE_SIZE)?
            // Not UI text: an error of the reader of the file format, for developers.
            .ok_or_else(|| FormatError::Malformed(format!("missing package file {opf_path}")))?;
        book.opf = parse_document(&decode_text_file(&opf_bytes));
        if book.opf.find("package").is_none() {
            return Err(FormatError::Malformed(format!(
                // Not UI text: an error of the reader of the file format, for developers.
                "the package file {opf_path} has no package element"
            )));
        }
        book.opf_path = opf_path.clone();
        let base = match opf_path.rfind('/') {
            Some(i) => &opf_path[..=i],
            None => "",
        };
        if let Some(manifest) = book.opf.find("manifest") {
            book.items = manifest
                .descendants()
                .into_iter()
                .filter(|e| e.name == "item")
                .filter(|e| e.attr("href").unwrap_or_default().len() <= MAX_HREF_SIZE)
                .filter_map(|e| {
                    let href = resolve_href(base, e.attr("href").unwrap_or_default());
                    (href.len() <= MAX_HREF_SIZE).then(|| Item {
                        id: e.attr("id").unwrap_or_default().to_owned(),
                        href,
                        media_type: e
                            .attr("media-type")
                            .unwrap_or_default()
                            .to_ascii_lowercase(),
                        properties: e.attr("properties").unwrap_or_default().to_owned(),
                        media_overlay: e.attr("media-overlay").map(str::to_owned),
                    })
                })
                .collect();
        }
        Ok(self)
    }

    fn opf_path(&mut self) -> Result<String, FormatError> {
        if let Some(bytes) = self.read_entry_limited("META-INF/container.xml", MAX_PACKAGE_SIZE)? {
            return rootfile_path(&bytes);
        }
        package_file(self.archive.file_names())
            .map(archive_path)
            // Not UI text: an error of the reader of the file format, for developers.
            .ok_or_else(|| FormatError::Malformed("missing META-INF/container.xml".into()))
    }

    pub fn read_entry(&mut self, name: &str) -> Result<Option<Vec<u8>>, FormatError> {
        self.read_entry_limited(name, MAX_ENTRY_SIZE)
    }

    pub(crate) fn read_entry_limited(
        &mut self,
        name: &str,
        limit: u64,
    ) -> Result<Option<Vec<u8>>, FormatError> {
        self.read_entry_charged(name, limit, &mut ReadBudget::new(u64::MAX))
    }

    /// The read has a bound of its own, because a header can give a false size.
    /// A read that fails takes its bytes from `budget` too, so many failing entries cannot get
    /// around it.
    pub fn read_entry_charged(
        &mut self,
        name: &str,
        limit: u64,
        budget: &mut ReadBudget,
    ) -> Result<Option<Vec<u8>>, FormatError> {
        let Some(index) = self.entry_index(name) else {
            return Ok(None);
        };
        let file = self.archive.by_index(index).map_err(zip_error)?;
        if is_link_entry(&file) {
            return Ok(None);
        }
        if file.size() > limit {
            return Err(FormatError::Unsupported(format!(
                // Not UI text: an error of the reader of the file format, for developers.
                "ZIP entry {name} is larger than {limit} bytes"
            )));
        }
        let room = limit.min(budget.left());
        let mut bytes = Vec::new();
        let read = file.take(room.saturating_add(1)).read_to_end(&mut bytes);
        budget.take(bytes.len() as u64);
        if budget.is_spent() {
            return Err(FormatError::Unsupported(format!(
                // Not UI text: an error of the reader of the file format, for developers.
                "ZIP entry {name} is over the budget of the read"
            )));
        }
        // Not UI text: an error of the reader of the file format, for developers.
        read.map_err(|e| read_failed(&format!("ZIP entry {name}"), e))?;
        if bytes.len() as u64 > limit {
            return Err(FormatError::Unsupported(format!(
                // Not UI text: an error of the reader of the file format, for developers.
                "ZIP entry {name} is larger than {limit} bytes"
            )));
        }
        Ok(Some(bytes))
    }

    /// The key for a cache of entries: all spellings of one entry give one name. `None` also for a
    /// symbolic link.
    pub fn entry_name(&mut self, name: &str) -> Option<String> {
        let index = self.entry_index(name)?;
        let entry = self.archive.by_index_raw(index).ok()?;
        (!is_link_entry(&entry)).then(|| entry.name().to_owned())
    }

    pub(crate) fn entry_index(&mut self, name: &str) -> Option<usize> {
        match self.archive.index_for_name(name) {
            Some(index) => Some(index),
            None => self.index_by_key(name),
        }
    }

    fn index_by_key(&mut self, name: &str) -> Option<usize> {
        let archive = &self.archive;
        let by_key = self.entry_keys.get_or_insert_with(|| {
            let mut by_key = HashMap::with_capacity(archive.len());
            for (index, entry) in archive.file_names().enumerate() {
                if let Some(key) = entry_key(entry) {
                    by_key.entry(key).or_insert(index);
                }
            }
            by_key
        });
        by_key.get(&entry_key(name)?).copied()
    }

    pub(crate) fn file_names(&self) -> impl Iterator<Item = &str> {
        self.archive.file_names()
    }

    pub(crate) fn package(&self) -> &Element {
        &self.opf
    }

    pub fn package_path(&self) -> &str {
        &self.opf_path
    }

    pub fn package_version(&self) -> Option<String> {
        self.opf
            .find("package")
            .and_then(|p| p.attr("version"))
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
    }

    pub fn spine_documents(&self) -> Vec<String> {
        let Some(spine) = self.opf.find("spine") else {
            return Vec::new();
        };
        let mut documents: HashMap<&str, Option<&String>> =
            HashMap::with_capacity(self.items.len());
        for item in &self.items {
            documents
                .entry(item.id.as_str())
                .or_insert_with(|| item.is_document().then_some(&item.href));
        }
        spine
            .descendants()
            .into_iter()
            .filter(|e| e.name == "itemref")
            .filter_map(|e| {
                let idref = e.attr("idref")?;
                documents.get(idref).copied().flatten().cloned()
            })
            .collect()
    }

    pub(crate) fn overlay_files(&self) -> Vec<String> {
        let mut by_id: HashMap<&str, &Item> = HashMap::with_capacity(self.items.len());
        let mut by_href: HashMap<&str, &Item> = HashMap::with_capacity(self.items.len());
        for item in &self.items {
            by_id.entry(item.id.as_str()).or_insert(item);
            by_href.entry(item.href.as_str()).or_insert(item);
        }
        self.spine_documents()
            .iter()
            .filter_map(|document| by_href.get(document.as_str()).copied())
            .filter_map(|item| by_id.get(item.media_overlay.as_deref()?))
            .filter(|smil| smil.media_type == "application/smil+xml")
            .map(|smil| smil.href.clone())
            .collect()
    }

    pub fn html_documents(&self) -> Vec<String> {
        self.items
            .iter()
            .filter(|item| item.is_document())
            .map(|item| item.href.clone())
            .collect()
    }

    /// An item whose path is longer than [`MAX_HREF_SIZE`] counts, too: another reading system can
    /// show it.
    pub fn media_types(&self, keep: impl Fn(&str) -> bool) -> HashMap<String, HashSet<String>> {
        let mut types: HashMap<String, HashSet<String>> = HashMap::new();
        let base = crate::refs::directory(&self.opf_path);
        let items = self.opf.find("manifest").map(Element::descendants);
        for item in items.into_iter().flatten().filter(|e| e.name == "item") {
            let href = resolve_href(base, item.attr("href").unwrap_or_default());
            let path = archive_path(&href).to_ascii_lowercase();
            if keep(&path) {
                let media_type = item.attr("media-type").unwrap_or_default();
                types
                    .entry(path)
                    .or_default()
                    .insert(media_type.to_ascii_lowercase());
            }
        }
        types
    }

    pub fn nav_document(&self) -> Option<String> {
        self.items
            .iter()
            .find(|item| item.properties.split_whitespace().any(|p| p == "nav"))
            .map(|item| item.href.clone())
    }

    pub fn ncx_document(&self) -> Option<String> {
        let mut ncx = self
            .items
            .iter()
            .filter(|item| item.media_type == "application/x-dtbncx+xml");
        let toc = self.opf.find("spine").and_then(|spine| spine.attr("toc"));
        toc.and_then(|toc| ncx.clone().find(|item| item.id.trim() == toc.trim()))
            .or_else(|| ncx.next())
            .map(|item| item.href.clone())
    }

    pub fn languages(&self) -> Vec<String> {
        self.package_metadata().cleaned().languages
    }

    pub fn work_details(&self) -> WorkDetails {
        let empty = Element::default();
        let elements = self.opf.find("metadata").unwrap_or(&empty).descendants();
        let refines = Refines::of(&elements);
        let named = |name: &'static str| elements.iter().copied().filter(move |e| e.name == name);
        let unique = self
            .opf
            .find("package")
            .and_then(|package| package.attr("unique-identifier"));
        let is_translator = |e: &Element| {
            let names_translator = |role: &str| role.trim().eq_ignore_ascii_case("trl");
            e.attr("role").is_some_and(names_translator) || refines.has_role(e, "trl") == Some(true)
        };
        let mut translators: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        for e in elements
            .iter()
            .filter(|e| matches!(e.name.as_str(), "contributor" | "creator"))
            .filter(|e| is_translator(e))
        {
            if translators.len() >= MAX_METADATA_LIST {
                break;
            }
            if let Some(name) = clean_value(&e.text())
                && seen.insert(name.clone())
            {
                translators.push(name);
            }
        }
        WorkDetails {
            identifier: named("identifier")
                .find(|e| unique.is_some() && e.attr("id") == unique)
                .and_then(|e| clean_value(&e.text())),
            subtitle: named("title")
                .filter(|e| refines.first(e, "title-type") == Some("subtitle"))
                .find_map(|e| clean_value(&e.text())),
            translators: ryn_parse::names::shown_authors(translators),
        }
    }

    fn package_metadata(&self) -> EmbeddedMetadata {
        let empty = Element::default();
        let metadata = self.opf.find("metadata").unwrap_or(&empty);
        let elements = metadata.descendants();
        let names_author = |role: &str| role.trim().eq_ignore_ascii_case("aut");
        let refines = Refines::of(&elements);
        let refined = |e: &Element, property: &str| refines.first(e, property);
        let named = |name: &'static str| elements.iter().copied().filter(move |e| e.name == name);
        let texts = |name: &'static str| -> Vec<String> {
            let mut out: Vec<String> = Vec::new();
            let mut seen: HashSet<String> = HashSet::new();
            for text in named(name).map(Element::text) {
                if out.len() >= MAX_METADATA_LIST {
                    break;
                }
                if !text.is_empty() && seen.insert(text.clone()) {
                    out.push(text);
                }
            }
            out
        };

        let mut meta = EmbeddedMetadata::default();
        let titles: Vec<&Element> = named("title").filter(|e| !e.text().is_empty()).collect();
        meta.title = titles
            .iter()
            .find(|e| refined(e, "title-type") == Some("main"))
            .or(titles.first())
            .map(|e| e.text());

        let creators: Vec<(String, bool)> = named("creator")
            .map(|e| {
                let is_author = match e.attr("role") {
                    Some(role) => names_author(role),
                    None => refines.has_role(e, "aut").unwrap_or(true),
                };
                (e.text(), is_author)
            })
            .filter(|(name, _)| !name.is_empty())
            .collect();
        let mut authors: HashSet<String> = HashSet::new();
        for (name, is_author) in &creators {
            if meta.authors.len() >= MAX_METADATA_LIST {
                break;
            }
            if *is_author && authors.insert(name.clone()) {
                meta.authors.push(name.clone());
            }
        }
        if meta.authors.is_empty() {
            for (name, _) in creators {
                if meta.authors.len() >= MAX_METADATA_LIST {
                    break;
                }
                if authors.insert(name.clone()) {
                    meta.authors.push(name);
                }
            }
        }

        meta.languages = texts("language");
        for e in named("identifier") {
            let scheme = e.attr("scheme").or_else(|| refined(e, "identifier-type"));
            if let Some((scheme, value)) = classify_identifier(scheme, &e.text()) {
                meta.identifiers.entry(scheme).or_insert(value);
            }
        }
        meta.description = texts("description").into_iter().next();
        meta.publisher = texts("publisher").into_iter().next();
        meta.pubdate = publication_date(named("date").map(|e| (e.attr("event"), e)))
            .and_then(|e| normalize_date(&e.text()));
        meta.subjects = texts("subject");
        meta.series = self.series(&elements, &refined);
        meta
    }

    fn series<'r>(
        &self,
        elements: &[&Element],
        refined: &dyn Fn(&Element, &str) -> Option<&'r str>,
    ) -> Option<SeriesRef> {
        let named_meta = |name: &str| {
            elements
                .iter()
                .find(|e| e.name == "meta" && e.attr("name") == Some(name))
                .and_then(|e| e.attr("content"))
                .map(str::trim)
        };
        let parse_index = |text: Option<&str>| {
            text.and_then(|t| t.trim().parse::<f64>().ok())
                .filter(|i| i.is_finite())
                .unwrap_or(1.0)
        };
        if let Some(name) = named_meta("calibre:series").filter(|n| !n.is_empty()) {
            return Some(SeriesRef {
                name: name.to_owned(),
                index: parse_index(named_meta("calibre:series_index")),
            });
        }
        elements
            .iter()
            .filter(|e| e.name == "meta" && e.attr("property") == Some("belongs-to-collection"))
            .filter(|e| {
                refined(e, "collection-type")
                    .is_none_or(|t| t.trim().eq_ignore_ascii_case("series"))
            })
            .find_map(|e| {
                let name = e.text();
                (!name.is_empty()).then(|| SeriesRef {
                    name,
                    index: parse_index(refined(e, "group-position")),
                })
            })
    }

    fn cover(&mut self) -> Result<Option<crate::Cover>, FormatError> {
        let candidates = self.cover_candidates();
        let mut seen: HashSet<usize> = HashSet::new();
        let mut budget = MAX_COVER_READ;
        for href in candidates {
            let Some(index) = self.entry_index(&href) else {
                continue;
            };
            if !seen.insert(index) {
                continue;
            }
            match self.read_image_entry(index, &mut budget)? {
                ImageEntry::Skipped => {}
                ImageEntry::OverBudget => return Ok(None),
                ImageEntry::Read(bytes) if image_too_large(&bytes) => {}
                // A GIF header can stand before any bytes, for example a script, so a cover must
                // decode.
                ImageEntry::Read(bytes) => {
                    if let Some(cover) = checked_cover(bytes) {
                        return Ok(Some(cover));
                    }
                }
            }
        }
        Ok(None)
    }

    fn cover_candidates(&self) -> Vec<String> {
        let mut candidates: Vec<String> = Vec::new();
        let cover_meta = self
            .opf
            .find("metadata")
            .map(|m| m.descendants())
            .unwrap_or_default()
            .into_iter()
            .find(|e| e.name == "meta" && e.attr("name") == Some("cover"))
            .and_then(|e| e.attr("content"))
            .map(|c| c.trim().to_owned());
        if let Some(content) = cover_meta {
            let by_id = self.items.iter().find(|item| item.id == content);
            let is_named = names_cover_path(&content, crate::refs::directory(&self.opf_path));
            let by_href = || {
                self.items
                    .iter()
                    .find(|item| item.media_type.starts_with("image/") && is_named(&item.href))
            };
            candidates.extend(by_id.or_else(by_href).map(|item| item.href.clone()));
        }
        for item in &self.items {
            if item
                .properties
                .split_whitespace()
                .any(|p| p == "cover-image")
            {
                candidates.push(item.href.clone());
            }
        }
        for item in &self.items {
            let named_cover = item.id.to_ascii_lowercase().contains("cover")
                || item.href.to_ascii_lowercase().contains("cover");
            if item.media_type.starts_with("image/") && named_cover {
                candidates.push(item.href.clone());
            }
        }
        candidates
    }

    fn read_image_entry(
        &mut self,
        index: usize,
        budget: &mut u64,
    ) -> Result<ImageEntry, FormatError> {
        match self.image_entry(index, budget) {
            Err(FormatError::Io(e)) => Err(FormatError::Io(e)),
            read => Ok(read.unwrap_or(ImageEntry::Skipped)),
        }
    }

    fn image_entry(&mut self, index: usize, budget: &mut u64) -> Result<ImageEntry, FormatError> {
        let file = self.archive.by_index(index).map_err(zip_error)?;
        if is_link_entry(&file) {
            return Ok(ImageEntry::Skipped);
        }
        // Not UI text: an error of the reader of the file format, for developers.
        let failed = |e| read_failed("ZIP entry of an image", e);
        let mut head = Vec::new();
        file.take(IMAGE_HEAD_SIZE)
            .read_to_end(&mut head)
            .map_err(failed)?;
        if image_extension(&head).is_none() {
            return Ok(ImageEntry::Skipped);
        }
        let file = self.archive.by_index(index).map_err(zip_error)?;
        let mut bytes = Vec::new();
        let read = file.take(*budget + 1).read_to_end(&mut bytes);
        if bytes.len() as u64 > *budget {
            return Ok(ImageEntry::OverBudget);
        }
        *budget -= bytes.len() as u64;
        read.map_err(failed)?;
        Ok(ImageEntry::Read(bytes))
    }

    fn spine_image(&mut self) -> Result<Option<crate::SpineImage>, FormatError> {
        let covers: HashSet<String> = self
            .cover_candidates()
            .iter()
            .map(|href| href.to_ascii_lowercase())
            .collect();
        let candidates: Vec<String> = self
            .items
            .iter()
            .filter(|item| item.media_type.starts_with("image/"))
            .filter(|item| {
                let file_name = item.href.rsplit('/').next().unwrap_or_default();
                holds_word(&item.id, "spine") || holds_word(file_name, "spine")
            })
            .filter(|item| !covers.contains(&item.href.to_ascii_lowercase()))
            .map(|item| item.href.clone())
            .collect();
        let mut seen: HashSet<usize> = HashSet::new();
        let mut budget = MAX_SPINE_READ;
        for href in candidates {
            let Some(index) = self.entry_index(&href) else {
                continue;
            };
            if !seen.insert(index) {
                continue;
            }
            match self.read_image_entry(index, &mut budget)? {
                ImageEntry::Skipped => {}
                ImageEntry::OverBudget => return Ok(None),
                ImageEntry::Read(bytes) => {
                    if let Some(spine) = spine_from_bytes(bytes) {
                        return Ok(Some(spine));
                    }
                }
            }
        }
        Ok(None)
    }
}

enum ImageEntry {
    Skipped,
    OverBudget,
    Read(Vec<u8>),
}

fn holds_word(text: &str, word: &str) -> bool {
    let text = text.to_lowercase();
    let mut from = 0;
    while let Some(at) = text[from..].find(word) {
        let start = from + at;
        let end = start + word.len();
        let before = text[..start].chars().next_back();
        let after = text[end..].chars().next();
        if !before.is_some_and(char::is_alphabetic) && !after.is_some_and(char::is_alphabetic) {
            return true;
        }
        from = start + word.chars().next().map_or(1, char::len_utf8);
    }
    false
}

fn spine_from_bytes(bytes: Vec<u8>) -> Option<crate::SpineImage> {
    let extension = image_extension(&bytes)?.to_owned();
    // The pixel limit below is not enough: with 16 bits for each channel, a pixel takes 8 bytes.
    if image_too_large(&bytes) {
        return None;
    }
    // The header reader of the `image` crate inflates the colour profile of a PNG.
    let header = crate::raster::header(&bytes)?;
    if header.pixels() > MAX_COVER_PIXELS
        || header.height < header.width.saturating_mul(MIN_SPINE_ASPECT)
    {
        return None;
    }
    let image = crate::raster::decode(&bytes, crate::MAX_DECODED_IMAGE_BYTES)?;
    let (width, height) = (image.width(), image.height());
    Some(crate::SpineImage {
        bytes,
        extension,
        width,
        height,
    })
}

/// `media_type` is in lowercase.
pub fn is_html_document(media_type: &str, path: &str) -> bool {
    if media_type.contains("html") {
        return true;
    }
    let href = path.to_ascii_lowercase();
    [".xhtml", ".html", ".htm"]
        .iter()
        .any(|ext| href.ends_with(ext))
}

/// `<meta name="cover">` gives the ID of an item, but some books give a file name or a path there.
pub fn names_cover_path(content: &str, package_folder: &str) -> impl Fn(&str) -> bool + use<> {
    let content = content.trim().replace('\\', "/");
    let resolved = archive_path(&resolve_href(package_folder, &content));
    let after_slash = format!("/{content}");
    move |path| {
        !content.is_empty() && (path == content || path == resolved || path.ends_with(&after_slash))
    }
}

/// The path never climbs out of the book. Escapes and fragments stay, because an entry name is not
/// a URL.
pub fn archive_path(name: &str) -> String {
    let name = name.replace('\\', "/");
    let mut segments: Vec<&str> = Vec::new();
    for (i, segment) in name.split('/').enumerate() {
        let segment = match segment.as_bytes() {
            [letter, b':', ..] if i == 0 && letter.is_ascii_alphabetic() => &segment[2..],
            _ => segment,
        };
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            s => segments.push(s),
        }
    }
    segments.join("/")
}

/// `None` for the entry of a folder.
pub(crate) fn entry_key(name: &str) -> Option<String> {
    let key = archive_path(name).to_ascii_lowercase();
    (!name.ends_with(['/', '\\']) && !key.is_empty()).then_some(key)
}

/// No file name of a written book then hides letters, shows them in a false order, or breaks a
/// line.
pub fn clean_archive_path(path: &str) -> String {
    if ryn_parse::clean::is_clean(path) {
        return path.to_owned();
    }
    path.split('/')
        .map(|part| {
            let cleaned = ryn_parse::clean::clean_text(part);
            match cleaned.trim() {
                "" | "." | ".." => "_".to_owned(),
                kept => kept.to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// `taken` holds paths in ASCII lowercase, so that a file system that ignores case keeps both
/// files. `last` belongs to one `taken`: each number up to the stored one is in use.
pub fn twin_path(path: &str, taken: &HashSet<String>, last: &mut HashMap<String, usize>) -> String {
    let (folder, name) = match path.rsplit_once('/') {
        Some((folder, name)) => (format!("{folder}/"), name),
        None => (String::new(), path),
    };
    let (stem, extension) = match name.rsplit_once('.') {
        Some((stem, extension)) => (stem, format!(".{extension}")),
        None => (name, String::new()),
    };
    let n = last.entry(path.to_ascii_lowercase()).or_default();
    loop {
        *n += 1;
        let candidate = format!("{folder}{stem}-{n}{extension}");
        if !taken.contains(&candidate.to_ascii_lowercase()) {
            return candidate;
        }
    }
}

pub fn rootfile_path(container: &[u8]) -> Result<String, FormatError> {
    rootfile_of(&parse_document(&decode_text_file(container))).ok_or_else(|| {
        // Not UI text: an error of the reader of the file format, for developers.
        FormatError::Malformed("no rootfile in META-INF/container.xml".into())
    })
}

pub(crate) fn rootfile_of(container: &Element) -> Option<String> {
    let rootfiles: Vec<&Element> = container
        .descendants()
        .into_iter()
        .filter(|e| e.name == "rootfile" && e.attr("full-path").is_some())
        .collect();
    let rootfile = rootfiles
        .iter()
        .find(|e| e.attr("media-type") == Some("application/oebps-package+xml"))
        .or(rootfiles.first())?;
    Some(archive_path(&resolve_href("", rootfile.attr("full-path")?)))
}

/// `reader` can read a book on an MTP device in ranges: copy only `mimetype`, the container, and
/// the package file, never the text or the images.
pub fn package_head<R: Read + std::io::Seek>(reader: R) -> Result<Vec<u8>, FormatError> {
    let mut archive = open_zip(reader).map_err(zip_error)?;
    // The names come in the order of their indexes.
    let index_of = |archive: &ZipArchive<_>, name: &str| {
        archive.index_for_name(name).or_else(|| {
            let key = entry_key(name)?;
            archive
                .file_names()
                .position(|n| entry_key(n).as_ref() == Some(&key))
        })
    };
    // An entry that does not open stays, so that `by_index` gives a fault of the device.
    let container = index_of(&archive, "META-INF/container.xml").filter(|&index| {
        !archive
            .by_index_raw(index)
            .is_ok_and(|entry| is_link_entry(&entry))
    });
    let opf_path = match container {
        Some(index) => {
            let mut entry = archive.by_index(index).map_err(zip_error)?;
            if entry.size() > MAX_PACKAGE_SIZE {
                // Not UI text: an error of the reader of the file format, for developers.
                return Err(FormatError::Malformed(
                    "unusable META-INF/container.xml".into(),
                ));
            }
            let mut bytes = Vec::new();
            (&mut entry)
                .take(MAX_PACKAGE_SIZE)
                .read_to_end(&mut bytes)?;
            drop(entry);
            rootfile_path(&bytes)?
        }
        None => package_file(archive.file_names())
            .map(str::to_owned)
            // Not UI text: an error of the reader of the file format, for developers.
            .ok_or_else(|| FormatError::Malformed("missing META-INF/container.xml".into()))?,
    };
    let opf = index_of(&archive, &opf_path)
        // Not UI text: an error of the reader of the file format, for developers.
        .ok_or_else(|| FormatError::Malformed(format!("missing package file {opf_path}")))?;
    let mut wanted = Vec::new();
    for index in [index_of(&archive, "mimetype"), container, Some(opf)]
        .into_iter()
        .flatten()
    {
        if !wanted.contains(&index) {
            wanted.push(index);
        }
    }
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for index in wanted {
        let entry = archive.by_index_raw(index).map_err(zip_error)?;
        if is_link_entry(&entry)
            || entry.size() > MAX_PACKAGE_SIZE
            || entry.compressed_size() > MAX_PACKAGE_SIZE
        {
            continue;
        }
        writer.raw_copy_file(entry).map_err(zip_error)?;
    }
    Ok(writer.finish().map_err(zip_error)?.into_inner())
}

/// The metadata reader and the converter must take the same package, so both use this rule.
pub fn package_file<'a>(names: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    names
        .into_iter()
        .filter(|name| name.to_ascii_lowercase().ends_with(".opf"))
        .map(|name| (archive_path(name), name))
        .min_by(|(a, _), (b, _)| {
            (a.matches('/').count(), a.len(), a.as_str()).cmp(&(
                b.matches('/').count(),
                b.len(),
                b.as_str(),
            ))
        })
        .map(|(_, name)| name)
}

pub fn resolve_href(base: &str, href: &str) -> String {
    let href = href.trim();
    let href = href.split(['#', '?']).next().unwrap_or_default();
    let href = percent::decode(href);
    let joined = match href.strip_prefix('/') {
        Some(absolute) => absolute.to_owned(),
        None => format!("{base}{href}"),
    };
    let mut segments: Vec<&str> = Vec::new();
    for segment in joined.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            s => segments.push(s),
        }
    }
    segments.join("/")
}

#[cfg(test)]
#[path = "epub_package_head_tests.rs"]
mod epub_package_head_tests;

#[cfg(test)]
#[path = "epub_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "epub_read_budget_tests.rs"]
mod epub_read_budget_tests;

#[cfg(test)]
#[path = "epub_hostile_packages_tests.rs"]
mod epub_hostile_packages_tests;

#[cfg(test)]
#[path = "epub_false_covers_and_repeated_names_tests.rs"]
mod epub_false_covers_and_repeated_names_tests;

#[cfg(test)]
#[path = "epub_link_entries_tests.rs"]
mod epub_link_entries_tests;

#[cfg(test)]
#[path = "epub_read_faults_tests.rs"]
mod epub_read_faults_tests;

#[cfg(test)]
#[path = "epub_backslash_names_tests.rs"]
mod epub_backslash_names_tests;

#[cfg(test)]
#[path = "epub_work_details_tests.rs"]
mod epub_work_details_tests;

#[cfg(test)]
#[path = "epub_work_details_clean_text_tests.rs"]
mod epub_work_details_clean_text_tests;
