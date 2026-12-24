//! A crafted archive can name two entries alike. The `zip` crate then keeps the place of the first
//! entry and the data of the last one. [`open_zip`] writes the fields of the first entry over those
//! of each later one, so each reader gets the first entry.

use std::collections::HashMap;
use std::io::{self, Read, Seek, SeekFrom};

use zip::ZipArchive;
use zip::result::{ZipError, ZipResult};

const CENTRAL_SIGNATURE: &[u8] = b"PK\x01\x02";

const CENTRAL_LEN: usize = 46;

/// The lengths of the name, the extra field, and the comment (bytes 28 to 34) stay, so the
/// directory keeps its layout.
const COPIED_FIELDS: [std::ops::Range<usize>; 2] = [4..28, 34..46];

/// The compressed size, the uncompressed size, and the offset. `0xFFFF_FFFF` says that the ZIP64
/// extra field holds the value.
const ZIP64_FIELDS: [usize; 3] = [20, 24, 42];

const FLAGS: std::ops::Range<usize> = 8..10;

/// The bit in the second byte of the flags that says that the name is UTF-8.
const UTF8_FLAG: u8 = 0x08;

/// No reader knows this ID, so each skips the block.
const FILLER_ID: u16 = 0x7A7A;

#[derive(Debug)]
pub struct FirstEntries<R> {
    inner: R,
    /// Offset and bytes, in the order of the offsets, without overlap.
    patches: Vec<(u64, Vec<u8>)>,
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

pub fn open_zip<R: Read + Seek>(reader: R) -> ZipResult<ZipArchive<FirstEntries<R>>> {
    let archive = ZipArchive::new(FirstEntries::new(reader))?;
    let directory = archive.central_directory_start();
    let mut source = archive.into_inner();
    source.patches = first_entry_patches(&mut source.inner, directory)?;
    source.pos = 0;
    ZipArchive::new(source)
}

const TYPE_BITS: u32 = 0o170_000;

const LINK_TYPE: u32 = 0o120_000;

/// A ZIP reader gives the target of a link (`/etc/passwd`) as the bytes of the entry, and an unpack
/// follows it. Each reader and writer of a book leaves a link out.
pub fn is_link_entry<R: Read + ?Sized>(entry: &zip::read::ZipFile<'_, R>) -> bool {
    entry
        .unix_mode()
        .is_some_and(|mode| mode & TYPE_BITS == LINK_TYPE)
}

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

    fn name(&self) -> &[u8] {
        &self.bytes[CENTRAL_LEN..CENTRAL_LEN + self.name_len()]
    }

    /// Some ZIP tools, for example that of macOS, write a UTF-8 name without the flag, and the
    /// `zip` crate then reads it as CP437.
    fn set_utf8_flag(&mut self) -> bool {
        let missing = self.bytes[FLAGS.start + 1] & UTF8_FLAG == 0
            && !self.name().is_ascii()
            && std::str::from_utf8(self.name()).is_ok();
        if missing {
            self.bytes[FLAGS.start + 1] |= UTF8_FLAG;
        }
        missing
    }

    fn extra(&self) -> &[u8] {
        &self.bytes[CENTRAL_LEN + self.name_len()..]
    }

    fn needs_zip64(&self) -> bool {
        ZIP64_FIELDS
            .iter()
            .any(|&at| self.bytes[at..at + 4] == [0xFF; 4])
    }
}

/// `position` is the position of `reader`: a seek empties the buffer of a buffered reader, so the
/// next header must need none.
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
    io::copy(&mut reader.by_ref().take(comment as u64), &mut io::sink())?;
    let next = offset + (CENTRAL_LEN + name + extra + comment) as u64;
    *position = next;
    Ok(Some((Header { offset, bytes }, next)))
}

fn filler(len: usize) -> Vec<u8> {
    let mut out = FILLER_ID.to_le_bytes().to_vec();
    out.extend_from_slice(&((len - 4) as u16).to_le_bytes());
    out.resize(len, 0);
    out
}

fn first_entry_patches<R: Read + Seek>(
    reader: &mut R,
    directory: u64,
) -> ZipResult<Vec<(u64, Vec<u8>)>> {
    let mut first: HashMap<Vec<u8>, u64> = HashMap::new();
    let mut patches = Vec::new();
    let mut offset = directory;
    let mut position = u64::MAX;
    while let Some((mut later, next)) = read_header(reader, offset, &mut position)? {
        offset = next;
        let flagged = later.set_utf8_flag();
        let Some(&at) = first.get(later.name()) else {
            first.insert(later.name().to_vec(), later.offset);
            if flagged {
                patches.push((
                    later.offset + FLAGS.start as u64,
                    later.bytes[FLAGS].to_vec(),
                ));
            }
            continue;
        };
        let Some((mut earlier, _)) = read_header(reader, at, &mut position)? else {
            continue;
        };
        earlier.set_utf8_flag();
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

fn too_tight() -> ZipError {
    // Not UI text: an error of the reader of the file format, for developers.
    ZipError::UnsupportedArchive("two entries of one name with extra fields that do not fit")
}

#[cfg(test)]
#[path = "first_entries_tests.rs"]
mod tests;
