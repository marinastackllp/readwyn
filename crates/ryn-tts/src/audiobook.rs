use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::audio::{self, Mark, RATE};
use crate::cache::{AudioCache, Folder, Store};
use crate::engine::Synth;
use crate::narrator::{Book, Loader, OtherVoice, UNSPOKEN_IN_A_ROW, Voices, background_priority};
use crate::text::audio_key;

pub const MANIFEST: &str = "audiobook.json";

/// Written last: a folder with a manifest is a complete audiobook.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub voice: String,
    pub revision: String,
}

pub fn manifest(folder: &Folder) -> Option<Manifest> {
    let bytes = std::fs::read(folder.dir().join(MANIFEST)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub const PROGRESS: &str = "progress.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    pub voice: String,
    pub revision: String,
    pub percent: u32,
}

impl Kept {
    pub fn is_of(&self, voice: &str, revision: &str) -> bool {
        self.voice == voice && self.revision == revision
    }
}

pub fn kept(folder: &Folder) -> Option<Kept> {
    if manifest(folder).is_some() {
        return None;
    }
    let bytes = std::fs::read(folder.dir().join(PROGRESS)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn write_kept(folder: &Folder, voice: &str, revision: &str, percent: u32) {
    let kept = Kept {
        voice: voice.to_owned(),
        revision: revision.to_owned(),
        percent,
    };
    if let Ok(json) = serde_json::to_vec(&kept) {
        let _ = ryn_api::fs_temp::replace(&folder.dir().join(PROGRESS), &json);
    }
}

#[derive(Debug, Default)]
pub struct Progress {
    pub done: AtomicU64,
    pub total: AtomicU64,
    pub spoken: AtomicU64,
    pub spoken_ms: AtomicU64,
}

impl Progress {
    pub fn percent(&self) -> u32 {
        let total = self.total.load(Ordering::Relaxed);
        if total == 0 {
            return 0;
        }
        let done = self.done.load(Ordering::Relaxed).min(total);
        (done * 100 / total) as u32
    }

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

pub struct Job<'a> {
    pub book: &'a dyn Book,
    pub folder: &'a Folder,
    pub voice: &'a str,
    pub revision: &'a str,
    pub mark: &'a Mark,
    pub loader: Loader,
    pub others: HashMap<String, OtherVoice>,
    pub cache: Option<&'a AudioCache>,
    pub stop: &'a AtomicBool,
    pub progress: &'a Progress,
}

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
    if total == 0 {
        return Err(ryn_text::text!("tts-book-no-text").to_owned());
    }
    let mut voices = Voices::new(job.loader, job.others);
    // A new run passes the kept sentences again: it must not say less than the earlier run kept.
    let before = kept(job.folder)
        .filter(|run| run.is_of(job.voice, job.revision))
        .map_or(0, |run| run.percent);
    let mut written = None;
    let mut unspoken = 0;
    let mut has_audio = false;
    let mut failed = None;
    for sentence in chapters.iter().flatten() {
        if job.stop.load(Ordering::Relaxed) {
            return Ok(Outcome::Stopped);
        }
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
                    failed = Some(e);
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
        has_audio = true;
        job.progress
            .done
            .fetch_add(sentence.text.len() as u64, Ordering::Relaxed);
        let percent = job.progress.percent().max(before);
        if written != Some(percent) {
            write_kept(job.folder, job.voice, job.revision, percent);
            written = Some(percent);
        }
    }
    if let Some(error) = failed.filter(|_| !has_audio) {
        return Err(error.to_string());
    }
    let manifest = Manifest {
        voice: job.voice.to_owned(),
        revision: job.revision.to_owned(),
    };
    let json = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
    ryn_api::fs_temp::replace(&job.folder.dir().join(MANIFEST), &json)
        .map_err(|e| file_error(job.folder.dir(), e))?;
    let _ = std::fs::remove_file(job.folder.dir().join(PROGRESS));
    Ok(Outcome::Done(manifest))
}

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

/// With room for a faster speed and for the rest of the computer.
pub const KEEPS_UP: f32 = 2.0;

fn file_error(dir: &std::path::Path, error: std::io::Error) -> String {
    ryn_api::fault::io_error(dir, &error).message
}

#[cfg(test)]
#[path = "audiobook_tests.rs"]
mod tests;
