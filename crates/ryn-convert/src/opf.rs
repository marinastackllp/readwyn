//! A file keeps its path, unless the path is not clean or differs from another one only in case
//! (`out_path`): an anchor in a chapter that keeps its path is valid in each file of the group.

use ryn_api::conversion::ConversionNote;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Read;

use ryn_formats::refs::{Target, rewrite_css};
use ryn_formats::{
    MAX_HREF_SIZE, MAX_METADATA_LIST, Token, Tokenizer, clean_archive_path, decode_text_file,
    is_language_code, local_name, names_cover_path, publication_date, resolve_href, twin_path,
};
use ryn_parse::clean::{clean_text, clean_value};
use ryn_parse::percent;

use crate::ConvertError;
use crate::book::uuid_for;
use crate::epub_out::{
    Dc, GuideRef, Item, Landmark, Metadata, OWN_FILES, Package, SpineRef, TocEntry,
    font_media_type, is_own_file, media_type, relative, split_reference,
};
use crate::html::{self, Cleaner, Document, Node};
use crate::mobi6::MAX_TOC_ENTRIES;
use crate::xml::{self, XmlElement, XmlNode};

struct Limits {
    /// The largest file of a package that the converter reads.
    entry: u64,
    /// The bytes of all files of a package after inflation. It refuses a ZIP bomb, also one whose
    /// entries share one compressed stream.
    total: u64,
    /// A longer document is cut here. The largest one of `corpus/` has about 1.1 MB.
    document_bytes: usize,
    /// The tokens that make a node of one document: a node takes some hundred bytes. The largest
    /// document of `corpus/` has about 76,000.
    document_nodes: usize,
    /// The tokens that make a node over all documents of a book: after the limit, each further
    /// document is empty. The largest book of `corpus/` has about 90,000.
    book_nodes: usize,
    /// A longer style sheet is cut here: the CSS cleaner keeps 4 bytes for each character.
    sheet_bytes: usize,
}

const LIMITS: Limits = Limits {
    entry: 256 * 1024 * 1024,
    total: 1024 * 1024 * 1024,
    document_bytes: 32 * 1024 * 1024,
    document_nodes: 200_000,
    book_nodes: 1_000_000,
    sheet_bytes: 16 * 1024 * 1024,
};

/// The entries of a package, and the elements that its manifest and spine read. The EPUBs of
/// `corpus/` have at most a few hundred.
pub(crate) const MAX_FILES: usize = 100_000;

/// The ID of a manifest item: each reference to the item copies it. The longest IDs are file names,
/// which have at most 255 bytes.
pub(crate) const MAX_ID_SIZE: usize = 512;

/// The further links of a document to style sheets are dropped. A real document has one to three.
const MAX_DOCUMENT_SHEETS: usize = 64;

/// The notes about documents that do not read: the log of the library keeps each note.
const MAX_UNREAD_NOTES: usize = 100;

/// The most references of a guide or of the landmarks. A real book has fewer than 20, and each one
/// copies the folder of its file.
pub(crate) const MAX_GUIDE_REFERENCES: usize = 1_000;

const FONT_OBFUSCATION: [&str; 2] = [
    "http://www.idpf.org/2008/embedding",
    "http://ns.adobe.com/pdf/enc#RC",
];

const DC: [&str; 15] = [
    "title",
    "creator",
    "subject",
    "description",
    "publisher",
    "contributor",
    "date",
    "type",
    "format",
    "identifier",
    "source",
    "language",
    "relation",
    "coverage",
    "rights",
];

/// The clean text rule (`ryn_parse::clean`) is for these names only: the description and the rights
/// are text of the book.
const NAMES: [&str; 7] = [
    "title",
    "creator",
    "contributor",
    "subject",
    "publisher",
    "identifier",
    "language",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Epub2,
    Oeb,
}

type Files = BTreeMap<String, Vec<u8>>;

type Archive<'a> = zip::ZipArchive<ryn_formats::FirstEntries<std::io::Cursor<&'a [u8]>>>;

