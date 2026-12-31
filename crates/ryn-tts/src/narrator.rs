//! The voice gets one unit at a time: in a text of two sentences, Pocket TTS can stop after the
//! first one and give silence for the rest.

use ryn_text::text;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use parking_lot::{Condvar, Mutex, MutexGuard};

use crate::TtsError;
use crate::audio::{self, Mark, RATE};
use crate::cache::{AudioCache, Store};
use crate::engine::Synth;
use crate::output::{Output, OutputState};
use crate::stretch::stretch;
use crate::text::{
    Sentence, audio_key, word_at, word_count, word_end_offset, word_offset, word_start,
};

/// About five pages, as the manual says (site/content/help/listen-to-a-book.md).
pub const AHEAD_SECONDS: f32 = if cfg!(test) { 60.0 } else { 600.0 };

pub const UNSPOKEN_IN_A_ROW: usize = 3;

pub const PAUSE_SENTENCE: f32 = 0.25;
pub const PAUSE_PARAGRAPH: f32 = 0.55;
pub const PAUSE_HEADING: f32 = 0.9;

pub const SECONDS_PER_CHAR: f32 = 0.068;

/// So that one short sentence ("121.", 0.4 s for each character) hardly moves the estimate.
const PRIOR_CHARS: f32 = 200.0;

/// Before this, the time left of a long chapter moves by many minutes within seconds ("9 h 5 min",
/// then "8 h 20 min").
const MEASURED_CHARS: f32 = 600.0;

/// In seconds. The error of a shorter guess is a minute or two.
const LONG_GUESS: f32 = 1800.0;

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Spoken {
    seconds: f32,
    chars: f32,
}

impl Spoken {
    pub(crate) fn add(&mut self, seconds: f32, chars: usize) {
        self.seconds += seconds;
        self.chars += chars as f32;
    }

    pub(crate) fn per_char(&self) -> f32 {
        if self.measured() {
            return self.seconds / self.chars;
        }
        (self.seconds + SECONDS_PER_CHAR * PRIOR_CHARS) / (self.chars + PRIOR_CHARS)
    }

    pub(crate) fn measured(&self) -> bool {
        self.chars >= MEASURED_CHARS
    }

    pub(crate) fn time_left(&self, seconds: f32, guessed: bool, speed: f32) -> Option<u32> {
        let left = seconds.max(0.0) / speed;
        if guessed && !self.measured() && left >= LONG_GUESS {
            return None;
        }
        Some(left.round() as u32)
    }
}

pub trait Book: Send + Sync {
    /// `None` after the last chapter.
    fn sentences(&self, chapter: u32) -> Result<Option<Vec<Sentence>>, String>;
}

/// Each sentence of [`Book::sentences`] of a narrated book is one part of the narration (a `par`).
pub trait Narration: Send + Sync {
    /// The samples are at [`RATE`].
    fn clip(&self, chapter: u32, index: usize) -> Result<Vec<f32>, String>;
}

pub type Loader = Box<dyn FnOnce() -> Result<Box<dyn Synth>, TtsError> + Send>;

pub struct OtherVoice {
    pub voice: String,
    pub revision: String,
    pub mark: Mark,
    pub min_words: usize,
    pub loader: Loader,
}

#[derive(Debug, Clone)]
pub(crate) struct Speaker {
    pub(crate) voice: String,
    pub(crate) revision: String,
    pub(crate) mark: Mark,
}

struct Other {
    speaker: Speaker,
    synth: Option<Box<dyn Synth>>,
    loader: Option<Loader>,
}

pub(crate) struct Voices {
    synth: Option<Box<dyn Synth>>,
    loader: Option<Loader>,
    others: HashMap<String, Other>,
}

impl Voices {
    pub(crate) fn new(loader: Loader, others: HashMap<String, OtherVoice>) -> Voices {
        Voices {
            synth: None,
            loader: Some(loader),
            others: others
                .into_iter()
                .map(|(lang, other)| {
                    let speaker = Speaker {
                        voice: other.voice,
                        revision: other.revision,
                        mark: other.mark,
                    };
                    let other = Other {
                        speaker,
                        synth: None,
                        loader: Some(other.loader),
                    };
                    (lang, other)
                })
                .collect(),
        }
    }

