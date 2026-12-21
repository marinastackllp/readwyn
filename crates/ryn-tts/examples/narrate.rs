//! Speaks one paragraph as the narrator of the reader does, for a clip of the website: the
//! sentences of [`text::chapter_sentences`], one call of the voice for each unit, and the
//! pause of the narrator after each unit but the last (`docs/reading/listening.md`,
//! "Listening in the reader").
//!
//! ```text
//! RYN_TTS_PACKS=.tools/tts/packs cargo run --release -p ryn-tts --example narrate -- TEXT_FILE OUT_DIR
//! cargo run -p ryn-tts --example narrate -- files
//! ```
//!
//! The voice is `RYN_TTS_VOICE`, else the first voice of English in the catalog (Natural
//! first). `files` prints the files of the pack of that voice, one line each: the name, the
//! URL, the size, and the SHA-256, separated by tabs.
//!
//! `OUT_DIR` gets:
//!
//! - `narration.opus`: the Ogg Opus file of the crate, with the AI mark ([`audio::encode`]);
//! - `narration.wav`: the same samples as 16-bit PCM, for another encoder;
//! - `timing.json`: each unit with its text and its start and end in seconds.

use std::path::{Path, PathBuf};

use ryn_api::{BlockRole, Inline, RenderBlock, RenderChapter, StyledRun, TextBlock};
use ryn_tts::audio::{self, Mark};
use ryn_tts::catalog::{self, VoiceSpec};
use ryn_tts::{engine, narrator, text};

fn main() {
    if let Err(e) = run() {
        eprintln!("narrate: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let voice = voice()?;
    let pack = catalog::pack(voice.pack).ok_or_else(|| format!("{}: no pack", voice.id))?;
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("files") {
        for file in pack.all_files() {
            println!(
                "{}\t{}\t{}\t{}",
                file.name, file.url, file.size, file.sha256
            );
        }
        return Ok(());
    }
    let [text_file, out] = &args[..] else {
        return Err("usage: narrate TEXT_FILE OUT_DIR, or narrate files".to_owned());
    };
    let packs = std::env::var_os("RYN_TTS_PACKS")
        .map(PathBuf::from)
        .ok_or("set RYN_TTS_PACKS to the folder of the packs")?;
    let paragraph = std::fs::read_to_string(text_file).map_err(|e| format!("{text_file}: {e}"))?;
    let out = Path::new(out);
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;

    let units = text::join_short(
        text::chapter_sentences(&chapter(paragraph.trim())),
        pack.engine.min_words(),
    );
    let mut synth =
        engine::load(&packs.join(pack.id), voice).map_err(|e| format!("{}: {e:?}", voice.id))?;
    let seconds = |samples: usize| samples as f64 / f64::from(audio::RATE);
    let mut pcm = Vec::new();
    let mut timing = Vec::new();
    for (i, unit) in units.iter().enumerate() {
        if i > 0 {
            pcm.extend(audio::silence(audio::RATE, narrator::PAUSE_SENTENCE));
        }
        let start = pcm.len();
        pcm.extend(
            synth
                .speak(&unit.text)
                .map_err(|e| format!("{}: {e:?}", voice.id))?,
        );
        timing.push(serde_json::json!({
            "text": unit.text,
            "start": (seconds(start) * 1000.0).round() / 1000.0,
            "end": (seconds(pcm.len()) * 1000.0).round() / 1000.0,
        }));
        println!(
            "{:.2}–{:.2} s: {}",
            seconds(start),
            seconds(pcm.len()),
            unit.text
        );
    }

    let opus = audio::encode(
        &pcm,
        &Mark {
            voice: voice.id.to_owned(),
            model: pack.model.to_owned(),
        },
    )
    .map_err(|e| e.to_string())?;
    write(&out.join("narration.opus"), &opus)?;
    write(&out.join("narration.wav"), &wav(&pcm))?;
    let json = serde_json::to_string_pretty(&timing).map_err(|e| e.to_string())?;
    write(&out.join("timing.json"), format!("{json}\n").as_bytes())?;
    println!(
        "{}: {} words, {:.2} s",
        voice.id,
        text::word_count(&paragraph),
        seconds(pcm.len())
    );
    Ok(())
}

/// `RYN_TTS_VOICE`, else the first voice of English: a Natural voice, if the catalog has one.
fn voice() -> Result<&'static VoiceSpec, String> {
    match std::env::var("RYN_TTS_VOICE") {
        Ok(id) => catalog::voice(&id).ok_or_else(|| format!("{id}: no such voice")),
        Err(_) => catalog::voices_for("en")
            .first()
            .copied()
            .ok_or_else(|| "no English voice".to_owned()),
    }
}

/// A chapter of one paragraph: the reader gives the narrator its sentences this way.
fn chapter(paragraph: &str) -> RenderChapter {
    RenderChapter {
        blocks: vec![RenderBlock::Text(TextBlock {
            role: BlockRole::Paragraph,
            inlines: vec![Inline::Text(StyledRun {
                text: paragraph.to_owned(),
                ..Default::default()
            })],
            ..TextBlock::default()
        })],
        length: paragraph.chars().count() as u32,
        ..Default::default()
    }
}

/// A WAV file of mono 16-bit samples at [`audio::RATE`].
fn wav(pcm: &[f32]) -> Vec<u8> {
    let data = (pcm.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&audio::RATE.to_le_bytes());
    out.extend_from_slice(&(audio::RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    for s in pcm {
        out.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes());
    }
    out
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}
