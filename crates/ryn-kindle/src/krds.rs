//! The KRDS files of Kindle firmware 5 and later, in the `.sdr` folder beside a book.
//! `docs/clean-room/kindle-krds.md` describes the format; `docs/devices/kindle.md` gives the rules
//! of Readwyn. Readwyn reads these files and never writes them.
//!
//! The first file (`.mbs`, `.azw3f`, `.yjf`) holds the last-read position (`lpr`). The
//! second file (`.mbp1`, `.azw3r`, `.yjr`) holds the annotations
//! (`annotation.cache.object`); if the first file has no `lpr`, Readwyn looks in the
//! second file. A position of a MOBI or KF8 book starts with a byte offset in the
//! uncompressed text of the book ([`byte_offset`]). A KFX position counts characters of a
//! book that Readwyn cannot read: its progress and its annotations are not read, and its
//! highlights come from `My Clippings.txt` ([`crate::clippings`]).
//!
//! - The specifications give no rule for the base name of a file inside the folder, so
//!   Readwyn finds the files by their extension, which follows the format of the book:
//!   `.mbs` and `.mbp1` for MOBI 7, `.azw3f` and `.azw3r` for KF8 (`.azw3`), `.yjf` and
//!   `.yjr` for KFX (a book without a MOBI header) (`FIRST_FILES`, `SECOND_FILES`).
//! - A file that does not start with the signature and the file version 1 gives nothing.
//!   The device itself renames such a file to `.bad_file`.
//! - A PDF book (`.pdt`, `.pds`) and a Topaz book (`.tas`, `.tal`) have positions of a form
//!   that the specifications do not give: Readwyn reads no progress and no annotations from
//!   them. If such a book has no MOBI header, its highlights come from `My Clippings.txt`.
//! - The Kindle writes the first file when a book opens, when the user goes back to Home,
//!   and when the Kindle goes to sleep in a book, not at each page turn. Endpaper (MIT,
//!   repository `ipkstef/Endpaper/docs/research/findings-bellatrix-5.17.1.md`) observed
//!   this on firmware 5.17.1. The time in `lpr` is the time of that write. If `lpr` has no
//!   time, Readwyn takes the modification time of the first file.
//!
//! The specification leaves open the full form of MOBI 7 positions and whether the Kindle
//! accepts a file that another program wrote. So progress, highlights, and notes do not
//! go to a Kindle of firmware 5 and later.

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
    /// A string; `None` for "no string".
    Str(Option<String>),
    Double(f64),
    Short(i16),
    Float(f32),
    Byte(i8),
    Char(u8),
    Object {
        name: String,
        values: Vec<Value>,
    },
}

/// The deepest nesting of objects that a KRDS file can have. A real file nests three
/// levels (`annotation.cache.object`, its interval tree, and an annotation). The reader
/// reads an object by recursion, so a limit keeps a crafted file from overflowing the
/// stack (`docs/security.md`).
const MAX_DEPTH: usize = 64;

/// The most values that Readwyn reads of one KRDS file. A value takes some 56 bytes in
/// memory, but a Bool takes two bytes of the file, so a file under
/// [`crate::MAX_STATE_FILE`] could take half a gigabyte. A real annotation has about ten
/// values, and a real file nests some hundred. A file with more values gives no state
/// (`docs/security.md`).
const MAX_VALUES: usize = 1_000_000;

struct Reader<'a> {
    bytes: Cursor<'a>,
    depth: usize,
    /// The values read so far, at most [`MAX_VALUES`].
    count: usize,
}

impl Reader<'_> {
    /// A string without its type byte: a presence byte, a length, and UTF-8.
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

    /// One value with its type byte. `None` at an unknown type or a short file.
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

/// The top-level entries of a KRDS file. `None` for a file that is not KRDS, or that is
/// damaged.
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

/// The last-read position (`lpr`): the position text and its time, if any.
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