    pub(crate) fn speaker(&self, lang: Option<&str>) -> Option<&Speaker> {
        Some(&self.others.get(lang?)?.speaker)
    }

    pub(crate) fn load(&mut self, lang: &str) -> bool {
        let Some(other) = self.others.get_mut(lang) else {
            return false;
        };
        if other.synth.is_some() {
            return true;
        }
        match other.loader.take().map(|load| load()) {
            Some(Ok(synth)) => {
                other.synth = Some(synth);
                true
            }
            failed => {
                let error = failed
                    .and_then(Result::err)
                    .map_or_else(String::new, |e| e.to_string());
                // Not UI text: a note of the log for developers.
                log::warn!(
                    "the voice of {lang} did not load, the voice of the book reads: {error}"
                );
                self.others.remove(lang);
                false
            }
        }
    }

    pub(crate) fn synth(&mut self, lang: Option<&str>) -> Result<&mut Box<dyn Synth>, String> {
        if let Some(other) = lang.and_then(|l| self.others.get_mut(l))
            && let Some(synth) = other.synth.as_mut()
        {
            return Ok(synth);
        }
        if self.synth.is_none() {
            let load = self
                .loader
                .take()
                .ok_or_else(|| text!("tts-voice-did-not-load").to_owned())?;
            self.synth = Some(load().map_err(|e| e.to_string())?);
        }
        self.synth
            .as_mut()
            .ok_or_else(|| text!("tts-voice-did-not-load").to_owned())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Preparing,
    Playing,
    Paused,
    Ended,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct NarratorState {
    pub status: Status,
    pub sentence: Option<Sentence>,
    pub chapter_seconds_left: Option<u32>,
    pub speed: f32,
    pub word: Option<Range<u32>>,
    /// `word` is all of the text of a clip of a recording: the book gives no word times.
    pub passage: bool,
}

type Pos = (u32, usize);

#[derive(Debug)]
enum Unspoken {
    Voice(String),
    Sentence(String),
}

#[derive(Debug, Clone, PartialEq)]
struct Head {
    pos: Pos,
    samples: usize,
    text: Option<String>,
}

fn head_text(head: Option<&Head>, pos: Pos) -> Option<&str> {
    head.filter(|h| h.pos == pos)
        .and_then(|h| h.text.as_deref())
}

/// A voice (Pocket TTS) can say nothing, or a wrong word, for a text of a few words.
pub const MIN_HEAD_WORDS: usize = 4;

fn word_head(pos: Pos, sentence: &Sentence, offset: u32) -> Option<Head> {
    if offset >= sentence.end {
        return None;
    }
    let from = word_start(sentence, offset);
    let text: String = sentence.text.chars().skip(from).collect();
    (from > 0 && word_count(&text) >= MIN_HEAD_WORDS).then_some(Head {
        pos,
        samples: 0,
        text: Some(text),
    })
}

pub struct Setup {
    pub book: Arc<dyn Book>,
    pub chapter: u32,
    pub offset: u32,
    pub word: bool,
    pub voice: String,
    /// The audio stamp of the pack (`catalog::Pack::audio_stamp`).
    pub revision: String,
    pub mark: Mark,
    pub loader: Loader,
    /// By the primary language ("fr").
    pub others: HashMap<String, OtherVoice>,
    pub cache: Option<Arc<AudioCache>>,
    /// With the audio stamp of its manifest: an audiobook of an older front end still plays.
    pub audiobook: Option<(Arc<dyn Store>, String)>,
    pub output: Arc<dyn Output>,
    pub speed: f32,
    pub paused: bool,
    pub narration: Option<Arc<dyn Narration>>,
}

struct Inner {
    chapters: HashMap<u32, Arc<Vec<Sentence>>>,
    cursor: Pos,
    audio: HashMap<Pos, Arc<Vec<f32>>>,
    pushed: Vec<(u64, Pos)>,
    next_id: u64,
    status: Status,
    speed: f32,
    stop: bool,
    spoken: Spoken,
    end: Option<u32>,
    head: Option<Head>,
    jumps: u64,
    /// False: `cursor` is not at the place of the start yet, because its text loads.
    placed: bool,
}

/// The chapter, the offset, and true to start at the word there, not at its sentence.
pub type StartAt = (u32, u32, bool);

struct Shared {
    book: Arc<dyn Book>,
    voice: String,
    revision: String,
    mark: Mark,
    cache: Option<Arc<AudioCache>>,
    audiobook: Option<(Arc<dyn Store>, String)>,
    output: Arc<dyn Output>,
    narration: Option<Arc<dyn Narration>>,
    start: StartAt,
    inner: Mutex<Inner>,
    changed: Condvar,
}

pub struct Narrator {
    shared: Arc<Shared>,
}

pub fn background_priority() {
    #[cfg(target_os = "macos")]
    // SAFETY: the call changes the QoS class of the calling thread only.
    unsafe {
        libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_UTILITY, 0);
    }
    #[cfg(target_os = "linux")]
    // SAFETY: the calls read the id of the calling thread and set its nice value.
    unsafe {
        let tid = libc::syscall(libc::SYS_gettid) as libc::id_t;
        libc::setpriority(libc::PRIO_PROCESS, tid, 10);
    }
    #[cfg(windows)]
    // SAFETY: the call changes the priority of the calling thread only.
    unsafe {
        use windows::Win32::System::Threading::{
            GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN,
        };
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN);
    }
}

