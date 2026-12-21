//! The text of a MOBI book as a Kindle counts it. A classic Kindle (firmware 1 to 4) gives
//! the positions of its highlights and of the last reading in bytes of the uncompressed
//! text of the MOBI 6 book (`docs/devices/kindle.md`). This module gives that text and the facts
//! of the header that a device sync needs, without a conversion.

use crate::{ConvertError, mobi, pdb};

/// The largest text of a book on an e-reader that [`mobi_text`] gives (64 MiB). The device
/// code keeps several copies and maps of the text (its sections, its page breaks, the
/// positions of its characters), about 5 bytes for each byte, and each step of a sync
/// stays under 1 GiB. The largest book of `corpus/` has 2.4 MB of text. A longer text
/// gives an error, and the book gets no placed highlights (`docs/security.md`).
pub(crate) const MAX_DEVICE_TEXT: usize = 64 << 20;

/// The text stream and the header facts of a MOBI 6 book (the MOBI 6 part of a combo
/// file).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MobiText {
    /// The uncompressed text of every text record, cut to the text length.
    pub text: Vec<u8>,
    /// True if the text is UTF-8; else it is CP-1252.
    pub utf8: bool,
    /// The text length of the PalmDOC header.
    pub text_length: u32,
    pub unique_id: Option<u32>,
    /// The full name, else the Palm database name.
    pub title: Option<String>,
    /// The authors of the EXTH header (type 100), in order.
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

/// Reads the text stream of the MOBI 6 book in `bytes`. A file with DRM gives
/// [`ConvertError::Drm`]; a file that is not a MOBI or PalmDOC book gives an error.
pub fn mobi_text(bytes: &[u8]) -> Result<MobiText, ConvertError> {
    let section = section(bytes)?;
    let pdb = section.0;
    let section = mobi::Section::new(&pdb, 0, section.1)?;
    let text = section.text_within(MAX_DEVICE_TEXT)?;
    Ok(MobiText {
        utf8: section.header.is_utf8(),
        // The header reads this field from a `u32`.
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

/// The header facts of a MOBI 6 book without its text: cheap for a list of books.
pub fn mobi_facts(bytes: &[u8]) -> Result<MobiText, ConvertError> {
    let section = section(bytes)?;
    let pdb = section.0;
    let section = mobi::Section::new(&pdb, 0, section.1)?;
    Ok(MobiText {
        text: Vec::new(),
        utf8: section.header.is_utf8(),
        // The header reads this field from a `u32`.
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

/// The Palm database and the end of its first book: the `BOUNDARY` record of a combo
/// file, else the end.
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
