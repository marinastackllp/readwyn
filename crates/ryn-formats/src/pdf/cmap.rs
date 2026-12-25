use std::collections::{BTreeMap, HashMap};

use super::encoding::glyph_text;
use super::object::{Lexer, Object};

enum RangeTarget {
    First(Vec<u16>),
    Each(Vec<String>),
}

#[derive(Default)]
pub struct CMap {
    codespace: Vec<(Vec<u8>, Vec<u8>)>,
    chars: HashMap<Vec<u8>, String>,
    ranges: Vec<(Vec<u8>, Vec<u8>, RangeTarget)>,
    cid_chars: HashMap<Vec<u8>, u32>,
    cid_ranges: Vec<(Vec<u8>, Vec<u8>, u32)>,
    pub uses_identity: bool,
    /// `WMode` 1: the text goes down the page.
    pub vertical: bool,
    range_index: RangeIndex,
    cid_index: RangeIndex,
    range_texts: Option<HashMap<Vec<u8>, Option<String>>>,
    shortest_code: Option<usize>,
}

/// The largest number of codes that the ranges of a CMap can expand to.
const MAX_RANGE_CODES: u64 = 1 << 17;

/// The most UTF-16 units of the text of one code: the 512 bytes that ISO 32000 allows for a
/// destination string.
const MAX_CODE_TEXT_UNITS: usize = 256;

/// The most bytes of text that the expansion of the ranges of a CMap makes. A larger CMap is not
/// expanded.
const MAX_RANGE_TEXT_BYTES: usize = 8 * 1024 * 1024;

/// The most codespace ranges of a CMap. Each code of the text checks every one of them; real CMaps
/// have a few.
const MAX_CODESPACE_RANGES: usize = 1024;

/// `(code length, first value)` to `(last value, index of the range)`, disjoint. The first range
/// that holds a code decides.
type RangeIndex = BTreeMap<(usize, u32), (u32, usize)>;

fn index_ranges<'a>(ranges: impl Iterator<Item = (&'a [u8], &'a [u8])>) -> RangeIndex {
    let mut pieces = RangeIndex::new();
    // The codes of the earlier ranges, `(length, first) -> last`, as intervals that neither overlap
    // nor touch.
    let mut covered: BTreeMap<(usize, u32), u32> = BTreeMap::new();
    for (index, (lo_code, hi_code)) in ranges.enumerate() {
        let (Some(lo), Some(hi)) = (code_value(lo_code), code_value(hi_code)) else {
            continue;
        };
        if lo > hi {
            continue;
        }
        let len = lo_code.len();
        let mut next = u64::from(lo);
        let (mut merged_lo, mut merged_hi) = (lo, hi);
        let before = covered
            .range((len, 0)..=(len, lo))
            .next_back()
            .map(|(&(_, start), &end)| (start, end));
        if let Some((start, end)) = before
            && u64::from(end) + 1 >= u64::from(lo)
        {
            covered.remove(&(len, start));
            merged_lo = start;
            merged_hi = merged_hi.max(end);
            next = next.max(u64::from(end) + 1);
        }
        let later: Vec<(u32, u32)> = match lo.checked_add(1) {
            Some(from) => covered
                .range((len, from)..=(len, hi.saturating_add(1)))
                .map(|(&(_, start), &end)| (start, end))
                .collect(),
            None => Vec::new(),
        };
        for (start, end) in later {
            covered.remove(&(len, start));
            if u64::from(start) > next {
                pieces.insert((len, next as u32), (start - 1, index));
            }
            next = next.max(u64::from(end) + 1);
            merged_hi = merged_hi.max(end);
        }
        if next <= u64::from(hi) {
            pieces.insert((len, next as u32), (hi, index));
        }
        covered.insert((len, merged_lo), merged_hi);
    }
    pieces
}

fn find(index: &RangeIndex, code: &[u8]) -> Option<(usize, u32)> {
    let value = code_value(code)?;
    let (&(len, _), &(hi, range)) = index.range(..=(code.len(), value)).next_back()?;
    (len == code.len() && value <= hi).then_some((range, value))
}

impl Default for RangeTarget {
    fn default() -> RangeTarget {
        RangeTarget::Each(Vec::new())
    }
}

