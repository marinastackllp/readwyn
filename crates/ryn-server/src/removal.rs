//! The removal of a large folder without a wait (`docs/security.md`).

use std::fs;
use std::path::Path;
use std::thread;

/// The start of the name of a folder that a removal moved ([`remove_later`]).
const PREFIX: &str = ".removing-";

/// The name that [`remove_later`] gives the folder `path`:
/// `.removing-<pid>-<name>-<hex>`, with the ID of this process, so that a later caller
/// knows whether the removal can still run ([`removal_process`]). No name of an upload
/// folder or of a device copy starts with a dot. `None` if `path` has no name.
pub fn removal_name(path: &Path) -> Option<String> {
    let name = path.file_name()?;
    Some(format!(
        // Not UI text: the name of a folder that is being removed.
        "{PREFIX}{}-{}-{}",
        std::process::id(),
        name.to_string_lossy(),
        ryn_protocol::keys::random_hex(8)
    ))
}

/// True if `name` is the name of a folder that a removal moved ([`removal_name`]).
pub fn is_moved(name: &str) -> bool {
    name.starts_with(PREFIX)
}

/// The ID of the process that removes the folder `name` ([`removal_name`]), or `None` if
/// `name` is not the name of a moved folder.
pub fn removal_process(name: &str) -> Option<u32> {
    let (pid, _) = name.strip_prefix(PREFIX)?.split_once('-')?;
    pid.parse().ok()
}

/// Removes the folder `path` without a wait for its files: a rename in its parent folder
/// takes it off its path at once, and a thread of its own removes the files. The device
/// copy of a Kindle of 100,000 books took 7 s to remove on each side of a call of another
/// Mac. A folder that cannot be renamed, or a thread that
/// does not start, is removed on this thread. A missing folder is no error.
///
/// The moved folder has the name of [`removal_name`]. If the process ends before the
/// thread, the moved folder stays in the parent folder, and its name gives the process
/// that no longer runs.
pub fn remove_later(path: &Path) {
    let (Some(parent), Some(name)) = (path.parent(), removal_name(path)) else {
        let _ = fs::remove_dir_all(path);
        return;
    };
    let moved = parent.join(name);
    if fs::rename(path, &moved).is_err() {
        let _ = fs::remove_dir_all(path);
        return;
    }
    let removing = moved.clone();
    let started = thread::Builder::new()
        .name("ryn-remove".into())
        .spawn(move || {
            let _ = fs::remove_dir_all(&removing);
        });
    if started.is_err() {
        let _ = fs::remove_dir_all(&moved);
    }
}

#[cfg(test)]
#[path = "removal_tests.rs"]
mod tests;
