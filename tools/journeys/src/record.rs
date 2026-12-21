//! The record of a run: `steps.md` always, and at a failure `tree.txt`, `screen.png`,
//! `app.log`, `cli-host.log`, the crash reports, and the outputs of the checks
//! (`docs/journeys.md`, "The record").

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::journey::Result;

/// The record folder of one run of one journey.
pub struct Record {
    pub dir: PathBuf,
    rows: Vec<String>,
}

impl Record {
    /// A record in `dir`. The folder is made if it does not exist.
    pub fn new(dir: &Path) -> Result<Record> {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        Ok(Record {
            dir: dir.to_path_buf(),
            rows: Vec::new(),
        })
    }

    /// The path of a file of the record.
    pub fn file(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    /// Writes a file of the record.
    pub fn write(&self, name: &str, text: &str) {
        let path = self.file(name);
        if let Err(e) = std::fs::write(&path, text) {
            eprintln!("{}: {e}", path.display());
        }
    }

    /// One row of `steps.md`: the step, its result, and its time.
    pub fn step(&mut self, number: usize, name: &str, outcome: &Result<String>, took: Duration) {
        let result = match outcome {
            Ok(detail) if detail.is_empty() => "ok".to_owned(),
            Ok(detail) => format!("ok: {detail}"),
            Err(reason) => format!("**FAIL**: {reason}"),
        };
        self.rows.push(format!(
            "| {number} | {} | {} | {:.1} s |",
            cell(name),
            cell(&result),
            took.as_secs_f64()
        ));
    }

    /// Writes `steps.md` with its title line.
    pub fn finish(&self, title: &str) {
        let mut text = format!("# {title}\n\n| # | Step | Result | Time |\n|---|---|---|---|\n");
        for row in &self.rows {
            text.push_str(row);
            text.push('\n');
        }
        self.write("steps.md", &text);
    }

    /// Copies a file or a folder into the record, if it exists.
    pub fn copy(&self, from: &Path, name: &str) {
        if from.is_dir() {
            let Ok(list) = std::fs::read_dir(from) else {
                return;
            };
            let into = self.file(name);
            let _ = std::fs::create_dir_all(&into);
            for entry in list.flatten() {
                let _ = std::fs::copy(entry.path(), into.join(entry.file_name()));
            }
        } else if from.is_file() {
            let _ = std::fs::copy(from, self.file(name));
        }
    }
}

/// The text of a cell of a Markdown table: one line, without a bar.
fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}