fn utf16be(bytes: &[u8]) -> Vec<u16> {
    // ISO 32000 asks for UTF-16BE, but some PDF writers give a character below U+0100 as one byte.
    if let [byte] = bytes {
        return vec![u16::from(*byte)];
    }
    bytes
        .chunks(2)
        .map(|p| u16::from_be_bytes([p[0], p.get(1).copied().unwrap_or(0)]))
        .collect()
}

fn utf16_text(units: &[u16]) -> String {
    char::decode_utf16(units.iter().copied())
        .map(|c| c.unwrap_or('\u{FFFD}'))
        .collect()
}

fn code_value(code: &[u8]) -> Option<u32> {
    (code.len() <= 4).then(|| code.iter().fold(0u32, |acc, &b| acc << 8 | u32::from(b)))
}

/// The predefined CMaps for vertical writing: `V`, `Identity-V`, `UniJIS-UTF16-V`.
pub(super) fn names_vertical(name: &[u8]) -> bool {
    name == b"V" || name.ends_with(b"-V")
}

impl CMap {
    pub fn parse(data: &[u8]) -> CMap {
        let mut cmap = CMap::default();
        let mut lexer = Lexer::new(data, 0);
        let mut operands: Vec<Object> = Vec::new();
        while let Some(keyword) = lexer.next_operator(&mut operands, 100_000) {
            match keyword {
                b"endcodespacerange" => {
                    for pair in operands.chunks_exact(2) {
                        if let [Object::String(lo), Object::String(hi)] = pair
                            && lo.len() == hi.len()
                            && !lo.is_empty()
                            && cmap.codespace.len() < MAX_CODESPACE_RANGES
                        {
                            cmap.codespace.push((lo.clone(), hi.clone()));
                        }
                    }
                }
                b"endbfchar" => {
                    for pair in operands.chunks_exact(2) {
                        let Object::String(src) = &pair[0] else {
                            continue;
                        };
                        let text = match &pair[1] {
                            Object::String(d) if d.len() <= 2 * MAX_CODE_TEXT_UNITS => {
                                utf16_text(&utf16be(d))
                            }
                            Object::Name(n) => glyph_text(n).unwrap_or_default(),
                            _ => continue,
                        };
                        cmap.chars.insert(src.clone(), text);
                    }
                }
                b"endbfrange" => {
                    for triple in operands.chunks_exact(3) {
                        let (Object::String(lo), Object::String(hi)) = (&triple[0], &triple[1])
                        else {
                            continue;
                        };
                        let target = match &triple[2] {
                            Object::String(d) if d.len() <= 2 * MAX_CODE_TEXT_UNITS => {
                                RangeTarget::First(utf16be(d))
                            }
                            Object::Array(items) => RangeTarget::Each(
                                items
                                    .iter()
                                    .map(|i| i.as_bytes().unwrap_or_default())
                                    .map(|d| {
                                        if d.len() <= 2 * MAX_CODE_TEXT_UNITS {
                                            utf16_text(&utf16be(d))
                                        } else {
                                            String::new()
                                        }
                                    })
                                    .collect(),
                            ),
                            _ => continue,
                        };
                        if lo.len() == hi.len() {
                            cmap.ranges.push((lo.clone(), hi.clone(), target));
                        }
                    }
                }
                b"endcidchar" => {
                    for pair in operands.chunks_exact(2) {
                        if let [Object::String(src), Object::Int(cid)] = pair
                            && let Ok(cid) = u32::try_from(*cid)
                        {
                            cmap.cid_chars.insert(src.clone(), cid);
                        }
                    }
                }
                b"endcidrange" => {
                    for triple in operands.chunks_exact(3) {
                        if let [Object::String(lo), Object::String(hi), Object::Int(cid)] = triple
                            && lo.len() == hi.len()
                            && let Ok(cid) = u32::try_from(*cid)
                        {
                            cmap.cid_ranges.push((lo.clone(), hi.clone(), cid));
                        }
                    }
                }
                b"usecmap" => {
                    if let Some(Object::Name(name)) = operands.last() {
                        cmap.uses_identity |= name.starts_with(b"Identity");
                        cmap.vertical |= names_vertical(name);
                    }
                }
                b"def" => {
                    if let [.., Object::Name(name), Object::Int(mode)] = operands.as_slice()
                        && name == b"WMode"
                    {
                        cmap.vertical = *mode == 1;
                    }
                }
                _ => {}
            }
        }
        cmap.range_index = index_ranges(
            cmap.ranges
                .iter()
                .map(|(lo, hi, _)| (lo.as_slice(), hi.as_slice())),
        );
        cmap.cid_index = index_ranges(
            cmap.cid_ranges
                .iter()
                .map(|(lo, hi, _)| (lo.as_slice(), hi.as_slice())),
        );
        cmap.range_texts = cmap.expand_ranges();
        cmap.shortest_code = cmap
            .chars
            .keys()
            .map(Vec::len)
            .chain(cmap.ranges.iter().map(|(lo, _, _)| lo.len()))
            .filter(|&len| len > 0)
            .min();
        cmap
    }

