//! A classic Kindle (firmware 1 to 4) gives the positions of its highlights in bytes of the
//! uncompressed text of the MOBI 6 book.

use crate::{ConvertError, mobi, pdb};

/// The largest text of a device book. The device code needs about 5 bytes for each byte, and a step
/// of a sync stays under 1 GiB.
pub(crate) const MAX_DEVICE_TEXT: usize = if cfg!(test) { 4 << 20 } else { 64 << 20 };

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MobiText {
    pub text: Vec<u8>,
    pub utf8: bool,
    pub text_length: u32,
    pub unique_id: Option<u32>,
    pub title: Option<String>,
    pub authors: Vec<String>,
}

impl MobiText {
    pub fn decode(&self, bytes: &[u8]) -> String {
        if self.utf8 {
            String::from_utf8_lossy(bytes).into_owned()
        } else {
            ryn_formats::decode_cp1252(bytes)
        }
    }
}

pub fn mobi_text(bytes: &[u8]) -> Result<MobiText, ConvertError> {
    let section = section(bytes)?;
    let pdb = section.0;
    let section = mobi::Section::new(&pdb, 0, section.1)?;
    let text = section.text_within(MAX_DEVICE_TEXT)?;
    Ok(MobiText {
        utf8: section.header.is_utf8(),
        text_length: section.header.text_length as u32,
        unique_id: section.header.mobi.as_ref().map(|m| m.unique_id),
        title: section.full_name(),
        authors: section
            .header
            .exth_values(100)
            .map(|v| section.decode(v).trim().to_owned())
            .filter(|a| !a.is_empty())
            .collect(),
        text,
    })
}

pub fn mobi_facts(bytes: &[u8]) -> Result<MobiText, ConvertError> {
    let section = section(bytes)?;
    let pdb = section.0;
    let section = mobi::Section::new(&pdb, 0, section.1)?;
    Ok(MobiText {
        text: Vec::new(),
        utf8: section.header.is_utf8(),
        text_length: section.header.text_length as u32,
        unique_id: section.header.mobi.as_ref().map(|m| m.unique_id),
        title: section.full_name(),
        authors: section
            .header
            .exth_values(100)
            .map(|v| section.decode(v).trim().to_owned())
            .filter(|a| !a.is_empty())
            .collect(),
    })
}

fn section(bytes: &[u8]) -> Result<(pdb::Pdb<'_>, usize), ConvertError> {
    if !ryn_formats::palm::is_book(bytes) {
        return Err(ConvertError::Unsupported(
            // Not UI text: a detail of the converter, for developers.
            "not a MOBI or PalmDOC book".into(),
        ));
    }
    let pdb = pdb::Pdb::parse(bytes)?;
    let end = pdb.boundary().unwrap_or(pdb.record_count());
    Ok((pdb, end))
}

#[cfg(test)]
#[path = "device_text_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "device_text_limit_tests.rs"]
mod device_text_limit_tests;
