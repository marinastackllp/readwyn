use std::collections::BTreeMap;

use ryn_parse::bytes::{be_u16, be_u32};

use crate::ConvertError;
use crate::mobi::Section;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Entry {
    pub name: Vec<u8>,
    pub tags: BTreeMap<u8, Vec<u64>>,
}

impl Entry {
    pub fn tag(&self, tag: u8) -> Option<u64> {
        self.tags.get(&tag).and_then(|v| v.first().copied())
    }

    pub fn tag_values(&self, tag: u8) -> &[u64] {
        self.tags.get(&tag).map_or(&[], Vec::as_slice)
    }

    pub fn name_text(&self) -> String {
        String::from_utf8_lossy(&self.name).into_owned()
    }
}

#[derive(Debug, Clone, Default)]
pub struct Index<'a> {
    pub entries: Vec<Entry>,
    cncx: Vec<&'a [u8]>,
}

#[derive(Debug, Clone, Copy)]
struct Tag {
    tag: u8,
    per_entry: u8,
    mask: u8,
    end: bool,
}

fn bad(what: &str) -> ConvertError {
    // Not UI text: a detail of the converter, for developers.
    ConvertError::corrupt(format!("index: {what}"))
}

pub fn forward_int(data: &[u8]) -> Option<(u64, usize)> {
    let mut value = 0u64;
    for (i, &byte) in data.iter().enumerate().take(9) {
        value = (value << 7) | u64::from(byte & 0x7F);
        if byte & 0x80 != 0 {
            return Some((value, i + 1));
        }
    }
    None
}

/// The work of an index is its entries times its tags. The largest table of `corpus/` has 9.
const MAX_TAGS: usize = 64;

fn parse_tagx(record: &[u8], at: usize) -> Result<(Vec<Tag>, usize), ConvertError> {
    if record.get(at..at + 4) != Some(b"TAGX") {
        // Not UI text: a detail of the converter, for developers.
        return Err(bad("no TAGX table"));
    }
    // Not UI text: a detail of the converter, for developers.
    let length = be_u32(record, at + 4).ok_or_else(|| bad("truncated TAGX"))? as usize;
    // Not UI text: a detail of the converter, for developers.
    let control = be_u32(record, at + 8).ok_or_else(|| bad("truncated TAGX"))? as usize;
    let mut tags = Vec::new();
    let mut i = at + 12;
    while i + 4 <= at + length {
        if tags.len() == MAX_TAGS {
            // Not UI text: a detail of the converter, for developers.
            return Err(bad("too many tags"));
        }
        // Not UI text: a detail of the converter, for developers.
        let b = record.get(i..i + 4).ok_or_else(|| bad("truncated TAGX"))?;
        tags.push(Tag {
            tag: b[0],
            per_entry: b[1],
            mask: b[2],
            end: b[3] & 1 == 1,
        });
        i += 4;
    }
    Ok((tags, control))
}

fn parse_entry(
    data: &[u8],
    tags: &[Tag],
    control_count: usize,
    room: &mut usize,
) -> Result<Entry, ConvertError> {
    // Not UI text: a detail of the converter, for developers.
    let name_len = usize::from(*data.first().ok_or_else(|| bad("empty entry"))?);
    let name = data
        .get(1..1 + name_len)
        // Not UI text: a detail of the converter, for developers.
        .ok_or_else(|| bad("an entry name runs past its record"))?
        .to_vec();
    let mut pos = 1 + name_len;
    let control = data
        .get(pos..pos + control_count)
        // Not UI text: a detail of the converter, for developers.
        .ok_or_else(|| bad("truncated control bytes"))?;
    pos += control_count;
    let mut wanted: Vec<(Tag, Option<u64>, Option<u64>)> = Vec::new();
    let mut control_index = 0usize;
    for tag in tags {
        if tag.end {
            control_index += 1;
            continue;
        }
        let byte = *control.get(control_index).unwrap_or(&0);
        let mut value = byte & tag.mask;
        if value == 0 {
            continue;
        }
        if value == tag.mask {
            if tag.mask.count_ones() > 1 {
                let (bytes, used) = forward_int(&data[pos.min(data.len())..])
                    // Not UI text: a detail of the converter, for developers.
                    .ok_or_else(|| bad("truncated value"))?;
                pos += used;
                wanted.push((*tag, None, Some(bytes)));
            } else {
                wanted.push((*tag, Some(1), None));
            }
        } else {
            let mut mask = tag.mask;
            while mask & 1 == 0 {
                mask >>= 1;
                value >>= 1;
            }
            wanted.push((*tag, Some(u64::from(value)), None));
        }
    }
    let mut out = Entry {
        name,
        tags: BTreeMap::new(),
    };
    let mut next = |pos: usize| {
        let read = forward_int(&data[pos.min(data.len())..])?;
        *room = room.checked_sub(1)?;
        Some(read)
    };
    for (tag, count, bytes) in wanted {
        let mut values = Vec::new();
        // Some writers set a count of value sets but write fewer: the values end with the entry.
        if let Some(count) = count {
            for _ in 0..count * u64::from(tag.per_entry) {
                let Some((v, used)) = next(pos) else {
                    break;
                };
                pos += used;
                values.push(v);
            }
        } else if let Some(bytes) = bytes {
            let end = pos + bytes as usize;
            while pos < end {
                let Some((v, used)) = next(pos) else {
                    break;
                };
                pos += used;
                values.push(v);
            }
        }
        if !values.is_empty() {
            out.tags.insert(tag.tag, values);
        }
    }
    Ok(out)
}

