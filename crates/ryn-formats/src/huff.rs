use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::sync::Arc;

use ryn_parse::bytes::{be_u16, be_u32};

use crate::FormatError;
use crate::palm::{Header, MAX_RECORD_OUTPUT};

/// The deepest nesting of compressed phrases.
const MAX_DEPTH: usize = 32;

/// The most bytes of the unpacked phrases of one dictionary. A real one keeps a few megabytes at
/// most.
const MAX_UNPACKED_PHRASES: usize = 64 << 20;

/// The most packed bytes of the phrases that one dictionary unpacks. Phrases can overlap and unpack
/// to nothing, so no limit of the output bounds this work. A real dictionary is far smaller.
const MAX_PACKED_PHRASES: usize = 16 << 20;

/// The most phrases of one dictionary. An entry takes about 30 bytes, and a real dictionary holds a
/// few ten thousand phrases.
const MAX_PHRASES: usize = 1 << 20;

#[derive(Debug, Clone)]
enum Phrase {
    Final(Range<usize>),
    Packed(Range<usize>),
    Busy,
    Done(Arc<[u8]>),
}

#[derive(Debug)]
pub struct Huff {
    cache: Vec<(u32, bool, u64)>,
    min_code: [u64; 33],
    max_code: [u64; 33],
    /// Each phrase is a range of these bytes, so phrases that overlap cost no copy.
    dictionary: Vec<u8>,
    phrases: RefCell<Vec<Phrase>>,
    packed: Cell<usize>,
    unpacked: Cell<usize>,
}

fn bad(what: &str) -> FormatError {
    FormatError::Malformed(format!("HUFF/CDIC: {what}"))
}

fn append(out: &mut Vec<u8>, bytes: &[u8], limit: usize) -> Result<(), FormatError> {
    if bytes.len() > limit.saturating_sub(out.len()) {
        // Not UI text: an error of the reader of the file format, for developers.
        return Err(bad("the text decompresses to too many bytes"));
    }
    out.extend_from_slice(bytes);
    Ok(())
}

