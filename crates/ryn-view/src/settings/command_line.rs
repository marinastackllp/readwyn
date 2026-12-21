//! The group "Command line" of Settings › Libraries on a Mac: the command-line program
//! `readwyn-cli` and its link on the `PATH` (`SettingsLibrariesCommandLine.dc.html`,
//! `SettingsLibrariesCommandLineStore.dc.html`, `docs/engine/cli.md`, "On the PATH of a Mac"),
//! and in the App Sandbox the folders that the program can use
//! (`SettingsLibrariesCommandLineFolders.dc.html`, `docs/engine/cli.md`, "In the App Sandbox").

use std::path::{Path, PathBuf};

use ryn_api::{ApiResult, Backend, CommandLine, CommandLineState};

/// The state of the group.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandLineGroup {
    /// The program of this app, or `None` where the group does not show (Linux, Windows, a
    /// build outside an app bundle).
    program: Option<CommandLine>,
    /// "Install…" waits for the password dialog of macOS.
    installing: bool,
    /// "Copy command" copied the command since the last load of the tab.
    copied: bool,
    /// The folders that the program can use, in the App Sandbox. `None` outside the sandbox.
    folders: Option<Vec<PathBuf>>,
    /// The message of an `access.json` that does not parse: the group shows it with
    /// "Reset…" in place of the list (`SettingsLibrariesCommandLineDamaged.dc.html`).
    damaged: Option<String>,
}

/// The group "Folders" of the program in the App Sandbox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownFolders {
    /// The line above the list.
    pub intro: String,
    pub rows: Vec<ShownFolder>,
    /// The message of an `access.json` that does not parse. The group then shows the
    /// message and "Reset…" in place of the list and of "Add Folder…"
    /// (`SettingsLibrariesCommandLineDamaged.dc.html`).
    pub damaged: Option<String>,
}

/// A folder of the list: its name, then its path in a muted line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownFolder {
    pub name: String,
    pub path: String,
    pub folder: PathBuf,
}

/// The button of the group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupAction {
    /// "Install…": the app makes the link with the password of an administrator.
    Install,
    /// "Copy command": the App Store build cannot ask for the password.
    Copy,
}

/// What the group draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownGroup {
    pub action: Option<GroupAction>,
    /// The command for Terminal, shown above "Copy command".
    pub command: Option<String>,
    /// The small muted line under the button, or the line of an installed program.
    pub note: String,
    pub installing: bool,
    pub copied: bool,
}

impl CommandLineGroup {
    /// The answer of [`ryn_api::calls::AppCalls::command_line`] of a load of the tab.
    pub fn apply(&mut self, program: Option<CommandLine>) {
        self.program = program;
        self.copied = false;
    }

    pub fn shown(&self) -> Option<ShownGroup> {
        let program = self.program.as_ref()?;
        let link = program.link.to_string_lossy();
        let folder = program
            .link
            .parent()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_default();
        let (action, command, note) = match (program.state, program.can_install) {
            (CommandLineState::Installed, _) => (
                None,
                None,
                ryn_text::text!("settings-command-line-installed").to_owned(),
            ),
            (_, false) => (
                Some(GroupAction::Copy),
                Some(program.command()),
                ryn_text::text!("settings-command-line-copy-note").to_owned(),
            ),
            (CommandLineState::Other, true) => (
                Some(GroupAction::Install),
                None,
                ryn_text::text!("settings-command-line-replace-note", link = link.as_ref()),
            ),
            (CommandLineState::Missing, true) => (
                Some(GroupAction::Install),
                None,
                ryn_text::text!(
                    "settings-command-line-install-note",
                    folder = folder.as_str()
                ),
            ),
        };
        Some(ShownGroup {
            action,
            command,
            note,
            installing: self.installing,
            copied: self.copied,
        })
    }

    /// The answer of [`ryn_api::calls::AppCalls::command_line_folders`] of a load of the tab:
    /// `None` outside the App Sandbox.
    pub fn apply_folders(&mut self, folders: Option<Vec<PathBuf>>) {
        self.folders = folders;
        self.damaged = None;
    }