/// An annotation of the second file.
#[derive(Debug, Clone, PartialEq)]
pub struct KrdsAnnotation {
    /// 1 highlight, 2 note.
    pub kind: i32,
    pub start: String,
    pub end: String,
    pub created: Option<Timestamp>,
    pub modified: Option<Timestamp>,
    pub note: Option<String>,
    /// The colour of a highlight (firmware 5.18.1 and later), if the library has it.
    pub color: Option<HighlightColor>,
}

/// The highlights and the notes of `annotation.cache.object`: only the annotation kinds 1
/// (highlight) and 2 (note). Bookmarks, clipped articles, and the handwritten, circle,
/// underline, asterisk, and pin kinds are skipped: the library has no such kind (the
/// private note `kindle-annotation-files.md` gives the kinds). A highlight has no text in
/// the file: the text comes from the book at its range (`place_checked` of the crate).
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

/// The library colour of the stored colour value of a highlight. Firmware 5.18.1 and later
/// can keep it in the KRDS annotation file, as a string value after the tags and flags of
/// the highlight: the lower-case English name. `yellow`, `pink`, `blue`, and `green` come
/// in as the library colour of the same name. The other values (for example `orange`,
/// `gray`, `purple`, or `default`) have no library colour, as a highlight without a value
/// (firmware before 5.18.1, a classic Kindle, a highlight from `My Clippings.txt`). A
/// highlight without a library colour comes in as yellow, and changes no colour of a
/// highlight that the library has (`ryn_device::DeviceAnnotation::color`). Readwyn → Device
/// sends no colour: Readwyn does not write KRDS files.
fn color(value: &str) -> Option<HighlightColor> {
    match value {
        "yellow" => Some(HighlightColor::Yellow),
        "pink" => Some(HighlightColor::Pink),
        "blue" => Some(HighlightColor::Blue),
        "green" => Some(HighlightColor::Green),
        _ => None,
    }
}

/// The byte offset of a MOBI or KF8 position: its first field, a decimal number. Firmware
/// 5.17 can put more fields after it, separated by colons (`224199:224198:83:<Base64>`).
/// A position with a colon whose first field has characters other than digits is a KFX
/// position (Base64, a colon, and a number): `None`. A position without a colon gives its
/// leading digits; without leading digits, or empty, `None`.
pub fn byte_offset(position: &str) -> Option<u64> {
    let (first, more) = match position.split_once(':') {
        Some((first, _)) => (first, true),
        None => (position, false),
    };
    let digits: String = first.chars().take_while(|c| c.is_ascii_digit()).collect();
    // A first field with other characters before a colon is the Base64 of a KFX position.
    if more && digits.len() != first.len() {
        return None;
    }
    digits.parse().ok()
}

