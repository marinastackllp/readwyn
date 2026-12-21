//! The collections of a classic Kindle (firmware 2.5 to 4): `system/collections.json`.
//!
//! The file is a JSON object. Each key is a collection name and its language, `Name@en-US`.
//! Each value has `items`, a list of book IDs, and `lastAccess`, a time in milliseconds.
//! A book ID is `*` and the SHA-1 (lowercase hexadecimal) of the book's full path on the
//! Kindle (`/mnt/us/documents/...`), or `#` and the ASIN of the book and its content
//! type (`#B00ABC^EBOK`). Readwyn → Device writes the file as an experimental feature:
//! the Kindle loads it at its next restart from the Settings menu (`docs/devices/kindle.md`,
//! "Collections").
//!
//! Firmware 1.x to 2.3 has no such file and ignores it. A Kindle of firmware 5 and later
//! keeps its collections in its own database, `cc.db`, which also holds the percent read of
//! each book. USB mode does not show that database, so shelves as collections are not
//! available on such a Kindle ([`KindleDevice::unavailable`]).
//!
//! Device → Readwyn brings the collections as library shelves, as for a Kobo: a book
//! matches an item by its path or by its ASIN ([`read`]). Readwyn → Device writes each
//! shelf of a book on the Kindle as a collection of the same name: a collection whose name
//! (the key without the language) is the shelf name takes the book ([`edit`], [`item_in`],
//! [`book_item`]). The merge option of `docs/features.md` row 10 applies: merging keeps a
//! collection that only the Kindle has, and replacing takes the book out of it
//! ([`CollectionEdits`]). calibre writes its book UUID as the ASIN with the content type
//! `EBOK` (the four books of the owner's image have it), so such a book gets
//! `#<uuid>^EBOK`. No allowed source tells which form a classic Kindle gives such a book.
//!
//! How the collections stay: the allowed sources (`docs/clean-room/README.md`) are the user
//! guide of the calibre plugin "Kindle Collections" (the first post of its MobileRead
//! thread, <https://www.mobileread.com/forums/showthread.php?p=2894257>, and the older
//! thread <https://www.mobileread.com/forums/showthread.php?p=1362690>), the MobileRead
//! thread "Issue with Calibre 0.7.1 & Kindle 2.5.2"
//! (<https://www.mobileread.com/forums/showthread.php?p=1030269>), and the Kindle User's
//! Guide on the owner's image. The MobileRead wiki has no page about the file. They give
//! these facts:
//!
//! - After the plugin writes the collections, the user ejects and unplugs the Kindle, and
//!   then restarts it: Home, Menu, Settings, Menu again, Restart. This restart is not the
//!   same as the power switch. If the collections do not show, the user restarts again. A
//!   second option of the plugin restarts the Kindle when the cable comes out, but only on
//!   a Kindle with a screensaver or font hack. Readwyn does not use it.
//! - A calibre developer wrote that the Kindle writes the file again when it disconnects.
//!   Two users reported that a restart rebuilt the collections from an edited file in
//!   `system/`. One user reported that a file that was missing at the restart, with the
//!   wireless off, gave no collections, and that with the wireless on, the copy of the
//!   collections at Amazon replaced the file before the rebuild.
//! - Settings, Menu, Restart keeps the books, the clippings, and the other files.
//!   "Annotations Backup" backs up the annotations, the last page read, and the
//!   collections on Amazon's servers.
//!
//! The answer: the Kindle reads the file at a restart from the Settings menu. A written
//! file survives the end of USB mode until that restart: the plugin's step (eject, unplug,
//! restart) depends on it. No source tells why the Kindle does not write the file again at
//! that time. So the review tells the user to restart the Kindle from the Settings menu
//! after the sync ([`restart_title`], [`restart_steps`], [`restart_toast`]). If the
//! collections do not show after the restart, the backup of Amazon can have replaced them:
//! the user then turns the wireless off, syncs, and restarts again. No source gave more
//! than this, so no reader studied the plugin's source code. No check on a running classic
//! Kindle proves that the collections stay: the owner has none, and a disk image does not
//! run. So the feature is experimental, and each write first makes a backup of the old
//! file.

