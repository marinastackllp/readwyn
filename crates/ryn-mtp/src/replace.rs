//! The write of one file of an MTP device in steps, and the end of a write that stopped.
//! [`write`] puts the new file in place; [`recover`] finishes or rolls back a write that a
//! stop left, at the next list of its folder. The write-back of a mirror writes each file
//! in this way, so the files beside a book stay, and the mirror never shows a file of a
//! write.

use std::collections::HashSet;

use ryn_device::files::MAX_NAME_BYTES;

use crate::MtpError;
use crate::responder::{Entry, split};

/// The calls of a device that a write makes: the session of an MTP device
/// (`crate::responder`), or a device of the tests.
pub(crate) trait Files {
    /// True if the device gives an object a new name.
    fn renames(&self) -> bool;
    /// The entries of the folder `folder`, as the device lists them.
    fn list(&mut self, folder: &str) -> Result<Vec<Entry>, MtpError>;
    /// The entry at `path`. `None` if its folder holds no object of that name.
    fn entry(&mut self, path: &str) -> Result<Option<Entry>, MtpError>;
    /// Uploads `bytes` to a new file at `path`, and makes the folders of the path. A failed
    /// upload leaves no part of the file, unless the device left during the upload.
    fn upload(&mut self, path: &str, bytes: &[u8], modified: Option<i64>) -> Result<(), MtpError>;
    /// Gives the object at `path` the name `name` in the same folder.
    fn rename(&mut self, path: &str, name: &str) -> Result<(), MtpError>;
    /// Deletes the object at `path`.
    fn delete(&mut self, path: &str) -> Result<(), MtpError>;
    /// The whole file at `path`, of `size` bytes as its entry says.
    fn read(&mut self, path: &str, size: u64) -> Result<Vec<u8>, MtpError>;
}

/// `folder/name`, or `name` in the root.
fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// The suffix of the name of the old file of a write while the new file takes its place.
const OLD_SUFFIX: &str = ".ryn-old";
/// The suffix of the name of the whole copy of the new file of a write without a rename.
const NEW_SUFFIX: &str = ".ryn-new";
/// The number of digits of the hash in the name of that copy.
const HASH_DIGITS: std::ops::RangeInclusive<usize> = 6..=16;

/// A file of a write that stopped: its kind and the name of the file that the write
/// replaces.
#[derive(Debug, PartialEq, Eq)]
enum Part<'a> {
    /// The upload of the new file (`ryn_api::fs_temp::temporary_name`). It can be a part of
    /// the file.
    Temporary,
    /// The old file, whole, under a name of its own ([`kept_name`]).
    Old(&'a str),
    /// The copy of the new file ([`new_name`]), with the first hexadecimal digits
    /// ([`HASH_DIGITS`]) of the SHA-256 of its bytes: a copy whose bytes do not give them is
    /// a part of the file.
    New { name: &'a str, hash: &'a str },
}

/// The first 16 hexadecimal digits of the SHA-256 of `bytes`.
fn short_hash(bytes: &[u8]) -> String {
    ryn_hash::sha256_hex(bytes)[..16].to_owned()
}

/// `.<name>.<pid>-<x>`: the temporary name of `name` without its `.tmp`, for a name with
/// `rest` more bytes. [`recover`] needs the whole `name`, so a long one leaves room only for
/// the shortest `<pid>-<x>`.
fn unique_base(name: &str, rest: usize) -> String {
    let temporary = ryn_api::fs_temp::temporary_name(name);
    match temporary.strip_suffix(".tmp") {
        Some(base) if base.len() + rest <= MAX_NAME_BYTES => base.to_owned(),
        _ => format!(".{name}.0-0"),
    }
}

/// The name that keeps the old file of `name` during a write: `.<name>.<pid>-<x>.ryn-old`.
pub(crate) fn kept_name(name: &str) -> String {
    format!("{}{OLD_SUFFIX}", unique_base(name, OLD_SUFFIX.len()))
}

/// The name of the copy of the new file `bytes` of `name`:
/// `.<name>.<pid>-<x>.<hash>.ryn-new`. A long name leaves room only for the start of the hash.
pub(crate) fn new_name(name: &str, bytes: &[u8]) -> String {
    let rest = 1 + NEW_SUFFIX.len();
    let base = unique_base(name, rest + HASH_DIGITS.end());
    let room = MAX_NAME_BYTES.saturating_sub(base.len() + rest);
    let digits = room.clamp(*HASH_DIGITS.start(), *HASH_DIGITS.end());
    format!("{base}.{}{NEW_SUFFIX}", &short_hash(bytes)[..digits])
}

