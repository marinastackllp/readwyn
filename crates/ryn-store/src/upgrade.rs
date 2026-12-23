//! The upgrade of a library of an early test build (before 2026-12-18) to the record formats
//! of today. The testers of these builds keep their libraries with it. When no tester has an
//! early library, this module, `ryn_host::settings_upgrade`, and their two calls in `ryn-core`
//! can go.
//!
//! The log of such a library has the version `v` of today, but some values have another form,
//! and one of them reads as another value without an error:
//!
//! | Record | Early | Today |
//! |---|---|---|
//! | `rating_set`, `read_set`, `service_base_set` | `rating` in half stars, 7.5 for a quarter | quarter stars |
//! | `cover_set`, `spine_set` | `book_file` | `book-file` |
//! | `sync_applied` | `FromDevice` | `from-device` |
//! | `smart_shelf_set` | `last_read`, `is_not`, a rating rule in half stars | `last-read`, `is-not`, quarter stars |
//! | `conversion_failed`, `conversion_added` | a text | a code (`ryn_api::conversion`) |
//!
//! [`upgrade`] runs before the store opens a library. It copies the library to a backup folder
//! first, and it always converts from that copy: a process that stops in the middle leaves the
//! mark [`RUNNING`] in the copy, and the next open converts the same bytes again. So no rating
//! is converted twice. Two libraries can have a backup of one name ("Novels 2" is a library, or
//! the second backup of "Novels"): only the library that a backup names goes on from it. The
//! cache goes at the end: a library without an early cache and without an early value is a
//! library of today.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ryn_api::{LibraryId, Timestamp};
use serde_json::{Value, json};

use crate::StoreError;
use crate::blob::sync_dir;
use crate::cache;
use crate::log;

/// The first cache schema of a build that wrote the formats of today.
const FIRST_SCHEMA_OF_TODAY: i64 = 39;

/// 2026-12-18 01:35 UTC: the first build that wrote the formats of today. Every library with an
/// older record began in an early build.
const FORMATS_OF_TODAY: Timestamp = Timestamp(1_797_557_734_000);

/// The mark in a backup whose library is not converted to its end yet.
const RUNNING: &str = "upgrade-running";

/// Which builds wrote a record, if its values tell it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Build {
    Early,
    Today,
}

/// Reads the ID in the identity file of a library folder or of its backup (`library_id` of
/// `ryn-host`). Two folders with the same answer are of one library.
type ReadId<'a> = &'a dyn Fn(&Path) -> io::Result<Option<LibraryId>>;

/// Converts the library in `data_dir` if an early test build wrote it. The whole library goes
/// to a new folder in `backups` first; `read_id` tells which backups are of this library. Gives
/// that folder, or `None` for a library that needs no upgrade: then no file changes. After an
/// error, the library is not whole: the caller does not open it, and the next call goes on.
pub fn upgrade(
    data_dir: &Path,
    cache_path: &Path,
    backups: &Path,
    read_id: ReadId,
) -> Result<Option<PathBuf>, StoreError> {
    let (made, mut backup) = backup_folders(data_dir, backups);
    let (running, ended): (Vec<_>, Vec<_>) =
        made.into_iter().partition(|b| b.join(RUNNING).exists());
    if let Some(running) = backup_of(data_dir, running, read_id)? {
        backup = running;
    } else {
        // A backup without the mark: the upgrade of this library ended before.
        let upgraded = || Ok(backup_of(data_dir, ended, read_id)?.is_some());
        if !is_early(data_dir, cache_path, upgraded)? {
            return Ok(None);
        }
        // The new segments of a compaction that stopped take their names first.
        crate::store::finish_compaction(&data_dir.join("log"))?;
        back_up(data_dir, &backup)?;
    }
    let log_root = data_dir.join("log");
    for segment in log::list_segments(&backup.join("log"))? {
        let bytes = fs::read(&segment).map_err(|e| StoreError::io(&segment, e))?;
        if let (Some(name), Some(converted)) = (segment.file_name(), convert_segment(&bytes)) {
            let path = log_root.join(name);
            ryn_api::fs_temp::replace(&path, &converted).map_err(|e| StoreError::io(&path, e))?;
        }
    }
    // The early cache tells the next open that the library is early: it goes before the mark.
    cache::remove_cache_files(cache_path)?;
    let mark = backup.join(RUNNING);
    ryn_api::fs_temp::remove(&mark).map_err(|e| StoreError::io(&mark, e))?;
    Ok(Some(backup))
}

