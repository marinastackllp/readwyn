//! One book in a Palm database. `ryn_formats::palm` reads its headers.
//!
//! A combo file holds two books in one Palm database: a MOBI 6 book in the records before
//! the `BOUNDARY` record, and a KF8 book from the record after it. The record numbers in the
//! headers of the KF8 book count from its own record 0. The layout follows the MobileRead
//! wiki (MOBI, PalmDOC, EXTH, KF8).

// `MAX_TEXT` is the largest text that `Section::text` gives: the limit of every reader
// of the text of a MOBI or PalmDOC book (`ryn_formats::palm`, `docs/security.md`).
pub use ryn_formats::palm::{
    COMPRESSION_HUFF, COMPRESSION_NONE, COMPRESSION_PALMDOC, ENCODING_UTF8, Header, MAX_TEXT,
    NO_INDEX,
};

use crate::ConvertError;
use crate::huff::Huff;
use crate::pdb::Pdb;

#[derive(Debug, Clone)]
pub struct Section<'a> {
    pub pdb: &'a Pdb<'a>,
    /// The record number of record 0 of this book in the Palm database.
    pub base: usize,
    /// The record number after the last record of this book.
    pub end: usize,
    pub header: Header,
}

impl<'a> Section<'a> {
    pub fn new(pdb: &'a Pdb<'a>, base: usize, end: usize) -> Result<Section<'a>, ConvertError> {
        let record0 = pdb
            .record(base)
            // Not UI text: a detail of the converter, for developers.
            .ok_or_else(|| ConvertError::corrupt("the book has no record 0"))?;
        let header = Header::parse(record0)?;
        Ok(Section {
            pdb,
            base,
            end,
            header,
        })
    }

    /// Record `index` of this book, counted from its record 0.
    pub fn record(&self, index: usize) -> Option<&'a [u8]> {
        let absolute = self.base.checked_add(index)?;
        (absolute < self.end)
            .then(|| self.pdb.record(absolute))
            .flatten()
    }

    /// Like [`Section::record`] for a header field, which can be [`NO_INDEX`].
    pub fn record_at(&self, index: u32) -> Option<&'a [u8]> {
        (index != NO_INDEX)
            .then(|| self.record(index as usize))
            .flatten()
    }

    /// Record `index` of the Palm database, also outside this book. A combo file keeps
    /// the images of both books before the `BOUNDARY` record.
    pub fn absolute_record(&self, index: usize) -> Option<&'a [u8]> {
        self.pdb.record(index)
    }

    pub fn record0(&self) -> &'a [u8] {
        self.record(0).unwrap_or_default()
    }

    /// The decompressed text of all text records, cut to the text length.
    pub fn text(&self) -> Result<Vec<u8>, ConvertError> {
        self.text_within(MAX_TEXT)
    }

    /// As [`Section::text`], with `limit` bytes in place of [`MAX_TEXT`]: a longer text is
    /// an error.
    pub fn text_within(&self, limit: usize) -> Result<Vec<u8>, ConvertError> {
        let header = &self.header;
        if header.encryption != 0 {
            return Err(ConvertError::Drm);
        }
        if let Some(mobi) = &header.mobi
            && mobi.drm_offset != NO_INDEX
            && mobi.drm_count > 0
        {
            return Err(ConvertError::Drm);
        }
        let huff = match header.compression {
            COMPRESSION_NONE | COMPRESSION_PALMDOC => None,
            COMPRESSION_HUFF => {
                let mobi = header.mobi.as_ref().ok_or_else(|| {
                    // Not UI text: a detail of the converter, for developers.
                    ConvertError::corrupt("HUFF compression without a MOBI header")
                })?;
                let first = mobi.huff_record as usize;
                let records: Vec<&[u8]> = (0..mobi.huff_count as usize)
                    .map(|i| {
                        self.record(first + i)
                            // Not UI text: a detail of the converter, for developers.
                            .ok_or_else(|| ConvertError::corrupt("a HUFF/CDIC record is missing"))
                    })
                    .collect::<Result<_, _>>()?;
                Some(Huff::new(&records)?)
            }
            other => {
                return Err(ConvertError::Unsupported(format!(
                    // Not UI text: a detail of the converter, for developers.
                    "text compression {other}"
                )));
            }
        };
        let flags = header.mobi.as_ref().map_or(0, |m| m.extra_flags);
        // Reserve for the text records that the book holds, not for the text length of
        // the header: a file of a few bytes can claim a text of 4 GiB.
        let present = header
            .text_records
            .min(self.end.saturating_sub(self.base).saturating_sub(1));
        let reserve = header
            .text_length
            .min(present.saturating_mul(header.record_size))
            .min(limit);
        let mut text = Vec::with_capacity(reserve);
        // A count of text records past the records of the book, or past its end-of-file
        // record, names no more text: the text stops at the last text record that the
        // book holds (`ryn_formats::palm::text_records`).
        let records = ryn_formats::palm::text_records(header.text_records, |i| self.record(i));
        if records.is_empty() && header.text_records > 0 {
            // Not UI text: a detail of the converter, for developers.
            return Err(ConvertError::corrupt("text record 1 is missing"));
        }
        for (index, record) in (1usize..).zip(records) {
            let trailing = ryn_formats::trailing_entries_size(record, flags).ok_or_else(|| {
                ConvertError::corrupt(format!(
                    // Not UI text: a detail of the converter, for developers.
                    "the trailing entries of text record {index} do not fit"
                ))
            })?;
            let body = &record[..record.len() - trailing];
            match (header.compression, &huff) {
                (COMPRESSION_PALMDOC, _) => {
                    let decoded = ryn_formats::palmdoc_decompress(body)
                        // Not UI text: a detail of the converter, for developers.
                        .map_err(|e| ConvertError::corrupt(format!("text record {index}: {e}")))?;
                    text.extend(decoded);
                }
                // `Huff::decompress` limits the output of one record; `limit` below
                // limits the book.
                (COMPRESSION_HUFF, Some(huff)) => text.extend(huff.decompress(body)?),
                _ => text.extend_from_slice(body),
            }
            if text.len() > limit {
                return Err(ConvertError::corrupt(format!(
                    // Not UI text: a detail of the converter, for developers.
                    "the text is longer than {limit} bytes"
                )));
            }
        }
        if header.text_length > 0 && text.len() > header.text_length {
            text.truncate(header.text_length);
        }
        Ok(text)
    }

    /// Decodes a value or the text by the encoding field (`Header::decode`).
    pub fn decode(&self, bytes: &[u8]) -> String {
        self.header.decode(bytes)
    }

    /// The full name in record 0, or the Palm database name.
    pub fn full_name(&self) -> Option<String> {
        let name = self
            .header
            .mobi
            .as_ref()
            .and_then(|m| m.full_name.clone())
            .and_then(|r| self.record0().get(r))
            .map(|b| self.decode(b).trim().to_owned())
            .filter(|n| !n.is_empty());
        name.or_else(|| {
            let name = ryn_formats::decode_cp1252(self.pdb.name).trim().to_owned();
            (!name.is_empty()).then_some(name)
        })
    }
}

#[cfg(test)]
#[path = "mobi_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "mobi_huff_text_output_limit_tests.rs"]
mod mobi_huff_text_output_limit_tests;
