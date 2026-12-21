//! Access to the entries of a comic archive: ZIP (CBZ), TAR (CBT), and 7z (CB7).
//!
//! A ZIP or TAR archive reads each entry where it is. A 7z archive decompresses its
//! entries in passes in their stored order: a solid block decodes only from its start.
//!
//! Every read of a whole entry stops after the size that the archive declares for it,
//! and fails if the entry gives more: a crafted entry cannot decompress without end.

use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use ryn_api::Format;
use sevenz_rust2::{BlockDecoder, Password};

use super::image::{image_size, size_from_reader};
use super::info::parse_comic_info;
use super::order::{
    choose_comic_info, comic_info_before, is_comic_info_name, is_page_name, natural_order,
    normalize_entry_name,
};
use super::zip_source::{ZipSource, open_archive};
use super::{
    MAX_ARCHIVE_BYTES, MAX_COMPRESSION_RATIO, MAX_PAGE_BYTES, RATIO_SLACK_BYTES, kept_and_cover,
    page_entries,
};
use crate::FormatError;
use crate::image_end::{CutAtImageEnd, cut_at_image_end};

/// The most bytes of `ComicInfo.xml` that the reader reads.
const INFO_LIMIT: u64 = 16 * 1024 * 1024;

/// The most bytes of the name of a TAR entry that a header extension (a GNU long name or
/// a PAX record) gives. A longer name is not read: the entry keeps the name of its own
/// header (`docs/security.md`).
pub(crate) const MAX_TAR_NAME_BYTES: u64 = 64 * 1024;

/// The most bytes of the pages of a 7z archive that wait in memory for their turn in a
/// copy. Other waiting pages go to temporary files.
pub(crate) const MAX_WAITING_BYTES: u64 = 64 * 1024 * 1024;

/// The limits of the decompressed bytes. The tests give smaller limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Limits {
    pub page: u64,
    /// The most bytes of all pages of an archive (of all entries of a 7z archive, which
    /// a pass decompresses in full).
    pub archive: u64,
    /// The most bytes of the 7z pages that wait in memory.
    pub waiting: u64,
    /// The most times that the bytes of `archive` can be the length of the file, beyond
    /// `slack`.
    pub ratio: u64,
    /// The bytes that an archive can decompress to beyond `ratio` times its length.
    pub slack: u64,
}

impl Limits {
    pub const DEFAULT: Limits = Limits {
        page: MAX_PAGE_BYTES,
        archive: MAX_ARCHIVE_BYTES,
        waiting: MAX_WAITING_BYTES,
        ratio: MAX_COMPRESSION_RATIO,
        slack: RATIO_SLACK_BYTES,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Loc {
    /// The index of the entry in the central directory of a ZIP archive.
    Zip(usize),
    /// The data of a TAR entry: its offset in the file and its length.
    Tar { offset: u64, len: u64 },
    /// The index of the entry in the file list of a 7z archive.
    SevenZ(usize),
}

/// A page image of an archive, before the sort.
#[derive(Debug, Clone)]
pub(crate) struct Found {
    /// The entry path, normalized ([`normalize_entry_name`]).
    pub name: String,
    pub at: Loc,
    /// The length of the entry that the archive declares.
    pub len: u64,
    /// The size that the image header gives.
    pub size: Option<(u32, u32)>,
}

/// What one pass over an archive finds: its page images in archive order and the
/// bytes of its `ComicInfo.xml` with the entry name.
#[derive(Debug, Default)]
pub(crate) struct Listing {
    pub pages: Vec<Found>,
    pub info: Option<(String, Vec<u8>)>,
}

/// What the passes over a 7z archive did, for the tests.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Stats {
    /// The entries that a pass reached.
    pub visited: usize,
    /// The waiting pages that went to temporary files.
    pub spilled: usize,
    /// The most bytes of waiting pages in memory at one time.
    pub most_waiting: u64,
}

/// A 7z archive, with the entries that the pass of [`Archive::open`] kept in memory.
pub(crate) struct SevenZ {
    archive: sevenz_rust2::Archive,
    source: BufReader<File>,
    password: Password,
    threads: u32,
    /// The bytes of the possible cover page by entry index: at most one page.
    kept: HashMap<usize, Vec<u8>>,
    /// The entry index and name of the `ComicInfo.xml` to read.
    info: Option<(usize, String)>,
    pub stats: Stats,
}

pub(crate) enum Archive {
    Zip(Box<zip::ZipArchive<ZipSource>>),
    Tar(BufReader<File>),
    SevenZ(Box<SevenZ>),
}

fn malformed(what: &str, error: impl std::fmt::Display) -> FormatError {
    FormatError::Malformed(format!("{what}: {error}"))
}

/// The error of a read or a write that failed. An error of the system (a disk error, a
/// full disk, a missing permission) is a fault of the computer, not of the file: it stays
/// an I/O error (`docs/storage.md`, "Faults of the computer"). Any other error, for
/// example an entry that ends too early, is a malformed file.
pub(crate) fn read_failed(what: &str, error: std::io::Error) -> FormatError {
    if error.raw_os_error().is_some() {
        return FormatError::Io(error);
    }
    malformed(what, error)
}

/// The error of the ZIP reader or writer, as [`read_failed`] gives it.
pub(crate) fn zip_failed(what: &str, error: zip::result::ZipError) -> FormatError {
    match error {
        zip::result::ZipError::Io(e) => read_failed(what, e),
        other => malformed(what, other),
    }
}

/// The error of the 7z reader, as [`read_failed`] gives it.
fn sevenz_failed(what: &str, error: sevenz_rust2::Error) -> FormatError {
    match error {
        sevenz_rust2::Error::Io(e, _) | sevenz_rust2::Error::FileOpen(e, _) => read_failed(what, e),
        other => malformed(what, other),
    }
}

/// A reader that remembers whether a read of its source failed. A copy of a page then
/// tells a damaged page (the read failed) from a failed write.
pub(crate) struct Watched<R> {
    inner: R,
    pub failed: bool,
}

impl<R: Read> Watched<R> {
    pub fn new(inner: R) -> Watched<R> {
        Watched {
            inner,
            failed: false,
        }
    }
}

impl<R: Read> Read for Watched<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let read = self.inner.read(buf);
        self.failed |= read.is_err();
        read
    }
}

