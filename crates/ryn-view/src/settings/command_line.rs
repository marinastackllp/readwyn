use std::path::{Path, PathBuf};

use ryn_api::{ApiResult, Backend, CommandLine, CommandLineState};

use crate::reader::place::setting_not_saved;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandLineGroup {
    program: Option<CommandLine>,
    installing: bool,
    copied: bool,
    folders: Option<Vec<PathBuf>>,
    damaged: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownFolders {
    pub intro: String,
    pub rows: Vec<ShownFolder>,
    pub damaged: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownFolder {
    pub name: String,
    pub path: String,
    pub folder: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupAction {
    Install,
    Copy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownGroup {
    pub action: Option<GroupAction>,
    pub command: Option<String>,
    pub note: String,
    pub installing: bool,
    pub copied: bool,
}

impl CommandLineGroup {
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

    pub fn apply_folders(&mut self, folders: Option<Vec<PathBuf>>) {
        self.folders = folders;
        self.damaged = None;
    }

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
            Err(error) => Some(setting_not_saved(error).message),
        }
    }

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

    pub fn copy(&mut self) -> Option<String> {
        let command = self.program.as_ref()?.command();
        self.copied = true;
        Some(command)
    }
}

fn damaged_message(error: ryn_api::ApiError) -> Option<String> {
    (error.mark == Some(ryn_api::ErrorMark::FileDoesNotParse)).then_some(error.message)
}

pub fn allow_folder(backend: &dyn Backend, folder: &Path) -> ApiResult<Vec<PathBuf>> {
    backend.allow_command_line_folder(folder)
}

pub fn remove_folder(backend: &dyn Backend, folder: &Path) -> ApiResult<Vec<PathBuf>> {
    backend.remove_command_line_folder(folder)
}

/// Call it off the UI thread: macOS shows its password dialog while it runs.
pub fn install(backend: &dyn Backend) -> ApiResult<CommandLine> {
    backend.install_command_line()
}

#[cfg(test)]
#[path = "command_line_tests.rs"]
mod tests;