/// True if `text` is the `<pid>-<x>` of a temporary name.
fn unique(text: &str) -> bool {
    text.split_once('-').is_some_and(|(pid, x)| {
        !pid.is_empty()
            && pid.chars().all(|c| c.is_ascii_digit())
            && !x.is_empty()
            && x.chars().all(|c| c.is_ascii_hexdigit())
    })
}

/// The part of a write that the file `name` is, if it is one.
fn part(name: &str) -> Option<Part<'_>> {
    if ryn_api::fs_temp::temporary_process(name).is_some() {
        return Some(Part::Temporary);
    }
    let inner = name.strip_prefix('.')?;
    if let Some(rest) = inner.strip_suffix(OLD_SUFFIX) {
        let (original, last) = rest.rsplit_once('.')?;
        return (unique(last) && !original.is_empty()).then_some(Part::Old(original));
    }
    let rest = inner.strip_suffix(NEW_SUFFIX)?;
    let (rest, hash) = rest.rsplit_once('.')?;
    let (original, last) = rest.rsplit_once('.')?;
    let hex = HASH_DIGITS.contains(&hash.len()) && hash.chars().all(|c| c.is_ascii_hexdigit());
    (hex && unique(last) && !original.is_empty()).then_some(Part::New {
        name: original,
        hash,
    })
}

/// Writes `bytes` to `path` with the modification time `modified`. A file at the path is
/// replaced. At each step, the device holds the old file or the new file whole, under its
/// name or under a name of the write. A stop leaves the end to [`recover`].
///
/// - With a rename: the new file goes to a temporary name, the old file takes a name of its
///   own ([`kept_name`]), the new file takes its name, and then the old file goes. An MTP
///   device does not rename a file to a name that the folder holds (Android refuses it), so
///   the old file leaves the name first. A step that fails puts the old file back at once,
///   if the device still answers.
/// - Without a rename, or if the device refuses the first rename and still answers: a whole
///   copy of the new file goes up under a name with the hash of its bytes ([`new_name`]),
///   the old file goes, the new file goes up under its name, and then the copy goes. This
///   order needs the space of two new files on the device. If the delete of the old file
///   fails, the copy goes only if the device still answers and still lists the old file.
///
/// The old file goes only when the new file is whole on the device: under its name with a
/// rename, in the copy without one.
pub(crate) fn write(
    files: &mut dyn Files,
    path: &str,
    bytes: &[u8],
    modified: Option<i64>,
) -> Result<(), MtpError> {
    let old = match files.entry(path)? {
        Some(entry) if entry.folder => return Err(MtpError::Refused(path.to_owned())),
        found => found.is_some(),
    };
    if files.renames() {
        match by_rename(files, path, bytes, modified, old) {
            Ok(()) => return Ok(()),
            Err(Refusal::Other(e)) => return Err(e),
            Err(Refusal::Rename) => {}
        }
    }
    by_copy(files, path, bytes, modified, old)
}

/// Why [`by_rename`] did not write.
enum Refusal {
    /// The device refused the first rename and still answers: no file changed, and the
    /// write without a rename can go on.
    Rename,
    Other(MtpError),
}

/// The write with a rename ([`write`]).
fn by_rename(
    files: &mut dyn Files,
    path: &str,
    bytes: &[u8],
    modified: Option<i64>,
    old: bool,
) -> Result<(), Refusal> {
    let (folder, name) = split(path);
    let temporary = join(
        folder,
        &ryn_api::fs_temp::fitting_temporary_name(name.as_ref()),
    );
    files
        .upload(&temporary, bytes, modified)
        .map_err(Refusal::Other)?;
    // A refusal of the first rename by a device that answers changed no file yet.
    let refused = |files: &mut dyn Files, error: MtpError| {
        let _ = files.delete(&temporary);
        if error.ends_session() {
            Refusal::Other(error)
        } else {
            Refusal::Rename
        }
    };
    if !old {
        return files
            .rename(&temporary, name)
            .map_err(|e| refused(files, e));
    }
    let kept_name = kept_name(name);
    let kept = join(folder, &kept_name);
    if let Err(e) = files.rename(path, &kept_name) {
        return Err(refused(files, e));
    }
    if let Err(e) = files.rename(&temporary, name) {
        // The old file goes back. If the device does not answer, the next list puts it
        // back.
        if files.rename(&kept, name).is_ok() {
            let _ = files.delete(&temporary);
        }
        return Err(Refusal::Other(e));
    }
    // The new file is in place. If the delete fails, the next list deletes the old file.
    let _ = files.delete(&kept);
    Ok(())
}