pub fn read_zip(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, ConvertError> {
    read_zip_within(bytes, &LIMITS)
}

fn read_zip_within(bytes: &[u8], limits: &Limits) -> Result<Files, ConvertError> {
    let mut zip = ryn_formats::open_zip(std::io::Cursor::new(bytes))
        // Not UI text: a detail of the converter, for developers.
        .map_err(|e| ConvertError::corrupt(format!("ZIP: {e}")))?;
    if zip.len() > MAX_FILES {
        return Err(ConvertError::Unsupported(format!(
            // Not UI text: a detail of the converter, for developers.
            "the package has {} files",
            zip.len()
        )));
    }
    let mut files = BTreeMap::new();
    let mut total: u64 = 0;
    for i in 0..zip.len() {
        let mut file = zip
            .by_index(i)
            // Not UI text: a detail of the converter, for developers.
            .map_err(|e| ConvertError::corrupt(format!("ZIP entry {i}: {e}")))?;
        if file.is_dir() || ryn_formats::is_link_entry(&file) {
            continue;
        }
        let name = file.name().to_owned();
        let data = read_counted(&mut file, &name, limits, &mut total)?;
        files.insert(name, data);
    }
    Ok(files)
}

fn read_counted(
    file: impl Read,
    name: &str,
    limits: &Limits,
    total: &mut u64,
) -> Result<Vec<u8>, ConvertError> {
    let room = limits.entry.min(limits.total.saturating_sub(*total));
    let mut data = Vec::new();
    file.take(room + 1)
        .read_to_end(&mut data)
        // Not UI text: a detail of the converter, for developers.
        .map_err(|e| ConvertError::corrupt(format!("ZIP entry {name}: {e}")))?;
    if data.len() as u64 > limits.entry {
        // Not UI text: a detail of the converter, for developers.
        return Err(ConvertError::Unsupported(format!("{name} is too large")));
    }
    *total += data.len() as u64;
    if *total > limits.total {
        return Err(ConvertError::Unsupported(
            // Not UI text: a detail of the converter, for developers.
            "the files of the package are too large".into(),
        ));
    }
    Ok(data)
}

/// By [`ryn_formats::archive_path`], so that no path of the converted book starts with `/`, names a
/// drive, holds `\`, or climbs out of the book.
fn entry_paths(zip: &Archive<'_>) -> BTreeMap<String, usize> {
    let mut paths = BTreeMap::new();
    for index in 0..zip.len() {
        let Some(name) = zip.name_for_index(index) else {
            continue;
        };
        if name.ends_with('/') || name.ends_with('\\') {
            continue;
        }
        let path = ryn_formats::archive_path(name);
        if !path.is_empty() && path.len() <= MAX_HREF_SIZE {
            paths.entry(path).or_insert(index);
        }
    }
    paths
}

pub(crate) fn href_path(dir: &str, href: &str) -> String {
    ryn_formats::archive_path(&resolve_href(dir, &href.replace('\\', "/")))
}

/// `None` if the escapes decode to bytes that are not UTF-8 (`%FF`): an entry with U+FFFD in its
/// name could take the place of the file.
fn item_path(dir: &str, href: &str) -> Option<String> {
    let href = href.trim();
    let path = href.split(['#', '?']).next().unwrap_or_default();
    std::str::from_utf8(&percent::decode_marked(path.as_bytes(), b'%')).ok()?;
    Some(href_path(dir, href))
}

fn text_head(bytes: &[u8], limit: usize) -> &[u8] {
    if bytes.len() <= limit {
        return bytes;
    }
    let mut end = limit;
    if bytes.starts_with(b"\xFE\xFF") || bytes.starts_with(b"\xFF\xFE") {
        end -= end % 2;
    } else {
        while end > 0 && (bytes[end] & 0xC0) == 0x80 {
            end -= 1;
        }
    }
    &bytes[..end]
}

/// An entry that the manifest does not list is not decompressed, so that it takes no memory. An
/// image or a font is the exception: a chapter can show one that the manifest forgot.
pub(crate) fn read_listed(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, ConvertError> {
    Ok(read_listed_and_unread(bytes, &LIMITS)?.0)
}

/// The second value holds the paths of the entries that did not read, in ASCII lowercase.
fn read_listed_and_unread(
    bytes: &[u8],
    limits: &Limits,
) -> Result<(Files, HashSet<String>), ConvertError> {
    let mut zip = ryn_formats::open_zip(std::io::Cursor::new(bytes))
        // Not UI text: a detail of the converter, for developers.
        .map_err(|e| ConvertError::corrupt(format!("ZIP: {e}")))?;
    if zip.len() > MAX_FILES {
        return Err(ConvertError::Unsupported(format!(
            // Not UI text: a detail of the converter, for developers.
            "the package has {} files",
            zip.len()
        )));
    }
    let entries = entry_paths(&zip);
    let mut files: BTreeMap<String, Vec<u8>> = entries
        .keys()
        .map(|path| (path.clone(), Vec::new()))
        .collect();
    let mut reads = Reads::new(limits);
    if let Some((container, _)) = lookup(&files, "META-INF/container.xml") {
        let container = container.clone();
        reads.part(&mut zip, &entries, &mut files, &container)?;
    }
    let mut wanted: HashSet<String> = HashSet::new();
    if let Some(opf_path) = opf_path(&files)
        && let Some((opf_key, _)) = lookup(&files, &opf_path)
    {
        let opf_key = opf_key.clone();
        reads.part(&mut zip, &entries, &mut files, &opf_key)?;
        wanted.insert(opf_key.to_ascii_lowercase());
        let opf = match files.get(&opf_key) {
            Some(bytes) => xml::parse(&decode_text_file(bytes)),
            None => XmlElement::default(),
        };
        let dir = directory(&opf_key).to_owned();
        if let Some(manifest) = opf.find("manifest") {
            for item in manifest
                .descendants()
                .into_iter()
                .filter(|e| e.is_local("item"))
                .take(MAX_FILES)
            {
                if let Some(path) = item.attr("href").and_then(|href| item_path(&dir, href)) {
                    wanted.insert(path.to_ascii_lowercase());
                }
            }
        }
    }
    let names: Vec<String> = files
        .keys()
        .filter(|name| {
            let lower = name.to_ascii_lowercase();
            lower.starts_with("meta-inf/") || wanted.contains(&lower)
        })
        .cloned()
        .collect();
    // An entry over `limits.entry` is not read, so it does not count.
    let mut declared: u64 = 0;
    for name in &names {
        let size = entries
            .get(name)
            .and_then(|&index| zip.by_index(index).ok().map(|file| file.size()));
        if let Some(size) = size.filter(|&size| size <= limits.entry) {
            declared = declared.saturating_add(size);
        }
    }
    if declared > limits.total {
        return Err(ConvertError::Unsupported(
            // Not UI text: a detail of the converter, for developers.
            "the files of the package are too large".into(),
        ));
    }
    for name in names {
        if name.to_ascii_lowercase().starts_with("meta-inf/") {
            reads.part(&mut zip, &entries, &mut files, &name)?;
        } else {
            reads.item(&mut zip, &entries, &mut files, &name)?;
        }
    }
    let unlisted: Vec<String> = files
        .keys()
        .filter(|name| {
            may_be_unlisted_resource(name) && !wanted.contains(&name.to_ascii_lowercase())
        })
        .cloned()
        .collect();
    for name in unlisted {
        let size = entries
            .get(&name)
            .and_then(|&index| zip.by_index(index).ok().map(|file| file.size()));
        if size.is_none_or(|size| size > limits.total.saturating_sub(reads.total)) {
            continue;
        }
        reads.item(&mut zip, &entries, &mut files, &name)?;
    }
    files.retain(|name, _| reads.read.contains(name));
    let unread = reads
        .tried
        .difference(&reads.read)
        .map(|name| name.to_ascii_lowercase())
        .collect();
    Ok((files, unread))
}

struct Reads<'a> {
    limits: &'a Limits,
    read: HashSet<String>,
    tried: HashSet<String>,
    total: u64,
}

enum EntryRead {
    Tried,
    Bytes(Vec<u8>),
    Broken(ConvertError),
}

impl<'a> Reads<'a> {
    fn new(limits: &'a Limits) -> Self {
        Self {
            limits,
            read: HashSet::new(),
            tried: HashSet::new(),
            total: 0,
        }
    }

    fn part(
        &mut self,
        archive: &mut Archive<'_>,
        entries: &BTreeMap<String, usize>,
        files: &mut BTreeMap<String, Vec<u8>>,
        name: &str,
    ) -> Result<(), ConvertError> {
        match self.read(archive, entries, name)? {
            EntryRead::Tried => Ok(()),
            EntryRead::Broken(error) => Err(error),
            EntryRead::Bytes(data) => {
                self.read.insert(name.to_owned());
                files.insert(name.to_owned(), data);
                Ok(())
            }
        }
    }

    fn item(
        &mut self,
        archive: &mut Archive<'_>,
        entries: &BTreeMap<String, usize>,
        files: &mut BTreeMap<String, Vec<u8>>,
        name: &str,
    ) -> Result<(), ConvertError> {
        if let EntryRead::Bytes(data) = self.read(archive, entries, name)? {
            self.read.insert(name.to_owned());
            files.insert(name.to_owned(), data);
        }
        Ok(())
    }

    /// A header can give a false size, so the read itself also stops at the limits.
    fn read(
        &mut self,
        archive: &mut Archive<'_>,
        entries: &BTreeMap<String, usize>,
        name: &str,
    ) -> Result<EntryRead, ConvertError> {
        if !self.tried.insert(name.to_owned()) {
            return Ok(EntryRead::Tried);
        }
        let corrupt = |reason: String| Ok(EntryRead::Broken(ConvertError::Corrupt(reason)));
        // Not UI text: a detail of the converter, for developers.
        let too_large = || ConvertError::Unsupported(format!("{name} is too large"));
        let Some(&index) = entries.get(name) else {
            // Not UI text: a detail of the converter, for developers.
            return corrupt(format!("no ZIP entry {name}"));
        };
        let file = match archive.by_index(index) {
            Ok(file) => file,
            // Not UI text: a detail of the converter, for developers.
            Err(e) => return corrupt(format!("ZIP entry {name}: {e}")),
        };
        if ryn_formats::is_link_entry(&file) {
            // Not UI text: a detail of the converter, for developers.
            return corrupt(format!("ZIP entry {name} is a symbolic link"));
        }
        if file.size() > self.limits.entry {
            return Ok(EntryRead::Broken(too_large()));
        }
        let limits = self.limits;
        let room = limits.entry.min(limits.total.saturating_sub(self.total));
        let mut data = Vec::new();
        let read = file.take(room + 1).read_to_end(&mut data);
        self.total = self.total.saturating_add(data.len() as u64);
        if self.total > limits.total {
            return Err(ConvertError::Unsupported(
                // Not UI text: a detail of the converter, for developers.
                "the files of the package are too large".into(),
            ));
        }
        if let Err(e) = read {
            // Not UI text: a detail of the converter, for developers.
            return corrupt(format!("ZIP entry {name}: {e}"));
        }
        if data.len() as u64 > limits.entry {
            return Ok(EntryRead::Broken(too_large()));
        }
        // The read grows its buffer by doubling: a file of 24 MiB holds 32 MiB until the book is
        // written.
        data.shrink_to_fit();
        Ok(EntryRead::Bytes(data))
    }
}

fn read_entry(zip: &mut Archive<'_>, index: usize) -> Option<Vec<u8>> {
    let mut file = zip.by_index(index).ok()?;
    if ryn_formats::is_link_entry(&file) {
        return None;
    }
    let mut data = Vec::new();
    (&mut file)
        .take(LIMITS.entry + 1)
        .read_to_end(&mut data)
        .ok()?;
    (data.len() as u64 <= LIMITS.entry).then_some(data)
}

const UNLISTED_EXTENSIONS: [&str; 10] = [
    "jpg", "jpeg", "png", "gif", "webp", "svg", "ttf", "otf", "woff", "woff2",
];

fn may_be_unlisted_resource(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    !lower.starts_with("meta-inf/")
        && !lower.split('/').any(|part| part == "__macosx")
        && lower
            .rsplit_once('.')
            .is_some_and(|(_, ext)| UNLISTED_EXTENSIONS.contains(&ext))
}

pub(crate) fn unlisted_resources<'a>(
    files: &'a BTreeMap<String, Vec<u8>>,
    listed: &HashSet<String>,
) -> Vec<(&'a String, &'a Vec<u8>)> {
    files
        .iter()
        .filter(|(path, data)| {
            may_be_unlisted_resource(path)
                && !listed.contains(&path.to_ascii_lowercase())
                && (ryn_formats::image_extension(data).is_some()
                    || font_media_type(data).is_some()
                    || (path.to_ascii_lowercase().ends_with(".svg")
                        && ryn_formats::svg::is_svg(data)))
        })
        .collect()
}

