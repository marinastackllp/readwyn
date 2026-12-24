//! The program of a helper is a link to the program that the app carries: the core downloads and
//! writes nothing that runs.
//! Without a program, the system draws the badge of an app that cannot open over the icon.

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct IconFile {
    pub accent: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

impl IconFile {
    pub(crate) fn url(&self) -> String {
        format!("https://downloads.readwyn.com/icons/{}", self.sha256)
    }
}

const INFO_PLIST: &str = include_str!("../../../macos/icon-helper/Info.plist");

const PROGRAM: &str = "readwyn-icon";

const CAR: &str = "Contents/Resources/Assets.car";

/// Not UI text: the name of a folder.
const CONTENTS: &str = "Contents";

/// Not UI text: the name of a folder.
const MACOS: &str = "MacOS";

fn macos_folder(helper: &Path) -> PathBuf {
    helper.join(CONTENTS).join(MACOS)
}

const WORDS: downloads::Words = downloads::Words {
    gone: || text!("core-icon-gone"),
    what: "icon",
    // `Accent Icons/<helper>.new`.
    levels: 2,
};

static FETCH: Mutex<()> = Mutex::new(());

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

fn failed(action: &str, path: &Path, e: io::Error) -> String {
    match ryn_api::fault::Fault::of_io(path, &e) {
        Some(fault) => fault.message(),
        None => {
            log::warn!("the icon helper: cannot {action} {}: {e}", path.display());
            text!("core-icon-helper-not-made").to_owned()
        }
    }
}

fn complete(helper: &Path, accent: Accent, program: &Path) -> Result<(), String> {
    if !program.is_file() {
        log::warn!("the icon helper: no program at {}", program.display());
        return Err(text!("core-icon-no-program").to_owned());
    }
    // Each write reaches the disk with its folder: a power loss must not leave an empty Info.plist
    // or no link.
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
        match ryn_api::fs_retry::remove_file(&link) {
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

fn link_folder(helper: &Path) -> io::Result<()> {
    if !helper.is_dir() {
        return Err(io::Error::from(io::ErrorKind::NotFound));
    }
    ryn_api::fs_temp::make_folders(&macos_folder(helper), 2)
}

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

fn fetch(
    http: &dyn ryn_http::HttpClient,
    folder: &Path,
    accent: Accent,
    file: &IconFile,
    program: &Path,
) -> Result<PathBuf, String> {
    let _one = FETCH.lock();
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
    ryn_api::fs_temp::remove_folder(&helper).map_err(|e| failed("replace", &helper, e))?;
    ryn_api::fs_retry::rename(&new, &helper)
        .and_then(|()| ryn_api::fs_temp::sync_folder_checked(folder))
        .map_err(|e| failed("keep", &helper, e))?;
    Ok(helper)
}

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