impl Huff {
    pub fn of_book<'a>(
        header: &Header,
        record: impl Fn(usize) -> Option<&'a [u8]>,
    ) -> Result<Huff, FormatError> {
        let mobi = header
            .mobi
            .as_ref()
            // Not UI text: an error of the reader of the file format, for developers.
            .ok_or_else(|| bad("no MOBI header"))?;
        let first = mobi.huff_record as usize;
        let records: Vec<&[u8]> = (0..mobi.huff_count as usize)
            // Not UI text: an error of the reader of the file format, for developers.
            .map(|i| record(first + i).ok_or_else(|| bad("a record is missing")))
            .collect::<Result<_, _>>()?;
        Huff::new(&records)
    }

    pub fn new(records: &[&[u8]]) -> Result<Huff, FormatError> {
        // Not UI text: an error of the reader of the file format, for developers.
        let (huff, cdics) = records.split_first().ok_or_else(|| bad("no HUFF record"))?;
        if !huff.starts_with(b"HUFF") {
            // Not UI text: an error of the reader of the file format, for developers.
            return Err(bad("the first record is not a HUFF record"));
        }
        // Not UI text: an error of the reader of the file format, for developers.
        let cache_at = be_u32(huff, 8).ok_or_else(|| bad("truncated header"))? as usize;
        // Not UI text: an error of the reader of the file format, for developers.
        let base_at = be_u32(huff, 12).ok_or_else(|| bad("truncated header"))? as usize;
        let mut cache = Vec::with_capacity(256);
        for i in 0..256 {
            // Not UI text: an error of the reader of the file format, for developers.
            let v = be_u32(huff, cache_at + i * 4).ok_or_else(|| bad("truncated cache table"))?;
            let length = v & 0x1F;
            let last = v & 0x80 != 0;
            let max = ((u64::from(v >> 8) + 1) << (32 - length.min(32))).wrapping_sub(1);
            cache.push((length, last, max));
        }
        let mut min_code = [0u64; 33];
        let mut max_code = [0u64; 33];
        for length in 1..=32usize {
            let at = base_at + (length - 1) * 8;
            // Not UI text: an error of the reader of the file format, for developers.
            let min = be_u32(huff, at).ok_or_else(|| bad("truncated base table"))?;
            // Not UI text: an error of the reader of the file format, for developers.
            let max = be_u32(huff, at + 4).ok_or_else(|| bad("truncated base table"))?;
            min_code[length] = u64::from(min) << (32 - length);
            max_code[length] = ((u64::from(max) + 1) << (32 - length)).wrapping_sub(1);
        }
        let mut dictionary = Vec::new();
        let mut phrases = Vec::new();
        for cdic in cdics {
            if !cdic.starts_with(b"CDIC") {
                // Not UI text: an error of the reader of the file format, for developers.
                return Err(bad("a dictionary record is not a CDIC record"));
            }
            // Not UI text: an error of the reader of the file format, for developers.
            let header = be_u32(cdic, 4).ok_or_else(|| bad("truncated CDIC"))? as usize;
            // Not UI text: an error of the reader of the file format, for developers.
            let total = be_u32(cdic, 8).ok_or_else(|| bad("truncated CDIC"))? as usize;
            // Not UI text: an error of the reader of the file format, for developers.
            let bits = be_u32(cdic, 12).ok_or_else(|| bad("truncated CDIC"))?;
            let room = 1usize.checked_shl(bits).unwrap_or(usize::MAX);
            let count = room.min(total.saturating_sub(phrases.len()));
            if count > MAX_PHRASES - phrases.len() {
                // Not UI text: an error of the reader of the file format, for developers.
                return Err(bad("the dictionary names too many phrases"));
            }
            let base = dictionary.len();
            dictionary.extend_from_slice(cdic);
            for i in 0..count {
                let offset = usize::from(
                    // Not UI text: an error of the reader of the file format, for developers.
                    be_u16(cdic, header + i * 2).ok_or_else(|| bad("truncated phrase offsets"))?,
                );
                let at = header + offset;
                // Not UI text: an error of the reader of the file format, for developers.
                let head = be_u16(cdic, at).ok_or_else(|| bad("truncated phrase"))?;
                let len = usize::from(head & 0x7FFF);
                let start = at + 2;
                if len > cdic.len() - start {
                    // Not UI text: an error of the reader of the file format, for developers.
                    return Err(bad("a phrase runs past its record"));
                }
                let range = base + start..base + start + len;
                phrases.push(if head & 0x8000 != 0 {
                    Phrase::Final(range)
                } else {
                    Phrase::Packed(range)
                });
            }
        }
        Ok(Huff {
            cache,
            min_code,
            max_code,
            dictionary,
            phrases: RefCell::new(phrases),
            packed: Cell::new(0),
            unpacked: Cell::new(0),
        })
    }

    pub fn decompress(&self, data: &[u8]) -> Result<Vec<u8>, FormatError> {
        let limit = MAX_RECORD_OUTPUT;
        let mut out = Vec::with_capacity(data.len().saturating_mul(3).min(limit));
        self.unpack(data, &mut out, limit, 0)?;
        Ok(out)
    }

    fn unpack(
        &self,
        data: &[u8],
        out: &mut Vec<u8>,
        limit: usize,
        depth: usize,
    ) -> Result<(), FormatError> {
        if depth > MAX_DEPTH {
            // Not UI text: an error of the reader of the file format, for developers.
            return Err(bad("phrases nest too deeply"));
        }
        let mut padded = data.to_vec();
        padded.extend_from_slice(&[0; 8]);
        let word = |at: usize| {
            u64::from_be_bytes(
                padded[at..at + 8]
                    .try_into()
                    .expect("`at..at + 8` is the length of the array"),
            )
        };
        let mut bits_left = data.len() as i64 * 8;
        let mut pos = 0usize;
        let mut x = word(pos);
        let mut n: i64 = 32;
        loop {
            if n <= 0 {
                pos += 4;
                if pos + 8 > padded.len() {
                    break;
                }
                x = word(pos);
                n += 32;
            }
            let code = (x >> n) & 0xFFFF_FFFF;
            let (mut length, last, mut max) = self.cache[(code >> 24) as usize];
            if length == 0 {
                // Not UI text: an error of the reader of the file format, for developers.
                return Err(bad("a code of length 0"));
            }
            if !last {
                while length < 32 && code < self.min_code[length as usize] {
                    length += 1;
                }
                max = self.max_code[length as usize];
            }
            n -= i64::from(length);
            bits_left -= i64::from(length);
            if bits_left < 0 {
                break;
            }
            let index = (max.wrapping_sub(code) >> (32 - length)) as usize;
            let phrase = self
                .phrases
                .borrow()
                .get(index)
                .cloned()
                // Not UI text: an error of the reader of the file format, for developers.
                .ok_or_else(|| bad("a code names a phrase that does not exist"))?;
            match phrase {
                Phrase::Final(range) => append(out, &self.dictionary[range], limit)?,
                Phrase::Done(bytes) => append(out, &bytes, limit)?,
                // Not UI text: an error of the reader of the file format, for developers.
                Phrase::Busy => return Err(bad("a phrase refers to itself")),
                Phrase::Packed(range) => {
                    let packed = self.packed.get() + range.len();
                    if packed > MAX_PACKED_PHRASES {
                        // Not UI text: an error of the reader of the file format, for developers.
                        return Err(bad("the packed phrases take too many bytes"));
                    }
                    self.packed.set(packed);
                    self.phrases.borrow_mut()[index] = Phrase::Busy;
                    let mut unpacked = Vec::new();
                    self.unpack(
                        &self.dictionary[range],
                        &mut unpacked,
                        limit.saturating_sub(out.len()),
                        depth + 1,
                    )?;
                    append(out, &unpacked, limit)?;
                    let kept = self.unpacked.get() + unpacked.len();
                    if kept > MAX_UNPACKED_PHRASES {
                        // Not UI text: an error of the reader of the file format, for developers.
                        return Err(bad("the unpacked phrases take too many bytes"));
                    }
                    self.unpacked.set(kept);
                    self.phrases.borrow_mut()[index] = Phrase::Done(unpacked.into());
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "huff_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "huff_nested_phrases_limit_tests.rs"]
mod huff_nested_phrases_limit_tests;

#[cfg(test)]
#[path = "huff_text_record_output_limit_tests.rs"]
mod huff_text_record_output_limit_tests;

#[cfg(test)]
#[path = "huff_overlapping_phrases_memory_tests.rs"]
mod huff_overlapping_phrases_memory_tests;

#[cfg(test)]
#[path = "huff_overlapping_phrases_work_tests.rs"]
mod huff_overlapping_phrases_work_tests;

#[cfg(test)]
#[path = "huff_phrase_count_limit_tests.rs"]
mod huff_phrase_count_limit_tests;
