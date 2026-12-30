use std::path::Path;

use ryn_parse::bytes::be_u32;

use crate::html::html_to_text;
use crate::huff::Huff;
use crate::meta::{
    checked_cover, classify_identifier, decode_cp1252, normalize_date, normalize_isbn,
};
use crate::palm::{
    self, COMPRESSION_HUFF, COMPRESSION_NONE, COMPRESSION_PALMDOC, Header, MAX_RECORD_OUTPUT,
    MAX_TEXT, NO_INDEX, PalmError, Pdb, locale_language, split_unique,
};
use crate::{Cover, EmbeddedMetadata, FormatError};

pub fn read_metadata(path: &Path) -> Result<EmbeddedMetadata, FormatError> {
    let data = std::fs::read(path)?;
    Mobi::parse(&data)?.metadata()
}

pub fn extract_text(path: &Path) -> Result<String, FormatError> {
    let data = std::fs::read(path)?;
    Ok(html_to_text(&Mobi::parse(&data)?.markup()?))
}

pub fn text_bytes(data: &[u8]) -> Result<Vec<u8>, FormatError> {
    Mobi::parse(data)?.raw_text()
}

pub fn extract_markup(path: &Path) -> Result<String, FormatError> {
    let data = std::fs::read(path)?;
    Mobi::parse(&data)?.markup()
}

fn malformed(message: &str) -> FormatError {
    FormatError::Malformed(message.to_owned())
}

impl From<PalmError> for FormatError {
    fn from(error: PalmError) -> FormatError {
        malformed(match error {
            // Not UI text: an error of the reader of the file format, for developers.
            PalmError::ShortFile => "the file is shorter than a PalmDB header",
            // Not UI text: an error of the reader of the file format, for developers.
            PalmError::NoRecords => "the PalmDB has no records",
            // Not UI text: an error of the reader of the file format, for developers.
            PalmError::TruncatedList => "the record list is truncated",
            // Not UI text: an error of the reader of the file format, for developers.
            PalmError::BadRecord(_) => "a record offset is out of order or past the end",
            // Not UI text: an error of the reader of the file format, for developers.
            PalmError::ShortRecord0 => "record 0 is shorter than a PalmDOC header",
            // Not UI text: an error of the reader of the file format, for developers.
            PalmError::TruncatedMobiHeader => "the MOBI header is truncated",
        })
    }
}

struct Mobi<'a> {
    pdb: Pdb<'a>,
    header: Header,
}

impl<'a> Mobi<'a> {
    fn parse(data: &'a [u8]) -> Result<Mobi<'a>, FormatError> {
        if data.len() >= palm::HEADER_LENGTH && !palm::is_book(data) {
            return Err(malformed(
                // Not UI text: an error of the reader of the file format, for developers.
                "no BOOKMOBI or TEXtREAd type in the PalmDB header",
            ));
        }
        let pdb = Pdb::parse(data)?;
        let header = Header::parse_for_metadata(pdb.record(0).unwrap_or_default())?;
        Ok(Mobi { pdb, header })
    }

    fn decode(&self, bytes: &[u8]) -> String {
        self.header.decode(bytes)
    }

    fn exth_strings(&self, kind: u32) -> impl Iterator<Item = String> + '_ {
        self.header
            .exth_values(kind)
            .map(|data| self.decode(data).trim().to_owned())
            .filter(|s| !s.is_empty())
    }

    fn metadata(&self) -> Result<EmbeddedMetadata, FormatError> {
        let mut meta = EmbeddedMetadata::default();
        let mobi = self.header.mobi.as_ref();
        let full_name = mobi
            .and_then(|m| m.full_name.clone())
            .and_then(|r| self.pdb.record(0)?.get(r))
            .map(|bytes| self.decode(bytes).trim().to_owned());
        meta.title = self
            .exth_strings(503)
            .next()
            .or(full_name.filter(|t| !t.is_empty()))
            .or_else(|| {
                let name = decode_cp1252(self.pdb.name).trim().to_owned();
                (!name.is_empty()).then_some(name)
            });
        meta.authors = split_unique(self.exth_strings(100), &['&', ';']);
        meta.publisher = self.exth_strings(101).next();
        meta.description = self.exth_strings(103).next();
        if let Some(isbn) = self.exth_strings(104).find_map(|v| normalize_isbn(&v)) {
            meta.identifiers.insert("isbn".into(), isbn);
        }
        if let Some(asin) = self.exth_strings(113).chain(self.exth_strings(504)).next()
            && let Some((scheme, value)) = classify_identifier(Some("mobi-asin"), &asin)
        {
            meta.identifiers.insert(scheme, value);
        }
        meta.subjects = split_unique(self.exth_strings(105), &[';']);
        meta.pubdate = self.exth_strings(106).find_map(|d| normalize_date(&d));
        meta.languages = split_unique(self.exth_strings(524), &[]);
        if meta.languages.is_empty()
            && let Some(language) = mobi.and_then(|m| locale_language(m.locale))
        {
            meta.languages.push(language.to_owned());
        }
        meta.cover = self.cover();
        Ok(meta)
    }

    fn cover(&self) -> Option<Cover> {
        let first_image = self.header.mobi.as_ref()?.first_image;
        if first_image == NO_INDEX {
            return None;
        }
        [201, 202].into_iter().find_map(|kind| {
            let offset = be_u32(self.header.exth_values(kind).next()?, 0)?;
            if offset == NO_INDEX {
                return None;
            }
            let index = first_image.checked_add(offset)? as usize;
            checked_cover(self.pdb.record(index)?.to_vec())
        })
    }

