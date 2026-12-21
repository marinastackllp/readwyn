//! Listening: a book read aloud from a place, sentence by sentence
//! (`docs/reading/listening.md`, "Listening in the reader").
//!
//! - The voice gets one sentence, or one joined unit ([`crate::text::join_short`]), at a
//!   time: in a text of two sentences, Pocket TTS can stop after the first one ("Hallo.")
//!   and give silence for the rest. The example `make-samples` does the same.
//! - A synthesis thread keeps about five pages ready ahead of the sentence that plays
//!   ([`AHEAD_CHARS`]). It runs at low priority, so the UI stays smooth. It does not
//!   convert the whole book first.
//! - The audio of a sentence comes from the audiobook of the book if it has one, else
//!   from the audio cache, else from the voice. New audio goes into the cache.
//! - A feeder thread keeps the sentence that plays and the next one in the output, at
//!   the speed of the listener. [`Narrator::state`] gives the sentence that plays, so the
//!   reader highlights it and turns the page with it.
//! - A new speed goes on from the place that played, stepped back to a quiet moment
//!   (`quiet_before`). [`Narrator::seek`] and a start with [`Setup::word`] start at the
//!   word of a place: the voice speaks the sentence from that word. The head of the
//!   sentence at the cursor (`Head`) holds where its clip starts. A jump to another
//!   place starts its sentence whole.
//! - A sentence that the voice or the narration cannot speak is skipped with a note in the
//!   log: it plays as a short silence. [`UNSPOKEN_IN_A_ROW`] sentences in a row that do
//!   not speak fail listening.

use ryn_text::text;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use parking_lot::{Condvar, Mutex};

use crate::TtsError;
use crate::audio::{self, Mark, RATE};
use crate::cache::{AudioCache, Store};
use crate::engine::Synth;
use crate::output::Output;
use crate::stretch::stretch;
use crate::text::{
    Sentence, audio_key, word_at, word_count, word_end_offset, word_offset, word_start,
};

/// The characters of text that the synthesis keeps ready ahead of the sentence that
/// plays: about five pages.
pub const AHEAD_CHARS: usize = 9_000;

/// The sentences in a row that do not speak before listening and Create audiobook fail.
/// One sentence that the voice or the narration cannot speak is skipped, with a note in
/// the log. A voice that fails sentence after sentence speaks nothing: the error shows.
pub const UNSPOKEN_IN_A_ROW: usize = 3;

/// The pause after a sentence, after the last sentence of a paragraph, and after a
/// heading, in seconds.
pub const PAUSE_SENTENCE: f32 = 0.25;
pub const PAUSE_PARAGRAPH: f32 = 0.55;
pub const PAUSE_HEADING: f32 = 0.9;

/// The seconds of speech for each character of text, before the voice has spoken: the
/// estimate of the time left. Each sentence that the voice speaks corrects it.
pub const SECONDS_PER_CHAR: f32 = 0.068;

/// The weight of [`SECONDS_PER_CHAR`] in the estimate, in characters: about two
/// sentences. One short sentence ("121.", which takes 0.4 s for each character) then
/// hardly moves the estimate.
const PRIOR_CHARS: f32 = 200.0;

/// The characters that the voice speaks before its speed alone gives the time left, about
/// six sentences. Until then the time left counts on [`SECONDS_PER_CHAR`]. On a long
/// chapter that estimate moves by many minutes within seconds ("9 h 5 min", then "8 h 20
/// min"), so a long time left waits ([`LONG_GUESS`]), and then counts on the speech alone.
const MEASURED_CHARS: f32 = 600.0;

/// The time left, in seconds, from which a guess waits for [`MEASURED_CHARS`]: half an
/// hour. The error of a shorter guess is a minute or two.
const LONG_GUESS: f32 = 1800.0;

