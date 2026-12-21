//! The accent icon helpers (`docs/storage.md`, "Accent icons"; `crates/ryn-ui/src/app_icon.rs`).
//!
//! On macOS 26 and later, the app shows the icon of an accent other than Cobalt through a small app
//! whose bundle icon is that icon: the system draws it in the current icon style. The app does not
//! carry these helpers. The core downloads the `Assets.car` of the accent from
//! downloads.readwyn.com, pinned by its size and its SHA-256 (`accent_icons_table.rs`), and makes
//! the helper in `<app support>/Accent Icons/`. The program of a helper is a link to the program
//! that the app carries (`Contents/Helpers/readwyn-icon`): the core downloads and writes nothing
//! that runs.
//!
//! A helper is ready when its `Assets.car` has the pinned size and SHA-256. A download goes into
//! `Readwyn <Accent>.app.new`, and the finished helper takes the name of the helper with one
//! rename.
//!
//! - The download uses the download code of the voices and the 3D library
//!   (`crates/ryn-host/src/downloads.rs`): the `.part` file, the check of the size and the
//!   SHA-256, the resume, and the wait after a 429. The core writes the Info.plist and the
//!   link before the rename. An older helper goes first in one durable step
//!   (`ryn_api::fs_temp::remove_folder`). The Info.plist goes through
//!   `ryn_api::fs_temp::replace`, and the folders of the link are synced, so a power loss does
//!   not leave a helper with an empty Info.plist or without its link. The folders of the link
//!   go only under the helper, which is there. The start of the core removes the temporary
//!   files that a stopped write left in `Contents` of each helper ([`sweep`]). One icon
//!   downloads at a time on this computer: the download holds the lock of
//!   `Accent Icons/download.lock`, so a second copy of the app waits and then finds the
//!   helper. An error of a fault of the computer gives the message of the fault.
//! - If the Info.plist of a helper differs from the template, or the link does not name the
//!   program of the app where the app is now (the app moved), the core writes them again.
//! - The program of every helper is the one program of the app,
//!   `Contents/Helpers/readwyn-icon` (`macos/icon-helper/main.c`). Without a program, the
//!   system draws the badge of an app that cannot open over the icon.
//! - `AppCalls::accent_icon` gives a helper that is ready and downloads nothing: the main
//!   thread asks it. `AppCalls::download_accent_icon` downloads and makes the helper, and
//!   returns at the end. Both calls belong to this computer and never go over the wire.
//! - When the app starts a download, and what it shows until the helper is ready:
//!   `crates/ryn-ui/src/app_icon.rs` (module doc, `downloads_icon`, `SETTLE_DELAYS`).

use ryn_text::text;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use parking_lot::Mutex;
use ryn_api::{Accent, ApiError, ApiResult, DictionaryState};

use ryn_host::Host;
use ryn_host::downloads::{self, End, Job};

/// The pinned icon of one accent on the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct IconFile {
    /// The accent id ([`Accent::id`]).
    pub accent: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

impl IconFile {
    /// The address of the file: the server names each file by the SHA-256 of its data, so the
    /// cache keeps it for a year (`docs/website/site.md`, "Hosting").
    pub(crate) fn url(&self) -> String {
        format!("https://downloads.readwyn.com/icons/{}", self.sha256)
    }
}

/// The Info.plist of a helper, with `@THEME@` (the accent id) and `@NAME@` (its label).
const INFO_PLIST: &str = include_str!("../../../macos/icon-helper/Info.plist");

/// The name of the program in `Contents/MacOS/` of a helper, and in `Contents/Helpers/` of the
/// app.
const PROGRAM: &str = "readwyn-icon";

/// The path of the icon in a helper.
const CAR: &str = "Contents/Resources/Assets.car";

/// The folder of the bundle in a helper. Not UI text: the name of a folder.
const CONTENTS: &str = "Contents";

/// The folder of the program in `Contents` of a helper. Not UI text: the name of a folder.
const MACOS: &str = "MacOS";

/// The folder of the link of the program in `helper`: `Contents/MacOS`.
fn macos_folder(helper: &Path) -> PathBuf {
    helper.join(CONTENTS).join(MACOS)
}

