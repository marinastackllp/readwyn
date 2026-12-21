//! Reads a font file that the reader adds to the Text panel: a TrueType or OpenType font,
//! or a collection of them.
//!
//! A font file is untrusted input (`docs/security.md`, "Files from outside"). The text
//! system of the platform parses each font that it loads, so this reader gives it only a
//! font that the app made again from the file: the tables that a text system needs to set
//! a book (`KEPT_TABLES`), checked with the safe parser `read-fonts`, a `name` table of the
//! app with the family name under the clean text rule, and vertical metrics within
//! `MAX_METRIC_EMS`. Each face of a collection becomes a font of its own: the text systems
//! load a single font from memory, and only this code reads a collection.

use ryn_text::text;
use std::collections::HashSet;
use std::fmt;

use ryn_api::RESERVED_FONT_FAMILIES;
use ryn_parse::bytes::{be_u16, be_u32};
use ryn_parse::clean::{clean_text, clean_value};
use skrifa::MetadataProvider;
use skrifa::raw::tables::name::{Name, NameRecord};
use skrifa::raw::types::{NameId, Tag};
use skrifa::raw::{FontData, FontRead, FontRef, TableProvider};

/// The largest font file that the reader can add. The large CJK fonts are smaller.
pub const MAX_FONT_FILE: u64 = 64 * 1024 * 1024;
/// The most data that the faces of one collection can take, when each face has its own
/// copy of the tables that the collection shares. A face past the limit stays out.
const MAX_FACES_DATA: usize = 96 * 1024 * 1024;
/// The most table directories of a collection that the reader reads.
const MAX_FACES: usize = 64;
/// The longest family name, in characters.
const MAX_FAMILY: usize = 128;
/// The longest record of a family or a style name that the reader decodes, in bytes
/// (`docs/security.md`). A family of `MAX_FAMILY` characters takes at most 512 bytes in
/// UTF-16. A longer record gives no name, so many records cannot make the reader decode
/// and clean megabytes of text.
const MAX_NAME_RECORD: usize = 1024;
/// The highest ascender, the deepest descender, and the largest line gap of a face, in
/// ems (`docs/security.md`). A larger value becomes this value.
const MAX_METRIC_EMS: i32 = 4;
/// The longest PostScript name: the limit of the OpenType specification.
const MAX_POSTSCRIPT_NAME: usize = 63;

/// The tables that the font of the app keeps: the outlines, the metrics, the character
/// map, and the tables of layout and of variations. Every other table goes, for example
/// `SVG `, the colour and bitmap tables, the signature `DSIG`, and the tables that no
/// specification names. `name` is in the list, but the app writes its own (`name_table`).
const KEPT_TABLES: [&[u8; 4]; 37] = [
    b"cmap", b"head", b"hhea", b"hmtx", b"maxp", b"name", b"OS/2", b"post", b"glyf", b"loca",
    b"cvt ", b"fpgm", b"prep", b"gasp", b"CFF ", b"CFF2", b"VORG", b"GDEF", b"GPOS", b"GSUB",
    b"BASE", b"JSTF", b"MATH", b"kern", b"fvar", b"gvar", b"avar", b"cvar", b"HVAR", b"MVAR",
    b"VVAR", b"STAT", b"vhea", b"vmtx", b"hdmx", b"LTSH", b"VDMX",
];

/// A face of a font file, as a font of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontFace {
    /// The family name: the name that the text systems find the font by. The `name` table
    /// of `data` gives this name and no other.
    pub family: String,
    /// Each family name that the file gives for the face, under the clean text rule. A
    /// file can give another family in another record (`reserved_family`).
    pub names: Vec<String>,
    pub data: Vec<u8>,
}

/// Why a font file cannot be used. The text is for the reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontError {
    NotAFont,
    Damaged,
    TooLarge,
    /// The font has no "m". The text system needs that letter for its measurements.
    NoLatinLetters,
    NoName,
}

impl fmt::Display for FontError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            FontError::NotAFont => text!("formats-font-not-a-font"),
            FontError::Damaged => text!("formats-font-damaged"),
            FontError::TooLarge => text!("formats-font-too-large"),
            FontError::NoLatinLetters => text!("formats-font-no-latin"),
            FontError::NoName => text!("formats-font-no-name"),
        })
    }
}

fn tag(name: &[u8; 4]) -> Tag {
    Tag::new(name)
}

