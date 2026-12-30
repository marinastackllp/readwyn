use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use parking_lot::Mutex;
use ryn_api::{ApiError, ApiResult, DictionaryState, Script, ScriptFont, ScriptFontUse};
use ryn_text::text;

use ryn_host::config::{self, Paths};
use ryn_host::downloads::{self, End, Job};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontFile {
    pub script: Script,
    pub name: &'static str,
    pub family: &'static str,
    pub serif: bool,
    pub size: u64,
    pub sha256: &'static str,
}

impl FontFile {
    pub fn url(&self) -> String {
        // Not UI text: an address.
        format!("https://downloads.readwyn.com/fonts/{}", self.sha256)
    }
}

pub fn table() -> &'static [FontFile] {
    crate::script_fonts_table::FILES
}

fn files_of(table: &[FontFile], script: Script) -> impl Iterator<Item = &FontFile> {
    table.iter().filter(move |f| f.script == script)
}

fn families_of(table: &[FontFile], script: Script, serif: bool) -> Vec<String> {
    let mut families: Vec<String> = Vec::new();
    for file in files_of(table, script).filter(|f| f.serif == serif) {
        if !families.iter().any(|f| f == file.family) {
            families.push(file.family.to_owned());
        }
    }
    families
}

pub(crate) fn size_of(table: &[FontFile], script: Script) -> u64 {
    files_of(table, script).map(|f| f.size).sum()
}

pub(crate) fn folder_of(paths: &Paths, script: Script) -> PathBuf {
    paths.script_fonts_folder().join(script.id())
}

fn note_of(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".sha256");
    PathBuf::from(name)
}

/// The longest note that `present` reads: a SHA-256 in hexadecimal has 64 bytes.
const MAX_NOTE: u64 = 128;

fn present(folder: &Path, file: &FontFile) -> bool {
    checked(folder, file).unwrap_or(false)
}

