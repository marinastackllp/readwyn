//! The KRDS files of Kindle firmware 5 and later. Readwyn never writes them: it is not known
//! whether the Kindle accepts a file that another program wrote.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::{AnnotationKind, HighlightColor, Timestamp};
use ryn_device::DeviceAnnotation;
use ryn_device::files::{Beside, FatFolders, Owner};
use ryn_parse::bytes::Cursor;

use crate::{BookState, KindleError, annotation_id, header};

const SIGNATURE: [u8; 8] = [0, 0, 0, 0, 0, 0x1A, 0xB1, 0x26];

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i32),
    Long(i64),
    Str(Option<String>),
    Double(f64),
    Short(i16),
    Float(f32),
    Byte(i8),
    Char(u8),
    Object { name: String, values: Vec<Value> },
}

/// The deepest nesting of objects: the reader is recursive, and a crafted file could overflow the
/// stack. A real file nests three levels.
const MAX_DEPTH: usize = 64;

/// The most values of one file. A Bool takes two bytes of the file and some 56 bytes in memory.
const MAX_VALUES: usize = if cfg!(test) { 50_000 } else { 1_000_000 };

struct Reader<'a> {
    bytes: Cursor<'a>,
    depth: usize,
    count: usize,
}

impl Reader<'_> {
    fn string(&mut self) -> Option<Option<String>> {
        match self.bytes.u8()? {
            1 => Some(None),
            0 => {
                let len = self.bytes.be_u16()? as usize;
                let bytes = self.bytes.take(len)?;
                Some(Some(String::from_utf8_lossy(bytes).into_owned()))
            }
            _ => None,
        }
    }

    fn value(&mut self) -> Option<Value> {
        self.count += 1;
        if self.count > MAX_VALUES {
            return None;
        }
        let kind = self.bytes.u8()?;
        Some(match kind {
            0x00 => Value::Bool(self.bytes.u8()? != 0),
            0x01 => Value::Int(i32::from_be_bytes(self.bytes.take(4)?.try_into().ok()?)),
            0x02 => Value::Long(i64::from_be_bytes(self.bytes.take(8)?.try_into().ok()?)),
            0x03 => Value::Str(self.string()?),
            0x04 => Value::Double(f64::from_be_bytes(self.bytes.take(8)?.try_into().ok()?)),
            0x05 => Value::Short(i16::from_be_bytes(self.bytes.take(2)?.try_into().ok()?)),
            0x06 => Value::Float(f32::from_be_bytes(self.bytes.take(4)?.try_into().ok()?)),
            0x07 => Value::Byte(self.bytes.u8()? as i8),
            0x09 => Value::Char(self.bytes.u8()?),
            0xFE => {
                if self.depth >= MAX_DEPTH {
                    return None;
                }
                let name = self.string()??;
                self.depth += 1;
                let mut values = Vec::new();
                let closed = loop {
                    match self.bytes.peek() {
                        None => break false,
                        Some(0xFF) => {
                            self.bytes.take(1);
                            break true;
                        }
                        Some(_) => match self.value() {
                            Some(value) => values.push(value),
                            None => break false,
                        },
                    }
                };
                self.depth -= 1;
                if !closed {
                    return None;
                }
                Value::Object { name, values }
            }
            _ => return None,
        })
    }
}

pub fn parse(data: &[u8]) -> Option<Vec<Value>> {
    if data.get(..8)? != SIGNATURE {
        return None;
    }
    let mut reader = Reader {
        bytes: Cursor::at(data, 8),
        depth: 0,
        count: 0,
    };
    if reader.value()? != Value::Long(1) {
        return None;
    }
    let Value::Int(count) = reader.value()? else {
        return None;
    };
    let mut entries = Vec::new();
    for _ in 0..count.max(0) {
        entries.push(reader.value()?);
    }
    Some(entries)
}

fn entry<'a>(entries: &'a [Value], name: &str) -> Option<&'a [Value]> {
    entries.iter().find_map(|v| match v {
        Value::Object { name: n, values } if n == name => Some(values.as_slice()),
        _ => None,
    })
}

