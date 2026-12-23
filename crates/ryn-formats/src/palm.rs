//! The one reader of the Palm database (PDB) container and of record 0 of a MOBI book.
//! PalmDOC, MOBI, AZW3, and combo files are Palm databases. The layout follows the
//! MobileRead wiki (PDB, MOBI, PalmDOC, EXTH).
//!
//! Layout: a 78-byte header and a record list of 8 bytes for each record. The header
//! holds the name (32 bytes, NUL-terminated) at offset 0, the type at offset 60, the
//! creator at offset 64, and the record count at offset 76. Each record-list entry holds
//! the offset of the record (4 bytes) and its attributes and unique ID (4 bytes). A
//! record ends where the next record starts, or at the end of the file.
//!
//! Record 0 of a book holds the PalmDOC header (16 bytes), the MOBI header, the EXTH block,
//! and the full name.
//!
//! The readers keep three levels of strictness:
//!
//! - [`Pdb::parse`] and [`Header::parse`], for a conversion and for the metadata of a
//!   book: a broken record list or record 0 is an error, and a field past the end of the
//!   declared MOBI header is no field.
//! - [`Header::parse_for_metadata`]: as [`Header::parse`], and EXTH flags with all bits set
//!   still announce an EXTH block.
//! - [`Record0::new`], for the list of the books of a device: a field counts wherever
//!   the record holds it, and nothing is an error.

use std::collections::HashSet;
use std::ops::Range;

use ryn_parse::bytes::{be_u16, be_u32};

use crate::epub::MAX_METADATA_LIST;

pub const HEADER_LENGTH: usize = 78;

/// The bytes that start the record which separates the two books of a combo file.
pub const BOUNDARY: &[u8; 8] = b"BOUNDARY";

/// A field of a header without a value, also a field past the end of a short (old) header.
pub const NO_INDEX: u32 = u32::MAX;
pub const ENCODING_UTF8: u32 = 65001;
/// The encoding fields of UTF-16 (little-endian and big-endian). The MobileRead wiki names
/// only 1252 and 65001, but a crafted or odd file can give these; its bytes are then
/// UTF-16, not Windows-1252.
pub const ENCODING_UTF16LE: u32 = 1200;
pub const ENCODING_UTF16BE: u32 = 1201;

/// The largest text of a MOBI or PalmDOC book, in bytes (256 MiB), for each reader of the
/// text and for every compression. The count of text records has 16 bits, and a text
/// record holds 4,096 bytes of text (the record size of every MOBI and PalmDOC book of
/// `corpus/`), so a real book has at most about 256 MiB of text. The largest book of
/// `corpus/` has 2.4 MB of text. A longer text is a crafted file (`docs/security.md`).
pub const MAX_TEXT: usize = 256 << 20;

/// The most bytes that one text record decompresses to, for PalmDOC and HUFF/CDIC
/// (1 MiB). The MOBI header gives the size of a text record in 16 bits, so a record holds
/// at most 65,535 bytes of text; the books of `corpus/` use 4,096. This limit is 16 times
/// the largest possible record. A back reference of PalmDOC copies at most 10 bytes for 2,
/// so a real record of 65,535 bytes gives at most about 330,000 (`docs/security.md`).
pub const MAX_RECORD_OUTPUT: usize = 1 << 20;

/// The record that ends the records of a book (`e9 8e 0d 0a`). A count of text records
/// past it names no more text.
pub const END_OF_FILE: &[u8; 4] = b"\xe9\x8e\r\n";

/// The compression field of the PalmDOC header.
pub const COMPRESSION_NONE: u16 = 1;
pub const COMPRESSION_PALMDOC: u16 = 2;
pub const COMPRESSION_HUFF: u16 = 17480;

/// The bit of the EXTH flags that announces an EXTH block.
const EXTH_BLOCK: u32 = 0x40;

/// The offset of the MOBI header in record 0.
const MOBI_HEADER: usize = 16;

/// Why a Palm database or record 0 is broken. Each reader of a book says it in its own
/// words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PalmError {
    ShortFile,
    NoRecords,
    TruncatedList,
    /// This record starts after its end or ends past the end of the file.
    BadRecord(usize),
    ShortRecord0,
    /// The MOBI header has no length.
    TruncatedMobiHeader,
}

/// True if `head`, the start of a file, has the type and the creator of a book.
pub fn is_book(head: &[u8]) -> bool {
    matches!(head.get(60..68), Some(b"BOOKMOBI" | b"TEXtREAd"))
}