/// The entries after this count are left out. A Bible with an entry for each verse has about
/// 31,000.
pub const MAX_INDEX_ENTRIES: usize = 1_000_000;

/// The entry that reaches this count of values, and the entries after it, are left out. A value of
/// one byte in the file can take about 100 bytes of memory. The Bible above has fewer than 300,000.
pub const MAX_INDEX_VALUES: usize = 4_000_000;

impl<'a> Index<'a> {
    pub fn read(section: &Section<'a>, first: u32) -> Result<Index<'a>, ConvertError> {
        Index::read_limited(section, first, MAX_INDEX_ENTRIES, MAX_INDEX_VALUES)
    }

    pub(crate) fn read_limited(
        section: &Section<'a>,
        first: u32,
        max_entries: usize,
        max_values: usize,
    ) -> Result<Index<'a>, ConvertError> {
        let header = section
            .record_at(first)
            // Not UI text: a detail of the converter, for developers.
            .ok_or_else(|| bad("the header record is missing"))?;
        if !header.starts_with(b"INDX") {
            // Not UI text: a detail of the converter, for developers.
            return Err(bad("the header record is not an INDX record"));
        }
        // Not UI text: a detail of the converter, for developers.
        let header_length = be_u32(header, 4).ok_or_else(|| bad("truncated header"))? as usize;
        // Not UI text: a detail of the converter, for developers.
        let data_records = be_u32(header, 24).ok_or_else(|| bad("truncated header"))? as usize;
        let cncx_records = be_u32(header, 52).unwrap_or(0) as usize;
        let (tags, control_count) = parse_tagx(header, header_length)?;
        let mut entries = Vec::new();
        let mut room = max_values;
        'records: for i in 0..data_records {
            let record = section
                .record(first as usize + 1 + i)
                // Not UI text: a detail of the converter, for developers.
                .ok_or_else(|| bad("a data record is missing"))?;
            if !record.starts_with(b"INDX") {
                // Not UI text: a detail of the converter, for developers.
                return Err(bad("a data record is not an INDX record"));
            }
            // Not UI text: a detail of the converter, for developers.
            let idxt = be_u32(record, 20).ok_or_else(|| bad("truncated data record"))? as usize;
            // Not UI text: a detail of the converter, for developers.
            let count = be_u32(record, 24).ok_or_else(|| bad("truncated data record"))? as usize;
            if record.get(idxt..idxt + 4) != Some(b"IDXT") {
                // Not UI text: a detail of the converter, for developers.
                return Err(bad("no IDXT table"));
            }
            let offsets: Vec<usize> = (0..count)
                .map(|k| {
                    be_u16(record, idxt + 4 + k * 2)
                        .map(usize::from)
                        // Not UI text: a detail of the converter, for developers.
                        .ok_or_else(|| bad("truncated IDXT"))
                })
                .collect::<Result<_, _>>()?;
            for (k, &start) in offsets.iter().enumerate() {
                if entries.len() >= max_entries {
                    break 'records;
                }
                let end = offsets.get(k + 1).copied().unwrap_or(idxt);
                let data = record
                    .get(start..end.max(start))
                    // Not UI text: a detail of the converter, for developers.
                    .ok_or_else(|| bad("an entry is outside its record"))?;
                let entry = parse_entry(data, &tags, control_count, &mut room)?;
                if room == 0 {
                    break 'records;
                }
                entries.push(entry);
            }
        }
        let cncx = (0..cncx_records)
            .map_while(|k| section.record(first as usize + 1 + data_records + k))
            .collect();
        Ok(Index { entries, cncx })
    }

    pub fn cncx(&self, offset: u64) -> Option<&'a [u8]> {
        let record = self.cncx.get((offset >> 16) as usize)?;
        let at = (offset & 0xFFFF) as usize;
        let (len, used) = forward_int(record.get(at..)?)?;
        record.get(at + used..at + used + len as usize)
    }
}

#[cfg(test)]
#[path = "indx_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "indx_huge_cncx_count_tests.rs"]
mod indx_huge_cncx_count_tests;

#[cfg(test)]
#[path = "indx_entry_count_limit_tests.rs"]
mod indx_entry_count_limit_tests;
