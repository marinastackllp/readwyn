//! The files that the harness writes for one stranger (docs/platforms/vm-linux.md, "The strangers"):
//! a screenshot and a line of `actions.jsonl` for each action, the log of confusion
//! (`confusion.jsonl` and `confusion.md`), the chapter (`chapter.md`), the summary, and
//! `state.json` (the number of actions, and whether the stranger finished).

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::incus::Result;

/// One entry of the log of confusion, in the words of the stranger.
#[derive(Debug, Clone, Default)]
pub struct Confusion {
    pub did: String,
    pub expected: String,
    pub happened: String,
    pub thought: String,
}

pub struct Record {
    dir: PathBuf,
    actions: u32,
    confusions: u32,
    chapters: u32,
    finished: bool,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn io(path: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |e| format!("{}: {e}", path.display())
}

fn append(path: &Path, line: &str) -> Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(io(path))?;
    writeln!(file, "{line}").map_err(io(path))
}

fn shot_name(n: u32) -> String {
    format!("shots/{n:04}.png")
}

impl Record {
    /// Opens the folder of a stranger, and reads its state if the folder has one.
    pub fn open(dir: &Path) -> Result<Self> {
        let shots = dir.join("shots");
        fs::create_dir_all(&shots).map_err(io(&shots))?;
        let state: Value = fs::read(dir.join("state.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or(Value::Null);
        let count = |name: &str| state[name].as_u64().unwrap_or(0) as u32;
        Ok(Self {
            dir: dir.to_owned(),
            actions: count("actions"),
            confusions: count("confusions"),
            chapters: count("chapters"),
            finished: state["finished"].as_bool().unwrap_or(false),
        })
    }

    pub fn actions(&self) -> u32 {
        self.actions
    }

    pub fn finished(&self) -> bool {
        self.finished
    }

    fn save_state(&self) -> Result<()> {
        let path = self.dir.join("state.json");
        let state = json!({
            "actions": self.actions,
            "confusions": self.confusions,
            "chapters": self.chapters,
            "finished": self.finished,
        });
        fs::write(&path, format!("{state}\n")).map_err(io(&path))
    }

    /// Records an action and its screenshot. Returns the path of the screenshot in the
    /// folder.
    pub fn action(&mut self, tool: &str, args: &Value, png: &[u8]) -> Result<String> {
        self.actions += 1;
        let shot = shot_name(self.actions);
        let path = self.dir.join(&shot);
        fs::write(&path, png).map_err(io(&path))?;
        let line = json!({
            "n": self.actions,
            "at": now(),
            "tool": tool,
            "args": args,
            "shot": shot,
        });
        append(&self.dir.join("actions.jsonl"), &line.to_string())?;
        self.save_state()?;
        Ok(shot)
    }

    /// Records an entry of the log of confusion after the last action.
    pub fn confusion(&mut self, entry: &Confusion) -> Result<()> {
        self.confusions += 1;
        let shot = (self.actions > 0).then(|| shot_name(self.actions));
        let line = json!({
            "n": self.confusions,
            "at": now(),
            "after_action": self.actions,
            "shot": shot,
            "did": entry.did,
            "expected": entry.expected,
            "happened": entry.happened,
            "thought": entry.thought,
        });
        append(&self.dir.join("confusion.jsonl"), &line.to_string())?;
        let mut text = format!(
            "## {}. After action {}\n\n- What I did: {}\n- What I expected: {}\n- What happened: {}\n",
            self.confusions, self.actions, entry.did, entry.expected, entry.happened
        );
        if !entry.thought.is_empty() {
            text.push_str(&format!("- What I thought: {}\n", entry.thought));
        }
        if let Some(shot) = shot {
            text.push_str(&format!("\n![]({shot})\n"));
        }
        append(&self.dir.join("confusion.md"), &text)?;
        self.save_state()
    }

    /// Writes the chapter. The chapter before it stays as `chapter-<n>.md`.
    pub fn chapter(&mut self, text: &str) -> Result<()> {
        let path = self.dir.join("chapter.md");
        if path.exists() {
            let old = self.dir.join(format!("chapter-{}.md", self.chapters));
            fs::rename(&path, &old).map_err(io(&old))?;
        }
        self.chapters += 1;
        fs::write(&path, format!("{}\n", text.trim_end())).map_err(io(&path))?;
        self.save_state()
    }

    /// Writes the summary and ends the work of the stranger.
    pub fn finish(&mut self, summary: &str) -> Result<()> {
        let path = self.dir.join("summary.md");
        fs::write(&path, format!("{}\n", summary.trim_end())).map_err(io(&path))?;
        self.finished = true;
        self.save_state()
    }
}

#[cfg(test)]
#[path = "record_tests.rs"]
mod tests;
