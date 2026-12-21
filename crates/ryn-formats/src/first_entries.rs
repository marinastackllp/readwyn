//! A ZIP archive of a book in which each name names the first entry of that name
//! (`docs/security.md`, "Files from outside").
//!
//! The OCF specification asks for unique names, but a crafted archive can name two
//! entries alike: two package files, for example, each with its own title. The `zip`
//! crate keeps one entry for each name, with the place of the first entry in its list and
//! the data of the last one. So [`open_zip`] reads the central directory once, and for
//! each later entry of a name that an earlier entry has, it gives the reader the fields of
//! the earlier entry in place of its own: its sizes, its checksum, its method, and the
//! offset of its data. The archive then holds each name once, with the data of the first
//! entry, and every reader and writer of the book reads that entry. The bytes of the file
//! do not change.

use std::collections::HashMap;
use std::io::{self, Read, Seek, SeekFrom};

use zip::ZipArchive;
use zip::result::{ZipError, ZipResult};

/// The signature of a header of the central directory.
const CENTRAL_SIGNATURE: &[u8] = b"PK\x01\x02";

/// The length of a header of the central directory without its name, extra field, and
/// comment.
const CENTRAL_LEN: usize = 46;

/// The fields of a header of the central directory that a later entry of a name takes
/// from the first one: from the version that made it to the uncompressed size, and from
/// the disk number to the offset of the local header. The lengths of the name, the extra
/// field, and the comment (bytes 28 to 34) stay, so the directory keeps its layout.
const COPIED_FIELDS: [std::ops::Range<usize>; 2] = [4..28, 34..46];

/// The fields of a header whose value `0xFFFF_FFFF` says that the ZIP64 extra field holds
/// the real value: the compressed size, the uncompressed size, and the offset.
const ZIP64_FIELDS: [usize; 3] = [20, 24, 42];

/// The ID of the extra block that fills the extra field of a later entry when it cannot
/// take the extra field of the first entry. No reader knows the ID, so each skips it.
const FILLER_ID: u16 = 0x7A7A;

/// The bytes of a ZIP file, with some bytes of its central directory replaced.
#[derive(Debug)]
pub struct FirstEntries<R> {
    inner: R,
    /// The offset of each replaced run of bytes, and the bytes, in the order of the
    /// offsets. The runs do not overlap.
    patches: Vec<(u64, Vec<u8>)>,
    /// The position of the next byte that `inner` reads.
    pos: u64,
}

impl<R> FirstEntries<R> {
    fn new(inner: R) -> FirstEntries<R> {
        FirstEntries {
            inner,
            patches: Vec::new(),
            pos: 0,
        }
    }
}

impl<R: Read> Read for FirstEntries<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        let start = self.pos;
        let end = start + n as u64;
        // The first run that ends after `start`.
        let first = self
            .patches
            .partition_point(|(at, bytes)| at + bytes.len() as u64 <= start);
        for (at, bytes) in &self.patches[first..] {
            if *at >= end {
                break;
            }
            let from = start.max(*at);
            let to = end.min(at + bytes.len() as u64);
            buf[(from - start) as usize..(to - start) as usize]
                .copy_from_slice(&bytes[(from - at) as usize..(to - at) as usize]);
        }
        self.pos = end;
        Ok(n)
    }
}

impl<R: Seek> Seek for FirstEntries<R> {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.pos = self.inner.seek(pos)?;
        Ok(self.pos)
    }
}

/// Opens a ZIP archive of a book in which each name names the first entry of that name
/// (the module documentation). An error if the archive does not open, and if a later
/// entry of a name cannot take the fields of the first one: its extra field has no room
/// for the ZIP64 extra field that the first entry needs.
pub fn open_zip<R: Read + Seek>(reader: R) -> ZipResult<ZipArchive<FirstEntries<R>>> {
    let archive = ZipArchive::new(FirstEntries::new(reader))?;
    let directory = archive.central_directory_start();
    let mut source = archive.into_inner();
    source.patches = first_entry_patches(&mut source.inner, directory)?;
    source.pos = 0;
    ZipArchive::new(source)
}

/// The bits of a Unix mode that give the type of a file.
const TYPE_BITS: u32 = 0o170_000;

/// The type of a symbolic link in a Unix mode.
const LINK_TYPE: u32 = 0o120_000;

/// True if `entry` of a book archive is a symbolic link (`docs/security.md`, "Files from
/// outside"). A ZIP reader gives the target of a link as the bytes of the entry, for
/// example `/etc/passwd`, and an unpack of the archive would follow the link. So a link
/// entry is no file of the book: each reader and each writer of a book leaves it out, as
/// an entry that does not read.
pub fn is_link_entry<R: Read + ?Sized>(entry: &zip::read::ZipFile<'_, R>) -> bool {
    entry
        .unix_mode()
        .is_some_and(|mode| mode & TYPE_BITS == LINK_TYPE)
}

