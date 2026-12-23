//! Reads EPUB 2 and EPUB 3 files.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufReader, Cursor, Read, Seek};
use std::path::Path;

use ryn_api::SeriesRef;
use ryn_parse::percent;
use zip::ZipArchive;
use zip::result::ZipError;

use crate::first_entries::{FirstEntries, is_link_entry, open_zip};
use crate::html::html_to_text;
use crate::markup::{Element, parse_document};
use crate::meta::{
    checked_cover, classify_identifier, decode_text_file, image_extension, image_too_large,
    is_binary_document, normalize_date,
};
use crate::{EmbeddedMetadata, FormatError, MAX_COVER_PIXELS};

/// The largest ZIP entry that the reader reads, after decompression.
pub(crate) const MAX_ENTRY_SIZE: u64 = 256 * 1024 * 1024;

/// The largest `META-INF/container.xml` and package (OPF) file that the reader reads,
/// after decompression. The largest package file of `corpus/` is about 100 KB; a package
/// file of a book with 50,000 chapters is about 7 MB. A larger file is only a way to
/// make the parse take memory.
const MAX_PACKAGE_SIZE: u64 = 16 * 1024 * 1024;

/// The most bytes of spine documents, after decompression, that [`extract_text`] reads
/// for one book. The spine documents of the largest book of `corpus/` take about 20 MB.
/// Without a limit, a small file of many highly compressed documents makes the
/// extraction decompress and parse many gigabytes.
const MAX_SPINE_SIZE: u64 = 512 * 1024 * 1024;

/// The longest text, in bytes, that [`extract_text`] gives for one book. The text of the
/// largest book of `corpus/` is a few MB.
const MAX_TEXT_SIZE: usize = 256 * 1024 * 1024;

/// The most entries that the lists of the package metadata keep: the authors, the
/// languages, and the subjects. A real book has a few of each; the limit keeps a crafted
/// package file from adding a tag for each of many thousand subjects.
/// The PDF reader keeps its authors and keywords within the same limit.
pub const MAX_METADATA_LIST: usize = 1_000;

/// The longest full path of a manifest item that the reader keeps, in bytes: the `href`
/// after it is resolved against the folder of the package file. The longest path of an
/// entry in the EPUB files of `corpus/` has 82 bytes. Each spine `itemref` copies the
/// path of its item, so without a limit a few long paths (a long `href`, or a package
/// file in a long folder) and many itemrefs take many times the size of the package
/// file. An item with a longer path is left out of the manifest.
const MAX_HREF_SIZE: usize = 1_024;

/// The most bytes, after decompression, that the search for the cover reads in full,
/// over all its candidates. One real cover image is at most a few MB; the limit equals
/// `MAX_ENTRY_SIZE`, so any one entry that the reader can read still fits. Without a
/// total, many candidates that name one large entry (in other ASCII cases, or through
/// entries that share one compressed stream) each decompress it again at import.
const MAX_COVER_READ: u64 = MAX_ENTRY_SIZE;

/// The bytes at the start of an entry that show whether it is an image: the longest
/// signature that `image_extension` checks (WebP) has 12 bytes.
const IMAGE_HEAD_SIZE: u64 = 12;

/// The most bytes, after decompression, that the search for the spine image reads in
/// full, over all its candidates. A real spine scan has some KB (the two of `corpus/` have
/// 7 KB and 10 KB). Without a total, many candidates that name one large entry each
/// decompress it again.
const MAX_SPINE_READ: u64 = 64 * 1024 * 1024;

/// A spine image is at least this many times as high as wide.
const MIN_SPINE_ASPECT: u32 = 3;

pub fn read_metadata(path: &Path) -> Result<EmbeddedMetadata, FormatError> {
    let mut book = Book::open(path)?;
    let mut meta = book.package_metadata();
    meta.cover = book.cover();
    Ok(meta)
}

pub fn read_spine(path: &Path) -> Result<Option<crate::SpineImage>, FormatError> {
    Ok(Book::open(path)?.spine_image())
}

