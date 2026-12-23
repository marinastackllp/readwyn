use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// macOS has `/usr/local/bin` on the `PATH` of each shell (`/etc/paths`).
pub const LINK: &str = "/usr/local/bin/readwyn-cli";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CommandLineState {
    Installed,
    Missing,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandLine {
    pub program: PathBuf,
    pub link: PathBuf,
    pub state: CommandLineState,
    pub can_install: bool,
}

impl CommandLine {
    pub fn command(&self) -> String {
        let folder = self
            .link
            .parent()
            .map_or_else(String::new, |f| shell_word(&f.to_string_lossy()));
        format!(
            // Not UI text: a command of the shell.
            "sudo mkdir -p {folder} && sudo ln -sf {} {}",
            shell_word(&self.program.to_string_lossy()),
            shell_word(&self.link.to_string_lossy()),
        )
    }
}

pub fn shell_word(text: &str) -> String {
    let safe = !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "/._-+:@%".contains(c));
    if safe {
        text.to_owned()
    } else {
        format!("'{}'", text.replace('\'', r"'\''"))
    }
}

#[cfg(test)]
#[path = "command_line_tests.rs"]
mod tests;