pub fn last_read(entries: &[Value]) -> Option<(String, Option<Timestamp>)> {
    let values = entry(entries, "lpr")?;
    match values {
        [Value::Str(Some(position)), ..] => Some((position.clone(), None)),
        [Value::Byte(_), Value::Str(Some(position)), rest @ ..] => {
            let time = match rest.first() {
                Some(Value::Long(t)) if *t >= 0 => Some(Timestamp(*t)),
                _ => None,
            };
            Some((position.clone(), time))
        }
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct KrdsAnnotation {
    pub kind: i32,
    pub start: String,
    pub end: String,
    pub created: Option<Timestamp>,
    pub modified: Option<Timestamp>,
    pub note: Option<String>,
    pub color: Option<HighlightColor>,
}

pub fn annotations(entries: &[Value]) -> Vec<KrdsAnnotation> {
    let Some(values) = entry(entries, "annotation.cache.object") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut rest = values.get(1..).unwrap_or_default();
    while let [
        Value::Int(kind),
        Value::Object { values: tree, .. },
        tail @ ..,
    ] = rest
    {
        rest = tail;
        let wanted = match kind {
            1 => "annotation.personal.highlight",
            2 => "annotation.personal.note",
            _ => continue,
        };
        for item in tree.get(1..).unwrap_or_default() {
            let Value::Object { name, values } = item else {
                continue;
            };
            if name != wanted {
                continue;
            }
            let (Some(Value::Str(Some(start))), Some(Value::Str(Some(end)))) =
                (values.first(), values.get(1))
            else {
                continue;
            };
            let time = |i: usize| match values.get(i) {
                Some(Value::Long(t)) if *t >= 0 => Some(Timestamp(*t)),
                _ => None,
            };
            let note = match (kind, values.get(5)) {
                (2, Some(Value::Str(text))) => Some(text.clone().unwrap_or_default()),
                _ => None,
            };
            let color = match (kind, values.get(5)) {
                (1, Some(Value::Str(Some(value)))) => color(value),
                _ => None,
            };
            out.push(KrdsAnnotation {
                kind: *kind,
                start: start.clone(),
                end: end.clone(),
                created: time(2),
                modified: time(3),
                note,
                color,
            });
        }
    }
    out
}

fn color(value: &str) -> Option<HighlightColor> {
    match value {
        "yellow" => Some(HighlightColor::Yellow),
        "pink" => Some(HighlightColor::Pink),
        "blue" => Some(HighlightColor::Blue),
        "green" => Some(HighlightColor::Green),
        _ => None,
    }
}

/// Firmware 5.17 can put more fields after the offset (`224199:224198:83:<Base64>`). A KFX position
/// is Base64, a colon, and a number.
pub fn byte_offset(position: &str) -> Option<u64> {
    let (first, more) = match position.split_once(':') {
        Some((first, _)) => (first, true),
        None => (position, false),
    };
    let digits: String = first.chars().take_while(|c| c.is_ascii_digit()).collect();
    if more && digits.len() != first.len() {
        return None;
    }
    digits.parse().ok()
}

fn all_with_checked(sdr: &Path, extensions: &[&str]) -> Result<Vec<PathBuf>, KindleError> {
    let entries = match ryn_device::files::read_folder(sdr) {
        Ok(entries) => entries,
        Err(e) => {
            crate::no_data::<()>(e).map_err(crate::read_error(sdr))?;
            return Ok(Vec::new());
        }
    };
    let mut found = Vec::new();
    for entry in entries {
        match entry {
            Ok(entry) => found.push(entry.path()),
            Err(e) => crate::listing_error(sdr, e)?,
        }
    }
    let mut files: Vec<PathBuf> = found
        .into_iter()
        .filter(|p| {
            p.extension().is_some_and(|e| {
                extensions.contains(&e.to_string_lossy().to_ascii_lowercase().as_str())
            })
        })
        .collect();
    files.sort();
    Ok(files)
}

/// macOS writes `._Dune.azw3r` beside `Dune.azw3r` on a FAT volume.
fn find(sdr: &Path, extensions: &[&str]) -> Result<Option<PathBuf>, KindleError> {
    let hidden = |path: &PathBuf| {
        path.file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with('.'))
    };
    Ok(all_with_checked(sdr, extensions)?
        .into_iter()
        .find(|path| !hidden(path)))
}

/// Call this before the book file goes: the format of a `.mobi` comes from its header.
/// If another book of the folder has the same format, the files can be its files too, so none go.
pub(crate) fn own_format_files(
    file: &Path,
    sdr: &Path,
    others: &[PathBuf],
) -> Result<Vec<PathBuf>, KindleError> {
    let regular = |path: &Path, folder: bool| {
        fs::symlink_metadata(path).is_ok_and(|m| if folder { m.is_dir() } else { m.is_file() })
    };
    let Some(format) = book_format(file)? else {
        return Ok(Vec::new());
    };
    if !regular(sdr, true) {
        return Ok(Vec::new());
    }
    for other in others {
        if book_format(other)? == Some(format) {
            return Ok(Vec::new());
        }
    }
    Ok(
        all_with_checked(sdr, &[FIRST_FILES[format], SECOND_FILES[format]])?
            .into_iter()
            .filter(|path| regular(path, false))
            .collect(),
    )
}

const FIRST_FILES: [&str; 3] = ["mbs", "azw3f", "yjf"];
const SECOND_FILES: [&str; 3] = ["mbp1", "azw3r", "yjr"];
const KF8: usize = 1;
const KFX: usize = 2;

/// A book without a MOBI header is KFX, also with the extension `.azw`.
fn book_format(file: &Path) -> Result<Option<usize>, KindleError> {
    let Some(extension) = file.extension() else {
        return Ok(None);
    };
    let extension = extension.to_string_lossy().to_ascii_lowercase();
    let mobi = || {
        header::read_header_checked(file)
            .map(|header| header.is_some())
            .map_err(crate::read_error(file))
    };
    Ok(match extension.as_str() {
        "kfx" | "azw8" | "yj" => Some(KFX),
        "azw3" | "mobi" | "azw" | "prc" if !mobi()? => Some(KFX),
        "azw3" => Some(KF8),
        "mobi" | "azw" | "prc" => Some(0),
        _ => None,
    })
}

/// The file of another format counts only in a folder that the book owns alone: the Kindle can open
/// a `.mobi` file as KF8.
fn files_of_the_book(
    file: &Path,
    sdr: &Beside,
    extensions: &[&str; 3],
) -> Result<Option<PathBuf>, KindleError> {
    let own = book_format(file)?.map(|i| extensions[i]);
    if let Some(own) = own
        && let Some(found) = find(&sdr.path, &[own])?
    {
        return Ok(Some(found));
    }
    if own.is_some() && sdr.owner != Owner::Book {
        return Ok(None);
    }
    find(&sdr.path, extensions)
}

pub fn sdr_folder(file: &Path) -> Option<PathBuf> {
    sdr_folder_in(file, &FatFolders::default()).map(|sdr| sdr.path)
}

fn sdr_folder_in(file: &Path, folders: &FatFolders) -> Option<Beside> {
    sdr_folder_checked_in(file, folders).ok().flatten()
}

pub(crate) fn sdr_folder_checked_in(
    file: &Path,
    folders: &FatFolders,
) -> Result<Option<Beside>, KindleError> {
    Ok(
        crate::beside_checked(file, "sdr", crate::Form::Short, folders)?
            .filter(|sdr| fs::symlink_metadata(&sdr.path).is_ok_and(|m| m.is_dir())),
    )
}

pub fn book_state(file: &Path, path: &str) -> Option<BookState> {
    book_state_checked(file, path).ok().flatten()
}

pub fn book_state_checked(file: &Path, path: &str) -> Result<Option<BookState>, KindleError> {
    book_state_in(file, path, &FatFolders::default())
}

pub(crate) fn book_state_in(
    file: &Path,
    path: &str,
    folders: &FatFolders,
) -> Result<Option<BookState>, KindleError> {
    let Some(mut state) = unplaced_book_state_in(file, path, folders)? else {
        return Ok(None);
    };
    crate::place_checked(file, &mut state.annotations)?;
    Ok(Some(state))
}

pub(crate) fn unplaced_book_state_in(
    file: &Path,
    path: &str,
    folders: &FatFolders,
) -> Result<Option<BookState>, KindleError> {
    let Some(sdr) = sdr_folder_checked_in(file, folders)? else {
        return Ok(None);
    };
    let first = files_of_the_book(file, &sdr, &FIRST_FILES)?;
    let second = files_of_the_book(file, &sdr, &SECOND_FILES)?;
    let header = header::read_header_checked(file).map_err(crate::read_error(file))?;
    // The offsets of these files count in the KF8 text, and Readwyn reads the MOBI 6 text.
    let of_other_text = |f: &Path| {
        header.as_ref().is_some_and(|header| header.combo)
            && f.extension().is_some_and(|extension| {
                [FIRST_FILES[KF8], SECOND_FILES[KF8]]
                    .iter()
                    .any(|kf8| extension.eq_ignore_ascii_case(kf8))
            })
    };
    let read = |f: &Option<PathBuf>| -> Result<(Vec<Value>, bool), KindleError> {
        let Some(f) = f else {
            return Ok((Vec::new(), false));
        };
        let bytes = crate::read_checked(f, crate::MAX_STATE_FILE)?;
        Ok(match bytes.and_then(|d| parse(&d)) {
            Some(entries) if of_other_text(f) => (Vec::new(), !annotations(&entries).is_empty()),
            Some(entries) => (entries, false),
            None => (Vec::new(), crate::is_regular_file(f)),
        })
    };
    let ((first_entries, _), (second_entries, unread)) = (read(&first)?, read(&second)?);
    // The highlights of a KFX book come from `My Clippings.txt`, not from this file.
    let unread_highlights = unread && book_format(file)? != Some(KFX);
    let lpr = last_read(&first_entries).or_else(|| last_read(&second_entries));
    let file_time = |f: &Option<PathBuf>| {
        let time = fs::metadata(f.as_ref()?).ok()?.modified().ok()?;
        let millis = time.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis();
        Some(Timestamp(millis as i64))
    };
    let uid = header.as_ref().and_then(|h| h.unique_id);
    let mut found: Vec<DeviceAnnotation> = Vec::new();
    let mut by_end: HashMap<u64, Vec<(u64, usize)>> = HashMap::new();
    let remember = |by_end: &mut HashMap<u64, Vec<(u64, usize)>>, start: u64, end: u64, index| {
        let list = by_end.entry(end).or_default();
        let least = list.last().map_or(start, |&(s, _)| s.min(start));
        list.push((least, index));
    };
    // A highlight of the same range as an earlier one has its ID.
    let mut ranges: HashSet<(u64, u64)> = HashSet::new();
    let list = annotations(&second_entries);
    for highlight in list.iter().filter(|a| a.kind == 1) {
        let (Some(start), Some(end)) = (byte_offset(&highlight.start), byte_offset(&highlight.end))
        else {
            continue;
        };
        if !ranges.insert((start, end)) {
            continue;
        }
        found.push(device_annotation(
            path,
            uid,
            start,
            Some(end),
            highlight,
            None,
        ));
        remember(&mut by_end, start, end, found.len() - 1);
    }
    for note in list.iter().filter(|a| a.kind == 2) {
        let (Some(start), Some(end)) = (byte_offset(&note.start), byte_offset(&note.end)) else {
            continue;
        };
        let text = note.note.clone().filter(|n| !n.trim().is_empty());
        let owner = by_end.get(&end).and_then(|entries| {
            let at = entries.partition_point(|&(least, _)| least > start);
            entries.get(at).map(|&(_, index)| index)
        });
        match owner {
            Some(index) => {
                let highlight = &mut found[index];
                highlight.note = text;
                highlight.kind = AnnotationKind::Note;
                highlight.modified = highlight.modified.max(note.modified);
            }
            None => {
                found.push(device_annotation(path, uid, start, Some(end), note, text));
                remember(&mut by_end, start, end, found.len() - 1);
            }
        }
    }
    let protected = header.is_some_and(|h| h.protected);
    Ok(Some(BookState {
        last_read: lpr.as_ref().and_then(|(p, _)| byte_offset(p)),
        at: lpr.and_then(|(_, t)| t).or_else(|| file_time(&first)),
        unread_highlights: unread_highlights || (protected && !found.is_empty()),
        annotations: found,
    }))
}

fn device_annotation(
    path: &str,
    uid: Option<u32>,
    start: u64,
    end: Option<u64>,
    found: &KrdsAnnotation,
    note: Option<String>,
) -> DeviceAnnotation {
    DeviceAnnotation {
        id: annotation_id(path, uid, start, end),
        book_path: path.to_owned(),
        on_card: false,
        kind: if note.is_some() {
            AnnotationKind::Note
        } else {
            AnnotationKind::Highlight
        },
        text: String::new(),
        note,
        chapter_title: None,
        chapter_index: None,
        chapter_progress: 0.0,
        position: match end {
            Some(end) => format!("{start}-{end}"),
            None => start.to_string(),
        },
        created: found.created,
        modified: found.modified,
        chapter_entry: None,
        start: None,
        end: None,
        color: found.color,
        points: None,
        headings: None,
    }
}

#[cfg(test)]
#[path = "krds_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "krds_values_and_notes_tests.rs"]
mod krds_values_and_notes_tests;

#[cfg(test)]
#[path = "krds_links_and_limits_tests.rs"]
mod krds_links_and_limits_tests;

#[cfg(test)]
#[path = "krds_colours_tests.rs"]
mod krds_colours_tests;

#[cfg(test)]
#[path = "krds_files_of_the_book_format_tests.rs"]
mod krds_files_of_the_book_format_tests;

#[cfg(test)]
#[path = "krds_files_of_a_removed_book_tests.rs"]
mod krds_files_of_a_removed_book_tests;

#[cfg(test)]
#[path = "krds_macos_companion_files_tests.rs"]
mod krds_macos_companion_files_tests;

#[cfg(test)]
#[path = "krds_state_of_the_kf8_part_tests.rs"]
mod krds_state_of_the_kf8_part_tests;
