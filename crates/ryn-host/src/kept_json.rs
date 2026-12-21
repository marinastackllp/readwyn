//! The JSON files of the app folder keep what a newer version wrote: a rewrite of
//! `settings.json`, `server.json`, `macs.json`, `reader-apps.json`, `connection.json`,
//! `access.json`, and `libraries.json` keeps each key that this version does not know and
//! each value that it does not read, until the user changes that value here
//! (`docs/storage.md`, "Files of the app folder").
//!
//! The file as it is (`held`), the file as this version read it (`read`: the value that it
//! read, written again), and the value to write (`now`) give the value that goes into the
//! file ([`kept`]). A value that `now` and `read` have the same comes from `held`, unless
//! the user set it here: a value that the user set always goes into the file, also when it
//! is the value that this version read in place of a value of a newer version.
//!
//! - An entry of a list that did not change keeps its keys. A changed entry keeps them only
//!   if the keys that name it stay the same: the `id` of a library and of a reader app, and
//!   the `id` and the `paired_at` of a paired Mac. A new pairing of the same Mac is a new
//!   entry. A changed entry of `access.json` is a new entry.
//! - A value with a `kind` or a `type` (the variant of an enum, for example `listen`) whose
//!   variant changed here is a new value: the keys of the variant of the file do not stay.
//! - A value that the user sets goes into the file, also when it is the value that this
//!   version read in place of a value of a newer version: the level of a paired Mac
//!   (`Macs::set_level`) and the address and the port of the server (`Server::set_listen`),
//!   and the choice of this Mac in `connection.json` (`Client::use_this_mac`).
//! - In `settings.json`, a call that sets a group of settings as a whole sets each value of
//!   the group (`Settings::update_set`): the options of the e-readers (`device`, and
//!   `devices/<key>` of one e-reader), the action when an e-reader connects, the reader
//!   settings, the appearance, and the settings of the 3D library. The UI sends the whole
//!   group for a change of one value. If the call changes no value of the group, each value
//!   of the group goes into the file, also a value that this version read in place of a value
//!   of a newer version: so the user can set "Books" over a Kindle content type of a newer
//!   version. If the call changes a value of the group, only the changed values go into the
//!   file, and a value of a newer version beside them stays. A key of a newer version in the
//!   group stays. So the owner can set Guest over a level of a newer version, and "This Mac"
//!   over an address of a newer version, and a newer version then reads the value of the
//!   owner.

use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// The part of `value` that reads as a `T`: a value that does not read is left out, and
/// inside an object only the keys that do not read. A key that `T` does not know reads,
/// and changes nothing. `None` if not even an empty object reads.
pub fn readable<T: DeserializeOwned>(value: &Value) -> Option<Value> {
    readable_part::<T>(&mut Vec::new(), value)
}

fn readable_part<T: DeserializeOwned>(path: &mut Vec<String>, value: &Value) -> Option<Value> {
    let reads =
        |path: &[String], value: &Value| serde_json::from_value::<T>(wrapped(path, value)).is_ok();
    if reads(path.as_slice(), value) {
        return Some(value.clone());
    }
    let Value::Object(map) = value else {
        return None;
    };
    let mut part = serde_json::Map::new();
    for (key, inner) in map {
        path.push(key.clone());
        if let Some(inner) = readable_part::<T>(path, inner) {
            part.insert(key.clone(), inner);
        }
        path.pop();
    }
    let part = Value::Object(part);
    reads(path.as_slice(), &part).then_some(part)
}

/// `value` inside one object for each key of `path`.
fn wrapped(path: &[String], value: &Value) -> Value {
    path.iter().rev().fold(value.clone(), |inner, key| {
        let mut one = serde_json::Map::new();
        one.insert(key.clone(), inner);
        Value::Object(one)
    })
}

/// The keys that hold the variant of an enum value in the files of the app (`#[serde(tag =
/// "kind")]`, `#[serde(tag = "type")]`).
const TAGS: [&str; 2] = ["kind", "type"];

/// How the entries of a list pair between the file and the value to write.
#[derive(Debug, Clone, Copy, Default)]
pub struct Lists<'a> {
    /// The keys that name an entry of a list of objects. An entry of the value to write
    /// that is not the same as an entry that this version read pairs with the entry that
    /// has the same value at each of these keys, and keeps the keys of that entry that it
    /// did not change. Empty: an entry keeps its keys only if it did not change.
    pub ids: &'a [&'a str],
}

