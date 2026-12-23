//! Converts a KF8 book: a standalone AZW3 file, or the KF8 part of a combo file.
//!
//! The text of a KF8 book is divided into flows by the `FDST` record. Flow 0 holds the
//! HTML: for each part (one XHTML file of the source), a skeleton (the document with an
//! empty body) and the fragments that go into it. The skeleton index gives the start and
//! the length of each skeleton and its count of fragments; the fragment index gives, for
//! each fragment, its insert position and its length. Insert positions count in the
//! assembled text, in which each part keeps the place of its skeleton and fragments in
//! flow 0. The other flows are CSS and SVG.
//!
//! Links name a position as a fragment and an offset in it
//! (`kindle:pos:fid:000A:off:00000000AF`), resources as their number from the first
//! resource record (`kindle:embed:0003`, base 32, counted from 1), and flows as their
//! number (`kindle:flow:0001`).

use std::collections::{BTreeSet, HashMap};
use std::io::Read;

use ryn_parse::bytes::be_u32;

use crate::ConvertError;
use crate::book::{
    Book, CLEANER_SHEET, Chapter, DIR, FONTS, IMAGES, Resource, STYLES, TEXT, cleaner_sheet,
    mobi_metadata, title_of,
};
use crate::epub_out::{GuideRef, Landmark, TocEntry, font_extension, relative};
use crate::html::{self, Cleaner, Document, Element, Head, Node};
use crate::indx::Index;
use crate::mobi::{NO_INDEX, Section};
use crate::mobi6::{TocLabels, body_attributes, nest};

/// The prefix of the IDs of the anchors that the converter adds.
pub const ANCHOR: &str = "ryn-pos";

/// Reads a base-32 number of a `kindle:` URI (digits `0-9A-V`).
pub fn base32(text: &str) -> Option<usize> {
    let mut value = 0usize;
    if text.is_empty() {
        return None;
    }
    for c in text.chars() {
        let d = c.to_digit(32)? as usize;
        value = value.checked_mul(32)?.checked_add(d)?;
    }
    Some(value)
}

#[derive(Debug, Clone)]
struct Skeleton {
    fragments: usize,
    start: usize,
    length: usize,
}

#[derive(Debug, Clone)]
struct Fragment {
    insert: usize,
    length: usize,
}

/// One assembled part: its XHTML and the range of the assembled text that it covers.
#[derive(Debug, Clone)]
pub struct Part {
    pub start: usize,
    pub html: Vec<u8>,
}

pub struct Assembled {
    pub parts: Vec<Part>,
    pub flows: Vec<Vec<u8>>,
    fragments: Vec<Fragment>,
}

impl Assembled {
    /// The position in the assembled text of a fragment and an offset. A position past
    /// the end of the address space is no position.
    pub fn position(&self, fid: usize, offset: usize) -> Option<usize> {
        self.fragments.get(fid)?.insert.checked_add(offset)
    }

    /// The part and the byte offset in it of a position of the assembled text.
    pub fn locate(&self, position: usize) -> Option<(usize, usize)> {
        let i = self.parts.partition_point(|p| p.start <= position);
        let index = i.checked_sub(1)?;
        let part = &self.parts[index];
        let offset = position - part.start;
        (offset <= part.html.len()).then_some((index, offset))
    }
}

/// The most flows of a book that the converter reads (10,000). A real book has a flow for
/// each style sheet and each SVG image. An entry of the `FDST` record takes 8 bytes, and
/// each flow becomes a file of the converted EPUB.
const MAX_FLOWS: usize = 10_000;

fn read_fdst(section: &Section, text: &[u8]) -> Vec<Vec<u8>> {
    let whole = || vec![text.to_vec()];
    let Some(mobi) = &section.header.mobi else {
        return whole();
    };
    let Some(record) = section.record_at(mobi.fdst) else {
        return whole();
    };
    if !record.starts_with(b"FDST") {
        return whole();
    }
    let count = be_u32(record, 8).unwrap_or(0) as usize;
    let mut flows = Vec::new();
    // The flows divide the text in order. A flow that starts before the end of the
    // previous flow starts at that end instead, so the flows together never copy more
    // than the text.
    let mut previous_end = 0usize;
    for i in 0..count.min(MAX_FLOWS) {
        let (Some(start), Some(end)) = (be_u32(record, 12 + i * 8), be_u32(record, 16 + i * 8))
        else {
            break;
        };
        let start = (start as usize).max(previous_end);
        let end = (end as usize).min(text.len()).max(start);
        flows.push(text.get(start..end).unwrap_or_default().to_vec());
        previous_end = end;
    }
    if flows.is_empty() { whole() } else { flows }
}

/// The work that the fragments of one book may take to go into their skeletons, in bytes
/// moved and scanned for each byte of flow 0. Fragments in the order of their insert
/// positions, as real books give them, take about two bytes of work for each byte of
/// flow 0. Fragments in another order can move a whole part for each fragment: a part of
/// 2 MB with 200,000 empty fragments is about 200 GB of work.
const ASSEMBLY_WORK_FACTOR: usize = 8;

