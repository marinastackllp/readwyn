//! The engines: Kokoro and Piper on ONNX Runtime (`docs/reading/listening.md`, "Voices and engines").
//!
//! - Every session runs on the CPU: `AutoDevicePolicy::PreferCPU`. The default policy of
//!   `ort` adds CoreML on macOS, and CoreML crashes on the Piper models.
//! - A [`Synth`] speaks one sentence and returns mono samples at [`crate::audio::RATE`].
//! - The sessions of a model file are shared: the voices of one Kokoro pack load the
//!   model once.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, Weak};

use ndarray::{Array1, Array2};
use ort::session::Session;
use ort::session::builder::{AutoDevicePolicy, GraphOptimizationLevel};
use ort::value::Tensor;
use parking_lot::Mutex;

use crate::TtsError;
use crate::audio::{RATE, resample};
use crate::catalog::{self, Engine, VoiceSpec};
use crate::phonemes::{self, Phonemizer};

/// The most tokens of one call of Kokoro, without the two pads.
pub const KOKORO_MAX_TOKENS: usize = 510;

/// The threads of one session. Synthesis runs beside the UI, so it does not take every
/// core.
pub fn threads() -> usize {
    std::thread::available_parallelism()
        .map(|n| (n.get() / 2).clamp(1, 4))
        .unwrap_or(2)
}

/// A voice that speaks.
pub trait Synth: Send {
    /// The samples of `text` at [`RATE`], at the normal speed.
    fn speak(&mut self, text: &str) -> Result<Vec<f32>, TtsError>;

    /// The text that the phonemizer or the model reads for `text`: `text` after the
    /// steps of the text before the voice (`docs/reading/listening.md`, "Text to
    /// sounds"). The check of a book shows it (`docs/reading/listening-checks.md`).
    fn input(&self, text: &str) -> String {
        text.to_owned()
    }
}

fn engine_error(e: impl std::fmt::Display) -> TtsError {
    TtsError::Engine(e.to_string())
}

/// Where Linux finds the ONNX Runtime library: the knob `READWYN_ONNXRUNTIME`
/// ([`ryn_knobs::ONNXRUNTIME`]), else `../lib/readwyn/libonnxruntime.so` from the program
/// (`docs/platforms/linux.md`).
#[cfg(target_os = "linux")]
fn runtime_library() -> PathBuf {
    if let Some(path) = ryn_knobs::ONNXRUNTIME.var_os() {
        return PathBuf::from(path);
    }
    let exe = std::env::current_exe().unwrap_or_default();
    let dir = exe.parent().map(Path::to_path_buf).unwrap_or_default();
    dir.join("../lib/readwyn/libonnxruntime.so")
}

/// Where Windows finds the ONNX Runtime library: `onnxruntime.dll` beside `readwyn.exe`, by
/// its full path, else the knob `READWYN_ONNXRUNTIME` (`docs/platforms/windows.md`, "The
/// platform services"). Windows 11 has an older `onnxruntime.dll` in `System32`: a load by
/// its bare name can take that copy.
#[cfg(windows)]
fn runtime_library() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    let beside = exe
        .parent()
        .map(|dir| dir.join("onnxruntime.dll"))
        .unwrap_or_default();
    if beside.is_file() {
        return beside;
    }
    ryn_knobs::ONNXRUNTIME
        .var_os()
        .map(PathBuf::from)
        .unwrap_or(beside)
}

/// The ONNX Runtime of the engines. Start it before the first tensor: a tensor before it
/// loads the library by its bare name, and Linux has no such library on its path. The
/// environment turns the telemetry of ONNX Runtime off: telemetry is on by default, and
/// ONNX Runtime sends it on Windows.
pub(crate) fn environment() -> Result<&'static ort::environment::Environment, TtsError> {
    static ENV: OnceLock<Result<ort::environment::Environment, String>> = OnceLock::new();
    ENV.get_or_init(|| {
        #[cfg(not(target_os = "macos"))]
        let builder = ort::init_from(runtime_library()).map_err(|e| e.to_string())?;
        #[cfg(target_os = "macos")]
        let builder = ort::init();
        // Listening uses no network: no telemetry of ONNX Runtime either.
        builder
            .with_name("readwyn")
            .with_telemetry(false)
            .build()
            .map_err(|e| e.to_string())
    })
    .as_ref()
    // Not UI text: an error of the engine of a voice, for developers.
    .map_err(|e| TtsError::Engine(format!("ONNX Runtime does not start: {e}")))
}

