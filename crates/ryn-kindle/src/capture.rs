//! A Kindle position counts bytes of the uncompressed text of the book: the HTML of the whole book.
//! MOBI 6 has `<mbp:pagebreak/>` between its parts, and in KF8 each part is an HTML document.

use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::ops::Range;
use std::path::Path;

use ryn_api::AnnotationLocation;
use ryn_device::Capture;
use ryn_device::DeviceAnnotation;
use ryn_formats::{BookText, ChapterText, make_anchor, palm};
use ryn_parse::clean::is_unseen;
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick};
use unicode_segmentation::UnicodeSegmentation;

const SEARCH_WINDOW: usize = 200;

/// The longest canonical decomposition of one character, in characters.
const MAX_DECOMPOSITION: usize = 4;

/// The most places compared for one clipping. A real highlight is found a few times; a crafted file
/// of short texts would cost clippings x places.
const MAX_PLACES: usize = 1_000;

/// A location of a Kindle gives a place only roughly. Within this share of the book and these
/// characters of the nearest match, a whole word wins over a part of a word.
const NEAR_SHARE: f64 = 0.01;
const NEAR_CHARS: f64 = 300.0;

/// The most clippings of one book: each searches the whole book. Years of reading give some 4,000
/// for all books.
const MAX_CLIPPINGS: usize = 10_000;

const DECODED_STEP: usize = 1024;

/// The most bytes of a section that is parsed. The parse keeps about 24 bytes for each character; a
/// long novel without a page break has some MB.
pub const MAX_SECTION: usize = 8 << 20;

/// The most sections that one highlight joins. A crafted book has a section for each six bytes.
const MAX_JOINED_SECTIONS: usize = 8;

pub struct KindleText {
    text: ryn_convert::MobiText,
    sections: Vec<Range<usize>>,
    /// In boxes: a crafted text can have millions of sections.
    parsed: Vec<OnceCell<Box<ChapterText>>>,
    cp1252: Option<Cp1252>,
}

struct Cp1252 {
    width: [u8; 256],
    before: Vec<usize>,
}

impl Cp1252 {
    fn new(text: &ryn_convert::MobiText) -> Cp1252 {
        let mut width = [0u8; 256];
        for (value, w) in width.iter_mut().enumerate() {
            *w = text.decode(&[value as u8]).len() as u8;
        }
        let bytes = &text.text;
        let mut before = Vec::with_capacity(bytes.len() / DECODED_STEP + 1);
        let mut total = 0;
        for i in 0..=bytes.len() {
            if i % DECODED_STEP == 0 {
                before.push(total);
            }
            if let Some(&b) = bytes.get(i) {
                total += usize::from(width[usize::from(b)]);
            }
        }
        Cp1252 { width, before }
    }

    fn decoded_before(&self, bytes: &[u8], end: usize) -> usize {
        let end = end.min(bytes.len());
        let block = end / DECODED_STEP;
        let base = self.before.get(block).copied().unwrap_or(0);
        base + bytes[block * DECODED_STEP..end]
            .iter()
            .map(|&b| usize::from(self.width[usize::from(b)]))
            .sum::<usize>()
    }
}

/// The most bytes of the parts of a book that its text needs. The text itself has at most 64 MiB
/// (`ryn_convert`, `MAX_DEVICE_TEXT`).
pub const MAX_TEXT_PART: u64 = 128 << 20;

/// The most bytes of a record that runs to the end of the file: a sparse file can make its last
/// record a gigabyte long.
const MAX_LAST_RECORD: u64 = 1 << 20;

/// The most bytes of record 0, as `header::read_header`.
const MAX_RECORD0: u64 = 1 << 20;

pub fn text_part(path: &Path) -> Option<Vec<u8>> {
    text_part_checked(path).ok().flatten()
}

/// A fault of the disk is an error: a sync that read the book without its text would take its
/// highlights as lost.
pub fn text_part_checked(path: &Path) -> std::io::Result<Option<Vec<u8>>> {
    match read_text_part(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) => crate::no_data(error),
    }
}