/// A table of a face: its tag and its bytes in the file.
type Table<'a> = ([u8; 4], &'a [u8]);

/// The name under the clean text rule, if the UI can show it: not empty and not too long.
fn usable_name(name: &str) -> Option<String> {
    clean_value(name).filter(|name| name.chars().count() <= MAX_FAMILY)
}

/// The table directories of the file: the offset of each directory of a collection, each
/// once, or the start of a single font. A collection gives at most `MAX_FACES`
/// directories, and no more than its file has room for: its count of faces can lie.
fn directories(bytes: &[u8]) -> Result<Vec<usize>, FontError> {
    if bytes.get(..4) != Some(b"ttcf".as_slice()) {
        return Ok(vec![0]);
    }
    let count = be_u32(bytes, 8).ok_or(FontError::Damaged)?;
    let room = bytes.len().saturating_sub(12) / 4;
    let count = usize::try_from(count)
        .unwrap_or(usize::MAX)
        .min(MAX_FACES)
        .min(room);
    let mut offsets: Vec<usize> = Vec::with_capacity(count);
    for index in 0..count {
        let offset = be_u32(bytes, 12 + 4 * index).ok_or(FontError::Damaged)? as usize;
        if !offsets.contains(&offset) {
            offsets.push(offset);
        }
    }
    Ok(offsets)
}

/// The version of the face whose table directory starts at `at`, and its tables of
/// `KEPT_TABLES`, sorted by tag. Each record of the directory must lie inside the file, and
/// no two neighbouring records can have the same tag. The other tables stay out, so a
/// table that the app does not read is never copied.
fn kept_tables(bytes: &[u8], at: usize) -> Result<(u32, Vec<Table<'_>>), FontError> {
    let version = be_u32(bytes, at).ok_or(FontError::Damaged)?;
    if !matches!(version, 0x0001_0000 | 0x4F54_544F | 0x7472_7565) {
        return Err(FontError::Damaged);
    }
    let count = usize::from(be_u16(bytes, at + 4).ok_or(FontError::Damaged)?);
    let mut kept: Vec<Table<'_>> = Vec::new();
    let mut last: Option<[u8; 4]> = None;
    for index in 0..count {
        let record = at + 12 + 16 * index;
        let tag: [u8; 4] = bytes
            .get(record..record + 4)
            .and_then(|tag| tag.try_into().ok())
            .ok_or(FontError::Damaged)?;
        let offset = be_u32(bytes, record + 8).ok_or(FontError::Damaged)? as usize;
        let length = be_u32(bytes, record + 12).ok_or(FontError::Damaged)? as usize;
        let data = offset
            .checked_add(length)
            .and_then(|end| bytes.get(offset..end))
            .ok_or(FontError::Damaged)?;
        if last == Some(tag) {
            return Err(FontError::Damaged);
        }
        last = Some(tag);
        if KEPT_TABLES.contains(&&tag) {
            // An offset of 0 names the directory itself: the parser reads no table there.
            if offset == 0 {
                return Err(FontError::Damaged);
            }
            kept.push((tag, data));
        }
    }
    kept.sort_by_key(|(tag, _)| *tag);
    if kept.windows(2).any(|pair| pair[0].0 == pair[1].0) {
        return Err(FontError::Damaged);
    }
    Ok((version, kept))
}

fn table<'a>(tables: &[Table<'a>], name: &[u8; 4]) -> Option<&'a [u8]> {
    tables
        .iter()
        .find(|(tag, _)| tag == name)
        .map(|(_, data)| *data)
}

/// The names of a face that the app keeps.
struct Names {
    /// The family name that the text systems find the font by.
    family: String,
    /// The style, for example "Bold Italic".
    style: String,
    /// Each family name of the file, under the clean text rule.
    families: Vec<String>,
}

/// True if the language of `record` is English: Windows English of any country, Mac
/// English, or a record of the Unicode platform, which has no language.
fn english(record: &NameRecord) -> bool {
    match record.platform_id() {
        0 => true,
        1 => record.language_id() == 0,
        3 => (record.language_id() & 0x3FF) == 0x09,
        _ => false,
    }
}

