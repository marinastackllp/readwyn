//! The mark of an import from calibre that has not ended, in the identity file of its new
//! library (`LibraryFile::importing`), and the undo of an import whose process stopped, at the
//! start of the core.

use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::{ApiResult, LibraryId};
use ryn_host::config::io_error;
use ryn_host::library_file::{LIBRARY_FILE, LibraryFile, remove_import_mark};

use crate::AddHost;

/// Whether the library in `data_folder` has the mark of an import that has not ended and
/// whose process no longer runs (`ryn_api::fs_temp::process_runs`). A mark without a
/// process counts as stopped. The import of a process that runs (a
/// second copy of the app) is no stopped import.
pub fn import_stopped(data_folder: &Path) -> bool {
    fs::read(data_folder.join(LIBRARY_FILE))
        .ok()
        .and_then(|bytes| LibraryFile::parse(&bytes))
        .is_some_and(|file| {
            file.importing && !file.importer.is_some_and(ryn_api::fs_temp::process_runs)
        })
}

/// Whether the library in `data_folder` has the mark of an import of another process that
/// runs (`ryn_api::fs_temp::process_runs`). That process imports into the library, or it is
/// another program that got the same process ID after the importer stopped: the start
/// cannot tell (`undo_unfinished_imports`).
pub fn import_of_another_process(data_folder: &Path) -> bool {
    fs::read(data_folder.join(LIBRARY_FILE))
        .ok()
        .and_then(|bytes| LibraryFile::parse(&bytes))
        .is_some_and(|file| {
            file.importing
                && file.importer.is_some_and(|pid| {
                    pid != std::process::id() && ryn_api::fs_temp::process_runs(pid)
                })
        })
}

/// Whether the library in `data_folder` has the mark of an import that has not ended, of
/// any process. An import that another process handed over keeps the mark
/// (`spawn_import`). No identity file, or one that is damaged, is no mark. A file that
/// does not read is the error with its fault: the mark is not known then.
pub fn import_marked(data_folder: &Path) -> ApiResult<bool> {
    let path = data_folder.join(LIBRARY_FILE);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(io_error(&path, error)),
    };
    Ok(LibraryFile::parse(&bytes).is_some_and(|file| file.importing))
}

impl dyn AddHost + '_ {
    /// Removes the mark of an import that ended in this process, or that the user stopped, from
    /// the library `library` (`LibraryFile::importing`): the books that arrived stay, and the
    /// next start does not undo the import. A library that is gone has no mark to remove. If
    /// the write fails, the mark goes before the next change of the library
    /// ([`remove_import_mark`]).
    pub fn clear_import_mark(&self, library: &LibraryId) {
        if let Ok(info) = self.library(library) {
            let _ = remove_import_mark(&info.data_folder, library);
        }
    }

    /// Removes each new library whose import from calibre did not end: its process stopped
    /// (a power loss, a kill). The import is undone, and the user can import again
    /// (`LibraryFile::importing`). A folder of such a library that the registry does
    /// not name yet goes too. A library without the mark never goes.
    ///
    /// Only the process that takes the libraries runs it (`Core::hold_libraries` of
    /// `ryn-core`), never the start of a core: each command of `readwyn-cli`, and the app next
    /// to the background server, make a core of their own while another process holds the
    /// libraries and imports. Such a core saw the import of a process that runs and removed
    /// its mark, so a kill of that process later kept the half library.
    ///
    /// The undo goes by the list of libraries on disk: the process that held the libraries
    /// before may have made a library since this core read the list. If the list does not
    /// read, nothing goes, and `Core::ensure_a_library` gives the error.
    ///
    /// An import that waits in `jobs-to-continue.json` never goes: the process that handed
    /// it over can end before the process that takes the libraries starts, and that process
    /// goes on with the import (`Core::continue_handed_jobs`). If the list does not read, no
    /// library of the registry goes: the start cannot tell which imports wait.
    ///
    /// A library of the registry whose mark names another process that runs stays, and loses
    /// its mark ([`import_of_another_process`]): that process can be another program
    /// that got the process ID of a stopped importer. So a later start never removes the
    /// library, and the books that arrived stay also if that process stops. The importer
    /// writes no mark again, and its end keeps the library as it is.
    pub fn undo_unfinished_imports(&self) {
        if let Err(error) = self.read_libraries_again() {
            log::warn!("the imports that did not end stay: {}", error.message);
            return;
        }
        let waiting = self.handed_import_libraries();
        let kept: Vec<(LibraryId, PathBuf)> = self
            .registered_libraries()
            .iter()
            .filter(|l| {
                waiting
                    .as_ref()
                    .is_ok_and(|waiting| !waiting.contains(&l.id))
                    && import_of_another_process(&l.data_folder)
            })
            .map(|l| (l.id.clone(), l.data_folder.clone()))
            .collect();
        for (id, folder) in &kept {
            // A mark that does not go stays, and this start removes nothing. The mark goes
            // before the next change of the library, or the next start tries again.
            let _ = remove_import_mark(folder, id);
        }
        let marked: Vec<LibraryId> = self
            .registered_libraries()
            .iter()
            .filter(|l| {
                waiting
                    .as_ref()
                    .is_ok_and(|waiting| !waiting.contains(&l.id))
                    && import_stopped(&l.data_folder)
            })
            .map(|l| l.id.clone())
            .collect();
        for id in &marked {
            self.remove_unfinished_library(id);
        }
        // The data folder of an entry that does not read is the folder of a library too: a
        // newer version of the app opens it again.
        let registered: Vec<PathBuf> = self.registered_folders();
        let Ok(entries) = fs::read_dir(&self.paths().libraries_root) else {
            return;
        };
        for entry in entries.flatten() {
            let folder = entry.path();
            if registered.contains(&folder) {
                continue;
            }
            // The new folder of a library that a process makes (`create_library_marked`): it
            // stays while that process runs, also while it is empty, and goes if the process
            // stopped.
            if let Some(pid) =
                ryn_api::fs_temp::temporary_process(&entry.file_name().to_string_lossy())
            {
                if !ryn_api::fs_temp::process_runs(pid)
                    && entry.file_type().is_ok_and(|t| t.is_dir())
                {
                    let _ = fs::remove_dir_all(&folder);
                }
                continue;
            }
            if import_stopped(&folder) {
                let _ = fs::remove_dir_all(&folder);
            } else if !folder.join(LIBRARY_FILE).exists() {
                // A library whose creation stopped before its identity file: the temporary
                // files of a stopped process go, then the folder if it is empty.
                ryn_api::fs_temp::sweep(&folder);
                let _ = fs::remove_dir(&folder);
            }
        }
    }
}

#[cfg(test)]
#[path = "import_marks_of_a_running_process_tests.rs"]
mod of_a_running_process_tests;

#[cfg(test)]
#[path = "import_marks_faults_tests.rs"]
mod faults_tests;
