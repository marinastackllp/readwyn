use std::collections::HashSet;
use std::ops::Range;

use ryn_parse::bytes::{be_u16, be_u32};

use crate::epub::MAX_METADATA_LIST;

pub const HEADER_LENGTH: usize = 78;

pub const BOUNDARY: &[u8; 8] = b"BOUNDARY";

pub const NO_INDEX: u32 = u32::MAX;
pub const ENCODING_UTF8: u32 = 65001;
/// The MobileRead wiki names only 1252 and 65001, but an odd file can give these.
pub const ENCODING_UTF16LE: u32 = 1200;
pub const ENCODING_UTF16BE: u32 = 1201;

/// For every compression. The count of text records has 16 bits, and a record holds 4,096 bytes of
/// text.
pub const MAX_TEXT: usize = 256 << 20;

/// 16 times the largest record: the MOBI header gives the size of a text record in 16 bits.
pub const MAX_RECORD_OUTPUT: usize = 1 << 20;

pub const END_OF_FILE: &[u8; 4] = b"\xe9\x8e\r\n";

pub const COMPRESSION_NONE: u16 = 1;
pub const COMPRESSION_PALMDOC: u16 = 2;
pub const COMPRESSION_HUFF: u16 = 17480;

const EXTH_BLOCK: u32 = 0x40;

const MOBI_HEADER: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PalmError {
    ShortFile,
    NoRecords,
    TruncatedList,
    BadRecord(usize),
    ShortRecord0,
    TruncatedMobiHeader,
}

pub fn is_book(head: &[u8]) -> bool {
    matches!(head.get(60..68), Some(b"BOOKMOBI" | b"TEXtREAd"))
}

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

pub fn database_name(head: &[u8]) -> &[u8] {
    let name = &head[..head.len().min(32)];
    name.split(|&b| b == 0).next().unwrap_or_default()
}

