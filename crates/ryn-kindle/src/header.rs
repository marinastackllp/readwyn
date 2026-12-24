use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

use ryn_formats::palm::{self, Record0, ShortEntry};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BookHeader {
    pub title: Option<String>,
    pub authors: Vec<String>,
    /// In bytes of the uncompressed text: the unit of the Kindle's positions.
    pub text_length: u32,
    pub unique_id: Option<u32>,
    pub asin: Option<String>,
    pub cde_type: Option<String>,
    pub version: Option<u32>,
    pub combo: bool,
    pub protected: bool,
}

fn tidy(text: &str) -> String {
    ryn_device::nfc(text.trim_matches(char::from(0)).trim())
}

/// The most bytes of an ASIN or a content type that the header keeps.
const MAX_KEY: usize = 64;

/// `system/collections.json` joins the ASIN and the type with `#` and `^`, so a value with another
/// character could name another item.
fn is_key(value: &str) -> bool {
    (1..=MAX_KEY).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

pub fn read_header(path: &Path) -> Option<BookHeader> {
    read_header_checked(path).ok().flatten()
}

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
    header.protected = palm::Header::parse_for_metadata(record0).is_ok_and(|h| h.is_protected());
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
                121 => {
                    header.combo = <[u8; 4]>::try_from(data)
                        .is_ok_and(|record| u32::from_be_bytes(record) != palm::NO_INDEX);
                }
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
