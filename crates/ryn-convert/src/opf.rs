//! Converts an EPUB 2 book or an OEB 1.x package to EPUB 3.
//!
//! Every file keeps its path, so a highlight anchor (a chapter path and canonical-text
//! offsets) made in one file of the file group is valid in the other. Images, fonts, and
//! style sheets keep their bytes. The unique identifier stays, because font obfuscation
//! depends on it. The package document becomes an EPUB 3 package document, each content
//! document becomes valid EPUB 3 XHTML with the same canonical text, and the book gets a
//! navigation document and a new NCX made from the old NCX (EPUB 2) or from the table of
//! contents page that the guide names (OEB).

use ryn_api::conversion::ConversionNote;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Read;

use ryn_formats::refs::{Target, rewrite_css};
use ryn_formats::{
    MAX_METADATA_LIST, Token, Tokenizer, clean_archive_path, decode_text_file, is_language_code,
    local_name, resolve_href, twin_path,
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

/// The largest file of a package that the converter reads.
const MAX_ENTRY: u64 = 256 * 1024 * 1024;

/// The most bytes that the files of a package may take together after inflation. The
/// largest EPUB of `corpus/` is 18 MB; a book with many large images stays far below
/// 1 GiB. The limit refuses a ZIP bomb, also one whose entries share one compressed
/// stream, before it takes the memory of the Mac.
const MAX_TOTAL: u64 = 1024 * 1024 * 1024;

/// The most entries of a package. The EPUBs of `corpus/` have at most a few hundred
/// files; the format of a ZIP without ZIP64 allows 65,535.
const MAX_FILES: usize = 100_000;

/// The most bytes of one content document that the converter parses. The largest
/// document of the EPUB files of `corpus/` has about 1.1 MB. A longer document is cut at
/// the limit, and the rest of its text is left out.
const MAX_DOCUMENT_BYTES: usize = 32 * 1024 * 1024;

/// The most tokens that make a node (`html::parse_within`) of one content document. The
/// largest document of `corpus/` has about 76,000. A node of the tree takes some hundred
/// bytes, so a document of 25 million short paragraphs would take gigabytes. A document
/// with more is cut at the limit.
const MAX_DOCUMENT_NODES: usize = 200_000;

/// The most tokens that make a node over all content documents of one book. The EPUB 2
/// book of `corpus/` with the most has about 90,000 (The Book of Household Management).
/// After the limit, each further document is empty.
const MAX_BOOK_NODES: usize = 1_000_000;

/// The most bytes of one style sheet that the converter cleans. The CSS cleaner keeps
/// 4 bytes for each character. The largest style sheet of the real books of `corpus/`
/// has about 16 KB; the reader reads at most 16 MiB of CSS (`MAX_CSS_BYTES` of
/// `ryn-reader`). A longer sheet is cut at the limit, and an unclosed rule at the cut is
/// dropped.
const MAX_SHEET_BYTES: usize = 16 * 1024 * 1024;

/// The most style sheets that one content document links. A real document links one to
/// three. The links after the limit are dropped.
const MAX_DOCUMENT_SHEETS: usize = 64;

/// The algorithms of font obfuscation. Any other encryption is DRM.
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

/// The Dublin Core elements that name the book, its people, and its kind: they keep the
/// clean text rule (`ryn_parse::clean`). The description and the rights are text of the
/// book.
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

/// A ZIP archive of a package in which each name names the first entry of that name
/// (`ryn_formats::open_zip`).
type Archive<'a> = zip::ZipArchive<ryn_formats::FirstEntries<std::io::Cursor<&'a [u8]>>>;

/// The files of a ZIP archive, by full path.
pub fn read_zip(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, ConvertError> {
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
        // A symbolic link is no file of the book.
        if file.is_dir() || ryn_formats::is_link_entry(&file) {
            continue;
        }
        let name = file.name().to_owned();
        let data = read_counted(&mut file, &name, &mut total)?;
        files.insert(name, data);
    }
    Ok(files)
}

/// Reads one file of a package: at most `MAX_ENTRY` bytes, and at most what `MAX_TOTAL`
/// leaves after `total`. `total` grows by the bytes that the read gives.
fn read_counted(file: impl Read, name: &str, total: &mut u64) -> Result<Vec<u8>, ConvertError> {
    // Read at most one byte more than the entry and the whole package may still take.
    let room = MAX_ENTRY.min(MAX_TOTAL.saturating_sub(*total));
    let mut data = Vec::new();
    file.take(room + 1)
        .read_to_end(&mut data)
        // Not UI text: a detail of the converter, for developers.
        .map_err(|e| ConvertError::corrupt(format!("ZIP entry {name}: {e}")))?;
    if data.len() as u64 > MAX_ENTRY {
        // Not UI text: a detail of the converter, for developers.
        return Err(ConvertError::Unsupported(format!("{name} is too large")));
    }
    *total += data.len() as u64;
    if *total > MAX_TOTAL {
        return Err(ConvertError::Unsupported(
            // Not UI text: a detail of the converter, for developers.
            "the files of the package are too large".into(),
        ));
    }
    Ok(data)
}

/// The entries of a ZIP archive by the path that the converter gives each one
/// ([`ryn_formats::archive_path`]), with the index of the entry. So no path of the
/// converted book starts with `/`, names a drive, holds `\`, or climbs out of the book.
/// A folder, an entry whose path is empty, and an entry whose path an earlier entry
/// already has are left out.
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
        if !path.is_empty() {
            paths.entry(path).or_insert(index);
        }
    }
    paths
}