pub(crate) fn lookup<'a>(
    files: &'a BTreeMap<String, Vec<u8>>,
    path: &str,
) -> Option<(&'a String, &'a Vec<u8>)> {
    files
        .get_key_value(path)
        .or_else(|| files.iter().find(|(k, _)| k.eq_ignore_ascii_case(path)))
}

/// For many lookups: [`lookup`] searches all paths for each path in other case. The index stays
/// valid while the set of paths does not change.
#[derive(Debug, Default)]
pub(crate) struct Paths {
    lower: HashMap<String, String>,
}

impl Paths {
    pub(crate) fn new(files: &BTreeMap<String, Vec<u8>>) -> Self {
        let mut lower = HashMap::new();
        for k in files.keys() {
            lower
                .entry(k.to_ascii_lowercase())
                .or_insert_with(|| k.clone());
        }
        Paths { lower }
    }

    pub(crate) fn get<'a>(
        &self,
        files: &'a BTreeMap<String, Vec<u8>>,
        path: &str,
    ) -> Option<(&'a String, &'a Vec<u8>)> {
        files.get_key_value(path).or_else(|| {
            let key = self.lower.get(&path.to_ascii_lowercase())?;
            files.get_key_value(key.as_str())
        })
    }
}

pub fn opf_path(files: &BTreeMap<String, Vec<u8>>) -> Option<String> {
    if let Some((_, container)) = lookup(files, "META-INF/container.xml")
        && let Ok(path) = ryn_formats::rootfile_path(container)
    {
        let path = ryn_formats::archive_path(&path);
        if lookup(files, &path).is_some() {
            return Some(path);
        }
    }
    ryn_formats::package_file(files.keys().map(String::as_str)).map(str::to_owned)
}

pub fn oeb_version(opf: &str) -> Option<String> {
    let head: String = opf.chars().take(4096).collect();
    let upper = head.to_ascii_uppercase();
    let doctype = upper.find("<!DOCTYPE")?;
    // Not UI text: a part of a document type of OEB, data that the converter reads.
    let at = doctype + upper[doctype..].find("DTD OEB ")?;
    // Not UI text: a part of a document type of OEB, data that the converter reads.
    let rest = &head[at + "DTD OEB ".len()..];
    let version: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    // Not UI text: a part of a document type of OEB, data that the converter reads.
    let after = &upper[at + "DTD OEB ".len() + version.len()..];
    (!version.is_empty() && after.trim_start().starts_with("PACKAGE")).then_some(version)
}

/// Inflates only `META-INF/container.xml` and the package document: [`read_listed`] refuses a
/// package that is too large with its own reason.
pub fn classify(bytes: &[u8]) -> Option<(Kind, String)> {
    let mut zip = ryn_formats::open_zip(std::io::Cursor::new(bytes)).ok()?;
    let entries = entry_paths(&zip);
    let mut files: BTreeMap<String, Vec<u8>> = entries
        .keys()
        .map(|path| (path.clone(), Vec::new()))
        .collect();
    if let Some((container, _)) = lookup(&files, "META-INF/container.xml") {
        let container = container.clone();
        let data = read_entry(&mut zip, *entries.get(&container)?)?;
        files.insert(container, data);
    }
    let opf_path = opf_path(&files)?;
    let opf_key = lookup(&files, &opf_path)?.0.clone();
    let opf = decode_text_file(&read_entry(&mut zip, *entries.get(&opf_key)?)?);
    if let Some(version) = oeb_version(&opf) {
        return Some((Kind::Oeb, version));
    }
    let doc = xml::parse(&opf);
    let package = doc.find("package")?;
    let version = package.attr("version").unwrap_or("").trim().to_owned();
    let is_epub =
        lookup(&files, "META-INF/container.xml").is_some() || lookup(&files, "mimetype").is_some();
    if !is_epub && doc.find("dc-metadata").is_some() {
        return Some((Kind::Oeb, "unknown".into()));
    }
    Some((Kind::Epub2, version))
}

pub(crate) fn check_drm(files: &BTreeMap<String, Vec<u8>>) -> Result<(), ConvertError> {
    if let Some((_, enc)) = lookup(files, "META-INF/encryption.xml") {
        let drm = encryption_algorithms(enc)
            .iter()
            .any(|a| !FONT_OBFUSCATION.contains(&a.trim()));
        if drm {
            return Err(ConvertError::Drm);
        }
    }
    Ok(())
}

/// The tokens of `META-INF/encryption.xml` that are read. A real file has a few elements for each
/// font.
const MAX_ENCRYPTION_TOKENS: usize = 400_000;

fn encryption_text(enc: &[u8]) -> std::borrow::Cow<'_, str> {
    match std::str::from_utf8(enc) {
        Ok(text) if ryn_parse::bytes::after_utf8_bom(enc).is_none() => {
            std::borrow::Cow::Borrowed(text)
        }
        _ => std::borrow::Cow::Owned(decode_text_file(enc)),
    }
}

fn tag_attr(attrs: Vec<(&str, String)>, name: &str) -> Option<String> {
    attrs
        .into_iter()
        .find(|(attr, _)| local_name(attr) == name)
        .map(|(_, value)| value)
}

/// Stream the tokens and build no tree: the file can hold millions of empty elements.
pub(crate) fn encryption_algorithms(enc: &[u8]) -> Vec<String> {
    encryption_algorithms_within(enc, MAX_ENCRYPTION_TOKENS)
}