/// The backups with a name that the folder `data_dir` gives, also those of other libraries,
/// and the folder of a new backup. A folder that is there is never written again.
fn backup_folders(data_dir: &Path, backups: &Path) -> (Vec<PathBuf>, PathBuf) {
    let name = data_dir
        .file_name()
        .map_or_else(|| "library".into(), |n| n.to_string_lossy());
    let mut made = Vec::new();
    let mut folder = backups.join(&*name);
    while folder.exists() {
        made.push(folder);
        folder = backups.join(format!("{name} {}", made.len() + 1));
    }
    (made, folder)
}

/// The first of `backups` that is a copy of the library in `data_dir`. An identity file that
/// does not read is an error: the library of that backup is not known.
fn backup_of(
    data_dir: &Path,
    backups: Vec<PathBuf>,
    read_id: ReadId,
) -> Result<Option<PathBuf>, StoreError> {
    let id = |folder: &Path| read_id(folder).map_err(|e| StoreError::io(folder, e));
    for backup in backups {
        if id(&backup)? == id(data_dir)? {
            return Ok(Some(backup));
        }
    }
    Ok(None)
}

/// Copies `data_dir` to the new folder `backup`, with the mark of an upgrade that runs. The
/// folder gets its name when the copy is whole.
fn back_up(data_dir: &Path, backup: &Path) -> Result<(), StoreError> {
    let backups = backup.parent().unwrap_or(backup);
    ryn_api::fs_temp::make_folders(backups, 1).map_err(|e| StoreError::io(backups, e))?;
    ryn_api::fs_temp::sweep_folders(backups);
    let name = backup.file_name().unwrap_or_default().to_string_lossy();
    let staged = backups.join(ryn_api::fs_temp::temporary_name(&name));
    let made = copy_folder(data_dir, &staged)
        .and_then(|()| {
            let mark = staged.join(RUNNING);
            ryn_api::fs_temp::replace(&mark, b"").map_err(|e| StoreError::io(&mark, e))
        })
        .and_then(|()| fs::rename(&staged, backup).map_err(|e| StoreError::io(backup, e)))
        .and_then(|()| sync_dir(backups));
    if made.is_err() {
        let _ = fs::remove_dir_all(&staged);
    }
    made
}

/// Copies the files and the folders of `from` to the new folder `to`. A link, a pipe, or a
/// device file is no part of a library: it stays out. On APFS, the copy of a file is a clone,
/// so the backup of a large library takes no space.
fn copy_folder(from: &Path, to: &Path) -> Result<(), StoreError> {
    fs::create_dir(to).map_err(|e| StoreError::io(to, e))?;
    for entry in fs::read_dir(from).map_err(|e| StoreError::io(from, e))? {
        let entry = entry.map_err(|e| StoreError::io(from, e))?;
        let (path, copy) = (entry.path(), to.join(entry.file_name()));
        let kind = entry.file_type().map_err(|e| StoreError::io(&path, e))?;
        if kind.is_dir() {
            copy_folder(&path, &copy)?;
        } else if kind.is_file() {
            fs::copy(&path, &copy).map_err(|e| StoreError::io(&path, e))?;
            // The conversion replaces the segments: their copies must be on the disk, and also
            // the identity file, which tells the library of the backup.
            if path
                .extension()
                .is_some_and(|ext| ext == "jsonl" || ext == "json")
            {
                sync_file(&copy).map_err(|e| StoreError::io(&copy, e))?;
            }
        }
    }
    sync_dir(to)
}

fn sync_file(path: &Path) -> io::Result<()> {
    // Windows syncs only a file that is open for a write.
    fs::OpenOptions::new().write(true).open(path)?.sync_all()
}