/// The text of `record`, as the app can show it, and whether the record gives it as it
/// is: no character that the clean text rule removes and no character that did not decode.
/// A text in an encoding that `read-fonts` does not decode is empty, so it gives nothing.
/// A UTF-16 text that starts with U+FFFE has its bytes in the other order: it gives
/// nothing, and another record gives the name. A record of more than `MAX_NAME_RECORD`
/// bytes gives nothing, and the reader does not decode it.
fn record_text(name: &Name, record: &NameRecord) -> Option<(String, bool)> {
    if usize::from(record.length()) > MAX_NAME_RECORD {
        return None;
    }
    let raw: String = record.string(name.string_data()).ok()?.chars().collect();
    if raw.starts_with('\u{FFFE}') {
        return None;
    }
    let value = usable_name(&raw)?;
    let exact = value == raw && !raw.contains(char::REPLACEMENT_CHARACTER);
    Some((value, exact))
}

/// The best text of the records of `ids` (the first ID first): a record that gives its
/// text as it is before a cleaned one, English before another language, a Unicode
/// platform before the Mac platform, and an earlier record before a later one. It also
/// gives every text of these records.
fn best_name(name: &Name, ids: [NameId; 2]) -> (Option<String>, Vec<String>) {
    let mut best: Option<((usize, bool, bool, bool), String)> = None;
    let mut all: Vec<String> = Vec::new();
    // The texts of `all`, so that each record looks a text up once, not in the whole list.
    let mut seen: HashSet<String> = HashSet::new();
    for record in name.name_record() {
        let Some(rank) = ids.iter().position(|id| *id == record.name_id()) else {
            continue;
        };
        let Some((value, exact)) = record_text(name, record) else {
            continue;
        };
        let key = (rank, !exact, !english(record), record.platform_id() == 1);
        if seen.insert(value.clone()) {
            all.push(value.clone());
        }
        if best.as_ref().is_none_or(|(best, _)| key < *best) {
            best = Some((key, value));
        }
    }
    (best.map(|(_, value)| value), all)
}

/// The names of the `name` table `data`.
fn names(data: &[u8]) -> Result<Names, FontError> {
    let name = Name::read(FontData::new(data)).map_err(|_| FontError::Damaged)?;
    let (family, families) = best_name(
        &name,
        [NameId::TYPOGRAPHIC_FAMILY_NAME, NameId::FAMILY_NAME],
    );
    let (style, _) = best_name(
        &name,
        [NameId::TYPOGRAPHIC_SUBFAMILY_NAME, NameId::SUBFAMILY_NAME],
    );
    Ok(Names {
        family: family.ok_or(FontError::NoName)?,
        style: style.unwrap_or_else(|| "Regular".to_owned()), // Not UI text: a font style.
        families,
    })
}

/// The PostScript name of the face: the ASCII letters and digits of the family and of
/// the style, at most `MAX_POSTSCRIPT_NAME` characters.
fn postscript_name(family: &str, style: &str) -> String {
    let part =
        |text: &str| -> String { text.chars().filter(char::is_ascii_alphanumeric).collect() };
    let mut base = part(family);
    if base.is_empty() {
        // Not UI text: a PostScript name of a font, which the UI never shows.
        base = format!("Font{:016x}", ryn_hash::fnv1a_64(family.as_bytes()));
    }
    let style = part(style);
    let mut name = if style.is_empty() {
        base
    } else {
        format!("{base}-{style}")
    };
    // The name is ASCII, so each byte is a character.
    name.truncate(MAX_POSTSCRIPT_NAME);
    name
}

/// The `name` table of the font of the app: the family, the style, the full name, and the
/// PostScript name, in Windows records of English (US) in UTF-16. The text systems find the
/// font by this family and by no other name.
fn name_table(family: &str, style: &str) -> Vec<u8> {
    let full = format!("{family} {style}");
    let postscript = postscript_name(family, style);
    let records: [(u16, &str); 6] = [
        (1, family),
        (2, style),
        (4, &full),
        (6, &postscript),
        (16, family),
        (17, style),
    ];
    let strings: Vec<Vec<u8>> = records
        .iter()
        .map(|(_, text)| text.encode_utf16().flat_map(u16::to_be_bytes).collect())
        .collect();
    // A family and a style have at most `MAX_FAMILY` characters, so each length and each
    // offset fits in 16 bits.
    let count = records.len() as u16;
    let mut out = Vec::new();
    for value in [0, count, 6 + 12 * count] {
        out.extend_from_slice(&value.to_be_bytes());
    }
    let mut offset = 0u16;
    for ((id, _), string) in records.iter().zip(&strings) {
        let length = string.len() as u16;
        for value in [3, 1, 0x0409, *id, length, offset] {
            out.extend_from_slice(&value.to_be_bytes());
        }
        offset = offset.saturating_add(length);
    }
    for string in &strings {
        out.extend_from_slice(string);
    }
    out
}