/// The name of ZIP entry `index`, as the reader uses it ([`normalize_entry_name`]).
/// `None` for an entry that the reader ignores.
fn zip_entry_name<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, index: usize) -> Option<String> {
    let decoded = zip.name_for_index(index)?.to_owned();
    let name = if decoded.contains('\\') && !decoded.is_ascii() {
        match zip.by_index_raw(index) {
            Ok(entry) => shift_jis_backslashes(entry.name_raw(), &decoded),
            Err(_) => decoded,
        }
    } else {
        decoded
    };
    normalize_entry_name(&name)
}

/// The full-width backslash, U+FF3C: a character, not a folder separator.
const KEPT_BACKSLASH: char = '\u{FF3C}';

/// The name `decoded` of an entry whose bytes are `raw`, with each backslash that is the
/// second byte of a two-byte Shift-JIS character as [`KEPT_BACKSLASH`].
///
/// The ZIP reader decodes a name without the UTF-8 flag as CP437, one character for each
/// byte. Japanese tools write Shift-JIS there, and the second byte of a character such as
/// 表 (95 5C) is the byte of a backslash. As a folder separator, it would move the page
/// into a false folder, or make it a hidden file (`表.jpg` would end in the part `.jpg`).
/// A name that is valid UTF-8, or that was not decoded byte by byte, stays as it is.
fn shift_jis_backslashes(raw: &[u8], decoded: &str) -> String {
    let mut chars: Vec<char> = decoded.chars().collect();
    if chars.len() != raw.len()
        || std::str::from_utf8(raw).is_ok()
        || String::from_utf8_lossy(raw) == decoded
    {
        return decoded.to_owned();
    }
    let mut i = 0;
    while i < raw.len() {
        let lead = matches!(raw[i], 0x81..=0x9F | 0xE0..=0xFC);
        match raw.get(i + 1) {
            Some(&trail) if lead && matches!(trail, 0x40..=0x7E | 0x80..=0xFC) => {
                if trail == b'\\' {
                    chars[i + 1] = KEPT_BACKSLASH;
                }
                i += 2;
            }
            _ => i += 1,
        }
    }
    chars.into_iter().collect()
}

/// A reader of an entry that fails if the entry gives more than its declared length.
struct Exact<R> {
    inner: std::io::Take<R>,
    declared: u64,
    read: u64,
}

impl<R: Read> Exact<R> {
    fn new(inner: R, declared: u64) -> Exact<R> {
        Exact {
            inner: inner.take(declared.saturating_add(1)),
            declared,
            read: 0,
        }
    }
}

impl<R: Read> Read for Exact<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.read += n as u64;
        if self.read > self.declared {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    // Not UI text: an error of the reader of the file format, for developers.
                    "the entry gives more bytes than its declared size of {}",
                    self.declared
                ),
            ));
        }
        Ok(n)
    }
}

fn read_exact_entry(reader: impl Read, declared: u64, name: &str) -> Result<Vec<u8>, FormatError> {
    let mut bytes = Vec::with_capacity(declared.min(16 * 1024 * 1024) as usize);
    Exact::new(reader, declared)
        .read_to_end(&mut bytes)
        // Not UI text: an error of the reader of the file format, for developers.
        .map_err(|e| read_failed(&format!("the entry {name} does not read"), e))?;
    Ok(bytes)
}

fn page_too_large(name: &str, limit: u64) -> FormatError {
    // Not UI text: an error of the reader of the file format, for developers.
    FormatError::Malformed(format!("the page {name} is larger than {limit} bytes"))
}