/// True if `head`, the start of a file of `len` bytes, has a record list that fits the
/// file: at least one record, a list that ends inside the file, and a first record that
/// starts after the list and inside the file. A file with a book type at offset 60 and
/// no such list is no Palm database: for example a PDF whose first comment puts
/// `BOOKMOBI` at offset 60 (`docs/security.md`).
pub fn has_record_list(head: &[u8], len: u64) -> bool {
    let Some(count) = record_count(head).filter(|&count| count > 0) else {
        return false;
    };
    let Some(first) = record_start(head, 0) else {
        return false;
    };
    let list_end = (HEADER_LENGTH + count * 8) as u64;
    list_end <= len && u64::from(first) >= list_end && u64::from(first) < len
}

/// The database name of `head`, the start of a file: up to 32 bytes, up to the first NUL.
pub fn database_name(head: &[u8]) -> &[u8] {
    let name = &head[..head.len().min(32)];
    name.split(|&b| b == 0).next().unwrap_or_default()
}

/// The bytes of the start of a book that its title and its text length need: the Palm
/// header, the record list, and record 0. A copy of a book for the server of another
/// computer and the mirror of an MTP device hold these bytes of a book without highlights.
pub const MAX_HEAD: u64 = 4 << 20;

/// The end of record 0 of the book whose file starts with `head` (at least
/// [`HEADER_LENGTH`] + 16 bytes) and has `len` bytes: the start of record 1, or the end of
/// the file for a book of one record, at most [`MAX_HEAD`]. `None` if `head` is no book
/// ([`is_book`]), or if record 1 starts past the end of the file (a damaged book).
pub fn record_0_end(head: &[u8], len: u64) -> Option<u64> {
    if !is_book(head) {
        return None;
    }
    let end = if record_count(head)? > 1 {
        u64::from(record_start(head, 1)?)
    } else {
        len
    };
    (end <= len).then_some(end.min(MAX_HEAD))
}

pub fn record_count(head: &[u8]) -> Option<usize> {
    be_u16(head, 76).map(usize::from)
}

pub fn record_start(head: &[u8], index: usize) -> Option<u32> {
    be_u32(head, HEADER_LENGTH + index * 8)
}

/// The attributes and the unique ID of record `index` in the record list of `head`.
pub fn record_id(head: &[u8], index: usize) -> Option<u32> {
    be_u32(head, HEADER_LENGTH + index * 8 + 4)
}

#[derive(Debug, Clone)]
pub struct Pdb<'a> {
    pub data: &'a [u8],
    pub name: &'a [u8],
    pub kind: [u8; 4],
    pub creator: [u8; 4],
    pub records: Vec<Range<usize>>,
}

impl<'a> Pdb<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Pdb<'a>, PalmError> {
        if data.len() < HEADER_LENGTH {
            return Err(PalmError::ShortFile);
        }
        let count = record_count(data).unwrap_or(0);
        if count == 0 {
            return Err(PalmError::NoRecords);
        }
        let mut offsets = Vec::with_capacity(count);
        for index in 0..count {
            let offset = record_start(data, index).ok_or(PalmError::TruncatedList)?;
            offsets.push(offset as usize);
        }
        let mut records = Vec::with_capacity(count);
        for index in 0..count {
            let start = offsets[index];
            let end = offsets.get(index + 1).copied().unwrap_or(data.len());
            if start > end || end > data.len() {
                return Err(PalmError::BadRecord(index));
            }
            records.push(start..end);
        }
        Ok(Pdb {
            data,
            name: database_name(data),
            kind: data[60..64]
                .try_into()
                .expect("the range is the length of the array"),
            creator: data[64..68]
                .try_into()
                .expect("the range is the length of the array"),
            records,
        })
    }

    pub fn record(&self, index: usize) -> Option<&'a [u8]> {
        self.records.get(index).map(|r| &self.data[r.clone()])
    }

    pub fn record_count(&self) -> usize {
        self.records.len()
    }

    /// The index of the `BOUNDARY` record of a combo file. kindlegen also puts a
    /// `BOUNDARY` record before the HD image container (`CONT`, `CRES`); that one does not
    /// start a book.
    pub fn boundary(&self) -> Option<usize> {
        (0..self.record_count()).find(|&i| {
            self.record(i).is_some_and(|r| r.starts_with(BOUNDARY))
                && !self
                    .record(i + 1)
                    .is_some_and(|next| next.starts_with(b"CONT") || next.starts_with(b"CRES"))
        })
    }
}

/// What an EXTH entry that is too short for its own 8 bytes of head does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortEntry {
    /// It ends the list.
    Stops,
    /// It comes with no data, and it ends the list.
    GivesNoData,
}

