//! A 7z archive decompresses in passes in its stored order: a solid block decodes only from its
//! start.

use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use ryn_api::Format;
use sevenz_rust2::{BlockDecoder, Password};

use super::image::{image_size, read_size};
use super::info::parse_comic_info;
use super::order::{
    choose_comic_info, comic_info_before, is_comic_info_name, is_page_name, natural_order,
    normalize_entry_name,
};
use super::zip_source::{ZipSource, open_archive};
use super::{
    MAX_ARCHIVE_BYTES, MAX_COMPRESSION_RATIO, MAX_PAGE_BYTES, RATIO_SLACK_BYTES, kept_and_cover,
    page_entries, sevenz_source,
};
use crate::FormatError;
use crate::image_end::{CutAtImageEnd, cut_at_image_end};

const INFO_LIMIT: u64 = 16 * 1024 * 1024;

/// From a header extension (a GNU long name or a PAX record). With a longer name, the entry keeps
/// the name of its own header.
pub(crate) const MAX_TAR_NAME_BYTES: u64 = 64 * 1024;

/// The pages of a 7z archive that wait in memory for their turn in a copy. Other waiting pages go
/// to temporary files.
pub(crate) const MAX_WAITING_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Limits {
    pub page: u64,
    pub archive: u64,
    pub waiting: u64,
    pub ratio: u64,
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
    Zip(usize),
    Tar { offset: u64, len: u64 },
    SevenZ(usize),
}

#[derive(Debug, Clone)]
pub(crate) struct Found {
    pub name: String,
    pub at: Loc,
    pub len: u64,
    pub size: Option<(u32, u32)>,
}