/// The work that the fragments of any book may take, in bytes, in addition to
/// [`ASSEMBLY_WORK_FACTOR`] for each byte of flow 0: some tenths of a second.
const ASSEMBLY_WORK_FLOOR: usize = 256 << 20;

/// The XHTML of one part while its fragments go in, as a gap buffer: the bytes before
/// the insert point, and the bytes after it in reverse order. A fragment that goes in at
/// or after the previous insert point moves only the bytes between the two points, so
/// fragments in order take linear time.
struct PartBuffer {
    front: Vec<u8>,
    /// The bytes after the insert point, the last byte first.
    back: Vec<u8>,
}

impl PartBuffer {
    fn new(skeleton: &[u8]) -> PartBuffer {
        PartBuffer {
            front: skeleton.to_vec(),
            back: Vec::new(),
        }
    }

    fn len(&self) -> usize {
        self.front.len() + self.back.len()
    }

    /// Moves the insert point to `at`, at most the end. Returns the count of bytes moved.
    fn seek(&mut self, at: usize) -> usize {
        let at = at.min(self.len());
        if at < self.front.len() {
            let moved = self.front.len() - at;
            self.back.extend(self.front.drain(at..).rev());
            moved
        } else {
            let moved = at - self.front.len();
            let keep = self.back.len() - moved;
            self.front.extend(self.back.drain(keep..).rev());
            moved
        }
    }

    /// Puts `bytes` at `at` (at most the end). Some writers give an insert position
    /// inside a tag: the bytes then go after the tag. Returns the count of bytes moved,
    /// scanned, and copied.
    fn insert(&mut self, at: usize, bytes: &[u8]) -> usize {
        let mut work = self.seek(at);
        // The insert point is inside a tag if the last `<` or `>` before it is a `<`.
        // `memchr` scans fast also in a debug build (the dependencies build with opt-level 2):
        // the bound of the work of a book is up to some hundred MB of scanning.
        let mark = memchr::memrchr2(b'<', b'>', &self.front);
        work += self.front.len() - mark.unwrap_or(0);
        if mark.is_some_and(|m| self.front[m] == b'<') {
            // `back` holds the bytes after the insert point in reverse order.
            let close = memchr::memrchr(b'>', &self.back).map(|i| self.back.len() - 1 - i);
            work += close.map_or(self.back.len(), |c| c + 1);
            if let Some(close) = close {
                work += self.seek(self.front.len() + close + 1);
            }
        }
        self.front.extend_from_slice(bytes);
        work + bytes.len()
    }

    fn into_html(mut self) -> Vec<u8> {
        self.front.extend(self.back.drain(..).rev());
        self.front
    }
}

pub fn assemble(section: &Section) -> Result<Assembled, ConvertError> {
    let text = section.text()?;
    let flows = read_fdst(section, &text);
    let mobi = section
        .header
        .mobi
        .as_ref()
        // Not UI text: a detail of the converter, for developers.
        .ok_or_else(|| ConvertError::corrupt("a KF8 book without a MOBI header"))?;
    let flow0 = &flows[0];
    let skeletons: Vec<Skeleton> = Index::read(section, mobi.skeleton_index)?
        .entries
        .iter()
        .map(|e| {
            let v = e.tag_values(6);
            Skeleton {
                fragments: e.tag(1).unwrap_or(0) as usize,
                start: v.first().copied().unwrap_or(0) as usize,
                length: v.get(1).copied().unwrap_or(0) as usize,
            }
        })
        .collect();
    let fragments: Vec<Fragment> = if mobi.fragment_index == NO_INDEX {
        Vec::new()
    } else {
        Index::read(section, mobi.fragment_index)?
            .entries
            .iter()
            .map(|e| Fragment {
                insert: e.name_text().trim().parse().unwrap_or(0),
                length: e.tag_values(6).get(1).copied().unwrap_or(0) as usize,
            })
            .collect()
    };
    let mut parts = Vec::with_capacity(skeletons.len());
    let mut next = 0usize;
    // The end in flow 0 of the previous skeleton and its fragments.
    let mut previous_end = 0usize;
    let mut work_left = flow0
        .len()
        .saturating_mul(ASSEMBLY_WORK_FACTOR)
        .saturating_add(ASSEMBLY_WORK_FLOOR);
    for skeleton in &skeletons {
        // Each skeleton and its fragments follow the previous skeleton and its fragments
        // in flow 0. Skeletons that overlap would copy flow 0 again for each skeleton, so
        // the parts together are never longer than flow 0.
        if skeleton.start < previous_end {
            // Not UI text: a detail of the converter, for developers.
            return Err(ConvertError::corrupt("the skeletons overlap"));
        }
        let end = skeleton
            .start
            .checked_add(skeleton.length)
            // Not UI text: a detail of the converter, for developers.
            .ok_or_else(|| ConvertError::corrupt("a skeleton is outside the text"))?;
        let mut html = PartBuffer::new(
            flow0
                .get(skeleton.start..end)
                // Not UI text: a detail of the converter, for developers.
                .ok_or_else(|| ConvertError::corrupt("a skeleton is outside the text"))?,
        );
        let mut base = end;
        for _ in 0..skeleton.fragments {
            let fragment = fragments
                .get(next)
                // Not UI text: a detail of the converter, for developers.
                .ok_or_else(|| ConvertError::corrupt("a fragment is missing"))?;
            next += 1;
            let slice = base
                .checked_add(fragment.length)
                .and_then(|fragment_end| flow0.get(base..fragment_end))
                // Not UI text: a detail of the converter, for developers.
                .ok_or_else(|| ConvertError::corrupt("a fragment is outside the text"))?;
            let at = fragment
                .insert
                .checked_sub(skeleton.start)
                // Not UI text: a detail of the converter, for developers.
                .ok_or_else(|| ConvertError::corrupt("a fragment goes before its skeleton"))?;
            let work = html.insert(at, slice);
            work_left = work_left.checked_sub(work).ok_or_else(|| {
                // Not UI text: a detail of the converter, for developers.
                ConvertError::corrupt("the fragments take too much work to assemble")
            })?;
            base += fragment.length;
        }
        previous_end = base;
        let html = html.into_html();
        // A part without a byte has nothing to show. Each part becomes a chapter that
        // repeats the head of the book, so thousands of empty skeletons of 2 bytes each in
        // the index would cost a chapter each.
        if html.is_empty() {
            continue;
        }
        parts.push(Part {
            start: skeleton.start,
            html,
        });
    }
    if parts.is_empty() && !skeletons.is_empty() {
        parts.push(Part {
            start: 0,
            html: Vec::new(),
        });
    }
    Ok(Assembled {
        parts,
        flows,
        fragments,
    })
}