/// Checks the declared lengths against the limits: each page, and `total`, the bytes
/// that a pass over the archive decompresses, also against `file_len`, the length of
/// the archive file (a decompression bomb, `docs/security.md`).
fn check_limits(
    pages: &[Found],
    total: u64,
    file_len: u64,
    limits: &Limits,
) -> Result<(), FormatError> {
    if let Some(page) = pages.iter().find(|p| p.len > limits.page) {
        return Err(page_too_large(&page.name, limits.page));
    }
    if total > limits.archive {
        return Err(FormatError::Malformed(format!(
            // Not UI text: an error of the reader of the file format, for developers.
            "the archive decompresses to more than {} bytes",
            limits.archive
        )));
    }
    let allowed = file_len
        .saturating_mul(limits.ratio)
        .saturating_add(limits.slack);
    if total > allowed {
        return Err(FormatError::Malformed(format!(
            // Not UI text: an error of the reader of the file format, for developers.
            "the archive of {file_len} bytes decompresses to {total} bytes, more than {} \
             times its length and {} bytes",
            limits.ratio, limits.slack
        )));
    }
    Ok(())
}

/// What [`Archive::open`] reads of each page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Probe {
    /// The header of each page for its size, and `ComicInfo.xml`.
    Sizes,
    /// Only the list of entries (and `ComicInfo.xml` of a ZIP or TAR archive): for a
    /// copy, which reads every page in full later.
    List,
}

impl Archive {
    /// Opens an archive and lists its pages. With [`Probe::Sizes`], reads the header of
    /// each page image for its size, in archive order. Fails if the declared lengths
    /// are over the limits.
    pub fn open(
        path: &Path,
        format: Format,
        probe: Probe,
        limits: &Limits,
    ) -> Result<(Archive, Listing), FormatError> {
        match format {
            Format::Cbz => open_zip(path, probe, limits),
            Format::Cbt => open_tar(path, probe, limits),
            Format::Cb7 => open_7z(path, probe, limits),
            other => Err(FormatError::Unsupported(format!(
                // Not UI text: an error of the reader of the file format, for developers.
                "{other:?} is not a comic archive"
            ))),
        }
    }

    /// A reader of the bytes of a ZIP or TAR entry, which fails after its declared
    /// length.
    fn reader(&mut self, page: &Found) -> Result<Box<dyn Read + '_>, FormatError> {
        match (self, page.at) {
            (Archive::Zip(zip), Loc::Zip(index)) => {
                let entry = zip
                    .by_index(index)
                    // Not UI text: an error of the reader of the file format, for developers.
                    .map_err(|e| zip_failed("an entry does not open", e))?;
                Ok(Box::new(Exact::new(entry, page.len)))
            }
            (Archive::Tar(file), Loc::Tar { offset, len }) => {
                file.seek(SeekFrom::Start(offset))?;
                Ok(Box::new(file.take(len)))
            }
            _ => Err(FormatError::Malformed(
                // Not UI text: an error of the reader of the file format, for developers.
                "the entry is not in this archive".into(),
            )),
        }
    }

    /// The bytes of a page, up to the end of its image (`crate::image_end`): bytes after
    /// the image are not read. For a 7z archive, the bytes come from the pass of
    /// [`Archive::open`] if it kept them, else from a new pass that stops after the
    /// page.
    pub fn read(&mut self, page: &Found, limits: &Limits) -> Result<Vec<u8>, FormatError> {
        if page.len > limits.page {
            return Err(page_too_large(&page.name, limits.page));
        }
        if let (Archive::SevenZ(sevenz), Loc::SevenZ(index)) = (&mut *self, page.at) {
            let mut bytes = sevenz.read(index)?;
            cut_at_image_end(&mut bytes);
            return Ok(bytes);
        }
        let mut bytes = Vec::new();
        self.cut_reader(page)?
            .read_to_end(&mut bytes)
            // Not UI text: an error of the reader of the file format, for developers.
            .map_err(|e| read_failed(&format!("the page {} does not read", page.name), e))?;
        Ok(bytes)
    }

    /// Calls `each(i, reader)` for each page `pages[i]` that reads, in the order of `pages`,
    /// and stops at the first error of `each`. The reader of a page ends at the end of its
    /// image (`crate::image_end`): bytes after the image never reach a copy, a waiting
    /// page, or a temporary file. A 7z archive decompresses in one pass; a
    /// page that comes before its turn waits in memory, or in a temporary file when the
    /// waiting pages reach `limits.waiting`. A page that does not open or does not read
    /// before its turn (a damaged entry, a block of a 7z archive that does not decode) is
    /// left out. `each` gets the reader of a page that fails in its turn, and decides.
    /// Returns the `ComicInfo.xml` that the pass read: only a 7z archive opened with
    /// [`Probe::List`] reads it here.
    pub fn each_in_order(
        &mut self,
        pages: &[Found],
        limits: &Limits,
        each: &mut dyn FnMut(usize, &mut dyn Read) -> Result<(), FormatError>,
    ) -> Result<Option<(String, Vec<u8>)>, FormatError> {
        if let Archive::SevenZ(sevenz) = self {
            return sevenz.each_in_order(pages, limits, each);
        }
        for (i, page) in pages.iter().enumerate() {
            // An entry that does not open (a damaged local header) is left out.
            if let Ok(mut reader) = self.cut_reader(page) {
                each(i, &mut reader)?;
            }
        }
        Ok(None)
    }

    /// The reader of a ZIP or TAR entry ([`Archive::reader`]) up to the end of its image
    /// (`crate::image_end`). The reader of a ZIP entry reads the rest of the entry into a
    /// sink before it ends: the CRC of the entry is checked at its end, and a page that
    /// fails its CRC is damaged (`docs/security.md`). The rest is at most the declared
    /// length of the entry. A TAR entry has no check: its reader stops at the end of the
    /// image.
    fn cut_reader(
        &mut self,
        page: &Found,
    ) -> Result<CutAtImageEnd<Box<dyn Read + '_>>, FormatError> {
        let checked = matches!(self, Archive::Zip(_));
        let reader = self.reader(page)?;
        Ok(if checked {
            CutAtImageEnd::checked(reader)
        } else {
            CutAtImageEnd::new(reader)
        })
    }
}