fn read_text_part(path: &Path) -> std::io::Result<Vec<u8>> {
    let file = ryn_device::files::open_device_file(path)?;
    let length = file.metadata()?.len();
    text_part_of(file, length)
}

pub fn text_part_of(mut file: impl Read + Seek, length: u64) -> std::io::Result<Vec<u8>> {
    let not_a_book = || {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            // Not UI text: an error for developers: the callers take it as no text.
            "not a book of records in order",
        )
    };
    let mut head = vec![0u8; palm::HEADER_LENGTH];
    file.read_exact(&mut head)?;
    if !palm::is_book(&head) {
        return Err(not_a_book());
    }
    let count = palm::record_count(&head)
        .filter(|&c| c > 0)
        .ok_or_else(not_a_book)?;
    head.resize(palm::HEADER_LENGTH + 8 * count, 0);
    file.read_exact(&mut head[palm::HEADER_LENGTH..])?;
    let start = |i: usize| palm::record_start(&head, i).map(u64::from);
    let end_of = |i: usize| {
        if i + 1 < count {
            start(i + 1)
        } else {
            Some(length)
        }
    };
    let first = start(0).ok_or_else(not_a_book)?;
    let first_end = end_of(0).ok_or_else(not_a_book)?;
    if first_end <= first || first_end > length || first_end - first > MAX_RECORD0 {
        return Err(not_a_book());
    }
    let mut record0 = vec![0u8; usize::try_from(first_end - first).map_err(|_| not_a_book())?];
    file.seek(SeekFrom::Start(first))?;
    file.read_exact(&mut record0)?;
    let header = palm::Header::parse(&record0).map_err(|_| not_a_book())?;
    let mut last = header.text_records;
    if header.compression == palm::COMPRESSION_HUFF
        && let Some(mobi) = &header.mobi
        && mobi.huff_count > 0
    {
        let huff_record = usize::try_from(mobi.huff_record).map_err(|_| not_a_book())?;
        let huff_count = usize::try_from(mobi.huff_count).map_err(|_| not_a_book())?;
        let huff_last = huff_record
            .checked_add(huff_count - 1)
            .ok_or_else(not_a_book)?;
        last = last.max(huff_last);
    }
    let last = last.min(count - 1);
    let mut end = end_of(last).ok_or_else(not_a_book)?;
    if last + 1 == count {
        end = end.min(
            start(last)
                .ok_or_else(not_a_book)?
                .saturating_add(MAX_LAST_RECORD),
        );
    }
    if end > length || end > MAX_TEXT_PART {
        return Err(not_a_book());
    }
    let mut bytes = vec![0u8; usize::try_from(end).map_err(|_| not_a_book())?];
    file.seek(SeekFrom::Start(0))?;
    file.read_exact(&mut bytes)?;
    let kept = u16::try_from(last + 1).map_err(|_| not_a_book())?;
    bytes
        .get_mut(76..78)
        .ok_or_else(not_a_book)?
        .copy_from_slice(&kept.to_be_bytes());
    Ok(bytes)
}

fn section_breaks(text: &[u8]) -> Vec<usize> {
    const PAGE_BREAK: &[u8] = b"<mbp:pagebreak";
    const DOCUMENT: &[u8] = b"<html";
    let starts = |rest: &[u8], tag: &[u8]| {
        rest.get(..tag.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(tag))
    };
    let mut out = Vec::new();
    let mut in_document = false;
    for (at, _) in text.iter().enumerate().filter(|(_, b)| **b == b'<') {
        let rest = &text[at..];
        if starts(rest, PAGE_BREAK) {
            out.push(at);
        } else if starts(rest, DOCUMENT)
            && rest
                .get(DOCUMENT.len())
                .is_some_and(|&b| b == b'>' || b.is_ascii_whitespace())
        {
            if in_document {
                out.push(at);
            }
            in_document = true;
        }
    }
    out
}

impl KindleText {
    pub fn open(path: &Path) -> Option<KindleText> {
        KindleText::open_checked(path).ok().flatten()
    }

    pub fn open_checked(path: &Path) -> Result<Option<KindleText>, crate::KindleError> {
        let Some(bytes) = text_part_checked(path).map_err(crate::io_error(path))? else {
            return Ok(None);
        };
        Ok(ryn_convert::mobi_text(&bytes).ok().map(KindleText::new))
    }