const WORDS: downloads::Words = downloads::Words {
    gone: || text!("core-icon-gone"),
    what: "icon",
    // `Accent Icons/<helper>.new`.
    levels: 2,
};

/// One download of an icon at a time: two downloads of one accent would write the same file.
static FETCH: Mutex<()> = Mutex::new(());

/// The pinned icons: the table of the app.
pub(crate) fn icons() -> &'static [IconFile] {
    crate::accent_icons_table::ICONS
}

fn file_of(accent: Accent) -> Option<&'static IconFile> {
    icons().iter().find(|f| f.accent == accent.id())
}

fn helper_name(accent: Accent) -> String {
    // Not UI text: the name of the folder of the helper on the disk.
    format!("Readwyn {}.app", accent.label())
}

fn info_plist(accent: Accent) -> String {
    INFO_PLIST
        .replace("@THEME@", accent.id())
        .replace("@NAME@", accent.label())
}

/// The error of a step of the helper: the message of the fault of the computer if the error
/// is one (`docs/storage.md`, "Faults of the computer"), else the message
/// `core-icon-helper-not-made`. The step (`action`, for example "write"), the path, and the
/// words of the system go to the log (`docs/ui/text.md`, "Messages of failure").
fn failed(action: &str, path: &Path, e: io::Error) -> String {
    match ryn_api::fault::Fault::of_io(path, &e) {
        Some(fault) => fault.message(),
        None => {
            log::warn!("the icon helper: cannot {action} {}: {e}", path.display());
            text!("core-icon-helper-not-made").to_owned()
        }
    }
}

/// Writes the Info.plist and the link to `program` of the helper in `helper`, if they are not
/// right. The app can move: the link then names the program where the app is now.
fn complete(helper: &Path, accent: Accent, program: &Path) -> Result<(), String> {
    if !program.is_file() {
        log::warn!("the icon helper: no program at {}", program.display());
        return Err(text!("core-icon-no-program").to_owned());
    }
    // Each write reaches the disk with its folder: a power loss after the helper is made does
    // not leave an empty Info.plist or no link (`docs/storage.md`, "Faults of the computer").
    let plist = helper.join(CONTENTS).join("Info.plist");
    let text = info_plist(accent);
    if fs::read_to_string(&plist).ok().as_deref() != Some(text.as_str()) {
        ryn_api::fs_temp::replace(&plist, text.as_bytes())
            .map_err(|e| failed("write", &plist, e))?;
    }
    let link = macos_folder(helper).join(PROGRAM);
    if fs::read_link(&link).ok().as_deref() != Some(program) {
        let folder = macos_folder(helper);
        link_folder(helper).map_err(|e| failed("make", &folder, e))?;
        match fs::remove_file(&link) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(failed("replace", &link, e)),
        }
        link_to(program, &link).map_err(|e| failed("link", &link, e))?;
        for synced in [folder.as_path(), helper.join(CONTENTS).as_path()] {
            ryn_api::fs_temp::sync_folder_checked(synced).map_err(|e| failed("link", &link, e))?;
        }
    }
    Ok(())
}

/// Makes the folder of the link of `helper` (`Contents/MacOS`), at most the two folders under
/// the helper. If the helper went away (an app folder that is gone), nothing is made
/// (`docs/storage.md`, "A folder that is gone").
fn link_folder(helper: &Path) -> io::Result<()> {
    if !helper.is_dir() {
        return Err(io::Error::from(io::ErrorKind::NotFound));
    }
    ryn_api::fs_temp::make_folders(&macos_folder(helper), 2)
}

/// Removes the temporary files that a stopped write left in the `Contents` folder of each
/// helper in `folder` (`Accent Icons` of the app folder): a write of an Info.plist that
/// stopped. Never a file of a process that runs. The core calls it at its start.
pub fn sweep(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            ryn_api::fs_temp::sweep(&entry.path().join(CONTENTS));
        }
    }
}

#[cfg(unix)]
fn link_to(program: &Path, link: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(program, link)
}