use ryn_text::text;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::Timestamp;
use ryn_device::Membership;
use ryn_device::journal::{FileChange, temp_of};
use serde_json::{Map, Value};
use sha1::{Digest, Sha1};

use crate::{Generation, KindleDevice, KindleError, header, io_error};

pub const FILE: &str = "system/collections.json";

/// The title of the notice of a review with collection changes: a classic Kindle loads
/// a written collections file only at its next restart from the Settings menu
/// (`docs/devices/kindle.md`, "Collections").
pub fn restart_title() -> &'static str {
    text!("kindle-restart-title")
}

/// The steps of the notice of a review with collection changes.
pub fn restart_steps() -> &'static str {
    text!("kindle-restart-steps")
}

/// The note of a review that leaves out a change of a collection of a form that Readwyn
/// does not change ([`fixed`]).
pub fn form_note() -> &'static str {
    text!("kindle-collection-form")
}

/// The sentence of the toast after a sync that wrote collections.
pub fn restart_toast() -> &'static str {
    text!("kindle-restart-toast")
}

/// The language of a new collection when the file names none.
const DEFAULT_LANGUAGE: &str = "en-US";

/// The ID of a book in the collections file: `*` and the SHA-1 of its full path.
pub fn path_item(path: &str) -> String {
    let digest = Sha1::digest(format!("/mnt/us/{}", ryn_device::nfc(path)).as_bytes());
    let hex = hex::encode(digest);
    format!("*{hex}")
}

/// The collections of the books in the file `json`. `books` gives each book path and its
/// ASIN, if it has one. `None` for a file that is not a collections file.
pub fn read(json: &[u8], books: &[(String, Option<String>)]) -> Option<Vec<Membership>> {
    let serde_json::Value::Object(collections) = serde_json::from_slice(json).ok()? else {
        return None;
    };
    let mut by_item: HashMap<String, &str> = HashMap::new();
    for (path, asin) in books {
        by_item.insert(path_item(path), path);
        if let Some(asin) = asin {
            by_item.insert(format!("#{asin}"), path);
        }
    }
    let mut out = Vec::new();
    for (key, value) in &collections {
        let name = key.rsplit_once('@').map_or(key.as_str(), |(name, _)| name);
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        let items = value.get("items").and_then(|i| i.as_array());
        for item in items.into_iter().flatten().filter_map(|i| i.as_str()) {
            // `#ASIN^TYPE`: the type does not take part in the match.
            let item = item.split('^').next().unwrap_or(item);
            if let Some(path) = by_item.get(item) {
                out.push(Membership {
                    collection: name.to_owned(),
                    content_id: (*path).to_owned(),
                });
            }
        }
    }
    out.sort_by(|a, b| (&a.collection, &a.content_id).cmp(&(&b.collection, &b.content_id)));
    out.dedup();
    Some(out)
}

/// The ID of a book in the collections file: `#ASIN^EBOK` for a book from the Kindle
/// store (an ASIN and the content type `EBOK`), else `*` and the SHA-1 of its full path.
/// A book that Readwyn sent has no ASIN.
pub fn book_item(path: &str, header: Option<&header::BookHeader>) -> String {
    match header {
        Some(header::BookHeader {
            asin: Some(asin),
            cde_type: Some(kind),
            ..
        }) if kind == "EBOK" => format!("#{asin}^EBOK"),
        _ => path_item(path),
    }
}