    pub fn new(text: ryn_convert::MobiText) -> KindleText {
        let mut bounds = vec![0];
        bounds.extend(section_breaks(&text.text));
        bounds.push(text.text.len());
        bounds.dedup();
        let sections: Vec<Range<usize>> = bounds.windows(2).map(|w| w[0]..w[1]).collect();
        let parsed = sections.iter().map(|_| OnceCell::new()).collect();
        let cp1252 = (!text.utf8).then(|| Cp1252::new(&text));
        KindleText {
            text,
            sections,
            parsed,
            cp1252,
        }
    }

    pub fn length(&self) -> u64 {
        u64::from(self.text.text_length).max(self.text.text.len() as u64)
    }

    pub fn section_of(&self, position: u64) -> Option<usize> {
        let position = usize::try_from(position).ok()?;
        let index = self.sections.partition_point(|r| r.end <= position);
        if self
            .sections
            .get(index)
            .is_some_and(|r| r.contains(&position))
        {
            return Some(index);
        }
        (position == self.text.text.len())
            .then(|| self.sections.len().checked_sub(1))
            .flatten()
    }

    pub fn section(&self, index: usize) -> Option<(&ChapterText, Range<usize>)> {
        let range = self.sections.get(index)?.clone();
        if range.len() > MAX_SECTION {
            return None;
        }
        let chapter = self.parsed.get(index)?.get_or_init(|| {
            let html = self.text.decode(&self.text.text[range.clone()]);
            Box::new(ChapterText::parse_with_bytes(&html))
        });
        Some((chapter, range))
    }

    fn local_offset(&self, range: &Range<usize>, local: usize) -> usize {
        let Some(cp1252) = &self.cp1252 else {
            return local;
        };
        let bytes = &self.text.text;
        let end = range.start + local.min(range.len());
        cp1252.decoded_before(bytes, end) - cp1252.decoded_before(bytes, range.start)
    }

    fn position(&self, chapter: &ChapterText, range: &Range<usize>, at: u64) -> Option<usize> {
        let local = usize::try_from(at).ok()?.checked_sub(range.start)?;
        chapter.position_at_byte(self.local_offset(range, local))
    }

    /// An end one byte short (an inclusive end) also matches.
    pub fn locate(
        &self,
        chapter: &ChapterText,
        range: &Range<usize>,
        start: u64,
        end: Option<u64>,
        quote: &str,
    ) -> Option<Range<usize>> {
        let from = self.position(chapter, range, start)?;
        if let Some(end) = end {
            let to = self.position(chapter, range, end).unwrap_or(chapter.len());
            for to in [to, to + 1] {
                if to <= chapter.len()
                    && let Some(found) = chapter.quote(from..to, quote)
                {
                    return Some(found);
                }
            }
        }
        nearest(chapter, from, quote)
    }

    pub fn text_at(&self, start: u64, end: Option<u64>) -> Option<String> {
        end.and_then(|end| self.text_between(start, end))
            .or_else(|| self.word_at(start))
    }

    fn text_between(&self, start: u64, end: u64) -> Option<String> {
        let end = end.min(start.saturating_add(MAX_SECTION as u64));
        let first = self.section_of(start)?;
        let last = self.section_of(end).unwrap_or(first);
        let texts: Vec<String> = (first..=last)
            .take(MAX_JOINED_SECTIONS)
            .map_while(|index| self.section(index))
            .map(|(chapter, range)| {
                let from = self.position(chapter, &range, start).unwrap_or(0);
                let to = self.position(chapter, &range, end);
                let to = to.unwrap_or(chapter.len()).max(from);
                chapter.slice(from..to).trim().to_owned()
            })
            .filter(|text| !text.is_empty())
            .collect();
        (!texts.is_empty()).then(|| texts.join(" "))
    }