fn open_zip(path: &Path, probe: Probe, limits: &Limits) -> Result<(Archive, Listing), FormatError> {
    let file_len = std::fs::metadata(path)?.len();
    let mut zip = open_archive(path)?;
    let mut listing = Listing::default();
    let mut infos: Vec<(String, usize)> = Vec::new();
    for index in 0..zip.len() {
        if zip
            .name_for_index(index)
            .is_none_or(|raw| raw.ends_with(['/', '\\']))
        {
            continue;
        }
        let Some(name) = zip_entry_name(&mut zip, index) else {
            continue;
        };
        if is_page_name(&name) {
            listing.pages.push(Found {
                name,
                at: Loc::Zip(index),
                len: 0,
                size: None,
            });
        } else if is_comic_info_name(&name) {
            infos.push((name, index));
        }
    }
    // The declared lengths come from the central directory and decompress nothing.
    // The limits are checked before the size probe inflates the head of each page, so
    // that they bound the work of the probe too (`docs/security.md`).
    for page in &mut listing.pages {
        let Loc::Zip(index) = page.at else { continue };
        if let Ok(entry) = zip.by_index(index) {
            page.len = entry.size();
        }
    }
    let total = listing
        .pages
        .iter()
        .map(|p| p.len)
        .fold(0, u64::saturating_add);
    check_limits(&listing.pages, total, file_len, limits)?;
    if probe == Probe::Sizes {
        for page in &mut listing.pages {
            let Loc::Zip(index) = page.at else { continue };
            if let Ok(entry) = zip.by_index(index) {
                page.size = size_from_reader(&mut Exact::new(entry, page.len));
            }
        }
    }
    let names: Vec<&str> = infos.iter().map(|(n, _)| n.as_str()).collect();
    if let Some(chosen) = choose_comic_info(&names) {
        let (name, index) = &infos[chosen];
        let mut bytes = Vec::new();
        let read = zip
            .by_index(*index)
            .ok()
            .and_then(|e| e.take(INFO_LIMIT).read_to_end(&mut bytes).ok());
        if read.is_some() {
            listing.info = Some((name.clone(), bytes));
        }
    }
    Ok((Archive::Zip(Box::new(zip)), listing))
}

