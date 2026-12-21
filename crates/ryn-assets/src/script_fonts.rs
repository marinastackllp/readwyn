//! The Readwyn fonts of the scripts that the faces of the UI do not have (`docs/storage.md`,
//! "Script fonts"): one download for each script, from the table of
//! [`crate::script_fonts_table`]. They belong to this computer, as the voices do.
//!
//! A font is ready when each of its files has its pinned size and SHA-256. The state checks
//! the hash of a file once, and writes the note of the hash beside it. A download checks each
//! file again under its lock, and downloads only the files that fail the check.
//!
//! - A note of another hash does not count, and a file that fails the check is never used:
//!   `AppCalls::script_font_faces` checks the bytes again before it gives them to the text
//!   system.
//! - "Remove" deletes the folder of the script and its choice. The other scripts stay. The
//!   text system cannot unload a font, so a removed font only stops being a fallback until
//!   the next start.
//! - The process of each start reads only whether the font of a script is ready ([`ready`]):
//!   the language of the app needs it before the core exists.
//! - The download uses the download code of the voices (`crates/ryn-host/src/downloads.rs`):
//!   the `.part` file, the resume by a range request, the check of the size and the SHA-256,
//!   and the wait after a 429.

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

/// One file of the Readwyn font of a script.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontFile {
    pub script: Script,
    /// The name of the file in the folder of the script.
    pub name: &'static str,
    /// The family of the face: the name that the UI gives the text system.
    pub family: &'static str,
    /// True for a face of the serif text of the design (Literata), false for a face of the
    /// UI (Geist).
    pub serif: bool,
    pub size: u64,
    pub sha256: &'static str,
}

impl FontFile {
    /// The address of the file: its SHA-256 under `fonts/` of `downloads.readwyn.com`
    /// (`docs/website/site.md`, "Hosting").
    pub fn url(&self) -> String {
        // Not UI text: an address.
        format!("https://downloads.readwyn.com/fonts/{}", self.sha256)
    }
}

/// The pinned files of the fonts of the scripts: the table of the app.
pub fn table() -> &'static [FontFile] {
    crate::script_fonts_table::FILES
}

/// The files of `script` in `table`.
fn files_of(table: &[FontFile], script: Script) -> impl Iterator<Item = &FontFile> {
    table.iter().filter(move |f| f.script == script)
}

/// The families of the faces of `script`: of the serif text if `serif`, else of the UI.
fn families_of(table: &[FontFile], script: Script, serif: bool) -> Vec<String> {
    let mut families: Vec<String> = Vec::new();
    for file in files_of(table, script).filter(|f| f.serif == serif) {
        if !families.iter().any(|f| f == file.family) {
            families.push(file.family.to_owned());
        }
    }
    families
}

/// The bytes of the download of `script`.
pub(crate) fn size_of(table: &[FontFile], script: Script) -> u64 {
    files_of(table, script).map(|f| f.size).sum()
}

/// The folder of the Readwyn font of `script`.
pub(crate) fn folder_of(paths: &Paths, script: Script) -> PathBuf {
    paths.script_fonts_folder().join(script.id())
}

/// The note beside the font file at `path`: the SHA-256 that the app checked.
fn note_of(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".sha256");
    PathBuf::from(name)
}

/// The longest note that [`present`] reads: a SHA-256 in hexadecimal has 64 bytes.
const MAX_NOTE: u64 = 128;

/// True if the file is in `folder` with its size and its SHA-256. A note of another hash
/// does not count (`docs/security.md`). A file that does not read is not there.
fn present(folder: &Path, file: &FontFile) -> bool {
    checked(folder, file).unwrap_or(false)
}

/// Whether the file is in `folder`, as [`present`] tells. An error of the file that is not a
/// missing file is an error: the state of the font gives its message.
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
        // A note that is not written only costs a new check later.
        let _ = std::fs::write(note_of(&path), file.sha256);
    }
    Ok(checked)
}

/// Whether the font of `script` is ready, as [`ready_in`] tells. A file that does not read,
/// or an app folder that is gone, gives the message of the fault (`docs/storage.md`, "Faults
/// of the computer"): the font does not look as if it were never downloaded. A script
/// without files has no font and no error.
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

