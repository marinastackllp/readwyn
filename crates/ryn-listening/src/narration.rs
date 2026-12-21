//! The narration of a book with media overlays: the book's own audio, part by part, for
//! listening in the reader.
//!
//! [`BookNarration`] reads the media overlays of an EPUB file and gives the narrator of
//! `ryn-tts` each chapter as a list of parts ([`ryn_tts::narrator::Book`]) and the clip of
//! each part ([`ryn_tts::narrator::Narration`]). A part is the text of one `par` on the
//! canonical text of its chapter, so the reader marks it and turns the pages with it as it
//! does for a voice.
//!
//! The audio plays from PCM WAVE, MP3, and AAC in MP4 files (`ryn_formats::audio`). A book
//! whose first audio file does not play gives no narration: the voice reads it.

use ryn_text::text;
use std::collections::HashMap;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_formats::{ChapterText, Clip, Epub, audio, decode_text_file, place_clips};
use ryn_tts::audio::{RATE, resample};
use ryn_tts::narrator::{Book, Narration};
use ryn_tts::text::Sentence;

/// One part of a chapter: its canonical range and its clip.
#[derive(Debug, Clone)]
struct Part {
    range: Range<usize>,
    audio: String,
    begin: u64,
    end: Option<u64>,
}

/// The parts of one chapter, with their sentences for the narrator.
struct Chapter {
    parts: Vec<Part>,
    sentences: Vec<Sentence>,
}

/// The narration of one EPUB file.
pub(crate) struct BookNarration {
    epub: Mutex<Epub>,
    spine: Vec<String>,
    /// The clips of each text document, by its path in ASCII lowercase.
    clips: HashMap<String, Vec<Clip>>,
    chapters: Mutex<HashMap<u32, Arc<Chapter>>>,
    /// The audio file that was read last: its path and its bytes. The parts of a chapter
    /// usually share one file.
    audio: Mutex<Option<(String, Arc<[u8]>)>>,
}

impl BookNarration {
    /// The narration of the EPUB file at `path`. `None` if the book has no media
    /// overlays, or if its first audio file does not play.
    pub fn open(path: &Path) -> Option<BookNarration> {
        let mut epub = Epub::open(path).ok()?;
        let all = epub.media_overlays().ok()?;
        let first = all.first()?.audio.clone();
        let spine = epub.spine_documents();
        let mut clips: HashMap<String, Vec<Clip>> = HashMap::new();
        for clip in all {
            clips
                .entry(clip.document.to_ascii_lowercase())
                .or_default()
                .push(clip);
        }
        let narration = BookNarration {
            epub: Mutex::new(epub),
            spine,
            clips,
            chapters: Mutex::new(HashMap::new()),
            audio: Mutex::new(None),
        };
        let bytes = narration.audio_file(&first).ok()?;
        audio::check(&bytes).ok()?;
        Some(narration)
    }

    /// The bytes of the audio file at `path` of the archive.
    fn audio_file(&self, path: &str) -> Result<Arc<[u8]>, String> {
        if let Some((name, bytes)) = self.audio.lock().as_ref()
            && name == path
        {
            return Ok(bytes.clone());
        }
        let bytes = self
            .epub
            .lock()
            .read_entry(path)
            .map_err(|e| {
                log::warn!("the audio of a narration: {path}: {e}");
                text!("core-narration-audio").to_owned()
            })?
            .ok_or_else(|| {
                log::warn!("the audio of a narration: no file {path}");
                text!("core-narration-audio").to_owned()
            })?;
        let bytes: Arc<[u8]> = Arc::from(bytes);
        *self.audio.lock() = Some((path.to_owned(), bytes.clone()));
        Ok(bytes)
    }

