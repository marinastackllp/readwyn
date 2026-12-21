//! The materials of the 3D library as a download (`docs/library/3d.md`, "Assets"): the files
//! of the tier of a library that this computer does not have yet, from the table of
//! `ryn_library3d::materials`. They belong to this computer, as the voices do.
//!
//! The download is the download of the voices (`ryn_host::downloads`): each file to
//! `<file>.part`, the check of the size and the SHA-256, and the resume with a range request.
//! A file is on this computer when it has its size and its SHA-256: the first check writes
//! its hash to `<file>.sha256`, so the app hashes each file once (`checked`). The folder is
//! `Paths::library3d_folder` ([`Materials::start_library_3d_materials`]).

use ryn_text::text;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use parking_lot::Mutex;
use ryn_api::fault::Fault;
use ryn_api::{ApiError, ApiResult, DictionaryState, Library3dMaterials};
use ryn_library3d::Tier;
use ryn_library3d::materials::{MaterialFile, MaterialSet, VERSION};

use ryn_host::Host;
use ryn_host::config::{self, Paths};
use ryn_host::downloads::{self, End, Job};

/// The download of the materials that goes on, or failed.
#[derive(Default)]
pub struct Materials {
    job: Arc<Mutex<Option<Job>>>,
}

/// The words of the errors of a download of the materials.
const WORDS: downloads::Words = downloads::Words {
    gone: || text!("core-materials-gone"),
    what: "materials",
    // `3D Library/<version>/<set>`.
    levels: 3,
};

/// The set of this computer: macOS reads the packed textures, Linux the sources.
fn here() -> MaterialSet {
    if cfg!(target_os = "macos") {
        MaterialSet::Mac
    } else {
        MaterialSet::Linux
    }
}

fn tier(id: &str) -> ApiResult<Tier> {
    Tier::from_id(id).ok_or_else(|| ApiError::invalid(text!("core-materials-no-tier", id = id)))
}

/// The note beside the material file at `path`: the SHA-256 that the app checked.
fn note_of(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".sha256");
    PathBuf::from(name)
}

/// The longest note that [`checked`] reads: a SHA-256 in hexadecimal has 64 bytes.
const MAX_NOTE: u64 = 128;

/// Whether the file is on this computer: it has its size and its SHA-256. The state checks
/// the hash of a file once: the check writes the note of the hash beside the file
/// ([`note_of`]), and a later check reads the note. A note of another hash (an earlier set)
/// does not count (`docs/security.md`). A download checks each file again under its lock.
/// An error of the file that is not a missing file is an error: the state of the materials
/// gives its message.
fn checked(folder: &Path, file: &MaterialFile) -> std::io::Result<bool> {
    checked_until(folder, file, &AtomicBool::new(false))
}