impl Shared {
    fn chapter(&self, chapter: u32) -> Result<Arc<Vec<Sentence>>, String> {
        if let Some(found) = self.inner.lock().chapters.get(&chapter) {
            return Ok(found.clone());
        }
        let found = self.book.sentences(chapter)?;
        let mut inner = self.inner.lock();
        if found.is_none() {
            inner.end = Some(inner.end.map_or(chapter, |e| e.min(chapter)));
        }
        let sentences = Arc::new(found.unwrap_or_default());
        inner.chapters.insert(chapter, sentences.clone());
        Ok(sentences)
    }

    fn next(&self, pos: Pos) -> Result<Option<Pos>, String> {
        let (mut chapter, mut index) = (pos.0, pos.1 + 1);
        loop {
            if self.chapter(chapter)?.len() > index {
                return Ok(Some((chapter, index)));
            }
            if self.inner.lock().end.is_some_and(|end| chapter >= end) {
                return Ok(None);
            }
            chapter += 1;
            index = 0;
        }
    }

    /// It loads no chapter: the feeder asks in a fast loop, and a load can use the disk or the network.
    fn next_loaded(&self, pos: Pos) -> Option<Pos> {
        let inner = self.inner.lock();
        let (mut chapter, mut index) = (pos.0, pos.1 + 1);
        while inner.chapters.get(&chapter)?.len() <= index {
            chapter += 1;
            index = 0;
        }
        Some((chapter, index))
    }

    fn previous(&self, pos: Pos) -> Result<Option<Pos>, String> {
        if pos.1 > 0 {
            return Ok(Some((pos.0, pos.1 - 1)));
        }
        let mut chapter = pos.0;
        while chapter > 0 {
            chapter -= 1;
            let len = self.chapter(chapter)?.len();
            if len > 0 {
                return Ok(Some((chapter, len - 1)));
            }
        }
        Ok(None)
    }

    fn sentence(&self, pos: Pos) -> Option<Sentence> {
        self.inner.lock().chapters.get(&pos.0)?.get(pos.1).cloned()
    }

