//! On Linux, without a start folder that exists, GTK opens the chooser on an empty view of the
//! recent files.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Chooser {
    Export,
    Books,
    Images,
    Fonts,
    Downloaded,
    SaveImage,
}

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

pub(crate) fn chooser_start_folder(chooser: Chooser, last: Option<&Path>) -> PathBuf {
    let env = |name: &str| std::env::var_os(name);
    let user_dirs = user_dirs_file(&env).and_then(|file| std::fs::read_to_string(file).ok());
    start_folder(chooser, last, &env, user_dirs.as_deref(), &|folder| {
        folder.is_dir()
    })
}

pub(crate) fn folder_of(files: &[PathBuf]) -> Option<PathBuf> {
    files.first()?.parent().map(Path::to_path_buf)
}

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

fn home(env: &dyn Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    env("HOME")
        .or_else(|| env("USERPROFILE"))
        .filter(|home| !home.is_empty())
        .map(PathBuf::from)
        .map(|home| outside_the_container(&home).unwrap_or(home))
}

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

pub(crate) fn user_dirs_file(env: &dyn Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let config = env("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|folder| folder.has_root())
        .or_else(|| home(env).map(|home| home.join(".config")))?;
    Some(config.join("user-dirs.dirs"))
}

/// In `user-dirs.dirs`, a line with the home folder alone turns the folder off.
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