/// Extracts the text of the spine documents in spine order. A document that the spine
/// lists more than once gives its text once, at its first place, as in `BookText::read`.
/// A book whose spine documents are larger than `MAX_SPINE_SIZE` together, or whose
/// text is longer than `MAX_TEXT_SIZE`, gives [`FormatError::Unsupported`].
pub fn extract_text(path: &Path) -> Result<String, FormatError> {
    extract_text_within(path, MAX_SPINE_SIZE)
}

/// [`extract_text`] with a budget of `limit` bytes of spine documents, after
/// decompression. A read that fails takes from the budget the bytes that it decompressed,
/// so that many documents that each fail after a large decompression cannot get around
/// the budget. A document whose header gives a size over
/// `MAX_ENTRY_SIZE` is skipped before it decompresses, and costs nothing.
fn extract_text_within(path: &Path, limit: u64) -> Result<String, FormatError> {
    let mut book = Book::open(path)?;
    let mut parts = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut budget = ReadBudget::new(limit);
    // The length of the joined text, with one separator for each part.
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
        // A missing or unreadable spine document is skipped, and so is a document whose
        // bytes are another kind of file (`is_binary_document`).
        if let Ok(Some(bytes)) = read
            && !is_binary_document(&bytes)
        {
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
    }
    Ok(parts.join("\n"))
}

/// A budget of decompressed bytes for the reads of one task, for example the text of a
/// book or the style sheets of a chapter ([`Book::read_entry_charged`]). Each read takes
/// the bytes that it decompressed, also a read that fails.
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

    /// The bytes that the reads may still decompress.
    pub fn left(&self) -> u64 {
        self.left
    }

    /// The bytes that the reads decompressed, with the reads that failed.
    pub fn spent(&self) -> u64 {
        self.spent
    }

    /// True once a read needed more than what was left. The budget then has nothing left.
    pub fn is_spent(&self) -> bool {
        self.over
    }

    /// Takes `bytes` that a read decompressed. More than what is left spends the budget.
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

/// A manifest item. `href` is the full path inside the archive.
struct Item {
    id: String,
    href: String,
    media_type: String,
    properties: String,
    /// The ID of the SMIL item of the media overlay of the document, if any.
    media_overlay: Option<String>,
}

impl Item {
    fn is_document(&self) -> bool {
        is_html_document(&self.media_type, &self.href)
    }
}

/// The bytes of a book: a file, or a book in memory.
trait Source: Read + Seek + Send + Sync {}

impl<T: Read + Seek + Send + Sync> Source for T {}

/// An open EPUB (or KEPUB) file: its ZIP archive and its package (OPF) file.
pub struct Book {
    archive: ZipArchive<FirstEntries<Box<dyn Source>>>,
    opf: Element,
    /// The full path of the package file in the archive.
    opf_path: String,
    items: Vec<Item>,
    /// The entry names in ASCII lowercase -> the index of the first entry with that name,
    /// for the lookup of a name that differs only in case. Made at the first such lookup.
    folded_names: Option<HashMap<String, usize>>,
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
        // A read that failed is a fault of the disk, not of the file.
        ZipError::Io(e) => FormatError::Io(e),
        // Not UI text: an error of the reader of the file format, for developers.
        other => FormatError::Malformed(format!("ZIP: {other}")),
    }
}

impl Book {
    /// Opens the archive of the book without its package file, for a reader of entries
    /// only ([`Book::read_entry_charged`]), such as a thread of `BookText` that reads
    /// documents. A package file of a book with many chapters takes some hundred MB as a
    /// tree, so it is parsed once for the book, not once for each reader of entries.
    pub(crate) fn open_entries(path: &Path) -> Result<Book, FormatError> {
        Book::entries_of(Box::new(BufReader::new(File::open(path)?)))
    }