fn encryption_algorithms_within(enc: &[u8], max_tokens: usize) -> Vec<String> {
    let text = encryption_text(enc);
    Tokenizer::new(&text)
        .take(max_tokens)
        .filter_map(|token| match token {
            Token::Start { name, attrs, .. } if local_name(name) == "encryptionmethod" => {
                tag_attr(attrs, "algorithm")
            }
            _ => None,
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EncryptedFile {
    pub algorithm: String,
    pub uri: String,
}

type OpenEncryptedData = (Option<String>, Option<String>);

pub(crate) fn encrypted_files(enc: &[u8]) -> Vec<EncryptedFile> {
    encrypted_files_within(enc, MAX_ENCRYPTION_TOKENS)
}

fn encrypted_files_within(enc: &[u8], max_tokens: usize) -> Vec<EncryptedFile> {
    fn close(data: OpenEncryptedData, files: &mut Vec<EncryptedFile>) {
        if let (Some(algorithm), Some(uri)) = data {
            files.push(EncryptedFile { algorithm, uri });
        }
    }
    let text = encryption_text(enc);
    let mut open: Vec<OpenEncryptedData> = Vec::new();
    let mut files = Vec::new();
    for token in Tokenizer::new(&text).take(max_tokens) {
        match token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => match local_name(name).as_str() {
                "encrypteddata" if !self_closing => open.push((None, None)),
                "encryptionmethod" => {
                    if let Some(data) = open.last_mut()
                        && data.0.is_none()
                    {
                        data.0 = tag_attr(attrs, "algorithm");
                    }
                }
                "cipherreference" => {
                    if let Some(data) = open.last_mut()
                        && data.1.is_none()
                    {
                        data.1 = tag_attr(attrs, "uri");
                    }
                }
                _ => {}
            },
            Token::End { name } if local_name(name) == "encrypteddata" => {
                if let Some(data) = open.pop() {
                    close(data, &mut files);
                }
            }
            _ => {}
        }
    }
    while let Some(data) = open.pop() {
        close(data, &mut files);
    }
    files
}

fn directory(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..=i])
}

fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-' | '.')
}

#[derive(Default)]
pub(crate) struct UsedIds {
    used: HashSet<String>,
    next: HashMap<String, usize>,
}

/// Two entries whose paths differ only in case are two files: the second one gets a path of its
/// own, so that a file system that ignores case keeps both.
/// `taken` holds all paths of the converted book, `kept` those that an item already has, both in
/// ASCII lowercase.
fn out_path(
    actual: &str,
    taken: &mut HashSet<String>,
    kept: &mut HashSet<String>,
    twins: &mut HashMap<String, usize>,
) -> String {
    let clean = clean_archive_path(actual);
    if clean == actual && kept.insert(actual.to_ascii_lowercase()) {
        actual.to_owned()
    } else if clean != actual && !taken.contains(&clean.to_ascii_lowercase()) {
        taken.insert(clean.to_ascii_lowercase());
        kept.insert(clean.to_ascii_lowercase());
        clean
    } else {
        let out = twin_path(&clean, taken, twins);
        taken.insert(out.to_ascii_lowercase());
        kept.insert(out.to_ascii_lowercase());
        out
    }
}

pub(crate) fn item_id(id: &str, ids: &mut UsedIds) -> String {
    let mut out: String = id
        .trim()
        .chars()
        .take(MAX_ID_SIZE)
        .map(|c| if is_name_char(c) { c } else { '_' })
        .collect();
    if !out.starts_with(|c: char| c.is_alphabetic() || c == '_') {
        out.insert_str(0, "id-");
    }
    let base = out.clone();
    // Each `{base}-{k}` up to the stored number is in use: go on from there, so that many items
    // with one ID take linear time.
    let mut n = ids.next.get(&base).copied().unwrap_or(0);
    if n > 0 {
        out = format!("{base}-{n}");
    }
    while ids.used.contains(&out) {
        n += 1;
        out = format!("{base}-{n}");
    }
    ids.next.insert(base, n);
    ids.used.insert(out.clone());
    out
}

struct SourceItem {
    id: String,
    full: String,
    out: String,
    media_type: String,
    fallback: Option<String>,
}

/// A page and its image can share an ID by mistake: the spine takes the first page of an ID, and
/// the cover its first image.
#[derive(Default)]
struct ItemIds {
    item: HashMap<String, String>,
    page: HashMap<String, String>,
    image: HashMap<String, String>,
}

impl ItemIds {
    fn add(&mut self, old: &str, new: &str, media_type: &str) {
        let page = matches!(media_type, "application/xhtml+xml" | "image/svg+xml");
        let maps = [
            (&mut self.item, true),
            (&mut self.page, page),
            (&mut self.image, media_type.starts_with("image/")),
        ];
        for (map, holds) in maps {
            if holds {
                map.entry(old.trim().to_owned())
                    .or_insert_with(|| new.to_owned());
            }
        }
    }
}

