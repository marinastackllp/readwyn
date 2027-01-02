use ryn_text::text;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use parking_lot::Mutex;
use ryn_api::{
    ApiError, ApiResult, AudiobookState, Backend, BookId, BookVoice, DictionaryState, ErrorKind,
    LibraryId, ListenControl, ListenRequest, ListenSource, ListenStart, ListenState, ListenStatus,
    ListenTurn, ListenVoice, ReadingPosition, RenderChapter, SpeakLanguage, SpeakSettings,
    VoiceCredit, VoiceOption, VoicePack, VoiceQuality,
};
use ryn_speech::Turn;
use ryn_tts::audio::Mark;
use ryn_tts::audiobook::{self, Job, Outcome, Progress};
use ryn_tts::cache::{AudioCache, CACHE_LIMIT, Folder, Store};
use ryn_tts::catalog::{self, Engine, Pack, Quality, VoiceSpec};
use ryn_tts::engine::Synth;
use ryn_tts::narrator::{self, Book, Narrator, Setup, StartAt, Status};
use ryn_tts::output::{KeptOutput, Output, OutputState};
use ryn_tts::text::{Sentence, chapter_sentences_for, join_for_voices};
use serde::{Deserialize, Serialize};

use crate::narration::{BookNarration, KnownNarrations, LastNarration};
use crate::wanted::Wanted;
use ryn_host::downloads::{self, End, Job as PackJob, file_len, part_of};
use ryn_host::shared_work::{Elsewhere, SharedWork};
use ryn_host::{Host, config};

pub type Fetch = Arc<dyn Fn(u32) -> ApiResult<Option<RenderChapter>> + Send + Sync>;

pub type VoiceMaker =
    Arc<dyn Fn(&Path, &'static VoiceSpec) -> Result<Box<dyn Synth>, String> + Send + Sync>;

const READY: &str = "ready";

const SPEEDS: &str = "speeds.json";

#[derive(Default)]
pub struct Listening {
    speech: ryn_speech::Speech,
    downloads: Arc<Mutex<HashMap<String, PackJob>>>,
    now: Mutex<Now>,
    /// One start at a time: the narrators share the output, and the end of one empties it.
    starting: Mutex<()>,
    output: KeptOutput,
    speech_output: KeptOutput,
    audiobooks: Arc<Mutex<HashMap<(LibraryId, BookId), BookJob>>>,
    maker: Mutex<Option<VoiceMaker>>,
    term_voice: Mutex<TermVoice>,
    narration: LastNarration,
    known_narrations: KnownNarrations,
}

/// Take it before the read of the voice: a slow read can end after a newer creation started.
#[derive(Debug, Clone)]
pub struct CreationTicket {
    number: u64,
    library: LibraryId,
    book: BookId,
}

#[derive(Default)]
struct Now {
    active: Option<Active>,
    wants: Wants,
}

impl Now {
    /// False: a newer listening began, or a "Stop" ended this one.
    fn begin(&mut self, listening: u64) -> bool {
        if listening > self.wants.listening {
            self.wants = Wants {
                listening,
                ..Wants::default()
            };
        }
        self.goes_on(listening)
    }

    fn goes_on(&self, listening: u64) -> bool {
        listening == self.wants.listening && !self.wants.stopped
    }

    fn active_of(&self, listening: u64) -> Option<&Active> {
        let active = self.active.as_ref();
        active.filter(|a| a.asked.listening == listening && self.goes_on(listening))
    }
}

/// What the person wants of the newest listening. A control that comes before the voice waits here.
#[derive(Default)]
struct Wants {
    listening: u64,
    stopped: bool,
    paused: Newest<bool>,
    voice: Newest<ListenVoice>,
    /// Until a narrator takes it.
    place: Newest<Option<ReadingPosition>>,
    /// Each "Forward" and "Back" with its order, until a narrator takes it.
    steps: Vec<(u64, ListenControl)>,
}

impl Wants {
    /// The place, and the steps from there: a newer place wins over a step.
    fn take_moves(&mut self) -> (Option<ReadingPosition>, Vec<ListenControl>) {
        let steps = std::mem::take(&mut self.steps).into_iter();
        let newer = steps.filter(|(order, _)| *order > self.place.order);
        let newer = newer.map(|(_, step)| step).collect();
        (self.place.value.take(), newer)
    }
}

/// The calls can come in any order: the one with the highest number wins.
#[derive(Default)]
struct Newest<T> {
    order: u64,
    value: T,
}

impl<T> Newest<T> {
    fn set(&mut self, order: u64, value: T) {
        if order > self.order {
            *self = Newest { order, value };
        }
    }
}

#[derive(Clone)]
struct Asked {
    listening: u64,
    source: ListenSource,
    chapters: Vec<String>,
    language: Option<String>,
    fetch: Fetch,
    book_voice: Option<BookVoice>,
    narration: Option<Arc<BookNarration>>,
}

struct Active {
    running: Arc<Running>,
    asked: Asked,
    voice: Option<VoiceOption>,
    /// The order of the choice that gave `voice`.
    voice_order: u64,
}

/// Never call the narrator while you hold the lock `now`: a seek or a step loads a chapter (a
/// file read or the network), and the poll of the player bar would wait for it.
struct Running {
    narrator: Narrator,
    output: Arc<dyn Output>,
    stopping: AtomicBool,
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

    fn control(&self, call: impl FnOnce(&Narrator)) {
        let _turn = self.turn.lock();
        if self.stopping.load(Ordering::SeqCst) {
            return;
        }
        call(&self.narrator);
        // A stop during the call already emptied and unpaused the output, and the call can pause or
        // fill it again after that. The next narrator uses the same output.
        if self.stopping.load(Ordering::SeqCst) {
            self.output.clear();
            self.output.set_paused(false);
        }
    }

    /// Where another voice goes on. No control runs after it, so none is lost in between.
    fn end(&self) -> StartAt {
        let _turn = self.turn.lock();
        let at = self.narrator.goes_on_at();
        self.stopping.store(true, Ordering::SeqCst);
        self.narrator.stop();
        at
    }

    /// The lock waits for the control that runs, so no control runs after this returns.
    fn stop(&self) {
        self.stopping.store(true, Ordering::SeqCst);
        self.narrator.stop();
        drop(self.turn.lock());
    }
}

#[derive(Clone)]
struct BookJob {
    run: u64,
    voice: &'static str,
    stop: Arc<AtomicBool>,
    progress: Arc<Progress>,
    failed: Arc<Mutex<Option<String>>>,
}

impl BookJob {
    /// Another process stops only the flag: the job stays in the list until its thread ends.
    fn runs(&self) -> bool {
        !self.stop.load(Ordering::SeqCst) && self.failed.lock().is_none()
    }
}

#[derive(Serialize, Deserialize)]
struct Making {
    run: u64,
    voice: String,
    percent: u32,
    seconds_left: Option<u64>,
}

impl Making {
    fn of(run: u64, voice: &str, progress: &Progress) -> Making {
        Making {
            run,
            voice: voice.to_owned(),
            percent: progress.percent(),
            seconds_left: progress.seconds_left(),
        }
    }
}

fn shared_work(host: &dyn Host, library: &LibraryId, book: BookId) -> SharedWork {
    let library = ryn_api::id_folder_name(&library.0);
    let folder = host.paths().audiobook_work_folder();
    SharedWork::new(folder.join(format!("{library}.{}.lock", book.0)))
}

/// Without the lock, only the other processes do not see the work.
fn hold(work: &SharedWork, goes_on: impl Fn() -> bool) -> Option<downloads::Hold> {
    let folder = work.lock().parent().unwrap_or(work.lock());
    fs::create_dir_all(folder)
        .map_err(|e| e.to_string())
        .and_then(|()| downloads::hold_while(work.lock(), goes_on))
        .unwrap_or_else(|error| {
            log::warn!("the lock of an audiobook: {error}");
            None
        })
}

/// A process sees the stop within half a second, and then ends the sentence that it speaks.
const STOP_WAIT: Duration = Duration::from_secs(10);

struct FetchBook {
    fetch: Fetch,
    language: String,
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
                    chapter_sentences_for(&chapter, &self.others),
                    self.min_words,
                    &self.others,
                )))
            }
            Ok(None) => Ok(None),
            Err(e) => Err(e.message),
        }
    }
}