    fn audio_of(
        &self,
        pos: Pos,
        sentence: &Sentence,
        partial: Option<&str>,
        voices: &mut Voices,
    ) -> Result<(Vec<f32>, Option<usize>), Unspoken> {
        if let Some(narration) = &self.narration {
            let pcm = narration.clip(pos.0, pos.1).map_err(Unspoken::Sentence)?;
            let skip = partial.map(|part| {
                let total = sentence.text.chars().count().max(1);
                let skipped = total.saturating_sub(part.chars().count());
                quiet_before(
                    &pcm,
                    (pcm.len() as f64 * skipped as f64 / total as f64) as usize,
                )
            });
            return Ok((pcm, skip));
        }
        let lang = sentence.lang.as_deref();
        let other = voices.speaker(lang).cloned();
        let book_voice = other.is_none();
        let speaker = other.unwrap_or_else(|| Speaker {
            voice: self.voice.clone(),
            revision: self.revision.clone(),
            mark: self.mark.clone(),
        });
        let book_key = |text: &str, revision: &str| {
            if book_voice {
                audio_key(text, &speaker.voice, revision)
            } else {
                audio_key(text, &speaker.voice, &speaker.revision)
            }
        };
        if let Some(part) = partial
            && let Some((store, revision)) = &self.audiobook
            && let Some(bytes) = store.get(&book_key(&sentence.text, revision))
            && let Ok(pcm) = audio::decode(&bytes, RATE)
        {
            let total = sentence.text.chars().count().max(1);
            let skipped = total.saturating_sub(part.chars().count());
            let at = (pcm.len() as f64 * skipped as f64 / total as f64) as usize;
            let samples = quiet_before(&pcm, at);
            return Ok((pcm, Some(samples)));
        }
        let text = partial.unwrap_or(&sentence.text);
        let key = audio_key(text, &speaker.voice, &speaker.revision);
        let stores = [
            self.audiobook
                .as_ref()
                .map(|(store, revision)| (store.as_ref(), book_key(text, revision))),
            self.cache
                .as_deref()
                .map(|c| (c as &dyn Store, key.clone())),
        ];
        for (store, key) in stores.into_iter().flatten() {
            if let Some(bytes) = store.get(&key)
                && let Ok(pcm) = audio::decode(&bytes, RATE)
            {
                return Ok((pcm, None));
            }
        }
        if let Some(lang) = lang.filter(|_| !book_voice)
            && !voices.load(lang)
        {
            return self.audio_of(pos, sentence, partial, voices);
        }
        let voice = voices
            .synth(lang.filter(|_| !book_voice))
            .map_err(Unspoken::Voice)?;
        let pcm = voice
            .speak(text)
            .map_err(|e| Unspoken::Sentence(e.to_string()))?;
        if let Some(cache) = &self.cache
            && let Ok(bytes) = audio::encode(&pcm, &speaker.mark)
        {
            let _ = cache.put(&key, &bytes);
        }
        Ok((pcm, None))
    }

    fn wanted(&self) -> Result<Option<Pos>, String> {
        let mut pos = self.inner.lock().cursor;
        let mut seconds = 0.0;
        loop {
            if self.chapter(pos.0)?.get(pos.1).is_none() {
                return Ok(None);
            }
            let Some(samples) = self.inner.lock().audio.get(&pos).map(|pcm| pcm.len()) else {
                return Ok(Some(pos));
            };
            seconds += samples as f32 / RATE as f32;
            if seconds > AHEAD_SECONDS {
                return Ok(None);
            }
            match self.next(pos)? {
                Some(next) => pos = next,
                None => return Ok(None),
            }
        }
    }

    fn synthesis(self: &Arc<Self>, mut voices: Voices) {
        background_priority();
        let mut unspoken: Vec<Pos> = Vec::new();
        let mut last_jumps = 0;
        loop {
            let (chapter, jumps) = {
                let inner = self.inner.lock();
                if inner.stop || matches!(inner.status, Status::Failed(_)) {
                    return;
                }
                (inner.cursor.0, inner.jumps)
            };
            if jumps != last_jumps {
                unspoken.clear();
                last_jumps = jumps;
            }
            let wanted = match self.wanted() {
                Ok(w) => w,
                Err(_) => {
                    // The feeder loads the chapter again when the voice comes to it, and its error
                    // fails listening.
                    self.wait_while(jumps, |cursor| cursor.0 == chapter);
                    continue;
                }
            };
            let Some(pos) = wanted else {
                let mut inner = self.inner.lock();
                if !inner.stop {
                    self.changed
                        .wait_for(&mut inner, Duration::from_millis(200));
                }
                continue;
            };
            let Some(sentence) = self.sentence(pos) else {
                continue;
            };
            let partial = head_text(self.inner.lock().head.as_ref(), pos).map(str::to_owned);
            match self.audio_of(pos, &sentence, partial.as_deref(), &mut voices) {
                Ok((pcm, skip)) => {
                    unspoken.clear();
                    let mut inner = self.inner.lock();
                    // A jump can change the wanted text while the voice speaks.
                    if head_text(inner.head.as_ref(), pos) != partial.as_deref() {
                        continue;
                    }
                    let spoken = match (&partial, skip) {
                        (Some(part), None) => part.chars().count(),
                        _ => sentence.text.chars().count(),
                    };
                    let seconds = pcm.len() as f32 / RATE as f32;
                    inner.spoken.add(seconds, spoken);
                    if let Some(samples) = skip {
                        inner.head = Some(Head {
                            pos,
                            samples,
                            text: None,
                        });
                    }
                    inner.audio.insert(pos, Arc::new(pcm));
                    let cursor = inner.cursor;
                    inner.audio.retain(|p, _| {
                        p.0 + 1 >= cursor.0 && (p.0 > cursor.0 || p.1 + 50 >= cursor.1)
                    });
                    self.changed.notify_all();
                }
                Err(Unspoken::Sentence(e)) if unspoken.len() + 1 < UNSPOKEN_IN_A_ROW => {
                    // Not UI text: a note of the log for developers.
                    log::warn!(
                        "listening skips sentence {} of chapter {}: {e}",
                        pos.1,
                        pos.0
                    );
                    let mut inner = self.inner.lock();
                    if inner.jumps != jumps {
                        continue;
                    }
                    unspoken.push(pos);
                    // An empty clip would not play, and the cursor would not pass it.
                    inner
                        .audio
                        .insert(pos, Arc::new(audio::silence(RATE, PAUSE_SENTENCE)));
                    self.changed.notify_all();
                }
                Err(Unspoken::Sentence(e) | Unspoken::Voice(e)) => {
                    let first = unspoken.first().copied().unwrap_or(pos);
                    {
                        let mut inner = self.inner.lock();
                        for silent in unspoken.drain(..) {
                            inner.audio.remove(&silent);
                        }
                    }
                    if let Some(mut inner) = self.wait_while(jumps, |cursor| cursor < first) {
                        inner.status = Status::Failed(e);
                    }
                }
            }
        }
    }