/// True if each file of the Readwyn font of `script` is on this computer with its hash.
/// A script without files in the table has no font.
pub(crate) fn ready_in(paths: &Paths, table: &[FontFile], script: Script) -> bool {
    let folder = folder_of(paths, script);
    let mut files = files_of(table, script).peekable();
    files.peek().is_some() && files.all(|f| present(&folder, f))
}

/// [`ready_in`] with the table of the app. The start of each process asks it before the
/// core exists: the language of the app needs a font for its script.
pub fn ready(paths: &Paths, script: Script) -> bool {
    ready_in(paths, table(), script)
}

/// The bytes of each file of the Readwyn font of `script`, if it is ready. A file whose
/// bytes changed since its check is not used.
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

/// The words of the errors of a download of a font.
const WORDS: downloads::Words = downloads::Words {
    gone: || text!("core-script-font-gone"),
    what: "font",
    // `Script Fonts/<script>`.
    levels: 2,
};

/// The downloads of the fonts that go on, or failed, by script.
#[derive(Default, Clone)]
pub struct Downloads {
    jobs: Arc<Mutex<BTreeMap<Script, Job>>>,
}

impl Downloads {
    /// The state of the Readwyn font of each script, in the order of [`Script::ALL`].
    pub fn state(&self, paths: &Paths, table: &[FontFile]) -> Vec<ScriptFont> {
        // The settings are read under the lock of the jobs: a download that ends saves its
        // choice first and then leaves the jobs under that lock, so a state without the job
        // has the choice.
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

    /// Starts the download of the font of `script` on a thread of its own. A download of the
    /// script that goes on stays. At the end, the Readwyn font is the font of the script. If
    /// the settings cannot keep that choice, the download fails with the message of the
    /// fault. A new download finds the files and saves the choice.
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
        // Every file of the font: the transfer checks each one under the lock of the
        // downloads, and downloads only the files that are not there. So a removal that holds
        // the lock cannot take the files of a choice that this start saves.
        let files: Vec<downloads::Wanted> = files_of(table, script)
            .map(|f| downloads::Wanted {
                name: f.name.to_owned(),
                url: f.url(),
                size: f.size,
                sha256: f.sha256.to_owned(),
            })
            .collect();
        if files.is_empty() {
            // A script without files has no folder and nothing to download.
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
                // The user downloaded the font to use it. The choice is saved while the
                // download holds its lock, so a removal that waits for the lock reads it
                // ([`downloads::download_then`]), and before the job ends, so a state without
                // the job has the choice. A download that was stopped saves no choice. A
                // choice that the settings cannot keep fails the download with its message: a
                // new start finds the files and saves the choice again.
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

    /// Stops the download of the font of `script`. The bytes so far stay.
    pub fn stop(&self, script: Script) {
        if let Some(job) = self.jobs.lock().remove(&script) {
            job.stop.store(true, Ordering::SeqCst);
        }
    }

    /// Removes the font of `script` from this computer, and its choice.
    pub fn remove(&self, paths: &Paths, script: Script) -> ApiResult<()> {
        self.stop(script);
        // A download of the font (of this copy, which the stop ends, or of a second copy of
        // the app) ends first: it saves its choice at its end, so the removal reads the
        // settings after it.
        let _hold = downloads::hold_for_removal(&downloads::beside(&folder_of(paths, script)))
            .map_err(ApiError::other)?;
        // Settings that do not read fail the removal: the defaults hold no choice, so the
        // choice in the file would stay without the font.
        config::Settings::update(paths, |stored| {
            stored.readable()?;
            stored.script_fonts.remove(script.id());
            Ok(())
        })?;
        // One durable step: a stop leaves the font whole or gone (`docs/storage.md`, "Faults
        // of the computer"). A computer that never had a font of a script has no folder of
        // the fonts: the font is removed already, unless the app folder is gone.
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
            }
        })
    }
}

/// Stores the font that the app uses for `script`.
pub fn choose(paths: &Paths, script: Script, used: ScriptFontUse) -> ApiResult<()> {
    config::Settings::update(paths, |stored| {
        stored.script_fonts.insert(script.id().to_owned(), used);
        Ok(())
    })
}

#[cfg(test)]
#[path = "script_fonts_tests.rs"]
mod tests;