/// The ID of a book in the collections file `collections`: the form that the file
/// already gives the book, if it names it by one form only (the Kindle's own choice for
/// that book), else [`book_item`].
pub fn item_in(
    collections: &Map<String, Value>,
    path: &str,
    header: Option<&header::BookHeader>,
) -> String {
    // A set: a file of many items costs one look-up for each form, not a walk.
    let named: HashSet<&str> = collections
        .values()
        .filter_map(|c| c.get("items")?.as_array())
        .flatten()
        .filter_map(|i| i.as_str())
        .map(bare)
        .collect();
    let by_path = path_item(path);
    let by_asin = header
        .and_then(|h| h.asin.as_ref())
        .map(|a| format!("#{a}"));
    let has = |item: &str| named.contains(bare(item));
    match &by_asin {
        Some(asin) if has(asin) && !has(&by_path) => {
            let kind = header.and_then(|h| h.cde_type.as_deref()).unwrap_or("EBOK");
            format!("{asin}^{kind}")
        }
        _ if has(&by_path) => by_path,
        _ => book_item(path, header),
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CollectionEdits {
    /// The collection name, without the language, and the item of the book that goes in.
    pub adds: Vec<(String, String)>,
    /// The collection name and every item of the book that leaves it: the path item, and
    /// `#` and the ASIN for a book with an ASIN. The content type does not take part.
    pub removes: Vec<(String, Vec<String>)>,
}

/// The language of the Kindle: the language that most keys of the file name
/// (`Name@en-US`), else `en-US`. Of two languages with the same count, the first in
/// order of the keys wins. The count uses a map, so a file of many languages costs work
/// in the count of its keys (`docs/security.md`).
pub fn language(collections: &Map<String, Value>) -> String {
    // Each language: its count and the place of its first key.
    let mut counts: HashMap<&str, (usize, usize)> = HashMap::new();
    for (place, key) in collections.keys().enumerate() {
        if let Some((_, language)) = key.rsplit_once('@')
            && !language.trim().is_empty()
        {
            counts.entry(language).or_insert((0, place)).0 += 1;
        }
    }
    counts
        .into_iter()
        .max_by(|(_, (a, first_a)), (_, (b, first_b))| a.cmp(b).then(first_b.cmp(first_a)))
        .map_or(DEFAULT_LANGUAGE, |(language, _)| language)
        .to_owned()
}

/// The collection name of a key: the part before the last `@`, trimmed.
fn name_of(key: &str) -> &str {
    key.rsplit_once('@').map_or(key, |(name, _)| name).trim()
}

/// The item without its content type: `#B00ABC` for `#B00ABC^EBOK`.
fn bare(item: &str) -> &str {
    item.split('^').next().unwrap_or(item)
}

/// The text of the error of a collection that Readwyn does not change.
fn form() -> String {
    text!("kindle-collection-form").to_owned()
}

/// The items of a collection of the file, made if the collection has none.
fn items_of(entry: &mut Value) -> Result<&mut Vec<Value>, String> {
    let Value::Object(fields) = entry else {
        return Err(form());
    };
    match fields
        .entry("items")
        .or_insert_with(|| Value::Array(Vec::new()))
    {
        Value::Array(items) => Ok(items),
        _ => Err(form()),
    }
}

/// The names of the collections of the file `json` that Readwyn does not change: a
/// collection that is not an object, or whose `items` is not a list. A change of such a
/// collection leaves the sync with the note [`form_note`], and the other changes go on
/// (`docs/security.md`, "A connected Kobo or Kindle").
pub fn fixed(json: &[u8]) -> HashSet<String> {
    let Ok(Value::Object(collections)) = serde_json::from_slice(json) else {
        return HashSet::new();
    };
    collections
        .iter()
        .filter(|(_, value)| match value {
            Value::Object(fields) => fields.get("items").is_some_and(|i| !i.is_array()),
            _ => true,
        })
        .map(|(key, _)| name_of(key))
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The collections file `old` (none if the device has no file) with `edits`. A new
/// collection gets the language of the Kindle and `now_ms` as its `lastAccess`. Every
/// other key, item, and field stays. A collection that loses its last book stays, empty,
/// as on the Kindle. An error for a file that is not a collections file.
pub fn edit(old: Option<&[u8]>, edits: &CollectionEdits, now_ms: i64) -> Result<Vec<u8>, String> {
    let mut collections = match old {
        None => Map::new(),
        Some(bytes) => match serde_json::from_slice(bytes) {
            Ok(Value::Object(map)) => map,
            _ => {
                return Err(text!("kindle-collections-form").into());
            }
        },
    };
    let language = language(&collections);
    // The key of each name, the first key in order: a map, so a file of many collections
    // costs one look-up for each change (`docs/security.md`).
    let mut keys: HashMap<String, String> = HashMap::new();
    for key in collections.keys() {
        keys.entry(name_of(key).to_owned())
            .or_insert_with(|| key.clone());
    }
    for (name, item) in &edits.adds {
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        let key = match keys.get(name) {
            Some(key) => key.clone(),
            None => {
                let key = format!("{name}@{language}");
                let mut fields = Map::new();
                fields.insert("items".into(), Value::Array(Vec::new()));
                fields.insert("lastAccess".into(), Value::from(now_ms));
                collections.insert(key.clone(), Value::Object(fields));
                keys.insert(name.to_owned(), key.clone());
                key
            }
        };
        let items = items_of(collections.get_mut(&key).ok_or_else(form)?)?;
        if !items
            .iter()
            .any(|i| i.as_str().map(bare) == Some(bare(item)))
        {
            items.push(Value::String(item.clone()));
        }
    }
    for (name, gone) in &edits.removes {
        let Some(key) = keys.get(name.trim()) else {
            continue;
        };
        let items = items_of(collections.get_mut(key).ok_or_else(form)?)?;
        items.retain(|i| {
            i.as_str()
                .is_none_or(|i| !gone.iter().any(|g| bare(g) == bare(i)))
        });
    }
    serde_json::to_vec(&Value::Object(collections)).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CollectionWriteReport {
    pub backup: PathBuf,
    /// Books put in a collection and taken out of one.
    pub added: u32,
    pub removed: u32,
}

impl KindleDevice {
    /// Puts books into collections (`adds`) and takes them out (`removes`): a new
    /// `system/collections.json` after a backup of the old one, written to a temporary
    /// name and renamed, then read back. A membership names the book by its path, as
    /// [`KindleDevice::read_collections`] does. Only a classic Kindle takes collections.
    /// A sync writes the collections with the progress as one step
    /// ([`KindleDevice::write_sync`]).
    pub fn write_collections(
        &self,
        adds: &[Membership],
        removes: &[Membership],
        backup_root: &Path,
        now: Timestamp,
    ) -> Result<CollectionWriteReport, KindleError> {
        if self.generation != Generation::Classic {
            return Err(KindleError::Invalid(
                text!("kindle-collections-classic-only").into(),
            ));
        }
        let report = self.write_sync(&[], adds, removes, backup_root, now)?;
        Ok(CollectionWriteReport {
            backup: report.backup,
            added: report.added,
            removed: report.removed,
        })
    }

    /// The new `system/collections.json` with the books of `adds` in their collections and
    /// the books of `removes` out of them, for [`KindleDevice::write_sync`]. Only a classic
    /// Kindle takes collections.
    pub(crate) fn collections_change(
        &self,
        adds: &[Membership],
        removes: &[Membership],
        now: Timestamp,
    ) -> Result<FileChange, KindleError> {
        if self.generation != Generation::Classic {
            return Err(KindleError::Invalid(
                text!("kindle-collections-classic-only").into(),
            ));
        }
        // No part of the path may be a symbolic link: a link of `system` could lead the
        // write out of the device (`docs/security.md`).
        let file = ryn_device::files::device_file(&self.mount, FILE)?;
        // The old file is read as `read_collections` reads it: at most
        // `MAX_STATE_FILE` bytes of a regular file. A FIFO, a link to `/dev/zero`, or a
        // symbolic link on a crafted volume gives the error (`docs/security.md`).
        let old = match fs::symlink_metadata(&file) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(io_error(&file)(e)),
            Ok(_) => Some(
                crate::read_limited(&file, crate::MAX_STATE_FILE).ok_or_else(|| {
                    KindleError::Invalid(text!("kindle-collections-unreadable").into())
                })?,
            ),
        };
        // One finder for all the books of the write: each folder of the device is read
        // once, also for many books whose names are in another Unicode form or letter case
        // (`docs/security.md`).
        let mut finder = ryn_device::files::FileFinder::new();
        let mut header_of = |path: &str| -> Result<Option<header::BookHeader>, KindleError> {
            let book = self
                .file_of_checked_with(path, &mut finder)?
                .filter(|f| f.is_file())
                .ok_or_else(|| {
                    KindleError::Invalid(text!("kindle-collections-book-missing", path = path))
                })?;
            Ok(header::read_header(&book))
        };
        let known: Map<String, Value> = old
            .as_deref()
            .and_then(|b| serde_json::from_slice(b).ok())
            .unwrap_or_default();
        let mut edits = CollectionEdits::default();
        for member in adds {
            let header = header_of(&member.content_id)?;
            let item = item_in(&known, &member.content_id, header.as_ref());
            edits.adds.push((member.collection.clone(), item));
        }
        for member in removes {
            let mut items = vec![path_item(&member.content_id)];
            if let Some(asin) = header_of(&member.content_id)
                .ok()
                .flatten()
                .and_then(|h| h.asin)
            {
                items.push(format!("#{asin}"));
            }
            edits.removes.push((member.collection.clone(), items));
        }
        let new = edit(old.as_deref(), &edits, now.0).map_err(KindleError::Invalid)?;
        if old.is_none() {
            // A classic Kindle keeps `system/`; a volume without it gets it here.
            let folder = self.mount.join("system");
            fs::create_dir_all(&folder).map_err(io_error(&folder))?;
        }
        Ok(FileChange {
            path: FILE.to_owned(),
            temp: temp_of(FILE),
            old,
            new,
        })
    }

    /// Reads the collections back after a write: each book of `adds` is in its new
    /// collections, and each book of `removes` is out of them. A fault of the disk gives
    /// its error.
    pub(crate) fn check_collections(
        &self,
        adds: &[Membership],
        removes: &[Membership],
    ) -> Result<(), KindleError> {
        let file = self.mount.join(FILE);
        let json = ryn_device::files::read_device_file_checked(&file, crate::MAX_STATE_FILE)
            .map_err(io_error(&file))?;
        let found = match json {
            Some(json) => self.memberships(&json)?.unwrap_or_default(),
            None => Vec::new(),
        };
        let has = |m: &Membership| found.iter().any(|f| f == m);
        let added = adds.iter().all(|m| has(&clean(m)));
        let removed = removes.iter().all(|m| !has(&clean(m)));
        if !added || !removed {
            return Err(KindleError::Invalid(
                text!("kindle-collections-not-back").into(),
            ));
        }
        Ok(())
    }
}

/// A membership with the name as the file gives it back (trimmed).
fn clean(member: &Membership) -> Membership {
    Membership {
        collection: member.collection.trim().to_owned(),
        content_id: member.content_id.clone(),
    }
}

impl KindleDevice {
    /// The collections of the books on the device. `None` if the device keeps no
    /// collections file: then the sync carries no shelves.
    /// The file is read only if it is a regular file of at most
    /// [`crate::MAX_STATE_FILE`] bytes, and the books come from the walk that follows no
    /// symbolic link ([`crate::book_paths`]): a FIFO, a link to `/dev/zero`, or a link
    /// loop on a crafted volume cannot block or exhaust the read (`docs/security.md`).
    pub fn read_collections(&self) -> Option<Vec<Membership>> {
        self.read_collections_checked().ok().flatten()
    }

    /// As [`KindleDevice::read_collections`], but a fault of the disk at a read of the
    /// collections file or of a book is an error, not "no collections" (`docs/devices/kindle.md`,
    /// "A sync that stops").
    pub fn read_collections_checked(&self) -> Result<Option<Vec<Membership>>, KindleError> {
        let file = self.mount.join(FILE);
        let Some(json) = crate::read_checked(&file, crate::MAX_STATE_FILE)? else {
            return Ok(None);
        };
        self.memberships(&json)
    }

    /// The collections of the books on the device in the collections file `json`. `None`
    /// for a file that is not a collections file.
    fn memberships(&self, json: &[u8]) -> Result<Option<Vec<Membership>>, KindleError> {
        let mut books: Vec<(String, Option<String>)> = Vec::new();
        for path in crate::book_paths_checked(&self.mount)? {
            let book = self.mount.join(&path);
            let header = header::read_header_checked(&book).map_err(crate::io_error(&book))?;
            books.push((path, header.and_then(|h| h.asin)));
        }
        Ok(read(json, &books))
    }

    /// The names of the collections of the device file that Readwyn does not change
    /// ([`fixed`]). None without a file that reads.
    pub fn fixed_collections(&self) -> HashSet<String> {
        crate::read_limited(&self.mount.join(FILE), crate::MAX_STATE_FILE)
            .map(|json| fixed(&json))
            .unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "collections_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "collections_forms_maps_and_temp_links_tests.rs"]
mod collections_forms_maps_and_temp_links_tests;

#[cfg(test)]
#[path = "collections_many_books_in_another_unicode_form_tests.rs"]
mod collections_many_books_in_another_unicode_form_tests;