/// The Palm header, the record list, and record 0: what the title and the text length of a book
/// need.
pub const MAX_HEAD: u64 = 4 << 20;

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

    /// kindlegen also puts a `BOUNDARY` record before the HD image container (`CONT`, `CRES`). That
    /// one does not start a book.
    pub fn boundary(&self) -> Option<usize> {
        let last_text = self.record(0).and_then(|r| be_u16(r, 8)).unwrap_or(0);
        (0..self.record_count()).find(|&i| {
            let next = self.record(i + 1).unwrap_or_default();
            self.record(i).is_some_and(|r| r.starts_with(BOUNDARY))
                && !next.starts_with(b"CONT")
                && !next.starts_with(b"CRES")
                // The text of a book can hold the word at the start of a record.
                && (i > usize::from(last_text) || Record0::new(next).is_mobi())
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortEntry {
    Stops,
    GivesNoData,
}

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

#[derive(Debug, Clone, Copy)]
pub struct Record0<'a> {
    record: &'a [u8],
    fields: &'a [u8],
}

impl<'a> Record0<'a> {
    /// Also reads a field past the declared end of the MOBI header.
    pub fn new(record: &'a [u8]) -> Record0<'a> {
        Record0 {
            record,
            fields: record,
        }
    }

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

    pub fn decode(&self, bytes: &[u8]) -> String {
        decode_by_encoding(self.encoding(), bytes)
    }

    pub fn unique_id(&self) -> Option<u32> {
        self.field(0x20)
    }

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
    pub mobi: Option<MobiHeader>,
    pub exth: Vec<(u32, Vec<u8>)>,
}

#[derive(Debug, Clone, Default)]
pub struct MobiHeader {
    pub header_length: usize,
    pub mobi_type: u32,
    pub encoding: u32,
    pub unique_id: u32,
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
    pub fdst: u32,
    pub fdst_count: u32,
    pub extra_flags: u16,
    pub ncx_index: u32,
    pub fragment_index: u32,
    pub skeleton_index: u32,
    pub guide_index: u32,
}

pub fn decode_by_encoding(encoding: Option<u32>, bytes: &[u8]) -> String {
    match encoding {
        Some(ENCODING_UTF8) => String::from_utf8_lossy(bytes).into_owned(),
        Some(ENCODING_UTF16LE) => decode_utf16(bytes, false),
        Some(ENCODING_UTF16BE) => decode_utf16(bytes, true),
        _ => crate::meta::decode_cp1252(bytes),
    }
}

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

pub fn is_end_of_file(record: &[u8]) -> bool {
    record == END_OF_FILE
}

pub fn text_records<'a>(count: usize, record: impl Fn(usize) -> Option<&'a [u8]>) -> Vec<&'a [u8]> {
    (1..=count)
        .map_while(record)
        .take_while(|r| !is_end_of_file(r))
        .collect()
}

/// The converter makes a file of the EPUB of each flow. A real book has one for each style sheet
/// and each SVG image.
const MAX_FLOWS: usize = 10_000;

fn or_default(value: u32, default: u32) -> u32 {
    if value == NO_INDEX { default } else { value }
}

impl Header {
    pub fn parse(record0: &[u8]) -> Result<Header, PalmError> {
        let mut header = Header::parse_for_metadata(record0)?;
        if let Some(mobi) = &header.mobi
            && mobi.exth_flags == 0
        {
            header.exth.clear();
        }
        Ok(header)
    }

    /// EXTH flags with all bits set announce an EXTH block here, and are no flags in
    /// [`Header::parse`].
    pub fn parse_for_metadata(record0: &[u8]) -> Result<Header, PalmError> {
        if record0.len() < MOBI_HEADER {
            return Err(PalmError::ShortRecord0);
        }
        let mut header = Header {
            compression: be_u16(record0, 0).unwrap_or(0),
            text_length: be_u32(record0, 4).unwrap_or(0) as usize,
            text_records: usize::from(be_u16(record0, 8).unwrap_or(0)),
            record_size: usize::from(be_u16(record0, 10).unwrap_or(0)),
            encryption: 0,
            mobi: None,
            exth: Vec::new(),
        };
        let whole = Record0::new(record0);
        if !whole.is_mobi() {
            // A plain PalmDOC book keeps its reading position in the bytes of the encryption field.
            return Ok(header);
        }
        header.encryption = be_u16(record0, 12).unwrap_or(0);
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

    /// Never empty: a text without a list of flows is one flow. Flow 0 is the XHTML of the book, and
    /// the others are its CSS and SVG.
    pub fn flows<'a>(
        &self,
        text_length: usize,
        record: impl Fn(usize) -> Option<&'a [u8]>,
    ) -> Vec<Range<usize>> {
        let mut flows = Vec::new();
        if let Some(fdst) = self
            .mobi
            .as_ref()
            .and_then(|mobi| record(mobi.fdst as usize))
            .filter(|fdst| fdst.starts_with(b"FDST"))
        {
            let count = be_u32(fdst, 8).unwrap_or(0) as usize;
            // Flows that overlap must not copy more than the text.
            let mut previous_end = 0;
            for i in 0..count.min(MAX_FLOWS) {
                let (Some(start), Some(end)) = (be_u32(fdst, 12 + i * 8), be_u32(fdst, 16 + i * 8))
                else {
                    break;
                };
                let start = (start as usize).max(previous_end).min(text_length);
                let end = (end as usize).min(text_length).max(start);
                flows.push(start..end);
                previous_end = end;
            }
        }
        if flows.is_empty() {
            flows.push(0..text_length);
        }
        flows
    }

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

    pub fn decode(&self, bytes: &[u8]) -> String {
        decode_by_encoding(self.mobi.as_ref().map(|m| m.encoding), bytes)
    }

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

pub fn split_unique(values: impl Iterator<Item = String>, separators: &[char]) -> Vec<String> {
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