#[derive(Debug, Default)]
pub(crate) struct Listing {
    pub pages: Vec<Found>,
    pub info: Option<(String, Vec<u8>)>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Stats {
    pub visited: usize,
    pub spilled: usize,
    pub most_waiting: u64,
}

pub(crate) struct SevenZ<R = BufReader<File>> {
    archive: sevenz_rust2::Archive,
    source: R,
    password: Password,
    kept: HashMap<usize, Vec<u8>>,
    info: Option<(usize, String)>,
    pub stats: Stats,
}

pub(crate) enum Archive {
    Zip(Box<zip::ZipArchive<ZipSource>>),
    Tar(BufReader<File>),
    SevenZ(Box<SevenZ>),
}

pub(crate) fn malformed(what: &str, error: impl std::fmt::Display) -> FormatError {
    FormatError::Malformed(format!("{what}: {error}"))
}

pub(crate) fn read_failed(what: &str, error: std::io::Error) -> FormatError {
    if error.raw_os_error().is_some() {
        return FormatError::Io(error);
    }
    malformed(what, error)
}

/// Damage of the file gives `None`.
fn unless_damaged<T>(read: std::io::Result<T>) -> Result<Option<T>, FormatError> {
    match read {
        Ok(value) => Ok(Some(value)),
        Err(e) if e.raw_os_error().is_some() => Err(FormatError::Io(e)),
        Err(_) => Ok(None),
    }
}

pub(crate) fn unless_malformed<T>(read: Result<T, FormatError>) -> Result<Option<T>, FormatError> {
    match read {
        Err(FormatError::Io(e)) => Err(FormatError::Io(e)),
        read => Ok(read.ok()),
    }
}

pub(crate) fn zip_failed(what: &str, error: zip::result::ZipError) -> FormatError {
    match error {
        zip::result::ZipError::Io(e) => read_failed(what, e),
        other => malformed(what, other),
    }
}

pub(crate) fn sevenz_failed(what: &str, error: sevenz_rust2::Error) -> FormatError {
    match error {
        sevenz_rust2::Error::Io(e, _) | sevenz_rust2::Error::FileOpen(e, _) => read_failed(what, e),
        other => malformed(what, other),
    }
}

fn checksum_failed(error: &std::io::Error) -> bool {
    matches!(
        error.get_ref().and_then(|inner| inner.downcast_ref()),
        Some(sevenz_rust2::Error::ChecksumVerificationFailed)
    )
}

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

fn entry_failed(error: zip::result::ZipError) -> FormatError {
    // Not UI text: an error of the reader of the file format, for developers.
    zip_failed("an entry does not open", error)
}

fn zip_entry_name<R: Read + Seek>(
    zip: &mut zip::ZipArchive<R>,
    index: usize,
    has_slashes: bool,
) -> Result<Option<String>, FormatError> {
    let Some(decoded) = zip.name_for_index(index).map(str::to_owned) else {
        return Ok(None);
    };
    let name = if decoded.contains('\\') && !decoded.is_ascii() {
        match unless_malformed(zip.by_index_raw(index).map_err(entry_failed))? {
            Some(entry) => without_second_bytes(entry.name_raw(), &decoded, has_slashes),
            None => decoded,
        }
    } else {
        decoded
    };
    Ok(normalize_entry_name(&name))
}

fn uses_slashes<R: Read + Seek>(zip: &zip::ZipArchive<R>) -> bool {
    zip.file_names().any(|name| name.contains('/'))
}

const KEPT_BACKSLASH: char = '\u{FF3C}';

/// The ZIP reader decodes a name without the UTF-8 flag as CP437, one character for each byte.
fn without_second_bytes(raw: &[u8], decoded: &str, has_slashes: bool) -> String {
    let mut chars: Vec<char> = decoded.chars().collect();
    if chars.len() != raw.len()
        || std::str::from_utf8(raw).is_ok()
        || String::from_utf8_lossy(raw) == decoded
    {
        return decoded.to_owned();
    }
    for at in backslash_second_bytes(raw, has_slashes) {
        chars[at] = KEPT_BACKSLASH;
    }
    chars.into_iter().collect()
}

fn tar_entry_name(raw: &[u8]) -> Option<String> {
    let mut name = Vec::with_capacity(raw.len());
    let mut from = 0;
    if std::str::from_utf8(raw).is_err() {
        for at in backslash_second_bytes(raw, true) {
            name.extend(&raw[from..at]);
            name.extend(KEPT_BACKSLASH.to_string().as_bytes());
            from = at + 1;
        }
    }
    name.extend(&raw[from..]);
    normalize_entry_name(&String::from_utf8_lossy(&name))
}

/// 5C is a backslash, and also the second byte of 表 (95 5C) in Shift-JIS and of 功 (A5 5C) in Big5.
/// A lead byte of Big5 can be a whole letter of another encoding, so Big5 needs one more sign.
fn backslash_second_bytes(raw: &[u8], has_slashes: bool) -> Vec<usize> {
    let mut found = second_bytes(
        raw,
        |lead| matches!(lead, 0x81..=0x9F | 0xE0..=0xFC),
        |trail| matches!(trail, 0x40..=0x7E | 0x80..=0xFC),
    );
    let big5 = second_bytes(
        raw,
        |lead| matches!(lead, 0x81..=0xFE),
        |trail| matches!(trail, 0x40..=0x7E | 0xA1..=0xFE),
    );
    found.extend(
        big5.into_iter().filter(|&at| {
            has_slashes || matches!(raw.get(at + 1), None | Some(b'.' | b'/' | b'\\'))
        }),
    );
    found.sort_unstable();
    found.dedup();
    found
}

fn second_bytes(raw: &[u8], lead: fn(u8) -> bool, trail: fn(u8) -> bool) -> Vec<usize> {
    let mut found = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        match raw.get(i + 1) {
            Some(&second) if lead(raw[i]) && trail(second) => {
                if second == b'\\' {
                    found.push(i + 1);
                }
                i += 2;
            }
            _ => i += 1,
        }
    }
    found
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Probe {
    Sizes,
    List,
}

impl Archive {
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

    fn reader(&mut self, page: &Found) -> Result<Box<dyn Read + '_>, FormatError> {
        match (self, page.at) {
            (Archive::Zip(zip), Loc::Zip(index)) => {
                let entry = zip.by_index(index).map_err(entry_failed)?;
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
            // A page with a damaged local header is left out.
            if let Some(mut reader) = unless_malformed(self.cut_reader(page))? {
                each(i, &mut reader)?;
            }
        }
        Ok(None)
    }

