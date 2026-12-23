//! Listening on this computer: the downloads of voices, the voice of a book, the reading
//! aloud of the reader, Create audiobook, and the samples.
//!
//! These belong to this computer, as the dictionaries do: the server of another Mac never
//! sees them. The text of a book comes through a [`Fetch`] of its chapters, so a book of
//! another Mac reads aloud here too.

use ryn_text::text;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use parking_lot::Mutex;
use ryn_api::{
    ApiError, ApiResult, AudiobookState, Backend, BookId, BookVoice, DictionaryState, ErrorKind,
    LibraryId, ListenControl, ListenRequest, ListenSource, ListenStart, ListenState, ListenStatus,
    RenderChapter, SpeakLanguage, SpeakSettings, VoiceCredit, VoiceOption, VoicePack, VoiceQuality,
};
use ryn_tts::audio::Mark;
use ryn_tts::audiobook::{self, Job, Outcome, Progress};
use ryn_tts::cache::{AudioCache, CACHE_LIMIT, Folder, Store};
use ryn_tts::catalog::{self, Engine, Pack, Quality, VoiceSpec};
use ryn_tts::engine::Synth;
use ryn_tts::narrator::{self, Book, Narrator, Setup, Status};
use ryn_tts::output::{self, Output};
use ryn_tts::text::{Sentence, chapter_sentences, join_for_voices};

use crate::narration::{BookNarration, KnownNarrations, LastNarration};
use ryn_host::downloads::{self, End, Job as PackJob, file_len, part_of};
use ryn_host::{Host, config};

/// The chapter of a book by its spine index, `None` after the last one.
pub type Fetch = Arc<dyn Fn(u32) -> ApiResult<Option<RenderChapter>> + Send + Sync>;