pub(crate) type Shared = Arc<Mutex<Session>>;

/// The session of a model file: the one that is loaded, else a new one.
pub(crate) fn session(path: &Path) -> Result<Shared, TtsError> {
    static LOADED: OnceLock<Mutex<HashMap<PathBuf, Weak<Mutex<Session>>>>> = OnceLock::new();
    let loaded = LOADED.get_or_init(Mutex::default);
    if let Some(session) = loaded.lock().get(path).and_then(Weak::upgrade) {
        return Ok(session);
    }
    if !path.is_file() {
        return Err(TtsError::Missing(path.display().to_string()));
    }
    let env = environment()?;
    let session = Session::builder(env)
        .map_err(engine_error)?
        .with_auto_device(AutoDevicePolicy::PreferCPU)
        .map_err(engine_error)?
        .with_optimization_level(GraphOptimizationLevel::Level3)
        .map_err(engine_error)?
        .with_intra_threads(threads())
        .map_err(engine_error)?
        .with_inter_threads(1)
        .map_err(engine_error)?
        .commit_from_file(path)
        .map_err(engine_error)?;
    let shared = Arc::new(Mutex::new(session));
    loaded
        .lock()
        .insert(path.to_path_buf(), Arc::downgrade(&shared));
    Ok(shared)
}

/// Loads the model `path` with the options of a session of listening and writes the model to
/// `out` as ONNX Runtime optimized it, or, if `optimize` is false, as ONNX Runtime read it,
/// with the type of each value: the operators and the types that the build of ONNX Runtime
/// needs (`tools/ort-build`, `docs/build-and-test.md`, "ONNX Runtime").
pub fn save_model(path: &Path, out: &Path, optimize: bool) -> Result<(), TtsError> {
    let env = environment()?;
    let level = if optimize {
        GraphOptimizationLevel::Level3
    } else {
        GraphOptimizationLevel::Disable
    };
    Session::builder(env)
        .map_err(engine_error)?
        .with_auto_device(AutoDevicePolicy::PreferCPU)
        .map_err(engine_error)?
        .with_optimization_level(level)
        .map_err(engine_error)?
        .with_optimized_model_path(out)
        .map_err(engine_error)?
        .commit_from_file(path)
        .map_err(engine_error)?;
    Ok(())
}

/// The voice `voice` of the pack in `folder`.
pub fn load(folder: &Path, voice: &VoiceSpec) -> Result<Box<dyn Synth>, TtsError> {
    let pack = catalog::pack(voice.pack).ok_or_else(|| TtsError::Missing(voice.pack.to_owned()))?;
    let inner: Box<dyn Synth> = match pack.engine {
        Engine::Kokoro => Box::new(Kokoro::load(folder, voice)?),
        Engine::Piper => Box::new(Piper::load(folder, voice)?),
        Engine::Pocket => crate::pocket::load(folder, voice)?,
    };
    Ok(Box::new(Tidy(inner)))
}

/// An engine whose units go through [`crate::audio::tidy`]: the same loudness and the
/// same edges for every voice.
struct Tidy(Box<dyn Synth>);

impl Synth for Tidy {
    fn speak(&mut self, text: &str) -> Result<Vec<f32>, TtsError> {
        Ok(crate::audio::tidy(&self.0.speak(text)?))
    }

    fn input(&self, text: &str) -> String {
        self.0.input(text)
    }
}

// Kokoro.

/// The token of each symbol of Kokoro, from the `tokenizer.json` of the pack.
pub fn kokoro_vocab(tokenizer_json: &str) -> Result<HashMap<char, i64>, TtsError> {
    let json: serde_json::Value = serde_json::from_str(tokenizer_json).map_err(engine_error)?;
    let vocab = json["model"]["vocab"]
        .as_object()
        // Not UI text: the same error.
        .ok_or_else(|| engine_error("the tokenizer has no vocabulary"))?;
    let mut map = HashMap::new();
    for (symbol, id) in vocab {
        let mut chars = symbol.chars();
        if let (Some(c), None, Some(id)) = (chars.next(), chars.next(), id.as_i64()) {
            map.insert(c, id);
        }
    }
    Ok(map)
}