    /// The answer of [`ryn_api::calls::AppCalls::command_line_folders`] of a load of the tab,
    /// with its error: `None` outside the App Sandbox. An `access.json` that does not parse
    /// (`ErrorMark::FileDoesNotParse`) keeps its message for the group. Another error shows
    /// the empty list: the group is a help, not a part of the libraries.
    pub fn apply_folders_load(&mut self, reply: Option<ApiResult<Vec<PathBuf>>>) {
        match reply {
            None => self.apply_folders(None),
            Some(Ok(folders)) => self.apply_folders(Some(folders)),
            Some(Err(error)) => {
                self.folders = Some(Vec::new());
                self.damaged = damaged_message(error);
            }
        }
    }

    /// The folders of the program, if the group shows and the app runs in the App Sandbox.
    pub fn shown_folders(&self) -> Option<ShownFolders> {
        self.program.as_ref()?;
        let folders = self.folders.as_ref()?;
        let rows = folders
            .iter()
            .map(|folder| ShownFolder {
                name: folder.file_name().map_or_else(
                    || folder.display().to_string(),
                    |n| n.to_string_lossy().into_owned(),
                ),
                path: folder.display().to_string(),
                folder: folder.clone(),
            })
            .collect();
        Some(ShownFolders {
            intro: ryn_text::text!("settings-command-line-folders-intro").to_owned(),
            rows: if self.damaged.is_some() {
                Vec::new()
            } else {
                rows
            },
            damaged: self.damaged.clone(),
        })
    }

    /// The reply of [`allow_folder`] or [`remove_folder`]: the new list, or the message of
    /// the error for the message line of the window. The list stays after an error. An
    /// `access.json` that does not parse shows in the group with "Reset…", not in the
    /// message line.
    pub fn apply_folders_reply(&mut self, reply: ApiResult<Vec<PathBuf>>) -> Option<String> {
        match reply {
            Ok(folders) => {
                self.apply_folders(Some(folders));
                None
            }
            Err(error) if error.mark == Some(ryn_api::ErrorMark::FileDoesNotParse) => {
                self.damaged = damaged_message(error);
                None
            }
            Err(error) => Some(error.message),
        }
    }

    /// "Install…": true if the install starts. It does not start twice, in the sandbox, or
    /// for an installed program.
    pub fn begin_install(&mut self) -> bool {
        let can = self
            .program
            .as_ref()
            .is_some_and(|p| p.can_install && p.state != CommandLineState::Installed);
        if !can || self.installing {
            return false;
        }
        self.installing = true;
        true
    }

    /// The reply of [`install`]. Returns the message of a failed install, for the message
    /// line of the window.
    pub fn apply_install(&mut self, reply: ApiResult<CommandLine>) -> Option<String> {
        self.installing = false;
        match reply {
            Ok(program) => {
                self.program = Some(program);
                None
            }
            Err(error) => Some(error.message),
        }
    }

    /// "Copy command": the text for the clipboard.
    pub fn copy(&mut self) -> Option<String> {
        let command = self.program.as_ref()?.command();
        self.copied = true;
        Some(command)
    }
}

/// The message of `error` if it is the error of a file that does not parse.
fn damaged_message(error: ryn_api::ApiError) -> Option<String> {
    (error.mark == Some(ryn_api::ErrorMark::FileDoesNotParse)).then_some(error.message)
}

/// "Add Folder…": allows `folder`, which the user chose in the folder dialog.
pub fn allow_folder(backend: &dyn Backend, folder: &Path) -> ApiResult<Vec<PathBuf>> {
    backend.allow_command_line_folder(folder)
}

/// "Remove" of a folder of the list.
pub fn remove_folder(backend: &dyn Backend, folder: &Path) -> ApiResult<Vec<PathBuf>> {
    backend.remove_command_line_folder(folder)
}

/// "Install…" off the UI thread: macOS shows its password dialog while it runs.
pub fn install(backend: &dyn Backend) -> ApiResult<CommandLine> {
    backend.install_command_line()
}

#[cfg(test)]
#[path = "command_line_tests.rs"]
mod tests;