/// One header of the central directory: its offset, and its bytes up to the end of its
/// extra field.
struct Header {
    offset: u64,
    bytes: Vec<u8>,
}

impl Header {
    fn u16_at(&self, at: usize) -> usize {
        usize::from(u16::from_le_bytes([self.bytes[at], self.bytes[at + 1]]))
    }

    fn name_len(&self) -> usize {
        self.u16_at(28)
    }

    fn extra(&self) -> &[u8] {
        &self.bytes[CENTRAL_LEN + self.name_len()..]
    }

    /// Whether the header gives a size or the offset in its ZIP64 extra field.
    fn needs_zip64(&self) -> bool {
        ZIP64_FIELDS
            .iter()
            .any(|&at| self.bytes[at..at + 4] == [0xFF; 4])
    }
}

/// Reads the header of the central directory at `offset`, or `None` at the end of the
/// directory (no signature). `position` is the position of `reader`: the read of the next
/// header needs no seek, which would empty the buffer of a buffered reader.
fn read_header<R: Read + Seek>(
    reader: &mut R,
    offset: u64,
    position: &mut u64,
) -> io::Result<Option<(Header, u64)>> {
    if *position != offset {
        reader.seek(SeekFrom::Start(offset))?;
    }
    let mut fixed = [0u8; CENTRAL_LEN];
    // A read that fails leaves the position unknown.
    *position = u64::MAX;
    match reader.read_exact(&mut fixed) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e),
    }
    *position = offset + CENTRAL_LEN as u64;
    if !fixed.starts_with(CENTRAL_SIGNATURE) {
        return Ok(None);
    }
    let length = |at: usize| usize::from(u16::from_le_bytes([fixed[at], fixed[at + 1]]));
    let (name, extra, comment) = (length(28), length(30), length(32));
    let mut bytes = fixed.to_vec();
    bytes.resize(CENTRAL_LEN + name + extra, 0);
    *position = u64::MAX;
    reader.read_exact(&mut bytes[CENTRAL_LEN..])?;
    // The comment is read and dropped, so the next header follows without a seek.
    io::copy(&mut reader.by_ref().take(comment as u64), &mut io::sink())?;
    let next = offset + (CENTRAL_LEN + name + extra + comment) as u64;
    *position = next;
    Ok(Some((Header { offset, bytes }, next)))
}

/// The extra block of `len` bytes that no reader knows.
fn filler(len: usize) -> Vec<u8> {
    let mut out = FILLER_ID.to_le_bytes().to_vec();
    out.extend_from_slice(&((len - 4) as u16).to_le_bytes());
    out.resize(len, 0);
    out
}

/// The runs of bytes that give each later entry of a name the fields of the first entry
/// of that name, for the central directory at `directory`.
fn first_entry_patches<R: Read + Seek>(
    reader: &mut R,
    directory: u64,
) -> ZipResult<Vec<(u64, Vec<u8>)>> {
    // The offset of the header of the first entry of each name.
    let mut first: HashMap<Vec<u8>, u64> = HashMap::new();
    let mut patches = Vec::new();
    let mut offset = directory;
    let mut position = u64::MAX;
    while let Some((later, next)) = read_header(reader, offset, &mut position)? {
        offset = next;
        let name = later.bytes[CENTRAL_LEN..CENTRAL_LEN + later.name_len()].to_vec();
        let Some(&at) = first.get(&name) else {
            first.insert(name, later.offset);
            continue;
        };
        let Some((earlier, _)) = read_header(reader, at, &mut position)? else {
            continue;
        };
        for range in COPIED_FIELDS {
            patches.push((
                later.offset + range.start as u64,
                earlier.bytes[range].to_vec(),
            ));
        }
        let (own, wanted) = (later.extra().len(), earlier.extra());
        let extra = if own == wanted.len() {
            Some(wanted.to_vec())
        } else if !earlier.needs_zip64() {
            match own {
                0 => None,
                1..=3 => return Err(too_tight()),
                _ => Some(filler(own)),
            }
        } else if own >= wanted.len() + 4 {
            let mut extra = wanted.to_vec();
            extra.extend(filler(own - wanted.len()));
            Some(extra)
        } else {
            return Err(too_tight());
        };
        if let Some(extra) = extra.filter(|extra| !extra.is_empty()) {
            let at = later.offset + (CENTRAL_LEN + later.name_len()) as u64;
            patches.push((at, extra));
        }
    }
    patches.sort_by_key(|(at, _)| *at);
    Ok(patches)
}

/// The error of a later entry of a name whose extra field cannot take the extra field of
/// the first entry.
fn too_tight() -> ZipError {
    // Not UI text: an error of the reader of the file format, for developers.
    ZipError::UnsupportedArchive("two entries of one name with extra fields that do not fit")
}

#[cfg(test)]
#[path = "first_entries_tests.rs"]
mod tests;