/// [`checked`], with a hash that `stop` ends with an error of kind `Interrupted`.
fn checked_until(folder: &Path, file: &MaterialFile, stop: &AtomicBool) -> std::io::Result<bool> {
    let path = folder.join(file.path);
    match std::fs::metadata(&path) {
        Ok(meta) if meta.is_file() && meta.len() == file.size => {}
        Ok(_) => return Ok(false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    }
    let note = note_of(&path);
    let mut noted = String::new();
    let read = std::fs::File::open(&note).and_then(|f| f.take(MAX_NOTE).read_to_string(&mut noted));
    if read.is_ok() && noted == file.sha256 {
        return Ok(true);
    }
    let checked = downloads::holds(&path, file.size, file.sha256, stop)?;
    if checked {
        // A note that is not written only costs a new check later.
        let _ = std::fs::write(&note, file.sha256);
    }
    Ok(checked)
}

/// The download of the material file `f`.
fn wanted(f: &MaterialFile) -> downloads::Wanted {
    downloads::Wanted {
        name: f.path.to_owned(),
        url: f.url(),
        size: f.size,
        sha256: f.sha256.to_owned(),
    }
}

/// The folder of the downloaded materials of this version and set.
fn materials_folder(paths: &Paths) -> PathBuf {
    paths.library3d_folder().join(VERSION).join(here().id())
}

impl Materials {
    /// The state of the materials (`Library3dCalls::library_3d_materials`).
    pub fn library_3d_materials_state(
        &self,
        host: &dyn Host,
        tier_id: Option<&str>,
    ) -> ApiResult<Library3dMaterials> {
        let paths = host.paths();
        let folder = materials_folder(paths);
        let set = here();
        // The first error of a file that does not read: the state gives its message, so the
        // materials do not look as if they were never downloaded (`docs/storage.md`, "Faults
        // of the computer").
        let mut error = None;
        let mut check = |f: &MaterialFile| match checked(&folder, f) {
            Ok(there) => there,
            Err(e) => {
                let path = folder.join(f.path);
                error.get_or_insert_with(|| {
                    downloads::disk(&path, &e, || text!("core-download-not-read").to_owned())
                });
                false
            }
        };
        let missing = match tier_id {
            Some(id) => {
                let tier = tier(id)?;
                set.tier_files(tier)
                    .filter(|f| !check(f))
                    .map(|f| f.size)
                    .sum()
            }
            None => 0,
        };
        let kept = set
            .files()
            .iter()
            .filter(|f| check(f))
            .map(|f| f.size)
            .sum();
        if !paths.app_support.is_dir() {
            error = Some(Fault::FolderGone.message());
        }
        let download = self
            .job
            .lock()
            .as_ref()
            .map(|job| job.state.lock().clone())
            .or_else(|| error.map(|message| DictionaryState::Failed { message }))
            .unwrap_or(DictionaryState::NotDownloaded);
        Ok(Library3dMaterials {
            folder: folder.to_string_lossy().into_owned(),
            missing,
            kept,
            download,
            accepted: config::Settings::load(paths).library_3d.materials,
        })
    }

    /// Starts the download of the materials of the tier `tier_id`
    /// (`Library3dCalls::download_library_3d_materials`). At its end, the download deletes the
    /// folders of the other versions in `3D Library`.
    pub fn start_library_3d_materials(&self, host: &dyn Host, tier_id: &str) -> ApiResult<()> {
        let tier = tier(tier_id)?;
        config::Settings::update(host.paths(), |stored| {
            stored.library_3d.materials = true;
            Ok(())
        })?;
        let mut slot = self.job.lock();
        if let Some(job) = slot.as_ref()
            && !matches!(*job.state.lock(), DictionaryState::Failed { .. })
        {
            return Ok(());
        }
        let folder = materials_folder(host.paths());
        let set = here();
        // The files that are not there. The work at the end checks the whole tier again
        // under the lock: a removal can take the files that this start found.
        let tier_files: Vec<&'static MaterialFile> = set.tier_files(tier).collect();
        let files: Vec<downloads::Wanted> = tier_files
            .iter()
            .filter(|f| !checked(&folder, f).unwrap_or(false))
            .map(|f| wanted(f))
            .collect();
        // A start whose files are all there runs the work at the end under the lock too.
        let job = Job {
            stop: Arc::new(AtomicBool::new(false)),
            state: Arc::new(Mutex::new(DictionaryState::Downloading {
                done: 0,
                total: Some(files.iter().map(|f| f.size).sum()),
                seconds_left: None,
            })),
        };
        *slot = Some(job.clone());
        drop(slot);
        let state = job.state.clone();
        let library = host.paths().library3d_folder();
        let paths = host.paths().clone();
        let http = host.http();
        let slot = self.job.clone();
        // The removal renames the whole folder `3D Library`: the lock is beside it.
        let lock = downloads::beside(&host.paths().library3d_folder());
        std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name("download 3D materials".to_owned())
            .spawn(move || {
                // At the end, under the lock of the download: the yes again, as a removal can
                // have saved "no" while this download waited for the lock; then the files of the
                // tier that the removal took download again, as the user asked for them last
                // (the bar of the download starts again for them); then the folders of the
                // earlier versions go. A file that does not read fails the download with the
                // message of the fault. A download that fails or stops after the yes keeps the
                // yes, as any failed download does; a download that stops before it changes
                // nothing.
                let result = downloads::download_then(
                    http.as_ref(),
                    &files,
                    &folder,
                    &lock,
                    &job,
                    &WORDS,
                    || {
                        if job.stop.load(Ordering::SeqCst) {
                            return Ok(());
                        }
                        // The yes first, as at the start: a check or a download of the files
                        // that fails keeps the yes of the user, as any failed download does.
                        config::Settings::update(&paths, |stored| {
                            stored.readable()?;
                            stored.library_3d.materials = true;
                            Ok(())
                        })
                        .map_err(|e| e.message)?;
                        let mut missing = Vec::new();
                        for f in &tier_files {
                            match checked_until(&folder, f, &job.stop) {
                                Ok(true) => {}
                                Ok(false) => missing.push(wanted(f)),
                                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {
                                    return Ok(());
                                }
                                Err(e) => {
                                    return Err(downloads::disk(&folder.join(f.path), &e, || {
                                        text!("core-download-not-read").to_owned()
                                    }));
                                }
                            }
                        }
                        if !missing.is_empty()
                            && downloads::transfer(http.as_ref(), &missing, &folder, &job, &WORDS)?
                                == End::Stopped
                        {
                            return Ok(());
                        }
                        if let Ok(entries) = std::fs::read_dir(&library) {
                            for entry in entries.flatten() {
                                let name = entry.file_name();
                                if name != VERSION && entry.file_type().is_ok_and(|t| t.is_dir()) {
                                    let _ = std::fs::remove_dir_all(entry.path());
                                }
                            }
                        }
                        Ok(())
                    },
                );
                let mut slot = slot.lock();
                if !slot
                    .as_ref()
                    .is_some_and(|j| Arc::ptr_eq(&j.stop, &job.stop))
                {
                    return;
                }
                match result {
                    Ok(End::Done | End::Stopped) => *slot = None,
                    Err(message) => *job.state.lock() = DictionaryState::Failed { message },
                }
            })
            .map_err(|e| {
                // A thread that does not start leaves a failed job, not a download that never
                // moves: the next start tries again.
                log::warn!("the thread of a download did not start: {e}");
                let message = text!("core-download-cannot-start").to_owned();
                *state.lock() = DictionaryState::Failed {
                    message: message.clone(),
                };
                ApiError::other(message)
            })?;
        Ok(())
    }

    /// Stops the download of the materials. The bytes so far stay.
    pub fn stop_library_3d_materials(&self) {
        if let Some(job) = self.job.lock().take() {
            job.stop.store(true, Ordering::SeqCst);
        }
    }

    /// Removes the materials from this computer, and the yes of the user
    /// (`Library3dCalls::remove_library_3d_materials`, "Remove…" of Settings › 3D library):
    /// the whole folder `3D Library`.
    pub fn remove_library_3d_materials_files(&self, host: &dyn Host) -> ApiResult<()> {
        self.stop_library_3d_materials();
        // A download of the materials (of this copy, which the stop ends, or of a second copy
        // of the app) ends first.
        let folder = host.paths().library3d_folder();
        let _hold =
            downloads::hold_for_removal(&downloads::beside(&folder)).map_err(ApiError::other)?;
        // Settings that do not read fail the removal: the defaults hold no yes, so the yes
        // in the file would stay without the materials.
        config::Settings::update(host.paths(), |stored| {
            stored.readable()?;
            stored.library_3d.materials = false;
            Ok(())
        })?;
        // One durable step: a stop leaves the materials whole or gone, and an app folder
        // that is gone gives its fault (`docs/storage.md`, "Faults of the computer").
        ryn_api::fs_temp::remove_folder(&folder).map_err(|e| {
            match ryn_api::fault::Fault::of_io(&folder, &e) {
                Some(fault) => fault.error(),
                None => {
                    log::warn!("the removal of the 3D materials: {}: {e}", folder.display());
                    ApiError::other(text!("core-materials-not-removed"))
                }
            }
        })
    }
}

#[cfg(test)]
#[path = "library3d_materials_checked_once_tests.rs"]
mod checked_once_tests;

#[cfg(test)]
#[path = "library3d_materials_removal_race_tests.rs"]
mod removal_race_tests;