fn chapter_of(request: &ListenRequest) -> u32 {
    request
        .chapters
        .iter()
        .position(|c| *c == request.from.chapter)
        .unwrap_or(0) as u32
}

fn stored_speed(host: &dyn Host) -> f32 {
    let settings = config::Settings::load(host.paths());
    settings.listen_speed.unwrap_or(1.0).clamp(0.5, 3.0)
}

/// It reads the speed in the turn of the narrator: the last of two callers then gives the last speed.
fn take_speed(host: &dyn Host, running: &Running) {
    running.control(|narrator| {
        let speed = stored_speed(host);
        if narrator.state().speed != speed {
            narrator.set_speed(speed);
        }
    });
}

fn quality(q: Quality) -> VoiceQuality {
    match q {
        Quality::Natural => VoiceQuality::Natural,
        Quality::Standard => VoiceQuality::Standard,
    }
}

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

const VOICE_WORDS: downloads::Words = downloads::Words {
    gone: || text!("core-voice-gone"),
    what: "voice",
    levels: 2,
};

/// The marker and `after` run under the lock of the download: a removal waits for them, so no file
/// is open when it renames the folder.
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
        if job.stop.load(Ordering::SeqCst) {
            return Ok(());
        }
        let ready = folder.join(READY);
        ryn_api::fs_temp::replace(&ready, pack.stamp().as_bytes()).map_err(|e| {
            downloads::disk(&ready, &e, || text!("core-download-not-written").to_owned())
        })?;
        after();
        Ok(())
    })
}

fn speeds(folder: &Path) -> BTreeMap<Engine, f32> {
    let held: Option<serde_json::Value> = fs::read(folder.join(SPEEDS))
        .ok()
        .and_then(|b| serde_json::from_slice(ryn_parse::bytes::without_utf8_bom(&b)).ok());
    held.and_then(|held| ryn_host::kept_json::readable::<BTreeMap<Engine, f32>>(&held))
        .and_then(|readable| serde_json::from_value(readable).ok())
        .unwrap_or_default()
}