/// The `kindle:pos` targets of a part's text: `(fid, offset)` pairs.
fn pos_targets(html: &[u8]) -> Vec<(usize, usize)> {
    let text = String::from_utf8_lossy(html);
    let mut out = Vec::new();
    for (i, _) in text.match_indices("kindle:pos:fid:") {
        let rest = &text[i + "kindle:pos:fid:".len()..];
        let fid: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        // `:off:` comes right after the fid (`kindle:pos:fid:000A:off:00000000AF`). A
        // search of the rest of the part for each link would take quadratic time.
        let Some(after) = rest[fid.len()..].strip_prefix(":off:") else {
            continue;
        };
        let off: String = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        if let (Some(f), Some(o)) = (base32(&fid), base32(&off)) {
            out.push((f, o));
        }
    }
    out
}

#[derive(Debug, Clone)]
pub struct Kf8Entry {
    pub position: Option<usize>,
    pub label: String,
    pub depth: u64,
    pub parent: Option<usize>,
}

/// The NCX: the position from tag 6 (fragment and offset), else from tag 1. The entries,
/// the labels, and the repeats follow the rules of a MOBI 6 book
/// (`crate::mobi6::ncx_entries`): many entries can name one CNCX string of 1 MiB.
pub fn read_ncx(section: &Section, assembled: &Assembled) -> Vec<Kf8Entry> {
    let Some(mobi) = &section.header.mobi else {
        return Vec::new();
    };
    if mobi.ncx_index == NO_INDEX {
        return Vec::new();
    }
    let Ok(index) = Index::read(section, mobi.ncx_index) else {
        return Vec::new();
    };
    crate::mobi6::ncx_entries(section, &index, |e| match e.tag_values(6) {
        [fid, off, ..] => {
            assembled.position(usize::try_from(*fid).ok()?, usize::try_from(*off).ok()?)
        }
        _ => usize::try_from(e.tag(1)?).ok(),
    })
    .into_iter()
    .map(|e| Kf8Entry {
        position: e.offset,
        label: e.label,
        depth: e.depth,
        parent: e.parent,
    })
    .collect()
}

/// The most entries of a guide that the converter reads (1,000). A real guide has about
/// ten. An entry takes 5 bytes of the file, and it can name a title of 1 MiB.
const MAX_GUIDE_ENTRIES: usize = 1_000;

/// The guide: `(type, title, position)` of each entry.
fn read_guide(section: &Section, assembled: &Assembled) -> Vec<(String, String, usize)> {
    let Some(mobi) = &section.header.mobi else {
        return Vec::new();
    };
    if mobi.guide_index == NO_INDEX {
        return Vec::new();
    }
    let Ok(index) = Index::read_limited(section, mobi.guide_index, MAX_GUIDE_ENTRIES) else {
        return Vec::new();
    };
    let mut titles = TocLabels::default();
    index
        .entries
        .iter()
        .filter_map(|e| {
            let position = match e.tag_values(6) {
                [fid, off, ..] => assembled.position(*fid as usize, *off as usize)?,
                _ => return None,
            };
            let title = e
                .tag(1)
                .and_then(|o| index.cncx(o))
                .map(|b| titles.label(section, b))
                .unwrap_or_default();
            titles.keep(&title);
            Some((e.name_text(), title, position))
        })
        .collect()
}