    /// The parts of chapter `index` (spine order), read and placed on the first call.
    /// `None` after the last chapter.
    fn chapter(&self, index: u32) -> Result<Option<Arc<Chapter>>, String> {
        let Some(document) = self.spine.get(index as usize) else {
            return Ok(None);
        };
        if let Some(found) = self.chapters.lock().get(&index) {
            return Ok(Some(found.clone()));
        }
        let parts = match self.clips.get(&document.to_ascii_lowercase()) {
            Some(clips) => {
                let html = self
                    .epub
                    .lock()
                    .read_entry(document)
                    .map_err(|e| e.to_string())?
                    .map(|bytes| decode_text_file(&bytes))
                    .unwrap_or_default();
                let text = ChapterText::parse_for_reading(&html);
                place_clips(clips, &text)
                    .into_iter()
                    .map(|placed| Part {
                        range: placed.range,
                        audio: placed.audio,
                        begin: placed.begin,
                        end: placed.end,
                    })
                    .map(|part| (text.slice(part.range.clone()), part))
                    .collect::<Vec<_>>()
            }
            None => Vec::new(),
        };
        let sentences = parts
            .iter()
            .map(|(text, part)| Sentence {
                end: part.range.end as u32,
                ..Sentence::from_text(index, part.range.start as u32, text)
            })
            .collect();
        let chapter = Arc::new(Chapter {
            parts: parts.into_iter().map(|(_, part)| part).collect(),
            sentences,
        });
        self.chapters.lock().insert(index, chapter.clone());
        Ok(Some(chapter))
    }
}

impl Book for BookNarration {
    fn sentences(&self, chapter: u32) -> Result<Option<Vec<Sentence>>, String> {
        Ok(self.chapter(chapter)?.map(|c| c.sentences.clone()))
    }
}

impl Narration for BookNarration {
    /// The clip of part `index`, resampled to the rate of the narrator ([`RATE`], 24 kHz).
    fn clip(&self, chapter: u32, index: usize) -> Result<Vec<f32>, String> {
        let found = self.chapter(chapter)?;
        let part = found
            .as_ref()
            .and_then(|c| c.parts.get(index))
            .ok_or(text!("core-narration-no-part"))?;
        let bytes = self.audio_file(&part.audio)?;
        let pcm = audio::clip(&bytes, part.begin, part.end).map_err(|e| {
            log::warn!("the audio of a narration: {e}");
            text!("core-narration-audio").to_owned()
        })?;
        Ok(resample(&pcm.samples, pcm.rate, RATE))
    }
}

/// The narration of the book file at `path`, shared by the calls of one book: the last
/// one opened is kept.
#[derive(Default)]
pub(crate) struct LastNarration(Mutex<Option<(std::path::PathBuf, Option<Arc<BookNarration>>)>>);

impl LastNarration {
    /// The narration of the book file at `path`. The open reads the EPUB, its media
    /// overlays, and its first audio file without the lock, so a slow file does not stop
    /// the calls of another book. If another call opened the same file meanwhile, its
    /// narration is kept and given.
    pub(crate) fn of(&self, path: &Path) -> Option<Arc<BookNarration>> {
        if let Some(narration) = self.kept(path) {
            return narration;
        }
        let narration = BookNarration::open(path).map(Arc::new);
        let mut last = self.0.lock();
        if let Some((kept, won)) = last.as_ref()
            && kept == path
        {
            return won.clone();
        }
        *last = Some((path.to_owned(), narration.clone()));
        narration
    }

    /// The kept narration if it is the one of `path`: `Some(None)` for a file without a
    /// narration that plays.
    fn kept(&self, path: &Path) -> Option<Option<Arc<BookNarration>>> {
        let last = self.0.lock();
        let (kept, narration) = last.as_ref()?;
        (kept == path).then(|| narration.clone())
    }
}

/// Whether the reading file of a book has a narration that plays, by the content hash of the
/// file (`BookDetail::narrated`). The detail of a book gives it to "Listen" of the menu of
/// the book, so the first look at a file opens it once, and each later look is free.
#[derive(Default)]
pub(crate) struct KnownNarrations(Mutex<HashMap<String, bool>>);

impl KnownNarrations {
    /// True if `file` has a narration that plays, by the rule of listening
    /// ([`BookNarration::open`]). A file that is a link, a pipe, or a device is not read
    /// (`ryn_host::blobs`).
    pub(crate) fn of(&self, file: &ryn_api::FileInfo) -> bool {
        if let Some(known) = self.0.lock().get(&file.content_hash) {
            return *known;
        }
        // Outside the lock: the look opens the file.
        let found =
            ryn_host::blobs::check(&file.path).is_ok() && BookNarration::open(&file.path).is_some();
        self.0.lock().insert(file.content_hash.clone(), found);
        found
    }
}

#[cfg(test)]
#[path = "narration_known_tests.rs"]
mod known_tests;
#[cfg(test)]
#[path = "narration_open_holds_no_lock_tests.rs"]
mod open_holds_no_lock_tests;
#[cfg(test)]
#[path = "narration_tests.rs"]
mod tests;
