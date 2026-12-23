use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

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

fn wrapped(path: &[String], value: &Value) -> Value {
    path.iter().rev().fold(value.clone(), |inner, key| {
        let mut one = serde_json::Map::new();
        one.insert(key.clone(), inner);
        Value::Object(one)
    })
}

/// Each `#[serde(tag = "...")]` of an enum in the files of the app.
const TAGS: [&str; 2] = ["kind", "type"];

#[derive(Debug, Clone, Copy, Default)]
pub struct Lists<'a> {
    /// The keys that name an entry. Empty: a changed entry is a new entry, without the unknown keys
    /// of the file.
    pub ids: &'a [&'a str],
}

/// `held` is the file as it is, `read` is what this version read of it, written again, and `now` is
/// the value to save. `set` holds JSON pointers into `now` of values that the user set: they go
/// into the file also if they equal `read`.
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

fn pointer_keys(pointer: &str) -> Vec<String> {
    pointer
        .split('/')
        .skip(1)
        .map(|key| key.replace("~1", "/").replace("~0", "~"))
        .collect()
}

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

fn held_and_read<T: Serialize + DeserializeOwned>(path: &Path) -> Option<(Value, Value)> {
    let bytes = std::fs::read(path).ok()?;
    let held: Value = serde_json::from_slice(ryn_parse::bytes::without_utf8_bom(&bytes)).ok()?;
    let value: T = serde_json::from_value(readable::<T>(&held)?).ok()?;
    let read = serde_json::to_value(&value).ok()?;
    Some((held, read))
}

struct Whole<'a> {
    read: &'a Value,
    saved: &'a Value,
    lists: Lists<'a>,
}

/// `whole` is `None` inside an entry of a list: a path of keys does not reach it.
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
    for (key, value) in held {
        if now.contains_key(key) {
            continue;
        }
        path.push(key.clone());
        let kept = match read.get(key) {
            None => Some(value.clone()),
            Some(read)
                if value.is_object()
                    && whole.is_some_and(|w| empty_reads_as_left_out::<T>(w.saved, path)) =>
            {
                Some(kept_in::<T>(whole, walk, path, value, read, &empty))
                    .filter(|kept| kept.as_object().is_some_and(|kept| !kept.is_empty()))
            }
            Some(_) => None,
        };
        path.pop();
        if let Some(kept) = kept {
            out.insert(key.clone(), kept);
        }
    }
    Value::Object(out)
}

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
