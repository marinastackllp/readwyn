use std::fs;
use std::io::{self, Read as _, Seek as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// It holds the whole name, because `ryn_mtp` reads the name of an old file back from it.
pub fn temporary_name(name: &str) -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    format!(".{name}.{}-{n}{nanos:x}.tmp", std::process::id())
}

pub fn fitting_temporary_name(name: &std::ffi::OsStr) -> String {
    temporary_name(&ryn_parse::cut::cut_text(&name.to_string_lossy(), 200))
}

/// `.<name>.<pid>-<x>.tmp` ([`temporary_name`]), or `.tmp-<pid>-<n>` of the blob store.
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

/// Where the system cannot tell (the process of another user), it runs.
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
            Err(error) => return error.code() != ERROR_INVALID_PARAMETER.to_hresult(),
        };
        let mut code = 0u32;
        // SAFETY: `process` is open for the call.
        let read = unsafe { GetExitCodeProcess(process, &mut code) };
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

/// The files that [`sweep`] removes.
pub fn stopped_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| {
            temporary_process(&entry.file_name().to_string_lossy())
                .is_some_and(|pid| !process_runs(pid))
                && entry.file_type().is_ok_and(|t| t.is_file())
        })
        .map(|entry| entry.path())
        .collect()
}

/// It never removes a file of a process that runs: the app and its background server write at the
/// same time.
pub fn sweep(dir: &Path) -> usize {
    stopped_files(dir)
        .iter()
        .filter(|path| crate::fs_retry::remove_file(path).is_ok())
        .count()
}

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

pub fn replace(path: &Path, contents: &[u8]) -> io::Result<()> {
    put(path, contents, fs::File::sync_all)?;
    // The rename reaches the disk with the folder: an error of this sync can lose it.
    path.parent().map_or(Ok(()), sync_folder_checked)
}

/// A power loss can leave a damaged file at the path: check it with [`holds`] before its next use.
pub fn replace_without_sync(path: &Path, contents: &[u8]) -> io::Result<()> {
    put(path, contents, |_| Ok(()))
}

fn put(path: &Path, contents: &[u8], sync: fn(&fs::File) -> io::Result<()>) -> io::Result<()> {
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
        sync(&file)
    })();
    written
        .and_then(|()| crate::fs_retry::rename(&temp, path))
        .inspect_err(|_| {
            let _ = fs::remove_file(&temp);
        })
}

/// A file that several processes change through [`replace`] has its lock in a file of its own: the
/// rename puts a new file at the path, and the lock of the old file would not hold the new one.
pub fn hold_lock(path: &Path) -> Option<fs::File> {
    lock_file(path).filter(|file| file.lock().is_ok())
}

/// `None` also if another process holds the lock now.
pub fn hold_free_lock(path: &Path) -> Option<fs::File> {
    lock_file(path).filter(|file| file.try_lock().is_ok())
}

fn lock_file(path: &Path) -> Option<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.create(true).truncate(false).write(true);
    options.open(path).ok()
}

/// The App Sandbox of macOS lets the app write the chosen file only, not a temporary file beside
/// it. No start of the app sweeps a folder that the user chose, so this call does.
pub fn replace_chosen(path: &Path, contents: &[u8]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        sweep(folder);
    }
    write_if_refused(replace(path, contents), path, contents)
}

fn write_if_refused(replaced: io::Result<()>, path: &Path, contents: &[u8]) -> io::Result<()> {
    match replaced {
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            write_in_place(path, contents)
        }
        other => other,
    }
}

/// The contents first go after the end of the old file: a disk that is full fails there, and the
/// old file gets its old length again.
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

pub fn write_new(path: &Path, contents: &[u8]) -> io::Result<()> {
    write_new_with(path, contents, None)
}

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
        // Windows has only the mark "read only": the file takes it after the write.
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

/// The mode of the creation keeps the file closed to other users from the start. The umask of the
/// process can narrow that mode, so the permissions are set again.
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

/// A write that was cut off (a full disk, a power loss) can leave a last line without its `\n`.
pub fn append_lines(file: &Path, mut lines: Vec<u8>) -> io::Result<()> {
    // Not `append`: on Windows, `set_len` fails on a file opened to append.
    let mut f = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(file)?;
    let start = f.seek(io::SeekFrom::End(0))?;
    if start > 0 {
        let mut last = [0u8; 1];
        f.seek(io::SeekFrom::End(-1))?;
        f.read_exact(&mut last)?;
        if last[0] != b'\n' {
            lines.insert(0, b'\n');
        }
        f.seek(io::SeekFrom::End(0))?;
    }
    let written = f.write_all(&lines).and_then(|()| f.sync_data());
    if written.is_err() {
        let _ = f.set_len(start).and_then(|()| f.sync_data());
    }
    written
}

/// The sync of the folder keeps a power loss from bringing the file back. A step that records the
/// removal (a log event) calls this first.
pub fn remove(path: &Path) -> io::Result<()> {
    crate::fs_retry::remove_file(path)?;
    match path.parent() {
        Some(parent) => sync_folder_checked(parent),
        None => Ok(()),
    }
}

/// After the rename, a stop leaves the folder whole or gone, never a part of it. If the folder
/// above is gone, it went away and can come back with this folder: the error is "not found".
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
    let _ = crate::fs_retry::remove_dir_all(&removed);
    Ok(())
}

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

/// If more than `levels` folders are missing, a folder above them went away (a disk that left, a
/// folder that the user moved): nothing is made.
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
            // If the sync fails, the folder stays: a probe of the folder then finds the fault.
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

/// A file system that cannot sync a folder (`EINVAL`) keeps its names all the same.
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