/// `length` rounded up to a multiple of 4: tables start on a 4-byte boundary.
fn padded(length: usize) -> usize {
    length.div_ceil(4) * 4
}

/// The checksum of a table of OpenType: the sum of its 32-bit words, the last one padded
/// with zeros.
fn checksum(data: &[u8]) -> u32 {
    data.chunks(4).fold(0u32, |sum, chunk| {
        let mut word = [0u8; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}

/// Clamps the signed 16-bit field at `at` to `low..=high`.
fn clamp_i16(out: &mut [u8], at: usize, low: i32, high: i32) {
    if let Some(field) = out.get_mut(at..at + 2) {
        let value = i32::from(i16::from_be_bytes([field[0], field[1]]));
        let clamped = i16::try_from(value.clamp(low, high)).unwrap_or_default();
        field.copy_from_slice(&clamped.to_be_bytes());
    }
}

/// Clamps the unsigned 16-bit field at `at` to `0..=high`.
fn clamp_u16(out: &mut [u8], at: usize, high: i32) {
    if let Some(field) = out.get_mut(at..at + 2) {
        let value = i32::from(u16::from_be_bytes([field[0], field[1]]));
        let clamped = u16::try_from(value.min(high)).unwrap_or_default();
        field.copy_from_slice(&clamped.to_be_bytes());
    }
}

/// The place of each table in a font of the app: its tag, its offset, and its length.
type Place = ([u8; 4], usize, usize);

/// Keeps the vertical metrics of `hhea` and `OS/2` within `MAX_METRIC_EMS`: an ascender
/// and a line gap from 0 to the limit, a descender from minus the limit to 0. A text
/// system negates a descender, and a line of thousands of ems has no place on a page.
fn clamp_metrics(out: &mut [u8], places: &[Place]) {
    let place = |name: &[u8; 4]| {
        places
            .iter()
            .find(|(tag, _, _)| tag == name)
            .map(|(_, at, length)| (*at, *length))
    };
    let Some(units) = place(b"head")
        .filter(|(_, length)| *length >= 20)
        .and_then(|(at, _)| be_u16(out, at + 18))
    else {
        return;
    };
    let limit = (i32::from(units) * MAX_METRIC_EMS).min(i32::from(i16::MAX));
    if let Some((at, length)) = place(b"hhea")
        && length >= 10
    {
        clamp_i16(out, at + 4, 0, limit);
        clamp_i16(out, at + 6, -limit, 0);
        clamp_i16(out, at + 8, 0, limit);
    }
    if let Some((at, length)) = place(b"OS/2")
        && length >= 78
    {
        clamp_i16(out, at + 68, 0, limit);
        clamp_i16(out, at + 70, -limit, 0);
        clamp_i16(out, at + 72, 0, limit);
        clamp_u16(out, at + 74, limit);
        clamp_u16(out, at + 76, limit);
    }
}

/// The font of the app for a face: the `tables` of the face with `name` in place of its
/// `name` table, sorted by tag, with offsets into the new file, new checksums, and the
/// metrics of `clamp_metrics`. `budget` is the data that the faces can still take.
fn own_file(
    version: u32,
    tables: &[Table<'_>],
    name: &[u8],
    budget: &mut usize,
) -> Result<Vec<u8>, FontError> {
    let tables: Vec<Table<'_>> = tables
        .iter()
        .map(|&(tag, data)| (tag, if &tag == b"name" { name } else { data }))
        .collect();
    let count = tables.len();
    let size = 12
        + 16 * count
        + tables
            .iter()
            .map(|(_, data)| padded(data.len()))
            .sum::<usize>();
    *budget = budget.checked_sub(size).ok_or(FontError::TooLarge)?;
    let mut out = vec![0u8; 12 + 16 * count];
    out.reserve(size - out.len());
    let mut places: Vec<Place> = Vec::with_capacity(count);
    for (tag, data) in &tables {
        places.push((*tag, out.len(), data.len()));
        out.extend_from_slice(data);
        out.resize(padded(out.len()), 0);
    }
    clamp_metrics(&mut out, &places);
    let head = places
        .iter()
        .find(|(tag, _, length)| tag == b"head" && *length >= 12)
        .map(|(_, at, _)| *at);
    if let Some(field) = head.and_then(|at| out.get_mut(at + 8..at + 12)) {
        field.fill(0);
    }
    // The count is at most the length of `KEPT_TABLES`, so it fits in 16 bits.
    let tables = count as u16;
    let selector = if tables == 0 {
        0
    } else {
        tables.ilog2() as u16
    };
    let range = (1u16 << selector) * 16;
    let mut header = Vec::with_capacity(12 + 16 * count);
    header.extend_from_slice(&version.to_be_bytes());
    for value in [tables, range, selector, (tables * 16).saturating_sub(range)] {
        header.extend_from_slice(&value.to_be_bytes());
    }
    for (tag, at, length) in &places {
        let sum = out.get(*at..at + padded(*length)).map_or(0, checksum);
        // `size` passed the budget of at most `MAX_FACES_DATA`, so each offset fits.
        let offset = u32::try_from(*at).map_err(|_| FontError::TooLarge)?;
        let length = u32::try_from(*length).map_err(|_| FontError::TooLarge)?;
        header.extend_from_slice(tag);
        for value in [sum, offset, length] {
            header.extend_from_slice(&value.to_be_bytes());
        }
    }
    out[..header.len()].copy_from_slice(&header);
    if let Some(at) = head {
        let adjustment = 0xB1B0_AFBAu32.wrapping_sub(checksum(&out));
        if let Some(field) = out.get_mut(at + 8..at + 12) {
            field.copy_from_slice(&adjustment.to_be_bytes());
        }
    }
    Ok(out)
}

/// Checks that the font of the app can set a book: the tables that a text system reads
/// first parse, the em and the glyphs are in range, and "m" has a glyph.
fn check_face(font: &FontRef) -> Result<(), FontError> {
    let has = |name: &[u8; 4]| font.table_data(tag(name)).is_some();
    let outlines = (has(b"glyf") && has(b"loca")) || has(b"CFF ") || has(b"CFF2");
    if !outlines || !has(b"cmap") {
        return Err(FontError::Damaged);
    }
    let units = font.head().map_err(|_| FontError::Damaged)?.units_per_em();
    let glyphs = font.maxp().map_err(|_| FontError::Damaged)?.num_glyphs();
    font.hhea().map_err(|_| FontError::Damaged)?;
    font.hmtx().map_err(|_| FontError::Damaged)?;
    if !(16..=16384).contains(&units) || glyphs == 0 {
        return Err(FontError::Damaged);
    }
    if font
        .charmap()
        .map('m')
        .is_none_or(|glyph| glyph.to_u32() == 0)
    {
        return Err(FontError::NoLatinLetters);
    }
    Ok(())
}

/// The face whose table directory starts at `at`, as a font of the app. `same` is the
/// family that the face must have, if any: a face of another family gives `None`.
fn face(
    bytes: &[u8],
    at: usize,
    same: Option<&str>,
    budget: &mut usize,
) -> Result<Option<FontFace>, FontError> {
    let (version, tables) = kept_tables(bytes, at)?;
    for required in [b"head", b"hhea", b"hmtx", b"maxp", b"cmap", b"name"] {
        table(&tables, required).ok_or(FontError::Damaged)?;
    }
    let names = names(table(&tables, b"name").unwrap_or_default())?;
    if same.is_some_and(|family| family != names.family) {
        return Ok(None);
    }
    let data = own_file(
        version,
        &tables,
        &name_table(&names.family, &names.style),
        budget,
    )?;
    check_face(&FontRef::new(&data).map_err(|_| FontError::Damaged)?)?;
    let mut all = names.families;
    if !all.contains(&names.family) {
        all.insert(0, names.family.clone());
    }
    Ok(Some(FontFace {
        family: names.family,
        names: all,
        data,
    }))
}

/// The faces of a font file: one for a font, and for a collection each face of the family
/// of its first face, as fonts of the app (see the module). Two faces that give the same
/// font are one face. It rejects anything else.
pub fn read_faces(bytes: &[u8]) -> Result<Vec<FontFace>, FontError> {
    if bytes.len() as u64 > MAX_FONT_FILE {
        return Err(FontError::TooLarge);
    }
    let known = matches!(
        bytes.get(..4),
        Some([0, 1, 0, 0] | b"OTTO" | b"true" | b"ttcf")
    );
    if !known {
        return Err(FontError::NotAFont);
    }
    let mut faces: Vec<FontFace> = Vec::new();
    // The tables of each face that the loop read: a directory with the same tables as an
    // earlier one gives the same font, so it is not copied again.
    let mut seen: Vec<Vec<(usize, usize)>> = Vec::new();
    let mut budget = MAX_FACES_DATA;
    for at in directories(bytes)? {
        let read = kept_tables(bytes, at).map(|(_, tables)| {
            tables
                .iter()
                .map(|(_, data)| (data.as_ptr() as usize, data.len()))
                .collect::<Vec<_>>()
        });
        if let Ok(key) = &read {
            if seen.contains(key) {
                continue;
            }
            seen.push(key.clone());
        }
        let same = faces.first().map(|first| first.family.as_str());
        match (face(bytes, at, same, &mut budget), faces.is_empty()) {
            // The first face decides. A later face that fails only stays out: a
            // collection of text faces can also hold a face of ornaments.
            (Err(error), true) => return Err(error),
            // The faces took their share of data: the faces before stay.
            (Err(FontError::TooLarge), false) => break,
            (Err(_) | Ok(None), false) => {}
            (Ok(Some(face)), _) => {
                if !faces.iter().any(|kept| kept.data == face.data) {
                    faces.push(face);
                }
            }
            (Ok(None), true) => return Err(FontError::Damaged),
        }
    }
    if faces.is_empty() {
        return Err(FontError::Damaged);
    }
    Ok(faces)
}

/// The letter of the Latin alphabet that `c` looks like: the letters of Cyrillic and
/// Greek that a reader cannot tell from a Latin letter, the fullwidth forms, and the
/// characters that look like "l".
fn latin_lookalike(c: char) -> char {
    match c {
        'А' | 'Α' => 'A',
        'В' | 'Β' => 'B',
        'С' | 'Ϲ' => 'C',
        'Е' | 'Ε' => 'E',
        'Н' | 'Η' => 'H',
        'К' | 'Κ' => 'K',
        'М' | 'Μ' => 'M',
        'Ν' => 'N',
        'О' | 'Ο' => 'O',
        'Р' | 'Ρ' => 'P',
        'Ѕ' => 'S',
        'Т' | 'Τ' => 'T',
        'Х' | 'Χ' => 'X',
        'У' | 'Ү' | 'Υ' => 'Y',
        'Ζ' => 'Z',
        'Ј' => 'J',
        'Ԛ' => 'Q',
        'Ԝ' => 'W',
        'а' | 'α' => 'a',
        'ԁ' => 'd',
        'е' | 'ё' => 'e',
        'ɡ' => 'g',
        'һ' => 'h',
        'ј' | 'ϳ' | 'ȷ' => 'j',
        'κ' => 'k',
        'о' | 'ο' => 'o',
        'р' | 'ρ' => 'p',
        'ԛ' => 'q',
        'ѕ' => 's',
        'с' | 'ϲ' => 'c',
        'υ' => 'u',
        'ν' => 'v',
        'ԝ' => 'w',
        'х' | 'χ' => 'x',
        'у' | 'ү' => 'y',
        '0' => 'o',
        // "l", "I", "i", "1", and their lookalikes are one letter.
        'I' | 'i' | '1' | '|' | 'І' | 'і' | 'ї' | 'Ӏ' | 'ӏ' | 'Ι' | 'ι' | 'ı' | 'ℓ' | 'ⅼ' => {
            'l'
        }
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(u32::from(c) - 0xFEE0).map_or(c, latin_lookalike),
        _ => c,
    }
}

/// The form of `name` that two names that look the same share: the name under the clean
/// text rule, each letter as the Latin letter that it looks like, in lowercase.
fn skeleton(name: &str) -> String {
    clean_text(name)
        .trim()
        .chars()
        .map(latin_lookalike)
        .flat_map(char::to_lowercase)
        .map(latin_lookalike)
        .collect()
}

/// The family of the app (`RESERVED_FONT_FAMILIES`) that a family name of `face` takes or
/// looks like, in any case. The app refuses such a font: it would replace a face of the
/// app in the text system, or show as one in the Text panel.
pub fn reserved_family(face: &FontFace) -> Option<&'static str> {
    face.names.iter().chain([&face.family]).find_map(|name| {
        let name = skeleton(name);
        RESERVED_FONT_FAMILIES
            .iter()
            .copied()
            .find(|reserved| skeleton(reserved) == name)
    })
}

#[cfg(test)]
#[path = "font_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "font_rebuilt_faces_tests.rs"]
mod font_rebuilt_faces_tests;