/// The tokens of `phonemes`, in parts of at most [`KOKORO_MAX_TOKENS`]. A part ends at a
/// space where it can. Symbols that Kokoro does not know are left out.
pub fn kokoro_tokens(phonemes: &str, vocab: &HashMap<char, i64>) -> Vec<Vec<i64>> {
    let symbols: Vec<char> = phonemes.chars().filter(|c| vocab.contains_key(c)).collect();
    let mut parts = Vec::new();
    let mut rest = &symbols[..];
    while !rest.is_empty() {
        let cut = if rest.len() <= KOKORO_MAX_TOKENS {
            rest.len()
        } else {
            rest[..KOKORO_MAX_TOKENS]
                .iter()
                .rposition(|&c| c == ' ')
                .filter(|&i| i > 0)
                .unwrap_or(KOKORO_MAX_TOKENS)
        };
        let part: Vec<i64> = rest[..cut]
            .iter()
            .filter_map(|c| vocab.get(c).copied())
            .collect();
        if part
            .iter()
            .any(|&t| t != vocab.get(&' ').copied().unwrap_or(-1))
        {
            parts.push(part);
        }
        rest = &rest[cut..];
    }
    parts
}

/// The style row of a Kokoro voice for `tokens` tokens: the voice file holds one row of
/// 256 floats for each length.
pub fn kokoro_style(voice: &[f32], tokens: usize) -> Option<&[f32]> {
    let rows = voice.len() / 256;
    let row = tokens.min(rows.checked_sub(1)?);
    voice.get(row * 256..(row + 1) * 256)
}

struct Kokoro {
    session: Shared,
    /// The language of the voice: "en-GB".
    tag: &'static str,
    vocab: HashMap<char, i64>,
    voice: Vec<f32>,
    phonemizer: Phonemizer,
}

impl Kokoro {
    fn load(folder: &Path, voice: &VoiceSpec) -> Result<Kokoro, TtsError> {
        let read = |name: &str| {
            std::fs::read(folder.join(name)).map_err(|e| TtsError::Missing(format!("{name}: {e}")))
        };
        let tokenizer = String::from_utf8(read("tokenizer.json")?).map_err(engine_error)?;
        let bytes = read(&format!("{}.bin", voice.engine_voice))?;
        let floats = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from_le_bytes(*c))
            .collect();
        Ok(Kokoro {
            session: session(&folder.join("model.onnx"))?,
            tag: voice.tag,
            vocab: kokoro_vocab(&tokenizer)?,
            voice: floats,
            phonemizer: phonemes::for_kokoro_in(voice.tag, Some(folder))?,
        })
    }
}

impl Synth for Kokoro {
    fn speak(&mut self, text: &str) -> Result<Vec<f32>, TtsError> {
        let phonemes = self
            .phonemizer
            .phonemes(&phonemes::book_text(text, self.tag))?;
        let mut out = Vec::new();
        for tokens in kokoro_tokens(&phonemes, &self.vocab) {
            let style = kokoro_style(&self.voice, tokens.len())
                // Not UI text: the same error.
                .ok_or_else(|| engine_error("the voice file is empty"))?
                .to_vec();
            let mut ids = Vec::with_capacity(tokens.len() + 2);
            ids.push(0);
            ids.extend(tokens);
            ids.push(0);
            let len = ids.len();
            let mut session = self.session.lock();
            let outputs = session
                .run(ort::inputs![
                    "input_ids" => Tensor::from_array(Array2::from_shape_vec((1, len), ids).map_err(engine_error)?).map_err(engine_error)?,
                    "style" => Tensor::from_array(Array2::from_shape_vec((1, 256), style).map_err(engine_error)?).map_err(engine_error)?,
                    "speed" => Tensor::from_array(Array1::from_vec(vec![1.0f32])).map_err(engine_error)?,
                ])
                .map_err(engine_error)?;
            let (_, wave) = outputs[0]
                .try_extract_tensor::<f32>()
                .map_err(engine_error)?;
            out.extend_from_slice(wave);
        }
        Ok(out)
    }

    fn input(&self, text: &str) -> String {
        self.phonemizer.input(&phonemes::book_text(text, self.tag))
    }
}

// Piper.

