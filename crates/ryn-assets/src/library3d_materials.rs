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

#[derive(Default)]
pub struct Materials {
    job: Arc<Mutex<Option<Job>>>,
    stopped: AtomicBool,
}

const WORDS: downloads::Words = downloads::Words {
    gone: || text!("core-materials-gone"),
    what: "materials",
    // `3D Library/<version>/<set>`.
    levels: 3,
};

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

fn note_of(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".sha256");
    PathBuf::from(name)
}

/// The longest note that `checked` reads: a SHA-256 in hexadecimal has 64 bytes.
const MAX_NOTE: u64 = 128;

fn checked(folder: &Path, file: &MaterialFile) -> std::io::Result<bool> {
    checked_until(folder, file, &AtomicBool::new(false))
}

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
        let _ = std::fs::write(&note, file.sha256);
    }
    Ok(checked)
}

fn wanted(f: &MaterialFile) -> downloads::Wanted {
    downloads::Wanted {
        name: f.path.to_owned(),
        url: f.url(),
        size: f.size,
        sha256: f.sha256.to_owned(),
    }
}

fn materials_folder(paths: &Paths) -> PathBuf {
    paths.library3d_folder().join(VERSION).join(here().id())
}

impl Materials {
    pub fn library_3d_materials_state(
        &self,
        host: &dyn Host,
        tier_id: Option<&str>,
    ) -> ApiResult<Library3dMaterials> {
        let paths = host.paths();
        let folder = materials_folder(paths);
        let set = here();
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
        let slot = self.job.lock();
        let stopped = self.stopped.load(Ordering::SeqCst);
        let download = slot
            .as_ref()
            .map(|job| job.state.lock().clone())
            .or_else(|| error.map(|message| DictionaryState::Failed { message }))
            .unwrap_or(DictionaryState::NotDownloaded);
        drop(slot);
        Ok(Library3dMaterials {
            folder: folder.to_string_lossy().into_owned(),
            missing,
            kept,
            download,
            accepted: config::Settings::load(paths).library_3d.materials,
            stopped,
        })
    }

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
        self.stopped.store(false, Ordering::SeqCst);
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
                // A removal can run while this download waits for the lock. The user asked for the
                // materials last, so save the yes again and download the files that the removal
                // took.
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
                        // The yes first: a check or a download that fails keeps the yes of the
                        // user.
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
                log::warn!("the thread of a download did not start: {e}");
                let message = text!("core-download-cannot-start").to_owned();
                *state.lock() = DictionaryState::Failed {
                    message: message.clone(),
                };
                ApiError::other(message).marked(ryn_api::ErrorMark::SaysWhatFailed)
            })?;
        Ok(())
    }

    pub fn stop_library_3d_materials(&self) {
        let mut slot = self.job.lock();
        if let Some(job) = slot.take() {
            job.stop.store(true, Ordering::SeqCst);
            self.stopped.store(true, Ordering::SeqCst);
        }
    }

    pub fn remove_library_3d_materials_files(&self, host: &dyn Host) -> ApiResult<()> {
        self.stop_library_3d_materials();
        let folder = host.paths().library3d_folder();
        let _hold =
            downloads::hold_for_removal(&downloads::beside(&folder)).map_err(ApiError::other)?;
        // Settings that do not read fail the removal: the defaults hold no yes, so the yes in the
        // file would stay without the materials.
        config::Settings::update(host.paths(), |stored| {
            stored.readable()?;
            stored.library_3d.materials = false;
            Ok(())
        })?;
        ryn_api::fs_temp::remove_folder(&folder).map_err(|e| {
            match ryn_api::fault::Fault::of_io(&folder, &e) {
                Some(fault) => fault.error(),
                None => {
                    log::warn!("the removal of the 3D materials: {}: {e}", folder.display());
                    ApiError::other(text!("core-materials-not-removed"))
                        .marked(ryn_api::ErrorMark::SaysWhatFailed)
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

#[cfg(test)]
#[path = "library3d_materials_stopped_tests.rs"]
mod stopped_tests;