/// The first resource record (absolute) and the count of resources. In a combo file the
/// resources are before the `BOUNDARY` record, where the MOBI 6 header names them.
pub fn resource_range(section: &Section) -> Option<(usize, Option<usize>)> {
    let count = section
        .header
        .exth_u32(125)
        .filter(|&c| c > 0)
        .map(|c| c as usize);
    if section.base > 0 {
        let first = crate::mobi::Section::new(section.pdb, 0, section.base).ok()?;
        let f = first.header.mobi.as_ref()?.first_image;
        let count = count.or_else(|| {
            first
                .header
                .exth_u32(125)
                .filter(|&c| c > 0)
                .map(|c| c as usize)
        });
        return (f != NO_INDEX).then_some((f as usize, count));
    }
    let f = section.header.mobi.as_ref()?.first_image;
    (f != NO_INDEX).then_some((f as usize, count))
}

/// The resource records: `(number counted from 1, bytes)`.
pub fn resources<'a>(section: &Section<'a>) -> Vec<(usize, &'a [u8])> {
    let Some((first, count)) = resource_range(section) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut index = first;
    while let Some(record) = section.absolute_record(index) {
        if count.is_some_and(|c| out.len() >= c) {
            break;
        }
        if record.starts_with(crate::pdb::BOUNDARY)
            || record.starts_with(b"FDST")
            || record.starts_with(b"FLIS")
            || record.starts_with(b"FCIS")
            || record == b"\xe9\x8e\r\n"
        {
            break;
        }
        out.push((index - first + 1, record));
        index += 1;
    }
    out
}

/// The largest font that one `FONT` record can give, in bytes. A font with every glyph
/// of a CJK script is some tens of MB, and the largest file of `corpus/` is 18 MB. A
/// record that inflates to more is no font: a small zlib stream can inflate to gigabytes.
pub const MAX_FONT: usize = 64 << 20;

/// The largest total of the fonts of one book, in bytes: four fonts of the largest
/// size. A font after this total is dropped, as a record that is no font is.
pub const MAX_FONTS_TOTAL: usize = 4 * MAX_FONT;

/// The largest buffer that the decoder reserves before it inflates a font, in bytes.
/// The size field of a record only sizes this first buffer, so a false size cannot
/// reserve gigabytes; the buffer grows with the inflated data.
const FONT_RESERVE: usize = 1 << 20;

/// The bytes of the signature at the start of a font: `OTTO`, `true`, `wOFF`, `wOF2`, or
/// the version 1.0 of a TrueType font.
const FONT_SIGNATURE: usize = 4;

/// Whether `data` starts with the signature of a font that the EPUB can declare
/// (`crate::epub_out::font_media_type`). A `FONT` record whose data is something else is
/// no font, and the book drops it.
fn is_font(data: &[u8]) -> bool {
    crate::epub_out::font_media_type(data).is_some()
}

/// Decodes a `FONT` record: the font data, de-obfuscated with the XOR key and inflated.
/// A font longer than [`MAX_FONT`] is refused, and so is data without the signature of a
/// font ([`is_font`]).
pub fn decode_font(record: &[u8]) -> Option<Vec<u8>> {
    decode_font_within(record, MAX_FONT).ok()
}

/// Decodes a `FONT` record as [`decode_font`] does, and refuses a font longer than
/// `limit` bytes. A refused record gives the count of bytes that the decoder inflated
/// before it stopped, at most `limit + 1`, so that the caller can count that work too.
fn decode_font_within(record: &[u8], limit: usize) -> Result<Vec<u8>, usize> {
    if !record.starts_with(b"FONT") {
        return Err(0);
    }
    let field = |at| be_u32(record, at).map(|v| v as usize).ok_or(0usize);
    let size = field(4)?;
    let flags = field(8)?;
    let data_at = field(12)?;
    let key_len = field(16)?;
    let key_at = field(20)?;
    let mut data = record.get(data_at..).ok_or(0usize)?.to_vec();
    if flags & 2 != 0 && key_len > 0 {
        let key = key_at
            .checked_add(key_len)
            .and_then(|key_end| record.get(key_at..key_end))
            .ok_or(0usize)?;
        for (i, b) in data.iter_mut().take(1040).enumerate() {
            *b ^= key[i % key_len];
        }
    }
    if flags & 1 != 0 {
        // One byte more than the limit tells a font of the limit from a longer one.
        let mut decoder =
            flate2::read::ZlibDecoder::new(&data[..]).take((limit as u64).saturating_add(1));
        // The signature first: a record that is no font stops after a few inflated bytes,
        // so a small stream of zeros cannot make the decoder inflate megabytes for
        // nothing.
        let mut out = Vec::new();
        let head = decoder
            .by_ref()
            .take(FONT_SIGNATURE as u64)
            .read_to_end(&mut out);
        if head.is_err() || !is_font(&out) {
            return Err(out.len());
        }
        out.reserve(size.min(FONT_RESERVE).min(limit));
        if decoder.read_to_end(&mut out).is_err() {
            return Err(out.len());
        }
        data = out;
    } else if !is_font(&data) {
        return Err(0);
    }
    if data.len() <= limit {
        Ok(data)
    } else if flags & 1 != 0 {
        Err(data.len())
    } else {
        Err(0)
    }
}

