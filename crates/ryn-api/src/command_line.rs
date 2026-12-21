//! The command-line program `readwyn-cli` on the `PATH` of a Mac (`docs/engine/cli.md`, "On the
//! PATH of a Mac"): the group "Command line" of Settings › Libraries
//! (`SettingsLibrariesCommandLine.dc.html`).
//!
//! The program is a link in the app, `Contents/Helpers/readwyn-cli`. Terminal finds it by
//! its name only through a second link in a folder of the `PATH`: [`LINK`]. The packages of
//! Linux and Windows put the program on the `PATH` themselves, so only a Mac has this group.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// The link that puts the program on the `PATH`. macOS has `/usr/local/bin` on the `PATH`
/// of each shell (`/etc/paths`), and only an administrator writes there.
pub const LINK: &str = "/usr/local/bin/readwyn-cli";

/// What [`LINK`] is now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CommandLineState {
    /// [`LINK`] leads to the program of this app.
    Installed,
    /// Nothing is at [`LINK`].
    Missing,
    /// Another file is at [`LINK`], for example a link to a copy of the app that moved or
    /// was deleted. "Install…" replaces it.
    Other,
}

/// The program of this app and its link on the `PATH`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandLine {
    /// `Contents/Helpers/readwyn-cli` of this app.
    pub program: PathBuf,
    /// [`LINK`].
    pub link: PathBuf,
    pub state: CommandLineState,
    /// False in the App Sandbox: the app cannot ask for the password of an administrator.
    /// The user then runs [`CommandLine::command`] in Terminal.
    pub can_install: bool,
}

impl CommandLine {
    /// The command that makes the link in Terminal: "Copy command" copies it.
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

/// `text` as one word of the shell: as it is if it has only safe characters, else in single
/// quotes, with each single quote as `'\''`.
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
