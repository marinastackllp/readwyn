use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::{ApiResult, LibraryId};
use ryn_host::config::io_error;
use ryn_host::library_file::{LIBRARY_FILE, LibraryFile, read_library_file, remove_import_mark};

use crate::AddHost;

pub fn import_stopped(data_folder: &Path) -> bool {
    read_library_file(data_folder)
        .ok()
        .and_then(|bytes| LibraryFile::parse(&bytes))
        .is_some_and(|file| {
            file.importing && !file.importer.is_some_and(ryn_api::fs_temp::process_runs)
        })
}

pub fn import_of_another_process(data_folder: &Path) -> bool {
    read_library_file(data_folder)
        .ok()
        .and_then(|bytes| LibraryFile::parse(&bytes))
        .is_some_and(|file| {
            file.importing
                && file.importer.is_some_and(|pid| {
                    pid != std::process::id() && ryn_api::fs_temp::process_runs(pid)
                })
        })
}

pub fn import_marked(data_folder: &Path) -> ApiResult<bool> {
    let bytes = match read_library_file(data_folder) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(io_error(&data_folder.join(LIBRARY_FILE), error)),
    };
    Ok(LibraryFile::parse(&bytes).is_some_and(|file| file.importing))
}

impl dyn AddHost + '_ {
    pub fn clear_import_mark(&self, library: &LibraryId) {
        if let Ok(info) = self.library(library) {
            let _ = remove_import_mark(&info.data_folder, library);
        }
    }

    /// Only the process that takes the libraries runs it, never the start of a core: `readwyn-cli`
    /// makes a core of its own while another process imports.
    /// A mark can name another program that got the process ID of a stopped importer. The library
    /// then stays and loses its mark, so a later start never removes it.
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
        let registered: Vec<PathBuf> = self.registered_folders();
        let Ok(entries) = fs::read_dir(&self.paths().libraries_root) else {
            return;
        };
        for entry in entries.flatten() {
            let folder = entry.path();
            if registered.contains(&folder) {
                continue;
            }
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

#[cfg(test)]
#[path = "import_marks_byte_order_mark_tests.rs"]
mod byte_order_mark_tests;