/// Makes a voice from its spec and the folder of its pack. Tests put a fake here.
pub type VoiceMaker =
    Arc<dyn Fn(&Path, &'static VoiceSpec) -> Result<Box<dyn Synth>, String> + Send + Sync>;

/// The marker file of a pack whose files are complete and checked. It holds the stamp of
/// the pack ([`Pack::stamp`]). A pack without the marker, or with another stamp, is not
/// ready: the next download keeps each file whose size and SHA-256 are right and goes on
/// with each `.part` file from where it stopped.
const READY: &str = "ready";

/// The file of the measured speed of each engine, in the folder of the voices. It is
/// derived, like a cache: the app measures an engine once, after the download of a pack of
/// that engine, and only a measured engine prepares ahead.
const SPEEDS: &str = "speeds.json";

/// The state of the downloads, the listening, and the audiobooks.
#[derive(Default)]
pub struct Listening {
    downloads: Arc<Mutex<HashMap<String, PackJob>>>,
    active: Mutex<Option<Active>>,
    output: Mutex<Option<Arc<dyn Output>>>,
    /// The output of the speech of a term and of a sample, beside the one of listening.
    speech_output: Mutex<Option<Arc<dyn Output>>>,
    audiobooks: Arc<Mutex<HashMap<(LibraryId, BookId), BookJob>>>,
    maker: Mutex<Option<VoiceMaker>>,
    /// The turn of the speech of a term or a sample: a new one stops the one before.
    speech_turn: Mutex<u64>,
    /// The voice of the last term or sample, from the maker of this core.
    term_voice: Mutex<TermVoice>,
    /// The narration of the book file that listening opened last.
    narration: LastNarration,
    /// Whether each reading file has a narration (`BookDetail::narrated`).
    known_narrations: KnownNarrations,
}

struct Active {
    running: Arc<Running>,
    source: ListenSource,
    /// The spine paths of the chapters, as the request gave them.
    chapters: Vec<String>,
    /// The voice that reads. `None` while the narration of the book plays.
    voice: Option<VoiceOption>,
    language: Option<String>,
    fetch: Fetch,
    book_voice: Option<BookVoice>,
    /// The narration of the book, if it has one that plays.
    narration: Option<Arc<BookNarration>>,
}

/// A narrator that plays, shared by the controls of the player bar.
///
/// The lock `active` is never held across a call of the narrator: a seek, a step forward,
/// or a step back loads a chapter through a [`Fetch`] (a read of the book file, or the
/// network), and the poll of the player bar must not wait for it. A control takes the
/// narrator out of `active` and calls it through [`Running::control`].
struct Running {
    narrator: Narrator,
    /// The output of the narrator. The narrator that comes after it uses it too.
    output: Arc<dyn Output>,
    /// Set when the stop of the narrator begins. A control does not start after it.
    stopping: AtomicBool,
    /// Held by the control that runs: a stop waits for it, so no control of this narrator
    /// runs after [`Running::stop`] returns.
    turn: Mutex<()>,
}

impl Running {
    fn new(narrator: Narrator, output: Arc<dyn Output>) -> Arc<Running> {
        Arc::new(Running {
            narrator,
            output,
            stopping: AtomicBool::new(false),
            turn: Mutex::new(()),
        })
    }

    /// Calls `call` with the narrator, unless the narrator stops.
    fn control(&self, call: impl FnOnce(&Narrator)) {
        let _turn = self.turn.lock();
        if self.stopping.load(Ordering::SeqCst) {
            return;
        }
        call(&self.narrator);
        // A stop came during the call: a pause or a jump of the call can come after the
        // stop emptied and unpaused the output. The output is left as the stop leaves
        // it, for the narrator that comes next.
        if self.stopping.load(Ordering::SeqCst) {
            self.output.clear();
            self.output.set_paused(false);
        }
    }

    /// Stops the narrator. The sound stops at once, also while a control runs; the stop
    /// returns once that control ended.
    fn stop(&self) {
        self.stopping.store(true, Ordering::SeqCst);
        self.narrator.stop();
        drop(self.turn.lock());
    }
}

#[derive(Clone)]
struct BookJob {
    stop: Arc<AtomicBool>,
    progress: Arc<Progress>,
    failed: Arc<Mutex<Option<String>>>,
}

/// A book read through a [`Fetch`].
struct FetchBook {
    fetch: Fetch,
    language: String,
    /// The fewest words of one sentence of the voice of the book ([`Engine::min_words`]),
    /// and of the voice of each other language.
    min_words: usize,
    others: HashMap<String, usize>,
}

impl FetchBook {
    fn new(
        fetch: Fetch,
        language: &str,
        engine: Engine,
        others: &HashMap<String, narrator::OtherVoice>,
    ) -> FetchBook {
        FetchBook {
            fetch,
            language: language.to_owned(),
            min_words: engine.min_words(),
            others: others
                .iter()
                .map(|(lang, other)| (lang.clone(), other.min_words))
                .collect(),
        }
    }
}

impl Book for FetchBook {
    fn sentences(&self, chapter: u32) -> Result<Option<Vec<Sentence>>, String> {
        match (self.fetch)(chapter) {
            Ok(Some(mut chapter)) => {
                chapter.lang.get_or_insert_with(|| self.language.clone());
                Ok(Some(join_for_voices(
                    chapter_sentences(&chapter),
                    self.min_words,
                    &self.others,
                )))
            }
            Ok(None) => Ok(None),
            Err(e) => Err(e.message),
        }
    }
}

/// The spine index of the chapter of the place of `request`: the first chapter if the
/// path is not one of the book.
fn chapter_of(request: &ListenRequest) -> u32 {
    request
        .chapters
        .iter()
        .position(|c| *c == request.from.chapter)
        .unwrap_or(0) as u32
}

fn quality(q: Quality) -> VoiceQuality {
    match q {
        Quality::Natural => VoiceQuality::Natural,
        Quality::Standard => VoiceQuality::Standard,
    }
}

/// The words of the accent of a voice: the catalog of `ryn-tts` names each accent with a
/// key, for example "American".
fn accent_words(accent: &str) -> String {
    // Not UI text: the keys of the accents; each arm gives the words of its key.
    let words = match accent {
        "American" => text!("core-accent-american"),
        "Brazilian" => text!("core-accent-brazilian"),
        "British" => text!("core-accent-british"),
        "British · Scottish" => text!("core-accent-british-scottish"),
        "Chinese" => text!("core-accent-chinese"),
        "Czech" => text!("core-accent-czech"),
        "Dutch" => text!("core-accent-dutch"),
        "Finnish" => text!("core-accent-finnish"),
        "Flemish" => text!("core-accent-flemish"),
        "French" => text!("core-accent-french"),
        "German" => text!("core-accent-german"),
        "Italian" => text!("core-accent-italian"),
        "Polish" => text!("core-accent-polish"),
        "Russian" => text!("core-accent-russian"),
        "Spanish" => text!("core-accent-spanish"),
        other => other,
    };
    words.to_owned()
}
fn not_found(what: &str) -> ApiError {
    ApiError::not_found(text!("core-voice-not-found", voice = what))
}

/// The words of the errors of a download of voices.
const VOICE_WORDS: downloads::Words = downloads::Words {
    gone: || text!("core-voice-gone"),
    what: "voice",
    // `Voices/<pack>`.
    levels: 2,
};

/// Downloads the files of `pack` into `folder`, checks each one, and writes the marker, then
/// runs `after` (the measure of the speed of the engine). The marker and `after` run while
/// the download holds its lock ([`downloads::download_then`]): a removal waits for them, so
/// no file of the folder is open when it renames the folder.
fn download_pack(
    http: &dyn ryn_http::HttpClient,
    pack: &Pack,
    folder: &Path,
    job: &PackJob,
    after: impl FnOnce(),
) -> Result<End, String> {
    let files: Vec<downloads::Wanted> = pack
        .all_files()
        .iter()
        .map(|f| downloads::Wanted {
            name: f.name.to_owned(),
            url: f.url.to_owned(),
            size: f.size,
            sha256: f.sha256.to_owned(),
        })
        .collect();
    let lock = downloads::beside(folder);
    downloads::download_then(http, &files, folder, &lock, job, &VOICE_WORDS, || {
        // A removal stopped the download after its last file: no marker, no measure.
        if job.stop.load(Ordering::SeqCst) {
            return Ok(());
        }
        // The mark goes in one step: a stop leaves no part of it.
        let ready = folder.join(READY);
        ryn_api::fs_temp::replace(&ready, pack.stamp().as_bytes()).map_err(|e| {
            downloads::disk(&ready, &e, || text!("core-download-not-written").to_owned())
        })?;
        after();
        Ok(())
    })
}

/// The measured real-time factor of each engine on this computer. An entry that this
/// version does not read (an engine of a newer version) is left out, and the other entries
/// read. A file that does not parse reads as empty.
fn speeds(folder: &Path) -> BTreeMap<Engine, f32> {
    let held: Option<serde_json::Value> = fs::read(folder.join(SPEEDS))
        .ok()
        .and_then(|b| serde_json::from_slice(ryn_parse::bytes::without_utf8_bom(&b)).ok());
    held.and_then(|held| ryn_host::kept_json::readable::<BTreeMap<Engine, f32>>(&held))
        .and_then(|readable| serde_json::from_value(readable).ok())
        .unwrap_or_default()
}

impl Listening {
    /// True if the reading file of `detail` has a narration that plays: Listen plays it
    /// (`BookDetail::narrated`). The answer is kept for each file.
    pub fn has_narration(&self, detail: &ryn_api::BookDetail) -> bool {
        detail
            .reading_epub()
            .is_some_and(|file| self.known_narrations.of(file))
    }

    /// Replaces the sound output and the maker of the voices: for tests.
    pub fn set_listening_parts(&self, output: Arc<dyn Output>, maker: VoiceMaker) {
        *self.output.lock() = Some(output.clone());
        *self.speech_output.lock() = Some(output);
        *self.maker.lock() = Some(maker);
        // A voice of the old maker does not speak for the new one.
        *self.term_voice.lock() = None;
    }

    fn sound(&self) -> Arc<dyn Output> {
        self.output
            .lock()
            .get_or_insert_with(output::system)
            .clone()
    }

    fn maker(&self) -> VoiceMaker {
        self.maker.lock().clone().unwrap_or_else(|| {
            Arc::new(|folder: &Path, spec: &'static VoiceSpec| {
                ryn_tts::engine::load(folder, spec).map_err(|e| e.to_string())
            })
        })
    }

    fn pack_folder(&self, host: &dyn Host, pack: &str) -> PathBuf {
        host.paths().voices_folder().join(pack)
    }

    /// True if every file of `pack` is on this computer and checked, with its stamp.
    fn pack_ready(&self, host: &dyn Host, pack: &Pack) -> bool {
        self.pack_check(host, pack).unwrap_or(false)
    }

    /// Whether every file of `pack` is on this computer and checked, with its stamp. A
    /// marker that does not read, or an app folder that is gone, gives the message of the
    /// fault: the pack does not look as if it were never downloaded.
    fn pack_check(&self, host: &dyn Host, pack: &Pack) -> Result<bool, String> {
        let mark = self.pack_folder(host, pack.id).join(READY);
        match fs::read_to_string(&mark) {
            Ok(read) => Ok(read.trim() == pack.stamp()),
            Err(e)
                if e.kind() == std::io::ErrorKind::NotFound
                    && host.paths().app_support.is_dir() =>
            {
                Ok(false)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Err(ryn_api::fault::Fault::FolderGone.message())
            }
            Err(e) => Err(downloads::disk(&mark, &e, || {
                text!("core-download-not-read").to_owned()
            })),
        }
    }

    fn pack_info(&self, host: &dyn Host, pack: &Pack) -> VoicePack {
        let job = self.downloads.lock().get(pack.id).cloned();
        let state = match job {
            Some(job) => job.state.lock().clone(),
            None => match self.pack_check(host, pack) {
                Ok(true) => DictionaryState::Ready,
                Ok(false) => DictionaryState::NotDownloaded,
                Err(message) => DictionaryState::Failed { message },
            },
        };
        let folder = self.pack_folder(host, pack.id);
        let kept = if state == DictionaryState::Ready {
            0
        } else {
            pack.all_files()
                .iter()
                .map(|f| {
                    let path = folder.join(f.name);
                    file_len(&path).max(file_len(&part_of(&path))).min(f.size)
                })
                .sum()
        };
        VoicePack {
            id: pack.id.to_owned(),
            quality: if pack.engine == Engine::Piper {
                VoiceQuality::Standard
            } else {
                VoiceQuality::Natural
            },
            languages: pack.languages.iter().map(|l| (*l).to_owned()).collect(),
            size: pack.size(),
            state,
            kept,
        }
    }

    /// True if a Natural voice of `engine` prepares ahead on this computer.
    fn prepares_ahead(&self, host: &dyn Host, engine: Engine) -> bool {
        speeds(&host.paths().voices_folder())
            .get(&engine)
            .is_some_and(|rtf| *rtf < audiobook::KEEPS_UP)
    }

    fn option(&self, host: &dyn Host, spec: &VoiceSpec) -> VoiceOption {
        let pack = catalog::pack(spec.pack);
        let ready = pack.is_some_and(|p| self.pack_ready(host, p));
        let engine = pack.map_or(Engine::Kokoro, |p| p.engine);
        VoiceOption {
            id: spec.id.to_owned(),
            name: spec.name.to_owned(),
            tag: spec.tag.to_owned(),
            accent: accent_words(spec.accent),
            quality: quality(spec.quality),
            pack: spec.pack.to_owned(),
            ready,
            prepares_ahead: spec.quality == Quality::Natural && self.prepares_ahead(host, engine),
        }
    }

    fn ready_specs(&self, host: &dyn Host, language: &str) -> Vec<&'static VoiceSpec> {
        catalog::voices_for(language)
            .into_iter()
            .filter(|v| catalog::pack(v.pack).is_some_and(|p| self.pack_ready(host, p)))
            .collect()
    }

    /// The voice that Automatic picks among the ready voices of `language`, for a book
    /// of variety `variety` ("en-AU"): [`ryn_api::listen::automatic_voice`].
    fn automatic(
        &self,
        host: &dyn Host,
        language: &str,
        variety: Option<&str>,
    ) -> Option<&'static VoiceSpec> {
        let ready = self.ready_voice_options(host, language);
        let pick = ryn_api::listen::automatic_voice(&ready, variety)?;
        catalog::voice(&pick.id)
    }

    /// The voice of a book: the voice chosen for the book (the record `voice_chosen`), then
    /// the voice of the language in Settings, then Automatic among the ready voices of the
    /// language, for the variety of the book (`voice_detected`). Only a ready
    /// voice of the book's language counts.
    pub(crate) fn listening_voice(
        &self,
        host: &dyn Host,
        language: &str,
        book: Option<&BookVoice>,
    ) -> Option<&'static VoiceSpec> {
        let lang = catalog::primary(language);
        let ready = |id: &str| {
            catalog::voice(id).filter(|v| {
                catalog::primary(v.tag) == lang
                    && catalog::pack(v.pack).is_some_and(|p| self.pack_ready(host, p))
            })
        };
        if let Some(found) = book.and_then(|b| b.chosen.as_deref()).and_then(ready) {
            return Some(found);
        }
        let settings = config::Settings::load(host.paths());
        if let Some(found) = settings.speak_voices.get(&lang).and_then(|id| ready(id)) {
            return Some(found);
        }
        let variety = book
            .and_then(|b| b.automatic.as_deref())
            .or_else(|| language.contains(['-', '_']).then_some(language));
        self.automatic(host, &lang, variety)
    }

    /// The download to offer for `language` when none of its voices is ready: its
    /// Natural download, else its first one.
    fn offer(&self, host: &dyn Host, language: &str) -> Option<VoicePack> {
        let lang = catalog::primary(language);
        let packs: Vec<&Pack> = catalog::packs()
            .iter()
            .filter(|p| p.languages.contains(&lang.as_str()))
            .collect();
        packs
            .iter()
            .find(|p| p.engine != Engine::Piper)
            .or_else(|| packs.first())
            .map(|p| self.pack_info(host, p))
    }

    pub fn speak_settings_of(&self, host: &dyn Host, languages: &[String]) -> SpeakSettings {
        let settings = config::Settings::load(host.paths());
        let mut langs: Vec<String> = Vec::new();
        for language in languages.iter().chain(settings.speak_languages.iter()) {
            let lang = catalog::primary(language);
            if !lang.is_empty() && !langs.contains(&lang) {
                langs.push(lang);
            }
        }
        let rows = langs
            .iter()
            .map(|lang| {
                let chosen_id = settings
                    .speak_voices
                    .get(lang)
                    .filter(|id| {
                        catalog::voice(id).is_some_and(|v| {
                            catalog::pack(v.pack).is_some_and(|p| self.pack_ready(host, p))
                        })
                    })
                    .cloned();
                let voice = match &chosen_id {
                    Some(id) => catalog::voice(id),
                    None => self.automatic(host, lang, None),
                };
                let voices: Vec<VoiceOption> = catalog::voices_for(lang)
                    .into_iter()
                    .map(|v| self.option(host, v))
                    .collect();
                SpeakLanguage {
                    language: lang.clone(),
                    voice: voice.map(|v| self.option(host, v)),
                    chosen: chosen_id.is_some(),
                    offer: if voices.iter().any(|v| v.ready) {
                        None
                    } else {
                        self.offer(host, lang)
                    },
                    voices,
                }
            })
            .collect();
        let packs = catalog::packs()
            .iter()
            .map(|p| self.pack_info(host, p))
            .collect();
        // The credits of the ready voices, one line for each source.
        let mut credits: Vec<VoiceCredit> = Vec::new();
        for spec in catalog::voices() {
            let Some(pack) = catalog::pack(spec.pack).filter(|p| self.pack_ready(host, p)) else {
                continue;
            };
            for credit in pack.credits.iter().chain(spec.credits) {
                match credits
                    .iter_mut()
                    .find(|c| c.source == credit.source_words())
                {
                    Some(line) => {
                        if !line.voices.iter().any(|n| n == spec.name) {
                            line.voices.push(spec.name.to_owned());
                        }
                    }
                    None => credits.push(VoiceCredit {
                        voices: vec![spec.name.to_owned()],
                        source: credit.source_words().to_owned(),
                        licence: credit.licence_words().to_owned(),
                        licence_url: credit.licence_url.to_owned(),
                    }),
                }
            }
        }
        SpeakSettings {
            languages: rows,
            packs,
            credits,
        }
    }

    pub fn add_language_to_speak(&self, host: &dyn Host, language: &str) -> ApiResult<()> {
        let lang = catalog::primary(language);
        if lang.is_empty() {
            return Err(ApiError::invalid(text!("core-voice-language-needed")));
        }
        config::Settings::update(host.paths(), |settings| {
            if !settings.speak_languages.contains(&lang) {
                settings.speak_languages.push(lang);
            }
            Ok(())
        })
    }

    pub fn set_voice_of_language(
        &self,
        host: &dyn Host,
        language: &str,
        voice: Option<&str>,
    ) -> ApiResult<()> {
        let lang = catalog::primary(language);
        if let Some(id) = voice {
            let spec = catalog::voice(id).ok_or_else(|| not_found(id))?;
            if catalog::primary(spec.tag) != lang {
                return Err(ApiError::invalid(text!(
                    "core-voice-other-language",
                    voice = spec.name
                )));
            }
        }
        config::Settings::update(host.paths(), |settings| {
            match voice {
                Some(id) => settings.speak_voices.insert(lang, id.to_owned()),
                None => settings.speak_voices.remove(&lang),
            };
            Ok(())
        })
    }

    pub fn start_pack_download(&self, host: &dyn Host, id: &str) -> ApiResult<()> {
        let pack = catalog::pack(id).ok_or_else(|| not_found(id))?;
        if self.pack_ready(host, pack) {
            return Ok(());
        }
        let mut jobs = self.downloads.lock();
        if let Some(job) = jobs.get(id)
            && !matches!(*job.state.lock(), DictionaryState::Failed { .. })
        {
            return Ok(());
        }
        let job = PackJob {
            stop: Arc::new(AtomicBool::new(false)),
            state: Arc::new(Mutex::new(DictionaryState::Downloading {
                done: 0,
                total: Some(pack.size()),
                seconds_left: None,
            })),
        };
        jobs.insert(id.to_owned(), job.clone());
        drop(jobs);
        let state = job.state.clone();
        let http = host.http();
        let folder = self.pack_folder(host, id);
        let voices = host.paths().voices_folder();
        let maker = self.maker();
        let downloads = self.downloads.clone();
        std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name(format!("download {id}"))
            .spawn(move || {
                let result = download_pack(http.as_ref(), pack, &folder, &job, || {
                    measure(pack, &folder, &voices, &maker);
                });
                let mut jobs = downloads.lock();
                if !jobs
                    .get(pack.id)
                    .is_some_and(|j| Arc::ptr_eq(&j.stop, &job.stop))
                {
                    return;
                }
                match result {
                    Ok(_) => {
                        jobs.remove(pack.id);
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

    pub fn stop_pack_download(&self, id: &str) -> ApiResult<()> {
        if let Some(job) = self.downloads.lock().remove(id) {
            job.stop.store(true, Ordering::SeqCst);
        }
        Ok(())
    }

    pub fn remove_pack(&self, host: &dyn Host, id: &str) -> ApiResult<()> {
        let pack = catalog::pack(id).ok_or_else(|| not_found(id))?;
        self.stop_pack_download(id)?;
        // A voice of the pack stops speaking first.
        let playing = self
            .active
            .lock()
            .as_ref()
            .is_some_and(|a| a.voice.as_ref().is_some_and(|v| v.pack == id));
        if playing {
            self.stop_listening();
        }
        let _ = pack;
        // One durable step: a stop leaves the pack whole or gone. A computer that never
        // had a voice has no folder of the voices: the pack is removed already, unless the
        // app folder above it is gone.
        let folder = self.pack_folder(host, id);
        let voices = host.paths().voices_folder();
        let _hold =
            downloads::hold_for_removal(&downloads::beside(&folder)).map_err(ApiError::other)?;
        let removed = if voices.is_dir() {
            ryn_api::fs_temp::remove_folder(&folder)
        } else if host.paths().app_support.is_dir() {
            Ok(())
        } else {
            Err(std::io::Error::from(std::io::ErrorKind::NotFound))
        };
        removed.map_err(|e| match ryn_api::fault::Fault::of_io(&voices, &e) {
            Some(fault) => fault.error(),
            None => {
                log::warn!("the removal of the voices: {}: {e}", voices.display());
                ApiError::other(text!("core-voices-not-removed"))
            }
        })
    }

    /// The voice of each language other than `language` that has a ready voice: the
    /// voice of that language in Settings, else Automatic ([`Self::listening_voice`]).
    /// It reads the passages of a book that the book marks as that language.
    fn other_voices(
        &self,
        host: &dyn Host,
        language: &str,
    ) -> HashMap<String, narrator::OtherVoice> {
        let own = catalog::primary(language);
        let mut languages: Vec<String> = catalog::voices()
            .iter()
            .filter(|v| catalog::pack(v.pack).is_some_and(|p| self.pack_ready(host, p)))
            .map(|v| catalog::primary(v.tag))
            .filter(|lang| *lang != own)
            .collect();
        languages.sort();
        languages.dedup();
        languages
            .into_iter()
            .filter_map(|lang| {
                let spec = self.listening_voice(host, &lang, None)?;
                let pack = catalog::pack(spec.pack)?;
                let other = narrator::OtherVoice {
                    voice: spec.id.to_owned(),
                    revision: pack.audio_stamp(),
                    mark: Mark {
                        voice: spec.id.to_owned(),
                        model: pack.model.to_owned(),
                    },
                    min_words: pack.engine.min_words(),
                    loader: self.voice_maker_for(host, spec),
                };
                Some((lang, other))
            })
            .collect()
    }

    fn voice_maker_for(&self, host: &dyn Host, spec: &'static VoiceSpec) -> narrator::Loader {
        let maker = self.maker();
        let folder = self.pack_folder(host, spec.pack);
        Box::new(move || maker(&folder, spec).map_err(ryn_tts::TtsError::Message))
    }

    fn audio_cache(&self, host: &dyn Host) -> Arc<AudioCache> {
        Arc::new(AudioCache::new(host.paths().listening_cache(), CACHE_LIMIT))
    }

    fn audiobook_folder(&self, host: &dyn Host, library: &LibraryId, book: BookId) -> PathBuf {
        library_folder(host, library).join(book.0.to_string())
    }

    /// Starts to read a book aloud: `fetch` gives its chapters, `book_voice` its voice, and
    /// `book_file` the EPUB file that the reader reads, if it is on this computer.
    ///
    /// A book whose file has a narration that plays reads with its narration, unless
    /// the user chose a voice for the book.
    pub fn listen_with(
        &self,
        host: &dyn Host,
        request: &ListenRequest,
        fetch: Fetch,
        book_voice: Option<BookVoice>,
        book_file: Option<&Path>,
    ) -> ApiResult<ListenStart> {
        let narration = book_file.and_then(|path| self.narration.of(path));
        self.listen_start(host, request, fetch, book_voice, narration)
    }

    /// [`Listening::listen_with`] with the narration of the book, if it has one.
    fn listen_start(
        &self,
        host: &dyn Host,
        request: &ListenRequest,
        fetch: Fetch,
        book_voice: Option<BookVoice>,
        narration: Option<Arc<BookNarration>>,
    ) -> ApiResult<ListenStart> {
        let language = request
            .language
            .clone()
            .unwrap_or_else(|| ryn_api::voice::DEFAULT_LANGUAGE_TAG.to_owned());
        // A voice chosen for the book wins over the narration only if it can read here: a
        // ready voice of the book's language on this computer. A voice chosen on another
        // computer of the library, or whose download was removed, keeps the narration.
        let chosen_voice = narration.is_some()
            && book_voice
                .as_ref()
                .and_then(|v| v.chosen.as_deref())
                .filter(|id| ryn_api::listen::is_voice_id(id))
                .is_some_and(|id| {
                    self.listening_voice(host, &language, book_voice.as_ref())
                        .is_some_and(|spec| spec.id == id)
                });
        if let Some(book) = narration.clone().filter(|_| !chosen_voice) {
            self.stop_listening();
            let speed = config::Settings::load(host.paths())
                .listen_speed
                .unwrap_or(1.0);
            let output = self.sound();
            let narrator = Narrator::start(Setup {
                book: book.clone(),
                chapter: chapter_of(request),
                offset: request.from.offset,
                word: request.word,
                voice: String::new(),
                revision: String::new(),
                mark: Mark {
                    voice: String::new(),
                    model: String::new(),
                },
                // A narrated book needs no voice: the narrator never calls the loader.
                // Not UI text: an error for developers; a narrated book never loads a voice.
                loader: Box::new(|| Err(ryn_tts::TtsError::Missing("no voice".to_owned()))),
                others: HashMap::new(),
                cache: None,
                audiobook: None,
                output: output.clone(),
                speed,
                narration: Some(book),
            });
            self.set_active(Active {
                running: Running::new(narrator, output),
                source: request.source.clone(),
                chapters: request.chapters.clone(),
                voice: None,
                language: request.language.clone(),
                fetch,
                book_voice,
                narration,
            });
            return Ok(ListenStart::Narration);
        }
        let Some(spec) = self.listening_voice(host, &language, book_voice.as_ref()) else {
            let lang = catalog::primary(&language);
            return Ok(ListenStart::NoVoice {
                offer: self.offer(host, &lang),
                language: lang,
            });
        };
        self.stop_listening();
        let pack = catalog::pack(spec.pack).ok_or_else(|| not_found(spec.pack))?;
        let chapter = chapter_of(request);
        // The audiobook plays with the audio stamp of its manifest, so an audiobook of an
        // older front end still plays. A folder without a manifest is a run of now.
        let audiobook: Option<(Arc<dyn Store>, String)> = match &request.source {
            ListenSource::Book { library, book } => {
                let folder = Folder::new(self.audiobook_folder(host, library, *book));
                let revision =
                    audiobook::manifest(&folder).map_or_else(|| pack.audio_stamp(), |m| m.revision);
                Some((Arc::new(folder), revision))
            }
            ListenSource::File(_) => None,
        };
        let speed = config::Settings::load(host.paths())
            .listen_speed
            .unwrap_or(1.0);
        let output = self.sound();
        let others = self.other_voices(host, &language);
        let narrator = Narrator::start(Setup {
            book: Arc::new(FetchBook::new(
                fetch.clone(),
                &language,
                pack.engine,
                &others,
            )),
            chapter,
            offset: request.from.offset,
            word: request.word,
            voice: spec.id.to_owned(),
            revision: pack.audio_stamp(),
            mark: Mark {
                voice: spec.id.to_owned(),
                model: pack.model.to_owned(),
            },
            loader: self.voice_maker_for(host, spec),
            others,
            cache: Some(self.audio_cache(host)),
            audiobook,
            output: output.clone(),
            speed,
            narration: None,
        });
        let voice = self.option(host, spec);
        self.set_active(Active {
            running: Running::new(narrator, output),
            source: request.source.clone(),
            chapters: request.chapters.clone(),
            voice: Some(voice.clone()),
            language: Some(language),
            fetch,
            book_voice,
            narration,
        });
        Ok(ListenStart::Started(voice))
    }

    /// Makes `active` the listening that plays. A listening that a start at the same time
    /// stored stops.
    fn set_active(&self, active: Active) {
        let old = self.active.lock().replace(active);
        if let Some(old) = old {
            old.running.stop();
        }
    }

    pub(crate) fn stop_listening(&self) {
        // The narrator stops outside the lock: the stop waits for a control that runs. A
        // control can still hold the narrator, so dropping it is not enough.
        let old = self.active.lock().take();
        if let Some(old) = old {
            old.running.stop();
        }
    }

    pub fn listen_state_now(&self) -> ListenState {
        // The fields of the listening are copied out of the lock, and the narrator gives
        // its state after the lock is free: the poll of the player bar never waits for a
        // control. The state of a narrator that stopped meanwhile is the last one: the
        // next poll gives Off.
        let (running, source, voice, narrated, book_voice) = {
            let active = self.active.lock();
            let Some(active) = active.as_ref() else {
                return ListenState::default();
            };
            (
                active.running.clone(),
                active.source.clone(),
                active.voice.clone(),
                active.narration.is_some(),
                active.book_voice.clone(),
            )
        };
        let state = running.narrator.state();
        let (chapter, start, end) = state
            .sentence
            .as_ref()
            .map_or((0, 0, 0), |s| (s.chapter, s.start, s.end));
        ListenState {
            status: match state.status {
                Status::Preparing => ListenStatus::Preparing,
                Status::Playing => ListenStatus::Playing,
                Status::Paused => ListenStatus::Paused,
                Status::Ended => ListenStatus::Ended,
                Status::Failed(e) => ListenStatus::Failed(e),
            },
            source: Some(source),
            chapter,
            start,
            end,
            word: state.word,
            narration: voice.is_none(),
            narrated,
            automatic: voice
                .as_ref()
                .is_some_and(|v| ryn_api::voice::picked_automatically(book_voice.as_ref(), &v.id)),
            voice,
            speed: state.speed,
            chapter_seconds_left: state.chapter_seconds_left,
        }
    }

    pub fn control_listening(&self, host: &dyn Host, control: &ListenControl) -> ApiResult<()> {
        match control {
            ListenControl::Stop => {
                self.stop_listening();
                return Ok(());
            }
            ListenControl::Voice(id) => {
                let spec = catalog::voice(id).ok_or_else(|| not_found(id))?;
                return self.go_on_in(host, Some(spec.id));
            }
            ListenControl::Narration => return self.go_on_in(host, None),
            ListenControl::Speed(speed) => {
                // The speed is stored first, whether or not something plays, and before the
                // narrator takes it: otherwise the store waits for the lock of the
                // narrator, and the stored speed comes seconds after the choice.
                let speed = speed.clamp(0.5, 3.0);
                config::Settings::update(host.paths(), |settings| {
                    settings.listen_speed = Some(speed);
                    Ok(())
                })?;
                if let Some((running, _)) = self.running() {
                    running.control(|narrator| narrator.set_speed(speed));
                }
                return Ok(());
            }
            _ => {}
        }
        // The narrator is called after the lock is free: a seek, a step forward, or a step
        // back loads a chapter (`Running`).
        let Some((running, chapters)) = self.running() else {
            return Ok(());
        };
        running.control(|narrator| match control {
            ListenControl::Pause => narrator.pause(),
            ListenControl::Resume => narrator.resume(),
            ListenControl::Forward => narrator.forward(),
            ListenControl::Back => narrator.back(),
            ListenControl::Seek(place) => {
                // The chapter of the place by its spine path; the one that plays if the
                // path is not one of the book.
                let chapter = chapters
                    .iter()
                    .position(|c| *c == place.chapter)
                    .map(|i| i as u32)
                    .or_else(|| narrator.state().sentence.map(|s| s.chapter))
                    .unwrap_or(0);
                narrator.seek(chapter, place.offset);
            }
            ListenControl::Stop
            | ListenControl::Voice(_)
            | ListenControl::Narration
            | ListenControl::Speed(_) => {}
        });
        Ok(())
    }

    /// The narrator that plays and the spine paths of its chapters, copied out of the lock.
    fn running(&self) -> Option<(Arc<Running>, Vec<String>)> {
        let active = self.active.lock();
        let active = active.as_ref()?;
        Some((active.running.clone(), active.chapters.clone()))
    }

    /// Goes on from the word that plays (`Narrator::place`) in voice `voice`, or with the
    /// narration of the book for `None`. The voice chip writes the voice of the book in
    /// Edit details too (the view does it): a voice, or Automatic for the narration.
    fn go_on_in(&self, host: &dyn Host, voice: Option<&str>) -> ApiResult<()> {
        // The fields of the listening are copied out of the lock, and the narrator is asked
        // for its place after the lock is free (`Running`).
        let (running, source, chapters, language, fetch, mut book_voice, narration) = {
            let active = self.active.lock();
            let Some(active) = active.as_ref() else {
                return Ok(());
            };
            (
                active.running.clone(),
                active.source.clone(),
                active.chapters.clone(),
                active.language.clone(),
                active.fetch.clone(),
                active.book_voice.clone(),
                active.narration.clone(),
            )
        };
        let state = running.narrator.state();
        let Some(sentence) = state.sentence else {
            return Ok(());
        };
        // The word that plays, so the new voice goes on from it.
        let (spine, offset) = running
            .narrator
            .place()
            .unwrap_or((sentence.chapter, sentence.start));
        let chapter = chapters.get(spine as usize).cloned().unwrap_or_default();
        let request = ListenRequest {
            source,
            chapters,
            from: ryn_api::ReadingPosition { chapter, offset },
            word: true,
            language,
        };
        let paused = state.status == Status::Paused;
        book_voice.get_or_insert_with(BookVoice::default).chosen = voice.map(str::to_owned);
        let start = self.listen_start(host, &request, fetch, book_voice, narration)?;
        if paused && matches!(start, ListenStart::Started(_) | ListenStart::Narration) {
            self.control_listening(host, &ListenControl::Pause)?;
        }
        Ok(())
    }

    pub fn ready_voice_options(&self, host: &dyn Host, language: &str) -> Vec<VoiceOption> {
        self.ready_specs(host, language)
            .into_iter()
            .map(|v| self.option(host, v))
            .collect()
    }
}

/// Measures how fast the engine of `pack` runs on this computer, once: after the pack
/// becomes ready, if `speeds.json` has no speed of its engine yet.
fn measure(pack: &Pack, folder: &Path, voices: &Path, maker: &VoiceMaker) {
    if speeds(voices).contains_key(&pack.engine) {
        return;
    }
    let Some(spec) = catalog::voices().iter().find(|v| v.pack == pack.id) else {
        return;
    };
    narrator::background_priority();
    let Ok(mut synth) = maker(folder, spec) else {
        return;
    };
    if let Ok(rtf) = audiobook::real_time_factor(synth.as_mut()) {
        store_speed(voices, pack.engine, rtf);
    }
}

/// Writes the measured real-time factor `rtf` of `engine` to `speeds.json` in `voices`, in
/// one step (`ryn_api::fs_temp::replace`). The entries that this version does not read stay
/// (`ryn_host::kept_json`): a newer version does not measure its engines again.
fn store_speed(voices: &Path, engine: Engine, rtf: f32) {
    let mut now = speeds(voices);
    now.insert(engine, rtf);
    let path = voices.join(SPEEDS);
    let lists = ryn_host::kept_json::Lists::default();
    if let Ok(json) = ryn_host::kept_json::bytes_over(&path, &now, lists, &[]) {
        let _ = ryn_api::fs_temp::replace(&path, &json);
    }
}

/// The voice that a sample or a looked-up term speaks in, kept between two calls.
type TermVoice = Option<(&'static str, Box<dyn Synth>)>;

impl Listening {
    fn speech_sound(&self) -> Arc<dyn Output> {
        self.speech_output
            .lock()
            .get_or_insert_with(output::system)
            .clone()
    }

    /// Begins a new speech of a term or a sample: the speech before it stops at once, also
    /// one whose voice still loads. Gives the turn of the new speech for
    /// [`Listening::play_and_wait`].
    fn next_speech_turn(&self) -> u64 {
        let mut turn = self.speech_turn.lock();
        *turn += 1;
        let out = self.speech_sound();
        // With one output for both (tests), the clips of listening stay.
        if out.queued().iter().any(|id| *id > u64::MAX / 2) {
            out.clear();
        }
        *turn
    }

    /// Plays `pcm` (24 kHz), the speech of turn `turn` ([`Listening::next_speech_turn`]), and
    /// returns when it ends or a new speech or a stop comes. If they came first (while the
    /// voice loaded), nothing plays.
    fn play_and_wait(&self, turn: u64, pcm: Vec<f32>) {
        let out = self.speech_sound();
        let id = u64::MAX - turn;
        let clip = ryn_tts::audio::resample(&pcm, ryn_tts::audio::RATE, out.rate());
        {
            // The check and the push hold the turn: a new speech or a stop that comes
            // after the check finds the clip in the output and takes it out.
            let current = self.speech_turn.lock();
            if *current != turn {
                return;
            }
            out.push(id, clip);
        }
        loop {
            std::thread::sleep(std::time::Duration::from_millis(30));
            if *self.speech_turn.lock() != turn {
                return;
            }
            if !out.queued().contains(&id) {
                return;
            }
        }
    }

    /// Stops a sample or a term that speaks, also one whose voice still loads.
    pub fn stop_voice_speech(&self) {
        self.next_speech_turn();
    }

    /// The samples of `spec` speaking `text`, from a voice kept between calls.
    fn term_audio(
        &self,
        host: &dyn Host,
        spec: &'static VoiceSpec,
        text: &str,
    ) -> ApiResult<Vec<f32>> {
        let mut kept = self.term_voice.lock();
        if kept.as_ref().is_none_or(|(id, _)| *id != spec.id) {
            let synth = (self.maker())(&self.pack_folder(host, spec.pack), spec)
                .map_err(ApiError::other)?;
            *kept = Some((spec.id, synth));
        }
        let (_, synth) = kept
            .as_mut()
            .ok_or_else(|| ApiError::other(text!("core-voice-did-not-load")))?;
        synth
            .speak(text)
            .map_err(|e| ApiError::other(e.to_string()))
    }

    pub fn play_sample(&self, host: &dyn Host, id: &str) -> ApiResult<()> {
        let spec = catalog::voice(id).ok_or_else(|| not_found(id))?;
        let ready = catalog::pack(spec.pack).is_some_and(|p| self.pack_ready(host, p));
        let turn = self.next_speech_turn();
        let pcm = if ready {
            self.term_audio(
                host,
                spec,
                ryn_tts::samples::text(&catalog::primary(spec.tag)),
            )?
        } else {
            let clip = ryn_tts::samples::clip(id).ok_or_else(|| {
                ApiError::not_found(text!("core-voice-no-sample", voice = spec.name))
            })?;
            ryn_tts::audio::decode(clip, ryn_tts::audio::RATE)
                .map_err(|e| ApiError::other(e.to_string()))?
        };
        self.play_and_wait(turn, pcm);
        Ok(())
    }

    /// Speaks a looked-up term in the downloaded voice of its book, if the book has one.
    /// Returns `false` if no voice of the language is ready: the system speech speaks.
    pub fn speak_term_with_voice(
        &self,
        host: &dyn Host,
        text: &str,
        language: Option<&str>,
        book_voice: Option<&BookVoice>,
    ) -> ApiResult<bool> {
        let language = language.unwrap_or(ryn_api::voice::DEFAULT_LANGUAGE_TAG);
        let Some(spec) = self.listening_voice(host, language, book_voice) else {
            return Ok(false);
        };
        let turn = self.next_speech_turn();
        let pcm = self.term_audio(host, spec, text)?;
        self.play_and_wait(turn, pcm);
        Ok(true)
    }

    // Create audiobook.

    fn book_job(&self, library: &LibraryId, book: BookId) -> Option<BookJob> {
        self.audiobooks
            .lock()
            .get(&(library.clone(), book))
            .cloned()
    }

    /// The audiobook of a book, with the voice that Create audiobook would use.
    pub fn audiobook_state_with(
        &self,
        host: &dyn Host,
        library: &LibraryId,
        book: BookId,
        language: Option<&str>,
        book_voice: Option<&BookVoice>,
    ) -> AudiobookState {
        if let Some(job) = self.book_job(library, book) {
            if let Some(message) = job.failed.lock().clone() {
                return AudiobookState::Failed { message };
            }
            return AudiobookState::Creating {
                percent: job.progress.percent(),
                seconds_left: job.progress.seconds_left(),
            };
        }
        let folder = Folder::new(self.audiobook_folder(host, library, book));
        if let Some(manifest) = audiobook::manifest(&folder) {
            let voice = catalog::voice(&manifest.voice)
                .map_or(manifest.voice.clone(), |v| v.name.to_owned());
            return AudiobookState::Ready {
                bytes: folder.size(),
                voice,
            };
        }
        let language = language.unwrap_or(ryn_api::voice::DEFAULT_LANGUAGE_TAG);
        let voices = catalog::voices_for(language)
            .into_iter()
            .map(|v| self.option(host, v))
            .filter(|v| v.ready)
            .collect();
        let voice = self
            .listening_voice(host, language, book_voice)
            .map(|v| self.option(host, v));
        let automatic = voice
            .as_ref()
            .is_some_and(|v| ryn_api::voice::picked_automatically(book_voice, &v.id));
        // A stopped run counts only in the voice that Create audiobook uses now.
        let kept = audiobook::kept(&folder)
            .filter(|kept| voice.as_ref().is_some_and(|v| v.id == kept.voice))
            .map(|kept| kept.percent);
        AudiobookState::None {
            voice,
            voices,
            automatic,
            kept,
        }
    }

    /// Starts Create audiobook for a book whose chapters `fetch` gives.
    pub fn create_audiobook_with(
        &self,
        host: &dyn Host,
        library: &LibraryId,
        book: BookId,
        fetch: Fetch,
        language: Option<&str>,
        book_voice: Option<&BookVoice>,
    ) -> ApiResult<()> {
        let language = language.unwrap_or(ryn_api::voice::DEFAULT_LANGUAGE_TAG);
        let spec = self
            .listening_voice(host, language, book_voice)
            .ok_or_else(|| ApiError::invalid(text!("core-voice-none-for-book")))?;
        let pack = catalog::pack(spec.pack).ok_or_else(|| not_found(spec.pack))?;
        let key = (library.clone(), book);
        let job = {
            let mut jobs = self.audiobooks.lock();
            if let Some(job) = jobs.get(&key)
                && job.failed.lock().is_none()
            {
                return Ok(());
            }
            let job = BookJob {
                stop: Arc::new(AtomicBool::new(false)),
                progress: Arc::new(Progress::default()),
                failed: Arc::new(Mutex::new(None)),
            };
            jobs.insert(key.clone(), job.clone());
            job
        };
        let folder = Folder::new(self.audiobook_folder(host, library, book));
        // An audiobook of another voice goes, also a stopped one: its files would never
        // play.
        if audiobook::manifest(&folder).is_some_and(|m| m.voice != spec.id)
            || audiobook::kept(&folder).is_some_and(|k| k.voice != spec.id)
        {
            let _ = fs::remove_dir_all(folder.dir());
        }
        // A run that fails removes a folder that it made: the book is as before the run.
        let fresh = !folder.dir().exists();
        if let Err(e) = make_audiobook_folder(folder.dir()) {
            let mut jobs = self.audiobooks.lock();
            if jobs
                .get(&key)
                .is_some_and(|j| Arc::ptr_eq(&j.stop, &job.stop))
            {
                jobs.remove(&key);
            }
            return Err(e);
        }
        sweep_audiobook(folder.dir());
        let loader = self.voice_maker_for(host, spec);
        let others = self.other_voices(host, language);
        let book_text = FetchBook::new(fetch, language, pack.engine, &others);
        let cache = self.audio_cache(host);
        let jobs = self.audiobooks.clone();
        std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name("create audiobook".to_owned())
            .spawn(move || {
                let stamp = pack.audio_stamp();
                let mark = Mark {
                    voice: spec.id.to_owned(),
                    model: pack.model.to_owned(),
                };
                let result = audiobook::create(Job {
                    book: &book_text,
                    folder: &folder,
                    voice: spec.id,
                    revision: &stamp,
                    mark: &mark,
                    loader,
                    others,
                    cache: Some(&cache),
                    stop: &job.stop,
                    progress: &job.progress,
                });
                let result = at_its_place(result, &folder);
                let mut jobs = jobs.lock();
                if !jobs
                    .get(&key)
                    .is_some_and(|j| Arc::ptr_eq(&j.stop, &job.stop))
                {
                    return;
                }
                match result {
                    Ok(Outcome::Done(_)) | Ok(Outcome::Stopped) => {
                        jobs.remove(&key);
                    }
                    Err(message) => {
                        // A fault (a full disk, a disk error) stopped the run. A folder
                        // that the run made goes with the part of the audiobook in it, so
                        // the book has no audiobook, as before the run, and the disk gets
                        // its space back. A stop keeps the part: the next run goes on. A
                        // folder that the fault does not let go (no access, a read-only
                        // disk, a folder that went away) stays as such a part, as after a
                        // quit or a power loss: the start keeps it ([`sweep_removed`]).
                        // Any other error (a voice that stopped speaking, a chapter that
                        // does not read) keeps the part as a stop does: only a folder
                        // without a part of the audiobook goes.
                        let rolls_back = ryn_api::fault::is_file_fault(&message)
                            || audiobook::kept(&folder).is_none();
                        let removed =
                            if fresh && rolls_back && audiobook::manifest(&folder).is_none() {
                                rename_away(folder.dir()).ok().flatten()
                            } else {
                                None
                            };
                        *job.failed.lock() = Some(message);
                        // The delete does not hold the audiobooks of other books.
                        drop(jobs);
                        if let Some(removed) = removed {
                            let _ = ryn_api::fs_retry::remove_dir_all(&removed);
                        }
                    }
                }
            })
            .map_err(|e| {
                log::warn!("the thread of an audiobook did not start: {e}");
                ApiError::other(text!("core-audiobook-cannot-start"))
            })?;
        Ok(())
    }

    pub fn stop_audiobook_of(&self, library: &LibraryId, book: BookId) {
        if let Some(job) = self.audiobooks.lock().remove(&(library.clone(), book)) {
            job.stop.store(true, Ordering::SeqCst);
        }
    }

    pub fn remove_audiobook_of(
        &self,
        host: &dyn Host,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<()> {
        self.stop_audiobook_of(library, book);
        let folder = self.audiobook_folder(host, library, book);
        if let Some(parent) = folder.parent() {
            sweep_removed_in(parent);
        }
        remove_folder(&folder)
    }

    /// Removes every audiobook of `library`, which was deleted, and stops its runs.
    pub fn remove_audiobooks_of_library(
        &self,
        host: &dyn Host,
        library: &LibraryId,
    ) -> ApiResult<()> {
        self.audiobooks.lock().retain(|(of, _), job| {
            if of == library {
                job.stop.store(true, Ordering::SeqCst);
            }
            of != library
        });
        let folder = library_folder(host, library);
        match ryn_api::fs_temp::remove_folder(&folder) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                let shown = folder.display().to_string();
                log::warn!("the audiobooks of a deleted library: {shown}: {e}");
                Err(ApiError::new(
                    ErrorKind::Io,
                    text!("core-library-folder-stays", folder = shown.as_str()),
                ))
            }
            _ => Ok(()),
        }
    }

    /// Removes the audiobooks of `library` on this computer whose book, or whose library,
    /// `server` no longer has, and stops their runs. If `server` does not answer, they stay.
    pub fn remove_gone_audiobooks(
        &self,
        host: &dyn Host,
        server: &dyn Backend,
        library: &LibraryId,
    ) {
        let Ok(books) = fs::read_dir(library_folder(host, library)) else {
            return;
        };
        let Ok(libraries) = server.libraries() else {
            return;
        };
        if libraries.iter().all(|l| l.id != *library) {
            let _ = self.remove_audiobooks_of_library(host, library);
            return;
        }
        for book in books.flatten() {
            let Some(book) = book.file_name().to_str().and_then(|n| n.parse().ok()) else {
                continue;
            };
            let book = BookId(book);
            if matches!(server.books_details(library, &[book]), Err(e) if e.kind == ErrorKind::NotFound)
                && let Err(e) = self.remove_audiobook_of(host, library, book)
            {
                log::warn!("the audiobook of a removed book: {}", e.message);
            }
        }
    }
}

/// The folder of the audiobooks of `library`.
fn library_folder(host: &dyn Host, library: &LibraryId) -> PathBuf {
    host.paths()
        .audiobooks_folder()
        .join(ryn_api::id_folder_name(&library.0))
}

/// The result of a run of Create audiobook, as the book sees it. A run that ends while its
/// folder is gone (a disk that left, an app folder that the user moved at the end of the run)
/// wrote its manifest into the folder that went away: the book has no audiobook at its
/// place. The run fails with the message of the missing folder, so that the user knows. The
/// audiobook is there again when the folder is back.
fn at_its_place(result: Result<Outcome, String>, folder: &Folder) -> Result<Outcome, String> {
    match result {
        Ok(Outcome::Done(_)) if audiobook::manifest(folder).is_none() => {
            let file = folder.dir().join(audiobook::MANIFEST);
            match fs::read(&file) {
                Err(error) => Err(ryn_api::fault::io_error(&file, &error).message),
                // The manifest reads but does not parse: the disk did not keep what the run
                // wrote.
                Ok(_) => Err(ryn_api::fault::Fault::DiskError.message()),
            }
        }
        other => other,
    }
}

/// Makes the folder of an audiobook, `Audiobooks/<library>/<book>` in the app folder. The
/// app folder stays: if it went away, the step fails with the message of the missing
/// folder, and no folder is made under its old name (`docs/information/storage.md`,
/// "Handle a fault").
fn make_audiobook_folder(dir: &Path) -> ApiResult<()> {
    config::make_folders(dir, 3)
}

/// Removes the folder of an audiobook in one step ([`rename_away`]), then deletes the
/// renamed folder. A stop in the middle leaves the audiobook whole or gone, never a part of
/// it. A missing folder is no error.
fn remove_folder(dir: &Path) -> ApiResult<()> {
    if let Some(removed) = rename_away(dir)? {
        // The audiobook is gone with the rename. Files that do not go now go at the next
        // sweep.
        let _ = ryn_api::fs_retry::remove_dir_all(&removed);
    }
    Ok(())
}

/// Renames the folder of an audiobook to a temporary name beside it, and syncs the folder
/// above: the audiobook is gone in one step. Gives the new name, which the caller deletes;
/// a renamed folder that is left goes with the next sweep ([`sweep_removed`]). `None` if
/// the folder is missing. If the sync fails, the removal fails with the message of the
/// fault.
fn rename_away(dir: &Path) -> ApiResult<Option<PathBuf>> {
    let (Some(parent), Some(name)) = (dir.parent(), dir.file_name()) else {
        return Ok(None);
    };
    if fs::symlink_metadata(dir).is_err() {
        return Ok(None);
    }
    let removed = parent.join(ryn_api::fs_temp::temporary_name(&name.to_string_lossy()));
    ryn_api::fs_retry::rename(dir, &removed).map_err(|e| not_removed(dir, &e))?;
    // If the sync fails, the removal can be lost: the call fails.
    ryn_api::fs_temp::sync_folder_checked(parent).map_err(|e| not_removed(parent, &e))?;
    Ok(Some(removed))
}

/// The error of a removal of an audiobook that failed: the message of the fault of the
/// computer, else a message of its own. The words of the system go to the log.
fn not_removed(path: &Path, error: &std::io::Error) -> ApiError {
    match ryn_api::fault::Fault::of_io(path, error) {
        Some(fault) => fault.error(),
        None => {
            log::warn!("the removal of an audiobook: {}: {error}", path.display());
            ApiError::other(text!("core-audiobook-not-removed"))
        }
    }
}

/// Removes the folders of audiobooks in the folder of the audiobooks of one library that a
/// removal renamed and a stopped process did not delete ([`remove_folder`]). Never the
/// folder of a process that runs.
fn sweep_removed_in(dir: &Path) {
    ryn_api::fs_temp::sweep_folders(dir);
}

/// Removes the temporary files that a stopped process left in the folder of one audiobook
/// and in its folders of audio files: a kill or a power loss in the middle of a write.
/// Never a file of a process that runs.
fn sweep_audiobook(dir: &Path) {
    ryn_api::fs_temp::sweep(dir);
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            ryn_api::fs_temp::sweep(&entry.path());
        }
    }
}

/// Removes the temporary files that a stopped process left in the folder of each voice pack
/// in `voices` (`Voices` of the app folder): a write of the `ready` marker that stopped.
/// Never a file of a process that runs. The core calls it at its start.
pub fn sweep_packs(voices: &Path) {
    let Ok(entries) = fs::read_dir(voices) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            ryn_api::fs_temp::sweep(&entry.path());
        }
    }
}

