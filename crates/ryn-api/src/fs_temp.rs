//! Files that the app replaces in one step, and the temporary files that a stopped step
//! leaves.
//!
//! A replace writes a temporary file beside the file, makes it durable, and renames it over
//! the file: a reader sees the old file or the new file, never a part of one. The name of a
//! temporary file holds the ID of the process that writes it. If the process stops (a power
//! loss, a kill), the file stays; the next start removes the temporary files of each
//! process that no longer runs ([`sweep`]), and never the files of a process that runs (the
//! app and its background server write at the same time).

use std::fs;
use std::io::{self, Read as _, Seek as _, Write as _};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

/// The name of a new temporary file for the file `name`: `.<name>.<pid>-<n>.tmp`. It holds
/// the whole name, because `ryn_mtp` reads the name of an old file back from it.
pub fn temporary_name(name: &str) -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    format!(".{name}.{}-{n}{nanos:x}.tmp", std::process::id())
}

/// [`temporary_name`] of the file `name`, which can itself have the 255 bytes that a file
/// system allows: a long name is cut, so that the longer temporary name fits too.
pub fn fitting_temporary_name(name: &std::ffi::OsStr) -> String {
    temporary_name(&ryn_parse::cut::cut_text(&name.to_string_lossy(), 200))
}

/// The ID of the process that wrote a temporary file, from its name: `.<name>.<pid>-<x>.tmp`
/// ([`temporary_name`]) or `.tmp-<pid>-<n>` (a blob that the blob store writes).
pub fn temporary_process(name: &str) -> Option<u32> {
    if let Some(rest) = name.strip_prefix(".tmp-") {
        return rest.split('-').next()?.parse().ok();
    }
    let inner = name.strip_prefix('.')?.strip_suffix(".tmp")?;
    let (_, last) = inner.rsplit_once('.')?;
    let (pid, unique) = last.split_once('-')?;
    if unique.is_empty() || !unique.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    pid.parse().ok()
}

/// Whether the process `pid` runs. On Unix, `kill(pid, 0)` tells it. On Windows,
/// `OpenProcess` and `GetExitCodeProcess` tell it: if no process has the ID, or its exit
/// code is not `STILL_ACTIVE`, it no longer runs. Where the system cannot tell (the process
/// of another user), it runs.
pub fn process_runs(pid: u32) -> bool {
    if pid == std::process::id() {
        return true;
    }
    #[cfg(unix)]
    {
        let Ok(pid) = libc::pid_t::try_from(pid) else {
            return false;
        };
        // SAFETY: signal 0 only checks that the process exists.
        let result = unsafe { libc::kill(pid, 0) };
        result == 0 || io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
    }
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::{CloseHandle, ERROR_INVALID_PARAMETER, STILL_ACTIVE};
        use windows::Win32::System::Threading::{
            GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
        };
        // SAFETY: the handle is closed below.
        let process = match unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) } {
            Ok(process) => process,
            // No process has the ID. Another error (the process of another user) cannot
            // tell: the process runs.
            Err(error) => return error.code() != ERROR_INVALID_PARAMETER.to_hresult(),
        };
        let mut code = 0u32;
        // SAFETY: `process` is open for the call.
        let read = unsafe { GetExitCodeProcess(process, &mut code) };
        // A code that does not read cannot tell: the process runs.
        let running = read.is_err() || code == STILL_ACTIVE.0 as u32;
        // SAFETY: `process` is open and only this function holds it.
        let _ = unsafe { CloseHandle(process) };
        running
    }
    #[cfg(not(any(unix, windows)))]
    {
        true
    }
}

/// Removes the temporary files in `dir` (not in its subfolders) whose process no longer
/// runs. Gives the number of files that it removed. A folder that does not read removes
/// nothing. It never removes a file of a process that runs, because the app and its
/// background server write at the same time. The rule of a stopped import
/// and the crash reports of Windows use the same test of a process ([`process_runs`]).
pub fn sweep(dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut removed = 0;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(pid) = temporary_process(&name) else {
            continue;
        };
        if process_runs(pid) || !entry.file_type().is_ok_and(|t| t.is_file()) {
            continue;
        }
        if crate::fs_retry::remove_file(&entry.path()).is_ok() {
            removed += 1;
        }
    }
    removed
}

