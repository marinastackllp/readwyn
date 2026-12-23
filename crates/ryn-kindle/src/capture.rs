//! Highlight positions from a Kindle book. A Kindle position counts bytes of the
//! uncompressed text of the book: the HTML of the whole book, with `<mbp:pagebreak/>`
//! between its parts. The note of the user's guide on the owner's Kindle image confirms
//! it: its range 37,132 to 37,272 is exactly the sentence that the note belongs to. The
//! text at the position is the highlight text that the Kindle stored, or the highlight
//! gets nothing.
//!
//! Each part between two page breaks is a section. A MOBI book that Readwyn sent has one
//! section for each document of the library's EPUB, with the same canonical text, so
//! the offsets carry over exactly. For a book from another writer, the section matches
//! the library chapter with the same text, else the chapter that shares the most text
//! with it at its start and at its end (`ryn_formats::BookText::chapter_by_text`).

use std::cell::OnceCell;
use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::ops::Range;
use std::path::Path;

use ryn_api::AnnotationLocation;
use ryn_device::Capture;
use ryn_device::DeviceAnnotation;
use ryn_formats::{BookText, ChapterText, make_anchor, palm};
use unicode_normalization::UnicodeNormalization;

/// How far from its position the sync looks for the text of a highlight whose range the
/// Kindle did not store, in characters.
const SEARCH_WINDOW: usize = 200;

/// The longest canonical decomposition of one character, in characters. A composed
/// character of a quote matches at most this many characters of the book.
const MAX_DECOMPOSITION: usize = 4;

/// The most places of one clipping text that the sync compares with the location of the
/// clipping. A real highlight is a phrase or a sentence, found once or a few times in a
/// book; a text found more often (one letter, one short word) gets no capture, as a text
/// found more than once without a ratio gets none. The limit keeps a crafted
/// `My Clippings.txt` of short texts from taking work and memory of clippings x places.
const MAX_PLACES: usize = 1_000;

/// The most clippings of one book that the sync looks for in the library's EPUB. Years
/// of reading on a real Kindle give some 4,000 clippings for all books together (a private
/// file of the tests); each clipping searches the whole book, so the limit bounds the work
/// of a crafted `My Clippings.txt`.
const MAX_CLIPPINGS: usize = 10_000;

const DECODED_STEP: usize = 1024;

/// The most bytes of a section (the text between two page breaks) that the sync parses
/// for the place and the capture of an annotation. The parse keeps about 24 bytes for each
/// character (the canonical text, the text as the file has it, and the offsets of both), so
/// a section of 64 MiB without a page break would take more than 1.5 GB. A section of a
/// real book is one chapter of some ten KB to a few hundred KB, and a long novel without a
/// page break some MB. The annotations of a larger section get no place and no capture.
pub const MAX_SECTION: usize = 8 << 20;

/// The text of a Kindle book, cut into sections at its page breaks.
pub struct KindleText {
    text: ryn_convert::MobiText,
    /// The byte range of each section in the text.
    sections: Vec<Range<usize>>,
    /// The canonical text of each section, parsed at its first use. A book with many
    /// annotations parses each section once, not once for each annotation.
    parsed: Vec<OnceCell<ChapterText>>,
    cp1252: Option<Cp1252>,
}

/// The lengths in UTF-8 of the decoded text of a CP-1252 book. Each byte decodes to one
/// character, so the decoded length of a part is the sum of the lengths of its bytes.
struct Cp1252 {
    /// The length of the decoded character of each byte value.
    width: [u8; 256],
    /// The decoded length of the text before each multiple of [`DECODED_STEP`], up to and
    /// with the end of the text.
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

