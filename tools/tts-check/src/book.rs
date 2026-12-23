//! The check of a book: a voice reads chapters of real books through the path of the
//! app, Whisper writes the audio back as text, and the words are compared with the
//! words that a person reads aloud.
//!
//! - The path of the app: the render tree of each chapter (`ryn_reader::ReaderDoc`),
//!   [`text::chapter_sentences`], [`text::join_short`] with the fewest words of the
//!   engine, and the voice ([`ryn_tts::engine::load`]), as `crates/ryn-tts/examples/narrate.rs`
//!   does. One unit is one call of the voice.
//! - The text of a book of Project Gutenberg starts after the line "*** START OF THE
//!   PROJECT GUTENBERG EBOOK" and ends before "*** END OF". A chapter with fewer than
//!   [`MIN_CHAPTER_WORDS`] words of paragraphs, in the text or in the cells of a table
//!   (a title page, a table of contents), is left out. Each part of a chapter that starts at a heading gives at most
//!   `chapter_words` words, and each book at most `words` words: the check sees the start
//!   of many chapters of the book, with their headings. If a book has too few parts for
//!   `words` words, the most words of a part doubles until it has.
//! - Whisper takes up to 30 s of audio at once. The units that the voice reads go to
//!   Whisper together, in the order of the book, with the pause of the narrator between them, up to `pack` seconds: Whisper reads a
//!   window of 30 s in the same time as a window of 5 s. The words that Whisper writes
//!   for a window are aligned with the expected words of its units, and each word goes
//!   to the unit of its expected word. `pack` 0 sends each unit alone.
//! - The expected words ([`expected`]) and the words of Whisper go through the
//!   normalisation of the pronunciation check ([`words::normalize`]).
//!
//! - `reuse` names the `units.json` of an earlier run of the same voice and the same
//!   Whisper model; the check refuses the file of another run. A unit with the
//!   same book, chapter, book text, and voice input as a unit of that run keeps the words
//!   that Whisper wrote for it there: the voice does not read it again. A check after a
//!   change of the text steps reads only the units that the change touched, with
//!   [`REUSE_CONTEXT`] units before and after each, and these units share the windows of
//!   Whisper. The key holds the voice input (the text after the text steps), not the
//!   phonemes: after a change of a phonemizer (an English word that misaki lacks), run the
//!   voice without `reuse`.
//!
//! The output folder gets `report.md` (the word error rate, then one line for each unit:
//! the text of the book, the text that the voice got, the text of Whisper, and the word
//! edits), `units.json` (the same, for a later comparison), and `audio/` (the audio of
//! each unit as Ogg Opus).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Instant;

use ryn_api::{BlockRole, RenderBlock, RenderChapter};
use ryn_tts::audio::{self, Mark, RATE, resample};
use ryn_tts::catalog::{self, VoiceSpec};
use ryn_tts::engine::Synth;
use ryn_tts::text::{self, Sentence};

use crate::whisper::{self, Recognizer};
use crate::words::{self, Edit, Step};

/// The fewest words of paragraphs of a chapter that the check reads.
pub const MIN_CHAPTER_WORDS: usize = 150;

/// The longest audio that Whisper takes, in seconds.
const WHISPER_SECONDS: f64 = 30.0;

pub struct Options {
    pub tools: PathBuf,
    pub voice: String,
    pub books: Vec<PathBuf>,
    /// The most words of each book.
    pub words: usize,
    /// The most words of each chapter.
    pub chapter_words: usize,
    /// The most seconds of audio of one call of Whisper; 0 for one unit per call.
    pub pack: f64,
    pub model: PathBuf,
    pub model_name: String,
    pub out: PathBuf,
    /// The `units.json` of an earlier run whose heard words an unchanged unit keeps.
    pub reuse: Option<PathBuf>,
}

/// One call of the voice.
#[derive(Debug, Clone)]
pub struct Unit {
    /// The file stem of the book.
    pub book: String,
    pub chapter: u32,
    pub heading: bool,
    /// The text of the book, as [`text::chapter_sentences`] gives it.
    pub text: String,
}

/// A unit with what the voice and Whisper made of it.
struct Done {
    unit: Unit,
    input: String,
    audio: f64,
    expected: Vec<String>,
    heard: Vec<String>,
    edits: Vec<Edit>,
    error: Option<String>,
}

