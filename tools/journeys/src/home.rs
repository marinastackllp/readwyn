//! The saved home of a released build (`old-data`, `docs/journeys.md`, "Old data").
//!
//! The release step runs `home-seed` with `--save-home`: after the run, the guest saves the
//! app folder as [`ARCHIVE`] and the facts of `readwyn-cli` as [`RECORD`]. A journey with a
//! `home` section runs once for each saved home of its system: the guest puts the archive
//! in place of the app folder, runs the steps on the new build, and compares the facts with
//! the record. A home that cannot be read is a fault of the app or of the list, never a
//! fault of the machine: the run fails.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::journey::Result;

/// The archive of the app folder in the folder of a saved home.
pub const ARCHIVE: &str = "home.tar.gz";
/// The record of a saved home: the build, the date, the saved values, and the facts.
pub const RECORD: &str = "home.json";
/// The list of the saved homes in the tree: one folder `<system>/<build>/` for each.
pub const LIST: &str = "tools/journeys/homes";
/// The words of the line of a journey with a `home` section and an empty list.
pub const NO_HOME: &str = "no saved home: the list gets its first home at the beta release";

/// The `home` section of a journey file: `{"values": ["title", "page"]}`. The journey runs
/// once for each saved home of its system, and starts on that home. Its steps read the saved
/// values of `values` from the record of the home.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seed {
    pub values: Vec<String>,
    /// The saved home of one run: the host sets it (`crate::host::expand`).
    #[serde(skip)]
    pub saved: Option<Listed>,
}

/// One saved home of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    /// The build, the name of its folder.
    pub build: String,
    pub folder: PathBuf,
}

/// The record of a saved home ([`RECORD`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Saved {
    /// The version that `readwyn-cli version` gave.
    pub build: String,
    /// `linux` or `macos`: the app folder holds paths of its system.
    pub system: String,
    /// The day of the save, `YYYY-MM-DD` (UTC).
    pub date: String,
    /// The values that the steps of `home-seed` saved: the journey on the home reads them.
    pub values: BTreeMap<String, String>,
    /// The answers of `readwyn-cli` ([`fact_calls`]), with the keys of [`FACT_KEYS`] only.
    pub facts: BTreeMap<String, Value>,
}

/// The keys of an answer of `readwyn-cli` that a new build keeps: the books, their reading
/// data, the highlights with their notes, the shelves, and My Words. The keys that change
/// when the app opens a book (`last_read`, `time_read_seconds`, `reads`), and the counts that
/// a new parser can change (`pages`, and `words` as a number), are not facts. `words` as a
/// list is My Words.
pub const FACT_KEYS: &[&str] = &[
    "authors",
    "book",
    "bookmarks",
    "books",
    "color",
    "count",
    "format",
    "formats",
    "highlights",
    "id",
    "name",
    "note",
    "notes",
    "progress",
    "shelves",
    "stars",
    "status",
    "term",
    "text",
    "title",
    "total",
    "word",
];

/// The calls of `readwyn-cli` whose answers are the facts of a home: the lists, then
/// `book show` for each book of `books`.
pub const LISTS: &[&[&str]] = &[&["books"], &["highlights"], &["shelves"], &["words"]];

/// Checks the section when the journey file is read.
pub fn validate(seed: &Seed) -> Result<()> {
    if seed.values.iter().any(String::is_empty) {
        return Err("a value of the home section has a name".into());
    }
    Ok(())
}

/// The saved homes of `system` in `root` (a folder of the form of [`LIST`]), by build. A
/// missing folder is an empty list.
pub fn listed(root: &Path, system: &str) -> Result<Vec<Listed>> {
    let folder = root.join(system);
    let entries = match std::fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{}: {e}", folder.display())),
    };
    let mut homes = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", folder.display()))?;
        let path = entry.path();
        if path.is_dir() {
            homes.push(Listed {
                build: entry.file_name().to_string_lossy().into_owned(),
                folder: path,
            });
        }
    }
    homes.sort_by(|a, b| a.build.cmp(&b.build));
    Ok(homes)
}

/// The facts of a home: each call of [`fact_calls`] with its answer, as `cli` gives it.
pub fn facts(cli: &mut dyn FnMut(&[String]) -> Result<Value>) -> Result<BTreeMap<String, Value>> {
    let mut facts = BTreeMap::new();
    let mut ids = Vec::new();
    for call in LISTS {
        let args: Vec<String> = call.iter().map(|a| (*a).to_owned()).collect();
        let answer = cli(&args)?;
        if *call == ["books"] {
            ids = book_ids(&answer);
        }
        facts.insert(args.join(" "), only_facts(&answer));
    }
    for id in ids {
        let args = vec!["book".to_owned(), "show".to_owned(), id];
        let answer = cli(&args)?;
        facts.insert(args.join(" "), only_facts(&answer));
    }
    Ok(facts)
}

/// The ids of the books of an answer of `books`: an array of books, or an object with one.
fn book_ids(answer: &Value) -> Vec<String> {
    let list = match answer {
        Value::Array(list) => Some(list),
        Value::Object(map) => map.values().find_map(Value::as_array),
        _ => None,
    };
    list.into_iter()
        .flatten()
        .filter_map(|book| match &book["id"] {
            Value::Number(n) => Some(n.to_string()),
            Value::String(s) => Some(s.clone()),
            _ => None,
        })
        .collect()
}

/// `value` with the keys of [`FACT_KEYS`] only, at each depth.
pub fn only_facts(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .filter(|(key, value)| {
                    FACT_KEYS.contains(&key.as_str()) || (*key == "words" && value.is_array())
                })
                .map(|(key, value)| (key.clone(), only_facts(value)))
                .collect(),
        ),
        Value::Array(list) => Value::Array(list.iter().map(only_facts).collect()),
        other => other.clone(),
    }
}