fn open_tar(path: &Path, probe: Probe, limits: &Limits) -> Result<(Archive, Listing), FormatError> {
    let mut listing = Listing::default();
    // The best `ComicInfo.xml` so far ([`comic_info_before`]): the reader keeps at most
    // one candidate beside the one that it reads, not every candidate.
    let mut best_info: Option<(String, Vec<u8>)> = None;
    let file_len;
    {
        let file = File::open(path)?;
        file_len = file.metadata()?.len();
        let file = BufReader::new(file);
        let mut archive = tar::Archive::new(file);
        // Raw entries: the reader reads the header extensions itself, within
        // `MAX_TAR_NAME_BYTES`. The `tar` crate would read a long name of any length
        // into memory.
        let entries = archive
            .entries_with_seek()
            // Not UI text: an error of the reader of the file format, for developers.
            .map_err(|e| read_failed("the TAR archive does not open", e))?
            .raw(true);
        let mut first = true;
        // The name that a header extension gives to the next entry.
        let mut long_name: Option<Vec<u8>> = None;
        for entry in entries {
            let mut entry = match entry {
                Ok(entry) => entry,
                // A broken first header: not a TAR archive. A broken later header: the
                // archive is cut; keep the entries before it.
                // Not UI text: an error of the reader of the file format, for developers.
                Err(e) if first => return Err(read_failed("the TAR archive does not open", e)),
                Err(_) => break,
            };
            first = false;
            let offset = entry.raw_file_position();
            let len = entry.size();
            // An entry whose data runs past the end of the file: the archive is cut, or
            // its header gives a false size. The archive ends before it.
            if offset.checked_add(len).is_none_or(|end| end > file_len) {
                break;
            }
            let kind = entry.header().entry_type();
            if kind.is_gnu_longname() || kind.is_pax_local_extensions() {
                long_name = extension_name(&mut entry, len);
                continue;
            }
            if kind.is_gnu_longlink() || kind.is_pax_global_extensions() {
                continue;
            }
            let path = long_name
                .take()
                .unwrap_or_else(|| entry.path_bytes().into_owned());
            if !kind.is_file() {
                continue;
            }
            let raw = String::from_utf8_lossy(&path).into_owned();
            let Some(name) = normalize_entry_name(&raw) else {
                continue;
            };
            if is_page_name(&name) {
                let size = match probe {
                    Probe::Sizes => size_from_reader(&mut entry),
                    Probe::List => None,
                };
                listing.pages.push(Found {
                    name,
                    at: Loc::Tar { offset, len },
                    len,
                    size,
                });
            } else if is_comic_info_name(&name)
                && best_info
                    .as_ref()
                    .is_none_or(|(best, _)| comic_info_before(&name, best))
            {
                let mut bytes = Vec::new();
                if (&mut entry)
                    .take(INFO_LIMIT)
                    .read_to_end(&mut bytes)
                    .is_ok()
                {
                    best_info = Some((name, bytes));
                }
            }
        }
    }
    let total = listing
        .pages
        .iter()
        .map(|p| p.len)
        .fold(0, u64::saturating_add);
    check_limits(&listing.pages, total, file_len, limits)?;
    listing.info = best_info;
    Ok((Archive::Tar(BufReader::new(File::open(path)?)), listing))
}

/// The name that a header extension of `len` bytes (a GNU long name, or a PAX record
/// with a `path`) gives to the next entry of a TAR archive. `None` if the extension is
/// longer than [`MAX_TAR_NAME_BYTES`], does not read, or gives no name: the next entry
/// keeps the name of its own header.
fn extension_name<R: Read>(entry: &mut tar::Entry<'_, R>, len: u64) -> Option<Vec<u8>> {
    if len > MAX_TAR_NAME_BYTES {
        return None;
    }
    if entry.header().entry_type().is_pax_local_extensions() {
        // Not UI text: a key of a PAX record of the TAR format.
        return entry
            .pax_extensions()
            .ok()??
            .flatten()
            .find(|record| matches!(record.key(), Ok("path")))
            .map(|record| record.value_bytes().to_vec());
    }
    let mut name = Vec::new();
    entry
        .by_ref()
        .take(MAX_TAR_NAME_BYTES)
        .read_to_end(&mut name)
        .ok()?;
    // A GNU long name ends with a NUL.
    while name.last() == Some(&0) {
        name.pop();
    }
    Some(name)
}

fn open_7z(path: &Path, probe: Probe, limits: &Limits) -> Result<(Archive, Listing), FormatError> {
    let file = File::open(path)?;
    let file_len = file.metadata()?.len();
    let mut source = BufReader::new(file);
    let password = Password::empty();
    let archive = sevenz_rust2::Archive::read(&mut source, &password)
        // Not UI text: an error of the reader of the file format, for developers.
        .map_err(|e| sevenz_failed("the 7z archive does not open", e))?;
    let mut listing = Listing::default();
    let mut infos: Vec<(String, usize)> = Vec::new();
    for (index, entry) in archive.files.iter().enumerate() {
        if entry.is_directory() || entry.is_anti_item {
            continue;
        }
        let Some(name) = normalize_entry_name(entry.name()) else {
            continue;
        };
        if is_page_name(&name) {
            listing.pages.push(Found {
                name,
                at: Loc::SevenZ(index),
                len: entry.size(),
                size: None,
            });
        } else if is_comic_info_name(&name) {
            infos.push((name, index));
        }
    }
    // A pass decompresses every entry, not only the pages.
    let total = archive
        .files
        .iter()
        .map(|f| f.size())
        .fold(0, u64::saturating_add);
    check_limits(&listing.pages, total, file_len, limits)?;
    let names: Vec<&str> = infos.iter().map(|(n, _)| n.as_str()).collect();
    let info = choose_comic_info(&names).map(|i| (infos[i].1, infos[i].0.clone()));
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get() as u32);
    let mut sevenz = SevenZ {
        archive,
        source,
        password,
        threads,
        kept: HashMap::new(),
        info,
        stats: Stats::default(),
    };
    if probe == Probe::Sizes && !listing.pages.is_empty() {
        listing.info = sevenz.probe(&mut listing.pages)?;
    }
    Ok((Archive::SevenZ(Box::new(sevenz)), listing))
}

enum Step {
    /// Go on with the next entry. The pass reads the rest of this entry first.
    Next,
    Stop,
}

/// A page of a 7z archive that came before its turn.
enum Waiting {
    Memory(Vec<u8>),
    File(PathBuf),
    /// The page did not read: the copy leaves it out.
    Damaged,
}