    fn word_at(&self, start: u64) -> Option<String> {
        let (chapter, range) = self.section(self.section_of(start)?)?;
        let from = self.position(chapter, &range, start)?;
        let chars = chapter.chars();
        let limit = chars.len().min(from.saturating_add(SEARCH_WINDOW));
        let to = (from..limit).find(|&i| chars[i] == ' ').unwrap_or(limit);
        let text = chapter.slice(from..to).trim().to_owned();
        (!text.is_empty()).then_some(text)
    }

    fn part_before_section_end(
        &self,
        chapter: &ChapterText,
        range: &Range<usize>,
        (start, end): (u64, Option<u64>),
        quote: &str,
    ) -> Option<Range<usize>> {
        let end = end.filter(|&end| end > range.end as u64)?;
        let text = self.text_between(start, end)?;
        let same = ryn_device::squeeze(&text) == ryn_device::squeeze(quote);
        let from = self.position(chapter, range, start)?;
        (same && from < chapter.len()).then(|| from..chapter.len())
    }
}

fn spaced(text: &str) -> Vec<char> {
    text.chars()
        .filter(|&c| !is_unseen(c))
        .nfc()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .collect()
}

/// A character of class 0 can also compose with the one before it: a vowel or a final consonant of
/// Hangul, or the second part of a vowel of Tamil or Bengali.
fn joins(c: char) -> bool {
    unicode_normalization::char::canonical_combining_class(c) != 0
        || is_nfc_quick(std::iter::once(c)) == IsNormalized::Maybe
}

fn compose(chars: &[char]) -> (Vec<char>, Vec<Range<usize>>) {
    let mut composed = Vec::with_capacity(chars.len());
    let mut origin = Vec::with_capacity(chars.len());
    let mut start = 0;
    while start < chars.len() {
        let mut end = start + 1;
        if is_unseen(chars[start]) {
            start = end;
            continue;
        }
        while end < chars.len() && joins(chars[end]) {
            end += 1;
        }
        for c in chars[start..end].iter().copied().nfc() {
            composed.push(c);
            origin.push(start..end);
        }
        start = end;
    }
    (composed, origin)
}

fn nearest(chapter: &ChapterText, from: usize, quote: &str) -> Option<Range<usize>> {
    let needle = spaced(quote);
    let chars = chapter.chars();
    if needle.is_empty() || needle.len() > chars.len() {
        return None;
    }
    let low = from.saturating_sub(SEARCH_WINDOW);
    let high = (from + SEARCH_WINDOW).min(chars.len() - needle.len());
    if low > high {
        return None;
    }
    let end = high
        .saturating_add(needle.len().saturating_mul(MAX_DECOMPOSITION))
        .min(chars.len());
    let (composed, origin) = compose(&chars[low..end]);
    let n = needle.len();
    (0..composed.len())
        .filter(|&c| {
            let start = origin[c].start;
            low + start <= high
                && (c == 0 || origin[c - 1].start != start)
                && composed.get(c..c + n) == Some(&needle[..])
                && (c + n == composed.len() || origin[c + n].start != origin[c + n - 1].start)
        })
        .map(|c| low + origin[c].start..low + origin[c + n - 1].end)
        .min_by_key(|r| r.start.abs_diff(from))
        .and_then(|r| chapter.quote(r, quote))
}

pub fn range_of(annotation: &DeviceAnnotation) -> Option<(u64, Option<u64>)> {
    let (start, end) = match annotation.position.split_once('-') {
        Some((start, end)) => (start, Some(end)),
        None => (annotation.position.as_str(), None),
    };
    Some((start.parse().ok()?, end.and_then(|e| e.parse().ok())))
}

/// It gives what [`ryn_formats::carry_range`] gives, but compares the two texts once for all the
/// annotations of the section.
struct Carry {
    same: bool,
    prefix: usize,
    suffix: usize,
    from_len: usize,
    to_len: usize,
}

impl Carry {
    fn new(from: &ChapterText, to: &ChapterText) -> Carry {
        let (a, b) = (from.chars(), to.chars());
        let prefix = a.iter().zip(b).take_while(|(x, y)| x == y).count();
        let limit = a.len().min(b.len()) - prefix;
        let suffix = a
            .iter()
            .rev()
            .zip(b.iter().rev())
            .take(limit)
            .take_while(|(x, y)| x == y)
            .count();
        Carry {
            same: a == b,
            prefix,
            suffix,
            from_len: a.len(),
            to_len: b.len(),
        }
    }