    fn expand_ranges(&self) -> Option<HashMap<Vec<u8>, Option<String>>> {
        let total: u64 = self
            .range_index
            .iter()
            .map(|(&(_, lo), &(hi, _))| u64::from(hi - lo) + 1)
            .sum();
        if total > MAX_RANGE_CODES {
            return None;
        }
        let mut out = HashMap::with_capacity(total as usize);
        let mut bytes = 0usize;
        for (&(len, lo), &(hi, range)) in &self.range_index {
            for value in lo..=hi {
                let code = value.to_be_bytes()[4 - len..].to_vec();
                let text = self.range_text(range, value);
                bytes = bytes.saturating_add(text.as_ref().map_or(0, String::len));
                if bytes > MAX_RANGE_TEXT_BYTES {
                    return None;
                }
                out.insert(code, text);
            }
        }
        Some(out)
    }

    pub fn cid(&self, code: &[u8]) -> Option<u32> {
        if let Some(&cid) = self.cid_chars.get(code) {
            return Some(cid);
        }
        let value = code_value(code)?;
        if let Some((range, value)) = find(&self.cid_index, code) {
            let (lo, _, first) = self.cid_ranges.get(range)?;
            let offset = value.checked_sub(code_value(lo)?)?;
            return first.checked_add(offset);
        }
        self.uses_identity.then_some(value)
    }

    pub fn code_length(&self, bytes: &[u8]) -> Option<usize> {
        let matching = self
            .codespace
            .iter()
            .filter(|(lo, hi)| {
                bytes.len() >= lo.len()
                    && (0..lo.len()).all(|i| lo[i] <= bytes[i] && bytes[i] <= hi[i])
            })
            .map(|(lo, _)| lo.len())
            .min();
        matching
            .or_else(|| {
                (1..=bytes.len().min(4)).find(|&len| self.lookup_ref(&bytes[..len]).is_some())
            })
            .or(self.shortest_code)
    }

    pub fn lookup(&self, code: &[u8]) -> Option<String> {
        self.lookup_ref(code).map(std::borrow::Cow::into_owned)
    }

    pub fn lookup_ref(&self, code: &[u8]) -> Option<std::borrow::Cow<'_, str>> {
        use std::borrow::Cow;
        if let Some(text) = self.chars.get(code) {
            return Some(Cow::Borrowed(text));
        }
        match &self.range_texts {
            Some(texts) => texts
                .get(code)
                .and_then(|t| t.as_deref())
                .map(Cow::Borrowed),
            None => self.lookup_ranges(code).map(Cow::Owned),
        }
    }

    fn lookup_ranges(&self, code: &[u8]) -> Option<String> {
        let (range, value) = find(&self.range_index, code)?;
        self.range_text(range, value)
    }

    fn range_text(&self, range: usize, value: u32) -> Option<String> {
        let (lo, _, target) = self.ranges.get(range)?;
        let offset = value.checked_sub(code_value(lo)?)?;
        match target {
            RangeTarget::First(units) => {
                let mut units = units.clone();
                let last = units.last_mut()?;
                *last = last.checked_add(u16::try_from(offset).ok()?)?;
                Some(utf16_text(&units))
            }
            RangeTarget::Each(texts) => texts.get(offset as usize).cloned(),
        }
    }
}

#[cfg(test)]
#[path = "cmap_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "cmap_tounicode_ranges_time_tests.rs"]
mod cmap_tounicode_ranges_time_tests;

#[cfg(test)]
#[path = "cmap_destination_limits_tests.rs"]
mod cmap_destination_limits_tests;