    fn wait_while(&self, jumps: u64, waits: impl Fn(Pos) -> bool) -> Option<MutexGuard<'_, Inner>> {
        let mut inner = self.inner.lock();
        loop {
            if inner.stop || inner.jumps != jumps || matches!(inner.status, Status::Failed(_)) {
                return None;
            }
            if !waits(inner.cursor) {
                return Some(inner);
            }
            self.changed.wait(&mut inner);
        }
    }

    fn pause_after(&self, sentence: &Sentence) -> f32 {
        if self.narration.is_some() {
            0.0
        } else if sentence.heading {
            PAUSE_HEADING
        } else if sentence.ends_paragraph {
            PAUSE_PARAGRAPH
        } else {
            PAUSE_SENTENCE
        }
    }

    fn feed(self: &Arc<Self>) {
        while !self.inner.lock().stop {
            self.step();
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn step(self: &Arc<Self>) {
        let queued = self.output.queued();
        let advance = {
            let mut inner = self.inner.lock();
            if matches!(inner.status, Status::Failed(_) | Status::Ended) {
                return;
            }
            if self.output.state() == OutputState::Lost && inner.status != Status::Paused {
                inner.status = Status::Failed(text!("tts-output-not-answering").to_owned());
                self.changed.notify_all();
                return;
            }
            let mut finished = None;
            inner.pushed.retain(|(id, pos)| {
                let keep = queued.contains(id);
                if !keep {
                    finished = Some(*pos);
                }
                keep
            });
            let ends = if let Some(&(_, pos)) = inner.pushed.first() {
                if pos != inner.cursor {
                    inner.cursor = pos;
                    self.changed.notify_all();
                }
                false
            } else {
                let no_text = inner
                    .chapters
                    .get(&inner.cursor.0)
                    .is_some_and(|sentences| sentences.is_empty());
                finished == Some(inner.cursor) || no_text
            };
            ends.then_some((inner.cursor, inner.jumps))
        };
        if let Some((cursor, jumps)) = advance {
            let next = self.next(cursor);
            let mut inner = self.inner.lock();
            if inner.stop || inner.jumps != jumps {
                return;
            }
            match next {
                Ok(Some(next)) => {
                    inner.cursor = next;
                    self.changed.notify_all();
                }
                Ok(None) => {
                    inner.status = Status::Ended;
                    // `resume` starts the output only while the status is `Paused`.
                    self.output.set_paused(false);
                    return;
                }
                Err(e) => {
                    inner.status = Status::Failed(e);
                    self.changed.notify_all();
                    return;
                }
            }
        }
        let (mut pos, jumps) = {
            let inner = self.inner.lock();
            (inner.cursor, inner.jumps)
        };
        for _ in 0..2 {
            let (pcm, already, speed, skip) = {
                let inner = self.inner.lock();
                (
                    inner.audio.get(&pos).cloned(),
                    inner.pushed.iter().any(|(_, p)| *p == pos),
                    inner.speed,
                    inner
                        .head
                        .as_ref()
                        .filter(|h| h.pos == pos)
                        .map_or(0, |h| h.samples),
                )
            };
            if !already {
                let (Some(pcm), Some(sentence)) = (pcm, self.sentence(pos)) else {
                    break;
                };
                let mut clip = pcm[skip.min(pcm.len())..].to_vec();
                clip.extend(audio::silence(RATE, self.pause_after(&sentence)));
                let clip = stretch(&clip, RATE, speed);
                let mut clip = audio::resample(&clip, RATE, self.output.rate());
                if clip.is_empty() {
                    // The output drops an empty clip, and the cursor would not pass it.
                    clip = audio::silence(self.output.rate(), PAUSE_SENTENCE);
                }
                let mut inner = self.inner.lock();
                if inner.stop || inner.jumps != jumps {
                    return;
                }
                let id = inner.next_id;
                inner.next_id += 1;
                inner.pushed.push((id, pos));
                self.output.push(id, clip);
            }
            match self.next_loaded(pos) {
                Some(next) => pos = next,
                None => break,
            }
        }
        let mut inner = self.inner.lock();
        if matches!(inner.status, Status::Playing | Status::Preparing) {
            inner.status = if inner.pushed.is_empty() {
                Status::Preparing
            } else {
                Status::Playing
            };
        }
    }

    /// A jump that came before the text of the start wins over the start.
    fn place_start(&self) -> Result<(), String> {
        let (chapter, offset, word) = self.start;
        let sentences = self.chapter(chapter);
        let mut inner = self.inner.lock();
        if inner.placed {
            return Ok(());
        }
        let sentences = sentences?;
        let pos = (chapter, sentence_at(&sentences, offset));
        inner.cursor = pos;
        if word {
            inner.head = sentences.get(pos.1).and_then(|s| word_head(pos, s, offset));
        }
        inner.placed = true;
        Ok(())
    }

    fn jump(&self, pos: Pos, head: Option<Head>) {
        let mut inner = self.inner.lock();
        inner.placed = true;
        self.jump_locked(&mut inner, pos, head);
    }

    fn jump_locked(&self, inner: &mut Inner, pos: Pos, head: Option<Head>) {
        let old = inner.head.take();
        for p in [old.as_ref(), head.as_ref()].into_iter().flatten() {
            if head_text(old.as_ref(), p.pos) != head_text(head.as_ref(), p.pos) {
                inner.audio.remove(&p.pos);
            }
        }
        inner.head = head;
        inner.jumps += 1;
        inner.pushed.clear();
        self.output.clear();
        inner.cursor = pos;
        if inner.status == Status::Ended {
            inner.status = Status::Preparing;
        }
        self.changed.notify_all();
    }

    fn played_source(&self, inner: &Inner) -> usize {
        let cursor = inner.cursor;
        let skipped = inner
            .head
            .as_ref()
            .filter(|h| h.pos == cursor)
            .map_or(0, |h| h.samples);
        let played = self
            .output
            .playing()
            .filter(|p| {
                inner
                    .pushed
                    .first()
                    .is_some_and(|(id, pos)| *id == p.id && *pos == cursor)
            })
            .map_or(0.0, |p| {
                p.played as f64 / f64::from(self.output.rate())
                    * f64::from(RATE)
                    * f64::from(inner.speed)
            });
        skipped + played as usize
    }

    fn spoken<'a>(
        &self,
        inner: &'a Inner,
        lead: usize,
    ) -> Option<(&'a Sentence, &'a str, usize, f64)> {
        let cursor = inner.cursor;
        let sentence = inner.chapters.get(&cursor.0)?.get(cursor.1)?;
        let text = head_text(inner.head.as_ref(), cursor).unwrap_or(&sentence.text);
        let before = sentence
            .text
            .chars()
            .count()
            .saturating_sub(text.chars().count());
        let part = match inner.audio.get(&cursor) {
            Some(pcm) if !pcm.is_empty() => {
                let played = self.played_source(inner).saturating_sub(lead);
                (played as f64 / pcm.len() as f64).min(1.0)
            }
            _ => 0.0,
        };
        Some((sentence, text, before, part))
    }

    fn state(&self) -> NarratorState {
        let inner = self.inner.lock();
        let sentence = inner
            .chapters
            .get(&inner.cursor.0)
            .and_then(|c| c.get(inner.cursor.1))
            .cloned();
        let per_char = inner.spoken.per_char();
        let word = self
            .spoken(&inner, 0)
            .map(|(sentence, text, before, part)| {
                if self.narration.is_some() {
                    return sentence.start..sentence.end;
                }
                let range = word_at(text, part);
                let start = word_offset(sentence, before + range.start);
                let end = word_end_offset(sentence, before + range.end);
                start..end.max(start)
            });
        let left = inner.chapters.get(&inner.cursor.0).and_then(|chapter| {
            let mut seconds = 0.0;
            let mut guessed = false;
            for (i, s) in chapter.iter().enumerate().skip(inner.cursor.1) {
                let pos = (inner.cursor.0, i);
                let head = inner.head.as_ref().filter(|h| h.pos == pos);
                let spoken = match inner.audio.get(&pos) {
                    Some(pcm) => {
                        pcm.len().saturating_sub(head.map_or(0, |h| h.samples)) as f32 / RATE as f32
                    }
                    None => {
                        guessed = true;
                        match head.and_then(|h| h.text.as_ref()) {
                            Some(part) => part.chars().count() as f32 * per_char,
                            None => s.text.chars().count() as f32 * per_char,
                        }
                    }
                };
                seconds += spoken + self.pause_after(s);
            }
            if let Some(p) = self.output.playing()
                && inner.pushed.first().is_some_and(|(id, _)| *id == p.id)
            {
                seconds -= p.played as f32 / self.output.rate() as f32 * inner.speed;
            }
            inner.spoken.time_left(seconds, guessed, inner.speed)
        });
        NarratorState {
            status: inner.status.clone(),
            sentence,
            chapter_seconds_left: left,
            speed: inner.speed,
            word,
            passage: self.narration.is_some(),
        }
    }
}

