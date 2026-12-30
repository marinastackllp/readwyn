use ryn_text::text;
use std::collections::HashMap;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_formats::{ChapterText, Clip, Epub, FormatError, audio, decode_text_file, place_clips};
use ryn_tts::audio::{RATE, resample};
use ryn_tts::narrator::{Book, Narration};
use ryn_tts::text::Sentence;

#[derive(Debug, Clone)]
struct Part {
    range: Range<usize>,
    audio: String,
    begin: u64,
    end: Option<u64>,
}

struct Chapter {
    parts: Vec<Part>,
    sentences: Vec<Sentence>,
}

pub(crate) struct BookNarration {
    epub: Mutex<Epub>,
    spine: Vec<String>,
    clips: HashMap<String, Vec<Clip>>,
    chapters: Mutex<HashMap<u32, Arc<Chapter>>>,
    audio: Mutex<Option<(String, Arc<[u8]>)>>,
}

impl BookNarration {
    /// An error only if the file does not read now. A damaged book has no narration.
    pub fn open(path: &Path) -> std::io::Result<Option<BookNarration>> {
        match BookNarration::of_file(path) {
            Ok(narration) => Ok(narration),
            Err(FormatError::Io(e)) => Err(e),
            Err(_) => Ok(None),
        }
    }

    fn of_file(path: &Path) -> Result<Option<BookNarration>, FormatError> {
        let mut epub = Epub::open(path)?;
        let all = epub.media_overlays()?;
        let Some(first) = all.first().map(|clip| clip.audio.clone()) else {
            return Ok(None);
        };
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
        let plays = narration
            .audio_entry(&first)?
            .is_some_and(|bytes| audio::check(&bytes).is_ok());
        Ok(plays.then_some(narration))
    }

    fn audio_entry(&self, path: &str) -> Result<Option<Arc<[u8]>>, FormatError> {
        if let Some((name, bytes)) = self.audio.lock().as_ref()
            && name == path
        {
            return Ok(Some(bytes.clone()));
        }
        let Some(bytes) = self.epub.lock().read_entry(path)? else {
            return Ok(None);
        };
        let bytes: Arc<[u8]> = Arc::from(bytes);
        *self.audio.lock() = Some((path.to_owned(), bytes.clone()));
        Ok(Some(bytes))
    }

    fn audio_file(&self, path: &str) -> Result<Arc<[u8]>, String> {
        self.audio_entry(path)
            .map_err(|e| {
                log::warn!("the audio of a narration: {path}: {e}");
                text!("core-narration-audio").to_owned()
            })?
            .ok_or_else(|| {
                log::warn!("the audio of a narration: no file {path}");
                text!("core-narration-audio").to_owned()
            })
    }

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
    fn clip(&self, chapter: u32, index: usize) -> Result<Vec<f32>, String> {
        let found = self.chapter(chapter)?;
        let part = found
            .as_ref()
            .and_then(|c| c.parts.get(index))
            .ok_or_else(|| text!("core-narration-no-part"))?;
        let bytes = self.audio_file(&part.audio)?;
        let pcm = audio::clip(&bytes, part.begin, part.end).map_err(|e| {
            log::warn!("the audio of a narration: {e}");
            text!("core-narration-audio").to_owned()
        })?;
        Ok(resample(&pcm.samples, pcm.rate, RATE))
    }
}

#[derive(Default)]
pub(crate) struct LastNarration(Mutex<Option<(std::path::PathBuf, Option<Arc<BookNarration>>)>>);

impl LastNarration {
    pub(crate) fn of(&self, path: &Path) -> Option<Arc<BookNarration>> {
        if let Some(narration) = self.kept(path) {
            return narration;
        }
        let narration = BookNarration::open(path).ok()?.map(Arc::new);
        let mut last = self.0.lock();
        if let Some((kept, won)) = last.as_ref()
            && kept == path
        {
            return won.clone();
        }
        *last = Some((path.to_owned(), narration.clone()));
        narration
    }

    /// `Some(None)`: the file was opened and has no narration that plays.
    fn kept(&self, path: &Path) -> Option<Option<Arc<BookNarration>>> {
        let last = self.0.lock();
        let (kept, narration) = last.as_ref()?;
        (kept == path).then(|| narration.clone())
    }
}

#[derive(Default)]
pub(crate) struct KnownNarrations(Mutex<HashMap<String, bool>>);

impl KnownNarrations {
    pub(crate) fn of(&self, file: &ryn_api::FileInfo) -> bool {
        if let Some(known) = self.0.lock().get(&file.content_hash) {
            return *known;
        }
        // Open the file outside the lock.
        if ryn_host::blobs::check(&file.path).is_err() {
            return false;
        }
        let Ok(narration) = BookNarration::open(&file.path) else {
            return false;
        };
        let found = narration.is_some();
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