    /// The CRC of a ZIP entry is checked at its end, so its reader reads the rest into a sink. A
    /// TAR entry has no check.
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
    let listing = list_zip(&mut zip, file_len, probe, limits)?;
    Ok((Archive::Zip(Box::new(zip)), listing))
}

fn list_zip<R: Read + Seek>(
    zip: &mut zip::ZipArchive<R>,
    file_len: u64,
    probe: Probe,
    limits: &Limits,
) -> Result<Listing, FormatError> {
    let mut listing = Listing::default();
    let mut infos: Vec<(String, usize)> = Vec::new();
    let has_slashes = uses_slashes(zip);
    for index in 0..zip.len() {
        if zip
            .name_for_index(index)
            .is_none_or(|raw| raw.ends_with(['/', '\\']))
        {
            continue;
        }
        let Some(name) = zip_entry_name(zip, index, has_slashes)? else {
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
    // Before the size probe, which inflates the head of each page: the lengths of the central
    // directory decompress nothing.
    for page in &mut listing.pages {
        let Loc::Zip(index) = page.at else { continue };
        if let Some(entry) = unless_malformed(zip.by_index(index).map_err(entry_failed))? {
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
            if let Some(entry) = unless_malformed(zip.by_index(index).map_err(entry_failed))? {
                page.size = unless_damaged(read_size(&mut Exact::new(entry, page.len)))?.flatten();
            }
        }
    }
    let names: Vec<&str> = infos.iter().map(|(n, _)| n.as_str()).collect();
    if let Some(chosen) = choose_comic_info(&names) {
        let (name, index) = &infos[chosen];
        let mut bytes = Vec::new();
        if let Some(entry) = unless_malformed(zip.by_index(*index).map_err(entry_failed))?
            && unless_damaged(entry.take(INFO_LIMIT).read_to_end(&mut bytes))?.is_some()
        {
            listing.info = Some((name.clone(), bytes));
        }
    }
    Ok(listing)
}

fn open_tar(path: &Path, probe: Probe, limits: &Limits) -> Result<(Archive, Listing), FormatError> {
    let file = File::open(path)?;
    let file_len = file.metadata()?.len();
    let listing = list_tar(BufReader::new(file), file_len, probe, limits)?;
    Ok((Archive::Tar(BufReader::new(File::open(path)?)), listing))
}

fn list_tar<R: Read + Seek>(
    source: R,
    file_len: u64,
    probe: Probe,
    limits: &Limits,
) -> Result<Listing, FormatError> {
    let mut listing = Listing::default();
    let mut best_info: Option<(String, Vec<u8>)> = None;
    {
        let mut archive = tar::Archive::new(source);
        // Raw entries: the `tar` crate would read a long name of any length into memory.
        let entries = archive
            .entries_with_seek()
            // Not UI text: an error of the reader of the file format, for developers.
            .map_err(|e| read_failed("the TAR archive does not open", e))?
            .raw(true);
        let mut first = true;
        let mut long_name: Option<Vec<u8>> = None;
        for entry in entries {
            let mut entry = match entry {
                Ok(entry) => entry,
                // A broken first header is no TAR archive. After a broken later header, the archive
                // is cut: keep the entries before it.
                // Not UI text: an error of the reader of the file format, for developers.
                Err(e) if first => return Err(read_failed("the TAR archive does not open", e)),
                Err(e) if e.raw_os_error().is_some() => return Err(FormatError::Io(e)),
                Err(_) => break,
            };
            first = false;
            let offset = entry.raw_file_position();
            let len = entry.size();
            if offset.checked_add(len).is_none_or(|end| end > file_len) {
                break;
            }
            let kind = entry.header().entry_type();
            if kind.is_gnu_longname() || kind.is_pax_local_extensions() {
                long_name = extension_name(&mut entry, len)?;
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
            let Some(name) = tar_entry_name(&path) else {
                continue;
            };
            if is_page_name(&name) {
                let size = match probe {
                    Probe::Sizes => unless_damaged(read_size(&mut entry))?.flatten(),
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
                let read = (&mut entry).take(INFO_LIMIT).read_to_end(&mut bytes);
                if unless_damaged(read)?.is_some() {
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
    Ok(listing)
}

fn extension_name<R: Read>(
    entry: &mut tar::Entry<'_, R>,
    len: u64,
) -> Result<Option<Vec<u8>>, FormatError> {
    if len > MAX_TAR_NAME_BYTES {
        return Ok(None);
    }
    if entry.header().entry_type().is_pax_local_extensions() {
        // Not UI text: a key of a PAX record of the TAR format.
        return Ok(unless_damaged(entry.pax_extensions())?
            .flatten()
            .into_iter()
            .flatten()
            .flatten()
            .find(|record| matches!(record.key(), Ok("path")))
            .map(|record| record.value_bytes().to_vec()));
    }
    let mut name = Vec::new();
    let read = entry
        .by_ref()
        .take(MAX_TAR_NAME_BYTES)
        .read_to_end(&mut name);
    if unless_damaged(read)?.is_none() {
        return Ok(None);
    }
    while name.last() == Some(&0) {
        name.pop();
    }
    Ok(Some(name))
}

fn open_7z(path: &Path, probe: Probe, limits: &Limits) -> Result<(Archive, Listing), FormatError> {
    let file = File::open(path)?;
    let file_len = file.metadata()?.len();
    let (sevenz, listing) = read_7z(BufReader::new(file), file_len, probe, limits)?;
    Ok((Archive::SevenZ(Box::new(sevenz)), listing))
}

fn read_7z<R: Read + Seek>(
    mut source: R,
    file_len: u64,
    probe: Probe,
    limits: &Limits,
) -> Result<(SevenZ<R>, Listing), FormatError> {
    let password = Password::empty();
    let archive = sevenz_source::open_archive(&mut source, file_len, &password)?;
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
    let mut sevenz = SevenZ {
        archive,
        source,
        password,
        kept: HashMap::new(),
        info,
        stats: Stats::default(),
    };
    if probe == Probe::Sizes && !listing.pages.is_empty() {
        listing.info = sevenz.probe(&mut listing.pages)?;
    }
    Ok((sevenz, listing))
}

enum Step {
    Next,
    Stop,
}

enum Waiting {
    Memory(Vec<u8>),
    File(PathBuf),
    Damaged,
}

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
                // The folder goes when the copy ends; a page file goes now, so that the disk holds
                // only the pages that still wait.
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

impl<R: Read + Seek> SevenZ<R> {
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
                // With more threads, each one has a dictionary and holds whole parts of the block.
                1,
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
                        if let Err(e) = std::io::copy(reader, &mut std::io::sink()) {
                            // The checksum comes after the last byte of the entry.
                            if !checksum_failed(&e) {
                                return Err(e.into());
                            }
                            // Not UI text: an error of the reader of the file format, for developers.
                            let error = malformed("an entry of the 7z archive is damaged", e);
                            damaged.get_or_insert(error);
                        }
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
            // The next block decodes from its own start. An error of the system stops the pass
            // ([`read_failed`]).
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

    /// Keeps at most one page in memory, also if `ComicInfo.xml` marks every page as `FrontCover`.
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
                if unless_damaged(reader.take(INFO_LIMIT).read_to_end(&mut bytes))?.is_some() {
                    if let Some(info) = parse_comic_info(&bytes) {
                        let (shown, at) = kept_and_cover(&page_entries(Some(&info)), order.len());
                        cover = shown.get(at).and_then(|&i| order.get(i)).copied();
                        kept.retain(|index, _| Some(*index) == cover);
                    }
                    info_bytes = Some(bytes);
                }
            } else if let Some(&page) = page_of.get(&index) {
                let size = if cover == Some(index) {
                    let mut bytes = Vec::new();
                    let read = CutAtImageEnd::new(&mut *reader).read_to_end(&mut bytes);
                    let size = image_size(&bytes);
                    if unless_damaged(read)?.is_some() {
                        kept.insert(index, bytes);
                    }
                    size
                } else {
                    unless_damaged(read_size(reader))?.flatten()
                };
                pages[page].size = size;
                sized += usize::from(size.is_some());
            }
            Ok(Step::Next)
        });
        self.kept = kept;
        if let Some(e) = result?
            && sized == 0
        {
            return Err(e);
        }
        Ok(self.info_entry(info_bytes))
    }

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
                let mut bytes = Vec::new();
                if unless_damaged(reader.take(INFO_LIMIT).read_to_end(&mut bytes))?.is_some() {
                    info_bytes = Some(bytes);
                }
                return Ok(Step::Next);
            }
            let Some(&i) = position.get(&index) else {
                return Ok(Step::Next);
            };
            let reader = &mut CutAtImageEnd::checked(reader);
            if i != next {
                let page = &pages[i];
                if in_memory + page.len <= limits.waiting {
                    let page = match read_exact_entry(reader, page.len, &page.name) {
                        Ok(mut bytes) => {
                            // The image can end long before the declared length.
                            bytes.shrink_to_fit();
                            in_memory += bytes.len() as u64;
                            most_waiting = most_waiting.max(in_memory);
                            Waiting::Memory(bytes)
                        }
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

pub struct ZipPages {
    zip: zip::ZipArchive<ZipSource>,
    names: HashMap<String, usize>,
}

impl ZipPages {
    pub fn open(path: &Path) -> Result<ZipPages, FormatError> {
        let mut zip = open_archive(path)?;
        let has_slashes = uses_slashes(&zip);
        let mut names = HashMap::new();
        for index in 0..zip.len() {
            if let Some(name) = zip_entry_name(&mut zip, index, has_slashes)? {
                names.entry(name).or_insert(index);
            }
        }
        Ok(ZipPages { zip, names })
    }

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
