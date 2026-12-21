//! The folder in which the file chooser of a path prompt opens. On Linux the chooser of the
//! portal opens in the start folder of the prompt; without one, GTK opened on an empty view
//! of the recent files. The chooser of an export of the Notebook opened in the folder
//! Documents of the home folder, also where that folder did not exist, and a screen reader
//! did not say the folder (`docs/ui/accessibility.md`, "The robots"). A
//! chooser now opens in the first folder that exists: the folder of the last choice of the
//! same prompt, the folders of the desktop that fit what the prompt asks for, and the home
//! folder.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// What a path prompt asks for. It gives the folders of the desktop in which the chooser
/// can open, the best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Chooser {
    /// The file of an export of the Notebook: Documents, then Downloads.
    Export,
    /// Book files for "Add books": Downloads, then Documents.
    Books,
    /// An image for a cover or a spine: Pictures, then Downloads.
    Images,
    /// Font files for the reader: Downloads.
    Fonts,
    /// A file that the user downloaded, such as the library export of Goodreads:
    /// Downloads, then Documents.
    Downloaded,
    /// The save panel of an image ("Save as image…" of year in review): Pictures.
    SaveImage,
}

/// A folder of the desktop: its key in `user-dirs.dirs` and in the environment, and its
/// name in the home folder.
#[derive(Debug, Clone, Copy)]
struct Desktop {
    key: &'static str,
    name: &'static str,
}

// Not UI text: the name of a folder of the home folder.
const DOCUMENTS: Desktop = Desktop {
    key: "XDG_DOCUMENTS_DIR",
    name: "Documents",
};
// Not UI text: the name of a folder of the home folder.
const DOWNLOADS: Desktop = Desktop {
    key: "XDG_DOWNLOAD_DIR",
    name: "Downloads",
};
// Not UI text: the name of a folder of the home folder.
const PICTURES: Desktop = Desktop {
    key: "XDG_PICTURES_DIR",
    name: "Pictures",
};

impl Chooser {
    fn folders(self) -> &'static [Desktop] {
        match self {
            Chooser::Export => &[DOCUMENTS, DOWNLOADS],
            Chooser::Books => &[DOWNLOADS, DOCUMENTS],
            Chooser::Images => &[PICTURES, DOWNLOADS],
            Chooser::Fonts => &[DOWNLOADS],
            Chooser::Downloaded => &[DOWNLOADS, DOCUMENTS],
            Chooser::SaveImage => &[PICTURES],
        }
    }
}

/// The folder in which `chooser` opens on this machine. `last` is the folder of the last
/// choice of the same prompt in this window.
pub(crate) fn chooser_start_folder(chooser: Chooser, last: Option<&Path>) -> PathBuf {
    let env = |name: &str| std::env::var_os(name);
    let user_dirs = user_dirs_file(&env).and_then(|file| std::fs::read_to_string(file).ok());
    start_folder(chooser, last, &env, user_dirs.as_deref(), &|folder| {
        folder.is_dir()
    })
}

/// The folder of the files that a prompt gave: the next prompt opens there.
pub(crate) fn folder_of(files: &[PathBuf]) -> Option<PathBuf> {
    files.first()?.parent().map(Path::to_path_buf)
}

/// The first folder of [`candidates`] that `is_dir` accepts. Empty if none is: the chooser
/// then opens where the system wants.
pub(crate) fn start_folder(
    chooser: Chooser,
    last: Option<&Path>,
    env: &dyn Fn(&str) -> Option<OsString>,
    user_dirs: Option<&str>,
    is_dir: &dyn Fn(&Path) -> bool,
) -> PathBuf {
    candidates(chooser, last, env, user_dirs)
        .into_iter()
        .find(|folder| is_dir(folder))
        .unwrap_or_default()
}

/// The folders in which the chooser can open, the best first. `env` reads a variable of the
/// environment. `user_dirs` is the text of the file `user-dirs.dirs` of the desktop, if it
/// exists. For each folder of the desktop: its variable, its line of `user-dirs.dirs`, and
/// its name in the home folder.
fn candidates(
    chooser: Chooser,
    last: Option<&Path>,
    env: &dyn Fn(&str) -> Option<OsString>,
    user_dirs: Option<&str>,
) -> Vec<PathBuf> {
    let home = home(env);
    let mut folders: Vec<PathBuf> = last.map(Path::to_path_buf).into_iter().collect();
    for desktop in chooser.folders() {
        if let Some(folder) = env(desktop.key)
            .map(PathBuf::from)
            .filter(|folder| folder.has_root())
        {
            folders.push(folder);
        }
        if let (Some(home), Some(text)) = (&home, user_dirs)
            && let Some(folder) = desktop_line(text, desktop.key, home)
        {
            folders.push(folder);
        }
        if let Some(home) = &home {
            folders.push(home.join(desktop.name));
        }
    }
    folders.extend(home);
    folders
}

/// The home folder of the user: `$HOME`, else the profile folder of Windows. In the App
/// Sandbox of macOS, `$HOME` is the container of the app
/// (`<home>/Library/Containers/<bundle id>/Data`): the home of the user is the folder that
/// holds its `Library`, so a panel does not open in the folders of the container.
fn home(env: &dyn Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    env("HOME")
        .or_else(|| env("USERPROFILE"))
        .filter(|home| !home.is_empty())
        .map(PathBuf::from)
        .map(|home| outside_the_container(&home).unwrap_or(home))
}

/// The home of the user that holds the container `home` of the App Sandbox, or `None` if
/// `home` is not such a container.
fn outside_the_container(home: &Path) -> Option<PathBuf> {
    let data = home;
    let app = data.parent()?;
    let containers = app.parent()?;
    let library = containers.parent()?;
    let is = |folder: &Path, name: &str| folder.file_name().is_some_and(|n| n == name);
    // Not UI text: the names of the folders of a container of macOS.
    (is(data, "Data") && is(containers, "Containers") && is(library, "Library"))
        .then(|| library.parent().map(Path::to_path_buf))
        .flatten()
}

/// The file of the folders of the desktop: `user-dirs.dirs` in `$XDG_CONFIG_HOME`, else in
/// `.config` of the home folder.
pub(crate) fn user_dirs_file(env: &dyn Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let config = env("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|folder| folder.has_root())
        .or_else(|| home(env).map(|home| home.join(".config")))?;
    Some(config.join("user-dirs.dirs"))
}

/// The folder of the line `KEY="…"` of `user-dirs.dirs`: a path that starts with `$HOME/`,
/// or an absolute path. A line of the home folder alone turns the folder off: None.
fn desktop_line(text: &str, key: &str, home: &Path) -> Option<PathBuf> {
    let value = text
        .lines()
        .map(str::trim)
        .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))?
        .trim()
        .trim_matches('"');
    let folder = match value.strip_prefix("$HOME") {
        Some(rest) => {
            let rest = rest.trim_start_matches('/');
            if rest.is_empty() {
                return None;
            }
            home.join(rest)
        }
        None => PathBuf::from(value),
    };
    folder.has_root().then_some(folder)
}

#[cfg(test)]
#[path = "start_folder_tests.rs"]
mod tests;
