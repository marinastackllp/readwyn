//! Create audiobook: every sentence of a book in one voice, kept on this computer
//! (`docs/reading/listening.md`, "Create audiobook").
//!
//! - The folder holds one Ogg Opus file for each sentence, by its key, and
//!   `audiobook.json` ([`Manifest`]). The manifest is written last: a folder without it
//!   is an audiobook that is not complete.
//! - A new run goes on from the files that are there: a stop or a quit loses nothing, and
//!   leaves only whole files (`cache::Folder::put`).
//!   `progress.json` ([`Kept`]) holds the voice and the percent of a run that did not
//!   end, so the book screen can say what a new run goes on from.
//! - A sentence that the audio cache has is copied, not spoken again.
//! - A sentence that the voice cannot speak is skipped with a note in the log, and gets no
//!   file. [`UNSPOKEN_IN_A_ROW`] sentences in a row that do not speak fail the run.
//! - The audio plays only in Readwyn: the listening of the reader reads the folder first.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::audio::{self, Mark, RATE};
use crate::cache::{AudioCache, Folder, Store};
use crate::engine::Synth;
use crate::narrator::{Book, Loader, OtherVoice, UNSPOKEN_IN_A_ROW, Voices, background_priority};
use crate::text::audio_key;

/// The name of the manifest in the folder of an audiobook.
pub const MANIFEST: &str = "audiobook.json";

/// The manifest of a complete audiobook: the voice and the revision of the voice that spoke
/// it. The run writes it last, so a folder with a manifest holds a complete audiobook
/// (`docs/storage.md`, "Voices").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub voice: String,
    pub revision: String,
}