/// True if a sentence of a book of Project Gutenberg marks the start of the text.
fn gutenberg_start(text: &str) -> bool {
    let upper = text.to_uppercase();
    upper.contains("START OF THE PROJECT GUTENBERG")
        || upper.contains("START OF THIS PROJECT GUTENBERG")
}

/// True if a sentence of a book of Project Gutenberg marks the end of the text.
fn gutenberg_end(text: &str) -> bool {
    let upper = text.to_uppercase();
    upper.contains("END OF THE PROJECT GUTENBERG")
        || upper.contains("END OF THIS PROJECT GUTENBERG")
}

/// The words of the paragraphs of a chapter, with the paragraphs in the cells of its
/// tables: a play of Project Gutenberg (R.U.R., #13083) has its lines in a table, with
/// the name of the speaker in one cell and the line in the next.
fn paragraph_words(chapter: &RenderChapter) -> usize {
    let words = |t: &ryn_api::TextBlock| -> usize {
        if t.role != BlockRole::Paragraph {
            return 0;
        }
        t.inlines
            .iter()
            .map(|inline| match inline {
                ryn_api::Inline::Text(run) => text::word_count(&run.text),
                ryn_api::Inline::LineBreak => 0,
            })
            .sum()
    };
    chapter
        .blocks
        .iter()
        .map(|block| match block {
            RenderBlock::Text(t) => words(t),
            RenderBlock::Table { rows, .. } => rows.iter().flatten().flatten().map(words).sum(),
            _ => 0,
        })
        .sum()
}

/// The units of the chapters of a book, as the narrator speaks them: at most `words`
/// words, at most `chapter_words` of each chapter.
pub fn book_units(
    path: &Path,
    min_words: usize,
    words: usize,
    chapter_words: usize,
    images: &Path,
) -> Result<Vec<Unit>, String> {
    let doc = ryn_reader::ReaderDoc::open(path, images)
        .map_err(|e| format!("{}: {e:?}", path.display()))?;
    let book = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let chapters: Vec<RenderChapter> = (0..doc.chapters().len())
        .filter_map(|i| doc.chapter(i).ok())
        .collect();
    // A book without the marks of Project Gutenberg starts at its first chapter.
    let marked = chapters.iter().any(|c| {
        text::chapter_sentences(c)
            .iter()
            .any(|s| gutenberg_start(&s.text))
    });
    // A book with few parts gives its words from longer parts.
    let mut part_words = chapter_words.max(1);
    loop {
        let out = select(&book, &chapters, marked, min_words, words, part_words);
        let total: usize = out.iter().map(|u| text::word_count(&u.text)).sum();
        if total >= words || part_words >= words {
            return Ok(out);
        }
        part_words *= 2;
    }
}

/// The units of `chapters`: at most `part_words` words of each part, `words` words in all.
fn select(
    book: &str,
    chapters: &[RenderChapter],
    marked: bool,
    min_words: usize,
    words: usize,
    part_words: usize,
) -> Vec<Unit> {
    let mut started = !marked;
    let mut out = Vec::new();
    let mut total = 0;
    'chapters: for chapter in chapters {
        let sentences: Vec<Sentence> =
            text::join_short(text::chapter_sentences(chapter), min_words);
        let long = paragraph_words(chapter) >= MIN_CHAPTER_WORDS;
        let mut taken = 0;
        for sentence in sentences {
            if !started {
                started = gutenberg_start(&sentence.text);
                continue;
            }
            if marked && gutenberg_end(&sentence.text) {
                break 'chapters;
            }
            // A heading starts a part of its own: a file of Project Gutenberg holds many
            // chapters of the book.
            if sentence.heading {
                taken = 0;
            }
            if !long || taken >= part_words {
                continue;
            }
            let count = text::word_count(&sentence.text);
            taken += count;
            total += count;
            out.push(Unit {
                book: book.to_owned(),
                chapter: chapter.index,
                heading: sentence.heading,
                text: sentence.text,
            });
            if total >= words {
                break 'chapters;
            }
        }
    }
    out
}