/// True if the file `path` is a regular file, not a link, that holds `contents`. A file that
/// does not read holds nothing. A file whose name gives its content (a hash) needs no write
/// if this is true. If it is false, a [`replace`] with `contents` loses no content.
pub fn holds(path: &Path, contents: &[u8]) -> bool {
    let read = || -> io::Result<bool> {
        let mut options = crate::fs_open::no_follow();
        options.read(true);
        let file = crate::fs_open::open(&options, path)?;
        let metadata = file.metadata()?;
        let length = contents.len() as u64;
        if !metadata.is_file() || metadata.len() != length {
            return Ok(false);
        }
        let mut held = Vec::with_capacity(contents.len());
        file.take(length).read_to_end(&mut held)?;
        Ok(held == contents)
    };
    read().unwrap_or(false)
}

/// Replaces the file `path` with `contents` in one step: a temporary file beside it, its
/// sync, a rename over the file, then a sync of the folder. The folder must exist. On an
/// error before the rename the temporary file goes, and the file stays as it was. An error
/// of the sync of the folder fails the call: the file can be the old or the new file. A
/// file system that cannot sync a folder keeps its names, and the call works.
///
/// The files of the app folder, of `ryn-server`, and of `ryn-client`, the commit file of
/// compaction, the index of the thumbnails of covers, the pages of a comic, and the found
/// covers go through it.
pub fn replace(path: &Path, contents: &[u8]) -> io::Result<()> {
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            // Not UI text: an error for developers: the callers give a file in a folder.
            "the path is not a file in a folder",
        ));
    };
    let temp = parent.join(fitting_temporary_name(name));
    let written = (|| -> io::Result<()> {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        file.write_all(contents)?;
        file.sync_all()
    })();
    if let Err(e) = written.and_then(|()| crate::fs_retry::rename(&temp, path)) {
        let _ = fs::remove_file(&temp);
        return Err(e);
    }
    // The rename reaches the disk with the folder. An error of that sync (a disk error) can
    // lose the rename: the step fails, and the file can be as before. A file system that
    // cannot sync a folder keeps its names all the same.
    sync_folder_checked(parent)
}

/// Takes the lock of the lock file `path`, which it makes if it is missing, and waits while
/// another process holds it. The lock goes when the file drops, also at a stop of the
/// process. A file that several processes change through [`replace`] has its lock in a file
/// of its own beside it: the rename puts a new file at the path, and the lock of the old
/// file would not hold the new one.
///
/// `None` if the lock file does not open (its folder is gone, a disk that is full or
/// read-only) or the file system has no locks: the caller goes on with the lock of its own
/// process only, and its write gives its own fault. The lock file never makes a folder.
pub fn hold_lock(path: &Path) -> Option<fs::File> {
    fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .ok()
        .filter(|file| file.lock().is_ok())
}

/// Writes `contents` to `path`, a file that the user chose in a save dialog. It goes in one
/// step through [`replace`] where it can. The App Sandbox of macOS lets the app write the
/// chosen file only, not a temporary file beside it: if [`replace`] has no permission, the
/// file itself is written and synced (`write_in_place`). The temporary files that a stopped
/// save left in the folder go first ([`sweep`]): no start of the app sweeps a folder that
/// the user chose.
///
/// The export of the highlights and the save of a card image go through it.
pub fn replace_chosen(path: &Path, contents: &[u8]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        sweep(folder);
    }
    write_if_refused(replace(path, contents), path, contents)
}

/// The step of [`replace_chosen`] after `replaced`, the result of [`replace`]: if it had no
/// permission, writes the file itself ([`write_in_place`]).
fn write_if_refused(replaced: io::Result<()>, path: &Path, contents: &[u8]) -> io::Result<()> {
    match replaced {
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            write_in_place(path, contents)
        }
        other => other,
    }
}