/// The write without a rename ([`write`]).
fn by_copy(
    files: &mut dyn Files,
    path: &str,
    bytes: &[u8],
    modified: Option<i64>,
    old: bool,
) -> Result<(), MtpError> {
    let (folder, name) = split(path);
    let copy = join(folder, &new_name(name, bytes));
    files.upload(&copy, bytes, modified)?;
    if old && let Err(e) = files.delete(path) {
        // The copy goes only if the device still answers and still lists the old file. A
        // device can delete the old file and answer after the time limit, or with a fault:
        // then the copy is the only whole file, and the next list puts it in place.
        if !e.ends_session() && matches!(files.entry(path), Ok(Some(_))) {
            let _ = files.delete(&copy);
        }
        return Err(e);
    }
    // From here on, the copy holds the new file: if a step fails, the next list puts the
    // copy in place. Until Readwyn lists the folder again, the book is only in the hidden
    // copy: the device shows no file under its name. Readwyn does not repair this sooner.
    files.upload(path, bytes, modified)?;
    let _ = files.delete(&copy);
    Ok(())
}

/// The entries of `folder` (`entries`, as the device listed them) after the end of each
/// write that stopped in the folder, without the files of such a write. A write never runs
/// during a list (the responder is borrowed for one call at a time), so each such file is
/// the file of a write that stopped:
///
/// - A temporary file goes.
/// - An old file ([`kept_name`]) goes back to its name if no file has its name. Else it
///   goes: the new file took the name.
/// - A copy of a new file ([`new_name`]) whose bytes give its hash takes the place of the
///   file of its name, and then goes. A copy whose bytes do not give its hash is a part of
///   the file, and goes: the write stopped in its upload, before the old file went.
///
/// A step that fails leaves its file for the next list. The entries come from a new list
/// of the folder after the steps; if that list fails, its fault, never the entries from
/// before the steps: they leave out a file that a step put back under its name.
pub(crate) fn recover(
    files: &mut dyn Files,
    folder: &str,
    entries: Vec<Entry>,
) -> Result<Vec<Entry>, MtpError> {
    let is_part = |entry: &Entry| !entry.folder && part(&entry.name).is_some();
    if !entries.iter().any(is_part) {
        return Ok(entries);
    }
    let mut names: HashSet<String> = entries
        .iter()
        .filter(|e| !is_part(e))
        .map(|e| e.name.clone())
        .collect();
    let mut parts: Vec<&Entry> = entries.iter().filter(|e| is_part(e)).collect();
    // The temporary files first, then the old files, then the copies.
    parts.sort_by_key(|e| match part(&e.name) {
        Some(Part::Temporary) => 0,
        Some(Part::Old(_)) => 1,
        _ => 2,
    });
    for entry in parts {
        let path = join(folder, &entry.name);
        match part(&entry.name) {
            Some(Part::Old(name)) if !names.contains(name) => {
                if files.rename(&path, name).is_ok() {
                    names.insert(name.to_owned());
                }
            }
            Some(Part::New { name, hash }) => {
                if finish_copy(files, folder, entry, name, hash).is_ok() {
                    names.insert(name.to_owned());
                }
            }
            Some(_) => {
                let _ = files.delete(&path);
            }
            None => {}
        }
    }
    let listed = files.list(folder)?;
    Ok(listed.into_iter().filter(|e| !is_part(e)).collect())
}

/// Puts the copy `entry` of the new file of `name` in place, or deletes it if it is a part
/// of the file ([`recover`]).
fn finish_copy(
    files: &mut dyn Files,
    folder: &str,
    entry: &Entry,
    name: &str,
    hash: &str,
) -> Result<(), MtpError> {
    let copy = join(folder, &entry.name);
    let path = join(folder, name);
    let bytes = files.read(&copy, entry.size)?;
    if !short_hash(&bytes).starts_with(hash) {
        return files.delete(&copy);
    }
    match files.entry(&path)? {
        Some(now) if now.folder => return Err(MtpError::Refused(path)),
        Some(now) => {
            let same = now.size == bytes.len() as u64 && files.read(&path, now.size)? == bytes;
            if !same {
                files.delete(&path)?;
                files.upload(&path, &bytes, entry.modified)?;
            }
        }
        None => files.upload(&path, &bytes, entry.modified)?,
    }
    files.delete(&copy)
}

#[cfg(test)]
#[path = "replace_tests.rs"]
mod tests;