/// Whether an early test build wrote the library last. The schema of its cache tells it. The
/// system can delete the cache: then the values of the log tell it. An import from calibre can
/// have no such value, only ratings that read in both units: then the first date of the log
/// tells it, if the library was not `upgraded` before.
fn is_early(
    data_dir: &Path,
    cache_path: &Path,
    upgraded: impl FnOnce() -> Result<bool, StoreError>,
) -> Result<bool, StoreError> {
    if let Some(schema) = cache::schema_of(cache_path)? {
        return Ok(schema < FIRST_SCHEMA_OF_TODAY);
    }
    let mut early = false;
    let mut first: Option<Timestamp> = None;
    for segment in log::list_segments(&data_dir.join("log"))? {
        let bytes = fs::read(&segment).map_err(|e| StoreError::io(&segment, e))?;
        for (ts, event) in lines(&bytes).filter_map(log::unsealed_event) {
            first = Some(first.map_or(ts, |first| first.min(ts)));
            match build_of(&event) {
                Some(Build::Early) => early = true,
                Some(Build::Today) => return Ok(false),
                None => {}
            }
        }
    }
    Ok(early || (first.is_some_and(|first| first < FORMATS_OF_TODAY) && !upgraded()?))
}

/// The lines of a segment that are text, each with its line break.
fn lines(bytes: &[u8]) -> impl Iterator<Item = &str> {
    bytes
        .split_inclusive(|b| *b == b'\n')
        .filter_map(|line| std::str::from_utf8(line).ok())
}

/// The build that wrote `event`, if one of its values has only one of the two forms.
fn build_of(event: &Value) -> Option<Build> {
    let early = |is_early: bool| Some(if is_early { Build::Early } else { Build::Today });
    match event["type"].as_str()? {
        "cover_set" | "spine_set" => match event["origin"].as_str()? {
            "book_file" => early(true),
            "book-file" => early(false),
            _ => None,
        },
        "sync_applied" => early(!event["direction"].as_str()?.contains('-')),
        "conversion_failed" => early(event["reason"].is_string()),
        "conversion_added" => early(event["notes"].get(0)?.is_string()),
        "rating_set" | "read_set" | "service_base_set" => match event["rating"].as_f64()? {
            rating if rating.fract() != 0.0 => early(true),
            rating if rating > 10.0 => early(false),
            _ => None,
        },
        _ => None,
    }
}

/// The segment `bytes` with its early records in the formats of today, or `None` if it has no
/// early record. Each other line stays byte for byte.
fn convert_segment(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut changed = false;
    for line in bytes.split_inclusive(|b| *b == b'\n') {
        match std::str::from_utf8(line).ok().and_then(convert_line) {
            Some(converted) => {
                changed = true;
                out.extend_from_slice(converted.as_bytes());
            }
            None => out.extend_from_slice(line),
        }
    }
    changed.then_some(out)
}

/// The line of an early record in the format of today, with its number, time, and person.
/// `None` for a line that stays as it is.
fn convert_line(line: &str) -> Option<String> {
    let (_, mut event) = log::unsealed_event(line)?;
    if !convert_event(&mut event) {
        return None;
    }
    log::with_event(line, &event)
}

/// Converts the values of `event`. `false` if nothing changed.
fn convert_event(event: &mut Value) -> bool {
    let Some(kind) = event["type"].as_str().map(str::to_owned) else {
        return false;
    };
    match kind.as_str() {
        "rating_set" | "read_set" | "service_base_set" => change(event, "rating", quarters),
        "cover_set" | "spine_set" => change(event, "origin", |origin| {
            (origin == "book_file").then(|| json!("book-file"))
        }),
        "sync_applied" => change(event, "direction", |direction| {
            match direction.as_str()? {
                "FromDevice" => Some(json!("from-device")),
                "ToDevice" => Some(json!("to-device")),
                _ => None,
            }
        }),
        "conversion_failed" => change(event, "reason", |reason| Some(failure(reason.as_str()?))),
        "conversion_added" => change(event, "notes", |notes| {
            let notes = notes.as_array()?;
            notes.iter().any(Value::is_string).then(|| {
                let code = |note: &Value| note.as_str().map_or_else(|| note.clone(), self::note);
                notes.iter().map(code).collect()
            })
        }),
        "smart_shelf_set" => event
            .pointer_mut("/rules/rules")
            .and_then(Value::as_array_mut)
            .is_some_and(|rules| rules.iter_mut().fold(false, |any, r| convert_rule(r) | any)),
        _ => false,
    }
}