    fn entries_of(source: Box<dyn Source>) -> Result<Book, FormatError> {
        let archive = open_zip(source).map_err(zip_error)?;
        Ok(Book {
            archive,
            opf: Element::default(),
            opf_path: String::new(),
            items: Vec::new(),
            folded_names: None,
        })
    }

    pub fn open(path: &Path) -> Result<Book, FormatError> {
        Book::open_entries(path)?.with_package()
    }

    /// [`Book::open`] for the bytes of a book in memory.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Book, FormatError> {
        Book::entries_of(Box::new(Cursor::new(bytes)))?.with_package()
    }

    fn with_package(mut self) -> Result<Book, FormatError> {
        let book = &mut self;
        let opf_path = book.opf_path()?;
        let opf_bytes = book
            .read_entry_limited(&opf_path, MAX_PACKAGE_SIZE)?
            // Not UI text: an error of the reader of the file format, for developers.
            .ok_or_else(|| FormatError::Malformed(format!("missing package file {opf_path}")))?;
        book.opf = parse_document(&decode_text_file(&opf_bytes));
        if book.opf.find("package").is_none() {
            // A package file without a package element (for example a picture named
            // `.opf`) names no title, no manifest, and no spine: no safe form of a book
            // exists.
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
                // A raw href that is too long can only give a full path that is too long.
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

    /// Returns the path of the package (OPF) file from `META-INF/container.xml`. If the
    /// container is missing, the package file is the one that [`package_file`] chooses,
    /// as the converter chooses it.
    fn opf_path(&mut self) -> Result<String, FormatError> {
        if let Some(bytes) = self.read_entry_limited("META-INF/container.xml", MAX_PACKAGE_SIZE)? {
            return rootfile_path(&bytes);
        }
        package_file(self.archive.file_names())
            .map(str::to_owned)
            // Not UI text: an error of the reader of the file format, for developers.
            .ok_or_else(|| FormatError::Malformed("missing META-INF/container.xml".into()))
    }

    /// Reads an entry by its full path. If no entry has the exact name, a name that
    /// differs only in ASCII case matches. Returns `None` if no entry matches.
    pub fn read_entry(&mut self, name: &str) -> Result<Option<Vec<u8>>, FormatError> {
        self.read_entry_limited(name, MAX_ENTRY_SIZE)
    }

    /// Like [`Book::read_entry`], for an entry of at most `limit` bytes after
    /// decompression. A larger entry gives [`FormatError::Unsupported`].
    pub(crate) fn read_entry_limited(
        &mut self,
        name: &str,
        limit: u64,
    ) -> Result<Option<Vec<u8>>, FormatError> {
        self.read_entry_charged(name, limit, &mut ReadBudget::new(u64::MAX))
    }

    /// Like [`Book::read_entry`], for an entry of at most `limit` bytes after
    /// decompression, with the decompressed bytes taken from `budget`.
    ///
    /// - An entry whose header gives a size over `limit` gives
    ///   [`FormatError::Unsupported`] before it decompresses, and takes nothing. A real
    ///   archive gives the true size, so a large entry costs no work.
    /// - The read stops one byte past `limit` and one byte past what is left of `budget`,
    ///   because a header can give a false size.
    /// - Each read takes the bytes that it decompressed, also a read that fails (a size
    ///   over `limit`, a wrong checksum, a broken stream), so many entries that each fail
    ///   after a large decompression cannot get around the budget.
    ///   A read past what was left spends the budget ([`ReadBudget::is_spent`]) and gives
    ///   [`FormatError::Unsupported`].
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
        // A symbolic link is no file of the book: its data is the path that it names.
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
        read.map_err(|e| FormatError::Malformed(format!("ZIP entry {name}: {e}")))?;
        if bytes.len() as u64 > limit {
            return Err(FormatError::Unsupported(format!(
                // Not UI text: an error of the reader of the file format, for developers.
                "ZIP entry {name} is larger than {limit} bytes"
            )));
        }
        Ok(Some(bytes))
    }

    /// The name of the entry that [`Book::read_entry`] reads for `name`: `name` itself, or
    /// the first entry whose name differs only in ASCII case. `None` if no entry matches,
    /// or if the entry is a symbolic link, which does not read. A cache of the entries
    /// that a book read keys on this name, so that the spellings of one entry are one
    /// entry.
    pub fn entry_name(&mut self, name: &str) -> Option<String> {
        let index = self.entry_index(name)?;
        let entry = self.archive.by_index_raw(index).ok()?;
        (!is_link_entry(&entry)).then(|| entry.name().to_owned())
    }

    /// The index of the entry with the name `name`. If no entry has the exact name, the
    /// first entry whose name differs only in ASCII case.
    fn entry_index(&mut self, name: &str) -> Option<usize> {
        match self.archive.index_for_name(name) {
            Some(index) => Some(index),
            None => self.index_ignoring_case(name),
        }
    }

    /// The index of the first entry whose name equals `name` in ASCII case. The map of
    /// the folded names is made once, so that many lookups of missing names do not each
    /// read every name of the archive.
    fn index_ignoring_case(&mut self, name: &str) -> Option<usize> {
        let archive = &self.archive;
        let folded = self.folded_names.get_or_insert_with(|| {
            let mut folded = HashMap::with_capacity(archive.len());
            for (index, entry) in archive.file_names().enumerate() {
                folded.entry(entry.to_ascii_lowercase()).or_insert(index);
            }
            folded
        });
        folded.get(&name.to_ascii_lowercase()).copied()
    }

    /// The parsed package (OPF) file.
    pub(crate) fn package(&self) -> &Element {
        &self.opf
    }

    /// The full path of the package (OPF) file in the archive, as `META-INF/container.xml`
    /// names it.
    pub fn package_path(&self) -> &str {
        &self.opf_path
    }

    /// The `version` of the package element, for example `2.0` or `3.0`.
    pub fn package_version(&self) -> Option<String> {
        self.opf
            .find("package")
            .and_then(|p| p.attr("version"))
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
    }

    /// Returns the full paths of the spine documents in spine order. An itemref names the
    /// first manifest item with its id.
    pub fn spine_documents(&self) -> Vec<String> {
        let Some(spine) = self.opf.find("spine") else {
            return Vec::new();
        };
        // The id of each item -> its href if the item is a document. One map, so that
        // the lookup of each itemref does not read the whole manifest.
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

    /// The full paths of the SMIL files of the media overlays of the spine documents, in
    /// spine order. A `media-overlay` that names no item, or an item that is not
    /// `application/smil+xml`, gives nothing. A file can repeat.
    pub(crate) fn overlay_files(&self) -> Vec<String> {
        // The first item of each id and of each path, so that the lookup of each spine
        // document does not read the whole manifest.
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

    /// The media types, in lowercase, that the manifest gives to each path
    /// ([`archive_path`]) in ASCII lowercase that `keep` accepts. An item whose path is
    /// longer than [`MAX_HREF_SIZE`] counts, too: another reading system can show it.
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

    /// The full path of the NCX that the spine names, else of the first one of the manifest.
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

    fn package_metadata(&self) -> EmbeddedMetadata {
        let empty = Element::default();
        let metadata = self.opf.find("metadata").unwrap_or(&empty);
        let elements = metadata.descendants();
        // EPUB 3 refinements: (id, property) -> value.
        let mut refines: HashMap<(String, String), String> = HashMap::new();
        for e in &elements {
            if e.name == "meta"
                && let (Some(target), Some(property)) = (e.attr("refines"), e.attr("property"))
            {
                let id = target.trim().trim_start_matches('#').to_owned();
                refines
                    .entry((id, property.trim().to_ascii_lowercase()))
                    .or_insert_with(|| e.text());
            }
        }
        let refined = |e: &Element, property: &str| -> Option<String> {
            let id = e.attr("id")?;
            refines.get(&(id.to_owned(), property.to_owned())).cloned()
        };
        let named = |name: &'static str| elements.iter().copied().filter(move |e| e.name == name);
        // The distinct non-empty texts of the elements `name`, in order, at most
        // `MAX_METADATA_LIST`. A set finds the duplicates, so many texts take linear time.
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
            .find(|e| refined(e, "title-type").as_deref() == Some("main"))
            .or(titles.first())
            .map(|e| e.text());

        let creators: Vec<(String, Option<String>)> = named("creator")
            .map(|e| {
                let role = e
                    .attr("role")
                    .map(str::to_owned)
                    .or_else(|| refined(e, "role"));
                (e.text(), role)
            })
            .filter(|(name, _)| !name.is_empty())
            .collect();
        // The names in `meta.authors`, so that many creators take linear time.
        let mut authors: HashSet<String> = HashSet::new();
        for (name, role) in &creators {
            if meta.authors.len() >= MAX_METADATA_LIST {
                break;
            }
            let is_author = role
                .as_deref()
                .is_none_or(|r| r.trim().eq_ignore_ascii_case("aut"));
            if is_author && authors.insert(name.clone()) {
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
            let scheme = e
                .attr("scheme")
                .map(str::to_owned)
                .or_else(|| refined(e, "identifier-type"));
            if let Some((scheme, value)) = classify_identifier(scheme.as_deref(), &e.text()) {
                meta.identifiers.entry(scheme).or_insert(value);
            }
        }
        meta.description = texts("description").into_iter().next();
        meta.publisher = texts("publisher").into_iter().next();
        let dates: Vec<&Element> = named("date").collect();
        meta.pubdate = dates
            .iter()
            .find(|e| {
                e.attr("event")
                    .is_none_or(|ev| ev.to_ascii_lowercase().contains("publication"))
            })
            .or(dates.first())
            .and_then(|e| normalize_date(&e.text()));
        meta.subjects = texts("subject");
        meta.series = self.series(&elements, &refined);
        meta
    }

    fn series(
        &self,
        elements: &[&Element],
        refined: &dyn Fn(&Element, &str) -> Option<String>,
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
                    index: parse_index(refined(e, "group-position").as_deref()),
                })
            })
    }

    /// Returns the cover. Candidates, in order: the item that `<meta name="cover">`
    /// names, items with the `cover-image` property, and image items whose id or href
    /// contains `cover`. The first candidate with known image bytes wins.
    fn cover(&mut self) -> Option<crate::Cover> {
        let candidates = self.cover_candidates();
        // Each entry is tried once, also when several candidates name it in other ASCII
        // cases. An entry is read in full only if its first bytes are an image, and the
        // full reads together stop at `MAX_COVER_READ`.
        let mut seen: HashSet<usize> = HashSet::new();
        let mut budget = MAX_COVER_READ;
        for href in candidates {
            let Some(index) = self.entry_index(&href) else {
                continue;
            };
            if !seen.insert(index) {
                continue;
            }
            match self.read_image_entry(index, &mut budget) {
                ImageEntry::Skipped => {}
                ImageEntry::OverBudget => return None,
                // An image that takes more than `MAX_DECODED_IMAGE_BYTES` when it decodes
                // is no cover: each thumbnail and each view of the cover would decode it.
                ImageEntry::Read(bytes) if image_too_large(&bytes) => {}
                // A cover is an image that decodes (`checked_cover`): a GIF header can stand
                // before any bytes, for example a script or an HTML page, and an image whose
                // data is cut, or whose bytes are another format than its signature says,
                // shows in no view of the cover.
                ImageEntry::Read(bytes) => {
                    if let Some(cover) = checked_cover(bytes) {
                        return Some(cover);
                    }
                }
            }
        }
        None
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
            let by_href = self
                .items
                .iter()
                .find(|item| !content.is_empty() && item.href.ends_with(content.as_str()));
            candidates.extend(by_id.or(by_href).map(|item| item.href.clone()));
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

    /// Reads entry `index` in full if its first bytes are an image. The full read takes
    /// its bytes from `budget`; an entry larger than what is left of it is
    /// [`ImageEntry::OverBudget`]. An unreadable entry is [`ImageEntry::Skipped`].
    fn read_image_entry(&mut self, index: usize, budget: &mut u64) -> ImageEntry {
        let Ok(file) = self.archive.by_index(index) else {
            return ImageEntry::Skipped;
        };
        if is_link_entry(&file) {
            return ImageEntry::Skipped;
        }
        let mut head = Vec::new();
        if file.take(IMAGE_HEAD_SIZE).read_to_end(&mut head).is_err()
            || image_extension(&head).is_none()
        {
            return ImageEntry::Skipped;
        }
        let Ok(file) = self.archive.by_index(index) else {
            return ImageEntry::Skipped;
        };
        let mut bytes = Vec::new();
        let read = file.take(*budget + 1).read_to_end(&mut bytes);
        if bytes.len() as u64 > *budget {
            return ImageEntry::OverBudget;
        }
        *budget -= bytes.len() as u64;
        match read {
            Ok(_) => ImageEntry::Read(bytes),
            Err(_) => ImageEntry::Skipped,
        }
    }

    /// The spine image of the book: the first image item of the manifest whose file name
    /// or id holds the word "spine", that is not a candidate of the cover, that decodes, and
    /// that is at least [`MIN_SPINE_ASPECT`] times as high as wide. Each entry is tried once
    /// and read in full only if its first bytes are an image; the full reads together stop
    /// at [`MAX_SPINE_READ`].
    fn spine_image(&mut self) -> Option<crate::SpineImage> {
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
            match self.read_image_entry(index, &mut budget) {
                ImageEntry::Skipped => {}
                ImageEntry::OverBudget => return None,
                ImageEntry::Read(bytes) => {
                    if let Some(spine) = spine_from_bytes(bytes) {
                        return Some(spine);
                    }
                }
            }
        }
        None
    }
}

