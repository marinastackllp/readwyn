//! The collections of a classic Kindle (firmware 2.5 to 4). The Kindle loads the file only at a
//! restart from the Settings menu; the power switch is not that restart.
//! Firmware 5 and later keeps its collections in `cc.db`, which USB mode does not show.

use ryn_text::text;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::Timestamp;
use ryn_device::Membership;
use ryn_device::journal::{FileChange, temp_of};
use serde_json::{Map, Value};
use sha1::{Digest, Sha1};

use crate::{Generation, KindleDevice, KindleError, header, read_error, write_error};

pub const FILE: &str = "system/collections.json";

pub fn restart_title() -> &'static str {
    text!("kindle-restart-title")
}

pub fn restart_steps() -> &'static str {
    text!("kindle-restart-steps")
}

pub fn form_note() -> &'static str {
    text!("kindle-collection-form")
}

pub fn restart_toast() -> &'static str {
    text!("kindle-restart-toast")
}

const DEFAULT_LANGUAGE: &str = "en-US";

pub fn path_item(path: &str) -> String {
    let digest = Sha1::digest(format!("/mnt/us/{}", ryn_device::nfc(path)).as_bytes());
    let hex = hex::encode(digest);
    format!("*{hex}")
}

/// The most memory of the memberships of a Kindle: one ASIN item names each file with that ASIN, so
/// a small file can give any number of them. 60,000 books in 10 collections each take 80 MB.
const MAX_MEMBERSHIP_BYTES: usize = 256 * 1024 * 1024;

pub fn read(json: &[u8], books: &[(String, Option<String>)]) -> Option<Vec<Membership>> {
    let serde_json::Value::Object(collections) = serde_json::from_slice(json).ok()? else {
        return None;
    };
    let mut by_item: HashMap<String, Vec<&str>> = HashMap::new();
    for (path, asin) in books {
        by_item.entry(path_item(path)).or_default().push(path);
        if let Some(asin) = asin {
            by_item.entry(format!("#{asin}")).or_default().push(path);
        }
    }
    let mut out = Vec::new();
    let mut bytes = 0;
    for (key, value) in &collections {
        let name = key.rsplit_once('@').map_or(key.as_str(), |(name, _)| name);
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        let items = value.get("items").and_then(|i| i.as_array());
        let items: HashSet<&str> = items
            .into_iter()
            .flatten()
            .filter_map(|i| i.as_str())
            .map(bare)
            .collect();
        for item in items {
            for path in by_item.get(item).into_iter().flatten() {
                bytes += size_of::<Membership>() + name.len() + path.len();
                if bytes > MAX_MEMBERSHIP_BYTES {
                    return None;
                }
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

pub fn item_in(
    collections: &Map<String, Value>,
    path: &str,
    header: Option<&header::BookHeader>,
) -> String {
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
    pub adds: Vec<(String, String)>,
    pub removes: Vec<(String, Vec<String>)>,
}

pub fn language(collections: &Map<String, Value>) -> String {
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

fn name_of(key: &str) -> &str {
    key.rsplit_once('@').map_or(key, |(name, _)| name).trim()
}

fn bare(item: &str) -> &str {
    item.split('^').next().unwrap_or(item)
}

fn form() -> String {
    text!("kindle-collection-form").to_owned()
}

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

/// A collection that loses its last book stays, empty, as on the Kindle.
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
    let mut keys: HashMap<String, Vec<String>> = HashMap::new();
    for key in collections.keys() {
        keys.entry(name_of(key).to_owned())
            .or_default()
            .push(key.clone());
    }
    for (name, item) in &edits.adds {
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        let key = match keys.get(name).and_then(|keys| keys.first()) {
            Some(key) => key.clone(),
            None => {
                let key = format!("{name}@{language}");
                let mut fields = Map::new();
                fields.insert("items".into(), Value::Array(Vec::new()));
                fields.insert("lastAccess".into(), Value::from(now_ms));
                collections.insert(key.clone(), Value::Object(fields));
                keys.insert(name.to_owned(), vec![key.clone()]);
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
        for key in keys.get(name.trim()).into_iter().flatten() {
            let items = items_of(collections.get_mut(key).ok_or_else(form)?)?;
            items.retain(|i| {
                i.as_str()
                    .is_none_or(|i| !gone.iter().any(|g| bare(g) == bare(i)))
            });
        }
    }
    serde_json::to_vec(&Value::Object(collections)).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CollectionWriteReport {
    pub backup: PathBuf,
    pub added: u32,
    pub removed: u32,
}

impl KindleDevice {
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
        let file = ryn_device::files::device_file(&self.mount, FILE)?;
        let old = match fs::symlink_metadata(&file) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(read_error(&file)(e)),
            Ok(_) => Some(
                crate::read_limited(&file, crate::MAX_STATE_FILE).ok_or_else(|| {
                    KindleError::Invalid(text!("kindle-collections-unreadable").into())
                })?,
            ),
        };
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
            let folder = self.mount.join("system");
            fs::create_dir_all(&folder).map_err(write_error(&folder))?;
        }
        Ok(FileChange {
            path: FILE.to_owned(),
            temp: temp_of(FILE),
            old,
            new,
        })
    }

    pub(crate) fn check_collections(
        &self,
        adds: &[Membership],
        removes: &[Membership],
    ) -> Result<(), KindleError> {
        let file = self.mount.join(FILE);
        let json = ryn_device::files::read_device_file_checked(&file, crate::MAX_STATE_FILE)
            .map_err(read_error(&file))?;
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

fn clean(member: &Membership) -> Membership {
    Membership {
        collection: member.collection.trim().to_owned(),
        content_id: member.content_id.clone(),
    }
}

impl KindleDevice {
    pub fn read_collections(&self) -> Option<Vec<Membership>> {
        self.read_collections_checked().ok().flatten()
    }

    pub fn read_collections_checked(&self) -> Result<Option<Vec<Membership>>, KindleError> {
        let file = self.mount.join(FILE);
        let Some(json) = crate::read_checked(&file, crate::MAX_STATE_FILE)? else {
            return Ok(None);
        };
        self.memberships(&json)
    }

    fn memberships(&self, json: &[u8]) -> Result<Option<Vec<Membership>>, KindleError> {
        let mut books: Vec<(String, Option<String>)> = Vec::new();
        let mut finder = ryn_device::files::FileFinder::new();
        for path in crate::book_paths_checked(&self.mount)? {
            let header = self.header_with(&path, &mut finder)?;
            books.push((path, header.and_then(|h| h.asin)));
        }
        Ok(read(json, &books))
    }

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