#[cfg(not(unix))]
fn link_to(_program: &Path, _link: &Path) -> io::Result<()> {
    // Not UI text: an error for developers; macOS and Linux have symbolic links.
    Err(io::Error::other("no symbolic links"))
}

/// The helper of `accent` in `folder`, if its icon has the size and the SHA-256 of `file`. An
/// icon is under 2 MB, so the check hashes it each time.
fn ready(
    folder: &Path,
    accent: Accent,
    file: &IconFile,
    program: &Path,
) -> Result<Option<PathBuf>, String> {
    let helper = folder.join(helper_name(accent));
    let car = helper.join(CAR);
    if !downloads::holds(&car, file.size, file.sha256, &AtomicBool::new(false)).unwrap_or(false) {
        return Ok(None);
    }
    complete(&helper, accent, program)?;
    Ok(Some(helper))
}

/// Downloads the icon of `file` if the helper of `accent` is not ready, and makes the helper.
fn fetch(
    http: &dyn ryn_http::HttpClient,
    folder: &Path,
    accent: Accent,
    file: &IconFile,
    program: &Path,
) -> Result<PathBuf, String> {
    let _one = FETCH.lock();
    // One download of the icons at a time on this computer: a second copy of the app waits
    // here, then finds the helper that the first copy made. The folder of the icons goes only
    // under the app folder, which is there.
    ryn_host::config::make_folders(folder, 1).map_err(|e| e.message)?;
    let _hold = downloads::hold(&folder.join(downloads::LOCK), &AtomicBool::new(false))?;
    if let Some(helper) = ready(folder, accent, file, program)? {
        return Ok(helper);
    }
    if !program.is_file() {
        log::warn!("the icon helper: no program at {}", program.display());
        return Err(text!("core-icon-no-program").to_owned());
    }
    let new = folder.join(format!("{}.new", helper_name(accent)));
    let wanted = downloads::Wanted {
        name: CAR.to_owned(),
        url: file.url(),
        size: file.size,
        sha256: file.sha256.to_owned(),
    };
    let job = Job {
        stop: Arc::new(AtomicBool::new(false)),
        state: Arc::new(Mutex::new(DictionaryState::NotDownloaded)),
    };
    match downloads::download(http, &[wanted], &new, &job, &WORDS)? {
        End::Done => {}
        End::Stopped => return Err(downloads::stopped(text!("core-icon-stopped"))),
    }
    complete(&new, accent, program)?;
    let helper = folder.join(helper_name(accent));
    // An older helper goes in one durable step; a stop leaves it whole or gone, and the start
    // deletes its renamed folder (`ryn_api::fs_temp::remove_folder`).
    ryn_api::fs_temp::remove_folder(&helper).map_err(|e| failed("replace", &helper, e))?;
    fs::rename(&new, &helper)
        .and_then(|()| ryn_api::fs_temp::sync_folder_checked(folder))
        .map_err(|e| failed("keep", &helper, e))?;
    Ok(helper)
}

/// The helper of `accent` if it is ready (`AppCalls::accent_icon`). It downloads nothing.
pub fn accent_icon_helper(
    host: &dyn Host,
    accent: Accent,
    program: &Path,
) -> ApiResult<Option<PathBuf>> {
    let Some(file) = file_of(accent) else {
        return Ok(None);
    };
    ready(&host.paths().accent_icons_folder(), accent, file, program).map_err(ApiError::other)
}

/// Downloads the icon of `accent` and makes its helper (`AppCalls::download_accent_icon`).
pub fn download_accent_icon_helper(
    host: &dyn Host,
    accent: Accent,
    program: &Path,
) -> ApiResult<PathBuf> {
    let file = file_of(accent)
        .ok_or_else(|| ApiError::invalid(text!("core-icon-of-the-app", accent = accent.label())))?;
    fetch(
        host.http().as_ref(),
        &host.paths().accent_icons_folder(),
        accent,
        file,
        program,
    )
    .map_err(ApiError::other)
}

#[cfg(test)]
#[path = "accent_icons_tests.rs"]
mod tests;
