//! The start states of the speech checks (`tools/linux-driver/speech/tasks.json`,
//! `docs/platforms/vm-linux.md`, "The speech checks"): of each task, a check keeps only the start:
//! the home, the commands of `ryn-check` before the app starts, the arguments of the app,
//! and the commands of the other computer after the start. The checks do not read the other
//! fields of an entry (the goal, the check of the result).

use serde_json::Value;

use crate::incus::Result;

/// The areas of the tasks, with the number of tasks of each.
pub const AREAS: &[(&str, usize)] = &[
    ("first-run", 10),
    ("adding", 10),
    ("finding", 10),
    ("details", 10),
    ("reading", 15),
    ("notes", 10),
    ("listening", 5),
    ("devices", 10),
    ("settings", 10),
    ("other-devices", 5),
    ("stats", 5),
];

/// The homes that a task can start from.
pub const HOMES: &[&str] = &["empty", "base", "kobo", "kindle", "stats", "peer"];

#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub id: String,
    pub area: String,
    pub home: String,
    pub setup: Vec<Vec<String>>,
    pub args: Vec<String>,
    /// Commands of `ryn-check` that the other computer runs after the app started (the
    /// home `peer`), for example a request to pair.
    pub after_start: Vec<Vec<String>>,
}

impl Task {
    /// The device that the home connects at the start: `kobo`, `kindle`, or none.
    pub fn device(&self) -> Option<&str> {
        match self.home.as_str() {
            "kobo" => Some("kobo"),
            "kindle" => Some("kindle"),
            _ => None,
        }
    }
}

fn text(value: &Value, key: &str, id: &str) -> Result<String> {
    value[key]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("task {id}: no text {key}"))
}

fn words(value: &Value, id: &str) -> Result<Vec<String>> {
    value
        .as_array()
        .ok_or_else(|| format!("task {id}: a list of words is not a list"))?
        .iter()
        .map(|w| {
            w.as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("task {id}: a word is not a text"))
        })
        .collect()
}

/// The tasks of the file, each checked: a known area and home, and a unique ID.
pub fn parse(json: &str) -> Result<Vec<Task>> {
    let list: Value = serde_json::from_str(json).map_err(|e| format!("tasks.json: {e}"))?;
    let mut tasks = Vec::new();
    for value in list.as_array().ok_or("tasks.json is not a list")? {
        let id = value["id"].as_str().ok_or("a task has no id")?.to_owned();
        let task = Task {
            area: text(value, "area", &id)?,
            home: text(value, "home", &id)?,
            setup: match &value["setup"] {
                Value::Null => Vec::new(),
                list => list
                    .as_array()
                    .ok_or_else(|| format!("task {id}: setup is not a list"))?
                    .iter()
                    .map(|c| words(c, &id))
                    .collect::<Result<_>>()?,
            },
            args: match &value["args"] {
                Value::Null => Vec::new(),
                list => words(list, &id)?,
            },
            after_start: match &value["after_start"] {
                Value::Null => Vec::new(),
                list => list
                    .as_array()
                    .ok_or_else(|| format!("task {id}: after_start is not a list"))?
                    .iter()
                    .map(|c| words(c, &id))
                    .collect::<Result<_>>()?,
            },
            id,
        };
        if !AREAS.iter().any(|(a, _)| *a == task.area) {
            return Err(format!("task {}: no area {}", task.id, task.area));
        }
        if !HOMES.contains(&task.home.as_str()) {
            return Err(format!("task {}: no home {}", task.id, task.home));
        }
        if tasks.iter().any(|t: &Task| t.id == task.id) {
            return Err(format!("task {}: the ID is twice in the file", task.id));
        }
        tasks.push(task);
    }
    Ok(tasks)
}

/// The values of the placeholders of a task: `{home}`, `{book:TITLE}`, `{device:mount}`, and
/// `{peer:NAME}`.
pub struct Values<'a> {
    pub home: &'a str,
    /// The books of the first library: (title, ID).
    pub books: &'a [(String, i64)],
    pub peer: &'a [(String, String)],
    /// The mount point of the connected device.
    pub device: Option<&'a str>,
}

/// The word with each placeholder replaced. A placeholder without a value is an error.
pub fn fill(word: &str, values: &Values) -> Result<String> {
    let mut out = String::new();
    let mut rest = word;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            out.push_str(&rest[open..]);
            return Ok(out);
        };
        let name = &after[..close];
        let value = if name == "home" {
            values.home.to_owned()
        } else if let Some(title) = name.strip_prefix("book:") {
            values
                .books
                .iter()
                .find(|(t, _)| t == title)
                .map(|(_, id)| id.to_string())
                .ok_or_else(|| format!("no book with the title {title}"))?
        } else if name == "port" {
            values
                .peer
                .iter()
                .find(|(k, _)| k == "port")
                .map(|(_, v)| v.clone())
                .ok_or("the task has no port")?
        } else if name == "device:mount" {
            values
                .device
                .map(str::to_owned)
                .ok_or("the task has no device")?
        } else if let Some(key) = name.strip_prefix("peer:") {
            values
                .peer
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.clone())
                .ok_or_else(|| format!("no value of the other computer: {key}"))?
        } else {
            // Not a placeholder, for example a brace of a text.
            format!("{{{name}}}")
        };
        out.push_str(&value);
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

#[cfg(test)]
#[path = "tasks_tests.rs"]
mod tests;