/// Each difference of the facts of the new build from the saved facts: a fact that is gone
/// or other. A new key of the new build is no difference. Each line names the call and the
/// pointer, for example `book show 1 /progress: saved 12.5, now null`.
pub fn differences(saved: &BTreeMap<String, Value>, now: &BTreeMap<String, Value>) -> Vec<String> {
    let mut found = Vec::new();
    for (call, value) in saved {
        match now.get(call) {
            Some(new) => differ(call, "", value, new, &mut found),
            None => found.push(format!("{call}: saved, now no answer")),
        }
    }
    found
}

fn differ(call: &str, at: &str, saved: &Value, now: &Value, found: &mut Vec<String>) {
    match (saved, now) {
        (Value::Object(a), Value::Object(b)) => {
            for (key, value) in a {
                let pointer = format!("{at}/{key}");
                match b.get(key) {
                    Some(new) => differ(call, &pointer, value, new, found),
                    None => found.push(format!("{call} {pointer}: saved {value}, now gone")),
                }
            }
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (n, (value, new)) in a.iter().zip(b).enumerate() {
                differ(call, &format!("{at}/{n}"), value, new, found);
            }
        }
        (Value::Array(a), Value::Array(b)) => found.push(format!(
            "{call} {}: saved {} items, now {}",
            if at.is_empty() { "/" } else { at },
            a.len(),
            b.len()
        )),
        (Value::Number(a), Value::Number(b)) if a.as_f64() == b.as_f64() => {}
        (a, b) if a == b => {}
        (a, b) => found.push(format!(
            "{call} {}: saved {a}, now {b}",
            if at.is_empty() { "/" } else { at }
        )),
    }
}

/// Saves the app folder `app` and `saved` into the folder `to`: [`ARCHIVE`] and [`RECORD`].
/// The app does not run: the caller quit it and stopped the command host.
pub fn save(app: &Path, saved: &Saved, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    let (parent, name) = parent_and_name(app)?;
    let archive = to.join(ARCHIVE);
    tar(Command::new("tar")
        .arg("-czf")
        .arg(&archive)
        .arg("-C")
        .arg(parent)
        .arg(name))?;
    let text = serde_json::to_string_pretty(saved).map_err(|e| e.to_string())?;
    std::fs::write(to.join(RECORD), format!("{text}\n"))
        .map_err(|e| format!("{}: {e}", to.join(RECORD).display()))
}

/// Puts the saved home `home` in place of the app folder `app` of `system`, which does not
/// exist (`Desktop::clear`), and gives its record. An error: the home is damaged, or it is
/// the home of another system.
pub fn load(home: &Path, app: &Path, system: &str) -> Result<Saved> {
    let record = home.join(RECORD);
    let text = std::fs::read_to_string(&record)
        .map_err(|e| format!("the saved home {}: {e}", record.display()))?;
    let saved: Saved = serde_json::from_str(&text)
        .map_err(|e| format!("the saved home {}: {e}", record.display()))?;
    if saved.system != system {
        return Err(format!(
            "the saved home {} is a home of {}, not of {system}",
            home.display(),
            saved.system
        ));
    }
    let (parent, name) = parent_and_name(app)?;
    std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    let archive = home.join(ARCHIVE);
    tar(Command::new("tar")
        .arg("-xzf")
        .arg(&archive)
        .arg("-C")
        .arg(parent)
        .arg(&name))
    .map_err(|e| format!("the saved home {}: {e}", archive.display()))?;
    if !app.is_dir() {
        return Err(format!(
            "the saved home {} has no folder {name}",
            archive.display()
        ));
    }
    Ok(saved)
}

/// The first value of `wanted` that the record `saved` does not have.
pub fn missing<'a>(saved: &Saved, wanted: &'a [String]) -> Option<&'a str> {
    wanted
        .iter()
        .find(|key| !saved.values.contains_key(key.as_str()))
        .map(String::as_str)
}

/// Copies the saved home that a run wrote into `from` to `root/<system>/<build>/`, and
/// gives that folder. A saved home of the same build stays: the copy fails.
pub fn keep(from: &Path, root: &Path) -> Result<PathBuf> {
    let text = std::fs::read_to_string(from.join(RECORD))
        .map_err(|e| format!("{}: {e}", from.join(RECORD).display()))?;
    let saved: Saved = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let to = root.join(&saved.system).join(&saved.build);
    if to.exists() {
        return Err(format!(
            "{} exists: a saved home of build {} stays as it is",
            to.display(),
            saved.build
        ));
    }
    std::fs::create_dir_all(&to).map_err(|e| format!("{}: {e}", to.display()))?;
    for file in [ARCHIVE, RECORD] {
        std::fs::copy(from.join(file), to.join(file))
            .map_err(|e| format!("{}: {e}", from.join(file).display()))?;
    }
    Ok(to)
}

/// The day of now, `YYYY-MM-DD` (UTC), as `date` gives it.
pub fn today() -> Result<String> {
    let out = Command::new("date")
        .args(["-u", "+%Y-%m-%d"])
        .output()
        .map_err(|e| format!("date: {e}"))?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

fn parent_and_name(app: &Path) -> Result<(&Path, String)> {
    let parent = app.parent().ok_or("the app folder has no parent")?;
    let name = app
        .file_name()
        .ok_or("the app folder has no name")?
        .to_string_lossy()
        .into_owned();
    Ok((parent, name))
}

fn tar(command: &mut Command) -> Result<()> {
    let out = command.output().map_err(|e| format!("tar: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "tar: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

#[cfg(test)]
#[path = "home_tests.rs"]
mod tests;
