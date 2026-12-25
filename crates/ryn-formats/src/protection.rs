use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use ryn_api::Format;

use crate::epub::entry_key;
use crate::epub_check::{MAX_READ, names_drm};
use crate::first_entries::{is_link_entry, open_zip};
use crate::markup::parse_document;
use crate::meta::decode_text_file;
use crate::palm::{self, Header};
use crate::{FormatError, pdf};

const PROTECTION_FILES: [&str; 2] = ["rights.xml", "meta-inf/license.lcpl"];

const ENCRYPTION: &str = "meta-inf/encryption.xml";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protection {
    Drm,
    Password,
}

pub fn protection(path: &Path, format: Format) -> Result<Option<Protection>, FormatError> {
    let has_drm = match format {
        Format::Epub | Format::Oeb => epub(path)?,
        Format::Mobi => mobi(path)?,
        Format::Pdf => return pdf::protection(path),
        Format::Cbz | Format::Cb7 | Format::Cbt => false,
    };
    Ok(has_drm.then_some(Protection::Drm))
}

pub fn is_protected(path: &Path, format: Format) -> Result<bool, FormatError> {
    Ok(protection(path, format)?.is_some())
}

fn epub(path: &Path) -> Result<bool, FormatError> {
    let file = crate::open_no_wait(path)?;
    let mut archive = open_zip(BufReader::new(file))
        // Not UI text: an error of the reader of the file format, for developers.
        .map_err(|e| FormatError::Malformed(format!("ZIP: {e}")))?;
    let mut encryption = None;
    for name in archive.file_names() {
        let Some(key) = entry_key(name) else {
            continue;
        };
        if PROTECTION_FILES.contains(&key.as_str()) {
            return Ok(true);
        }
        if key == ENCRYPTION {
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

fn read_to(file: &mut File, bytes: &mut Vec<u8>, end: u64) -> std::io::Result<()> {
    let more = end.saturating_sub(bytes.len() as u64);
    file.take(more).read_to_end(bytes).map(|_| ())
}

#[cfg(test)]
#[path = "protection_tests.rs"]
mod tests;
