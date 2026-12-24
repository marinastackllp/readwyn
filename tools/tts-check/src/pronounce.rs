use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Instant;

use ryn_tts::audio::{RATE, resample};
use ryn_tts::catalog::{self, VoiceSpec};

use crate::whisper::{self, Recognizer};
use crate::words::{self, Edit};

pub fn sentences(lang: &str) -> Vec<&'static str> {
    let text = match lang {
        "en" => include_str!("../data/sentences/en.txt"),
        "fr" => include_str!("../data/sentences/fr.txt"),
        "es" => include_str!("../data/sentences/es.txt"),
        "pt" => include_str!("../data/sentences/pt.txt"),
        "sv" => include_str!("../data/sentences/sv.txt"),
        "de" => include_str!("../data/sentences/de.txt"),
        "it" => include_str!("../data/sentences/it.txt"),
        "nl" => include_str!("../data/sentences/nl.txt"),
        "pl" => include_str!("../data/sentences/pl.txt"),
        "ru" => include_str!("../data/sentences/ru.txt"),
        "uk" => include_str!("../data/sentences/uk.txt"),
        "hi" => include_str!("../data/sentences/hi.txt"),
        "bg" => include_str!("../data/sentences/bg.txt"),
        "cs" => include_str!("../data/sentences/cs.txt"),
        "el" => include_str!("../data/sentences/el.txt"),
        "fi" => include_str!("../data/sentences/fi.txt"),
        "hu" => include_str!("../data/sentences/hu.txt"),
        "no" => include_str!("../data/sentences/no.txt"),
        "ro" => include_str!("../data/sentences/ro.txt"),
        "sk" => include_str!("../data/sentences/sk.txt"),
        "ca" => include_str!("../data/sentences/ca.txt"),
        "ne" => include_str!("../data/sentences/ne.txt"),
        "kk" => include_str!("../data/sentences/kk.txt"),
        "zh" => include_str!("../data/sentences/zh.txt"),
        "ja" => include_str!("../data/sentences/ja.txt"),
        _ => "",
    };
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect()
}

pub struct Options {
    pub tools: PathBuf,
    pub voices: Option<Vec<String>>,
    pub model: PathBuf,
    pub model_name: String,
    pub out: PathBuf,
    pub wav: Option<PathBuf>,
}

struct Heard {
    sentence: usize,
    heard: String,
    words: usize,
    edits: Vec<Edit>,
    seconds: f64,
    error: Option<String>,
}

struct VoiceResult {
    voice: &'static VoiceSpec,
    heard: Vec<Heard>,
    synth_seconds: f64,
    audio_seconds: f64,
    error: Option<String>,
}

impl VoiceResult {
    fn words(&self) -> usize {
        self.heard.iter().map(|h| h.words).sum()
    }
    fn errors(&self) -> usize {
        self.heard.iter().map(|h| h.edits.len()).sum()
    }
    fn wer(&self) -> f64 {
        self.errors() as f64 / self.words().max(1) as f64
    }
    fn fail(&mut self, sentence: Option<usize>, error: String) {
        let Some(sentence) = sentence else {
            self.error = Some(error);
            return;
        };
        let lang = catalog::primary(self.voice.tag);
        let lost = words::normalize(&lang, sentences(&lang)[sentence]);
        self.heard.push(Heard {
            sentence,
            heard: String::new(),
            words: lost.len(),
            edits: lost.into_iter().map(Edit::Deleted).collect(),
            seconds: 0.0,
            error: Some(error),
        });
    }
}

enum Spoken {
    Sentence {
        voice: usize,
        sentence: usize,
        pcm: Vec<f32>,
        seconds: f64,
    },
    Failed {
        voice: usize,
        sentence: Option<usize>,
        error: String,
    },
}

fn pack_folder(tools: &Path, voice: &VoiceSpec) -> PathBuf {
    tools.join("tts").join("packs").join(voice.pack)
}

pub fn chosen(tools: &Path, only: Option<&[String]>) -> Vec<&'static VoiceSpec> {
    catalog::voices()
        .iter()
        .filter(|v| match only {
            Some(ids) => ids.iter().any(|id| id == v.id),
            None => pack_folder(tools, v).is_dir(),
        })
        .collect()
}

