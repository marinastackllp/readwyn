//! The facts of a book file that the list of the device's books needs: its title, its
//! authors, its text length, its unique ID, and its ASIN. Only the Palm database header and
//! record 0 are read, so a list of many books stays fast. The layout is the one of the
//! MobileRead wiki pages "PDB" and "MOBI".

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

use ryn_formats::palm::{self, Record0, ShortEntry};

/// What record 0 of a MOBI or PalmDOC book tells.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BookHeader {
    /// The full name of the MOBI header, else the Palm database name.
    pub title: Option<String>,
    /// The EXTH authors (type 100).
    pub authors: Vec<String>,
    /// The length of the uncompressed text, in bytes: the unit of the Kindle's positions.
    pub text_length: u32,
    pub unique_id: Option<u32>,
    /// The EXTH ASIN (type 113).
    pub asin: Option<String>,
    /// The EXTH content type (type 501), for example `EBOK` or `PDOC`.
    pub cde_type: Option<String>,
    /// The file version of the MOBI header: 6 and lower for MOBI 7, 8 for KF8.
    pub version: Option<u32>,
}

/// A decoded name or value of a book as the device list shows it: without the NUL
/// characters and the spaces at its ends, in NFC.
fn tidy(text: &str) -> String {
    ryn_device::nfc(text.trim_matches(char::from(0)).trim())
}

/// The most bytes of an ASIN or a content type that the header keeps.
const MAX_KEY: usize = 64;

/// True if `value` can name a book as an ASIN or a content type: 1 to [`MAX_KEY`] ASCII
/// letters, digits, `-`, and `_`. An ASIN of the Kindle store has 10 letters and digits,
/// a content type 4 letters, and the ASIN of a sent book can be a UUID. The items of
/// `system/collections.json` join the ASIN and the type with `#` and `^`, and the
/// collections and the vocabulary match a book by them, so a value with another character
/// could name another item: the header keeps no such value, and the book goes by its path
/// (`docs/security.md`).
fn is_key(value: &str) -> bool {
    (1..=MAX_KEY).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Reads the header of the book at `path`. `None` for a file that is not a MOBI or
/// PalmDOC book (a PDF, a text file, a KFX container), and for a file that the disk cannot
/// read: [`read_header_checked`] tells it apart.
pub fn read_header(path: &Path) -> Option<BookHeader> {
    read_header_checked(path).ok().flatten()
}

/// As [`read_header`], but a fault of the disk is an error, not "no header"
/// ([`crate::no_data`]): a sync that read the book without its header would plan other
/// changes (`docs/devices/kindle.md`, "A sync that stops").
pub fn read_header_checked(path: &Path) -> io::Result<Option<BookHeader>> {
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(e) => return crate::no_data(e),
    };
    let mut head = vec![0u8; palm::HEADER_LENGTH];
    if let Err(e) = file.read_exact(&mut head) {
        return crate::no_data(e);
    }
    if !palm::is_book(&head) {
        return Ok(None);
    }
    let Some(count) = palm::record_count(&head).filter(|&count| count > 0) else {
        return Ok(None);
    };
    head.resize(palm::HEADER_LENGTH + 8 * count.min(2), 0);
    if let Err(e) = file.read_exact(&mut head[palm::HEADER_LENGTH..]) {
        return crate::no_data(e);
    }
    let Some(start) = palm::record_start(&head, 0).map(u64::from) else {
        return Ok(None);
    };
    let length = match file.metadata() {
        Ok(meta) => meta.len(),
        Err(e) => return crate::no_data(e),
    };
    let end = if count > 1 {
        match palm::record_start(&head, 1) {
            Some(end) => u64::from(end),
            None => return Ok(None),
        }
    } else {
        length
    };
    if end <= start || end > length || end - start > 1 << 20 {
        return Ok(None);
    }
    let mut record0 = vec![0u8; (end - start) as usize];
    if let Err(e) = file.seek(SeekFrom::Start(start)) {
        return crate::no_data(e);
    }
    if let Err(e) = file.read_exact(&mut record0) {
        return crate::no_data(e);
    }
    Ok(Some(parse_record0(&record0, &head[..32])))
}

pub fn parse_record0(record0: &[u8], name: &[u8]) -> BookHeader {
    let record = Record0::new(record0);
    let mut header = BookHeader {
        text_length: record.text_length().unwrap_or(0),
        ..BookHeader::default()
    };
    let palm_name = tidy(&ryn_formats::decode_cp1252(palm::database_name(name)));
    if !record.is_mobi() {
        header.title = (!palm_name.is_empty()).then_some(palm_name);
        return header;
    }
    header.unique_id = record.unique_id();
    header.version = record.version();
    let full_name = record
        .full_name()
        .and_then(|range| record0.get(range))
        .map(|bytes| tidy(&record.decode(bytes)));
    header.title = full_name
        .filter(|t| !t.is_empty())
        .or_else(|| (!palm_name.is_empty()).then_some(palm_name));
    if record.has_exth() {
        for (kind, data) in record.exth(ShortEntry::GivesNoData) {
            match kind {
                100 => {
                    let author = tidy(&record.decode(data));
                    if !author.is_empty() {
                        header.authors.push(author);
                    }
                }
                113 => header.asin = Some(tidy(&record.decode(data))).filter(|a| is_key(a)),
                501 => header.cde_type = Some(tidy(&record.decode(data))).filter(|a| is_key(a)),
                _ => {}
            }
        }
    }
    header
}

#[cfg(test)]
#[path = "header_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "header_plain_keys_tests.rs"]
mod header_plain_keys_tests;