fn metadata(opf: &XmlElement, file: &[u8]) -> (Metadata, Option<String>) {
    let package = opf.find("package");
    let uid_id = package
        .and_then(|p| p.attr("unique-identifier"))
        .map(str::trim);
    let Some(meta) = opf.find("metadata") else {
        return (
            Metadata {
                uid: uuid_for(file),
                ..Metadata::default()
            },
            None,
        );
    };
    let mut uid: Option<(String, Option<String>)> = None;
    let mut dc = Vec::new();
    let mut legacy = Vec::new();
    let mut properties = Vec::new();
    let mut dates: Vec<(Option<String>, String)> = Vec::new();
    let mut counts: HashMap<String, usize> = HashMap::new();
    // The flag says that an ancestor took the text of its subtree as a value: each text node goes
    // into one value at most, also in a deep tree. A `meta` with a name and a content takes no
    // text, so the elements after an unclosed `<meta ...>` still count.
    let mut pending = vec![(meta.children.iter(), false)];
    while let Some((top, taken)) = pending.last_mut() {
        let taken = *taken;
        let Some(node) = top.next() else {
            pending.pop();
            continue;
        };
        let XmlNode::Element(e) = node else {
            continue;
        };
        let local = e.local();
        let prefixed_dc = e.name.contains(':')
            && e.name
                .split(':')
                .next()
                .is_some_and(|p| p.eq_ignore_ascii_case("dc"));
        let is_dc = DC.contains(&local.as_str()) && (prefixed_dc || !e.name.contains(':'));
        if local == "meta" {
            let mut collection = false;
            if let (Some(name), Some(content)) = (e.attr("name"), e.attr("content")) {
                if !name.trim().is_empty()
                    && legacy.len() < MAX_METADATA_LIST
                    && let Some(content) = clean_value(content)
                {
                    legacy.push((name.trim().to_owned(), content));
                }
            } else if let Some(property) = e.attr("property")
                && e.attr("refines").is_none()
                && property.trim() == "belongs-to-collection"
            {
                collection = true;
                if !taken
                    && properties.len() < MAX_METADATA_LIST
                    && let Some(name) = clean_value(&e.text())
                {
                    properties.push(Dc::new("belongs-to-collection", name));
                }
            }
            pending.push((e.children.iter(), taken || collection));
            continue;
        }
        pending.push((e.children.iter(), taken || is_dc));
        if !is_dc || taken {
            continue;
        }
        let value = e.text();
        if value.is_empty() {
            continue;
        }
        let scheme = e
            .attr("scheme")
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty());
        if local == "identifier" && uid.is_none() && e.attr("id").map(str::trim) == uid_id {
            // The unique identifier keeps its value: the obfuscation of the fonts depends on it.
            uid = Some((value, scheme));
            continue;
        }
        let value = if NAMES.contains(&local.as_str()) {
            match clean_value(&value) {
                Some(value) => value,
                None => continue,
            }
        } else {
            value
        };
        if local == "language" && !is_language_code(&value) {
            continue;
        }
        let count = counts.entry(local.clone()).or_insert(0);
        if *count >= MAX_METADATA_LIST {
            continue;
        }
        *count += 1;
        let lang = e
            .attr_exact("xml:lang")
            .map(str::trim)
            .filter(|l| html::is_language_tag(l))
            .map(str::to_owned);
        match local.as_str() {
            "identifier" => {
                let mut d = Dc::new("identifier", value);
                if let Some(s) = scheme {
                    d = d.refine("identifier-type", &s, None);
                }
                dc.push(d);
            }
            "creator" | "contributor" => {
                let mut d = Dc::new(&local, value);
                d.lang = lang;
                if let Some(role) = e.attr("role").map(str::trim).filter(|r| !r.is_empty()) {
                    d = d.refine("role", role, Some("marc:relators"));
                }
                if let Some(file_as) = e.attr("file-as").and_then(clean_value) {
                    d = d.refine("file-as", &file_as, None);
                }
                dc.push(d);
            }
            "date" => dates.push((e.attr("event").map(str::to_owned), value)),
            _ => {
                let mut d = Dc::new(&local, value);
                d.lang = lang;
                dc.push(d);
            }
        }
    }
    // EPUB 3 allows one date.
    let date = publication_date(dates.iter().map(|(event, value)| (event.as_deref(), value)));
    if let Some(value) = date {
        dc.push(Dc::new("date", value.clone()));
    }
    let (uid, uid_scheme) = match uid {
        Some((v, s)) => (v, s),
        None => match dc.iter().position(|d| d.name == "identifier") {
            Some(i) => {
                let d = dc.remove(i);
                let scheme = d
                    .refines
                    .iter()
                    .find(|(p, _, _)| p == "identifier-type")
                    .map(|(_, v, _)| v.clone());
                (d.value, scheme)
            }
            None => (uuid_for(file), None),
        },
    };
    let lang = dc
        .iter()
        .find(|d| d.name == "language")
        .map(|d| d.value.clone());
    let metadata = Metadata {
        uid,
        uid_scheme: None,
        dc,
        legacy,
        properties,
        lang,
        direction: None,
    };
    (metadata, uid_scheme)
}

fn ncx_entries(ncx: &XmlElement, base: &str) -> Vec<TocEntry> {
    fn points(e: &XmlElement, base: &str, left: &mut usize) -> Vec<TocEntry> {
        e.elements()
            .filter(|c| c.local() == "navpoint")
            .map_while(|p| {
                *left = left.checked_sub(1)?;
                let label = p
                    .elements()
                    .find(|c| c.local() == "navlabel")
                    .map(|l| l.text())
                    .unwrap_or_default();
                let src = p
                    .elements()
                    .find(|c| c.local() == "content")
                    .and_then(|c| c.attr("src"))
                    .unwrap_or_default();
                Some(TocEntry {
                    label: toc_label(&label),
                    href: full_href(base, src),
                    children: points(p, base, left),
                })
            })
            .collect()
    }
    let mut left = MAX_TOC_ENTRIES;
    ncx.find("navmap")
        .map(|m| points(m, base, &mut left))
        .unwrap_or_default()
}

/// Do not enter a page target: each node is then read for one page target at most, also in a deep
/// tree.
fn ncx_pages(ncx: &XmlElement, base: &str) -> Vec<(String, String)> {
    let mut targets = Vec::new();
    let mut pending = vec![ncx.children.iter()];
    while let Some(top) = pending.last_mut() {
        match top.next() {
            Some(XmlNode::Element(e)) if e.is_local("pagetarget") => targets.push(e),
            Some(XmlNode::Element(e)) => pending.push(e.children.iter()),
            Some(XmlNode::Text(_)) => {}
            None => {
                pending.pop();
            }
        }
    }
    targets
        .into_iter()
        .filter_map(|p| {
            let label = toc_label(&p.find("navlabel").map(|l| l.text()).unwrap_or_default());
            let src = p.find("content").and_then(|c| c.attr("src"))?;
            Some((label, full_href(base, src)))
        })
        .take(MAX_TOC_ENTRIES)
        .collect()
}

fn full_href(base: &str, href: &str) -> String {
    let href = href.trim();
    let (path, fragment) = match href.split_once('#') {
        Some((p, f)) => (p, Some(f)),
        None => (href, None),
    };
    let full = if path.is_empty() {
        base.trim_end_matches('/').to_owned()
    } else {
        href_path(directory_of_base(base), path)
    };
    match fragment {
        Some(f) if !f.is_empty() => format!("{full}#{}", percent::decode(f)),
        _ => full,
    }
}