enum ImageEntry {
    /// The entry is not an image, or it does not read.
    Skipped,
    /// The entry is larger than what is left of the budget.
    OverBudget,
    Read(Vec<u8>),
}

/// Whether `text` holds `word` in any case, with no letter directly before or after it.
/// `word` is in lowercase.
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

/// The bytes as a spine image: an image that decodes, of at most [`MAX_COVER_PIXELS`],
/// and at least [`MIN_SPINE_ASPECT`] times as high as wide. A decoder that panics on a
/// crafted file gives `None`.
fn spine_from_bytes(bytes: Vec<u8>) -> Option<crate::SpineImage> {
    let extension = image_extension(&bytes)?.to_owned();
    // The pixels of an image of `MAX_COVER_PIXELS` can take 8 bytes each, with 16 bits
    // for each channel: such an image is no spine image.
    if image_too_large(&bytes) {
        return None;
    }
    // The size from the header alone: the header reader of the `image` crate inflates the
    // colour profile of a PNG (`crate::raster`).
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

/// Whether the manifest item with this media type (in lowercase) and this path is an XHTML
/// or HTML document, which the reader shows: by its media type, else by the extension of
/// its path.
pub fn is_html_document(media_type: &str, path: &str) -> bool {
    if media_type.contains("html") {
        return true;
    }
    let href = path.to_ascii_lowercase();
    [".xhtml", ".html", ".htm"]
        .iter()
        .any(|ext| href.ends_with(ext))
}

/// The name of a ZIP entry as a path inside the book: `\` counts as
/// `/`, a drive (`C:`) at the start goes, and the empty, `.`, and `..` parts go, as
/// [`resolve_href`] resolves them from the root. The path never starts with `/`, names
/// no drive, and never climbs out of the book: `../../book.opf` is `book.opf`,
/// `C:/zoo/a.htm` is `zoo/a.htm`, and `//server/share/a.htm` is `server/share/a.htm`.
/// Escapes and fragments stay as they are: an entry name is not a URL.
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

/// `path`, a path of an archive ([`archive_path`]), for a book that the app writes: each
/// part of the path gets the clean text rule (`ryn_parse::clean`). So no name of a
/// file of a written book hides letters, shows them in a false order, or breaks a line. A
/// part loses the spaces at its ends, and a part that the rule leaves empty, `.`, or `..`
/// becomes `_`. A clean path stays as it is.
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

/// A path for a file of a book that the app writes, whose wanted path `path` another file
/// has in any ASCII case: the same folder and name with `-1`, `-2`, and so on before the
/// extension, the first one that is not in `taken` (paths in ASCII lowercase). A copy to a
/// file system that ignores case then keeps both files.
pub fn twin_path(path: &str, taken: &HashSet<String>) -> String {
    let (folder, name) = match path.rsplit_once('/') {
        Some((folder, name)) => (format!("{folder}/"), name),
        None => (String::new(), path),
    };
    let (stem, extension) = match name.rsplit_once('.') {
        Some((stem, extension)) => (stem, format!(".{extension}")),
        None => (name, String::new()),
    };
    let mut n: usize = 1;
    loop {
        let candidate = format!("{folder}{stem}-{n}{extension}");
        if !taken.contains(&candidate.to_ascii_lowercase()) {
            return candidate;
        }
        n += 1;
    }
}

/// The full path of the package file that the container `META-INF/container.xml` names:
/// the first rootfile of the package media type, else the first rootfile.
fn rootfile_path(container: &[u8]) -> Result<String, FormatError> {
    let container = parse_document(&decode_text_file(container));
    let rootfiles: Vec<&Element> = container
        .descendants()
        .into_iter()
        .filter(|e| e.name == "rootfile" && e.attr("full-path").is_some())
        .collect();
    let rootfile = rootfiles
        .iter()
        .find(|e| e.attr("media-type") == Some("application/oebps-package+xml"))
        .or(rootfiles.first())
        .ok_or_else(|| {
            // Not UI text: an error of the reader of the file format, for developers.
            FormatError::Malformed("no rootfile in META-INF/container.xml".into())
        })?;
    Ok(resolve_href(
        "",
        rootfile.attr("full-path").unwrap_or_default(),
    ))
}

/// The package head of the EPUB that `reader` reads: a small EPUB with only the entries
/// `mimetype`, `META-INF/container.xml`, and the package file of the book, with their
/// bytes as the book compresses them. [`read_metadata`] reads the same title, authors, and
/// identifiers from the head as from the book. The mirror of an MTP e-reader holds a head
/// in place of each EPUB book (`ryn_mtp`): `reader` reads the book on the device in ranges,
/// so the head costs the central directory and the three entries, not the book.
///
/// A name matches an entry in any ASCII case, as for [`Book::read_entry`]. An entry that is
/// a symbolic link, or larger than a package file can be, stays out.
pub fn package_head<R: Read + std::io::Seek>(reader: R) -> Result<Vec<u8>, FormatError> {
    let mut archive = open_zip(reader).map_err(zip_error)?;
    // The names come in the order of their indexes, as for `Book::index_ignoring_case`.
    let index_of = |archive: &ZipArchive<_>, name: &str| {
        archive.index_for_name(name).or_else(|| {
            archive
                .file_names()
                .position(|n| n.eq_ignore_ascii_case(name))
        })
    };
    let container = index_of(&archive, "META-INF/container.xml");
    let opf_path = match container {
        Some(index) => {
            let mut entry = archive.by_index(index).map_err(zip_error)?;
            if is_link_entry(&entry) || entry.size() > MAX_PACKAGE_SIZE {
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

/// The package file of a ZIP archive without a container, from the names of its entries:
/// the name that ends in `.opf` (in any ASCII case) whose [`archive_path`] has the fewest
/// folders, then the shortest path, then the first path in byte order. The reader of the
/// metadata and the converter take the same package by this one rule, so the library and
/// the reader show the same book.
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

/// Resolves an href relative to the directory `base` (empty or ending in `/`). Removes
/// the fragment, decodes percent escapes, and normalizes `.` and `..` segments.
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
