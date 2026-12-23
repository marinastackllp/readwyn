use std::collections::HashSet;

use ryn_device::files::MAX_NAME_BYTES;

use crate::MtpError;
use crate::responder::{Entry, split};

pub(crate) trait Files {
    fn renames(&self) -> bool;
    fn list(&mut self, folder: &str) -> Result<Vec<Entry>, MtpError>;
    fn entry(&mut self, path: &str) -> Result<Option<Entry>, MtpError>;
    fn upload(&mut self, path: &str, bytes: &[u8], modified: Option<i64>) -> Result<(), MtpError>;
    fn rename(&mut self, path: &str, name: &str) -> Result<(), MtpError>;
    fn delete(&mut self, path: &str) -> Result<(), MtpError>;
    fn read(&mut self, path: &str, size: u64) -> Result<Vec<u8>, MtpError>;
}

fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

const OLD_SUFFIX: &str = ".ryn-old";
const NEW_SUFFIX: &str = ".ryn-new";
/// The number of digits of the hash in the name of that copy.
const HASH_DIGITS: std::ops::RangeInclusive<usize> = 6..=16;

#[derive(Debug, PartialEq, Eq)]
enum Part<'a> {
    Temporary,
    Old(&'a str),
    /// The copy of the new file ([`new_name`]), with the first hexadecimal digits
    /// ([`HASH_DIGITS`]) of the SHA-256 of its bytes: a copy whose bytes do not give them is
    /// a part of the file.
    New {
        name: &'a str,
        hash: &'a str,
    },
}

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

fn unique(text: &str) -> bool {
    text.split_once('-').is_some_and(|(pid, x)| {
        !pid.is_empty()
            && pid.chars().all(|c| c.is_ascii_digit())
            && !x.is_empty()
            && x.chars().all(|c| c.is_ascii_hexdigit())
    })
}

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

/// At each step the device holds the old file or the new file whole, so that [`recover`] can end a
/// write that stopped.
/// An MTP device does not rename a file to a name that the folder holds, so the old file leaves its
/// name first.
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

enum Refusal {
    Rename,
    Other(MtpError),
}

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
        if files.rename(&kept, name).is_ok() {
            let _ = files.delete(&temporary);
        }
        return Err(Refusal::Other(e));
    }
    let _ = files.delete(&kept);
    Ok(())
}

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
        // A device can delete the old file and answer too late or with a fault: then the copy is
        // the only whole file.
        if !e.ends_session() && matches!(files.entry(path), Ok(Some(_))) {
            let _ = files.delete(&copy);
        }
        return Err(e);
    }
    // If this upload fails, the copy stays: the next list puts it in place.
    files.upload(path, bytes, modified)?;
    let _ = files.delete(&copy);
    Ok(())
}

/// A write never runs during a list, so each file of a write is from a write that stopped.
/// A failed new list is a fault: the entries from before the steps leave out a file that a step put
/// back.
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