/// Gives `each` the pages that wait, in order, from page `*next` on, while they wait.
/// With `to_end`, a page that never came (its block did not decode) is left out, and the
/// pages after it follow, up to `count`.
fn release(
    waiting: &mut BTreeMap<usize, Waiting>,
    in_memory: &mut u64,
    next: &mut usize,
    count: usize,
    to_end: bool,
    each: &mut dyn FnMut(usize, &mut dyn Read) -> Result<(), FormatError>,
) -> Result<(), FormatError> {
    while *next < count {
        match waiting.remove(next) {
            Some(Waiting::Memory(bytes)) => {
                *in_memory -= bytes.len() as u64;
                each(*next, &mut bytes.as_slice())?;
            }
            Some(Waiting::File(path)) => {
                each(*next, &mut BufReader::new(File::open(&path)?))?;
                // The folder goes when the copy ends; a page file goes now, so that the
                // disk holds only the pages that still wait.
                let _ = std::fs::remove_file(&path);
            }
            Some(Waiting::Damaged) => {}
            None if to_end => {}
            None => break,
        }
        *next += 1;
    }
    Ok(())
}

impl SevenZ {
    /// Visits the entries of `blocks` in stored order, then (if `empty` is true) the
    /// entries without data. `each(index, reader)` gets the entry index. The pass stops
    /// at the first `Step::Stop` or error of `each`, and returns that error. A block that
    /// does not decode (a damaged stream, a failed checksum) ends where it fails, and the
    /// pass goes on with the next block: each block of a 7z archive decodes on its own,
    /// so one damaged block costs only its own pages. Returns the error of the first block
    /// that did not decode, if any.
    fn pass(
        &mut self,
        blocks: std::ops::Range<usize>,
        empty: bool,
        each: &mut dyn FnMut(usize, &mut dyn Read) -> Result<Step, FormatError>,
    ) -> Result<Option<FormatError>, FormatError> {
        let mut failure: Option<FormatError> = None;
        let mut damaged: Option<FormatError> = None;
        let mut stop = false;
        let stats = &mut self.stats;
        for block in blocks {
            let first = self.archive.stream_map.block_first_file_index[block];
            let mut offset = 0usize;
            let decoder = BlockDecoder::new(
                self.threads,
                block,
                &self.archive,
                &self.password,
                &mut self.source,
            );
            let result = decoder.for_each_entries(&mut |_, reader| {
                let index = first + offset;
                offset += 1;
                stats.visited += 1;
                match each(index, reader) {
                    Ok(Step::Next) => {
                        // The next entry starts where this one ends.
                        std::io::copy(reader, &mut std::io::sink())?;
                        Ok(true)
                    }
                    Ok(Step::Stop) => {
                        stop = true;
                        Ok(false)
                    }
                    Err(e) => {
                        failure = Some(e);
                        Ok(false)
                    }
                }
            });
            if let Some(e) = failure {
                return Err(e);
            }
            if stop {
                return Ok(damaged);
            }
            // A block that does not decode: its later entries are gone, and the next
            // block decodes from its own start. An error of the system (a disk error) is a
            // fault of the computer, not of the file: it stops the pass ([`read_failed`]).
            if let Err(e) = result {
                // Not UI text: an error of the reader of the file format, for developers.
                match sevenz_failed("the 7z archive does not decode", e) {
                    FormatError::Io(e) => return Err(FormatError::Io(e)),
                    other => {
                        if damaged.is_none() {
                            damaged = Some(other);
                        }
                    }
                }
            }
        }
        if empty {
            for (index, entry) in self.archive.files.iter().enumerate() {
                if entry.is_directory() || self.archive.stream_map.file_block_index[index].is_some()
                {
                    continue;
                }
                stats.visited += 1;
                if let Step::Stop = each(index, &mut std::io::empty())? {
                    break;
                }
            }
        }
        Ok(damaged)
    }

    fn all_blocks(&self) -> std::ops::Range<usize> {
        0..self.archive.blocks.len()
    }

    fn info_entry(&self, bytes: Option<Vec<u8>>) -> Option<(String, Vec<u8>)> {
        bytes
            .zip(self.info.as_ref().map(|(_, name)| name.clone()))
            .map(|(bytes, name)| (name, bytes))
    }