/// Writes `contents` over the file `path` itself, for a place that lets the app make no other
/// file. The contents first go after the end of the old file and sync: a disk that is full or
/// gone fails there, and the old file gets its old length again. A new file goes. Only then
/// the contents go over the old file. A fault or a stop in that last, short step can leave a
/// mix of the two: without a second file, no write is one step.
fn write_in_place(path: &Path, contents: &[u8]) -> io::Result<()> {
    let is_new = matches!(path.try_exists(), Ok(false));
    let mut file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)?;
    let old = file.seek(io::SeekFrom::End(0))?;
    if let Err(e) = file.write_all(contents).and_then(|()| file.sync_all()) {
        let _ = file.set_len(old);
        if is_new {
            let _ = fs::remove_file(path);
        }
        return Err(e);
    }
    if old == 0 {
        return Ok(());
    }
    file.seek(io::SeekFrom::Start(0))?;
    file.write_all(contents)?;
    file.set_len(contents.len() as u64)?;
    file.sync_all()
}

/// Writes `contents` as the new file `path` in one step, and never replaces an entry: a
/// temporary file beside it, its sync, a rename that gives `AlreadyExists` if the name is
/// taken (`crate::fs_retry::rename_new`), then a sync of the folder. A reader sees no file or
/// the whole file. On an error before the rename the temporary file goes. An error of the
/// sync of the folder fails the call: the file can be there or not.
pub fn write_new(path: &Path, contents: &[u8]) -> io::Result<()> {
    write_new_with(path, contents, None)
}

/// [`write_new`] with the permissions `permissions`: on Unix the temporary file has them
/// from its creation ([`create_temporary`]), so the file never has wider permissions. A copy of a file that only its
/// owner reads stays so (`ryn_core::config::set_aside`).
pub fn write_new_with_permissions(
    path: &Path,
    contents: &[u8],
    permissions: fs::Permissions,
) -> io::Result<()> {
    write_new_with(path, contents, Some(permissions))
}

fn write_new_with(
    path: &Path,
    contents: &[u8],
    permissions: Option<fs::Permissions>,
) -> io::Result<()> {
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            // Not UI text: an error for developers: the callers give a file in a folder.
            "the path is not a file in a folder",
        ));
    };
    let temp = parent.join(fitting_temporary_name(name));
    let written = (|| -> io::Result<()> {
        let mut file = create_temporary(&temp, permissions.as_ref())?;
        file.write_all(contents)?;
        // Windows has only the mark "read only": a file with the mark takes it after the
        // write.
        #[cfg(not(unix))]
        if let Some(permissions) = permissions {
            file.set_permissions(permissions)?;
        }
        file.sync_all()
    })();
    if let Err(e) = written.and_then(|()| crate::fs_retry::rename_new(&temp, path)) {
        let _ = fs::remove_file(&temp);
        return Err(e);
    }
    sync_folder_checked(parent)
}

/// Creates the temporary file `temp` of [`write_new_with`], which must not be there. On Unix,
/// the file has `permissions` from its creation, before a byte goes in: the mode of the
/// creation, then the permissions again, because the umask of the process can narrow the
/// mode. So the copy of a file that only its owner reads is never open to other users.
fn create_temporary(temp: &Path, permissions: Option<&fs::Permissions>) -> io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    if let Some(permissions) = permissions {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        options.mode(permissions.mode());
    }
    let file = options.open(temp)?;
    #[cfg(unix)]
    if let Some(permissions) = permissions {
        file.set_permissions(permissions.clone())?;
    }
    #[cfg(not(unix))]
    let _ = permissions;
    Ok(file)
}

/// Removes the file `path` and syncs its folder, so that a power loss after the call does
/// not bring the file back. A step that records the removal (a log event) calls this
/// first.
pub fn remove(path: &Path) -> io::Result<()> {
    fs::remove_file(path)?;
    match path.parent() {
        Some(parent) => sync_folder_checked(parent),
        None => Ok(()),
    }
}

