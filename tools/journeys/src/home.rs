use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::journey::Result;

pub const ARCHIVE: &str = "home.tar.gz";
pub const RECORD: &str = "home.json";
pub const LIST: &str = "tools/journeys/homes";
pub const NO_HOME: &str = "no saved home: the list gets its first home at the beta release";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seed {
    pub values: Vec<String>,
    #[serde(skip)]
    pub saved: Option<Listed>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub build: String,
    pub folder: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Saved {
    pub build: String,
    pub system: String,
    pub date: String,
    pub values: BTreeMap<String, String>,
    pub facts: BTreeMap<String, Value>,
}

/// The keys that a new build keeps. `last_read`, `time_read_seconds`, and `reads` change when the
/// app opens a book, and a new parser can change `pages` and `words` as a number. `words` as a list
/// is My Words.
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

pub const LISTS: &[&[&str]] = &[&["books"], &["highlights"], &["shelves"], &["words"]];

pub fn validate(seed: &Seed) -> Result<()> {
    if seed.values.iter().any(String::is_empty) {
        return Err("a value of the home section has a name".into());
    }
    Ok(())
}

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

pub fn missing<'a>(saved: &Saved, wanted: &'a [String]) -> Option<&'a str> {
    wanted
        .iter()
        .find(|key| !saved.values.contains_key(key.as_str()))
        .map(String::as_str)
}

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
    // Beside the folders of the systems: `listed` takes each folder in them for a saved home.
    let part = root.join(ryn_api::fs_temp::temporary_name(&saved.build));
    let kept = copy_home(from, &part).and_then(|()| {
        let system = root.join(&saved.system);
        std::fs::create_dir_all(&system).map_err(|e| format!("{}: {e}", system.display()))?;
        ryn_api::fs_retry::rename_new(&part, &to).map_err(|e| format!("{}: {e}", to.display()))
    });
    if kept.is_err() {
        let _ = std::fs::remove_dir_all(&part);
    }
    kept.map(|()| to)
}

fn copy_home(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for file in [ARCHIVE, RECORD] {
        std::fs::copy(from.join(file), to.join(file))
            .map_err(|e| format!("{}: {e}", from.join(file).display()))?;
    }
    tar(Command::new("tar").arg("-tzf").arg(to.join(ARCHIVE)))
        .map_err(|e| format!("{}: {e}", from.join(ARCHIVE).display()))
}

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