/// The speech that the voice has made, for the estimate of the time left.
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

    /// The seconds for each character: all the speech so far, with [`SECONDS_PER_CHAR`]
    /// for [`PRIOR_CHARS`] characters until the voice has spoken [`MEASURED_CHARS`], then
    /// the speech alone.
    pub(crate) fn per_char(&self) -> f32 {
        if self.measured() {
            return self.seconds / self.chars;
        }
        (self.seconds + SECONDS_PER_CHAR * PRIOR_CHARS) / (self.chars + PRIOR_CHARS)
    }

    /// True once the voice has spoken [`MEASURED_CHARS`]: its speed gives the time left.
    pub(crate) fn measured(&self) -> bool {
        self.chars >= MEASURED_CHARS
    }

    /// The time left in seconds (`seconds`, at speed 1) at `speed`. `None` for a long time
    /// left ([`LONG_GUESS`]) while a part of it is a guess (`guessed`: a sentence without
    /// audio yet) and the voice has not spoken enough to measure its speed.
    pub(crate) fn time_left(&self, seconds: f32, guessed: bool, speed: f32) -> Option<u32> {
        let left = seconds.max(0.0) / speed;
        if guessed && !self.measured() && left >= LONG_GUESS {
            return None;
        }
        Some(left.round() as u32)
    }
}

/// The text of a book, chapter by chapter.
pub trait Book: Send + Sync {
    /// The sentences of chapter `chapter` (spine order). `None` after the last chapter.
    fn sentences(&self, chapter: u32) -> Result<Option<Vec<Sentence>>, String>;
}

/// The narration of a book with media overlays (`docs/reading/listening.md`, "Listening in the
/// reader"): the book's own audio for each sentence of [`Book::sentences`]. A sentence of a
/// narrated book is one part of the narration (a `par`), so its clip plays whole and in order, with
/// no pause after it: the recording has its own pauses. Back, Forward, a seek, and "Listen from
/// here" move by parts.
pub trait Narration: Send + Sync {
    /// The samples at [`RATE`] of the clip of sentence `index` of chapter `chapter`.
    fn clip(&self, chapter: u32, index: usize) -> Result<Vec<f32>, String>;
}

/// Makes the voice. The synthesis thread calls it once, on its own thread.
pub type Loader = Box<dyn FnOnce() -> Result<Box<dyn Synth>, TtsError> + Send>;

/// The voice that reads the passages of one other language ([`Sentence::lang`]):
/// `docs/reading/listening.md`, "Which voice speaks".
pub struct OtherVoice {
    pub voice: String,
    /// The audio stamp of its pack, for the keys of its audio.
    pub revision: String,
    pub mark: Mark,
    pub loader: Loader,
}

/// The identity of a voice in the keys and the tags of its audio.
#[derive(Debug, Clone)]
pub(crate) struct Speaker {
    pub(crate) voice: String,
    pub(crate) revision: String,
    pub(crate) mark: Mark,
}

/// The voice of another language in [`Voices`].
struct Other {
    speaker: Speaker,
    synth: Option<Box<dyn Synth>>,
    loader: Option<Loader>,
}

/// The voices of a run of listening or of Create audiobook: the voice of the book, and
/// the voice of each other language ([`Setup::others`]), each made on its first sentence.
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

    /// The voice of another language that reads a sentence of `lang`, if there is one.
    /// `None`: the voice of the book reads it.
    pub(crate) fn speaker(&self, lang: Option<&str>) -> Option<&Speaker> {
        Some(&self.others.get(lang?)?.speaker)
    }

    /// Makes the voice of the language `lang`, once. A voice that does not load leaves
    /// the voices: the voice of the book reads its sentences. True: the voice is there.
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

    /// The voice that speaks a sentence of `lang`: the voice of that language after
    /// [`Voices::load`], else the voice of the book, made on its first call. An error: the
    /// voice of the book did not load.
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

/// What listening does now.
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    /// The sentence to play is not ready yet.
    Preparing,
    Playing,
    Paused,
    /// The book ended.
    Ended,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct NarratorState {
    pub status: Status,
    /// The sentence that plays, or that plays next.
    pub sentence: Option<Sentence>,
    /// An estimate of the seconds left in the chapter, at the speed.
    pub chapter_seconds_left: Option<u32>,
    pub speed: f32,
    /// The word that plays: its canonical range in the chapter. An estimate.
    pub word: Option<Range<u32>>,
}