    /// One pass over the archive: the size of each page, `ComicInfo.xml`, and the bytes
    /// of the possible cover page: the first page in natural order until
    /// `ComicInfo.xml` reads, then the cover that the scan takes by its rules
    /// ([`kept_and_cover`]), if it comes after `ComicInfo.xml`. The pass keeps at most
    /// one page in memory, also if `ComicInfo.xml` marks every page as `FrontCover`
    /// (`docs/security.md`). A page that does not read (a failed CRC) has no size, and
    /// the pass goes on.
    fn probe(&mut self, pages: &mut [Found]) -> Result<Option<(String, Vec<u8>)>, FormatError> {
        let entry_index = |page: &Found| match page.at {
            Loc::SevenZ(index) => index,
            _ => usize::MAX,
        };
        let page_of: HashMap<usize, usize> = pages
            .iter()
            .enumerate()
            .map(|(i, page)| (entry_index(page), i))
            .collect();
        let order: Vec<usize> = natural_order(pages, |page| page.name.as_str())
            .into_iter()
            .map(|i| entry_index(&pages[i]))
            .collect();
        let mut cover: Option<usize> = order.first().copied();
        let info_index = self.info.as_ref().map(|(index, _)| *index);
        let mut info_bytes = None;
        let mut sized = 0usize;
        let mut kept: HashMap<usize, Vec<u8>> = HashMap::new();
        let result = self.pass(self.all_blocks(), false, &mut |index, reader| {
            if Some(index) == info_index {
                let mut bytes = Vec::new();
                if reader.take(INFO_LIMIT).read_to_end(&mut bytes).is_ok() {
                    if let Some(info) = parse_comic_info(&bytes) {
                        // The scan takes this cover; no other page needs its bytes.
                        let (shown, at) = kept_and_cover(&page_entries(Some(&info)), order.len());
                        cover = shown.get(at).and_then(|&i| order.get(i)).copied();
                        kept.retain(|index, _| Some(*index) == cover);
                    }
                    info_bytes = Some(bytes);
                }
            } else if let Some(&page) = page_of.get(&index) {
                let size = if cover == Some(index) {
                    // The bytes up to the end of the image: the pass reads the rest.
                    let mut bytes = Vec::new();
                    let read = CutAtImageEnd::new(&mut *reader).read_to_end(&mut bytes);
                    let size = image_size(&bytes);
                    if read.is_ok() {
                        kept.insert(index, bytes);
                    }
                    size
                } else {
                    size_from_reader(reader)
                };
                pages[page].size = size;
                sized += usize::from(size.is_some());
            }
            Ok(Step::Next)
        });
        self.kept = kept;
        let damaged = result.unwrap_or_else(Some);
        if let Some(e) = damaged
            && sized == 0
        {
            return Err(e);
        }
        Ok(self.info_entry(info_bytes))
    }

    /// The bytes of page `index` up to the end of its image: kept from the pass of
    /// [`SevenZ::probe`], else from a pass over its block that stops after the entry.
    fn read(&mut self, index: usize) -> Result<Vec<u8>, FormatError> {
        if let Some(bytes) = self.kept.remove(&index) {
            return Ok(bytes);
        }
        let entry = self
            .archive
            .files
            .get(index)
            // Not UI text: an error of the reader of the file format, for developers.
            .ok_or_else(|| FormatError::Malformed("the entry is not in this archive".into()))?;
        let (name, declared) = (entry.name().to_owned(), entry.size());
        let Some(block) = self.archive.stream_map.file_block_index[index] else {
            return Ok(Vec::new());
        };
        let mut found = None;
        let damaged = self.pass(block..block + 1, false, &mut |at, reader| {
            if at != index {
                return Ok(Step::Next);
            }
            found = Some(read_exact_entry(
                CutAtImageEnd::new(reader),
                declared,
                &name,
            )?);
            Ok(Step::Stop)
        })?;
        found.ok_or_else(|| {
            // Not UI text: an error of the reader of the file format, for developers.
            damaged.unwrap_or_else(|| {
                FormatError::Malformed(format!("the entry {name} does not decode"))
            })
        })
    }