/// The path in the archive that `href`, a reference in a file of the folder `dir`, names,
/// as [`entry_paths`] gives the paths: `\` counts as `/`, and the path never leaves the
/// book.
fn href_path(dir: &str, href: &str) -> String {
    ryn_formats::archive_path(&resolve_href(dir, &href.replace('\\', "/")))
}

/// The path of the file that the manifest item with the `href` names, in the folder of
/// the package `dir` ([`href_path`]). `None` if the escapes of the path decode to bytes
/// that are not UTF-8 (`%FF`): a lossy decode gives U+FFFD, and an entry with that name
/// could take the place of the file.
fn item_path(dir: &str, href: &str) -> Option<String> {
    let href = href.trim();
    let path = href.split(['#', '?']).next().unwrap_or_default();
    std::str::from_utf8(&percent::decode_marked(path.as_bytes(), b'%')).ok()?;
    Some(href_path(dir, href))
}

/// The first part of the text file `bytes`, at most `limit` bytes: all of it if it is
/// shorter. The cut does not split a character of UTF-8, or a unit of UTF-16 after a
/// byte order mark, so the text still decodes as before (`decode_text_file`).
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

/// The files of a package that [`convert`] uses, by their path ([`entry_paths`]): the
/// files of `META-INF/`, the package document, each file that the manifest names, in any
/// ASCII case, and each other file with the extension of an image or a font
/// ([`may_be_unlisted_resource`]), which a chapter can show although the manifest forgot
/// it. The other entries are not decompressed: no part of the book names them, so a large
/// entry that the manifest does not list takes no memory. An archive
/// whose files of the manifest give more than `MAX_TOTAL` bytes together in their headers
/// is refused before they are read.
///
/// The container, the package document, and the other files of `META-INF/` must read.
/// A file of the manifest that does not read (a size over `MAX_ENTRY`, a wrong checksum,
/// a broken stream, a false size) is left out, and the book keeps its other files. Each
/// read takes the bytes that it decompressed from `MAX_TOTAL`, also a read that fails.
pub(crate) fn read_listed(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, ConvertError> {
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
    // The paths of the files without their bytes, as `classify` makes them. The
    // container and the package document get their bytes first, for the manifest.
    let mut files: BTreeMap<String, Vec<u8>> = entries
        .keys()
        .map(|path| (path.clone(), Vec::new()))
        .collect();
    let mut reads = Reads::default();
    if let Some((container, _)) = lookup(&files, "META-INF/container.xml") {
        let container = container.clone();
        reads.part(&mut zip, &entries, &mut files, &container)?;
    }
    // The paths that the conversion uses, in ASCII lowercase.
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
    // The sizes that the headers give. An entry over `MAX_ENTRY` is not read, so it does
    // not count.
    let mut declared: u64 = 0;
    for name in &names {
        let size = entries
            .get(name)
            .and_then(|&index| zip.by_index(index).ok().map(|file| file.size()));
        if let Some(size) = size.filter(|&size| size <= MAX_ENTRY) {
            declared = declared.saturating_add(size);
        }
    }
    if declared > MAX_TOTAL {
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
    // The images and the fonts that the manifest forgot ([`unlisted_resources`]): an entry
    // with the extension of one. Such an entry that does not read is left out, and so is
    // one whose header gives a size over what `MAX_TOTAL` leaves.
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
        if size.is_none_or(|size| size > MAX_TOTAL.saturating_sub(reads.total)) {
            continue;
        }
        reads.item(&mut zip, &entries, &mut files, &name)?;
    }
    files.retain(|name, _| reads.read.contains(name));
    Ok(files)
}

/// The files that [`read_listed`] read, and the bytes that its reads decompressed.
#[derive(Default)]
struct Reads {
    /// The files that read.
    read: HashSet<String>,
    /// The files that a read tried, also those that did not read.
    tried: HashSet<String>,
    total: u64,
}

/// What [`Reads::read`] gives for one file.
enum EntryRead {
    /// A read of the file was tried before.
    Tried,
    Bytes(Vec<u8>),
    /// The file does not read, for this reason.
    Broken(ConvertError),
}

impl Reads {
    /// Reads the part `name` of the package into `files`, once: the container, the
    /// package document, or another file of `META-INF/`. A part that does not read is an
    /// error of the book.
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

    /// Reads the file `name` of the manifest into `files`, once. A file that does not
    /// read is left out.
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

    /// Reads the file `name`, if no read of it was tried before. A file whose header
    /// gives a size over `MAX_ENTRY` is not decompressed. The read stops one byte after
    /// `MAX_ENTRY` and one byte after what `MAX_TOTAL` leaves, because a header can give
    /// a false size. The error: the reads together passed `MAX_TOTAL`.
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
        // A symbolic link is no file of the book: its data is the path that it names.
        if ryn_formats::is_link_entry(&file) {
            // Not UI text: a detail of the converter, for developers.
            return corrupt(format!("ZIP entry {name} is a symbolic link"));
        }
        if file.size() > MAX_ENTRY {
            return Ok(EntryRead::Broken(too_large()));
        }
        let room = MAX_ENTRY.min(MAX_TOTAL.saturating_sub(self.total));
        let mut data = Vec::new();
        let read = file.take(room + 1).read_to_end(&mut data);
        self.total = self.total.saturating_add(data.len() as u64);
        if self.total > MAX_TOTAL {
            return Err(ConvertError::Unsupported(
                // Not UI text: a detail of the converter, for developers.
                "the files of the package are too large".into(),
            ));
        }
        if let Err(e) = read {
            // Not UI text: a detail of the converter, for developers.
            return corrupt(format!("ZIP entry {name}: {e}"));
        }
        if data.len() as u64 > MAX_ENTRY {
            return Ok(EntryRead::Broken(too_large()));
        }
        // The read grows its buffer by doubling: a file of 24 MiB holds 32 MiB until the
        // book is written.
        data.shrink_to_fit();
        Ok(EntryRead::Bytes(data))
    }
}