/// Removes what stopped processes left in `audiobooks` (`Audiobooks` of the app folder):
/// the folders of deleted libraries and of audiobooks that a removal renamed
/// ([`sweep_removed_in`]), and the temporary files of each audiobook ([`sweep_audiobook`]).
/// The core calls it at its start.
pub fn sweep_removed(audiobooks: &Path) {
    sweep_removed_in(audiobooks);
    let Ok(libraries) = fs::read_dir(audiobooks) else {
        return;
    };
    for library in libraries.flatten() {
        if !library.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        sweep_removed_in(&library.path());
        let Ok(books) = fs::read_dir(library.path()) else {
            continue;
        };
        for book in books.flatten() {
            if book.file_type().is_ok_and(|t| t.is_dir()) {
                sweep_audiobook(&book.path());
            }
        }
    }
}

#[cfg(test)]
#[path = "listening_download_tests.rs"]
mod listening_download_tests;

#[cfg(test)]
#[path = "listening_speeds_file_tests.rs"]
mod listening_speeds_file_tests;

#[cfg(test)]
#[path = "listening_audiobook_folder_tests.rs"]
mod listening_audiobook_folder_tests;

#[cfg(test)]
#[path = "listening_resume_tests.rs"]
mod listening_resume_tests;

#[cfg(test)]
#[path = "listening_languages_to_speak_tests.rs"]
mod listening_languages_to_speak_tests;