    fn range(&self, range: Range<usize>) -> Option<Range<usize>> {
        if self.same || range.end <= self.prefix {
            Some(range)
        } else if range.start >= self.from_len - self.suffix {
            let shift = |p: usize| p + self.to_len - self.from_len;
            Some(shift(range.start)..shift(range.end))
        } else {
            None
        }
    }
}

struct Target<'l> {
    path: &'l str,
    chapter: &'l ChapterText,
    carry: Carry,
}

type Targets<'l> = HashMap<usize, Option<Target<'l>>>;

pub fn capture(
    book: &KindleText,
    library: Option<(&BookText, &str)>,
    annotation: &DeviceAnnotation,
) -> Option<Capture> {
    capture_with(book, library, annotation, &mut HashMap::new())
}

pub fn captures(
    book: &KindleText,
    library: Option<(&BookText, &str)>,
    annotations: &[&DeviceAnnotation],
) -> HashMap<String, Capture> {
    let mut targets = HashMap::new();
    annotations
        .iter()
        .filter_map(|a| Some((a.id.clone(), capture_with(book, library, a, &mut targets)?)))
        .collect()
}

fn capture_with<'l>(
    book: &KindleText,
    library: Option<(&'l BookText, &str)>,
    annotation: &DeviceAnnotation,
    targets: &mut Targets<'l>,
) -> Option<Capture> {
    let (start, end) = range_of(annotation)?;
    let index = book.section_of(start)?;
    let (chapter, range) = book.section(index)?;
    let quote = &annotation.text;
    let found = book
        .locate(chapter, &range, start, end, quote)
        .or_else(|| book.part_before_section_end(chapter, &range, (start, end), quote))?;
    let anchored = library.and_then(|(library, hash)| {
        let target = targets
            .entry(index)
            .or_insert_with(|| {
                let path = library.chapter_by_text(chapter)?;
                let target = library.chapter(path)?;
                Some(Target {
                    path,
                    chapter: target,
                    carry: Carry::new(chapter, target),
                })
            })
            .as_ref()?;
        let carried = target.carry.range(found.clone())?;
        let exact = target.chapter.quote(carried, quote)?;
        let anchor = make_anchor(target.path, target.chapter, exact.clone(), hash);
        Some((library, target.path, exact, anchor))
    });
    Some(match anchored {
        Some((library, path, exact, anchor)) => Capture {
            context: library.context(path, exact.clone())?,
            location: library.location(path, exact.start),
            anchor: Some(anchor),
        },
        None => Capture {
            context: chapter.context(found, &|_| None),
            location: Some(AnnotationLocation {
                position: (start as f64 / book.length().max(1) as f64).min(1.0) as f32,
                print_page: None,
            }),
            anchor: None,
        },
    })
}

struct Squeezed<'a> {
    path: &'a str,
    chapter: &'a ChapterText,
    offset: usize,
    text: String,
    bytes: Vec<usize>,
    origins: Vec<Range<usize>>,
}

type Place<'a> = (&'a Squeezed<'a>, Range<usize>);
type Places<'a> = Vec<Place<'a>>;

impl Squeezed<'_> {
    fn ranges(&self, needle: &str) -> impl Iterator<Item = Range<usize>> {
        let count = needle.chars().count();
        self.text
            .match_indices(needle)
            .filter_map(move |(byte, _)| {
                let first = self.bytes.binary_search(&byte).ok()?;
                let last = first + count - 1;
                let origin = |i: usize| self.origins.get(i).map(|r| r.start);
                if (first > 0 && origin(first - 1) == origin(first))
                    || origin(last + 1) == origin(last)
                {
                    return None;
                }
                Some(self.origins[first].start..self.origins[last].end)
            })
    }
}