    fn markup(&self) -> Result<String, FormatError> {
        let text = self.raw_text()?;
        let flows = self.header.flows(text.len(), |i| self.pdb.record(i));
        Ok(self.decode(&text[flows[0].clone()]))
    }

    fn raw_text(&self) -> Result<Vec<u8>, FormatError> {
        if self.header.encryption != 0 {
            // Not UI text: an error of the reader of the file format, for developers.
            return Err(FormatError::Unsupported("DRM-encrypted MOBI text".into()));
        }
        let huff = match self.header.compression {
            COMPRESSION_NONE | COMPRESSION_PALMDOC => None,
            COMPRESSION_HUFF => Some(Huff::of_book(&self.header, |i| self.pdb.record(i))?),
            other => {
                return Err(FormatError::Unsupported(format!(
                    // Not UI text: an error of the reader of the file format, for developers.
                    "MOBI text compression {other}"
                )));
            }
        };
        let flags = self.header.mobi.as_ref().map_or(0, |m| m.extra_flags);
        let mut text = Vec::new();
        let records = palm::text_records(self.header.text_records, |index| self.pdb.record(index));
        if records.is_empty() && self.header.text_records > 0 {
            // Not UI text: an error of the reader of the file format, for developers.
            return Err(malformed("a text record is missing"));
        }
        for record in records {
            let trailing = trailing_entries_size(record, flags)
                // Not UI text: an error of the reader of the file format, for developers.
                .ok_or_else(|| malformed("the trailing entries of a text record do not fit"))?;
            let body = &record[..record.len() - trailing];
            match (&huff, self.header.compression) {
                (Some(huff), _) => text.extend(huff.decompress(body)?),
                (None, COMPRESSION_PALMDOC) => text.extend(palmdoc_decompress(body)?),
                (None, _) => text.extend_from_slice(body),
            }
            if text.len() > MAX_TEXT {
                return Err(malformed(
                    // Not UI text: an error of the reader of the file format, for developers.
                    "the text is longer than the limit of a MOBI book",
                ));
            }
        }
        if self.header.text_length > 0 && text.len() > self.header.text_length {
            text.truncate(self.header.text_length);
        }
        Ok(text)
    }
}

pub fn palmdoc_decompress(input: &[u8]) -> Result<Vec<u8>, FormatError> {
    // Not UI text: an error of the reader of the file format, for developers.
    let truncated = || FormatError::Malformed("truncated PalmDOC data".into());
    let mut out = Vec::with_capacity(input.len().saturating_mul(2).min(MAX_RECORD_OUTPUT));
    let mut i = 0;
    while i < input.len() {
        let b = input[i];
        i += 1;
        match b {
            0x01..=0x08 => {
                let run = input.get(i..i + usize::from(b)).ok_or_else(truncated)?;
                out.extend_from_slice(run);
                i += usize::from(b);
            }
            0x80..=0xBF => {
                let low = *input.get(i).ok_or_else(truncated)?;
                i += 1;
                let pair = (u16::from(b) << 8 | u16::from(low)) & 0x3FFF;
                let distance = usize::from(pair >> 3);
                let length = usize::from(pair & 0x07) + 3;
                if distance == 0 || distance > out.len() {
                    return Err(FormatError::Malformed(format!(
                        // Not UI text: an error of the reader of the file format, for developers.
                        "PalmDOC back-reference distance {distance} at output length {}",
                        out.len()
                    )));
                }
                let start = out.len() - distance;
                if distance >= length {
                    out.extend_from_within(start..start + length);
                } else {
                    // The source overlaps the bytes that the copy writes.
                    for k in 0..length {
                        out.push(out[start + k]);
                    }
                }
            }
            0xC0..=0xFF => {
                out.push(b' ');
                out.push(b ^ 0x80);
            }
            _ => out.push(b),
        }
        if out.len() > MAX_RECORD_OUTPUT {
            return Err(FormatError::Malformed(
                // Not UI text: an error of the reader of the file format, for developers.
                "a PalmDOC record decompresses to too many bytes".into(),
            ));
        }
    }
    Ok(out)
}

/// The size of an entry, with its size bytes, stands at its end, backward: 7 bits per byte, and the
/// byte with the high bit set comes first. The entry of the highest bit is last in the record.
/// Bit 0 is the multibyte entry, the innermost one. Its last byte holds its size minus 1 in the low
/// two bits.
pub fn trailing_entries_size(record: &[u8], flags: u16) -> Option<usize> {
    let mut size = 0usize;
    for bit in (1..16).rev() {
        if flags & (1 << bit) == 0 {
            continue;
        }
        let end = record.len().checked_sub(size)?;
        let mut value = 0usize;
        for (k, &byte) in record[..end].iter().rev().take(4).enumerate() {
            value |= usize::from(byte & 0x7F) << (7 * k);
            if byte & 0x80 != 0 {
                break;
            }
        }
        if end == 0 {
            return None;
        }
        size = size.checked_add(value)?;
        if size > record.len() {
            return None;
        }
    }
    if flags & 1 != 0 {
        let end = record.len().checked_sub(size)?;
        let last = *record[..end].last()?;
        size += usize::from(last & 0x03) + 1;
        if size > record.len() {
            return None;
        }
    }
    Some(size)
}

#[cfg(test)]
#[path = "mobi_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "mobi_hostile_books_tests.rs"]
mod mobi_hostile_books_tests;