/// The manifest of the audiobook in `folder`, if it is complete.
pub fn manifest(folder: &Folder) -> Option<Manifest> {
    let bytes = std::fs::read(folder.dir().join(MANIFEST)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// The name of the file of a run that did not end, in the folder of an audiobook.
pub const PROGRESS: &str = "progress.json";

/// What a run that did not end (a stop or a quit) left in the folder: its voice and the
/// percent of the book that the folder holds. A new run goes on from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    pub voice: String,
    pub percent: u32,
}

/// The run of the audiobook in `folder` that did not end, if any. `None` for a complete
/// audiobook.
pub fn kept(folder: &Folder) -> Option<Kept> {
    if manifest(folder).is_some() {
        return None;
    }
    let bytes = std::fs::read(folder.dir().join(PROGRESS)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Writes what the run kept so far. The file is only a note for the book screen: a
/// failed write loses no audio.
fn write_kept(folder: &Folder, voice: &str, percent: u32) {
    let kept = Kept {
        voice: voice.to_owned(),
        percent,
    };
    if let Ok(json) = serde_json::to_vec(&kept)
        && std::fs::create_dir_all(folder.dir()).is_ok()
    {
        let _ = ryn_api::fs_temp::replace(&folder.dir().join(PROGRESS), &json);
    }
}

/// How far a run is: characters of text done, of the total, and how fast the voice
/// speaks them on this computer.
#[derive(Debug, Default)]
pub struct Progress {
    pub done: AtomicU64,
    pub total: AtomicU64,
    /// The characters that the voice spoke in this run. The files that the folder or the
    /// audio cache had do not count.
    pub spoken: AtomicU64,
    /// The milliseconds of work of the voice for `spoken`.
    pub spoken_ms: AtomicU64,
}

impl Progress {
    /// The percent done, from 0 to 100. 0 before the total is known.
    pub fn percent(&self) -> u32 {
        let total = self.total.load(Ordering::Relaxed);
        if total == 0 {
            return 0;
        }
        let done = self.done.load(Ordering::Relaxed).min(total);
        (done * 100 / total) as u32
    }

    /// An estimate of the seconds left: the characters left, at the speed of the voice
    /// in this run. `None` before the voice spoke a sentence.
    pub fn seconds_left(&self) -> Option<u64> {
        let spoken = self.spoken.load(Ordering::Relaxed);
        if spoken == 0 {
            return None;
        }
        let total = self.total.load(Ordering::Relaxed);
        let left = total.saturating_sub(self.done.load(Ordering::Relaxed));
        let ms = u128::from(left) * u128::from(self.spoken_ms.load(Ordering::Relaxed))
            / u128::from(spoken);
        Some(u64::try_from(ms / 1000).unwrap_or(u64::MAX))
    }
}

pub enum Outcome {
    Done(Manifest),
    Stopped,
}

/// What a run of [`create`] needs.
pub struct Job<'a> {
    pub book: &'a dyn Book,
    pub folder: &'a Folder,
    pub voice: &'a str,
    pub revision: &'a str,
    pub mark: &'a Mark,
    pub loader: Loader,
    /// The voice of each other language, as in listening (`narrator::Setup::others`).
    pub others: HashMap<String, OtherVoice>,
    pub cache: Option<&'a AudioCache>,
    pub stop: &'a AtomicBool,
    pub progress: &'a Progress,
}

/// Speaks every sentence of the book into the folder.
pub fn create(job: Job<'_>) -> Result<Outcome, String> {
    background_priority();
    let mut chapters = Vec::new();
    for chapter in 0.. {
        if job.stop.load(Ordering::Relaxed) {
            return Ok(Outcome::Stopped);
        }
        match job.book.sentences(chapter)? {
            Some(sentences) => chapters.push(sentences),
            None => break,
        }
    }
    let total: usize = chapters.iter().flatten().map(|s| s.text.len()).sum();
    job.progress.total.store(total as u64, Ordering::Relaxed);
    job.progress.done.store(0, Ordering::Relaxed);
    let mut voices = Voices::new(job.loader, job.others);
    // The folder holds the sentences of an earlier run from the start of the book: a new
    // run that goes through them again never says less than that run kept.
    let before = kept(job.folder)
        .filter(|run| run.voice == job.voice)
        .map_or(0, |run| run.percent);
    let mut written = None;
    // The sentences in a row that did not speak ([`UNSPOKEN_IN_A_ROW`]).
    let mut unspoken = 0;
    for sentence in chapters.iter().flatten() {
        if job.stop.load(Ordering::Relaxed) {
            return Ok(Outcome::Stopped);
        }
        // A passage of another language: the voice of that language, if it loads.
        let lang = sentence
            .lang
            .as_deref()
            .filter(|lang| voices.speaker(Some(lang)).is_some() && voices.load(lang));
        let (voice_id, revision, mark) = match voices.speaker(lang) {
            Some(other) => (
                other.voice.clone(),
                other.revision.clone(),
                other.mark.clone(),
            ),
            None => (
                job.voice.to_owned(),
                job.revision.to_owned(),
                job.mark.clone(),
            ),
        };
        let key = audio_key(&sentence.text, &voice_id, &revision);
        if job.folder.has(&key) {
            // The folder has the sentence from an earlier run.
        } else if let Some(bytes) = job.cache.and_then(|c| c.get(&key)) {
            job.folder
                .put(&key, &bytes)
                .map_err(|e| file_error(job.folder.dir(), e))?;
        } else {
            let voice = voices.synth(lang)?;
            let started = Instant::now();
            let pcm = match voice.speak(&sentence.text) {
                Ok(pcm) => {
                    unspoken = 0;
                    pcm
                }
                Err(e) => {
                    unspoken += 1;
                    if unspoken >= UNSPOKEN_IN_A_ROW {
                        return Err(e.to_string());
                    }
                    // Not UI text: a note of the log for developers.
                    log::warn!("Create audiobook skips a sentence: {e}");
                    // The sentence has no file: listening asks the voice for it.
                    job.progress
                        .done
                        .fetch_add(sentence.text.len() as u64, Ordering::Relaxed);
                    continue;
                }
            };
            let bytes = audio::encode(&pcm, &mark).map_err(|e| e.to_string())?;
            job.folder
                .put(&key, &bytes)
                .map_err(|e| file_error(job.folder.dir(), e))?;
            let ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
            job.progress.spoken_ms.fetch_add(ms, Ordering::Relaxed);
            job.progress
                .spoken
                .fetch_add(sentence.text.len() as u64, Ordering::Relaxed);
        }
        job.progress
            .done
            .fetch_add(sentence.text.len() as u64, Ordering::Relaxed);
        // After the first sentence and at each new percent: a stop or a quit keeps it.
        let percent = job.progress.percent().max(before);
        if written != Some(percent) {
            write_kept(job.folder, job.voice, percent);
            written = Some(percent);
        }
    }
    let manifest = Manifest {
        voice: job.voice.to_owned(),
        revision: job.revision.to_owned(),
    };
    let json = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
    ryn_api::fs_temp::replace(&job.folder.dir().join(MANIFEST), &json)
        .map_err(|e| file_error(job.folder.dir(), e))?;
    // The audiobook is complete: nothing waits for a new run.
    let _ = std::fs::remove_file(job.folder.dir().join(PROGRESS));
    Ok(Outcome::Done(manifest))
}

/// How fast `synth` speaks on this computer: seconds of speech for each second of work.
/// [`crate::catalog::Quality::Natural`] voices below [`KEEPS_UP`] prepare ahead.
pub fn real_time_factor(synth: &mut dyn Synth) -> Result<f32, String> {
    // Not UI text: the text of the measurement of the speed of a voice: nobody hears it.
    synth.speak("Hello.").map_err(|e| e.to_string())?;
    // Not UI text: the same text.
    let text = "The evening was quiet, and the lamps along the river came on one by one \
                while the last boats went home under the bridge.";
    let started = std::time::Instant::now();
    let pcm = synth.speak(text).map_err(|e| e.to_string())?;
    let work = started.elapsed().as_secs_f32().max(1e-3);
    Ok(pcm.len() as f32 / RATE as f32 / work)
}

/// The real-time factor that a voice needs to keep up with listening, with room for a
/// faster speed and for the rest of the computer.
pub const KEEPS_UP: f32 = 2.0;

/// The words of an error of a file of the audiobook in `dir`: the message of a fault of the
/// computer, else the error.
fn file_error(dir: &std::path::Path, error: std::io::Error) -> String {
    ryn_api::fault::io_error(dir, &error).message
}

#[cfg(test)]
#[path = "audiobook_tests.rs"]
mod tests;