    fn each_in_order(
        &mut self,
        pages: &[Found],
        limits: &Limits,
        each: &mut dyn FnMut(usize, &mut dyn Read) -> Result<(), FormatError>,
    ) -> Result<Option<(String, Vec<u8>)>, FormatError> {
        let position: HashMap<usize, usize> = pages
            .iter()
            .enumerate()
            .filter_map(|(i, page)| match page.at {
                Loc::SevenZ(index) => Some((index, i)),
                _ => None,
            })
            .collect();
        let info_index = self.info.as_ref().map(|(index, _)| *index);
        let mut info_bytes = None;
        let mut next = 0usize;
        let mut waiting: BTreeMap<usize, Waiting> = BTreeMap::new();
        let mut in_memory = 0u64;
        let mut spill: Option<tempfile::TempDir> = None;
        let mut most_waiting = 0u64;
        let mut spilled = 0usize;
        let result = self.pass(self.all_blocks(), true, &mut |index, reader| {
            if Some(index) == info_index {
                // A `ComicInfo.xml` that does not read gives no metadata, as in a scan.
                let mut bytes = Vec::new();
                match reader.take(INFO_LIMIT).read_to_end(&mut bytes) {
                    Ok(_) => info_bytes = Some(bytes),
                    // An error of the system is a fault of the computer ([`read_failed`]).
                    Err(e) if e.raw_os_error().is_some() => return Err(FormatError::Io(e)),
                    Err(_) => {}
                }
                return Ok(Step::Next);
            }
            let Some(&i) = position.get(&index) else {
                return Ok(Step::Next);
            };
            // The pass reads the rest of the entry after the end of its image.
            let reader = &mut CutAtImageEnd::new(reader);
            if i != next {
                let page = &pages[i];
                if in_memory + page.len <= limits.waiting {
                    // A page that does not read waits as damaged: the copy leaves it out.
                    let page = match read_exact_entry(reader, page.len, &page.name) {
                        Ok(mut bytes) => {
                            // The image can end long before the declared length.
                            bytes.shrink_to_fit();
                            in_memory += bytes.len() as u64;
                            most_waiting = most_waiting.max(in_memory);
                            Waiting::Memory(bytes)
                        }
                        // An error of the system is a fault of the computer, not a damaged
                        // page ([`read_failed`]).
                        Err(FormatError::Io(e)) => return Err(FormatError::Io(e)),
                        Err(_) => Waiting::Damaged,
                    };
                    waiting.insert(i, page);
                } else {
                    if spill.is_none() {
                        spill = Some(tempfile::tempdir()?);
                    }
                    let dir = spill.as_ref().map(|d| d.path()).unwrap_or(Path::new("."));
                    let path = dir.join(format!("{i}.page"));
                    let mut file = BufWriter::new(File::create(&path)?);
                    let mut source = Watched::new(Exact::new(reader, page.len));
                    let copied = std::io::copy(&mut source, &mut file);
                    let page = match copied {
                        Ok(_) => {
                            file.flush()?;
                            spilled += 1;
                            Waiting::File(path)
                        }
                        // An error of the system is a fault of the computer, not a damaged
                        // page ([`read_failed`]).
                        Err(e) if source.failed && e.raw_os_error().is_none() => {
                            drop(file);
                            let _ = std::fs::remove_file(&path);
                            Waiting::Damaged
                        }
                        Err(e) => return Err(e.into()),
                    };
                    waiting.insert(i, page);
                }
                return Ok(Step::Next);
            }
            each(i, reader)?;
            next += 1;
            release(
                &mut waiting,
                &mut in_memory,
                &mut next,
                pages.len(),
                false,
                &mut *each,
            )?;
            Ok(Step::Next)
        });
        self.stats.spilled += spilled;
        self.stats.most_waiting = self.stats.most_waiting.max(most_waiting);
        // The pages of a block that did not decode never came: the copy leaves them out,
        // and the pages that wait after them follow.
        result?;
        release(
            &mut waiting,
            &mut in_memory,
            &mut next,
            pages.len(),
            true,
            each,
        )?;
        Ok(self.info_entry(info_bytes))
    }
}

/// Random access to the entries of a ZIP archive (a CBZ), for the page reader.
pub struct ZipPages {
    zip: zip::ZipArchive<ZipSource>,
    /// The entry index of each normalized entry name (the first entry of a name).
    names: HashMap<String, usize>,
}

impl ZipPages {
    /// Opens a ZIP archive. Reads only its central directory, and repairs a false end
    /// record as the scan does.
    pub fn open(path: &Path) -> Result<ZipPages, FormatError> {
        let mut zip = open_archive(path)?;
        let mut names = HashMap::new();
        for index in 0..zip.len() {
            if let Some(name) = zip_entry_name(&mut zip, index) {
                names.entry(name).or_insert(index);
            }
        }
        Ok(ZipPages { zip, names })
    }

    /// The bytes of the entry `name` (a normalized name, as the scan gives it), after
    /// decompression, up to the end of its image (`crate::image_end`). Fails if the entry
    /// is larger than [`MAX_PAGE_BYTES`] or gives more bytes than it declares.
    pub fn read(&mut self, name: &str) -> Result<Vec<u8>, FormatError> {
        self.read_limited(name, MAX_PAGE_BYTES)
    }

    pub(crate) fn read_limited(&mut self, name: &str, limit: u64) -> Result<Vec<u8>, FormatError> {
        let index = *self.names.get(name).ok_or_else(|| {
            // Not UI text: an error of the reader of the file format, for developers.
            FormatError::Malformed(format!("the entry {name} is not in the archive"))
        })?;
        let entry = self
            .zip
            .by_index(index)
            // Not UI text: an error of the reader of the file format, for developers.
            .map_err(|e| zip_failed(&format!("the entry {name} does not open"), e))?;
        let declared = entry.size();
        if declared > limit {
            return Err(page_too_large(name, limit));
        }
        // Bytes after the end of the image are read into a sink only, up to the declared
        // length: the page file that the core writes holds the image only, and a page that
        // fails its CRC does not read.
        let reader = CutAtImageEnd::checked(Exact::new(entry, declared));
        let mut bytes = read_exact_entry(reader, declared, name)?;
        bytes.shrink_to_fit();
        Ok(bytes)
    }
}

#[cfg(test)]
#[path = "archive_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "archive_front_cover_memory_tests.rs"]
mod archive_front_cover_memory_tests;
