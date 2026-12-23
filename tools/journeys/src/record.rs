use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::journey::Result;

pub struct Record {
    pub dir: PathBuf,
    rows: Vec<String>,
}

impl Record {
    pub fn new(dir: &Path) -> Result<Record> {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        Ok(Record {
            dir: dir.to_path_buf(),
            rows: Vec::new(),
        })
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    pub fn write(&self, name: &str, text: &str) {
        let path = self.file(name);
        if let Err(e) = std::fs::write(&path, text) {
            eprintln!("{}: {e}", path.display());
        }
    }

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

    pub fn finish(&self, title: &str) {
        let mut text = format!("# {title}\n\n| # | Step | Result | Time |\n|---|---|---|---|\n");
        for row in &self.rows {
            text.push_str(row);
            text.push('\n');
        }
        self.write("steps.md", &text);
    }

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

fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}
