//! The copy protection of a book file: only whether the file has it. Readwyn never opens
//! or removes it, so a book with it does not come into a library.

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use ryn_api::Format;

use crate::epub_check::{MAX_READ, names_drm};
use crate::first_entries::{is_link_entry, open_zip};
use crate::markup::parse_document;
use crate::meta::decode_text_file;
use crate::palm::{self, Header};
use crate::{FormatError, pdf};

/// The files that only an EPUB with copy protection has, by their lowercase names:
/// `rights.xml` of a book of the Kobo store, and the license of Readium LCP.
const PROTECTION_FILES: [&str; 2] = ["rights.xml", "meta-inf/license.lcpl"];

/// The name of the file of an EPUB that lists its encrypted files, in lowercase.
const ENCRYPTION: &str = "meta-inf/encryption.xml";

/// True if the book file at `path` has copy protection:
///
/// - EPUB, KEPUB, OEB: it has one of [`PROTECTION_FILES`], or its
///   `META-INF/encryption.xml` names an algorithm that is not font obfuscation.
/// - MOBI, AZW, AZW3: record 0 gives an encryption or a list of DRM vouchers.
/// - PDF: its trailer has `Encrypt`. The app does not read such a PDF, also if it opens
///   without a password elsewhere.
/// - A comic has none.
///
/// It reads the list of the entries of a ZIP file and at most one entry, and the head of a
/// MOBI. A file that is no whole book gives an error.
pub fn is_protected(path: &Path, format: Format) -> Result<bool, FormatError> {
    match format {
        Format::Epub | Format::Oeb => epub(path),
        Format::Mobi => mobi(path),
        Format::Pdf => pdf::is_encrypted(path),
        Format::Cbz | Format::Cb7 | Format::Cbt => Ok(false),
    }
}

fn epub(path: &Path) -> Result<bool, FormatError> {
    let file = crate::open_no_wait(path)?;
    let mut archive = open_zip(BufReader::new(file))
        // Not UI text: an error of the reader of the file format, for developers.
        .map_err(|e| FormatError::Malformed(format!("ZIP: {e}")))?;
    let mut encryption = None;
    for name in archive.file_names() {
        let lower = name.to_ascii_lowercase();
        if PROTECTION_FILES.contains(&lower.as_str()) {
            return Ok(true);
        }
        if lower == ENCRYPTION {
            encryption.get_or_insert_with(|| name.to_owned());
        }
    }
    let Some(name) = encryption else {
        return Ok(false);
    };
    let entry = archive
        .by_name(&name)
        // Not UI text: an error of the reader of the file format, for developers.
        .map_err(|e| FormatError::Malformed(format!("ZIP: {e}")))?;
    if is_link_entry(&entry) {
        return Ok(false);
    }
    let mut bytes = Vec::new();
    entry.take(MAX_READ).read_to_end(&mut bytes)?;
    Ok(names_drm(&parse_document(&decode_text_file(&bytes))))
}

fn mobi(path: &Path) -> Result<bool, FormatError> {
    let mut file = crate::open_no_wait(path)?;
    let len = file.metadata()?.len();
    let mut head = Vec::new();
    read_to(&mut file, &mut head, (palm::HEADER_LENGTH + 16) as u64)?;
    // Not UI text: an error of the reader of the file format, for developers.
    let damaged = || FormatError::Malformed("no whole record 0".to_owned());
    let end = palm::record_0_end(&head, len).ok_or_else(damaged)?;
    read_to(&mut file, &mut head, end)?;
    let start = palm::record_start(&head, 0).ok_or_else(damaged)? as usize;
    let end = usize::try_from(end).map_err(|_| damaged())?;
    let header = Header::parse(head.get(start..end).ok_or_else(damaged)?)?;
    Ok(header.is_protected())
}

/// Reads `file` on, until `bytes` holds `end` bytes or the file ends.
fn read_to(file: &mut File, bytes: &mut Vec<u8>, end: u64) -> std::io::Result<()> {
    let more = end.saturating_sub(bytes.len() as u64);
    file.take(more).read_to_end(bytes).map(|_| ())
}

#[cfg(test)]
#[path = "protection_tests.rs"]
mod tests;
