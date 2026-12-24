//! On Linux, without a start folder that exists, GTK opens the chooser on an empty view of the
//! recent files.

use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use futures::FutureExt as _;
use futures::channel::oneshot;
use futures::future::BoxFuture;
use gpui::{AsyncApp, Context, FutureExt as _, Global};
use parking_lot::Mutex;

const FOLDER_ANSWERS_WITHIN: Duration = Duration::from_secs(1);

struct FolderChecks {
    is_dir: fn(PathBuf) -> BoxFuture<'static, bool>,
    /// Not asked again: each check of a folder whose computer is away holds a thread of the pool.
    waiting: Arc<Mutex<HashSet<PathBuf>>>,
    asked: u64,
}

impl Default for FolderChecks {
    fn default() -> FolderChecks {
        FolderChecks {
            is_dir: |folder| async move { folder.is_dir() }.boxed(),
            waiting: Arc::default(),
            asked: 0,
        }
    }
}

impl Global for FolderChecks {}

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

pub(crate) fn in_start_folder<V: 'static>(
    chooser: Chooser,
    last: Option<&Path>,
    cx: &mut Context<V>,
    then: impl FnOnce(&mut V, PathBuf, &mut Context<V>) + 'static,
) {
    let last = last.map(Path::to_path_buf);
    let folders = move || {
        let env = |name: &str| std::env::var_os(name);
        let user_dirs = user_dirs_file(&env).and_then(|file| std::fs::read_to_string(file).ok());
        candidates(chooser, last.as_deref(), &env, user_dirs.as_deref())
    };
    in_first_folder(folders, cx, |view, folder, cx| {
        then(view, folder.unwrap_or_default(), cx)
    });
}

pub(crate) fn in_first_folder<V: 'static>(
    folders: impl FnOnce() -> Vec<PathBuf> + Send + 'static,
    cx: &mut Context<V>,
    then: impl FnOnce(&mut V, Option<PathBuf>, &mut Context<V>) + 'static,
) {
    let checks = cx.default_global::<FolderChecks>();
    checks.asked += 1;
    let asked = checks.asked;
    cx.spawn(async move |this, cx| {
        let folders = cx
            .background_executor()
            .spawn(async move { folders() })
            .await;
        let mut first = None;
        for folder in folders {
            if answers(&folder, cx).await {
                first = Some(folder);
                break;
            }
        }
        let _ = this.update(cx, |view, cx| {
            // A second click during the wait opens no second chooser.
            if cx.global::<FolderChecks>().asked == asked {
                then(view, first, cx);
            }
        });
    })
    .detach();
}

async fn answers(folder: &Path, cx: &mut AsyncApp) -> bool {
    let Ok((is_dir, waiting)) =
        cx.read_global(|checks: &FolderChecks, _| (checks.is_dir, checks.waiting.clone()))
    else {
        return false;
    };
    if !waiting.lock().insert(folder.to_path_buf()) {
        return false;
    }
    let (send, answer) = oneshot::channel();
    let asked = folder.to_path_buf();
    let executor = cx.background_executor().clone();
    executor
        .spawn(async move {
            let found = is_dir(asked.clone()).await;
            waiting.lock().remove(&asked);
            let _ = send.send(found);
        })
        .detach();
    matches!(
        answer.with_timeout(FOLDER_ANSWERS_WITHIN, &executor).await,
        Ok(Ok(true))
    )
}

pub(crate) fn folder_of(files: &[PathBuf]) -> Option<PathBuf> {
    files.first()?.parent().map(Path::to_path_buf)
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