/// The value to write over a file that held `held`, of which this version read `read`
/// (as it writes it), for the value `now`:
///
/// - A value that `now` has the same as `read` is the value of `held`: a key that this
///   version does not know and a value that it does not read stay.
/// - A value that the user changed here (it differs from `read`) is the value of `now`.
/// - A key of `held` that `read` does not have stays. A key that `read` has and `now`
///   leaves out goes: the user removed it here.
/// - A map or a group that `T` leaves out when it is empty keeps the entries that this
///   version did not read, also when it becomes empty here or when this version read it as
///   empty.
/// - An entry of a list that is the same in `read` and in `now` is the entry of `held`. A
///   changed entry pairs by `lists.ids`.
/// - An object whose `kind` or `type` changed is another variant of an enum: it is the
///   value of `now`, without the keys of `held`.
/// - A value at a JSON pointer of `set` (RFC 6901, into `now`, for example
///   `/macs/2/level`) is the value of `now`: the user set it here. So the owner can choose
///   the value that this version read in place of a value of a newer version (a level of a
///   newer version reads as Guest; the owner sets Guest), and the file then holds it.
pub fn kept<T: DeserializeOwned + PartialEq>(
    held: &Value,
    read: &Value,
    now: &Value,
    lists: Lists,
    set: &[String],
) -> Value {
    let set: Vec<Vec<String>> = set.iter().map(|p| pointer_keys(p)).collect();
    let whole = Whole {
        read,
        saved: now,
        lists,
    };
    let mut walk = Walk {
        set: &set,
        at: Vec::new(),
    };
    kept_in::<T>(Some(&whole), &mut walk, &mut Vec::new(), held, read, now)
}

/// The JSON pointers of each value under `pointer` in `value` that is no object: a list
/// and a scalar count as one value. A group of settings that the user sets as a whole sets
/// each of its values ([`kept`]), and a key of a newer version in the group, which `value`
/// does not have, stays. A pointer that `value` does not have gives none.
pub fn values_under(value: &Value, pointer: &str) -> Vec<String> {
    fn walk(value: &Value, at: String, out: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                for (key, inner) in map {
                    let key = key.replace('~', "~0").replace('/', "~1");
                    walk(inner, format!("{at}/{key}"), out);
                }
            }
            _ => out.push(at),
        }
    }
    let mut out = Vec::new();
    if let Some(group) = value.pointer(pointer) {
        walk(group, pointer.to_owned(), &mut out);
    }
    out
}

/// The keys of the JSON pointer `pointer` (RFC 6901): `/a/0/b` gives `a`, `0`, and `b`.
fn pointer_keys(pointer: &str) -> Vec<String> {
    pointer
        .split('/')
        .skip(1)
        .map(|key| key.replace("~1", "/").replace("~0", "~"))
        .collect()
}

/// The values that the user set ([`kept`]), and the place in `now` of the value of now.
struct Walk<'a> {
    set: &'a [Vec<String>],
    at: Vec<String>,
}

impl Walk<'_> {
    fn set_here(&self) -> bool {
        self.set.contains(&self.at)
    }

    fn set_below(&self) -> bool {
        self.set
            .iter()
            .any(|p| p.len() > self.at.len() && p.starts_with(&self.at))
    }
}

/// The bytes to write over the file `path` for `now`: `now` as pretty JSON, with what the
/// file holds now and this version does not read ([`kept`]). A file that is not there,
/// that does not read, or that is not JSON gives `now` alone. A byte order mark of UTF-8
/// in front of the file is not part of it.
pub fn bytes_over<T: Serialize + DeserializeOwned + PartialEq>(
    path: &Path,
    now: &T,
    lists: Lists,
    set: &[String],
) -> serde_json::Result<Vec<u8>> {
    let now = serde_json::to_value(now)?;
    let out = match held_and_read::<T>(path) {
        Some((held, read)) => kept::<T>(&held, &read, &now, lists, set),
        None => now,
    };
    serde_json::to_vec_pretty(&out)
}

/// The file `path` as it is, and as this version reads it and writes it again.
fn held_and_read<T: Serialize + DeserializeOwned>(path: &Path) -> Option<(Value, Value)> {
    let bytes = std::fs::read(path).ok()?;
    let held: Value = serde_json::from_slice(ryn_parse::bytes::without_utf8_bom(&bytes)).ok()?;
    let value: T = serde_json::from_value(readable::<T>(&held)?).ok()?;
    let read = serde_json::to_value(&value).ok()?;
    Some((held, read))
}

/// The whole of the value that this version read, and the whole of the value that the
/// save writes.
struct Whole<'a> {
    read: &'a Value,
    saved: &'a Value,
    lists: Lists<'a>,
}