/// The entries of an EXTH block: the type and the data of each, in file order. The first
/// entry that does not fit in the record ends the list.
#[derive(Debug, Clone)]
pub struct ExthEntries<'a> {
    record: &'a [u8],
    at: usize,
    left: u32,
    short: ShortEntry,
}

impl<'a> Iterator for ExthEntries<'a> {
    type Item = (u32, &'a [u8]);

    fn next(&mut self) -> Option<(u32, &'a [u8])> {
        self.left = self.left.checked_sub(1)?;
        let kind = be_u32(self.record, self.at)?;
        let size = be_u32(self.record, self.at + 4)? as usize;
        if size < 8 {
            self.left = 0;
            return (self.short == ShortEntry::GivesNoData).then_some((kind, &[]));
        }
        let Some(data) = self.record.get(self.at + 8..self.at.saturating_add(size)) else {
            self.left = 0;
            return None;
        };
        self.at += size;
        Some((kind, data))
    }
}

/// The fields of record 0, one by one. A field past the end of what the reader looks at is
/// `None`, so a field never fails.
#[derive(Debug, Clone, Copy)]
pub struct Record0<'a> {
    record: &'a [u8],
    /// The bytes in which a field of the MOBI header counts.
    fields: &'a [u8],
}

impl<'a> Record0<'a> {
    /// Record 0 with each field that it holds, also past the declared end of its MOBI
    /// header.
    pub fn new(record: &'a [u8]) -> Record0<'a> {
        Record0 {
            record,
            fields: record,
        }
    }

    /// The length of the uncompressed text, from the PalmDOC header.
    pub fn text_length(&self) -> Option<u32> {
        be_u32(self.record, 4)
    }

    pub fn is_mobi(&self) -> bool {
        self.record.get(MOBI_HEADER..MOBI_HEADER + 4) == Some(b"MOBI")
    }

    fn header_length(&self) -> Option<u32> {
        be_u32(self.record, MOBI_HEADER + 4)
    }

    fn field(&self, at: usize) -> Option<u32> {
        be_u32(self.fields, at)
    }

    pub fn encoding(&self) -> Option<u32> {
        self.field(0x1C)
    }

    /// Decodes a value of this record (the full name, an EXTH value) by its encoding
    /// field ([`decode_by_encoding`]).
    pub fn decode(&self, bytes: &[u8]) -> String {
        decode_by_encoding(self.encoding(), bytes)
    }

    pub fn unique_id(&self) -> Option<u32> {
        self.field(0x20)
    }

    /// The file-version field: 1 to 6 for Mobipocket books, 8 for KF8.
    pub fn version(&self) -> Option<u32> {
        self.field(0x24)
    }

    pub fn full_name(&self) -> Option<Range<usize>> {
        let start = self.field(0x54)? as usize;
        let end = start.saturating_add(self.field(0x58)? as usize);
        (end <= self.record.len()).then_some(start..end)
    }

    pub fn has_exth(&self) -> bool {
        self.field(0x80)
            .is_some_and(|flags| flags & EXTH_BLOCK != 0)
    }

    /// The entries of the EXTH block after the MOBI header. No block gives no entries.
    pub fn exth(&self, short: ShortEntry) -> ExthEntries<'a> {
        let length = self.header_length().unwrap_or(0) as usize;
        let start = MOBI_HEADER.saturating_add(length);
        let block = self.record.get(start..start.saturating_add(4)) == Some(b"EXTH");
        ExthEntries {
            record: self.record,
            at: start.saturating_add(12),
            left: if block {
                be_u32(self.record, start.saturating_add(8)).unwrap_or(0)
            } else {
                0
            },
            short,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Header {
    pub compression: u16,
    pub text_length: usize,
    pub text_records: usize,
    pub record_size: usize,
    pub encryption: u16,
    /// `None` for a plain PalmDOC file.
    pub mobi: Option<MobiHeader>,
    pub exth: Vec<(u32, Vec<u8>)>,
}

/// The fields of the MOBI header that the readers of a book use. A field that is past the
/// end of a short (old) header is [`NO_INDEX`] or 0.
#[derive(Debug, Clone, Default)]
pub struct MobiHeader {
    pub header_length: usize,
    pub mobi_type: u32,
    pub encoding: u32,
    pub unique_id: u32,
    /// The file-version field: 1 to 6 for Mobipocket books, 8 for KF8.
    pub version: u32,
    pub first_non_book: u32,
    pub full_name: Option<Range<usize>>,
    pub locale: u32,
    pub first_image: u32,
    pub huff_record: u32,
    pub huff_count: u32,
    pub exth_flags: u32,
    pub drm_offset: u32,
    pub drm_count: u32,
    /// KF8: the record of the FDST (flow division) table.
    pub fdst: u32,
    pub fdst_count: u32,
    pub extra_flags: u16,
    /// The NCX index (the table of contents).
    pub ncx_index: u32,
    /// KF8: the fragment (chunk) index.
    pub fragment_index: u32,
    /// KF8: the skeleton index.
    pub skeleton_index: u32,
    /// KF8: the guide index.
    pub guide_index: u32,
}

/// Decodes a value or the text of a book by the encoding field `encoding`: UTF-8, UTF-16,
/// else Windows-1252. Every reader of a MOBI header decodes by this rule.
pub fn decode_by_encoding(encoding: Option<u32>, bytes: &[u8]) -> String {
    match encoding {
        Some(ENCODING_UTF8) => String::from_utf8_lossy(bytes).into_owned(),
        Some(ENCODING_UTF16LE) => decode_utf16(bytes, false),
        Some(ENCODING_UTF16BE) => decode_utf16(bytes, true),
        _ => crate::meta::decode_cp1252(bytes),
    }
}

/// UTF-16 bytes as text: big-endian if `big_endian`, unless a byte order mark at the
/// start says otherwise. A lone surrogate becomes U+FFFD, and an odd last byte is left
/// out.
fn decode_utf16(bytes: &[u8], big_endian: bool) -> String {
    let (bytes, big_endian) = match bytes {
        [0xFE, 0xFF, rest @ ..] => (rest, true),
        [0xFF, 0xFE, rest @ ..] => (rest, false),
        _ => (bytes, big_endian),
    };
    let units = bytes.chunks_exact(2).map(|pair| {
        if big_endian {
            u16::from_be_bytes([pair[0], pair[1]])
        } else {
            u16::from_le_bytes([pair[0], pair[1]])
        }
    });
    char::decode_utf16(units)
        .map(|c| c.unwrap_or('\u{FFFD}'))
        .collect()
}

/// True if `record` is the end-of-file record of a book ([`END_OF_FILE`]).
pub fn is_end_of_file(record: &[u8]) -> bool {
    record == END_OF_FILE
}

/// The text records of a book: records 1 to `count`, which `record` gives by their number
/// counted from record 0 of the book. A count past the records of the book, or past its
/// end-of-file record, names no more text: the list stops at the last text record that
/// the book holds, and the text that the file holds stays readable. An empty list for a
/// count above 0 means that the book has no text record at all.
pub fn text_records<'a>(count: usize, record: impl Fn(usize) -> Option<&'a [u8]>) -> Vec<&'a [u8]> {
    (1..=count)
        .map_while(record)
        .take_while(|r| !is_end_of_file(r))
        .collect()
}

/// `value`, or `default` for [`NO_INDEX`].
fn or_default(value: u32, default: u32) -> u32 {
    if value == NO_INDEX { default } else { value }
}

impl Header {
    /// Reads record 0. A field past the end of the declared MOBI header is no field. EXTH
    /// flags with all bits set are no flags.
    pub fn parse(record0: &[u8]) -> Result<Header, PalmError> {
        let mut header = Header::parse_for_metadata(record0)?;
        if let Some(mobi) = &header.mobi
            && mobi.exth_flags == 0
        {
            header.exth.clear();
        }
        Ok(header)
    }

