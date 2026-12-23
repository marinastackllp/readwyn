//! Readwyn changes only the last-read position, in a file that the Kindle made. A wrong annotation
//! record can make the Kindle drop the file, with the Kindle's own notes.

use std::collections::HashMap;

use ryn_formats::palm;
use ryn_parse::bytes::be_u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MbpKind {
    Highlight,
    Note,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MbpAnnotation {
    pub kind: MbpKind,
    pub header: u32,
    pub start: u32,
    pub end: Option<u32>,
    pub text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Mbp {
    pub last_read: Option<u32>,
    /// In seconds since 1970.
    pub modified: Option<u32>,
    pub annotations: Vec<MbpAnnotation>,
    pub damaged: bool,
}

struct Record<'a> {
    at: usize,
    tag: &'a [u8],
    content: &'a [u8],
}

fn records(data: &[u8]) -> Vec<Record<'_>> {
    let mut out = Vec::new();
    let Some(mut at) = palm::record_start(data, 0).map(|a| a as usize) else {
        return out;
    };
    while let (Some(tag), Some(length)) = (data.get(at..at + 4), be_u32(data, at + 4)) {
        let Some(content) = data.get(at + 8..at + 8 + length as usize) else {
            break;
        };
        out.push(Record { at, tag, content });
        at += 8 + length as usize;
    }
    out
}

fn utf16(bytes: &[u8]) -> Option<String> {
    if !bytes.len().is_multiple_of(2) {
        return None;
    }
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| u16::from_be_bytes([c[0], c[1]]))
        .collect();
    String::from_utf16(&units).ok()
}

pub fn read(data: &[u8]) -> Option<Mbp> {
    if data.get(0x3C..0x40) != Some(b"BPAR") {
        return None;
    }
    let records = records(data);
    let first = records.first().filter(|r| r.tag == b"BPAR")?;
    let mut mbp = Mbp {
        last_read: be_u32(first.content, 4),
        modified: be_u32(data, 0x28).filter(|&t| t > 0),
        annotations: Vec::new(),
        damaged: !(0..palm::record_count(data)?).all(|index| {
            palm::record_start(data, index).is_some_and(|start| {
                records
                    .binary_search_by_key(&(start as usize), |r| r.at)
                    .is_ok()
            })
        }),
    };
    #[derive(PartialEq)]
    enum Before {
        Nothing,
        Header,
        Empty,
        Text,
    }
    let mut before = Before::Nothing;
    let mut position: Option<u32> = None;
    let mut at_position: HashMap<u32, Vec<usize>> = HashMap::new();
    for record in &records[1..] {
        match record.tag {
            b"DATA" if record.content.is_empty() => before = Before::Empty,
            b"DATA" if record.content.starts_with(b"EBAR") => {
                position = be_u32(record.content, 0x2C);
                before = Before::Header;
            }
            b"DATA" => {
                let kind = match before {
                    Before::Header => Some(MbpKind::Highlight),
                    Before::Empty => Some(MbpKind::Note),
                    _ => None,
                };
                if let (Some(kind), Some(position), Some(text)) =
                    (kind, position, utf16(record.content))
                {
                    let text = text.trim().to_owned();
                    if !text.is_empty() {
                        at_position
                            .entry(position)
                            .or_default()
                            .push(mbp.annotations.len());
                        mbp.annotations.push(MbpAnnotation {
                            kind,
                            header: position,
                            start: position,
                            end: None,
                            text,
                        });
                    }
                }
                before = Before::Text;
            }
            b"BKMK" => {
                let (Some(start), Some(end), Some(matched)) = (
                    be_u32(record.content, 0),
                    be_u32(record.content, 4),
                    be_u32(record.content, 8),
                ) else {
                    continue;
                };
                // The first record of a position gives the range of its annotations.
                for index in at_position.remove(&matched).unwrap_or_default() {
                    if let Some(annotation) = mbp.annotations.get_mut(index) {
                        annotation.start = start;
                        annotation.end = (end >= start).then_some(end);
                    }
                }
            }
            _ => {}
        }
    }
    Some(mbp)
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MbpWriteError {
    #[error("the Kindle's file of this book has another form")]
    UnknownForm,
}

pub fn set_last_read(data: &[u8], position: u32, now: u32) -> Result<Vec<u8>, MbpWriteError> {
    if data.get(0x3C..0x40) != Some(b"BPAR") {
        return Err(MbpWriteError::UnknownForm);
    }
    let records = records(data);
    let first = records
        .first()
        .filter(|r| r.tag == b"BPAR" && r.content.len() >= 16)
        .ok_or(MbpWriteError::UnknownForm)?;
    let current = be_u32(first.content, 4).ok_or(MbpWriteError::UnknownForm)?;
    let header_id = be_u32(first.content, 12).ok_or(MbpWriteError::UnknownForm)?;
    let count = palm::record_count(data).ok_or(MbpWriteError::UnknownForm)?;
    let mut ids: HashMap<usize, u32> = HashMap::new();
    for i in 0..count {
        let (Some(offset), Some(id)) = (palm::record_start(data, i), palm::record_id(data, i))
        else {
            return Err(MbpWriteError::UnknownForm);
        };
        ids.insert(offset as usize, id & 0x00FF_FFFF);
    }
    let header = records
        .iter()
        .find(|r| {
            r.tag == b"DATA" && r.content.starts_with(b"EBAR") && ids.get(&r.at) == Some(&header_id)
        })
        .ok_or(MbpWriteError::UnknownForm)?;
    if be_u32(header.content, 0x2C) != Some(current) {
        return Err(MbpWriteError::UnknownForm);
    }
    let mut out = data.to_vec();
    let bytes = position.to_be_bytes();
    out[first.at + 12..first.at + 16].copy_from_slice(&bytes);
    out[header.at + 8 + 0x2C..header.at + 8 + 0x30].copy_from_slice(&bytes);
    out[0x28..0x2C].copy_from_slice(&now.to_be_bytes());
    Ok(out)
}

#[cfg(test)]
#[path = "mbp_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "mbp_many_bkmk_records_tests.rs"]
mod mbp_many_bkmk_records_tests;