/// What a resource record becomes in the EPUB.
#[derive(Debug, Clone)]
pub enum ResourceFile {
    Image(Vec<u8>),
    Font(Vec<u8>),
}

/// The images and fonts of a KF8 book, by resource number. The fonts together are at
/// most [`MAX_FONTS_TOTAL`] bytes. The bytes that the decoder inflates for a record that
/// it refuses count against the same total, so that the fonts of one book never inflate
/// much more than [`MAX_FONTS_TOTAL`] bytes.
pub fn resource_files(section: &Section) -> Vec<(usize, ResourceFile)> {
    resource_files_within(section, MAX_FONTS_TOTAL)
}

/// The images and fonts of a KF8 book, as [`resource_files`] gives them, with the fonts
/// together at most `fonts_total` bytes.
fn resource_files_within(section: &Section, fonts_total: usize) -> Vec<(usize, ResourceFile)> {
    let mut fonts_left = fonts_total;
    resources(section)
        .into_iter()
        .filter_map(|(n, bytes)| {
            if ryn_formats::image_extension(bytes).is_some() {
                // A record with an image signature that does not read as an image is
                // dropped, as in a MOBI 6 book (`crate::book::image_records`).
                ryn_formats::checked_image_extension(bytes)
                    .map(|_| (n, ResourceFile::Image(bytes.to_vec())))
            } else {
                match decode_font_within(bytes, fonts_left.min(MAX_FONT)) {
                    Ok(font) => {
                        fonts_left -= font.len();
                        Some((n, ResourceFile::Font(font)))
                    }
                    Err(inflated) => {
                        fonts_left = fonts_left.saturating_sub(inflated);
                        None
                    }
                }
            }
        })
        .collect()
}

fn resource_path(n: usize, file: &ResourceFile) -> String {
    match file {
        ResourceFile::Image(bytes) => crate::book::image_path(n, bytes),
        // Not UI text: a name or a key inside the converted book file.
        ResourceFile::Font(bytes) => format!("{FONTS}font{n:05}.{}", font_extension(bytes)),
    }
}

/// Puts an anchor at each position, in the part that holds it.
pub fn anchor_parts(assembled: &Assembled, positions: &BTreeSet<usize>) -> Vec<Vec<u8>> {
    let mut by_part: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); assembled.parts.len()];
    let mut ids: Vec<HashMap<usize, Vec<usize>>> = vec![HashMap::new(); assembled.parts.len()];
    for &p in positions {
        if let Some((part, offset)) = assembled.locate(p) {
            by_part[part].insert(offset);
            ids[part].entry(offset).or_default().push(p);
        }
    }
    assembled
        .parts
        .iter()
        .enumerate()
        .map(|(i, part)| {
            let offsets = &by_part[i];
            if offsets.is_empty() {
                return part.html.clone();
            }
            let html = &part.html;
            let places =
                crate::mobi6::anchor_places(html, offsets)
                    .into_iter()
                    .map(|(place, offsets)| {
                        let positions: Vec<usize> = offsets
                            .iter()
                            .flat_map(|o| ids[i][o].iter().copied())
                            .collect();
                        (place, positions)
                    });
            let mut out = Vec::with_capacity(html.len() + offsets.len() * 32);
            let mut last = 0;
            // Found once for the part: a search for each place takes quadratic time.
            let body = body_start(html);
            for (place, positions) in places {
                // Never before the body: the anchor goes after the body start tag.
                let place = body.map_or(place, |b| place.max(b));
                out.extend_from_slice(&html[last..place.max(last)]);
                for p in positions {
                    out.extend_from_slice(format!("<a id=\"{ANCHOR}{p}\"></a>").as_bytes());
                }
                last = place.max(last);
            }
            out.extend_from_slice(&html[last..]);
            out
        })
        .collect()
}

/// The byte offset after the `body` start tag.
fn body_start(html: &[u8]) -> Option<usize> {
    let at = html
        .windows(5)
        .position(|w| w.eq_ignore_ascii_case(b"<body"))?;
    let end = html[at..].iter().position(|&b| b == b'>')?;
    Some(at + end + 1)
}

/// The positions that the links, the NCX, and the guide name.
pub fn targets(
    assembled: &Assembled,
    ncx: &[Kf8Entry],
    guide: &[(String, String, usize)],
) -> BTreeSet<usize> {
    let mut out: BTreeSet<usize> = ncx.iter().filter_map(|e| e.position).collect();
    out.extend(guide.iter().map(|g| g.2));
    for part in &assembled.parts {
        for (fid, off) in pos_targets(&part.html) {
            if let Some(p) = assembled.position(fid, off) {
                out.insert(p);
            }
        }
    }
    out
}

/// The number of the flow that a `kindle:flow:` URI names.
fn flow_number(uri: &str) -> Option<usize> {
    let rest = uri.trim().strip_prefix("kindle:flow:")?;
    let n: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect();
    base32(&n)
}