fn checked(folder: &Path, file: &FontFile) -> std::io::Result<bool> {
    let path = folder.join(file.name);
    match std::fs::metadata(&path) {
        Ok(meta) if meta.is_file() && meta.len() == file.size => {}
        Ok(_) => return Ok(false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    }
    let mut noted = String::new();
    let read = std::fs::File::open(note_of(&path))
        .and_then(|f| f.take(MAX_NOTE).read_to_string(&mut noted));
    if read.is_ok() && noted == file.sha256 {
        return Ok(true);
    }
    let checked = downloads::holds(&path, file.size, file.sha256, &AtomicBool::new(false))?;
    if checked {
        let _ = std::fs::write(note_of(&path), file.sha256);
    }
    Ok(checked)
}

fn check_in(paths: &Paths, table: &[FontFile], script: Script) -> Result<bool, String> {
    let folder = folder_of(paths, script);
    let mut files = files_of(table, script).peekable();
    if files.peek().is_none() {
        return Ok(false);
    }
    if !paths.app_support.is_dir() {
        return Err(ryn_api::fault::Fault::FolderGone.message());
    }
    let mut ready = true;
    for file in files {
        match checked(&folder, file) {
            Ok(there) => ready &= there,
            Err(e) => {
                let path = folder.join(file.name);
                return Err(downloads::disk(&path, &e, || {
                    text!("core-download-not-read").to_owned()
                }));
            }
        }
    }
    Ok(ready)
}

pub(crate) fn ready_in(paths: &Paths, table: &[FontFile], script: Script) -> bool {
    let folder = folder_of(paths, script);
    let mut files = files_of(table, script).peekable();
    files.peek().is_some() && files.all(|f| present(&folder, f))
}

pub fn ready(paths: &Paths, script: Script) -> bool {
    ready_in(paths, table(), script)
}

pub fn faces_in(paths: &Paths, table: &[FontFile], script: Script) -> Vec<Vec<u8>> {
    if !ready_in(paths, table, script) {
        return Vec::new();
    }
    let folder = folder_of(paths, script);
    let mut faces = Vec::new();
    for file in files_of(table, script) {
        let Ok(bytes) = std::fs::read(folder.join(file.name)) else {
            return Vec::new();
        };
        if !sha_matches(&bytes, file.sha256) {
            return Vec::new();
        }
        faces.push(bytes);
    }
    faces
}

fn sha_matches(bytes: &[u8], sha256: &str) -> bool {
    ryn_hash::sha256_hex(bytes) == sha256
}

const WORDS: downloads::Words = downloads::Words {
    gone: || text!("core-script-font-gone"),
    what: "font",
    // `Script Fonts/<script>`.
    levels: 2,
};

#[derive(Default, Clone)]
pub struct Downloads {
    jobs: Arc<Mutex<BTreeMap<Script, Job>>>,
}

impl Downloads {
    pub fn state(&self, paths: &Paths, table: &[FontFile]) -> Vec<ScriptFont> {
        // Read the settings under the lock of the jobs: a download that ends saves its choice first
        // and then leaves the jobs under that lock.
        let jobs = self.jobs.lock();
        let uses = config::Settings::load(paths).script_fonts;
        Script::ALL
            .into_iter()
            .map(|script| {
                let check = check_in(paths, table, script);
                ScriptFont {
                    script,
                    size: size_of(table, script),
                    ready: check.as_ref().is_ok_and(|ready| *ready),
                    download: jobs
                        .get(&script)
                        .map(|job| job.state.lock().clone())
                        .or_else(|| {
                            check
                                .err()
                                .map(|message| DictionaryState::Failed { message })
                        })
                        .unwrap_or(DictionaryState::NotDownloaded),
                    used: uses.get(script.id()).copied(),
                    families: families_of(table, script, false),
                    serif_families: families_of(table, script, true),
                }
            })
            .collect()
    }

    pub fn start(
        &self,
        paths: &Paths,
        table: &[FontFile],
        http: Arc<dyn ryn_http::HttpClient>,
        script: Script,
    ) -> ApiResult<()> {
        let mut jobs = self.jobs.lock();
        if let Some(job) = jobs.get(&script)
            && !matches!(*job.state.lock(), DictionaryState::Failed { .. })
        {
            return Ok(());
        }
        let folder = folder_of(paths, script);
        // Every file, also one that is there: the transfer checks each one under the lock of the
        // downloads, and a removal that holds the lock can take it before.
        let files: Vec<downloads::Wanted> = files_of(table, script)
            .map(|f| downloads::Wanted {
                name: f.name.to_owned(),
                url: f.url(),
                size: f.size,
                sha256: f.sha256.to_owned(),
            })
            .collect();
        if files.is_empty() {
            jobs.remove(&script);
            return choose(paths, script, ScriptFontUse::Readwyn);
        }
        let job = Job {
            stop: Arc::new(AtomicBool::new(false)),
            state: Arc::new(Mutex::new(DictionaryState::Downloading {
                done: 0,
                total: Some(files.iter().map(|f| f.size).sum()),
                seconds_left: None,
            })),
        };
        jobs.insert(script, job.clone());
        drop(jobs);
        let state = job.state.clone();
        let slot = self.jobs.clone();
        let paths = paths.clone();
        std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name("download script font".to_owned())
            .spawn(move || {
                // Save the choice while the download holds its lock: a removal that waits for the
                // lock then reads it.
                let lock = downloads::beside(&folder);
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
                        choose(&paths, script, ScriptFontUse::Readwyn).map_err(|e| e.message)
                    },
                );
                let mut jobs = slot.lock();
                if !jobs
                    .get(&script)
                    .is_some_and(|j| Arc::ptr_eq(&j.stop, &job.stop))
                {
                    return;
                }
                match result {
                    Ok(End::Done) => {
                        jobs.remove(&script);
                    }
                    Ok(End::Stopped) => {
                        jobs.remove(&script);
                    }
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

    pub fn stop(&self, script: Script) {
        if let Some(job) = self.jobs.lock().remove(&script) {
            job.stop.store(true, Ordering::SeqCst);
        }
    }

    pub fn remove(&self, paths: &Paths, script: Script) -> ApiResult<()> {
        self.stop(script);
        let _hold = downloads::hold_for_removal(&downloads::beside(&folder_of(paths, script)))
            .map_err(ApiError::other)?;
        // Settings that do not read fail the removal: the defaults hold no choice, so the choice in
        // the file would stay without the font.
        config::Settings::update(paths, |stored| {
            stored.readable()?;
            stored.script_fonts.remove(script.id());
            Ok(())
        })?;
        let fonts = paths.script_fonts_folder();
        let removed = if fonts.is_dir() {
            ryn_api::fs_temp::remove_folder(&folder_of(paths, script))
        } else if paths.app_support.is_dir() {
            Ok(())
        } else {
            Err(std::io::Error::from(std::io::ErrorKind::NotFound))
        };
        removed.map_err(|e| match ryn_api::fault::Fault::of_io(&fonts, &e) {
            Some(fault) => fault.error(),
            None => {
                log::warn!("the removal of a font: {}: {e}", fonts.display());
                ApiError::other(text!("core-script-font-not-removed"))
                    .marked(ryn_api::ErrorMark::SaysWhatFailed)
            }
        })
    }
}

pub fn choose(paths: &Paths, script: Script, used: ScriptFontUse) -> ApiResult<()> {
    config::Settings::update(paths, |stored| {
        stored.script_fonts.insert(script.id().to_owned(), used);
        Ok(())
    })
}

#[cfg(test)]
#[path = "script_fonts_tests.rs"]
mod tests;