/// The bytes of the entry `index` of a ZIP archive, if it reads and is at most
/// `MAX_ENTRY` bytes.
fn read_entry(zip: &mut Archive<'_>, index: usize) -> Option<Vec<u8>> {
    let mut file = zip.by_index(index).ok()?;
    if ryn_formats::is_link_entry(&file) {
        return None;
    }
    let mut data = Vec::new();
    (&mut file)
        .take(MAX_ENTRY + 1)
        .read_to_end(&mut data)
        .ok()?;
    (data.len() as u64 <= MAX_ENTRY).then_some(data)
}

/// The extensions of the files that [`read_listed`] reads although the manifest does not
/// list them: images and fonts ([`unlisted_resources`]).
const UNLISTED_EXTENSIONS: [&str; 9] = [
    "jpg", "jpeg", "png", "gif", "webp", "ttf", "otf", "woff", "woff2",
];

/// Whether the file at `path` can be an image or a font that the manifest forgot: a file
/// with the extension of one ([`UNLISTED_EXTENSIONS`]), outside `META-INF/` and
/// `__MACOSX/`.
fn may_be_unlisted_resource(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    !lower.starts_with("meta-inf/")
        && !lower.split('/').any(|part| part == "__macosx")
        && lower
            .rsplit_once('.')
            .is_some_and(|(_, ext)| UNLISTED_EXTENSIONS.contains(&ext))
}