/// The most bytes of SVG flows that the converter puts into the chapters of one book
/// (4 MiB). The SVG around a picture has some hundred bytes, and a crafted text can name
/// one large flow at thousands of places.
const MAX_INLINE_SVG: usize = 4 << 20;

/// The `svg` element of the SVG flow `flow`, in place of the `img` that names the flow. A
/// flow with text gives `None`, because its text is not part of the text of the chapter,
/// and so does a flow with an `img`, which can name a flow again.
fn inline_svg(flow: &str, img: &Element) -> Option<Element> {
    let mut svg = html::parse(flow).into_iter().find_map(|node| match node {
        Node::Element(e) if e.name == "svg" => Some(e),
        _ => None,
    })?;
    let mut has_img = false;
    html::for_each_element(&mut svg.children, &mut |e| has_img |= e.name == "img");
    // `take_head` removes a `title`, which is no text of the chapter.
    let (shown, _) = html::take_head(vec![Node::Element(svg.clone())]);
    if has_img || html::has_text(&shown) {
        return None;
    }
    for (from, to) in [("id", "id"), ("alt", "aria-label")] {
        if let Some(value) = img.attr(from).filter(|v| !v.trim().is_empty()) {
            svg.set_attr(to, value);
        }
    }
    Some(svg)
}

/// Rewrites `kindle:` URIs: positions become anchors, resources and flows become paths
/// relative to `from` (a folder relative to [`DIR`]).
pub fn rewrite_uri(
    uri: &str,
    assembled: &Assembled,
    from: &str,
    resources: &HashMap<usize, String>,
    flows: &HashMap<usize, String>,
) -> Option<String> {
    let uri = uri.trim();
    if let Some(rest) = uri.strip_prefix("kindle:pos:fid:") {
        let (fid, rest) = rest.split_once(":off:")?;
        let off: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        let p = assembled.position(base32(fid)?, base32(&off)?)?;
        return Some(format!("#{ANCHOR}{p}"));
    }
    if let Some(rest) = uri.strip_prefix("kindle:embed:") {
        let n: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        let path = resources.get(&base32(&n)?)?;
        return Some(relative(from, &format!("{DIR}{path}")));
    }
    if let Some(n) = flow_number(uri) {
        let path = flows.get(&n)?;
        return Some(relative(from, &format!("{DIR}{path}")));
    }
    None
}

/// Whether a URL in a file of the folder `from` names an external resource or a file of
/// `known` (full paths). An external resource is one that the links of the chapters keep
/// (`crate::mobi6::is_external`), or a `data:` URL. A URL of another scheme with `://`,
/// for example `file:///etc/passwd`, names a file of the computer that reads the book, so
/// it is neither.
fn exists_from(from: &str, url: &str, known: &std::collections::HashSet<String>) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    if lower.starts_with("data:") || crate::mobi6::is_external(&lower) {
        return true;
    }
    let path = url.split(['#', '?']).next().unwrap_or("");
    known.contains(&crate::epub_out::join(from, path))
}

