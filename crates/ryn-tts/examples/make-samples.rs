//! Makes the sample clips that ship with the app (`docs/reading/listening.md`, "Settings ›
//! Reading › Listen"): each voice of the catalog speaks the sample text of its language,
//! and the clip goes to `crates/ryn-tts/samples/<voice>.opus`, with the AI mark. Then it
//! writes `crates/ryn-tts/src/clips.rs`, the list that `ryn_tts::samples::clip` reads.
//!
//! ```text
//! RYN_TTS_PACKS=.tools/tts/packs cargo run --release -p ryn-tts --example make-samples
//! ```
//!
//! `RYN_TTS_PACKS` holds one folder for each pack. A voice whose pack is not there keeps
//! its old clip, if it has one.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use ryn_tts::audio::{self, Mark};
use ryn_tts::text::{self, Sentence};
use ryn_tts::{catalog, engine, narrator, samples};

fn main() {
    if let Err(e) = run() {
        eprintln!("make-samples: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let packs = std::env::var_os("RYN_TTS_PACKS")
        .map(PathBuf::from)
        .ok_or("set RYN_TTS_PACKS to the folder of the packs")?;
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = crate_dir.join("samples");
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    for voice in catalog::voices() {
        let Some(pack) = catalog::pack(voice.pack) else {
            continue;
        };
        let folder = packs.join(pack.id);
        if !folder.is_dir() {
            println!("{}: no pack, kept", voice.id);
            continue;
        }
        let mut synth = engine::load(&folder, voice).map_err(|e| format!("{}: {e}", voice.id))?;
        let text = samples::text(&catalog::primary(voice.tag));
        // The units of the narrator: one sentence at a time, and a short sentence joined
        // to the next for Pocket TTS ([`text::join_short`]).
        let units = text::join_short(sentences(text), pack.engine.min_words());
        let mut pcm = Vec::new();
        for (i, unit) in units.iter().enumerate() {
            if i > 0 {
                pcm.extend(audio::silence(audio::RATE, narrator::PAUSE_SENTENCE));
            }
            pcm.extend(
                synth
                    .speak(&unit.text)
                    .map_err(|e| format!("{}: {e}", voice.id))?,
            );
        }
        let bytes = audio::encode(
            &pcm,
            &Mark {
                voice: voice.id.to_owned(),
                model: pack.model.to_owned(),
            },
        )
        .map_err(|e| format!("{}: {e}", voice.id))?;
        let path = out.join(format!("{}.opus", voice.id));
        std::fs::write(&path, &bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        println!(
            "{}: {:.1} s, {} KB",
            voice.id,
            pcm.len() as f32 / audio::RATE as f32,
            bytes.len() / 1000
        );
    }
    write_list(crate_dir, &out)
}

/// Writes `src/clips.rs`: one entry for each clip in `samples/` whose voice is in the
/// catalog, in the order of the catalog.
fn write_list(crate_dir: &Path, samples: &Path) -> Result<(), String> {
    let mut list = String::from(
        "//! The clips of the voices that ship with the app. `cargo run -p ryn-tts --example\n\
         //! make-samples` writes this file: do not edit it.\n\n\
         /// The clips, by voice.\n\
         pub(crate) const CLIPS: &[(&str, &[u8])] = &[\n",
    );
    for voice in catalog::voices() {
        if samples.join(format!("{}.opus", voice.id)).is_file() {
            let _ = writeln!(
                list,
                "    (\"{id}\", include_bytes!(\"../samples/{id}.opus\")),",
                id = voice.id
            );
        }
    }
    list.push_str("];\n");
    let path = crate_dir.join("src").join("clips.rs");
    std::fs::write(&path, list).map_err(|e| format!("{}: {e}", path.display()))
}

/// The sentences of a sample text: each ends with ".", "?", or "!" and a space.
fn sentences(text: &str) -> Vec<Sentence> {
    let mut parts = Vec::new();
    let mut start = 0;
    for (i, c) in text.char_indices() {
        if matches!(c, '.' | '?' | '!') && text[i + 1..].starts_with(' ') {
            parts.push(text[start..=i].trim());
            start = i + 1;
        }
    }
    if !text[start..].trim().is_empty() {
        parts.push(text[start..].trim());
    }
    parts
        .into_iter()
        .map(|part| Sentence::from_text(0, 0, part))
        .collect()
}