/// Sets the value of `key` in `object` to what `convert` gives. `false` if the key is missing
/// or its value stays.
fn change(object: &mut Value, key: &str, convert: impl FnOnce(&Value) -> Option<Value>) -> bool {
    let Some(value) = object.get_mut(key) else {
        return false;
    };
    match convert(value) {
        Some(new) => {
            *value = new;
            true
        }
        None => false,
    }
}

/// A rating of half stars in quarter stars: 7 gives 14, and 7.5 gives 15.
fn quarters(half_stars: &Value) -> Option<Value> {
    let quarters = half_stars.as_f64()? * 2.0;
    (quarters.fract() == 0.0 && (1.0..=20.0).contains(&quarters)).then(|| json!(quarters as u8))
}

/// Converts one rule of a smart shelf: the names of its field and its condition, and the
/// value of a rating rule, which is a text.
fn convert_rule(rule: &mut Value) -> bool {
    let kebab = |name: &Value| {
        let name = name.as_str()?;
        name.contains('_').then(|| json!(name.replace('_', "-")))
    };
    let mut changed = change(rule, "field", kebab) | change(rule, "condition", kebab);
    if rule["field"] == "rating" {
        changed |= change(rule, "value", |value| {
            let half_stars: u8 = value.as_str()?.trim().parse().ok()?;
            Some(json!(quarters(&json!(half_stars))?.to_string()))
        });
    }
    changed
}

/// The code of the text of a conversion that failed. The texts are the English texts of the
/// early builds: a text in another language gives `other`.
// Not UI text: the stored texts of an early record, which the upgrade only compares.
fn failure(text: &str) -> Value {
    let code = if text.starts_with("corrupt file:") || text.starts_with("I/O error:") {
        "damaged"
    } else if text == "the file has DRM" {
        "drm"
    } else if text.starts_with("unsupported:") {
        "unsupported"
    } else if text == "the converter failed on this file" {
        "converter-failed"
    } else if text.starts_with("the file does not read") {
        "file-does-not-read"
    } else {
        "other"
    };
    json!({ "code": code })
}

/// The code of the text of a note of a conversion in part, with its values.
// Not UI text: the stored texts of an early record, which the upgrade only compares.
fn note(text: &str) -> Value {
    let number = |before: &str, after: &str| -> Option<u32> {
        let rest = &text[text.find(before)? + before.len()..];
        rest[..rest.find(after)?].parse().ok()
    };
    if text.starts_with("the KF8 part failed") {
        return json!({ "code": "kf8-part-left-out" });
    }
    if let Some(page) = number("some links of page ", " were left out") {
        return json!({ "code": "links-left-out", "page": page });
    }
    if let Some(page) = number("an image of page ", " did not convert") {
        return json!({ "code": "image-left-out", "page": page });
    }
    if let Some(count) = number("", " images did not convert") {
        return json!({ "code": "images-over-limit", "count": count });
    }
    if let Some((_, rest)) = text.split_once(" nodes: the text of ")
        && let Some(document) = rest.strip_suffix(" after the limit is left out")
    {
        return json!({ "code": "book-too-complex", "document": document });
    }
    if let Some((document, rest)) = text.split_once(" has more than ") {
        if rest.contains(" bytes: ") {
            return json!({ "code": "document-too-large", "document": document });
        }
        if rest.contains(" nodes: ") {
            return json!({ "code": "document-too-complex", "document": document });
        }
    }
    json!({ "code": "other" })
}

#[cfg(test)]
#[path = "upgrade_tests.rs"]
mod tests;
