//! In a combo file, the record numbers in the headers of the KF8 book count from its own record 0,
//! after the `BOUNDARY` record.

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
    pub base: usize,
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

    pub fn record(&self, index: usize) -> Option<&'a [u8]> {
        let absolute = self.base.checked_add(index)?;
        (absolute < self.end)
            .then(|| self.pdb.record(absolute))
            .flatten()
    }

    pub fn record_at(&self, index: u32) -> Option<&'a [u8]> {
        (index != NO_INDEX)
            .then(|| self.record(index as usize))
            .flatten()
    }

    /// A combo file keeps the images of both books before the `BOUNDARY` record, so this also reads
    /// outside the book.
    pub fn absolute_record(&self, index: usize) -> Option<&'a [u8]> {
        self.pdb.record(index)
    }

    pub fn record0(&self) -> &'a [u8] {
        self.record(0).unwrap_or_default()
    }

    pub fn text(&self) -> Result<Vec<u8>, ConvertError> {
        self.text_within(MAX_TEXT)
    }

    pub fn text_within(&self, limit: usize) -> Result<Vec<u8>, ConvertError> {
        let header = &self.header;
        if header.is_protected() {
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
        // A file of a few bytes can claim a text of 4 GiB: reserve only for the records that the
        // book holds.
        let present = header
            .text_records
            .min(self.end.saturating_sub(self.base).saturating_sub(1));
        let reserve = header
            .text_length
            .min(present.saturating_mul(header.record_size))
            .min(limit);
        let mut text = Vec::with_capacity(reserve);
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

    pub fn decode(&self, bytes: &[u8]) -> String {
        self.header.decode(bytes)
    }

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