impl Listening {
    pub fn new(speaker: Arc<dyn ryn_speech::Speaker>) -> Listening {
        Listening {
            speech: ryn_speech::Speech::new(speaker),
            ..Listening::default()
        }
    }

    pub fn has_narration(&self, detail: &ryn_api::BookDetail) -> bool {
        detail
            .reading_epub()
            .is_some_and(|file| self.known_narrations.of(file))
    }

    pub fn set_listening_parts(&self, output: Arc<dyn Output>, maker: VoiceMaker) {
        self.output.set(output.clone());
        self.speech_output.set(output);
        *self.maker.lock() = Some(maker);
        *self.term_voice.lock() = None;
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

    fn pack_ready(&self, host: &dyn Host, pack: &Pack) -> bool {
        self.pack_check(host, pack).unwrap_or(false)
    }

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
        let of_job = job.map(|job| job.state.lock().clone()).filter(|state| {
            !matches!(state, DictionaryState::Failed { .. }) || !self.pack_ready(host, pack)
        });
        let state = match of_job {
            Some(state) => state,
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
            min_words: engine.min_words(),
        }
    }

    fn ready_specs(&self, host: &dyn Host, language: &str) -> Vec<&'static VoiceSpec> {
        catalog::voices_for(language)
            .into_iter()
            .filter(|v| catalog::pack(v.pack).is_some_and(|p| self.pack_ready(host, p)))
            .collect()
    }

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
                log::warn!("the thread of a download did not start: {e}");
                let message = text!("core-download-cannot-start").to_owned();
                *state.lock() = DictionaryState::Failed {
                    message: message.clone(),
                };
                ApiError::other(message).marked(ryn_api::ErrorMark::SaysWhatFailed)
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
        self.stop_voice_if(|now| {
            let voice = now.active.as_ref().and_then(|a| a.voice.as_ref());
            voice.is_some_and(|v| v.pack == id)
        });
        let _ = pack;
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
        removed.map_err(|e| not_removed(&voices, &e, text!("core-voices-not-removed")))
    }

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

    /// Call it before the first wait of a start: the voice of an older listening ends also if this
    /// start fails.
    pub fn begin_start(&self, listening: u64) {
        self.now.lock().begin(listening);
        self.stop_older();
    }

    pub fn listen_with(
        &self,
        host: &dyn Host,
        request: &ListenRequest,
        fetch: Fetch,
        book_voice: Option<BookVoice>,
        book_file: Option<&Path>,
    ) -> ApiResult<ListenStart> {
        let listening = request.listening;
        let asked = Asked {
            listening,
            source: request.source.clone(),
            chapters: request.chapters.clone(),
            language: request.language.clone(),
            fetch,
            book_voice,
            narration: book_file.and_then(|path| self.narration.of(path)),
        };
        {
            let mut now = self.now.lock();
            if now.begin(listening) {
                now.wants.voice.set(listening, request.voice.clone());
                now.wants.paused.set(listening, request.paused);
            }
        }
        let at = (chapter_of(request), request.from.offset, request.word);
        let start = {
            let _starting = self.starting.lock();
            self.start_voice(host, asked, Some(at))?
        };
        if let Err(e) = self.catch_up(host, listening) {
            self.stop_voice_if(|now| now.active_of(listening).is_some());
            return Err(e);
        }
        Ok(start)
    }

    /// The caller holds the lock `starting`. `at`: `None` for the place of the voice that plays.
    fn start_voice(
        &self,
        host: &dyn Host,
        mut asked: Asked,
        at: Option<StartAt>,
    ) -> ApiResult<ListenStart> {
        let (voice_order, wanted) = {
            let now = self.now.lock();
            if !now.goes_on(asked.listening) {
                return Ok(ListenStart::Stopped);
            }
            (now.wants.voice.order, now.wants.voice.value.clone())
        };
        match wanted {
            ListenVoice::OfBook => {}
            ListenVoice::Voice(id) => asked.book_voice.get_or_insert_default().chosen = Some(id),
            ListenVoice::Narration => asked.book_voice.get_or_insert_default().chosen = None,
        }
        let (book_voice, narration) = (asked.book_voice.as_ref(), asked.narration.as_ref());
        let language = asked
            .language
            .clone()
            .unwrap_or_else(|| ryn_api::voice::DEFAULT_LANGUAGE_TAG.to_owned());
        // The chosen voice can be missing here: another computer chose it, or its download was
        // removed. Then the narration plays.
        let chosen_voice = narration.is_some()
            && book_voice
                .and_then(|v| v.chosen.as_deref())
                .filter(|id| ryn_api::listen::is_voice_id(id))
                .is_some_and(|id| {
                    self.listening_voice(host, &language, book_voice)
                        .is_some_and(|spec| spec.id == id)
                });
        if let Some(book) = narration.cloned().filter(|_| !chosen_voice) {
            let Some((chapter, offset, word)) = self.end_voice(at) else {
                return Ok(ListenStart::Stopped);
            };
            let output = self.output.get();
            let narrator = Narrator::start(Setup {
                book: book.clone(),
                chapter,
                offset,
                word,
                voice: String::new(),
                revision: String::new(),
                mark: Mark {
                    voice: String::new(),
                    model: String::new(),
                },
                // Not UI text: an error for developers; a narrated book never loads a voice.
                loader: Box::new(|| Err(ryn_tts::TtsError::Missing("no voice".to_owned()))),
                others: HashMap::new(),
                cache: None,
                audiobook: None,
                output: output.clone(),
                speed: stored_speed(host),
                paused: self.starts_paused(),
                narration: Some(book),
            });
            let active = Active {
                running: Running::new(narrator, output),
                asked,
                voice: None,
                voice_order,
            };
            return Ok(self.set_active(host, active, ListenStart::Narration));
        }
        let Some(spec) = self.listening_voice(host, &language, book_voice) else {
            let lang = catalog::primary(&language);
            return Ok(ListenStart::NoVoice {
                offer: self.offer(host, &lang),
                language: lang,
            });
        };
        let pack = catalog::pack(spec.pack).ok_or_else(|| not_found(spec.pack))?;
        // The stamp of the manifest, not of the pack: an audiobook of an older front end still
        // plays.
        let audiobook: Option<(Arc<dyn Store>, String)> = match &asked.source {
            ListenSource::Book { library, book } => {
                let folder = Folder::new(self.audiobook_folder(host, library, *book));
                let revision =
                    audiobook::manifest(&folder).map_or_else(|| pack.audio_stamp(), |m| m.revision);
                Some((Arc::new(folder), revision))
            }
            ListenSource::File(_) => None,
        };
        let others = self.other_voices(host, &language);
        let Some((chapter, offset, word)) = self.end_voice(at) else {
            return Ok(ListenStart::Stopped);
        };
        let output = self.output.get();
        let narrator = Narrator::start(Setup {
            book: Arc::new(FetchBook::new(
                asked.fetch.clone(),
                &language,
                pack.engine,
                &others,
            )),
            chapter,
            offset,
            word,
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
            speed: stored_speed(host),
            paused: self.starts_paused(),
            narration: None,
        });
        let voice = self.option(host, spec);
        let active = Active {
            running: Running::new(narrator, output),
            asked,
            voice: Some(voice.clone()),
            voice_order,
        };
        Ok(self.set_active(host, active, ListenStart::Started(voice)))
    }

    fn set_active(&self, host: &dyn Host, active: Active, start: ListenStart) -> ListenStart {
        let running = active.running.clone();
        let goes_on = {
            let mut now = self.now.lock();
            let goes_on = now.goes_on(active.asked.listening);
            if goes_on {
                now.active = Some(active);
            }
            goes_on
        };
        if !goes_on {
            running.stop();
            return ListenStart::Stopped;
        }
        // A speed that was stored during the start found no voice.
        take_speed(host, &running);
        start
    }

    fn starts_paused(&self) -> bool {
        self.now.lock().wants.paused.value
    }

    /// The place where the next voice starts: `at`, or where the old one ends.
    fn end_voice(&self, at: Option<StartAt>) -> Option<StartAt> {
        let old = self.now.lock().active.as_ref().map(|a| a.running.clone());
        let at = at.or_else(|| old.map(|old| old.end()));
        self.stop_voice_if(|_| true);
        at
    }

    fn stop_older(&self) {
        self.stop_voice_if(|now| now.active_of(now.wants.listening).is_none());
    }

    fn stop_voice_if(&self, ends: impl FnOnce(&Now) -> bool) {
        let old = {
            let now = self.now.lock();
            let ends = ends(&now);
            now.active
                .as_ref()
                .filter(|_| ends)
                .map(|a| a.running.clone())
        };
        let Some(old) = old else {
            return;
        };
        // Outside the lock, because the stop waits for a control that runs. The voice leaves its
        // place only after it: a start that finds no voice can use the output.
        old.stop();
        let mut now = self.now.lock();
        if now
            .active
            .as_ref()
            .is_some_and(|a| Arc::ptr_eq(&a.running, &old))
        {
            now.active = None;
        }
    }

    pub fn listen_state_now(&self) -> ListenState {
        let (running, source, voice, narrated, book_voice, listening) = {
            let now = self.now.lock();
            let listening = now.wants.listening;
            let Some(active) = now.active_of(listening) else {
                return ListenState {
                    listening,
                    ..ListenState::default()
                };
            };
            (
                active.running.clone(),
                active.asked.source.clone(),
                active.voice.clone(),
                active.asked.narration.is_some(),
                active.asked.book_voice.clone(),
                listening,
            )
        };
        let state = running.narrator.state();
        let (chapter, start, end) = state
            .sentence
            .as_ref()
            .map_or((0, 0, 0), |s| (s.chapter, s.start, s.end));
        ListenState {
            listening,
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
            passage: state.passage,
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

    pub fn control_listening(
        &self,
        host: &dyn Host,
        turn: ListenTurn,
        control: &ListenControl,
    ) -> ApiResult<()> {
        if let ListenControl::Speed(speed) = control {
            // Store the speed first: the narrator can hold its lock for seconds.
            let speed = speed.clamp(0.5, 3.0);
            config::Settings::update(host.paths(), |settings| {
                settings.listen_speed = Some(speed);
                Ok(())
            })?;
            let running = self.now.lock().active.as_ref().map(|a| a.running.clone());
            if let Some(running) = running {
                take_speed(host, &running);
            }
            return Ok(());
        }
        if let ListenControl::Voice(id) = control {
            catalog::voice(id).ok_or_else(|| not_found(id))?;
        }
        {
            let mut now = self.now.lock();
            if !now.begin(turn.listening) {
                return Ok(());
            }
            let wants = &mut now.wants;
            match control {
                ListenControl::Pause => wants.paused.set(turn.order, true),
                ListenControl::Resume => wants.paused.set(turn.order, false),
                ListenControl::Voice(id) => {
                    wants.voice.set(turn.order, ListenVoice::Voice(id.clone()));
                }
                ListenControl::Narration => wants.voice.set(turn.order, ListenVoice::Narration),
                ListenControl::Seek(place) => wants.place.set(turn.order, Some(place.clone())),
                ListenControl::Forward | ListenControl::Back => {
                    wants.steps.push((turn.order, control.clone()));
                }
                ListenControl::Stop => wants.stopped = true,
                ListenControl::Speed(_) => {}
            }
        }
        if *control == ListenControl::Stop {
            self.stop_older();
            return Ok(());
        }
        self.catch_up(host, turn.listening)
    }

    /// Gives the voice what the person wants and what it does not have yet.
    fn catch_up(&self, host: &dyn Host, listening: u64) -> ApiResult<()> {
        self.change_voice(host, listening)?;
        let running = {
            let now = self.now.lock();
            let active = now.active_of(listening);
            active.map(|a| (a.running.clone(), a.asked.chapters.clone()))
        };
        let Some((running, chapters)) = running else {
            return Ok(());
        };
        let mut seek = Ok(());
        running.control(|narrator| {
            let (paused, (place, steps)) = {
                let mut now = self.now.lock();
                if now.active_of(listening).is_none() {
                    return;
                }
                (now.wants.paused.value, now.wants.take_moves())
            };
            if paused {
                narrator.pause();
            }
            if let Some(place) = place {
                let chapter = chapters
                    .iter()
                    .position(|c| *c == place.chapter)
                    .map(|i| i as u32)
                    .or_else(|| narrator.state().sentence.map(|s| s.chapter))
                    .unwrap_or(0);
                seek = narrator.seek(chapter, place.offset);
            }
            for step in steps {
                match step {
                    ListenControl::Forward => narrator.forward(),
                    ListenControl::Back => narrator.back(),
                    _ => {}
                }
            }
            if !paused {
                narrator.resume();
            }
        });
        seek.map_err(ApiError::other)
    }

    fn change_voice(&self, host: &dyn Host, listening: u64) -> ApiResult<()> {
        let asked = || {
            let now = self.now.lock();
            let active = now.active_of(listening);
            let old = active.filter(|a| a.voice_order < now.wants.voice.order);
            old.map(|a| a.asked.clone())
        };
        // Only a new voice waits for the voice that starts now.
        if asked().is_none() {
            return Ok(());
        }
        let _starting = self.starting.lock();
        match asked() {
            Some(asked) => self.start_voice(host, asked, None).map(drop),
            None => Ok(()),
        }
    }

    pub fn ready_voice_options(&self, host: &dyn Host, language: &str) -> Vec<VoiceOption> {
        self.ready_specs(host, language)
            .into_iter()
            .map(|v| self.option(host, v))
            .collect()
    }
}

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

fn store_speed(voices: &Path, engine: Engine, rtf: f32) {
    let mut now = speeds(voices);
    now.insert(engine, rtf);
    let path = voices.join(SPEEDS);
    let lists = ryn_host::kept_json::Lists::default();
    if let Ok(json) = ryn_host::kept_json::bytes_over(&path, &now, lists, &[]) {
        let _ = ryn_api::fs_temp::replace(&path, &json);
    }
}

pub fn speech_tag(voice: Option<&str>, language: Option<&str>) -> Option<String> {
    let speaks = |tag: &str| {
        let tag = catalog::voice(tag).map_or(tag, |v| v.tag);
        language.is_none_or(|l| ryn_speech::same_language(tag, l))
    };
    let tag = voice.filter(|tag| speaks(tag));
    tag.or(language).map(str::to_owned)
}

type TermVoice = Option<(&'static str, Box<dyn Synth>)>;

impl Listening {
    pub fn begin_speech(&self) -> Turn<'_> {
        self.speech.begin(|| self.end_term_clip())
    }

    pub fn stop_term_speech(&self) {
        self.speech.stop(|| self.end_term_clip());
    }

    pub fn varieties(&self, language: &str) -> Vec<String> {
        self.speech.varieties(language)
    }

    /// Call it only from `Speech::begin` and `Speech::stop`, which hold the turn: without it, the
    /// clip of a newer speech could go.
    fn end_term_clip(&self) {
        // With one output for both (tests), the clips of listening stay.
        if let Some(out) = self.speech_output.opened()
            && out.queued().iter().any(|id| *id > u64::MAX / 2)
        {
            out.clear();
        }
    }

    fn play_and_wait(&self, turn: &Turn<'_>, pcm: Vec<f32>) {
        let out = self.speech_output.get();
        let id = u64::MAX - turn.number();
        let clip = ryn_tts::audio::resample(&pcm, ryn_tts::audio::RATE, out.rate());
        turn.play(
            || out.push(id, clip),
            || out.state() != OutputState::Lost && out.queued().contains(&id),
        );
    }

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

    pub fn play_sample(&self, host: &dyn Host, turn: &Turn<'_>, id: &str) -> ApiResult<()> {
        let spec = catalog::voice(id).ok_or_else(|| not_found(id))?;
        let ready = catalog::pack(spec.pack).is_some_and(|p| self.pack_ready(host, p));
        if !turn.end_system_speech() {
            return Ok(());
        }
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

    pub fn speak_term_with_voice(
        &self,
        host: &dyn Host,
        turn: &Turn<'_>,
        text: &str,
        language: Option<&str>,
        book_voice: Option<&BookVoice>,
    ) -> ApiResult<bool> {
        let language = language.unwrap_or(ryn_api::voice::DEFAULT_LANGUAGE_TAG);
        let Some(spec) = self
            .listening_voice(host, language, book_voice)
            .filter(|spec| self.option(host, spec).can_say(text))
        else {
            return Ok(false);
        };
        if !turn.end_system_speech() {
            return Ok(true);
        }
        let pcm = self.term_audio(host, spec, text)?;
        self.play_and_wait(turn, pcm);
        Ok(true)
    }

    fn book_job(&self, library: &LibraryId, book: BookId) -> Option<BookJob> {
        self.audiobooks
            .lock()
            .get(&(library.clone(), book))
            .cloned()
    }

    pub fn audiobook_state_with(
        &self,
        host: &dyn Host,
        library: &LibraryId,
        book: BookId,
        language: Option<&str>,
        book_voice: Option<&BookVoice>,
    ) -> AudiobookState {
        let language = language.unwrap_or(ryn_api::voice::DEFAULT_LANGUAGE_TAG);
        let spec = self.listening_voice(host, language, book_voice);
        let voice = spec.map(|v| self.option(host, v));
        let automatic = voice
            .as_ref()
            .is_some_and(|v| ryn_api::voice::picked_automatically(book_voice, &v.id));
        let job = self.book_job(library, book);
        let mut failed = job.as_ref().and_then(|job| job.failed.lock().clone());
        let making = match job.filter(BookJob::runs) {
            Some(job) => Some(Making::of(job.run, job.voice, &job.progress)),
            None => match shared_work(host, library, book).elsewhere() {
                Some(Elsewhere::Runs(making)) => {
                    self.audiobooks.lock().remove(&(library.clone(), book));
                    Some(making)
                }
                Some(Elsewhere::Failed(message)) => {
                    failed = Some(message);
                    None
                }
                None => None,
            },
        };
        if let Some(making) = making {
            return AudiobookState::Creating {
                percent: making.percent,
                seconds_left: making.seconds_left,
                voice_id: making.voice,
                voice,
                automatic,
            };
        }
        let folder = Folder::new(self.audiobook_folder(host, library, book));
        if failed.is_none()
            && let Some(manifest) = audiobook::manifest(&folder)
        {
            let made_in = catalog::voice(&manifest.voice)
                .map_or(manifest.voice.clone(), |v| v.name.to_owned());
            return AudiobookState::Ready {
                bytes: folder.size(),
                voice: made_in,
                voice_id: manifest.voice,
                book_voice: voice,
                automatic,
            };
        }
        let voices = catalog::voices_for(language)
            .into_iter()
            .map(|v| self.option(host, v))
            .filter(|v| v.ready)
            .collect();
        let kept = audiobook::kept(&folder)
            .filter(|kept| {
                spec.and_then(|v| Some((v.id, catalog::pack(v.pack)?)))
                    .is_some_and(|(id, pack)| kept.is_of(id, &pack.audio_stamp()))
            })
            .map(|kept| kept.percent);
        match failed {
            Some(message) => AudiobookState::Failed {
                message,
                voice,
                voices,
                automatic,
                kept,
            },
            None => AudiobookState::None {
                voice,
                voices,
                automatic,
                kept,
            },
        }
    }

    pub fn begin_creation(
        &self,
        host: &dyn Host,
        library: &LibraryId,
        book: BookId,
    ) -> CreationTicket {
        CreationTicket {
            number: Wanted::of(&shared_work(host, library, book)).next(),
            library: library.clone(),
            book,
        }
    }

    pub fn create_audiobook_with(
        &self,
        host: &dyn Host,
        ticket: CreationTicket,
        fetch: Fetch,
        language: Option<&str>,
        book_voice: Option<&BookVoice>,
    ) -> ApiResult<()> {
        let language = language.unwrap_or(ryn_api::voice::DEFAULT_LANGUAGE_TAG);
        let spec = self
            .listening_voice(host, language, book_voice)
            .ok_or_else(|| ApiError::invalid(text!("core-voice-none-for-book")))?;
        let pack = catalog::pack(spec.pack).ok_or_else(|| not_found(spec.pack))?;
        let CreationTicket {
            number,
            library,
            book,
        } = ticket;
        let work = shared_work(host, &library, book);
        let folder = Folder::new(self.audiobook_folder(host, &library, book));
        let stamp = pack.audio_stamp();
        let wanted = Wanted::of(&work);
        let key = (library, book);
        let mut jobs = self.audiobooks.lock();
        let own = jobs.get(&key).filter(|job| job.runs());
        let works = match own.map(|job| (job.run, job.voice.to_owned())) {
            None => match work.elsewhere::<Making>() {
                Some(Elsewhere::Runs(making)) => Some((making.run, making.voice)),
                _ => None,
            },
            own => own,
        };
        let same = works
            .filter(|(run, voice)| voice == spec.id && wanted.names(*run))
            .map(|(run, _)| run);
        if !wanted.apply(number, same.or(Some(number))) || same.is_some() {
            return Ok(());
        }
        work.stop_if(|| wanted.is_last(number));
        make_audiobook_folder(folder.dir())?;
        let job = BookJob {
            run: number,
            voice: spec.id,
            stop: Arc::new(AtomicBool::new(false)),
            progress: Arc::new(Progress::default()),
            failed: Arc::new(Mutex::new(None)),
        };
        if let Some(old) = jobs.insert(key.clone(), job.clone()) {
            old.stop.store(true, Ordering::SeqCst);
        }
        drop(jobs);
        let loader = self.voice_maker_for(host, spec);
        let others = self.other_voices(host, language);
        let book_text = FetchBook::new(fetch, language, pack.engine, &others);
        let cache = self.audio_cache(host);
        let jobs = self.audiobooks.clone();
        std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name("create audiobook".to_owned())
            .spawn(move || {
                let mark = Mark {
                    voice: spec.id.to_owned(),
                    model: pack.model.to_owned(),
                };
                let goes_on = || !job.stop.load(Ordering::SeqCst) && wanted.names(number);
                let held = hold(&work, goes_on);
                let sharing = held.is_some().then(|| {
                    let progress = job.progress.clone();
                    let making = move || Making::of(number, spec.id, &progress);
                    work.share(making, job.stop.clone())
                });
                // After the share: a newer request of another process stops only a run that it sees.
                let fresh = goes_on()
                    .then(|| begin_in(&folder, spec.id, &stamp))
                    .transpose();
                let result = match &fresh {
                    Ok(Some(_)) => audiobook::create(Job {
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
                    }),
                    Ok(None) => Ok(Outcome::Stopped),
                    Err(error) => Err(error.message.clone()),
                };
                let result = at_its_place(result, &folder);
                let result = if goes_on() {
                    result
                } else {
                    if held.is_some() {
                        // A removal can end before this run makes its folder.
                        let _ = fs::remove_dir(folder.dir());
                    }
                    Ok(Outcome::Stopped)
                };
                if let Some(sharing) = sharing {
                    sharing.end(result.as_ref().err().map(String::as_str));
                }
                if result.is_ok() {
                    // A request that holds `jobs` can sleep, and the run of another process waits for
                    // this lock.
                    drop(held);
                }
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
                        // After a file fault (a full disk) the part goes, to give the disk its
                        // space back. After any other error it stays, and the next run goes on from
                        // it.
                        let rolls_back = ryn_api::fault::is_file_fault(&message)
                            || audiobook::kept(&folder).is_none();
                        let removed = if fresh == Ok(Some(true))
                            && rolls_back
                            && audiobook::manifest(&folder).is_none()
                        {
                            rename_away(folder.dir()).ok().flatten()
                        } else {
                            None
                        };
                        *job.failed.lock() = Some(message);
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
                    .marked(ryn_api::ErrorMark::SaysWhatFailed)
            })?;
        Ok(())
    }

    pub fn stop_audiobook_of(&self, host: &dyn Host, library: &LibraryId, book: BookId) -> u64 {
        let work = shared_work(host, library, book);
        let wanted = Wanted::of(&work);
        let number = wanted.next();
        wanted.apply(number, None);
        if let Some(job) = self.audiobooks.lock().remove(&(library.clone(), book)) {
            job.stop.store(true, Ordering::SeqCst);
        }
        work.stop_if(|| wanted.is_last(number));
        number
    }

    /// Waits only for another process: its next sentence can make the folder again.
    fn end_audiobook_of(&self, host: &dyn Host, library: &LibraryId, book: BookId) -> u64 {
        let own = self.book_job(library, book).is_some_and(|job| job.runs());
        let number = self.stop_audiobook_of(host, library, book);
        if !own {
            shared_work(host, library, book).wait_for_the_end(STOP_WAIT);
        }
        number
    }

    pub fn remove_audiobook_of(
        &self,
        host: &dyn Host,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<()> {
        let number = self.end_audiobook_of(host, library, book);
        let folder = self.audiobook_folder(host, library, book);
        if let Some(parent) = folder.parent() {
            sweep_removed_in(parent);
        }
        // The user can create the audiobook again while the removal waits.
        if Wanted::of(&shared_work(host, library, book)).has_run_after(number) {
            return Ok(());
        }
        remove_folder(&folder)
    }

    pub fn remove_audiobooks_of_library(
        &self,
        host: &dyn Host,
        library: &LibraryId,
    ) -> ApiResult<()> {
        let folder = library_folder(host, library);
        let own = self.audiobooks.lock().keys().cloned().collect::<Vec<_>>();
        let own = own.into_iter().filter(|(of, _)| of == library);
        let books: BTreeSet<BookId> = own.map(|(_, book)| book).chain(books_in(&folder)).collect();
        for book in books {
            self.end_audiobook_of(host, library, book);
        }
        match ryn_api::fs_temp::remove_folder(&folder) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                let shown = folder.display().to_string();
                log::warn!("the audiobooks of a deleted library: {shown}: {e}");
                Err(ApiError::new(
                    ErrorKind::Io,
                    text!("core-library-folder-stays", folder = shown.as_str()),
                )
                .marked(ryn_api::ErrorMark::SaysWhatFailed))
            }
            _ => Ok(()),
        }
    }

    pub fn remove_gone_audiobooks(
        &self,
        host: &dyn Host,
        server: &dyn Backend,
        library: &LibraryId,
    ) {
        let folder = library_folder(host, library);
        if !folder.is_dir() {
            return;
        }
        let Ok(libraries) = server.libraries() else {
            return;
        };
        if libraries.iter().all(|l| l.id != *library) {
            let _ = self.remove_audiobooks_of_library(host, library);
            return;
        }
        for book in books_in(&folder) {
            if matches!(server.books_details(library, &[book]), Err(e) if e.kind == ErrorKind::NotFound)
                && let Err(e) = self.remove_audiobook_of(host, library, book)
            {
                log::warn!("the audiobook of a removed book: {}", e.message);
            }
        }
    }
}

fn books_in(folder: &Path) -> Vec<BookId> {
    let books = fs::read_dir(folder).into_iter().flatten().flatten();
    books
        .filter_map(|book| book.file_name().to_str()?.parse().ok().map(BookId))
        .collect()
}

fn library_folder(host: &dyn Host, library: &LibraryId) -> PathBuf {
    host.paths()
        .audiobooks_folder()
        .join(ryn_api::id_folder_name(&library.0))
}

fn at_its_place(result: Result<Outcome, String>, folder: &Folder) -> Result<Outcome, String> {
    match result {
        Ok(Outcome::Done(_)) if audiobook::manifest(folder).is_none() => {
            let file = folder.dir().join(audiobook::MANIFEST);
            match fs::read(&file) {
                Err(error) => Err(ryn_api::fault::io_error(&file, &error).message),
                Ok(_) => Err(ryn_api::fault::Fault::DiskError.message()),
            }
        }
        other => other,
    }
}

/// Call it only with the lock of the audiobook: a run that stops still writes its last sentence.
/// `true` if no audio of an earlier run is there.
fn begin_in(folder: &Folder, voice: &str, stamp: &str) -> ApiResult<bool> {
    if audiobook::manifest(folder).is_some_and(|m| m.voice != voice)
        || audiobook::kept(folder).is_some_and(|k| !k.is_of(voice, stamp))
    {
        remove_folder(folder.dir())?;
    }
    make_audiobook_folder(folder.dir())?;
    sweep_audiobook(folder.dir());
    Ok(fs::read_dir(folder.dir()).is_ok_and(|mut files| files.next().is_none()))
}

fn make_audiobook_folder(dir: &Path) -> ApiResult<()> {
    config::make_folders(dir, 3)
}

fn remove_folder(dir: &Path) -> ApiResult<()> {
    if let Some(removed) = rename_away(dir)? {
        let _ = ryn_api::fs_retry::remove_dir_all(&removed);
    }
    Ok(())
}

fn rename_away(dir: &Path) -> ApiResult<Option<PathBuf>> {
    let (Some(parent), Some(name)) = (dir.parent(), dir.file_name()) else {
        return Ok(None);
    };
    if fs::symlink_metadata(dir).is_err() {
        return Ok(None);
    }
    let removed = parent.join(ryn_api::fs_temp::temporary_name(&name.to_string_lossy()));
    match ryn_api::fs_retry::rename(dir, &removed) {
        // A run that stops can take its empty folder away after the check.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        renamed => renamed.map_err(|e| audiobook_stays(dir, &e))?,
    }
    ryn_api::fs_temp::sync_folder_checked(parent).map_err(|e| audiobook_stays(parent, &e))?;
    Ok(Some(removed))
}

fn audiobook_stays(path: &Path, error: &std::io::Error) -> ApiError {
    not_removed(path, error, text!("core-audiobook-not-removed"))
}

fn not_removed(path: &Path, error: &std::io::Error, message: &str) -> ApiError {
    match ryn_api::fault::Fault::of_io(path, error) {
        Some(fault) => fault.error(),
        None => {
            log::warn!("the removal of {}: {error}", path.display());
            ApiError::other(message).marked(ryn_api::ErrorMark::SaysWhatFailed)
        }
    }
}

fn sweep_removed_in(dir: &Path) {
    ryn_api::fs_temp::sweep_folders(dir);
}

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

#[cfg(test)]
#[path = "listening_sound_output_tests.rs"]
mod listening_sound_output_tests;

#[cfg(test)]
#[path = "listening_calls_in_a_start_tests.rs"]
mod listening_calls_in_a_start_tests;