/// The place of a sentence: its chapter and its index in the chapter.
type Pos = (u32, usize);

/// Why a sentence has no audio.
#[derive(Debug)]
enum Unspoken {
    /// The voice did not load: no sentence speaks.
    Voice(String),
    /// The voice or the narration could not speak this sentence.
    Sentence(String),
}

/// Where the clip of the sentence at `pos` starts, if not at its first sample.
#[derive(Debug, Clone, PartialEq)]
struct Head {
    pos: Pos,
    /// The samples (at [`RATE`]) of the audio of `pos` that the clip skips.
    samples: usize,
    /// The text that the voice speaks for `pos`: the sentence from a word on. `None`:
    /// the whole sentence.
    text: Option<String>,
}

/// The text that `head` wants spoken for `pos`. `None`: the whole sentence.
fn head_text(head: Option<&Head>, pos: Pos) -> Option<&str> {
    head.filter(|h| h.pos == pos)
        .and_then(|h| h.text.as_deref())
}

/// The fewest words of a text that the voice speaks from a word on. A voice can say
/// nothing, or a wrong word, for a text of a few words (Pocket TTS), so a place nearer
/// the end of its sentence starts the whole sentence.
pub const MIN_HEAD_WORDS: usize = 4;

/// The head of the sentence `sentence` at `pos` that starts at the word that holds
/// `offset`. `None` for its first word, for an offset after it, and for a word with
/// fewer than [`MIN_HEAD_WORDS`] words from it to the end.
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

/// Where listening starts and how it sounds.
pub struct Setup {
    pub book: Arc<dyn Book>,
    pub chapter: u32,
    /// The canonical offset in the chapter: listening starts at the sentence that holds
    /// it, or the first one after it.
    pub offset: u32,
    /// True: listening starts at the word that holds `offset`, not at the start of its
    /// sentence.
    pub word: bool,
    pub voice: String,
    /// The audio stamp of the pack (`catalog::Pack::audio_stamp`), for the keys of the
    /// audio.
    pub revision: String,
    pub mark: Mark,
    pub loader: Loader,
    /// The voice of each other language that a ready voice reads, by its primary
    /// language ("fr"). A passage of a language without an entry, or whose voice does not
    /// load, is read by `voice`.
    pub others: HashMap<String, OtherVoice>,
    pub cache: Option<Arc<AudioCache>>,
    /// The audiobook of the book, with the audio stamp of its manifest: an audiobook of
    /// an older front end still plays.
    pub audiobook: Option<(Arc<dyn Store>, String)>,
    pub output: Arc<dyn Output>,
    pub speed: f32,
    /// The narration of the book: its clips play instead of the voice, and the mark covers
    /// the whole sentence (the part of the narration) that plays. `None`: the voice reads.
    pub narration: Option<Arc<dyn Narration>>,
}

struct Inner {
    chapters: HashMap<u32, Arc<Vec<Sentence>>>,
    cursor: Pos,
    audio: HashMap<Pos, Arc<Vec<f32>>>,
    /// The clips in the output: their ids and places.
    pushed: Vec<(u64, Pos)>,
    next_id: u64,
    status: Status,
    speed: f32,
    stop: bool,
    /// The speech so far, for the estimate of the time left.
    spoken: Spoken,
    /// The first chapter after the last one, once it is known.
    end: Option<u32>,
    /// Where the clip of the sentence at the cursor starts. A jump sets it or clears it.
    head: Option<Head>,
    /// The count of the jumps: a clip made before a jump does not go into the output.
    jumps: u64,
}

struct Shared {
    book: Arc<dyn Book>,
    voice: String,
    revision: String,
    mark: Mark,
    cache: Option<Arc<AudioCache>>,
    audiobook: Option<(Arc<dyn Store>, String)>,
    output: Arc<dyn Output>,
    narration: Option<Arc<dyn Narration>>,
    inner: Mutex<Inner>,
    changed: Condvar,
}

/// A book that is read aloud. Dropping it stops the listening.
pub struct Narrator {
    shared: Arc<Shared>,
    stopped: Arc<AtomicBool>,
}