/// The words that a person reads aloud for the text `text` of a book in the language of
/// `tag`, through the normalisation of the pronunciation check. A person reads "Chapter
/// IV" as "Chapter 4", "&" as a word, and does not read a note mark: the reading follows
/// the rules of the text of a book ([`ryn_tts::phonemes::book_text`]). The check of
/// these rules is the reviewer, who sees the text of the book beside them.
pub fn expected(tag: &str, text: &str) -> Vec<String> {
    let lang = catalog::primary(tag);
    words::normalize(
        &lang,
        &ryn_tts::phonemes::book_text(&without_note_marks(text), tag),
    )
}

/// `text` without the marks of notes in brackets: "[12]", "[A]", "[*]".
fn without_note_marks(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '['
            && let Some(len) = chars[i + 1..].iter().position(|&c| c == ']')
            && (1..=4).contains(&len)
            && chars[i + 1..i + 1 + len]
                .iter()
                .all(|c| c.is_ascii_digit() || c.is_ascii_uppercase() || *c == '*')
        {
            i += len + 2;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// The units of one window of Whisper: the index of each unit, and the expected words and
/// the samples at 16 kHz of each unit.
struct Window {
    /// The index of each unit of the window, in the order of the book. A unit that keeps
    /// its heard words (`reuse`) leaves a gap.
    indexes: Vec<usize>,
    units: Vec<(Vec<String>, Vec<f32>)>,
}

impl Window {
    fn seconds(&self) -> f64 {
        let samples: usize = self.units.iter().map(|(_, pcm)| pcm.len()).sum();
        samples as f64 / f64::from(whisper::RATE)
            + self.units.len().saturating_sub(1) as f64 * f64::from(PAUSE)
    }
}

/// The units before and after a unit that the voice reads again that it reads again too,
/// so that Whisper hears the unit in its context (`reuse`).
const REUSE_CONTEXT: usize = 2;

/// The pause between two units of a window: the pause of the narrator between two
/// sentences.
const PAUSE: f32 = ryn_tts::narrator::PAUSE_SENTENCE;

/// What the synthesis thread sends.
enum Spoken {
    Unit {
        index: usize,
        input: String,
        pcm: Vec<f32>,
    },
    Failed {
        index: usize,
        input: String,
        error: String,
    },
    /// A unit of the earlier run: its heard words and its seconds of audio.
    Reused {
        index: usize,
        input: String,
        heard: Vec<String>,
        seconds: f64,
    },
}

/// The key of a unit in an earlier run: book, chapter, book text, voice input.
type Key = (String, u32, String, String);

/// A unit of an earlier run.
#[derive(Debug, Clone, PartialEq)]
struct Old {
    heard: Vec<String>,
    seconds: f64,
    audio: PathBuf,
}

/// The units of the `units.json` at `path`; `None` for a unit whose voice failed.
/// A key of several units ("JUHANI." before each speech of a play) holds the units in
/// their order, so each of them keeps its own heard words.
type Earlier = std::collections::HashMap<Key, std::collections::VecDeque<Option<Old>>>;

fn earlier(path: &Path, voice: &str, model: &str) -> Result<Earlier, String> {
    let json = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let value: serde_json::Value =
        serde_json::from_str(&json).map_err(|e| format!("{}: {e}", path.display()))?;
    let field = |k: &str| value[k].as_str().unwrap_or_default();
    if (field("voice"), field("whisper")) != (voice, model) {
        return Err(format!(
            "{}: a run of the voice “{}” with Whisper “{}”, not of “{voice}” with “{model}”",
            path.display(),
            field("voice"),
            field("whisper"),
        ));
    }
    let audio = path.with_file_name("audio");
    let mut out = Earlier::new();
    for (index, unit) in value["units"].as_array().into_iter().flatten().enumerate() {
        let text = |k: &str| unit[k].as_str().unwrap_or_default().to_owned();
        let key = (
            text("book"),
            unit["chapter"].as_u64().unwrap_or_default() as u32,
            text("text"),
            text("input"),
        );
        let heard = text("heard")
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        let old = unit["error"].is_null().then(|| Old {
            heard,
            seconds: unit["seconds"].as_f64().unwrap_or_default(),
            audio: audio.join(audio_name(index)),
        });
        out.entry(key).or_default().push_back(old);
    }
    Ok(out)
}

/// What each unit of `keys` keeps from the earlier run;
/// `None` for a unit that the voice reads again.
///
/// A unit keeps its heard words only if the units around it keep theirs too: a unit
/// that the voice reads again goes to Whisper with its neighbours, as in the
/// earlier run. Whisper hears a short unit alone ("JUHANI.") worse.
fn keep(keys: &[Key], mut reused: Earlier) -> Vec<Option<Old>> {
    let mut old: Vec<Option<Old>> = keys
        .iter()
        .map(|key| reused.get_mut(key).and_then(|q| q.pop_front()).flatten())
        .collect();
    let found: Vec<bool> = old.iter().map(Option::is_some).collect();
    for (index, unit) in old.iter_mut().enumerate() {
        let from = index.saturating_sub(REUSE_CONTEXT);
        let to = (index + REUSE_CONTEXT).min(found.len() - 1);
        if found[from..=to].contains(&false) {
            *unit = None;
        }
    }
    old
}

fn pack_folder(tools: &Path, voice: &VoiceSpec) -> PathBuf {
    tools.join("tts").join("packs").join(voice.pack)
}

pub fn run(opts: &Options) -> Result<(), String> {
    let voice = catalog::voice(&opts.voice).ok_or_else(|| format!("no voice “{}”", opts.voice))?;
    let pack = catalog::pack(voice.pack).ok_or_else(|| format!("no pack “{}”", voice.pack))?;
    let lang = catalog::primary(voice.tag);
    let reused = match &opts.reuse {
        Some(path) => earlier(path, voice.id, &opts.model_name)?,
        None => Default::default(),
    };
    std::fs::create_dir_all(opts.out.join("audio"))
        .map_err(|e| format!("{}: {e}", opts.out.display()))?;
    let images = tempfile::tempdir().map_err(|e| format!("the folder of the pictures: {e}"))?;
    let mut units = Vec::new();
    for book in &opts.books {
        let found = book_units(
            book,
            pack.engine.min_words(),
            opts.words,
            opts.chapter_words,
            images.path(),
        )?;
        eprintln!(
            "{}: {} units, {} words",
            book.display(),
            found.len(),
            found
                .iter()
                .map(|u| text::word_count(&u.text))
                .sum::<usize>()
        );
        units.extend(found);
    }
    drop(images);
    if units.is_empty() {
        return Err("no text to read".into());
    }

    let started = Instant::now();
    let device = whisper::device();
    let mut recognizer = Recognizer::load(&opts.model, device)?;
    eprintln!(
        "Whisper {} loaded in {:.1} s",
        opts.model_name,
        started.elapsed().as_secs_f64()
    );

    let (tx, rx) = mpsc::sync_channel::<Spoken>(16);
    let folder = pack_folder(&opts.tools, voice);
    let to_read = units.clone();
    // The audio stands beside `audio/` until the report is written: `reuse` can name the
    // earlier run of the same folder, whose audio the kept units still need.
    let new_audio = tempfile::Builder::new()
        .prefix("audio-")
        .tempdir_in(&opts.out)
        .map_err(|e| format!("{}: {e}", opts.out.display()))?;
    let audio_dir = new_audio.path().to_owned();
    let mark = Mark {
        voice: voice.id.to_owned(),
        model: pack.model.to_owned(),
    };
    let synth = std::thread::spawn(move || -> Result<f64, String> {
        let mut engine =
            ryn_tts::engine::load(&folder, voice).map_err(|e| format!("{}: {e}", voice.id))?;
        Ok(speak_units(
            engine.as_mut(),
            &to_read,
            reused,
            &audio_dir,
            &mark,
            &tx,
        ))
    });

    let mut done: Vec<Option<Done>> = (0..units.len()).map(|_| None).collect();
    let mut inputs: Vec<String> = vec![String::new(); units.len()];
    let mut audio_seconds = 0.0;
    let mut kept = 0usize;
    let mut window: Option<Window> = None;
    let mut next = 0usize;
    let flush = |window: Window,
                 recognizer: &mut Recognizer,
                 done: &mut Vec<Option<Done>>,
                 inputs: &[String]|
     -> Result<(), String> {
        let heard = transcribe(&window, recognizer, &lang)?;
        for (k, (expected, heard, edits)) in heard.into_iter().enumerate() {
            let index = window.indexes[k];
            let unit = units[index].clone();
            let audio = window.units[k].1.len() as f64 / f64::from(whisper::RATE);
            eprintln!(
                "{index:5} {:>3} edits | {}",
                edits.len(),
                unit.text.chars().take(80).collect::<String>()
            );
            done[index] = Some(Done {
                unit,
                input: inputs[index].clone(),
                audio,
                expected,
                heard,
                edits,
                error: None,
            });
        }
        Ok(())
    };
    for msg in rx {
        match msg {
            Spoken::Failed {
                index,
                input,
                error,
            } => {
                eprintln!("{index}: {error}");
                inputs[index] = input.clone();
                let unit = units[index].clone();
                let expected = expected(voice.tag, &unit.text);
                done[index] = Some(Done {
                    edits: expected.iter().cloned().map(Edit::Deleted).collect(),
                    unit,
                    input,
                    audio: 0.0,
                    expected,
                    heard: Vec::new(),
                    error: Some(error),
                });
                next = index + 1;
            }
            Spoken::Reused {
                index,
                input,
                heard,
                seconds,
            } => {
                kept += 1;
                inputs[index] = input.clone();
                let unit = units[index].clone();
                let expected = expected(voice.tag, &unit.text);
                let (expected, heard, edits) = split(&[expected], &heard).remove(0);
                done[index] = Some(Done {
                    unit,
                    input,
                    audio: seconds,
                    expected,
                    heard,
                    edits,
                    error: None,
                });
                next = index + 1;
            }
            Spoken::Unit { index, input, pcm } => {
                inputs[index] = input;
                audio_seconds += pcm.len() as f64 / f64::from(RATE);
                let pcm16 = resample(&pcm, RATE, whisper::RATE);
                let expected = expected(voice.tag, &units[index].text);
                let seconds = pcm16.len() as f64 / f64::from(whisper::RATE);
                let fits = window.as_ref().is_some_and(|w| {
                    w.seconds() + f64::from(PAUSE) + seconds <= opts.pack.min(WHISPER_SECONDS)
                });
                if !fits && let Some(w) = window.take() {
                    flush(w, &mut recognizer, &mut done, &inputs)?;
                }
                match &mut window {
                    Some(w) => {
                        w.indexes.push(index);
                        w.units.push((expected, pcm16));
                    }
                    None => {
                        window = Some(Window {
                            indexes: vec![index],
                            units: vec![(expected, pcm16)],
                        })
                    }
                }
                next = index + 1;
            }
        }
    }
    if let Some(w) = window.take() {
        flush(w, &mut recognizer, &mut done, &inputs)?;
    }
    let synth_seconds = synth
        .join()
        .map_err(|_| "the synthesis thread panicked".to_owned())??;
    if next < units.len() {
        return Err(format!(
            "the voice stopped after {next} of {} units",
            units.len()
        ));
    }
    let done: Vec<Done> = done.into_iter().flatten().collect();
    let total = started.elapsed().as_secs_f64();
    let report = report(
        voice,
        &opts.model_name,
        &done,
        kept,
        audio_seconds,
        synth_seconds,
        total,
    );
    write(&opts.out, voice, &opts.model_name, &done, &report)?;
    place_audio(new_audio.path(), &opts.out.join("audio"))?;
    eprintln!("wrote {} in {total:.0} s", opts.out.display());
    Ok(())
}

/// The voice reads `units`, and `audio` gets the audio of each unit; a unit that keeps its
/// heard words of the earlier run keeps its audio too. Gives the seconds of the synthesis.
fn speak_units(
    engine: &mut dyn Synth,
    units: &[Unit],
    reused: Earlier,
    audio: &Path,
    mark: &Mark,
    tx: &mpsc::SyncSender<Spoken>,
) -> f64 {
    let mut seconds = 0.0;
    let keys: Vec<Key> = units
        .iter()
        .map(|u| {
            let input = engine.input(&u.text);
            (u.book.clone(), u.chapter, u.text.clone(), input)
        })
        .collect();
    let kept = keep(&keys, reused);
    for (index, ((_, _, text, input), old)) in keys.into_iter().zip(kept).enumerate() {
        let file = audio.join(audio_name(index));
        if let Some(old) = old {
            if let Err(e) = std::fs::copy(&old.audio, &file) {
                eprintln!("{index}: no audio: {}: {e}", old.audio.display());
            }
            let msg = Spoken::Reused {
                index,
                input,
                heard: old.heard,
                seconds: old.seconds,
            };
            if tx.send(msg).is_err() {
                break;
            }
            continue;
        }
        let t = Instant::now();
        let msg = match engine.speak(&text) {
            Ok(pcm) => {
                seconds += t.elapsed().as_secs_f64();
                if let Ok(opus) = audio::encode(&pcm, mark) {
                    let _ = std::fs::write(file, opus);
                }
                Spoken::Unit { index, input, pcm }
            }
            Err(e) => Spoken::Failed {
                index,
                input,
                error: e.to_string(),
            },
        };
        if tx.send(msg).is_err() {
            break;
        }
    }
    seconds
}

/// The file of the audio of unit `index` in `audio/`.
fn audio_name(index: usize) -> String {
    format!("{index:05}.opus")
}

/// Moves the audio of a run from `new` into `audio`, in place of the audio of the units of
/// an earlier run. Each other file of `audio` stays.
fn place_audio(new: &Path, audio: &Path) -> Result<(), String> {
    let error = |e: std::io::Error| format!("{}: {e}", audio.display());
    for file in std::fs::read_dir(audio).map_err(error)? {
        let file = file.map_err(error)?;
        let name = file.file_name();
        let index = name.to_str().and_then(|n| n.strip_suffix(".opus"));
        if index.is_some_and(|i| i.len() >= 5 && i.bytes().all(|b| b.is_ascii_digit())) {
            std::fs::remove_file(file.path()).map_err(error)?;
        }
    }
    for file in std::fs::read_dir(new).map_err(error)? {
        let file = file.map_err(error)?;
        std::fs::rename(file.path(), audio.join(file.file_name())).map_err(error)?;
    }
    Ok(())
}

/// Writes `report.md` and `units.json` into `out`.
fn write(
    out: &Path,
    voice: &VoiceSpec,
    model: &str,
    done: &[Done],
    report: &str,
) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    std::fs::write(out.join("report.md"), report).map_err(|e| format!("{}: {e}", out.display()))?;
    let json: Vec<serde_json::Value> = done.iter().map(unit_json).collect();
    let json = serde_json::to_string_pretty(&serde_json::json!({
        "voice": voice.id,
        "whisper": model,
        "units": json,
    }))
    .map_err(|e| e.to_string())?;
    std::fs::write(out.join("units.json"), json + "\n")
        .map_err(|e| format!("{}: {e}", out.display()))
}

/// Scores the heard words of the `units.json` at `units` again, against the expected
/// words of today ([`expected`]), and writes the report into `out`. Two runs compare
/// with the same expected words: a change of the rules of the reading changes both.
pub fn rescore(units: &Path, out: &Path) -> Result<(), String> {
    let json = std::fs::read_to_string(units).map_err(|e| format!("{}: {e}", units.display()))?;
    let value: serde_json::Value =
        serde_json::from_str(&json).map_err(|e| format!("{}: {e}", units.display()))?;
    let id = value["voice"].as_str().unwrap_or_default();
    let voice = catalog::voice(id).ok_or_else(|| format!("no voice “{id}”"))?;
    let model = value["whisper"].as_str().unwrap_or_default().to_owned();
    let mut done = Vec::new();
    let mut audio_seconds = 0.0;
    for unit in value["units"].as_array().into_iter().flatten() {
        let text = |k: &str| unit[k].as_str().unwrap_or_default().to_owned();
        let unit_text = text("text");
        let expected = expected(voice.tag, &unit_text);
        let error = unit["error"].as_str().map(str::to_owned);
        let heard: Vec<String> = text("heard")
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        let (expected, heard, edits) = if error.is_some() {
            let edits = expected.iter().cloned().map(Edit::Deleted).collect();
            (expected, Vec::new(), edits)
        } else {
            split(&[expected], &heard).remove(0)
        };
        let seconds = unit["seconds"].as_f64().unwrap_or_default();
        audio_seconds += seconds;
        done.push(Done {
            unit: Unit {
                book: text("book"),
                chapter: unit["chapter"].as_u64().unwrap_or_default() as u32,
                heading: unit["heading"].as_bool().unwrap_or_default(),
                text: unit_text,
            },
            input: text("input"),
            audio: seconds,
            expected,
            heard,
            edits,
            error,
        });
    }
    let report = report(voice, &model, &done, 0, audio_seconds, 0.0, 0.0);
    write(out, voice, &model, &done, &report)
}

/// The expected words, the heard words, and the edits of each unit of a window.
pub type Heard = (Vec<String>, Vec<String>, Vec<Edit>);

/// `pcm` in parts of at most [`WHISPER_SECONDS`], each cut at the quietest place of the last
/// seconds before the limit.
fn whisper_parts(mut pcm: &[f32]) -> Vec<&[f32]> {
    let samples = |seconds: f64| (seconds * f64::from(whisper::RATE)) as usize;
    let limit = samples(WHISPER_SECONDS);
    let frame = samples(0.2);
    let mut parts = Vec::new();
    while pcm.len() > limit {
        // Whisper invents words for a part that holds only the silence at the end.
        let to = limit.min(pcm.len() - samples(5.0));
        let energy = |at: usize| pcm[at..at + frame].iter().map(|x| x * x).sum::<f32>();
        let quietest = (to - samples(10.0)..to - frame)
            .step_by(frame / 4)
            .min_by(|&a, &b| energy(a).total_cmp(&energy(b)))
            .unwrap_or(to - frame);
        let (part, rest) = pcm.split_at(quietest + frame / 2);
        parts.push(part);
        pcm = rest;
    }
    parts.push(pcm);
    parts
}

/// Whisper writes the window as text ([`split`]).
fn transcribe(
    window: &Window,
    recognizer: &mut Recognizer,
    lang: &str,
) -> Result<Vec<Heard>, String> {
    let mut pcm = Vec::new();
    for (k, (_, unit)) in window.units.iter().enumerate() {
        if k > 0 {
            pcm.extend(audio::silence(whisper::RATE, PAUSE));
        }
        pcm.extend_from_slice(unit);
    }
    let t = Instant::now();
    // Whisper writes about two tokens for a word; more is a loop.
    let expected_words: usize = window.units.iter().map(|(e, _)| e.len()).sum();
    let mut text = String::new();
    for part in whisper_parts(&pcm) {
        text += &recognizer.transcribe_at_most(part, lang, 3 * expected_words + 20)?;
        text.push(' ');
    }
    eprintln!(
        "Whisper: {:.1} s of audio in {:.1} s",
        pcm.len() as f64 / f64::from(whisper::RATE),
        t.elapsed().as_secs_f64()
    );
    let expected: Vec<Vec<String>> = window.units.iter().map(|(e, _)| e.clone()).collect();
    Ok(split(&expected, &words::normalize(lang, &text)))
}

/// The heard words of a window, aligned with the expected words of its units: each
/// heard word goes to the unit of the expected word that it aligns with, and a word that
/// Whisper adds goes to the unit of the expected word before it.
pub fn split(expected: &[Vec<String>], heard: &[String]) -> Vec<Heard> {
    let mut owner = Vec::new();
    let mut reference = Vec::new();
    for (k, words) in expected.iter().enumerate() {
        owner.extend(std::iter::repeat_n(k, words.len()));
        reference.extend(words.iter().cloned());
    }
    let mut out: Vec<Heard> = expected
        .iter()
        .map(|words| (words.clone(), Vec::new(), Vec::new()))
        .collect();
    let mut current = 0;
    for step in words::steps(&reference, heard) {
        let unit = match step {
            Step::Same(i, _) | Step::Substituted(i, _) | Step::Deleted(i) => owner[i],
            Step::Inserted(_) => current,
        };
        current = unit;
        if let Step::Same(_, j) | Step::Substituted(_, j) | Step::Inserted(j) = step {
            out[unit].1.push(heard[j].clone());
        }
        if let Some(edit) = words::edit(step, &reference, heard) {
            out[unit].2.push(edit);
        }
    }
    out
}

fn describe(e: &Edit) -> String {
    match e {
        Edit::Substituted(a, b) => format!("{a} → {b}"),
        Edit::Deleted(a) => format!("{a} → (none)"),
        Edit::Inserted(b) => format!("(none) → {b}"),
    }
}

fn unit_json(d: &Done) -> serde_json::Value {
    serde_json::json!({
        "book": d.unit.book,
        "chapter": d.unit.chapter,
        "heading": d.unit.heading,
        "text": d.unit.text,
        "input": d.input,
        "heard": d.heard.join(" "),
        "words": d.expected.len(),
        "edits": d.edits.iter().map(describe).collect::<Vec<_>>(),
        "seconds": (d.audio * 100.0).round() / 100.0,
        "error": d.error,
    })
}

fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

fn report(
    voice: &VoiceSpec,
    model: &str,
    done: &[Done],
    kept: usize,
    audio_seconds: f64,
    synth_seconds: f64,
    total: f64,
) -> String {
    let words: usize = done.iter().map(|d| d.expected.len()).sum();
    let errors: usize = done.iter().map(|d| d.edits.len()).sum();
    let bad = done.iter().filter(|d| !d.edits.is_empty()).count();
    let mut books: Vec<&str> = Vec::new();
    for d in done {
        if !books.contains(&d.unit.book.as_str()) {
            books.push(&d.unit.book);
        }
    }
    let mut s = String::new();
    let _ = writeln!(
        s,
        "<!-- tts-check book: Whisper {model}, {total:.0} s -->\n"
    );
    let _ = writeln!(s, "# The check of a book: `{}`\n", voice.id);
    let _ = writeln!(
        s,
        "| Voice | Language | Books | Units | Words | Errors | WER | Units with an error | Synthesis speed |"
    );
    let _ = writeln!(s, "|---|---|---|---:|---:|---:|---:|---:|---:|");
    let _ = writeln!(
        s,
        "| `{}` | {} | {} | {} | {words} | {errors} | {:.1} % | {bad} | {} |\n",
        voice.id,
        voice.tag,
        books.join(", "),
        done.len(),
        100.0 * errors as f64 / words.max(1) as f64,
        if synth_seconds > 0.0 {
            format!("{:.1}× real time", audio_seconds / synth_seconds)
        } else {
            // A score of an earlier run (`rescore`) has no synthesis.
            "—".to_owned()
        },
    );
    for book in books {
        let part: Vec<&Done> = done.iter().filter(|d| d.unit.book == book).collect();
        let w: usize = part.iter().map(|d| d.expected.len()).sum();
        let e: usize = part.iter().map(|d| d.edits.len()).sum();
        let _ = writeln!(
            s,
            "- `{book}`: {} units, {w} words, {e} errors, {:.1} %",
            part.len(),
            100.0 * e as f64 / w.max(1) as f64
        );
    }
    if kept > 0 {
        let _ = writeln!(
            s,
            "\n{kept} units have the voice input of the earlier run: they keep its heard words."
        );
    }
    let _ = writeln!(s, "\n## The units\n");
    let _ = writeln!(
        s,
        "Each row: the unit (its book, chapter, number, and H for a heading), the text of the book, the text that the voice got (only if it differs), the text of Whisper (normalised), and the word edits.\n"
    );
    let _ = writeln!(s, "| Unit | Book text | Voice input | Heard | Edits |");
    let _ = writeln!(s, "|---|---|---|---|---|");
    for (i, d) in done.iter().enumerate() {
        let input = if d.input == d.unit.text {
            String::new()
        } else {
            cell(&d.input)
        };
        let edits = match &d.error {
            Some(e) => format!("fails: {}", cell(e)),
            None => d.edits.iter().map(describe).collect::<Vec<_>>().join("; "),
        };
        let _ = writeln!(
            s,
            "| {}/{}/{i}{} | {} | {input} | {} | {} |",
            d.unit.book,
            d.unit.chapter,
            if d.unit.heading { " H" } else { "" },
            cell(&d.unit.text),
            cell(&d.heard.join(" ")),
            cell(&edits),
        );
    }
    s
}

#[cfg(test)]
#[path = "book_tests.rs"]
mod tests;