/// The value to write at `path`: `now` where the user changed it here (it differs from
/// `read`) or set it ([`Walk`]), else the value that the file `held`. `whole` is `None`
/// inside an entry of a list: a path of keys does not reach it.
fn kept_in<T: DeserializeOwned + PartialEq>(
    whole: Option<&Whole>,
    walk: &mut Walk,
    path: &mut Vec<String>,
    held: &Value,
    read: &Value,
    now: &Value,
) -> Value {
    if walk.set_here() {
        return now.clone();
    }
    if now == read && !walk.set_below() {
        return held.clone();
    }
    if let (Value::Array(held), Value::Array(read), Value::Array(now)) = (held, read, now) {
        let lists = whole.map(|w| w.lists).unwrap_or_default();
        return kept_list::<T>(lists, walk, held, read, now);
    }
    let (Value::Object(held), Value::Object(read), Value::Object(now)) = (held, read, now) else {
        return now.clone();
    };
    // A value of an enum whose variant changed is a new value: the keys of the variant of
    // the file do not go with it.
    if TAGS
        .iter()
        .any(|tag| read.contains_key(*tag) && read.get(*tag) != now.get(*tag))
    {
        return Value::Object(now.clone());
    }
    let empty = Value::Object(serde_json::Map::new());
    let mut out = serde_json::Map::new();
    for (key, value) in now {
        path.push(key.clone());
        walk.at.push(key.clone());
        let value = match (held.get(key), read.get(key)) {
            (Some(held), Some(read)) => kept_in::<T>(whole, walk, path, held, read, value),
            // A map or a group that this version read as empty, and that the file leaves
            // out when it is empty: the entries that the user added here go in, and the
            // entries that this version did not read stay.
            (Some(held), None)
                if held.is_object()
                    && whole.is_some_and(|w| empty_reads_as_left_out::<T>(w.read, path)) =>
            {
                kept_in::<T>(whole, walk, path, held, &empty, value)
            }
            _ => value.clone(),
        };
        walk.at.pop();
        path.pop();
        out.insert(key.clone(), value);
    }
    // A key that the save leaves out.
    for (key, value) in held {
        if now.contains_key(key) {
            continue;
        }
        path.push(key.clone());
        let kept = match read.get(key) {
            // A key that this version did not read: the user did not remove it here.
            None => Some(value.clone()),
            // A map or a group that became empty here, and that the file leaves out when
            // it is empty: the entries that the user removed here go, and the entries that
            // this version did not read stay.
            Some(read)
                if value.is_object()
                    && whole.is_some_and(|w| empty_reads_as_left_out::<T>(w.saved, path)) =>
            {
                Some(kept_in::<T>(whole, walk, path, value, read, &empty))
                    .filter(|kept| kept.as_object().is_some_and(|kept| !kept.is_empty()))
            }
            // A setting or an entry that the user removed here.
            Some(_) => None,
        };
        path.pop();
        if let Some(kept) = kept {
            out.insert(key.clone(), kept);
        }
    }
    Value::Object(out)
}

/// The entries of a list to write. The entries of `held` and `read` pair by their place
/// (the list read whole). An entry of `now` that is the same as an entry of `read` is that
/// entry of `held`; else an entry with the same `lists.ids` keeps the keys of its entry
/// that it did not change; else it is new.
fn kept_list<T: DeserializeOwned + PartialEq>(
    lists: Lists,
    walk: &mut Walk,
    held: &[Value],
    read: &[Value],
    now: &[Value],
) -> Value {
    if held.len() != read.len() {
        return Value::Array(now.to_vec());
    }
    let mut used = vec![false; read.len()];
    let mut out = Vec::with_capacity(now.len());
    for (place, entry) in now.iter().enumerate() {
        let same = (0..read.len()).find(|&i| !used[i] && read[i] == *entry);
        let named = || (0..read.len()).find(|&i| !used[i] && same_entry(lists, &read[i], entry));
        match same.or_else(named) {
            Some(i) => {
                used[i] = true;
                walk.at.push(place.to_string());
                out.push(kept_in::<T>(
                    None,
                    walk,
                    &mut Vec::new(),
                    &held[i],
                    &read[i],
                    entry,
                ));
                walk.at.pop();
            }
            None => out.push(entry.clone()),
        }
    }
    Value::Array(out)
}

/// Whether `read` and `now` are the same entry by `lists.ids`.
fn same_entry(lists: Lists, read: &Value, now: &Value) -> bool {
    let (Value::Object(read), Value::Object(now)) = (read, now) else {
        return false;
    };
    !lists.ids.is_empty()
        && lists.ids.iter().all(|id| {
            read.get(*id)
                .is_some_and(|value| now.get(*id) == Some(value))
        })
}

/// Whether the value `whole`, which leaves out `path`, reads the same with an empty object
/// at `path`. Then the key is a map or a group that is empty, and not an entry: an entry
/// with no values reads as an entry.
fn empty_reads_as_left_out<T: DeserializeOwned + PartialEq>(
    whole: &Value,
    path: &[String],
) -> bool {
    let Ok(without) = serde_json::from_value::<T>(whole.clone()) else {
        return false;
    };
    let mut with = whole.clone();
    let mut at = &mut with;
    for key in path {
        let Value::Object(map) = at else {
            return false;
        };
        at = map
            .entry(key.clone())
            .or_insert_with(|| Value::Object(serde_json::Map::new()));
    }
    *at = Value::Object(serde_json::Map::new());
    serde_json::from_value::<T>(with).is_ok_and(|with| with == without)
}

#[cfg(test)]
#[path = "kept_json_tests.rs"]
mod tests;