    /// Reads record 0 as [`Header::parse`], and EXTH flags with all bits set announce an
    /// EXTH block. The metadata of a book takes what it finds.
    pub fn parse_for_metadata(record0: &[u8]) -> Result<Header, PalmError> {
        if record0.len() < MOBI_HEADER {
            return Err(PalmError::ShortRecord0);
        }
        let mut header = Header {
            compression: be_u16(record0, 0).unwrap_or(0),
            text_length: be_u32(record0, 4).unwrap_or(0) as usize,
            text_records: usize::from(be_u16(record0, 8).unwrap_or(0)),
            record_size: usize::from(be_u16(record0, 10).unwrap_or(0)),
            encryption: be_u16(record0, 12).unwrap_or(0),
            mobi: None,
            exth: Vec::new(),
        };
        let whole = Record0::new(record0);
        if !whole.is_mobi() {
            return Ok(header);
        }
        let length = whole
            .header_length()
            .ok_or(PalmError::TruncatedMobiHeader)? as usize;
        let length = length.min(record0.len() - MOBI_HEADER);
        let record = Record0 {
            record: record0,
            fields: &record0[..MOBI_HEADER + length],
        };
        let f = |at: usize| record.field(at).unwrap_or(NO_INDEX);
        header.mobi = Some(MobiHeader {
            header_length: length,
            mobi_type: f(0x18),
            encoding: or_default(f(0x1C), 1252),
            unique_id: f(0x20),
            version: or_default(f(0x24), 0),
            first_non_book: f(0x50),
            full_name: record.full_name(),
            locale: or_default(f(0x5C), 0),
            first_image: f(0x6C),
            huff_record: f(0x70),
            huff_count: or_default(f(0x74), 0),
            exth_flags: or_default(f(0x80), 0),
            drm_offset: f(0xA8),
            drm_count: or_default(f(0xAC), 0),
            fdst: f(0xC0),
            fdst_count: f(0xC4),
            extra_flags: be_u16(record.fields, 0xF2).unwrap_or(0),
            ncx_index: f(0xF4),
            fragment_index: f(0xF8),
            skeleton_index: f(0xFC),
            guide_index: f(0x104),
        });
        if record.has_exth() {
            header.exth = record
                .exth(ShortEntry::Stops)
                .map(|(kind, data)| (kind, data.to_vec()))
                .collect();
        }
        Ok(header)
    }