fn places<'a>(chapters: &'a [Squeezed<'a>], needle: &str, limit: usize) -> Places<'a> {
    chapters
        .iter()
        .flat_map(|chapter| chapter.ranges(needle).map(move |range| (chapter, range)))
        .take(limit)
        .collect()
}

/// Korean writes a particle, and Japanese the next word in Katakana, directly after a word. The
/// number of a footnote or of a verse also touches a word.
fn is_word_edge(chapter: &ChapterText, at: usize) -> bool {
    let (before, after) = chapter.chars().split_at(at);
    let mut before = before.iter().rev();
    let last = before.find(|c| !is_unseen(**c) && !is_combining_mark(**c));
    let next = after.iter().find(|c| !is_unseen(**c));
    let (Some(&last), Some(&next)) = (last, next) else {
        return true;
    };
    let korean = |c| matches!(c, '\u{1100}'..='\u{11FF}' | '\u{AC00}'..='\u{D7A3}');
    !last.is_alphanumeric()
        || !(next.is_alphanumeric() || is_combining_mark(next))
        || last.is_numeric() != next.is_numeric()
        || korean(last)
        || korean(next)
        || matches!(next, '\u{30A1}'..='\u{30FA}')
        || String::from_iter([last, next])
            .split_word_bounds()
            .nth(1)
            .is_some()
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Misfit {
    part_of_a_word: bool,
    other_spaces: bool,
}

fn misfit((squeezed, range): &Place, clipping: &str) -> Misfit {
    let chapter = squeezed.chapter;
    let words = |text: &str| text.split_whitespace().count();
    Misfit {
        part_of_a_word: !is_word_edge(chapter, range.start) || !is_word_edge(chapter, range.end),
        other_spaces: words(&chapter.slice(range.clone())) != words(clipping),
    }
}

fn only_best<'a>(places: Places<'a>, clipping: &str) -> Option<Place<'a>> {
    let mut ranked: Vec<(Misfit, Place)> = places
        .into_iter()
        .map(|place| (misfit(&place, clipping), place))
        .collect();
    let best = ranked.iter().map(|(misfit, _)| *misfit).min()?;
    ranked.retain(|(misfit, _)| *misfit == best);
    match ranked.len() {
        1 => ranked.pop().map(|(_, place)| place),
        _ => None,
    }
}

fn fraction(chapter: &Squeezed<'_>, range: &Range<usize>, total: usize) -> f64 {
    (chapter.offset + range.start) as f64 / total.max(1) as f64
}

fn nearest_place<'a>(
    places: Places<'a>,
    clipping: &str,
    expected: f64,
    total: usize,
) -> Option<Place<'a>> {
    let distance = |(squeezed, range): &Place| (fraction(squeezed, range, total) - expected).abs();
    let nearest = places.iter().map(distance).min_by(f64::total_cmp)?;
    let reach = nearest + NEAR_SHARE + NEAR_CHARS / total.max(1) as f64;
    places
        .into_iter()
        .map(|place| (distance(&place), place))
        .filter(|(distance, _)| *distance <= reach)
        .map(|(distance, place)| (misfit(&place, clipping), distance, place))
        .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)))
        .map(|(_, _, place)| place)
}

/// A clipping can lose the space between two paragraphs (`course.Ultimately`), so the search
/// ignores whitespace.
pub fn capture_by_text(
    library: &BookText,
    hash: &str,
    wanted: &[&DeviceAnnotation],
) -> HashMap<String, (Capture, String)> {
    capture_by_text_near(library, hash, (wanted, &[]), &HashMap::new())
}