    /// The decoded length of the first `end` bytes of `bytes` (the text of the book).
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

/// The most bytes of the parts of a book that its text needs ([`text_part`]). The text of a
/// book on a device has at most 64 MiB (`ryn_convert`, `MAX_DEVICE_TEXT`), and its records
/// are about that size or smaller. A larger part gives no text.
pub const MAX_TEXT_PART: u64 = 128 << 20;

/// The most bytes of a record that runs to the end of the file. A text record holds at
/// most 4,096 bytes of text and its trailing entries, and a record of the HUFF/CDIC tables
/// some tens of kilobytes. A sparse file can make its last record a gigabyte long.
const MAX_LAST_RECORD: u64 = 1 << 20;

/// The most bytes of record 0 that the reader reads, as `header::read_header`.
const MAX_RECORD0: u64 = 1 << 20;

/// The parts of the MOBI book at `path` that its text needs, as a Palm database of its
/// first records: the Palm header, the list of records, record 0, the text records, and
/// the records of the HUFF/CDIC tables. The images and the other records after them are
/// not read, so a book of large images, or a sparse file of a gigabyte, costs only the
/// memory of its text. `None` for a file that is not a Palm database
/// of records in order, or for parts over [`MAX_TEXT_PART`].
pub fn text_part(path: &Path) -> Option<Vec<u8>> {
    text_part_checked(path).ok().flatten()
}

/// As [`text_part`], but a fault of the disk is an error, not "no text part"
/// ([`crate::no_data`]): a sync that read the book without its text would take its
/// highlights as lost.
pub fn text_part_checked(path: &Path) -> std::io::Result<Option<Vec<u8>>> {
    match read_text_part(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) => crate::no_data(error),
    }
}

/// The parts of [`text_part`]. A file that is not a book of records in order gives an
/// error of the kind `InvalidData`, which [`crate::no_data`] takes as no data.
fn read_text_part(path: &Path) -> std::io::Result<Vec<u8>> {
    // One open of a regular file (`ryn_device::files::open_device_file`).
    let file = ryn_device::files::open_device_file(path)?;
    let length = file.metadata()?.len();
    text_part_of(file, length)
}

/// The parts of [`text_part`] of a book of `length` bytes that `file` reads: a file of this
/// computer, or a file of an MTP device that the mirror reads in ranges (`ryn-mtp`). The
/// read takes at most the Palm header, the list of records, record 0, and
/// [`MAX_TEXT_PART`] bytes. A book that is not a Palm database of records in order, or
/// whose parts are over [`MAX_TEXT_PART`], gives an error of the kind `InvalidData`; an
/// error of `file` stays as it is.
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
    // The database ends after record `last`: the list keeps the other entries, which no
    // reader looks at now.
    let kept = u16::try_from(last + 1).map_err(|_| not_a_book())?;
    bytes
        .get_mut(76..78)
        .ok_or_else(not_a_book)?
        .copy_from_slice(&kept.to_be_bytes());
    Ok(bytes)
}

fn page_breaks(text: &[u8]) -> Vec<usize> {
    const TAG: &[u8] = b"<mbp:pagebreak";
    let mut out = Vec::new();
    let mut at = 0;
    while at + TAG.len() <= text.len() {
        if text[at] == b'<' && text[at..at + TAG.len()].eq_ignore_ascii_case(TAG) {
            out.push(at);
            at += TAG.len();
        } else {
            at += 1;
        }
    }
    out
}

impl KindleText {
    /// Reads the text of the MOBI book at `path`. `None` for a file that is not a MOBI
    /// book, or one with DRM.
    pub fn open(path: &Path) -> Option<KindleText> {
        KindleText::open_checked(path).ok().flatten()
    }

    /// As [`KindleText::open`], but a fault of the disk at the read of the book is an
    /// error, not "no text" ([`text_part_checked`]). Only the parts of the book that its
    /// text needs are read ([`text_part`]).
    pub fn open_checked(path: &Path) -> Result<Option<KindleText>, crate::KindleError> {
        let Some(bytes) = text_part_checked(path).map_err(crate::io_error(path))? else {
            return Ok(None);
        };
        Ok(ryn_convert::mobi_text(&bytes).ok().map(KindleText::new))
    }