/// So that the word that plays is not skipped.
const PLACE_LEAD: usize = RATE as usize * 3 / 10;

const QUIET_WINDOW: usize = RATE as usize / 100;

const QUIET_REACH: usize = RATE as usize * 4 / 10;

fn quiet_before(pcm: &[f32], at: usize) -> usize {
    let at = at.min(pcm.len());
    if at < QUIET_WINDOW {
        return 0;
    }
    let first = at.saturating_sub(QUIET_REACH);
    let step = QUIET_WINDOW / 2;
    let mut best = (f32::MAX, at);
    let mut end = at;
    while end >= QUIET_WINDOW && end - QUIET_WINDOW >= first {
        let start = end - QUIET_WINDOW;
        let energy: f32 = pcm[start..end].iter().map(|v| v * v).sum();
        if energy < best.0 {
            best = (energy, start + QUIET_WINDOW / 2);
        }
        end -= step;
    }
    best.1
}

pub fn sentence_at(sentences: &[Sentence], offset: u32) -> usize {
    sentences
        .iter()
        .position(|s| s.end > offset)
        .unwrap_or(sentences.len().saturating_sub(1))
}

impl Narrator {
    pub fn start(setup: Setup) -> Narrator {
        setup.output.set_paused(setup.paused);
        let shared = Arc::new(Shared {
            book: setup.book,
            voice: setup.voice,
            revision: setup.revision,
            mark: setup.mark,
            cache: setup.cache,
            audiobook: setup.audiobook,
            output: setup.output,
            narration: setup.narration,
            start: (setup.chapter, setup.offset, setup.word),
            inner: Mutex::new(Inner {
                chapters: HashMap::new(),
                cursor: (setup.chapter, 0),
                audio: HashMap::new(),
                pushed: Vec::new(),
                next_id: 0,
                status: if setup.paused {
                    Status::Paused
                } else {
                    Status::Preparing
                },
                speed: setup.speed.clamp(0.5, 3.0),
                stop: false,
                spoken: Spoken::default(),
                end: None,
                head: None,
                jumps: 0,
                placed: false,
            }),
            changed: Condvar::new(),
        });
        let start = shared.clone();
        let voices = Voices::new(setup.loader, setup.others);
        let _ = std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name("listen synthesis".to_owned())
            .spawn(move || {
                if let Err(e) = start.place_start() {
                    start.inner.lock().status = Status::Failed(e);
                    return;
                }
                let feeder = start.clone();
                let _ = std::thread::Builder::new()
                    // Not UI text: the name of a thread.
                    .name("listen feeder".to_owned())
                    .spawn(move || feeder.feed());
                start.synthesis(voices);
            });
        Narrator { shared }
    }