/// The files of the archive that are images or fonts by their extension
/// ([`may_be_unlisted_resource`]) and by their bytes, and that no item of the manifest
/// lists, in path order. `listed` holds the lowercase full paths of the items. A chapter
/// can show such a file although the package file forgot to list it, so a conversion, a
/// merge, and a split keep it.
pub(crate) fn unlisted_resources<'a>(
    files: &'a BTreeMap<String, Vec<u8>>,
    listed: &HashSet<String>,
) -> Vec<(&'a String, &'a Vec<u8>)> {
    files
        .iter()
        .filter(|(path, data)| {
            may_be_unlisted_resource(path)
                && !listed.contains(&path.to_ascii_lowercase())
                && (ryn_formats::image_extension(data).is_some() || font_media_type(data).is_some())
        })
        .collect()
}

/// Finds a file by its full path, also with other ASCII case.
pub(crate) fn lookup<'a>(
    files: &'a BTreeMap<String, Vec<u8>>,
    path: &str,
) -> Option<(&'a String, &'a Vec<u8>)> {
    files
        .get_key_value(path)
        .or_else(|| files.iter().find(|(k, _)| k.eq_ignore_ascii_case(path)))
}

/// An index of the paths of an archive by lowercase path, for many lookups in other
/// ASCII case. [`lookup`] searches all paths for each lookup in other case. The index
/// stays valid while the set of paths does not change.
#[derive(Debug, Default)]
pub(crate) struct Paths {
    lower: HashMap<String, String>,
}

impl Paths {
    pub(crate) fn new(files: &BTreeMap<String, Vec<u8>>) -> Self {
        let mut lower = HashMap::new();
        // The first path in order wins, as in `lookup`.
        for k in files.keys() {
            lower
                .entry(k.to_ascii_lowercase())
                .or_insert_with(|| k.clone());
        }
        Paths { lower }
    }

    /// The same result as [`lookup`] in `files`, the files that the index was made of.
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

/// The path of the package document: the container's root file, else the package file
/// that `ryn_formats::package_file` chooses, as the reader of the metadata chooses it.
pub fn opf_path(files: &BTreeMap<String, Vec<u8>>) -> Option<String> {
    if let Some((_, container)) = lookup(files, "META-INF/container.xml") {
        let doc = xml::parse(&decode_text_file(container));
        if let Some(path) = doc
            .descendants()
            .into_iter()
            .filter(|e| e.local() == "rootfile")
            .find_map(|e| e.attr("full-path"))
        {
            let path = href_path("", path);
            if lookup(files, &path).is_some() {
                return Some(path);
            }
        }
    }
    ryn_formats::package_file(files.keys().map(String::as_str)).map(str::to_owned)
}

/// The OEB version in the DOCTYPE of a package document, for example `1.0.1` for
/// `+//ISBN 0-9673008-1-9//DTD OEB 1.0.1 Package//EN`.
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

/// What kind of package a ZIP file holds: `(kind, version)`. The EPUB version is the
/// `version` of the package element; the OEB version comes from the DOCTYPE.
///
/// It inflates only `META-INF/container.xml` and the package document, not the whole
/// package: [`read_listed`] refuses a package that is too large in [`convert`], with its own
/// reason, and an EPUB 3 book is never inflated here.
pub fn classify(bytes: &[u8]) -> Option<(Kind, String)> {
    let mut zip = ryn_formats::open_zip(std::io::Cursor::new(bytes)).ok()?;
    // The paths of the files, as `read_listed` gives them, without their bytes. Only the
    // container and the package document get their bytes below.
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
    if !is_epub {
        // A package without an EPUB container and without an OEB DOCTYPE: OEB if it
        // uses the OEB metadata block.
        if doc.find("dc-metadata").is_some() {
            return Some((Kind::Oeb, "unknown".into()));
        }
    }
    Some((Kind::Epub2, version))
}

/// Raises an error if the book has DRM: a `rights.xml`, or encryption other than font
/// obfuscation.
pub(crate) fn check_drm(files: &BTreeMap<String, Vec<u8>>) -> Result<(), ConvertError> {
    if lookup(files, "META-INF/rights.xml").is_some() {
        return Err(ConvertError::Drm);
    }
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

/// The most tokens of `META-INF/encryption.xml` that [`encryption_algorithms`] and
/// [`encrypted_files`] read. A real file has a few elements for each font of the book.
pub(crate) const MAX_ENCRYPTION_TOKENS: usize = 400_000;

/// The text of `META-INF/encryption.xml`, borrowed if it is UTF-8 without a byte order
/// mark.
fn encryption_text(enc: &[u8]) -> std::borrow::Cow<'_, str> {
    match std::str::from_utf8(enc) {
        Ok(text) if ryn_parse::bytes::after_utf8_bom(enc).is_none() => {
            std::borrow::Cow::Borrowed(text)
        }
        _ => std::borrow::Cow::Owned(decode_text_file(enc)),
    }
}

/// The value of the attribute `name` (a local name in ASCII lowercase) of a start tag.
fn tag_attr(attrs: Vec<(&str, String)>, name: &str) -> Option<String> {
    attrs
        .into_iter()
        .find(|(attr, _)| local_name(attr) == name)
        .map(|(_, value)| value)
}

/// The algorithm of each `EncryptionMethod` of `META-INF/encryption.xml`, in the order of
/// the file. The read streams the tokens and builds no tree, and it stops after
/// `MAX_ENCRYPTION_TOKENS` tokens: a file of millions of empty elements costs no memory for
/// its elements and little time.
pub(crate) fn encryption_algorithms(enc: &[u8]) -> Vec<String> {
    let text = encryption_text(enc);
    Tokenizer::new(&text)
        .take(MAX_ENCRYPTION_TOKENS)
        .filter_map(|token| match token {
            Token::Start { name, attrs, .. } if local_name(name) == "encryptionmethod" => {
                tag_attr(attrs, "algorithm")
            }
            _ => None,
        })
        .collect()
}

/// A file that `META-INF/encryption.xml` names: the algorithm of the first
/// `EncryptionMethod` and the URI of the first `CipherReference` of one `EncryptedData`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EncryptedFile {
    pub algorithm: String,
    pub uri: String,
}