fn toc_label(text: &str) -> String {
    clean_text(text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn directory_of_base(base: &str) -> &str {
    if base.ends_with('/') || base.is_empty() {
        base
    } else {
        directory(base)
    }
}

fn is_external(href: &str) -> bool {
    let lower = href.trim().to_ascii_lowercase();
    [
        "http:", "https:", "mailto:", "ftp:", "tel:", "data:", "urn:",
    ]
    .iter()
    .any(|s| lower.starts_with(s))
}

struct Converted {
    full: String,
    nodes: Vec<Node>,
    head: html::Head,
    ids: HashSet<String>,
    id_map: HashMap<String, String>,
    has_svg: bool,
    has_mathml: bool,
}

pub fn convert(bytes: &[u8], kind: Kind) -> Result<Package, ConvertError> {
    convert_noting(bytes, kind, &mut Vec::new())
}

pub fn convert_noting(
    bytes: &[u8],
    kind: Kind,
    notes: &mut Vec<ConversionNote>,
) -> Result<Package, ConvertError> {
    convert_within(bytes, kind, &LIMITS, notes)
}

fn convert_within(
    bytes: &[u8],
    kind: Kind,
    limits: &Limits,
    notes: &mut Vec<ConversionNote>,
) -> Result<Package, ConvertError> {
    let (files, mut unread) = read_listed_and_unread(bytes, limits)?;
    check_drm(&files)?;
    // Not UI text: a detail of the converter, for developers.
    let opf_full = opf_path(&files).ok_or_else(|| ConvertError::corrupt("no package document"))?;
    let (opf_full, opf_bytes) = lookup(&files, &opf_full)
        .map(|(k, v)| (k.clone(), v))
        // Not UI text: a detail of the converter, for developers.
        .ok_or_else(|| ConvertError::corrupt("no package document"))?;
    let opf = xml::parse(&decode_text_file(opf_bytes));
    let dir = directory(&opf_full).to_owned();
    let opf_name = match &opf_full[dir.len()..] {
        name if kind == Kind::Oeb && !name.to_ascii_lowercase().ends_with(".opf") => "content.opf",
        name => name,
    }
    .to_owned();
    let (mut metadata, uid_scheme) = metadata(&opf, bytes);
    metadata.uid_scheme = uid_scheme;
    let title = metadata
        .dc
        .iter()
        .find(|d| d.name == "title")
        .map(|d| d.value.clone())
        .unwrap_or_default();

    let paths = Paths::new(&files);
    let mut used_ids = UsedIds::default();
    let mut ids = ItemIds::default();
    let mut items: Vec<SourceItem> = Vec::new();
    let mut seen_paths = HashSet::new();
    // A manifest can list a file under many IDs.
    let mut item_of_file: HashMap<&str, usize> = HashMap::new();
    let mut taken: HashSet<String> = files.keys().map(|k| k.to_ascii_lowercase()).collect();
    let mut kept: HashSet<String> = HashSet::new();
    let mut twins = HashMap::new();
    // The files that the writer adds have their names before each item.
    let opf_out = format!("{dir}{opf_name}");
    for own in OWN_FILES.into_iter().chain([opf_out.as_str()]) {
        taken.insert(own.to_ascii_lowercase());
        kept.insert(own.to_ascii_lowercase());
    }
    let mut unread_items: HashMap<&str, String> = HashMap::new();
    let mut first_ncx = None;
    if let Some(manifest) = opf.find("manifest") {
        // An unclosed `item` tag of a package written by hand holds the next items.
        for e in manifest
            .descendants()
            .into_iter()
            .filter(|e| e.is_local("item"))
            .take(MAX_FILES)
        {
            let Some(full) = e.attr("href").and_then(|href| item_path(&dir, href)) else {
                continue;
            };
            let old_id = e.attr("id").unwrap_or_default();
            let Some((actual, data)) = paths.get(&files, &full) else {
                if unread.contains(&full.to_ascii_lowercase()) {
                    unread_items.entry(old_id.trim()).or_insert(full);
                }
                continue;
            };
            if !seen_paths.insert(actual.clone()) {
                if let Some(&index) = item_of_file.get(actual.as_str()) {
                    let item: &SourceItem = &items[index];
                    ids.add(old_id, &item.id, &item.media_type);
                }
                continue;
            }
            // `encryption.xml` goes into the new book beside the items (`extra_files`).
            if is_own_file(actual, &opf_full)
                || actual.eq_ignore_ascii_case("META-INF/encryption.xml")
            {
                continue;
            }
            let lower = actual.to_ascii_lowercase();
            let out = out_path(actual, &mut taken, &mut kept, &mut twins);
            let declared = e
                .attr("media-type")
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase();
            let document = declared.contains("html")
                || declared.contains("oeb1-document")
                || declared.contains("oeb-document")
                || [".xhtml", ".html", ".htm"]
                    .iter()
                    .any(|x| lower.ends_with(x));
            let media = if declared == "application/x-dtbncx+xml" || lower.ends_with(".ncx") {
                first_ncx.get_or_insert(actual);
                continue;
            } else if document && ryn_formats::is_binary_document(data) {
                if ryn_formats::image_extension(data).is_none() {
                    unread.insert(lower);
                    unread_items.entry(old_id.trim()).or_insert(full);
                    continue;
                }
                media_type(actual, data)
            } else if document {
                "application/xhtml+xml".to_owned()
            } else if declared.contains("css") || lower.ends_with(".css") {
                "text/css".to_owned()
            } else if ryn_formats::image_extension(data).is_some()
                || font_media_type(data).is_some()
                || declared.is_empty()
            {
                media_type(actual, data)
            } else {
                declared.clone()
            };
            let id = item_id(old_id, &mut used_ids);
            ids.add(old_id, &id, &media);
            item_of_file.insert(actual, items.len());
            items.push(SourceItem {
                id,
                full: actual.clone(),
                out,
                media_type: media,
                fallback: e.attr("fallback").map(|f| f.trim().to_owned()),
            });
        }
    }
    let listed: HashSet<String> = seen_paths.iter().map(|p| p.to_ascii_lowercase()).collect();
    for (path, data) in unlisted_resources(&files, &listed) {
        items.push(SourceItem {
            id: item_id("file", &mut used_ids),
            full: path.clone(),
            out: out_path(path, &mut taken, &mut kept, &mut twins),
            media_type: media_type(path, data),
            fallback: None,
        });
    }
    let out_of: HashMap<&str, &str> = items
        .iter()
        .filter(|i| i.out != i.full)
        .map(|i| (i.full.as_str(), i.out.as_str()))
        .collect();
    let spine_el = opf.find("spine");
    let named_ncx = spine_el
        .and_then(|s| s.attr("toc"))
        .zip(opf.find("manifest"))
        .and_then(|(toc_id, manifest)| {
            manifest
                .descendants()
                .into_iter()
                .filter(|e| e.is_local("item"))
                .filter(|e| e.attr("id").map(str::trim) == Some(toc_id.trim()))
                .find_map(|e| paths.get(&files, &item_path(&dir, e.attr("href")?)?))
        })
        .map(|(path, _)| path);

    let mut converted: Vec<Converted> = Vec::new();
    let mut node_budget = limits.book_nodes;
    for item in items
        .iter()
        .filter(|i| i.media_type == "application/xhtml+xml")
    {
        let bytes = files.get(&item.full).map_or(&[][..], Vec::as_slice);
        let source = decode_text_file(text_head(bytes, limits.document_bytes));
        let within = html::parse_within(&source, limits.document_nodes.min(node_budget));
        drop(source);
        if bytes.len() > limits.document_bytes {
            notes.push(ConversionNote::DocumentTooLarge {
                document: clean_text(&item.full),
            });
        } else if within.cut && node_budget < limits.document_nodes {
            notes.push(ConversionNote::BookTooComplex {
                document: clean_text(&item.full),
            });
        } else if within.cut {
            notes.push(ConversionNote::DocumentTooComplex {
                document: clean_text(&item.full),
            });
        }
        node_budget = node_budget.saturating_sub(within.used);
        let (nodes, head) = html::take_head(within.nodes);
        let cleaned = Cleaner::new().clean(nodes);
        converted.push(Converted {
            full: item.full.clone(),
            nodes: cleaned.nodes,
            head,
            ids: cleaned.ids,
            id_map: cleaned.id_map,
            has_svg: cleaned.has_svg,
            has_mathml: cleaned.has_mathml,
        });
    }
    let doc_index: HashMap<String, usize> = converted
        .iter()
        .enumerate()
        .map(|(i, c)| (c.full.clone(), i))
        .collect();
    let bodies: Vec<Vec<Node>> = converted
        .iter_mut()
        .map(|c| std::mem::take(&mut c.nodes))
        .collect();
    let all_paths: HashSet<String> = items.iter().map(|i| i.full.clone()).collect();
    let mut lower_paths: HashMap<String, &String> = HashMap::new();
    for item in &items {
        lower_paths
            .entry(item.full.to_ascii_lowercase())
            .or_insert(&item.full);
    }
    let css_paths: HashSet<&str> = items
        .iter()
        .filter(|i| i.media_type == "text/css")
        .map(|i| i.full.as_str())
        .collect();
    let is_item =
        |p: &str| all_paths.contains(p) || lower_paths.contains_key(&p.to_ascii_lowercase());
    let target_of = |full: &str| -> Option<String> {
        let (path, fragment) = split_reference(full, is_item);
        let path = all_paths.get(path).cloned().or_else(|| {
            lower_paths
                .get(&path.to_ascii_lowercase())
                .map(|p| (*p).clone())
        })?;
        let fragment = fragment.and_then(|f| {
            let doc = &converted[*doc_index.get(&path)?];
            let id = doc.id_map.get(f).cloned().unwrap_or_else(|| f.to_owned());
            doc.ids.contains(&id).then_some(id)
        });
        Some(match fragment {
            Some(f) => format!("{path}#{f}"),
            None => path,
        })
    };
    // A hyperlink, a table-of-contents entry, or a landmark may only name a content document of the
    // spine.
    let items_by_id: HashMap<&str, &SourceItem> =
        items.iter().map(|i| (i.id.as_str(), i)).collect();
    let spine_docs: HashSet<String> = spine_el
        .map(|s| {
            s.descendants()
                .into_iter()
                .filter(|e| e.is_local("itemref"))
                .filter_map(|r| ids.page.get(r.attr("idref")?.trim()))
                .filter_map(|id| items_by_id.get(id.as_str()).copied())
                .filter(|i| i.media_type == "application/xhtml+xml")
                .map(|i| i.full.clone())
                .collect()
        })
        .unwrap_or_default();
    let link_target_of = |full: &str| -> Option<String> {
        let t = target_of(full)?;
        let path = split_reference(&t, |p| all_paths.contains(p)).0;
        spine_docs.contains(path).then_some(t)
    };
    let href_from = |from_dir: &str, target: &str| -> String {
        let (path, fragment) = split_reference(target, |p| all_paths.contains(p));
        let path = out_of.get(path).copied().unwrap_or(path);
        let rel = percent::encode_file_path(&relative(from_dir, path));
        match fragment {
            Some(f) => format!("{rel}#{}", percent::encode_path(f)),
            None => rel,
        }
    };

    let mut package_items: Vec<Item> = Vec::new();
    let mut converted_docs: HashMap<String, (Vec<u8>, Vec<String>)> = HashMap::new();
    for (doc, mut nodes) in converted.iter().zip(bodies) {
        let doc_dir = directory(&doc.full).to_owned();
        // A path that is not clean can get another folder: the links are written from there.
        let out_dir =
            directory(out_of.get(doc.full.as_str()).copied().unwrap_or(&doc.full)).to_owned();
        html::for_each_element(&mut nodes, &mut |e| {
            let attrs: &[&str] = match e.name.as_str() {
                "a" | "area" => &["href"],
                "img" => &["src"],
                "image" | "use" => &["xlink:href", "href"],
                _ => &[],
            };
            for &attr in attrs {
                let Some(value) = e.attr(attr).map(str::to_owned) else {
                    continue;
                };
                let value = value.trim();
                if value.is_empty() {
                    e.remove_attr(attr);
                    continue;
                }
                if is_external(value) {
                    if value.to_ascii_lowercase().starts_with("data:") && e.name == "a" {
                        e.remove_attr(attr);
                    }
                    continue;
                }
                let full = if let Some(f) = value.strip_prefix('#') {
                    format!("{}#{}", doc.full, percent::decode(f))
                } else {
                    full_href(&doc_dir, value)
                };
                let target = if attr == "href" && matches!(e.name.as_str(), "a" | "area") {
                    link_target_of(&full)
                } else {
                    target_of(&full)
                };
                match target {
                    Some(t) if t.starts_with(&format!("{}#", doc.full)) || t == doc.full => {
                        let fragment = split_reference(&t, |p| all_paths.contains(p)).1;
                        match fragment {
                            Some(f) => e.set_attr(attr, format!("#{}", percent::encode_path(f))),
                            None => e.set_attr(attr, href_from(&out_dir, &t)),
                        }
                    }
                    Some(t) => e.set_attr(attr, href_from(&out_dir, &t)),
                    None => {
                        e.remove_attr(attr);
                        if e.name == "img" {
                            e.name = "span".into();
                            e.raw_name = "span".into();
                            e.attrs.retain(|(n, _)| n == "id" || n == "class");
                        }
                    }
                }
            }
        });
        let stylesheets: Vec<String> = doc
            .head
            .stylesheets
            .iter()
            .filter(|h| !is_external(h))
            .filter_map(|h| target_of(&full_href(&doc_dir, h)))
            .filter(|t| css_paths.contains(t.as_str()))
            .take(MAX_DOCUMENT_SHEETS)
            .map(|t| href_from(&out_dir, &t))
            .collect();
        let document = Document {
            title: doc
                .head
                .title
                .as_deref()
                .and_then(clean_value)
                .unwrap_or_else(|| title.clone()),
            lang: doc
                .head
                .lang
                .clone()
                .filter(|l| html::is_language_tag(l))
                .or_else(|| metadata.lang.clone()),
            stylesheets,
            styles: doc.head.styles.clone(),
            body_attrs: crate::mobi6::body_attributes(&doc.head.body_attrs),
            nodes,
        };
        let mut properties = Vec::new();
        if doc.has_svg {
            properties.push("svg".to_owned());
        }
        if doc.has_mathml {
            properties.push("mathml".to_owned());
        }
        converted_docs.insert(
            doc.full.clone(),
            (document.to_xhtml().into_bytes(), properties),
        );
    }

    let cover_id = metadata
        .legacy
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case("cover"))
        .map(|(_, c)| c.trim())
        .and_then(|cover| {
            ids.image.get(cover).cloned().or_else(|| {
                let is_named = names_cover_path(cover, &dir);
                items
                    .iter()
                    .find(|i| i.media_type.starts_with("image/") && is_named(&i.full))
                    .map(|i| i.id.clone())
            })
        });
    for item in &items {
        let (data, properties) = match converted_docs.remove(&item.full) {
            Some(d) => d,
            None if item.media_type == "text/css" => {
                let css_dir = directory(&item.full).to_owned();
                let keep = |u: &str| {
                    let lower = u.to_ascii_lowercase();
                    lower.starts_with("data:")
                        || lower.contains("://")
                        || all_paths.contains(&href_path(&css_dir, u))
                };
                let sheet = text_head(&files[&item.full], limits.sheet_bytes);
                let mut css = crate::css::clean_with(&decode_text_file(sheet), &keep);
                if !out_of.is_empty() {
                    let mut moved = |path: &str, fragment: Option<&str>| match out_of.get(path) {
                        Some(to) => Target::Moved((*to).to_owned(), fragment.map(str::to_owned)),
                        None => Target::Keep,
                    };
                    css = rewrite_css(&css, &item.full, &item.out, &mut moved);
                }
                (css.into_bytes(), Vec::new())
            }
            None => (files[&item.full].clone(), Vec::new()),
        };
        let fallback = item
            .fallback
            .as_ref()
            .and_then(|f| ids.item.get(f))
            .filter(|f| *f != &item.id)
            .cloned();
        package_items.push(Item {
            id: item.id.clone(),
            href: relative(&dir, &item.out),
            media_type: item.media_type.clone(),
            properties,
            fallback,
            data,
        });
    }
    metadata
        .legacy
        .retain(|(n, _)| !n.eq_ignore_ascii_case("cover"));

    let mut spine = Vec::new();
    if let Some(s) = spine_el {
        let mut in_spine: HashSet<&str> = HashSet::new();
        let mut unread_notes = 0;
        for r in s
            .descendants()
            .into_iter()
            .filter(|e| e.is_local("itemref"))
        {
            let Some(old_id) = r.attr("idref").map(str::trim) else {
                continue;
            };
            let Some(idref) = ids.page.get(old_id) else {
                if let Some(document) = unread_items.get(old_id)
                    && unread.remove(&document.to_ascii_lowercase())
                    && unread_notes < MAX_UNREAD_NOTES
                {
                    unread_notes += 1;
                    notes.push(ConversionNote::DocumentLeftOut {
                        document: clean_text(document),
                    });
                }
                continue;
            };
            if !in_spine.insert(idref.as_str()) {
                continue;
            }
            spine.push(SpineRef {
                idref: idref.clone(),
                linear: !r.attr("linear").is_some_and(|l| l.trim() == "no"),
                properties: None,
            });
        }
    }
    if !spine.iter().any(|s| s.linear)
        && let Some(first) = package_items
            .iter()
            .find(|i| i.media_type == "application/xhtml+xml")
    {
        spine.retain(|s| s.idref != first.id);
        spine.insert(
            0,
            SpineRef {
                idref: first.id.clone(),
                linear: true,
                properties: None,
            },
        );
    }

    let fix_entry = |href: &str| -> Option<String> {
        let t = link_target_of(href)?;
        Some(href_from(&dir, &t))
    };
    fn fix_entries(
        entries: Vec<TocEntry>,
        fix: &dyn Fn(&str) -> Option<String>,
        left: &mut usize,
    ) -> Vec<TocEntry> {
        let mut out = Vec::new();
        for e in entries {
            if *left == 0 {
                break;
            }
            let href = fix(&e.href);
            if href.is_some() {
                *left -= 1;
            }
            let children = fix_entries(e.children, fix, left);
            match href {
                Some(href) => out.push(TocEntry {
                    label: e.label,
                    href: percent::decode(&href),
                    children,
                }),
                None => out.extend(children),
            }
        }
        out
    }
    let mut toc = Vec::new();
    let mut page_list = Vec::new();
    // The spine can name another file by mistake: that one holds no list of an NCX.
    let ncx = [named_ncx, first_ncx]
        .into_iter()
        .flatten()
        .map(|path| (path, xml::parse(&decode_text_file(&files[path]))))
        .find(|(_, doc)| doc.find("navmap").is_some() || doc.find("pagetarget").is_some());
    if let Some((path, doc)) = ncx {
        let mut left = MAX_TOC_ENTRIES;
        toc = fix_entries(ncx_entries(&doc, path), &fix_entry, &mut left);
        page_list = ncx_pages(&doc, path)
            .into_iter()
            .filter_map(|(label, href)| Some((label, percent::decode(&fix_entry(&href)?))))
            .take(MAX_TOC_ENTRIES)
            .collect();
    }
    let mut guide = Vec::new();
    let mut landmarks = Vec::new();
    if let Some(g) = opf.find("guide") {
        for r in g
            .descendants()
            .into_iter()
            .filter(|e| e.is_local("reference"))
            .take(MAX_GUIDE_REFERENCES)
        {
            let Some(href) = r.attr("href") else { continue };
            let Some(href) = fix_entry(&full_href(&dir, href)) else {
                continue;
            };
            let href = percent::decode(&href);
            let kind = r.attr("type").unwrap_or("other").trim().to_owned();
            let title = toc_label(r.attr("title").unwrap_or(&kind));
            let landmark = match kind.to_ascii_lowercase().as_str() {
                "toc" => Some("toc"),
                "text" | "start" => Some("bodymatter"),
                "cover" => Some("cover"),
                _ => None,
            };
            if let Some(l) = landmark
                && !landmarks.iter().any(|x: &Landmark| x.kind == l)
            {
                landmarks.push(Landmark {
                    kind: l.into(),
                    label: title.clone(),
                    href: href.clone(),
                });
            }
            guide.push(GuideRef { kind, title, href });
        }
    }
    // An OEB package has no NCX. The table-of-contents page that its guide names need not be in the
    // spine.
    let guide_toc = opf.find("guide").and_then(|g| {
        g.descendants()
            .into_iter()
            .filter(|e| e.is_local("reference"))
            .find(|r| {
                r.attr("type")
                    .is_some_and(|t| t.trim().eq_ignore_ascii_case("toc"))
            })
            .and_then(|r| r.attr("href"))
            .and_then(|h| target_of(&full_href(&dir, h)))
    });
    if toc.is_empty()
        && kind == Kind::Oeb
        && let Some(target) = guide_toc
        && let page = split_reference(&target, |p| all_paths.contains(p)).0
        && let Some((item, converted)) = items
            .iter()
            .zip(&package_items)
            .find(|(item, _)| item.full == page)
    {
        let entries = toc_page(&item.out, &converted.data, MAX_TOC_ENTRIES);
        let mut left = MAX_TOC_ENTRIES;
        toc = fix_entries(entries, &fix_entry, &mut left);
    }

    let mut extra_files = Vec::new();
    if let Some((name, data)) = lookup(&files, "META-INF/encryption.xml") {
        extra_files.push((name.clone(), data.clone()));
    }
    let page_progression = spine_el
        .and_then(|s| s.attr("page-progression-direction"))
        .map(|p| p.trim().to_ascii_lowercase())
        .filter(|p| matches!(p.as_str(), "ltr" | "rtl"));
    Ok(Package {
        dir,
        opf_name,
        metadata,
        items: package_items,
        overlays: Vec::new(),
        spine,
        toc,
        landmarks,
        page_list,
        guide,
        cover: cover_id,
        extra_files,
        page_progression,
    })
}

fn toc_page(path: &str, data: &[u8], max_entries: usize) -> Vec<TocEntry> {
    let src = decode_text_file(data);
    let mut out = Vec::new();
    let mut link: Option<(String, String)> = None;
    for token in ryn_formats::Tokenizer::new(&src) {
        if out.len() >= max_entries {
            break;
        }
        match token {
            ryn_formats::Token::Start { name, attrs, .. } if local_name(name) == "a" => {
                if let Some((_, h)) = attrs.iter().find(|(n, _)| local_name(n) == "href") {
                    link = Some((String::new(), h.clone()));
                }
            }
            ryn_formats::Token::End { name } if local_name(name) == "a" => {
                if let Some((label, h)) = link.take() {
                    let label = toc_label(&label);
                    if label.is_empty() || is_external(&h) {
                        continue;
                    }
                    let href = match h.strip_prefix('#') {
                        Some(f) => format!("{path}#{}", percent::decode(f)),
                        None => full_href(path, &h),
                    };
                    out.push(TocEntry {
                        label,
                        href,
                        children: Vec::new(),
                    });
                }
            }
            ryn_formats::Token::Text(t) => {
                if let Some((label, _)) = &mut link {
                    label.push_str(&t);
                }
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
#[path = "opf_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "opf_bad_packages_tests.rs"]
mod opf_bad_packages_tests;

#[cfg(test)]
#[path = "opf_linear_lookups_tests.rs"]
mod opf_linear_lookups_tests;

#[cfg(test)]
#[path = "opf_unlisted_entries_tests.rs"]
mod opf_unlisted_entries_tests;

#[cfg(test)]
#[path = "opf_hostile_packages_tests.rs"]
mod opf_hostile_packages_tests;

#[cfg(test)]
#[path = "opf_encryption_flood_tests.rs"]
mod opf_encryption_flood_tests;

#[cfg(test)]
#[path = "opf_encrypted_files_tests.rs"]
mod opf_encrypted_files_tests;

#[cfg(test)]
#[path = "opf_written_names_tests.rs"]
mod opf_written_names_tests;

#[cfg(test)]
#[path = "opf_manifest_lookups_tests.rs"]
mod opf_manifest_lookups_tests;

#[cfg(test)]
#[path = "opf_rootfiles_tests.rs"]
mod opf_rootfiles_tests;
