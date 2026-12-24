use serde_json::Value;

use crate::incus::Result;

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Key(Vec<String>),
    Type(String),
    /// In seconds.
    Wait(u32),
    Seek {
        key: String,
        to: String,
        max: u32,
    },
}

const WAIT_LIMIT: u32 = 300;
pub const SEEK_MAX: u32 = 30;
const SEEK_LIMIT: u32 = 60;

pub fn found(to: &str, said: &[String]) -> bool {
    said.iter().any(|t| t.contains(to))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub action: Action,
    pub says: Vec<String>,
    pub not: Vec<String>,
    pub once: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    pub id: String,
    pub task: String,
    pub cause: String,
    pub steps: Vec<Step>,
}

fn texts(value: &Value, key: &str, id: &str) -> Result<Vec<String>> {
    match &value[key] {
        Value::Null => Ok(Vec::new()),
        Value::Array(items) => items
            .iter()
            .map(|i| {
                i.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| format!("check {id}: {key} holds a value that is no text"))
            })
            .collect(),
        _ => Err(format!("check {id}: {key} is no list")),
    }
}

fn number(value: &Value, key: &str, limit: u32, id: &str) -> Result<Option<u32>> {
    if value[key].is_null() {
        return Ok(None);
    }
    value[key]
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| *n <= limit)
        .map(Some)
        .ok_or_else(|| format!("check {id}: {key} is not a number from 0 to {limit}"))
}

fn step(value: &Value, id: &str) -> Result<Step> {
    let mut actions = Vec::new();
    if !value["key"].is_null() {
        let keys = texts(value, "key", id)?;
        if keys.is_empty() {
            return Err(format!("check {id}: a key step without keys"));
        }
        actions.push(Action::Key(keys));
    }
    if let Some(text) = value["type"].as_str() {
        actions.push(Action::Type(text.to_owned()));
    }
    if let Some(seconds) = number(value, "wait", WAIT_LIMIT, id)? {
        actions.push(Action::Wait(seconds));
    }
    if let Some(key) = value["seek"].as_str() {
        let to = value["to"]
            .as_str()
            .ok_or_else(|| format!("check {id}: a seek step without its target `to`"))?;
        let max = number(value, "max", SEEK_LIMIT, id)?.unwrap_or(SEEK_MAX);
        actions.push(Action::Seek {
            key: key.to_owned(),
            to: to.to_owned(),
            max,
        });
    }
    if actions.len() != 1 {
        return Err(format!(
            "check {id}: each step has one of key, type, wait, or seek"
        ));
    }
    let action = actions.remove(0);
    let mut says = texts(value, "says", id)?;
    if let Action::Seek { to, .. } = &action
        && !says.contains(to)
    {
        says.insert(0, to.clone());
    }
    Ok(Step {
        action,
        says,
        not: texts(value, "not", id)?,
        once: texts(value, "once", id)?,
    })
}

pub fn parse(json: &str) -> Result<Vec<Check>> {
    let value: Value = serde_json::from_str(json).map_err(|e| format!("checks: {e}"))?;
    let items = value.as_array().ok_or("checks: no list")?;
    let mut checks: Vec<Check> = Vec::new();
    for item in items {
        let id = item["id"].as_str().ok_or("check without id")?.to_owned();
        if checks.iter().any(|c| c.id == id) {
            return Err(format!("check {id} is there twice"));
        }
        let text = |key: &str| -> Result<String> {
            item[key]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("check {id}: no text {key}"))
        };
        let steps = item["steps"]
            .as_array()
            .ok_or_else(|| format!("check {id}: no steps"))?
            .iter()
            .map(|s| step(s, &id))
            .collect::<Result<Vec<_>>>()?;
        if steps.is_empty() {
            return Err(format!("check {id}: no steps"));
        }
        checks.push(Check {
            task: text("task")?,
            cause: text("cause")?,
            id,
            steps,
        });
    }
    Ok(checks)
}

pub fn judge(step: &Step, said: &[String]) -> Vec<String> {
    let all = format!("\n{}\n", said.join("\n"));
    let mut faults = Vec::new();
    for text in &step.says {
        if !all.contains(text.as_str()) {
            faults.push(format!("missing: {text}"));
        }
    }
    for text in &step.not {
        if all.contains(text.as_str()) {
            faults.push(format!("said: {text}"));
        }
    }
    for text in &step.once {
        let count = all.matches(text.as_str()).count();
        if count > 1 {
            faults.push(format!("said {count} times: {text}"));
        }
    }
    faults
}

#[cfg(test)]
#[path = "checks_tests.rs"]
mod tests;