/// An open `EncryptedData`: its algorithm and its URI, if it has them yet.
type OpenEncryptedData = (Option<String>, Option<String>);

/// The files that `META-INF/encryption.xml` names: one for each `EncryptedData` with an
/// algorithm and a URI, in the order of the ends of the elements. The read streams the
/// tokens as [`encryption_algorithms`] does: it builds no tree, reads each element once,
/// and stops after `MAX_ENCRYPTION_TOKENS` tokens. An `EncryptedData` inside another one
/// has its own method and reference.
pub(crate) fn encrypted_files(enc: &[u8]) -> Vec<EncryptedFile> {
    fn close(data: OpenEncryptedData, files: &mut Vec<EncryptedFile>) {
        if let (Some(algorithm), Some(uri)) = data {
            files.push(EncryptedFile { algorithm, uri });
        }
    }
    let text = encryption_text(enc);
    // The open `EncryptedData` elements, the innermost last.
    let mut open: Vec<OpenEncryptedData> = Vec::new();
    let mut files = Vec::new();
    for token in Tokenizer::new(&text).take(MAX_ENCRYPTION_TOKENS) {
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
    // The elements that the file or the limit leaves open.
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

/// The IDs that [`item_id`] gave, and for each base the last number that it tried.
#[derive(Default)]
struct UsedIds {
    used: HashSet<String>,
    next: HashMap<String, usize>,
}

/// The path in the converted book of the file `actual` of the archive. `taken` holds the
/// paths of the converted book in ASCII lowercase, and `kept` the lowercase paths that an
/// item already has; both get the new path.
///
/// Two entries whose paths differ only in case are two files: the second one gets a path
/// of its own, so that a copy to a file system that ignores case keeps both.
/// A path that is not clean gets the clean path, or a twin of it if another file has
/// that path: no name of a file of the converted book hides letters or breaks a line
/// (`clean_archive_path`).
fn out_path(actual: &str, taken: &mut HashSet<String>, kept: &mut HashSet<String>) -> String {
    let clean = clean_archive_path(actual);
    if clean == actual && kept.insert(actual.to_ascii_lowercase()) {
        actual.to_owned()
    } else if clean != actual && !taken.contains(&clean.to_ascii_lowercase()) {
        taken.insert(clean.to_ascii_lowercase());
        kept.insert(clean.to_ascii_lowercase());
        clean
    } else {
        let out = twin_path(&clean, taken);
        taken.insert(out.to_ascii_lowercase());
        kept.insert(out.to_ascii_lowercase());
        out
    }
}

/// A valid XML ID for a manifest item.
fn item_id(id: &str, ids: &mut UsedIds) -> String {
    let mut out: String = id
        .trim()
        .chars()
        .map(|c| if is_name_char(c) { c } else { '_' })
        .collect();
    if !out.starts_with(|c: char| c.is_alphabetic() || c == '_') {
        out.insert_str(0, "id-");
    }
    let base = out.clone();
    // Each ID of the form `{base}-{k}` for k up to the stored number is in use, so the
    // search goes on from there: many items with one ID take linear time.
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
    /// The path of the file in the archive.
    full: String,
    /// The path of the file in the converted book: `full`, or the new path of a twin.
    out: String,
    media_type: String,
    fallback: Option<String>,
}

/// The new ID of each item by its ID in the manifest. If items share an ID, the first one
/// counts. A page and its image can share an ID by mistake, so the spine takes the first
/// page of an ID, and the cover its first image.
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
    // The values of each Dublin Core name that the book keeps.
    let mut counts: HashMap<String, usize> = HashMap::new();
    // The elements of the metadata block in document order, each with a flag: whether
    // an ancestor took the text of its subtree as a value. Such an element gives no
    // value of its own, because its text is already in the value of the ancestor. So
    // each text node goes into one value at most, also in a deep tree.
    // A `meta` element with a name and a content takes no text, so the elements after an
    // unclosed `<meta ...>` still count.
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
            // The unique identifier keeps its value: the obfuscation of the fonts
            // depends on it.
            uid = Some((value, scheme));
            continue;
        }
        // A name of the book keeps the clean text rule: the library,
        // the reader, and an e-reader show it. A value of only removed characters is no
        // value. A language must be a language tag: the writers put it into attributes
        // and into the records of a MOBI file. Each name keeps at most
        // `MAX_METADATA_LIST` values, as the reader of the metadata keeps them.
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
    // EPUB 3 allows one date: the one that Readwyn reads as the publication date.
    let date = dates
        .iter()
        .find(|(event, _)| {
            event
                .as_deref()
                .is_none_or(|ev| ev.to_ascii_lowercase().contains("publication"))
        })
        .or(dates.first());
    if let Some((_, value)) = date {
        dc.push(Dc::new("date", value.clone()));
    }
    let (uid, uid_scheme) = match uid {
        Some((v, s)) => (v, s),
        None => {
            // No identifier is the unique identifier: the first identifier is.
            match dc.iter().position(|d| d.name == "identifier") {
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
            }
        }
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

/// The navigation points of an NCX, nested, with hrefs as full paths.
fn ncx_entries(ncx: &XmlElement, base: &str) -> Vec<TocEntry> {
    fn points(e: &XmlElement, base: &str) -> Vec<TocEntry> {
        e.elements()
            .filter(|c| c.local() == "navpoint")
            .map(|p| {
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
                TocEntry {
                    label: toc_label(&label),
                    href: full_href(base, src),
                    children: points(p, base),
                }
            })
            .collect()
    }
    ncx.find("navmap")
        .map(|m| points(m, base))
        .unwrap_or_default()
}

/// The page targets of an NCX: `(label, full href)`. A page target inside another page
/// target is not one: the walk does not enter a page target, so each node is read for
/// one page target at most, also in a deep tree.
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
        .collect()
}

/// An href as a full path in the archive with its fragment: `path#fragment`, decoded.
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

/// A label of the table of contents, a page, or a landmark under the clean text rule,
/// with its white space folded to single spaces.
fn toc_label(text: &str) -> String {
    clean_text(text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// `base` is a folder (ending in `/`) or a file path.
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

/// A converted content document before its links are fixed.
struct Converted {
    full: String,
    nodes: Vec<Node>,
    head: html::Head,
    ids: HashSet<String>,
    id_map: HashMap<String, String>,
    has_svg: bool,
    has_mathml: bool,
}

/// Converts the package `bytes`, without the notes of [`convert_noting`].
pub fn convert(bytes: &[u8], kind: Kind) -> Result<Package, ConvertError> {
    convert_noting(bytes, kind, &mut Vec::new())
}

/// Converts the package `bytes`. Each cut of a content document at a limit adds a note to
/// `notes` that names the document (`Conversion::notes`): the core keeps the notes, and
/// Library health shows the book as converted in part.
pub fn convert_noting(
    bytes: &[u8],
    kind: Kind,
    notes: &mut Vec<ryn_api::conversion::ConversionNote>,
) -> Result<Package, ConvertError> {
    let files = read_listed(bytes)?;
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
    // The index in `items` of each file: a manifest can list a file under many IDs.
    let mut item_of_file: HashMap<&str, usize> = HashMap::new();
    // The paths of the converted book in ASCII lowercase: the paths of the archive, and
    // the new path of each twin.
    let mut taken: HashSet<String> = files.keys().map(|k| k.to_ascii_lowercase()).collect();
    // The lowercase paths that an item of the converted book has.
    let mut kept: HashSet<String> = HashSet::new();
    // The files that the writer adds have their names before each item.
    let opf_out = format!("{dir}{opf_name}");
    for own in OWN_FILES.into_iter().chain([opf_out.as_str()]) {
        taken.insert(own.to_ascii_lowercase());
        kept.insert(own.to_ascii_lowercase());
    }
    let mut first_ncx = None;
    if let Some(manifest) = opf.find("manifest") {
        // An unclosed `item` tag of a package written by hand holds the next items: each
        // item of the manifest counts, at any depth.
        for e in manifest
            .descendants()
            .into_iter()
            .filter(|e| e.is_local("item"))
        {
            let Some(full) = e.attr("href").and_then(|href| item_path(&dir, href)) else {
                continue;
            };
            let Some((actual, data)) = paths.get(&files, &full) else {
                continue;
            };
            let old_id = e.attr("id").unwrap_or_default();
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
            let out = out_path(actual, &mut taken, &mut kept);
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
                // A document that holds an image, an archive, or other binary bytes is
                // no document: an image stays as an image, out of the
                // spine, and other bytes are left out.
                if ryn_formats::image_extension(data).is_none() {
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
    // An image or a font of the archive that the manifest forgot.
    let listed: HashSet<String> = seen_paths.iter().map(|p| p.to_ascii_lowercase()).collect();
    for (path, data) in unlisted_resources(&files, &listed) {
        items.push(SourceItem {
            id: item_id("file", &mut used_ids),
            full: path.clone(),
            out: out_path(path, &mut taken, &mut kept),
            media_type: media_type(path, data),
            fallback: None,
        });
    }
    // The new path of each twin, by its path in the archive.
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
    // The tokens that the documents of the book may still parse (`MAX_BOOK_NODES`).
    let mut node_budget = MAX_BOOK_NODES;
    for item in items
        .iter()
        .filter(|i| i.media_type == "application/xhtml+xml")
    {
        // A document over `MAX_DOCUMENT_BYTES`, `MAX_DOCUMENT_NODES`, or what is left of
        // `MAX_BOOK_NODES` keeps its first part.
        let bytes = files.get(&item.full).map_or(&[][..], Vec::as_slice);
        let source = decode_text_file(text_head(bytes, MAX_DOCUMENT_BYTES));
        let within = html::parse_within(&source, MAX_DOCUMENT_NODES.min(node_budget));
        drop(source);
        if bytes.len() > MAX_DOCUMENT_BYTES {
            notes.push(ConversionNote::DocumentTooLarge {
                document: item.full.clone(),
            });
        } else if within.cut && node_budget < MAX_DOCUMENT_NODES {
            notes.push(ConversionNote::BookTooComplex {
                document: item.full.clone(),
            });
        } else if within.cut {
            notes.push(ConversionNote::DocumentTooComplex {
                document: item.full.clone(),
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
    // The trees of the documents, apart from the rest of `converted`, which the lookups
    // of the links read: each tree is changed once, without a copy.
    let bodies: Vec<Vec<Node>> = converted
        .iter_mut()
        .map(|c| std::mem::take(&mut c.nodes))
        .collect();
    let all_paths: HashSet<String> = items.iter().map(|i| i.full.clone()).collect();
    // The paths of the items by lowercase path. Twins have one lowercase path: the first
    // item of the manifest gets a link in other case.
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
    // Resolves a full `path#fragment` to a valid full target, or `None` if it is
    // missing. The fragment goes through the target's ID map.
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
    // The content documents of the spine. A hyperlink, a table-of-contents entry, or a
    // landmark may only name one of these.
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
        // A twin has its new path in the converted book.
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
        // The folder of the document in the converted book: a path that is not clean can
        // get another folder (`clean_archive_path`). Its links are written from there.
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
        // At most `MAX_DOCUMENT_SHEETS` style sheets: each later step reads each sheet
        // that a document links.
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

    // The cover: the image item whose ID `<meta name="cover">` names, else the first image
    // item whose path is the content. A path that only ends with the content (for
    // example `rear-cover.jpg` for `cover.jpg`) is another image.
    let cover_id = metadata
        .legacy
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case("cover"))
        .map(|(_, c)| c.trim())
        .and_then(|cover| {
            ids.image.get(cover).cloned().or_else(|| {
                items
                    .iter()
                    .filter(|i| i.media_type.starts_with("image/"))
                    .find(|i| {
                        i.full == cover
                            || i.full == resolve_href(&dir, cover)
                            || i.full.ends_with(&format!("/{cover}"))
                    })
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
                // A sheet over `MAX_SHEET_BYTES` keeps its first part.
                let sheet = text_head(&files[&item.full], MAX_SHEET_BYTES);
                let mut css = crate::css::clean_with(&decode_text_file(sheet), &keep);
                // A file with a new path (a twin, a path that is not clean) gets its new
                // path in the sheet, and the sheet at its new path keeps its links.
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
        for r in s
            .descendants()
            .into_iter()
            .filter(|e| e.is_local("itemref"))
        {
            let Some(idref) = r.attr("idref").and_then(|i| ids.page.get(i.trim())) else {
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
    /// The entries whose target is a document of the spine, at most `left` in all, in the
    /// order of the table of contents (`MAX_TOC_ENTRIES`). An entry
    /// without such a target gives its place to its children.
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
    // The NCX that the spine names, else the first one of the manifest. The spine can name
    // another file by mistake: that one holds no list of an NCX.
    let ncx = [named_ncx, first_ncx]
        .into_iter()
        .flatten()
        .map(|path| (path, xml::parse(&decode_text_file(&files[path]))))
        .find(|(_, doc)| doc.find("navmap").is_some() || doc.find("pagetarget").is_some());
    if let Some((path, doc)) = ncx {
        let mut left = MAX_TOC_ENTRIES;
        toc = fix_entries(ncx_entries(&doc, path), &fix_entry, &mut left);
        // The page list keeps at most as many entries as the table of contents.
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
    // An OEB package has no NCX: the links of the table-of-contents page that its guide
    // names (a page that need not be in the spine) are the entries.
    let raw_toc_page = opf.find("guide").and_then(|g| {
        g.descendants()
            .into_iter()
            .filter(|e| e.is_local("reference"))
            .find(|r| {
                r.attr("type")
                    .is_some_and(|t| t.trim().eq_ignore_ascii_case("toc"))
            })
            .and_then(|r| r.attr("href"))
            .map(|h| relative(&dir, &full_href(&dir, h)))
    });
    if toc.is_empty()
        && kind == Kind::Oeb
        && let Some(page) = raw_toc_page
    {
        let entries = toc_page(&package_items, &dir, &page)
            .into_iter()
            .map(|e| TocEntry {
                href: format!("{dir}{}", e.href),
                ..e
            })
            .collect();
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

/// The links of a table-of-contents page as entries. `href` is relative to the package
/// folder `dir`.
fn toc_page(items: &[Item], dir: &str, href: &str) -> Vec<TocEntry> {
    let (path, _) = href.split_once('#').unwrap_or((href, ""));
    let Some(item) = items.iter().find(|i| i.href == path) else {
        return Vec::new();
    };
    let page_dir = directory(&item.href).to_owned();
    let src = decode_text_file(&item.data);
    let mut out = Vec::new();
    let mut link: Option<(String, String)> = None;
    for token in ryn_formats::Tokenizer::new(&src) {
        // At most `MAX_TOC_ENTRIES` links.
        if out.len() >= MAX_TOC_ENTRIES {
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
                    let full = if let Some(f) = h.strip_prefix('#') {
                        format!("{}#{f}", item.href)
                    } else {
                        full_href(&page_dir, &h)
                    };
                    out.push(TocEntry {
                        label,
                        href: percent::decode(&full),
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
    let _ = dir;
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