    pub fn new(text: ryn_convert::MobiText) -> KindleText {
        let mut bounds = vec![0];
        bounds.extend(page_breaks(&text.text));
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

    /// The length of the text in bytes, as the header gives it.
    pub fn length(&self) -> u64 {
        u64::from(self.text.text_length).max(self.text.text.len() as u64)
    }

    pub fn section_of(&self, position: u64) -> Option<usize> {
        let position = usize::try_from(position).ok()?;
        // The sections follow each other without a gap, so a binary search finds the one.
        let index = self.sections.partition_point(|r| r.end <= position);
        if self
            .sections
            .get(index)
            .is_some_and(|r| r.contains(&position))
        {
            return Some(index);
        }
        // The end of the text belongs to the last section; an empty text has none.
        (position == self.text.text.len())
            .then(|| self.sections.len().checked_sub(1))
            .flatten()
    }

    /// The canonical text of a section, with the byte offsets of its characters relative
    /// to the start of the section, and the byte range of the section. The section is
    /// parsed at the first call; later calls give the same text.
    ///
    /// A section of more than [`MAX_SECTION`] bytes gives none: its annotations get no
    /// place and no capture.
    pub fn section(&self, index: usize) -> Option<(&ChapterText, Range<usize>)> {
        let range = self.sections.get(index)?.clone();
        if range.len() > MAX_SECTION {
            return None;
        }
        let chapter = self.parsed.get(index)?.get_or_init(|| {
            let html = self.text.decode(&self.text.text[range.clone()]);
            ChapterText::parse_with_bytes(&html)
        });
        Some((chapter, range))
    }

    /// The offset in the decoded section HTML of the byte `local` of the section. A CP-1252
    /// book decodes each byte to one character, which UTF-8 can write in several bytes.
    fn local_offset(&self, range: &Range<usize>, local: usize) -> usize {
        let Some(cp1252) = &self.cp1252 else {
            return local;
        };
        let bytes = &self.text.text;
        let end = range.start + local.min(range.len());
        cp1252.decoded_before(bytes, end) - cp1252.decoded_before(bytes, range.start)
    }

    /// The range in the section's canonical text of the Kindle range `start`..`end` (in
    /// bytes of the book), if the text there is `quote`. An end one byte short (an inclusive
    /// end) also matches. Without an end, or if the text at the range does not match, the
    /// sync takes the occurrence of `quote` nearest to the start, within `SEARCH_WINDOW`
    /// characters.
    pub fn locate(
        &self,
        chapter: &ChapterText,
        range: &Range<usize>,
        start: u64,
        end: Option<u64>,
        quote: &str,
    ) -> Option<Range<usize>> {
        let local = |p: u64| {
            let p = usize::try_from(p).ok()?.checked_sub(range.start)?;
            chapter.position_at_byte(self.local_offset(range, p))
        };
        let from = local(start)?;
        if let Some(end) = end {
            let to = local(end).unwrap_or(chapter.len());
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

    /// The text of a section at a Kindle range, for a note that has no highlight.
    pub fn text_at(&self, start: u64, end: Option<u64>) -> Option<String> {
        let index = self.section_of(start)?;
        let (chapter, range) = self.section(index)?;
        let local = |p: u64| {
            let p = usize::try_from(p).ok()?.checked_sub(range.start)?;
            chapter.position_at_byte(self.local_offset(&range, p))
        };
        let from = local(start)?;
        let to = end.and_then(local).unwrap_or(from);
        let to = if to > from {
            to
        } else {
            // Without an end, the text runs to the next space, at most [`SEARCH_WINDOW`]
            // characters: a section of millions of letters without a space would cost a
            // walk and a copy of the section for each such annotation.
            let chars = chapter.chars();
            let limit = chars.len().min(from.saturating_add(SEARCH_WINDOW));
            (from..limit).find(|&i| chars[i] == ' ').unwrap_or(limit)
        };
        let text = chapter.slice(from..to).trim().to_owned();
        (!text.is_empty()).then_some(text)
    }
}

/// Composed form, with each run of whitespace as one space, trimmed.
fn spaced(text: &str) -> Vec<char> {
    text.nfc()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .collect()
}

/// True if `c` composes with the character before it: a combining mark, or the vowel or
/// the final consonant of a Hangul syllable written as letters.
fn joins(c: char) -> bool {
    unicode_normalization::char::canonical_combining_class(c) != 0
        || ('\u{1161}'..='\u{11C2}').contains(&c)
}

/// The characters of `chars` in composed form, each with the range in `chars` of the
/// characters that it comes from. A base character and the characters that join it
/// compose together.
fn compose(chars: &[char]) -> (Vec<char>, Vec<Range<usize>>) {
    let mut composed = Vec::with_capacity(chars.len());
    let mut origin = Vec::with_capacity(chars.len());
    let mut start = 0;
    while start < chars.len() {
        let mut end = start + 1;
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

/// The occurrence of `quote` in the chapter nearest to `from`, within the window. The
/// quote and the chapter compare in composed form: a book can write a letter and its
/// accent as two characters.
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
    // An occurrence that starts in the window ends at most this far after its start.
    let end = high
        .saturating_add(needle.len().saturating_mul(MAX_DECOMPOSITION))
        .min(chars.len());
    let (composed, origin) = compose(&chars[low..end]);
    let n = needle.len();
    (0..composed.len())
        .filter(|&c| {
            let start = origin[c].start;
            // The occurrence starts and ends at the edges of composed characters.
            low + start <= high
                && (c == 0 || origin[c - 1].start != start)
                && composed.get(c..c + n) == Some(&needle[..])
                && (c + n == composed.len() || origin[c + n].start != origin[c + n - 1].start)
        })
        .map(|c| low + origin[c].start..low + origin[c + n - 1].end)
        .min_by_key(|r| r.start.abs_diff(from))
        .and_then(|r| chapter.quote(r, quote))
}

/// The start and the end of a Kindle annotation, from its position text: `start-end`, or
/// `start`.
pub fn range_of(annotation: &DeviceAnnotation) -> Option<(u64, Option<u64>)> {
    let (start, end) = match annotation.position.split_once('-') {
        Some((start, end)) => (start, Some(end)),
        None => (annotation.position.as_str(), None),
    };
    Some((start.parse().ok()?, end.and_then(|e| e.parse().ok())))
}

/// How the ranges of one section of the Kindle book carry over to a chapter of the
/// library's EPUB. It gives what [`ryn_formats::carry_range`] gives, but compares the two texts once
/// for all the annotations of the section.
struct Carry {
    same: bool,
    /// The count of characters that both texts share at their start.
    prefix: usize,
    /// The count of characters that both texts share at their end, after the prefix.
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

/// The library chapters of the sections of a Kindle book, by section index, found once
/// for each section.
type Targets<'l> = HashMap<usize, Option<Target<'l>>>;

/// The capture of one annotation of the book `book`: from the library's EPUB if the
/// highlight is anchored there (the anchor as for a Kobo), else from the Kindle book: the
/// context of the Kindle's own text, and the place in the book as the start divided by the
/// text length. `library` is the library's
/// EPUB with its content hash.
pub fn capture(
    book: &KindleText,
    library: Option<(&BookText, &str)>,
    annotation: &DeviceAnnotation,
) -> Option<Capture> {
    capture_with(book, library, annotation, &mut HashMap::new())
}

/// The captures of the annotations of the book `book`, by annotation ID, as [`capture`]
/// gives them. Each section of the book is matched with a library chapter once, not once
/// for each annotation.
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
    let found = book.locate(chapter, &range, start, end, &annotation.text)?;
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
        let exact = target.chapter.quote(carried, &annotation.text)?;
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

/// The text of each chapter of a library EPUB in composed form (NFC) without whitespace, for
/// finding the text of a clipping: the text, and for each character its byte offset in that
/// text and the range in the canonical text of the characters that it comes from. A book
/// can write a letter and its accent as two characters, and the clipping text is composed
/// ([`ryn_device::squeeze`]).
struct Squeezed<'a> {
    path: &'a str,
    /// The position of the chapter's first character in the text of the whole book, as
    /// `BookText::location` counts it.
    offset: usize,
    text: String,
    bytes: Vec<usize>,
    origins: Vec<Range<usize>>,
}

/// The places of a text in a book: the chapter and the range in its canonical text.
type Places<'a> = Vec<(&'a Squeezed<'a>, Range<usize>)>;

impl Squeezed<'_> {
    /// The ranges of `needle` (without whitespace, not empty) in the canonical text of the
    /// chapter, in reading order.
    fn ranges(&self, needle: &str) -> impl Iterator<Item = Range<usize>> {
        let count = needle.chars().count();
        self.text
            .match_indices(needle)
            .filter_map(move |(byte, _)| {
                let first = self.bytes.binary_search(&byte).ok()?;
                let last = first + count - 1;
                // The occurrence starts and ends at the edges of composed characters.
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

/// The places of `needle` (without whitespace, not empty) in the chapters, in reading
/// order: at most `limit`.
fn places<'a>(chapters: &'a [Squeezed<'a>], needle: &str, limit: usize) -> Places<'a> {
    chapters
        .iter()
        .flat_map(|chapter| chapter.ranges(needle).map(move |range| (chapter, range)))
        .take(limit)
        .collect()
}

/// The share of the book before a place, from 0 to 1.
fn fraction(chapter: &Squeezed<'_>, range: &Range<usize>, total: usize) -> f64 {
    (chapter.offset + range.start) as f64 / total.max(1) as f64
}

/// The captures of highlights from clippings (`crate::clippings`), each with the highlight
/// text as the library's EPUB has it. A clipping has no byte offset, so the highlight is
/// found by its text in the library's EPUB, with whitespace ignored (a clipping can lose
/// the space between two paragraphs: `course.Ultimately`), in composed form (NFC): a book
/// can write a letter and its accent as two characters (`e` and U+0301). An occurrence
/// starts and ends at the edges of composed characters, and the highlight takes the text
/// of the EPUB at that place. Of several occurrences, the one nearest to where
/// the Kindle location puts it: the highlights found once give the ratio of a location
/// to a place in the book. Without such a highlight, a text found more than once gets no
/// capture; a text not found gets none. A text found more than [`MAX_PLACES`] times gets
/// none, and only the first [`MAX_CLIPPINGS`] clippings are looked for.
pub fn capture_by_text(
    library: &BookText,
    hash: &str,
    wanted: &[&DeviceAnnotation],
) -> HashMap<String, (Capture, String)> {
    capture_by_text_near(library, hash, wanted, &HashMap::new())
}

/// [`capture_by_text`] with the places `earlier` of the earlier words of the highlights, by
/// ID: the chapter and the range in its canonical text. A highlight that the reader extended
/// or shortened is where it was: of several occurrences of its new words, it takes the
/// nearest one that shares text with its earlier place.
pub fn capture_by_text_near(
    library: &BookText,
    hash: &str,
    wanted: &[&DeviceAnnotation],
    earlier: &HashMap<&str, (&str, Range<usize>)>,
) -> HashMap<String, (Capture, String)> {
    let mut total = 0;
    let chapters: Vec<Squeezed> = library
        .spine()
        .iter()
        .filter_map(|path| {
            let chapter = library.chapter(path)?;
            let mut squeezed = Squeezed {
                path,
                offset: total,
                text: String::new(),
                bytes: Vec::new(),
                origins: Vec::new(),
            };
            total += chapter.len() + 1;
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
    // The first two places of each text: enough to tell a text found once.
    let first: Vec<Places> = needles
        .iter()
        .map(|needle| {
            if needle.is_empty() {
                Vec::new()
            } else {
                places(&chapters, needle, 2)
            }
        })
        .collect();
    // The place in the book of one location, from the highlights found once.
    let mut ratios: Vec<f64> = wanted
        .iter()
        .zip(&first)
        .filter_map(|(a, found)| {
            let [(chapter, range)] = found.as_slice() else {
                return None;
            };
            let location = crate::clippings::location_of(a).filter(|l| *l > 0)?;
            Some(fraction(chapter, range, total) / f64::from(location))
        })
        .collect();
    ratios.sort_by(f64::total_cmp);
    let ratio = ratios.get(ratios.len() / 2).copied();
    let near = |a: &DeviceAnnotation, needle: &str| {
        let (path, was) = earlier.get(a.id.as_str())?;
        let chapter = chapters.iter().find(|c| c.path == *path)?;
        let shares_text = |r: &Range<usize>| r.start < was.end && was.start < r.end;
        let shared = chapter.ranges(needle).filter(shares_text);
        let range = shared.min_by_key(|r| r.start.abs_diff(was.start))?;
        Some((chapter, range))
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
                    let expected = f64::from(crate::clippings::location_of(a)?) * ratio?;
                    let many = places(&chapters, needle, MAX_PLACES + 1);
                    if many.len() > MAX_PLACES {
                        return None;
                    }
                    many.into_iter()
                        .map(|p| ((fraction(p.0, &p.1, total) - expected).abs(), p))
                        .min_by(|x, y| x.0.total_cmp(&y.0))?
                        .1
                }
            };
            let path = squeezed.path;
            let chapter = library.chapter(path)?;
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