/// The clippings `others` get no capture: they only count for the ratio.
pub fn capture_by_text_near(
    library: &BookText,
    hash: &str,
    (wanted, others): (&[&DeviceAnnotation], &[&DeviceAnnotation]),
    earlier: &HashMap<&str, (&str, Range<usize>)>,
) -> HashMap<String, (Capture, String)> {
    let mut total = 0;
    let mut read: HashSet<*const ChapterText> = HashSet::new();
    let chapters: Vec<Squeezed> = library
        .spine()
        .iter()
        .filter_map(|path| {
            let chapter = library.chapter(path)?;
            let offset = total;
            total += chapter.len() + 1;
            if !read.insert(chapter as *const ChapterText) {
                return None;
            }
            let mut squeezed = Squeezed {
                path,
                chapter,
                offset,
                text: String::new(),
                bytes: Vec::new(),
                origins: Vec::new(),
            };
            let (composed, origins) = compose(chapter.chars());
            for (c, origin) in composed.into_iter().zip(origins) {
                if !c.is_whitespace() {
                    squeezed.bytes.push(squeezed.text.len());
                    squeezed.origins.push(origin);
                    squeezed.text.push(c);
                }
            }
            Some(squeezed)
        })
        .collect();
    let wanted = &wanted[..wanted.len().min(MAX_CLIPPINGS)];
    let needles: Vec<String> = wanted
        .iter()
        .map(|a| ryn_device::squeeze(&a.text))
        .collect();
    let first_two = |needle: &str| {
        if needle.is_empty() {
            Vec::new()
        } else {
            places(&chapters, needle, 2)
        }
    };
    let first: Vec<Places> = needles.iter().map(|needle| first_two(needle)).collect();
    let ratio_of = |a: &DeviceAnnotation, found: &Places| {
        let [(chapter, range)] = found.as_slice() else {
            return None;
        };
        let location = crate::clippings::location_of(a).filter(|l| *l > 0)?;
        Some(fraction(chapter, range, total) / f64::from(location))
    };
    let mut ratios: Vec<f64> = wanted
        .iter()
        .zip(&first)
        .filter_map(|(a, found)| ratio_of(a, found))
        .collect();
    if first.iter().any(|found| found.len() > 1) {
        let located = others
            .iter()
            .filter(|a| crate::clippings::location_of(a).is_some());
        ratios.extend(
            located
                .take(MAX_CLIPPINGS - wanted.len())
                .filter_map(|a| ratio_of(a, &first_two(&ryn_device::squeeze(&a.text)))),
        );
    }
    ratios.sort_by(f64::total_cmp);
    let ratio = ratios.get(ratios.len() / 2).copied();
    let near = |a: &DeviceAnnotation, needle: &str| {
        let (path, was) = earlier.get(a.id.as_str())?;
        let document = library.chapter(path)?;
        let chapter = chapters
            .iter()
            .find(|c| std::ptr::eq(c.chapter, document))?;
        let shares_text = |r: &Range<usize>| r.start < was.end && was.start < r.end;
        chapter
            .ranges(needle)
            .filter(shares_text)
            .take(MAX_PLACES)
            .map(|range| (chapter, range))
            .min_by_key(|place| (misfit(place, &a.text), place.1.start.abs_diff(was.start)))
    };
    wanted
        .iter()
        .zip(needles.iter().zip(first))
        .filter_map(|(a, (needle, found))| {
            let (squeezed, range) = match found.as_slice() {
                [] => return None,
                [only] => only.clone(),
                _ if let Some(place) = near(a, needle) => place,
                _ => {
                    let many = places(&chapters, needle, MAX_PLACES + 1);
                    if many.len() > MAX_PLACES {
                        return None;
                    }
                    let location = crate::clippings::location_of(a);
                    match location.zip(ratio) {
                        Some((location, ratio)) => {
                            nearest_place(many, &a.text, f64::from(location) * ratio, total)?
                        }
                        None => only_best(many, &a.text)?,
                    }
                }
            };
            let Squeezed { path, chapter, .. } = *squeezed;
            let text = chapter.slice(range.clone()).trim().to_owned();
            let capture = Capture {
                context: library.context(path, range.clone())?,
                location: library.location(path, range.start),
                anchor: Some(make_anchor(path, chapter, range, hash)),
            };
            Some((a.id.clone(), (capture, text)))
        })
        .collect()
}

#[cfg(test)]
#[path = "capture_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "capture_offsets_and_place_limit_tests.rs"]
mod capture_offsets_and_place_limit_tests;

#[cfg(test)]
#[path = "capture_inclusive_end_and_window_tests.rs"]
mod capture_inclusive_end_and_window_tests;

#[cfg(test)]
#[path = "capture_text_part_and_word_limit_tests.rs"]
mod capture_text_part_and_word_limit_tests;

#[cfg(test)]
#[path = "capture_section_size_limit_tests.rs"]
mod capture_section_size_limit_tests;