    pub fn state(&self) -> NarratorState {
        self.shared.state()
    }

    pub fn place(&self) -> Option<(u32, u32)> {
        let inner = self.shared.inner.lock();
        let (sentence, text, before, part) = self.shared.spoken(&inner, PLACE_LEAD)?;
        let mut word = before + word_at(text, part).start;
        let rest: String = sentence.text.chars().skip(word).collect();
        if word_count(&rest) < MIN_HEAD_WORDS {
            word = 0;
        }
        Some((sentence.chapter, word_offset(sentence, word)))
    }

    /// Where another voice goes on.
    pub fn goes_on_at(&self) -> StartAt {
        if !self.shared.inner.lock().placed {
            return self.shared.start;
        }
        match self.place() {
            Some((chapter, offset)) => (chapter, offset, true),
            // The chapter has no text.
            None => (self.shared.inner.lock().cursor.0, 0, false),
        }
    }

    pub fn pause(&self) {
        let mut inner = self.shared.inner.lock();
        if matches!(inner.status, Status::Playing | Status::Preparing) {
            inner.status = Status::Paused;
            self.shared.output.set_paused(true);
        }
    }

    pub fn resume(&self) {
        let mut inner = self.shared.inner.lock();
        if inner.status == Status::Paused {
            inner.status = Status::Preparing;
            self.shared.output.set_paused(false);
        }
    }