/// Removes the folder `folder` in one durable step: the folder gets a temporary name beside
/// it ([`temporary_name`]), the folder above is synced, and then the renamed folder is
/// deleted. A stop leaves the folder whole or gone, never a part of it; [`sweep_folders`]
/// deletes a renamed folder that a stop left. A folder that is not there is removed
/// already, but only if the folder above is there: if the folder above is gone, it went
/// away and comes back with it, and the error is "not found". If the sync fails, the call
/// fails: the removal can be lost.
pub fn remove_folder(folder: &Path) -> io::Result<()> {
    let parent = folder.parent().filter(|p| !p.as_os_str().is_empty());
    let (Some(parent), Some(name)) = (parent, folder.file_name()) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            // Not UI text: an error for developers: the callers give a folder in a folder.
            "the path is not a folder in a folder",
        ));
    };
    let removed = parent.join(temporary_name(&name.to_string_lossy()));
    match crate::fs_retry::rename(folder, &removed) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound && parent.is_dir() => {}
        Err(e) => return Err(e),
    }
    sync_folder_checked(parent)?;
    // The removal is on the disk now. A renamed folder that does not delete (a file in use
    // on Windows) goes at the next sweep.
    let _ = crate::fs_retry::remove_dir_all(&removed);
    Ok(())
}

/// Deletes the folders in `dir` that [`remove_folder`] renamed and a stop left: a folder
/// with a temporary name whose process no longer runs. Gives the number of folders that it
/// deleted. A folder that does not read deletes nothing.
pub fn sweep_folders(dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut removed = 0;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(pid) = temporary_process(&name) else {
            continue;
        };
        if process_runs(pid) || !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        if crate::fs_retry::remove_dir_all(&entry.path()).is_ok() {
            removed += 1;
        }
    }
    removed
}

/// Makes the folder `dir` and the missing folders above it, at most `levels` folders in all,
/// from the top down. If more folders are missing, a folder above them went away (a disk
/// that left, a folder that the user moved): nothing is made, and the error is "not found".
/// So a folder that is gone never gets a new, empty folder under its old name
/// (`docs/information/storage.md`, "Handle a fault").
///
/// It syncs the folder above each folder that it makes, so a power loss does not take a new
/// folder away under the files that a step writes in it. If that sync fails, the step fails
/// with the fault, and the folder stays, so that a probe of the folder finds the fault. A
/// later step that finds the folder does not sync the folder above it again: a sync is
/// costly, and a failed sync is a disk error that the user saw.
pub fn make_folders(dir: &Path, levels: usize) -> io::Result<()> {
    let mut missing = Vec::new();
    let mut at = dir;
    while !at.is_dir() {
        let parent = at.parent().filter(|p| !p.as_os_str().is_empty());
        let Some(parent) = parent.filter(|_| missing.len() < levels) else {
            return Err(io::Error::from(io::ErrorKind::NotFound));
        };
        missing.push(at);
        at = parent;
    }
    for folder in missing.into_iter().rev() {
        match fs::create_dir(folder) {
            // The new name reaches the disk with the folder above: a power loss does not take
            // the folder away under the files that a step writes in it. A sync that fails
            // fails the step with its error, and the folder stays: the caller finds the fault
            // with a probe of the folder (`ryn_device::mac_fault`), which needs the folder.
            Ok(()) => {
                if let Some(parent) = folder.parent() {
                    sync_folder_checked(parent)?;
                }
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists && folder.is_dir() => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

/// Syncs the folder `dir`, as [`sync_folder`], but gives the error of the sync. A step that
/// records a new or removed name (a log event) needs the name on the disk first. On Unix a
/// folder syncs; elsewhere a folder cannot be opened, and the call does nothing. A file
/// system that cannot sync a folder (`EINVAL`) keeps its names all the same.
pub fn sync_folder_checked(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        match fs::File::open(dir)?.sync_all() {
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::InvalidInput | io::ErrorKind::Unsupported
                ) =>
            {
                Ok(())
            }
            other => other,
        }
    }
    #[cfg(not(unix))]
    {
        let _ = dir;
        Ok(())
    }
}

/// Syncs the folder `dir`, so that its new, renamed, and removed names reach the disk. A
/// folder that cannot be opened or synced (some file systems, and Windows) is left as it
/// is: the names stay all the same.
pub fn sync_folder(dir: &Path) {
    if let Ok(folder) = fs::File::open(dir) {
        let _ = folder.sync_all();
    }
}

#[cfg(test)]
#[path = "fs_temp_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "fs_temp_remove_folder_tests.rs"]
mod remove_folder_tests;

#[cfg(test)]
#[path = "fs_temp_holds_tests.rs"]
mod holds_tests;

#[cfg(all(test, unix))]
#[path = "fs_temp_refused_tests.rs"]
mod refused_tests;