    /// True if the text of the book has copy protection: record 0 gives an encryption or a
    /// list of DRM vouchers.
    pub fn is_protected(&self) -> bool {
        self.encryption != 0
            || self
                .mobi
                .as_ref()
                .is_some_and(|mobi| mobi.drm_offset != NO_INDEX && mobi.drm_count > 0)
    }

    pub fn version(&self) -> u32 {
        self.mobi.as_ref().map_or(0, |m| m.version)
    }

    pub fn is_utf8(&self) -> bool {
        self.mobi
            .as_ref()
            .is_some_and(|m| m.encoding == ENCODING_UTF8)
    }

    /// Decodes a value or the text of the book by the encoding field: UTF-8, UTF-16, else
    /// Windows-1252. A byte order mark at the start of UTF-16 bytes gives their order, and
    /// it is not a character of the value.
    pub fn decode(&self, bytes: &[u8]) -> String {
        decode_by_encoding(self.mobi.as_ref().map(|m| m.encoding), bytes)
    }

    /// The EXTH values of one type, in file order.
    pub fn exth_values(&self, kind: u32) -> impl Iterator<Item = &[u8]> + '_ {
        self.exth
            .iter()
            .filter(move |(k, _)| *k == kind)
            .map(|(_, v)| v.as_slice())
    }

    pub fn exth_u32(&self, kind: u32) -> Option<u32> {
        self.exth_values(kind).find_map(|v| be_u32(v, 0))
    }
}

/// Splits each value on `separators`, trims the parts, and removes empty parts and
/// duplicates. The first occurrence of each part keeps its place. The list keeps at most
/// [`MAX_METADATA_LIST`] parts, as the authors, the languages, and the subjects of an EPUB.
/// The MOBI metadata reader and the converter split the authors, the subjects, and the
/// languages of the EXTH block with it.
pub fn split_unique(values: impl Iterator<Item = String>, separators: &[char]) -> Vec<String> {
    // A set of the parts so far: an EXTH record can hold hundreds of thousands of parts,
    // and a compare of each part with every earlier part takes quadratic time
    // (docs/security.md).
    let mut seen: HashSet<String> = HashSet::new();
    let mut out: Vec<String> = Vec::new();
    for value in values {
        for part in value.split(separators) {
            if out.len() >= MAX_METADATA_LIST {
                return out;
            }
            let part = part.trim();
            if !part.is_empty() && seen.insert(part.to_owned()) {
                out.push(part.to_owned());
            }
        }
    }
    out
}

/// Maps the primary language of a Windows locale ID to an ISO 639-1 code.
pub fn locale_language(locale: u32) -> Option<&'static str> {
    Some(match locale & 0xFF {
        0x04 => "zh",
        0x07 => "de",
        0x09 => "en",
        0x0A => "es",
        0x0C => "fr",
        0x10 => "it",
        0x11 => "ja",
        0x12 => "ko",
        0x13 => "nl",
        0x16 => "pt",
        0x19 => "ru",
        0x39 => "hi",
        0x49 => "ta",
        _ => return None,
    })
}

#[cfg(test)]
#[path = "palm_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "palm_utf16_values_tests.rs"]
mod palm_utf16_values_tests;