fn write_wav(path: &Path, pcm: &[f32], rate: u32) -> std::io::Result<()> {
    let mut out = Vec::with_capacity(44 + pcm.len() * 2);
    let data = (pcm.len() * 2) as u32;
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    for s in pcm {
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    std::fs::write(path, out)
}

fn save_wav(dir: &Path, voice: &str, sentence: usize, pcm: &[f32]) -> Result<(), String> {
    let path = dir.join(format!("{voice}-{:02}.wav", sentence + 1));
    write_wav(&path, pcm, RATE).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn prepare_report(out: &Path) -> Result<(), String> {
    let error = |e: std::io::Error| format!("{}: {e}", out.display());
    if let Some(folder) = out.parent() {
        std::fs::create_dir_all(folder).map_err(error)?;
    }
    // `append`: the earlier report stays if this run fails.
    std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(out)
        .map_err(error)?;
    Ok(())
}

pub fn run(opts: &Options) -> Result<(), String> {
    let voices = chosen(&opts.tools, opts.voices.as_deref());
    if voices.is_empty() {
        return Err("no voice to check".into());
    }
    prepare_report(&opts.out)?;
    if let Some(dir) = &opts.wav {
        std::fs::create_dir_all(dir)
            .and_then(|()| tempfile::tempfile_in(dir))
            .map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let started = Instant::now();
    let device = whisper::device();
    eprintln!("Whisper {} on {:?}", opts.model_name, device);
    let mut recognizer = Recognizer::load(&opts.model, device)?;
    eprintln!("Whisper loaded in {:.1} s", started.elapsed().as_secs_f64());

    let mut results: Vec<VoiceResult> = voices
        .iter()
        .map(|&voice| VoiceResult {
            voice,
            heard: Vec::new(),
            synth_seconds: 0.0,
            audio_seconds: 0.0,
            error: None,
        })
        .collect();

    let (tx, rx) = mpsc::sync_channel::<Spoken>(8);
    let tools = opts.tools.clone();
    let list = voices.clone();
    let synth = std::thread::spawn(move || {
        for (vi, voice) in list.iter().enumerate() {
            let lang = catalog::primary(voice.tag);
            let mut engine = match ryn_tts::engine::load(&pack_folder(&tools, voice), voice) {
                Ok(e) => e,
                Err(e) => {
                    let _ = tx.send(Spoken::Failed {
                        voice: vi,
                        sentence: None,
                        error: e.to_string(),
                    });
                    continue;
                }
            };
            for (si, sentence) in sentences(&lang).iter().enumerate() {
                let t = Instant::now();
                let msg = match engine.speak(sentence) {
                    Ok(pcm) => Spoken::Sentence {
                        voice: vi,
                        sentence: si,
                        pcm,
                        seconds: t.elapsed().as_secs_f64(),
                    },
                    Err(e) => Spoken::Failed {
                        voice: vi,
                        sentence: Some(si),
                        error: e.to_string(),
                    },
                };
                if tx.send(msg).is_err() {
                    return;
                }
            }
        }
    });

    let mut without_wav = 0;
    for msg in rx {
        match msg {
            Spoken::Failed {
                voice,
                sentence,
                error,
            } => {
                let id = results[voice].voice.id;
                match sentence {
                    Some(sentence) => eprintln!("{id} {:2} fails: {error}", sentence + 1),
                    None => eprintln!("{id}: {error}"),
                }
                results[voice].fail(sentence, error);
            }
            Spoken::Sentence {
                voice,
                sentence,
                pcm,
                seconds,
            } => {
                let r = &mut results[voice];
                let lang = catalog::primary(r.voice.tag);
                let reference = sentences(&lang)[sentence];
                let audio = pcm.len() as f64 / f64::from(RATE);
                r.synth_seconds += seconds;
                r.audio_seconds += audio;
                let pcm16 = resample(&pcm, RATE, whisper::RATE);
                if let Some(dir) = &opts.wav
                    && let Err(e) = save_wav(dir, r.voice.id, sentence, &pcm)
                {
                    eprintln!("no audio: {e}");
                    without_wav += 1;
                }
                let heard = if audio > 30.0 {
                    format!("(audio of {audio:.1} s: longer than Whisper takes)")
                } else {
                    recognizer.transcribe(&pcm16, &lang)?
                };
                let ref_words = words::normalize(&lang, reference);
                let heard_words = words::join_split(&ref_words, words::normalize(&lang, &heard));
                let a = words::align(&ref_words, &heard_words);
                eprintln!(
                    "{} {:2} {:>5.1}% | {heard}",
                    r.voice.id,
                    sentence + 1,
                    100.0 * a.errors() as f64 / a.reference.max(1) as f64
                );
                r.heard.push(Heard {
                    sentence,
                    heard,
                    words: a.reference,
                    edits: a.edits,
                    seconds: audio,
                    error: None,
                });
            }
        }
    }
    synth
        .join()
        .map_err(|_| "the synthesis thread panicked".to_owned())?;
    let total = started.elapsed().as_secs_f64();
    let report = report(&results, &opts.model_name, total);
    std::fs::write(&opts.out, report).map_err(|e| format!("{}: {e}", opts.out.display()))?;
    eprintln!("wrote {} in {:.0} s", opts.out.display(), total);
    if without_wav > 0 {
        return Err(format!("{without_wav} WAV files were not written"));
    }
    Ok(())
}

fn pct(x: f64) -> String {
    format!("{:.1} %", 100.0 * x)
}

fn describe(e: &Edit) -> String {
    match e {
        Edit::Substituted(a, b) => format!("{a} → {b}"),
        Edit::Deleted(a) => format!("{a} → (none)"),
        Edit::Inserted(b) => format!("(none) → {b}"),
    }
}

fn report(results: &[VoiceResult], model: &str, total: f64) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "<!-- tts-check pronounce: Whisper {model}, {total:.0} s -->\n"
    );
    let _ = writeln!(s, "### WER per voice\n");
    let _ = writeln!(
        s,
        "| Voice | Language | Quality | Words | Errors | WER | Sentences with an error | Synthesis speed |"
    );
    let _ = writeln!(s, "|---|---|---|---:|---:|---:|---:|---:|");
    for r in results {
        if let Some(e) = &r.error {
            // ONNX Runtime names a missing input after a long path.
            let line = e.lines().next().unwrap_or_default();
            let e: String = match line.find("Missing Input") {
                Some(i) => format!("{} … {}", &line[..line.find(':').unwrap_or(0)], &line[i..]),
                None => line.chars().take(160).collect(),
            };
            let _ = writeln!(
                s,
                "| `{}` | {} | {} | – | – | – | – | fails: {e} |",
                r.voice.id,
                r.voice.tag,
                r.voice.quality.label()
            );
            continue;
        }
        let bad = r.heard.iter().filter(|h| !h.edits.is_empty()).count();
        let speed = r.audio_seconds / r.synth_seconds.max(1e-9);
        let _ = writeln!(
            s,
            "| `{}` | {} | {} | {} | {} | {} | {} of {} | {:.1}× real time |",
            r.voice.id,
            r.voice.tag,
            r.voice.quality.label(),
            r.words(),
            r.errors(),
            pct(r.wer()),
            bad,
            r.heard.len(),
            speed
        );
    }

    let mut langs: Vec<String> = Vec::new();
    for r in results {
        let lang = catalog::primary(r.voice.tag);
        if !langs.contains(&lang) {
            langs.push(lang);
        }
    }
    for lang in langs {
        let group: Vec<&VoiceResult> = results
            .iter()
            .filter(|r| catalog::primary(r.voice.tag) == lang)
            .collect();
        let _ = writeln!(s, "\n### Sentences in “{lang}”\n");
        let _ = writeln!(s, "| # | Sentence | Mean WER | Voices with an error |");
        let _ = writeln!(s, "|---:|---|---:|---|");
        for (i, sentence) in sentences(&lang).iter().enumerate() {
            let rows: Vec<(&VoiceResult, &Heard)> = group
                .iter()
                .filter_map(|r| r.heard.iter().find(|h| h.sentence == i).map(|h| (*r, h)))
                .collect();
            let (w, e) = rows
                .iter()
                .fold((0, 0), |(w, e), (_, h)| (w + h.words, e + h.edits.len()));
            let names: Vec<&str> = rows
                .iter()
                .filter(|(_, h)| !h.edits.is_empty())
                .map(|(r, _)| r.voice.id)
                .collect();
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} |",
                i + 1,
                sentence.replace('|', "\\|"),
                pct(e as f64 / w.max(1) as f64),
                names.join(", ")
            );
        }
        let mut counts: BTreeMap<Edit, (usize, Vec<&str>)> = BTreeMap::new();
        for r in &group {
            for h in &r.heard {
                for e in &h.edits {
                    let entry = counts.entry(e.clone()).or_default();
                    entry.0 += 1;
                    if !entry.1.contains(&r.voice.id) {
                        entry.1.push(r.voice.id);
                    }
                }
            }
        }
        let mut counts: Vec<_> = counts.into_iter().collect();
        counts.sort_by(|a, b| b.1.0.cmp(&a.1.0).then(a.0.cmp(&b.0)));
        let _ = writeln!(s, "\n### Words that differ most often in “{lang}”\n");
        let _ = writeln!(s, "| Reference → heard | Times | Voices |");
        let _ = writeln!(s, "|---|---:|---|");
        for (edit, (n, names)) in counts.iter().take(15) {
            let _ = writeln!(s, "| {} | {n} | {} |", describe(edit), names.join(", "));
        }
    }

    let _ = writeln!(s, "\n### What Whisper heard\n");
    for r in results {
        let bad: Vec<&Heard> = r.heard.iter().filter(|h| !h.edits.is_empty()).collect();
        if bad.is_empty() {
            continue;
        }
        let _ = writeln!(s, "\n#### `{}`\n", r.voice.id);
        for h in bad {
            if let Some(e) = &h.error {
                let _ = writeln!(s, "- {} fails: {}", h.sentence + 1, e.replace('\n', " "));
                continue;
            }
            let edits: Vec<String> = h.edits.iter().map(describe).collect();
            let _ = writeln!(
                s,
                "- {} ({:.1} s): “{}” — {}",
                h.sentence + 1,
                h.seconds,
                h.heard,
                edits.join("; ")
            );
        }
    }
    s
}

#[cfg(test)]
#[path = "pronounce_tests.rs"]
mod tests;