/// The phoneme ids of Piper for `ipa`: `^`, then each phoneme followed by the pad `_`,
/// then `$`. A phoneme is the longest key of `map` at the place; a character without a
/// key is left out. Without `pads`, only `^` gets a pad: a voice of pinyin learned a pad
/// after each syllable, and its front end puts the pads in `ipa` ([`crate::pinyin`]).
pub fn piper_ids(ipa: &str, map: &HashMap<String, Vec<i64>>, pads: bool) -> Vec<i64> {
    let longest = map.keys().map(|k| k.chars().count()).max().unwrap_or(1);
    let id = |key: &str| map.get(key).cloned().unwrap_or_default();
    let mut ids = id("^");
    ids.extend(id("_"));
    let pad = if pads { id("_") } else { Vec::new() };
    let chars: Vec<char> = ipa.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let mut matched = false;
        for len in (1..=longest.min(chars.len() - i)).rev() {
            let key: String = chars[i..i + len].iter().collect();
            if let Some(found) = map.get(&key) {
                ids.extend(found);
                ids.extend(&pad);
                i += len;
                matched = true;
                break;
            }
        }
        if !matched {
            i += 1;
        }
    }
    ids.extend(id("$"));
    ids
}

struct Piper {
    session: Shared,
    /// The language of the voice: "en-GB".
    tag: &'static str,
    map: HashMap<String, Vec<i64>>,
    scales: [f32; 3],
    rate: u32,
    phonemizer: Phonemizer,
    /// A pad after each phoneme ([`piper_ids`]); not for a voice of pinyin.
    pads: bool,
    /// The speaker of a model of several speakers: the input `sid`.
    speaker: Option<i64>,
}

impl Piper {
    fn load(folder: &Path, voice: &VoiceSpec) -> Result<Piper, TtsError> {
        let config = std::fs::read_to_string(folder.join("model.onnx.json"))
            .map_err(|e| TtsError::Missing(format!("model.onnx.json: {e}")))?;
        let config: serde_json::Value = serde_json::from_str(&config).map_err(engine_error)?;
        let map: HashMap<String, Vec<i64>> =
            serde_json::from_value(config["phoneme_id_map"].clone()).map_err(engine_error)?;
        let inference = &config["inference"];
        let scale = |key: &str, default: f64| inference[key].as_f64().unwrap_or(default) as f32;
        // A model of several speakers needs the speaker: the one that `engine_voice`
        // names after a colon ("model:F"), else the first one.
        let speakers = config["num_speakers"].as_u64().unwrap_or(1);
        let speaker = (speakers > 1).then(|| {
            voice
                .engine_voice
                .split_once(':')
                .and_then(|(_, name)| config["speaker_id_map"][name].as_i64())
                .unwrap_or(0)
        });
        Ok(Piper {
            session: session(&folder.join("model.onnx"))?,
            tag: voice.tag,
            map,
            scales: crate::catalog::piper_scales(voice.pack).unwrap_or([
                scale("noise_scale", 0.667),
                scale("length_scale", 1.0),
                scale("noise_w", 0.8),
            ]),
            rate: config["audio"]["sample_rate"].as_u64().unwrap_or(22_050) as u32,
            phonemizer: phonemes::for_piper_model(
                voice.tag,
                config["espeak"]["voice"].as_str(),
                config["phoneme_type"].as_str(),
                Some(folder),
            )?,
            pads: config["phoneme_type"].as_str() != Some("pinyin"),
            speaker,
        })
    }
}

impl Synth for Piper {
    fn speak(&mut self, text: &str) -> Result<Vec<f32>, TtsError> {
        let ipa = self
            .phonemizer
            .phonemes(&phonemes::book_text(text, self.tag))?;
        let ids = piper_ids(&ipa, &self.map, self.pads);
        let len = ids.len();
        let mut session = self.session.lock();
        let mut inputs = ort::inputs![
                "input" => Tensor::from_array(Array2::from_shape_vec((1, len), ids).map_err(engine_error)?).map_err(engine_error)?,
                "input_lengths" => Tensor::from_array(Array1::from_vec(vec![len as i64])).map_err(engine_error)?,
                "scales" => Tensor::from_array(Array1::from_vec(self.scales.to_vec())).map_err(engine_error)?,
        ];
        if let Some(sid) = self.speaker {
            inputs.push((
                "sid".into(),
                Tensor::from_array(Array1::from_vec(vec![sid]))
                    .map_err(engine_error)?
                    .into(),
            ));
        }
        let outputs = session.run(inputs).map_err(engine_error)?;
        let (_, wave) = outputs[0]
            .try_extract_tensor::<f32>()
            .map_err(engine_error)?;
        Ok(resample(wave, self.rate, RATE))
    }

    fn input(&self, text: &str) -> String {
        self.phonemizer.input(&phonemes::book_text(text, self.tag))
    }
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;