fn rewrite_css(
    css: &str,
    assembled: &Assembled,
    from: &str,
    resources: &HashMap<usize, String>,
    flows: &HashMap<usize, String>,
) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(i) = rest.find("kindle:") {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        let end = tail
            .find(|c: char| c == ')' || c == '"' || c == '\'' || c.is_whitespace())
            .unwrap_or(tail.len());
        let uri = &tail[..end];
        match rewrite_uri(uri, assembled, from, resources, flows) {
            Some(path) => out.push_str(&path),
            None => out.push_str(uri),
        }
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

/// Adds a document to the end of another one, in a `div` with the attributes of its `body`,
/// so that the texts of the two documents do not run into one line.
fn join_documents(to: &mut (Vec<Node>, Head), (nodes, head): (Vec<Node>, Head)) {
    let mut div = Element::new("div");
    div.attrs = body_attributes(&head.body_attrs);
    div.children = nodes;
    to.0.push(Node::Element(div));
    // Most parts repeat the head of the part before.
    if !to.1.stylesheets.ends_with(&head.stylesheets) {
        to.1.stylesheets.extend(head.stylesheets);
    }
    if !to.1.styles.ends_with(&head.styles) {
        to.1.styles.extend(head.styles);
    }
}

pub fn convert(section: &Section, file: &[u8]) -> Result<Book, ConvertError> {
    let assembled = assemble(section)?;
    let ncx = read_ncx(section, &assembled);
    let guide = read_guide(section, &assembled);
    let marked = anchor_parts(&assembled, &targets(&assembled, &ncx, &guide));

    let metadata = mobi_metadata(section, file);
    // Each chapter repeats the title and the language of the book. As in a MOBI 6 book,
    // the copies share one cap (`MAX_HEAD_COPIES` of `mobi6`): a title of 64 KiB in each
    // of 16,000 parts would take 1 GiB.
    let cap = crate::mobi6::head_cap(marked.len().min(crate::mobi6::MAX_PARTS));
    let title = crate::mobi6::cut(&title_of(&metadata), cap).to_owned();
    let lang = metadata.lang.clone().filter(|l| l.len() <= cap);

    let files = resource_files(section);
    let resource_paths: HashMap<usize, String> = files
        .iter()
        .map(|(n, f)| (*n, resource_path(*n, f)))
        .collect();
    let mut flow_paths: HashMap<usize, String> = HashMap::new();
    let mut flow_resources = Vec::new();
    for (i, flow) in assembled.flows.iter().enumerate().skip(1) {
        if flow.is_empty() {
            continue;
        }
        let text = String::from_utf8_lossy(flow);
        let trimmed = text.trim_start();
        let is_svg =
            trimmed.starts_with("<svg") || (trimmed.starts_with("<?xml") && text.contains("<svg"));
        let path = if is_svg {
            // Not UI text: a name or a key inside the converted book file.
            format!("{IMAGES}flow{i:04}.svg")
        } else {
            // Not UI text: a name or a key inside the converted book file.
            format!("{STYLES}flow{i:04}.css")
        };
        flow_paths.insert(i, path.clone());
        flow_resources.push((i, path, is_svg, text.into_owned()));
    }

    let paths: std::collections::HashSet<String> = resource_paths
        .values()
        .chain(flow_paths.values())
        .cloned()
        .collect();
    let known = paths.iter().map(|p| format!("{DIR}{p}")).collect();
    let text_dir = format!("{DIR}{TEXT}");
    // An EPUB reader draws no SVG file that names another file, so the SVG around a picture
    // of the book goes into the chapter.
    let wrappers: HashMap<usize, &str> = flow_resources
        .iter()
        .filter(|(_, _, is_svg, text)| *is_svg && text.contains("kindle:embed:"))
        .map(|(i, _, _, text)| (*i, text.as_str()))
        .collect();
    let mut inline_left = MAX_INLINE_SVG;
    let mut documents = Vec::new();
    for html in &marked {
        let source = section.decode(html);
        let mut nodes = html::parse(&source);
        html::for_each_element(&mut nodes, &mut |e| {
            if e.name == "img"
                && let Some(n) = e.attr("src").and_then(flow_number)
                && let Some(flow) = wrappers.get(&n)
                && let Some(left) = inline_left.checked_sub(flow.len())
            {
                inline_left = left;
                if let Some(svg) = inline_svg(flow, e) {
                    *e = svg;
                }
            }
        });
        let (mut nodes, head) = html::take_head(nodes);
        html::for_each_element(&mut nodes, &mut |e| {
            for attr in ["href", "src", "xlink:href", "data"] {
                if let Some(v) = e.attr(attr).map(str::to_owned)
                    && v.trim_start().starts_with("kindle:")
                {
                    match rewrite_uri(&v, &assembled, &text_dir, &resource_paths, &flow_paths) {
                        Some(new) => e.set_attr(attr, new),
                        None => {
                            e.remove_attr(attr);
                        }
                    }
                }
            }
        });
        documents.push((nodes, head));
    }
    let documents = crate::mobi6::join_parts(documents, join_documents);

    let sheet = relative(&text_dir, &format!("{DIR}{CLEANER_SHEET}"));
    let mut chapters = Vec::new();
    let mut ids: HashMap<String, (usize, String)> = HashMap::new();
    for (index, (nodes, head)) in documents.into_iter().enumerate() {
        let cleaned = Cleaner::new().clean(nodes);
        for (old, new) in &cleaned.id_map {
            ids.entry(old.clone()).or_insert((index, new.clone()));
        }
        let mut stylesheets = Vec::new();
        for href in &head.stylesheets {
            let href = if href.trim_start().starts_with("kindle:") {
                rewrite_uri(href, &assembled, &text_dir, &resource_paths, &flow_paths)
            } else {
                None
            };
            if let Some(h) = href {
                stylesheets.push(h);
            }
        }
        stylesheets.push(sheet.clone());
        let styles = head
            .styles
            .iter()
            .map(|s| rewrite_css(s, &assembled, &text_dir, &resource_paths, &flow_paths))
            .map(|s| crate::css::clean_with(&s, &|u| exists_from(&text_dir, u, &known)))
            .collect();
        chapters.push(Chapter {
            // Not UI text: a name or a key inside the converted book file.
            path: format!("{TEXT}part{index:04}.xhtml"),
            doc: Document {
                title: title.clone(),
                lang: head.lang.clone().or_else(|| lang.clone()),
                stylesheets,
                styles,
                body_attrs: body_attributes(&head.body_attrs),
                nodes: cleaned.nodes,
            },
            has_svg: cleaned.has_svg,
            has_mathml: cleaned.has_mathml,
            linear: true,
        });
    }
    let mut parts = crate::mobi6::Parts { chapters, ids };
    crate::mobi6::link_parts(&mut parts, &paths);
    let href = |p: usize| crate::mobi6::href_of(&parts, &format!("{ANCHOR}{p}"));

    let toc = nest(
        ncx.iter()
            .map(|e| {
                let entry = e.position.and_then(href).map(|href| TocEntry {
                    label: e.label.clone(),
                    href,
                    children: Vec::new(),
                });
                (entry, e.depth, e.parent)
            })
            .collect(),
    );
    let mut landmarks = Vec::new();
    let mut guide_refs = Vec::new();
    for (kind, title, position) in &guide {
        let Some(h) = href(*position) else { continue };
        let kind = kind.trim().to_ascii_lowercase();
        let landmark = match kind.as_str() {
            "toc" => Some("toc"),
            "text" | "start" => Some("bodymatter"),
            "cover" => Some("cover"),
            _ => None,
        };
        let title = if title.trim().is_empty() {
            kind.clone()
        } else {
            title.trim().to_owned()
        };
        if let Some(l) = landmark {
            landmarks.push(Landmark {
                kind: l.into(),
                label: title.clone(),
                href: h.clone(),
            });
        }
        guide_refs.push(GuideRef {
            kind: if kind == "start" { "text".into() } else { kind },
            title,
            href: h,
        });
    }

    let mut resources = vec![cleaner_sheet()];
    for (n, f) in files {
        let bytes = match f {
            ResourceFile::Image(b) | ResourceFile::Font(b) => b,
        };
        resources.push(Resource {
            path: resource_paths[&n].clone(),
            bytes,
            media_type: None,
        });
    }
    let styles_dir = format!("{DIR}{STYLES}");
    let images_dir = format!("{DIR}{IMAGES}");
    for (_, path, is_svg, text) in flow_resources {
        let from = if is_svg { &images_dir } else { &styles_dir };
        let text = rewrite_css(&text, &assembled, from, &resource_paths, &flow_paths);
        let text = if is_svg {
            text
        } else {
            crate::css::clean_with(&text, &|u| exists_from(from, u, &known))
        };
        resources.push(Resource {
            path,
            bytes: text.into_bytes(),
            media_type: Some(if is_svg { "image/svg+xml" } else { "text/css" }.into()),
        });
    }
    let cover = [201, 202].into_iter().find_map(|kind| {
        let offset = section.header.exth_u32(kind)?;
        (offset != NO_INDEX)
            .then(|| resource_paths.get(&(offset as usize + 1)).cloned())
            .flatten()
    });
    let page_progression = section
        .header
        .exth_values(527)
        .next()
        .map(|v| section.decode(v).trim().to_owned())
        .filter(|v| v == "rtl" || v == "ltr");
    Ok(Book {
        metadata,
        chapters: parts.chapters,
        resources,
        toc,
        landmarks,
        guide: guide_refs,
        cover,
        page_list: Vec::new(),
        page_progression,
    })
}

/// The assembled book, its NCX, and the text of each part with an anchor at each target.
pub type Inspected = (Assembled, Vec<Kf8Entry>, Vec<Vec<u8>>);

pub fn parts_for_inspection(section: &Section) -> Result<Inspected, ConvertError> {
    let assembled = assemble(section)?;
    let ncx = read_ncx(section, &assembled);
    let guide = read_guide(section, &assembled);
    let marked = anchor_parts(&assembled, &targets(&assembled, &ncx, &guide));
    Ok((assembled, ncx, marked))
}

#[cfg(test)]
#[path = "kf8_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "kf8_bad_offsets_and_large_parts_tests.rs"]
mod kf8_bad_offsets_and_large_parts_tests;

#[cfg(test)]
#[path = "kf8_overlapping_skeletons_tests.rs"]
mod kf8_overlapping_skeletons_tests;

#[cfg(test)]
#[path = "kf8_font_inflation_limit_tests.rs"]
mod kf8_font_inflation_limit_tests;

#[cfg(test)]
#[path = "kf8_anchors_of_a_large_part_tests.rs"]
mod kf8_anchors_of_a_large_part_tests;

#[cfg(test)]
#[path = "kf8_position_targets_time_tests.rs"]
mod kf8_position_targets_time_tests;

#[cfg(test)]
#[path = "kf8_fonts_without_a_signature_tests.rs"]
mod kf8_fonts_without_a_signature_tests;

#[cfg(test)]
#[path = "kf8_title_in_every_part_tests.rs"]
mod kf8_title_in_every_part_tests;

#[cfg(test)]
#[path = "kf8_local_file_urls_tests.rs"]
mod kf8_local_file_urls_tests;

#[cfg(test)]
#[path = "kf8_ncx_labels_tests.rs"]
mod kf8_ncx_labels_tests;

#[cfg(test)]
#[path = "kf8_images_of_the_chapters_tests.rs"]
mod kf8_images_of_the_chapters_tests;

#[cfg(test)]
#[path = "kf8_toc_entries_without_a_place_tests.rs"]
mod kf8_toc_entries_without_a_place_tests;

#[cfg(test)]
#[path = "kf8_guide_titles_tests.rs"]
mod kf8_guide_titles_tests;

#[cfg(test)]
#[path = "kf8_lost_toc_entries_tests.rs"]
mod kf8_lost_toc_entries_tests;

#[cfg(test)]
#[path = "kf8_many_parts_tests.rs"]
mod kf8_many_parts_tests;

#[cfg(test)]
#[path = "kf8_svg_pictures_tests.rs"]
mod kf8_svg_pictures_tests;