    /// Without the text of the start, there is no step: the start thread shows why it did not load.
    pub fn forward(&self) {
        if self.shared.place_start().is_err() {
            return;
        }
        let cursor = self.shared.inner.lock().cursor;
        if let Ok(Some(next)) = self.shared.next(cursor) {
            self.shared.jump(next, None);
        }
    }

    pub fn back(&self) {
        if self.shared.place_start().is_err() {
            return;
        }
        let (cursor, played) = {
            let inner = self.shared.inner.lock();
            let played = self
                .shared
                .output
                .playing()
                .filter(|p| inner.pushed.first().is_some_and(|(id, _)| *id == p.id))
                .map_or(0.0, |p| p.played as f32 / self.shared.output.rate() as f32);
            (inner.cursor, played)
        };
        let target = if played > 2.0 {
            Some(cursor)
        } else {
            self.shared.previous(cursor).ok().flatten()
        };
        self.shared.jump(target.unwrap_or(cursor), None);
    }

    pub fn seek(&self, chapter: u32, offset: u32) -> Result<(), String> {
        let sentences = self.shared.chapter(chapter)?;
        let pos = (chapter, sentence_at(&sentences, offset));
        let head = sentences.get(pos.1).and_then(|s| word_head(pos, s, offset));
        self.shared.jump(pos, head);
        Ok(())
    }

    pub fn set_speed(&self, speed: f32) {
        let mut inner = self.shared.inner.lock();
        let played = self.shared.played_source(&inner);
        inner.speed = speed.clamp(0.5, 3.0);
        let cursor = inner.cursor;
        let text = head_text(inner.head.as_ref(), cursor).map(str::to_owned);
        let head = match inner.audio.get(&cursor) {
            Some(pcm) => Some(Head {
                pos: cursor,
                samples: quiet_before(pcm, played),
                text,
            }),
            None => inner.head.clone().filter(|h| h.pos == cursor),
        };
        self.shared.jump_locked(&mut inner, cursor, head);
    }

    pub fn stop(&self) {
        // Under the lock: when it returns, no other stop empties the output, which the next narrator
        // uses.
        let mut inner = self.shared.inner.lock();
        if !inner.stop {
            inner.stop = true;
            self.shared.output.clear();
            self.shared.output.set_paused(false);
            self.shared.changed.notify_all();
        }
    }
}

impl Drop for Narrator {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
#[path = "narrator_tests.rs"]
mod tests;