/// Lowers the priority of this thread: synthesis gives way to the UI.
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
    /// The sentences of `chapter`, loaded on the first call.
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

    /// The place after `pos`, across chapters. `None` at the end of the book.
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

    /// The place before `pos`, across chapters.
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

    /// The audio at [`RATE`] of `sentence`, or of `partial` (the sentence from a word on)
    /// if it is given: from the audiobook, the cache, or the voice.
    ///
    /// For a partial text, an audiobook that holds the whole sentence wins: the answer is
    /// the whole audio, with the samples to skip, in proportion to the characters before
    /// the word and stepped back to a quiet moment.
    fn audio_of(
        &self,
        pos: Pos,
        sentence: &Sentence,
        partial: Option<&str>,
        voices: &mut Voices,
    ) -> Result<(Vec<f32>, Option<usize>), Unspoken> {
        if let Some(narration) = &self.narration {
            let pcm = narration.clip(pos.0, pos.1).map_err(Unspoken::Sentence)?;
            // A start at a word skips the head of the clip in proportion to the
            // characters before the word, stepped back to a quiet moment.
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
        // The voice of the language of a passage, if one is ready; else the voice of the
        // book.
        let lang = sentence.lang.as_deref();
        let other = voices.speaker(lang).cloned();
        let book_voice = other.is_none();
        let speaker = other.unwrap_or_else(|| Speaker {
            voice: self.voice.clone(),
            revision: self.revision.clone(),
            mark: self.mark.clone(),
        });
        // The audiobook keys the voice of the book with the stamp of its manifest, and the
        // voice of another language with the stamp of its pack.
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
        // The voice of the language does not load: the voice of the book reads the
        // sentence, with its own keys.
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

    /// The next place within [`AHEAD_CHARS`] of the cursor that has no audio yet.
    fn wanted(&self) -> Result<Option<Pos>, String> {
        let mut pos = self.inner.lock().cursor;
        let mut chars = 0;
        loop {
            let Some(sentence) = self.chapter(pos.0)?.get(pos.1).cloned() else {
                return Ok(None);
            };
            if !self.inner.lock().audio.contains_key(&pos) {
                return Ok(Some(pos));
            }
            chars += sentence.text.len();
            if chars > AHEAD_CHARS {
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
        // The sentences in a row that did not speak ([`UNSPOKEN_IN_A_ROW`]).
        let mut unspoken = 0;
        loop {
            if self.inner.lock().stop {
                return;
            }
            let wanted = match self.wanted() {
                Ok(w) => w,
                Err(e) => {
                    self.inner.lock().status = Status::Failed(e);
                    return;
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
                    unspoken = 0;
                    let mut inner = self.inner.lock();
                    // A jump changed the text wanted for `pos` while the voice spoke.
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
                        // The whole audio of an audiobook: the head skips its start.
                        inner.head = Some(Head {
                            pos,
                            samples,
                            text: None,
                        });
                    }
                    inner.audio.insert(pos, Arc::new(pcm));
                    // Forget the audio far behind the cursor.
                    let cursor = inner.cursor;
                    inner.audio.retain(|p, _| {
                        p.0 + 1 >= cursor.0 && (p.0 > cursor.0 || p.1 + 50 >= cursor.1)
                    });
                    self.changed.notify_all();
                }
                Err(Unspoken::Sentence(e)) if unspoken + 1 < UNSPOKEN_IN_A_ROW => {
                    unspoken += 1;
                    // Not UI text: a note of the log for developers.
                    log::warn!(
                        "listening skips sentence {} of chapter {}: {e}",
                        pos.1,
                        pos.0
                    );
                    let mut inner = self.inner.lock();
                    if head_text(inner.head.as_ref(), pos) != partial.as_deref() {
                        continue;
                    }
                    // A short silence in place of the sentence: an empty clip would not
                    // play, and the cursor would not pass it.
                    inner
                        .audio
                        .insert(pos, Arc::new(audio::silence(RATE, PAUSE_SENTENCE)));
                    self.changed.notify_all();
                }
                Err(Unspoken::Sentence(e) | Unspoken::Voice(e)) => {
                    self.inner.lock().status = Status::Failed(e);
                    return;
                }
            }
        }
    }

    /// The pause after a sentence. A narration has none: the recording has its own.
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

    /// One turn of the feeder: the cursor follows the output, and the output holds the
    /// cursor and the sentence after it.
    fn step(self: &Arc<Self>) {
        let queued = self.output.queued();
        let advance = {
            let mut inner = self.inner.lock();
            if matches!(inner.status, Status::Failed(_) | Status::Ended) {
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
            if let Some(&(_, pos)) = inner.pushed.first() {
                if pos != inner.cursor {
                    inner.cursor = pos;
                    self.changed.notify_all();
                }
                false
            } else {
                finished == Some(inner.cursor)
            }
        };
        if advance {
            let cursor = self.inner.lock().cursor;
            match self.next(cursor) {
                Ok(Some(next)) => {
                    self.inner.lock().cursor = next;
                    self.changed.notify_all();
                }
                Ok(None) => {
                    self.inner.lock().status = Status::Ended;
                    return;
                }
                Err(e) => {
                    self.inner.lock().status = Status::Failed(e);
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
                let clip = audio::resample(&clip, RATE, self.output.rate());
                let mut inner = self.inner.lock();
                // A jump since the turn began: the clip is of the old place or speed.
                if inner.jumps != jumps {
                    return;
                }
                let id = inner.next_id;
                inner.next_id += 1;
                inner.pushed.push((id, pos));
                self.output.push(id, clip);
            }
            match self.next(pos) {
                Ok(Some(next)) => pos = next,
                _ => break,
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

    /// Empties the output and starts again at `pos`, with the clip of `pos` from `head`
    /// (`None`: from its start).
    ///
    /// The audio of a place whose wanted text changes goes: the partial audio of the old
    /// head (a later return to that sentence speaks it whole), and the whole audio of a
    /// sentence that the new head speaks from a word.
    fn jump(&self, pos: Pos, head: Option<Head>) {
        let mut inner = self.inner.lock();
        self.jump_locked(&mut inner, pos, head);
    }

    /// [`Shared::jump`] with the lock held.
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

    /// The samples (at [`RATE`]) of the audio of the cursor that played: the samples that
    /// its head skips, and the part of its clip that the output played, at the speed.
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

    /// The sentence at the cursor, the text that its clip speaks (the head text, else the
    /// sentence), the characters of the sentence before that text, and the part (0 to 1)
    /// of its audio that played, less `lead` samples. Without audio, the part is 0.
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
                // A narration marks the whole part that plays: the book gives no word
                // times.
                if self.narration.is_some() {
                    return sentence.start..sentence.end;
                }
                let range = word_at(text, part);
                let start = word_offset(sentence, before + range.start);
                // A word of the words of a formula marks the whole formula.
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
        }
    }
}

/// The seconds that [`Narrator::place`] steps back, in samples: 0.3 s, so the word that
/// plays is not skipped.
const PLACE_LEAD: usize = RATE as usize * 3 / 10;

/// The length of a window of the search for a quiet moment: 10 ms.
const QUIET_WINDOW: usize = RATE as usize / 100;

/// How far back a restart looks for a quiet moment: 0.4 s.
const QUIET_REACH: usize = RATE as usize * 4 / 10;

/// The sample of `pcm` (at [`RATE`]) where a restart near `at` begins, so that it does
/// not cut a word: the middle of the window of [`QUIET_WINDOW`] with the least energy
/// in the last [`QUIET_REACH`] before `at`. On a tie, the later window wins. Near the
/// start of the audio, the start.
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

/// The index of the sentence of `sentences` that holds `offset`, or the first one after
/// it. The last one if `offset` is after them all.
pub fn sentence_at(sentences: &[Sentence], offset: u32) -> usize {
    sentences
        .iter()
        .position(|s| s.end > offset)
        .unwrap_or(sentences.len().saturating_sub(1))
}

impl Narrator {
    /// Starts to read the book of `setup` aloud.
    pub fn start(setup: Setup) -> Narrator {
        let shared = Arc::new(Shared {
            book: setup.book,
            voice: setup.voice,
            revision: setup.revision,
            mark: setup.mark,
            cache: setup.cache,
            audiobook: setup.audiobook,
            output: setup.output,
            narration: setup.narration,
            inner: Mutex::new(Inner {
                chapters: HashMap::new(),
                cursor: (setup.chapter, 0),
                audio: HashMap::new(),
                pushed: Vec::new(),
                next_id: 0,
                status: Status::Preparing,
                speed: setup.speed.clamp(0.5, 3.0),
                stop: false,
                spoken: Spoken::default(),
                end: None,
                head: None,
                jumps: 0,
            }),
            changed: Condvar::new(),
        });
        let stopped = Arc::new(AtomicBool::new(false));
        // The place of the start, once its chapter is loaded.
        let start = shared.clone();
        let voices = Voices::new(setup.loader, setup.others);
        let (chapter, offset, word) = (setup.chapter, setup.offset, setup.word);
        let _ = std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name("listen synthesis".to_owned())
            .spawn(move || {
                match start.chapter(chapter) {
                    Ok(sentences) if !sentences.is_empty() => {
                        let pos = (chapter, sentence_at(&sentences, offset));
                        let mut inner = start.inner.lock();
                        inner.cursor = pos;
                        if word {
                            inner.head =
                                sentences.get(pos.1).and_then(|s| word_head(pos, s, offset));
                        }
                    }
                    Ok(_) => {
                        let first = start.next((chapter, 0)).ok().flatten();
                        match first {
                            Some(pos) => start.inner.lock().cursor = pos,
                            None => {
                                start.inner.lock().status = Status::Ended;
                                return;
                            }
                        }
                    }
                    Err(e) => {
                        start.inner.lock().status = Status::Failed(e);
                        return;
                    }
                }
                let feeder = start.clone();
                let _ = std::thread::Builder::new()
                    // Not UI text: the name of a thread.
                    .name("listen feeder".to_owned())
                    .spawn(move || feeder.feed());
                start.synthesis(voices);
            });
        Narrator { shared, stopped }
    }

    pub fn state(&self) -> NarratorState {
        self.shared.state()
    }

    /// The chapter and the canonical offset of the word that plays now: an estimate.
    ///
    /// The part of the audio of the sentence that played, less [`PLACE_LEAD`], gives the
    /// word of the text that the clip speaks ([`word_at`]): its start is the place. With fewer than [`MIN_HEAD_WORDS`] words from it to the end, the place
    /// is the start of the sentence. `None` before the chapter of the cursor is loaded.
    pub fn place(&self) -> Option<(u32, u32)> {
        let inner = self.shared.inner.lock();
        let (sentence, text, before, part) = self.shared.spoken(&inner, PLACE_LEAD)?;
        let mut word = before + word_at(text, part).start;
        // Too few words from that word on: the sentence start.
        let rest: String = sentence.text.chars().skip(word).collect();
        if word_count(&rest) < MIN_HEAD_WORDS {
            word = 0;
        }
        Some((sentence.chapter, word_offset(sentence, word)))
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

    /// Goes to the next sentence.
    pub fn forward(&self) {
        let cursor = self.shared.inner.lock().cursor;
        if let Ok(Some(next)) = self.shared.next(cursor) {
            self.shared.jump(next, None);
        }
    }

    /// Goes back to the start of the sentence that plays if more than two seconds of it
    /// played, else to the sentence before it.
    pub fn back(&self) {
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

    /// Starts again at the word of `chapter` that holds `offset`: the voice speaks its
    /// sentence from that word.
    pub fn seek(&self, chapter: u32, offset: u32) {
        if let Ok(sentences) = self.shared.chapter(chapter) {
            let pos = (chapter, sentence_at(&sentences, offset));
            let head = sentences.get(pos.1).and_then(|s| word_head(pos, s, offset));
            self.shared.jump(pos, head);
        }
    }

    /// Plays at `speed` from the place that played, stepped back to a quiet moment. The
    /// audio of the sentence stays: the voice does not speak it again.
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
        if !self.stopped.swap(true, Ordering::SeqCst) {
            let mut inner = self.shared.inner.lock();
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