/// The files of the folder `sdr` whose extension is one of `extensions` (lowercase), sorted.
/// A folder that the disk cannot read is an error ([`crate::no_data`]); a folder that is
/// not there has no files.
fn all_with_checked(sdr: &Path, extensions: &[&str]) -> Result<Vec<PathBuf>, KindleError> {
    let entries = match fs::read_dir(sdr) {
        Ok(entries) => entries,
        Err(e) => {
            crate::no_data::<()>(e).map_err(crate::io_error(sdr))?;
            return Ok(Vec::new());
        }
    };
    let mut found = Vec::new();
    for entry in entries {
        match entry {
            Ok(entry) => found.push(entry.path()),
            Err(e) => {
                crate::no_data::<()>(e).map_err(crate::io_error(sdr))?;
            }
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

/// The first file of the `.sdr` folder `sdr` with one of `extensions`, by name. A name that
/// starts with a dot does not count, as in [`crate::walk`]: macOS writes `._Dune.azw3r`
/// beside `Dune.azw3r` on a FAT volume. A folder that the disk cannot read is an error
/// ([`crate::no_data`]).
fn find(sdr: &Path, extensions: &[&str]) -> Result<Option<PathBuf>, KindleError> {
    let hidden = |path: &PathBuf| {
        path.file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with('.'))
    };
    Ok(all_with_checked(sdr, extensions)?
        .into_iter()
        .find(|path| !hidden(path)))
}

/// The KRDS files of the own format of the book `file` in the `.sdr` folder `sdr` that it
/// shares with the book files `others`: both extensions of its format ([`FIRST_FILES`],
/// [`SECOND_FILES`]). The format of a `.mobi` comes from its header, so this reads the
/// book files: call it before the book file goes. Two books of one base name share the
/// folder, and once one of them goes, the other reads a file of another format
/// ([`files_of_the_book`]): the removal of a book takes these files with it. If another
/// book of the folder has the same format (`Dune.mobi` and `Dune.azw`, both MOBI 7), the
/// files can be its files too, so none go (`docs/devices/kindle.md`, "The files beside a book").
/// Only regular files count, in a real folder: a symbolic link on the device can point at
/// any folder of the Mac (`docs/security.md`). A book file or a folder that does not read
/// is the error: the format of a book that does not read is not known, so the removal
/// stops before it deletes a file (`docs/devices/kindle.md`, "A sync that stops").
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

/// The extensions of the first KRDS file of a book (page-turn data) and of the second
/// (annotations), for each book format: MOBI 7, KF8, and KFX
/// (`docs/clean-room/kindle-krds.md`, "Which extension belongs to which book format").
const FIRST_FILES: [&str; 3] = ["mbs", "azw3f", "yjf"];
const SECOND_FILES: [&str; 3] = ["mbp1", "azw3r", "yjr"];
/// The place of KFX in [`FIRST_FILES`] and [`SECOND_FILES`].
const KFX: usize = 2;

/// The place of the format of the book `file` in [`FIRST_FILES`] and [`SECOND_FILES`]: a
/// book without a MOBI header is KFX (also a KFX book with the extension `.azw`), an
/// `.azw3` book is KF8, and another MOBI book is MOBI 7. `None` for another format. A
/// fault of the disk at the read of the header is the error, not a book without a MOBI
/// header ([`crate::no_data`]).
fn book_format(file: &Path) -> Result<Option<usize>, KindleError> {
    let Some(extension) = file.extension() else {
        return Ok(None);
    };
    let extension = extension.to_string_lossy().to_ascii_lowercase();
    let mobi = || {
        header::read_header_checked(file)
            .map(|header| header.is_some())
            .map_err(crate::io_error(file))
    };
    Ok(match extension.as_str() {
        "kfx" | "azw8" | "yj" => Some(KFX),
        "azw3" | "mobi" | "azw" | "prc" if !mobi()? => Some(KFX),
        "azw3" => Some(1),
        "mobi" | "azw" | "prc" => Some(0),
        _ => None,
    })
}

/// The KRDS file of the book `file` in its `.sdr` folder `sdr`, one of `extensions` (in
/// the order of [`FIRST_FILES`]). The file of the book's own format comes first. Two books
/// of one base name (`Dune.mobi` and `Dune.azw3`) share the folder, so the file of another
/// format counts only in a folder that the book owns alone: a `.mobi` file that the Kindle
/// opens as KF8 (`docs/devices/kindle.md`, "The files beside a book"). A folder that the
/// disk cannot read is an error ([`find`]).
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

/// The `.sdr` folder of a book: `Dune.sdr` beside `Dune.mobi`, as the FAT volume finds it
/// (`crate::beside_checked`): also `Dune.SDR`, but not the folder of another book of the base name
/// of `file` in another Unicode form (`docs/devices/kindle.md`, "The files beside a book"). A
/// symbolic link is no folder: a link on a crafted volume can lead out of the device
/// (`docs/security.md`).
pub fn sdr_folder(file: &Path) -> Option<PathBuf> {
    sdr_folder_in(file, &FatFolders::default()).map(|sdr| sdr.path)
}

/// [`sdr_folder`], with the folders that `folders` has read, and with its owner: the book
/// alone, or the book and another book file of the folder.
fn sdr_folder_in(file: &Path, folders: &FatFolders) -> Option<Beside> {
    sdr_folder_checked_in(file, folders).ok().flatten()
}

/// [`sdr_folder_in`], and the fault of the folder of the book if it does not read: a
/// checked read of the state never takes such a folder as one without the `.sdr` folder.
fn sdr_folder_checked_in(file: &Path, folders: &FatFolders) -> Result<Option<Beside>, KindleError> {
    Ok(
        crate::beside_checked(file, "sdr", crate::Form::Short, folders)?
            .filter(|sdr| fs::symlink_metadata(&sdr.path).is_ok_and(|m| m.is_dir())),
    )
}

/// The reading state of the book `file` (`path` relative to the mount) from its `.sdr`
/// folder. `None` without the folder, and for a file that the disk cannot read:
/// [`book_state_checked`] tells it apart.
pub fn book_state(file: &Path, path: &str) -> Option<BookState> {
    book_state_checked(file, path).ok().flatten()
}

/// As [`book_state`], but a fault of the disk at a read of a file of the `.sdr` folder or
/// of the book is an error, not "no state" (`docs/devices/kindle.md`, "A sync that stops").
pub fn book_state_checked(file: &Path, path: &str) -> Result<Option<BookState>, KindleError> {
    book_state_in(file, path, &FatFolders::default())
}

/// [`book_state_checked`], with the folders that `folders` has read: a read of every book
/// reads each folder once.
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

/// [`book_state_in`] without the text of the book: the annotations have their byte offsets
/// and no text, and none goes for a text that the book does not give.
///
/// A note is its own annotation. It belongs to the first annotation that ends where it
/// ends and starts at or before its start: a highlight or a note that stands alone. A later
/// note that fits replaces the note text of that annotation. If no annotation fits, the
/// note stands alone and gets the text of its range.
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
    // The entries of the file, and true if the file is there and does not read.
    let read = |f: &Option<PathBuf>| -> Result<(Vec<Value>, bool), KindleError> {
        let Some(f) = f else {
            return Ok((Vec::new(), false));
        };
        let bytes = crate::read_checked(f, crate::MAX_STATE_FILE)?;
        Ok(match bytes.and_then(|d| parse(&d)) {
            Some(entries) => (entries, false),
            None => (Vec::new(), crate::is_regular_file(f)),
        })
    };
    let ((first_entries, _), (second_entries, damaged)) = (read(&first)?, read(&second)?);
    // The positions of a KFX book are no byte offsets: its highlights come from
    // `My Clippings.txt`, not from this file.
    let unread_highlights = damaged && book_format(file)? != Some(KFX);
    let lpr = last_read(&first_entries).or_else(|| last_read(&second_entries));
    let file_time = |f: &Option<PathBuf>| {
        let time = fs::metadata(f.as_ref()?).ok()?.modified().ok()?;
        let millis = time.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis();
        Some(Timestamp(millis as i64))
    };
    let uid = header::read_header_checked(file)
        .map_err(crate::io_error(file))?
        .and_then(|h| h.unique_id);
    let mut found: Vec<DeviceAnnotation> = Vec::new();
    // The annotations of `found` by their end, in the order of `found`: for each, the
    // least start up to it and its index. A note finds its highlight without a walk over
    // every annotation, so a file of many annotations costs no quadratic work.
    let mut by_end: HashMap<u64, Vec<(u64, usize)>> = HashMap::new();
    let remember = |by_end: &mut HashMap<u64, Vec<(u64, usize)>>, start: u64, end: u64, index| {
        let list = by_end.entry(end).or_default();
        let least = list.last().map_or(start, |&(s, _)| s.min(start));
        list.push((least, index));
    };
    // The ranges of the highlights so far: a highlight of the same range as an earlier one
    // has its ID, so it is the same highlight.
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
        // A note belongs to the first annotation that ends where it ends and starts at or
        // before its start: the first entry whose least start is at most the start.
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
    Ok(Some(BookState {
        last_read: lpr.as_ref().and_then(|(p, _)| byte_offset(p)),
        at: lpr.and_then(|(_, t)| t).or_else(|| file_time(&first)),
        annotations: found,
        unread_highlights,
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
