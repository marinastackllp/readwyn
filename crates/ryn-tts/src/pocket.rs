//! The graphs are INT8 where the export has them: the float `flow_lm_main` alone is above the limit
//! of one download.

use std::borrow::Cow;
use std::path::Path;

use ort::session::SessionInputValue;
use ort::value::{DynValue, Tensor};
use rand::SeedableRng;
use rand::rngs::StdRng;
use rand_distr::{Distribution, Normal};
use serde::Deserialize;

use crate::TtsError;
use crate::catalog::VoiceSpec;
use crate::engine::{Shared, Synth, session};

pub const END_THRESHOLD: f32 = -4.0;
pub const IGNORED_STEPS: usize = 6;
pub const TEMPERATURE: f32 = 0.3;
pub const CONTEXT: usize = 1000;
/// In samples (5 ms).
pub const FADE_IN: usize = 120;
const DECODE_BLOCK: usize = 12;

pub const TEXT_CONDITIONER: &str = "text_conditioner.onnx";
pub const FLOW_LM_MAIN: &str = "flow_lm_main_int8.onnx";
pub const FLOW_LM_FLOW: &str = "flow_lm_flow_int8.onnx";
pub const MIMI_DECODER: &str = "mimi_decoder_int8.onnx";

fn engine_error(e: impl std::fmt::Display) -> TtsError {
    TtsError::Engine(e.to_string())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rules {
    pub language: String,
    pub remove_semicolons: bool,
    pub pad_short: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prepared {
    pub text: String,
    pub words: usize,
}

const SENTENCE_MARKS: &[char] = &['.', '?', '!', '…'];
const CLAUSE_MARKS: &[char] = &[',', ';', ':'];
const CLOSERS: &[char] = &['"', '\'', '\u{201D}', '\u{2019}', ')', ']', '»'];
const OPEN_ENDS: &[char] = &[',', ';', ':', '-', '–', '—'];

/// The tokenizers have no piece for these characters: the model speaks a filler or stops before
/// them.
fn map_char(c: char, language: &str) -> Option<char> {
    match c {
        '"' | '\u{201C}' | '\u{201D}' | '\u{201E}' | '«' | '»' | '(' | ')' | '[' | ']' => None,
        '\u{2018}' | '\u{2019}' => Some('\''),
        '–' => Some(','),
        '—' if language == "german" => Some(','),
        '¿' | '¡' if language == "spanish" => None,
        c => Some(c),
    }
}

fn has_map(language: &str) -> bool {
    matches!(language, "german" | "italian" | "spanish" | "portuguese")
}

fn drop_mark_after_sentence_end(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if CLAUSE_MARKS.contains(&c) {
            let kept = out.trim_end().len();
            if out[..kept].ends_with(SENTENCE_MARKS) {
                out.truncate(kept);
                continue;
            }
        }
        out.push(c);
    }
    out
}

fn end_with_mark(text: &str) -> String {
    let core = text.trim_end_matches(|c: char| CLOSERS.contains(&c) || c == ' ');
    if core.is_empty() || core.ends_with(SENTENCE_MARKS) {
        return text.to_owned();
    }
    if core.ends_with(OPEN_ENDS) {
        let closers: String = text[core.len()..].chars().filter(|&c| c != ' ').collect();
        let base = core.trim_end_matches(|c: char| OPEN_ENDS.contains(&c) || c == ' ');
        return format!("{base}.{closers}");
    }
    format!("{text}.")
}

pub fn spell_numbers(text: &str, rules: &Rules) -> String {
    let tag = match rules.language.as_str() {
        "german" => "de",
        "italian" => "it",
        "spanish" => "es",
        "portuguese" => "pt",
        _ => "",
    };
    let text = crate::numbers::spell(&crate::phonemes::book_text(text, tag), tag);
    quotation_marks(&text)
}

/// With a single quotation mark, the model babbles or adds a word ("'Weiber" as "weil bei"). After
/// a colon ("sagte: »Nun") it says a word that is not in the text, so a colon is a comma, but not
/// in "3:15".
/// An apostrophe in a word or at its end ("geht's", "hab'") stays.
fn quotation_marks(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut open = false;
    for (i, &c) in chars.iter().enumerate() {
        let before = i.checked_sub(1).map(|b| chars[b]);
        let after = chars.get(i + 1).copied();
        match c {
            '‚' | '‘' | '›' | '‹' => continue,
            '\'' if !before.is_some_and(char::is_alphanumeric)
                && after.is_some_and(char::is_alphabetic) =>
            {
                open = true;
                continue;
            }
            '\'' if open
                && before
                    .is_some_and(|b| b.is_alphabetic() || matches!(b, '…' | '.' | '!' | '?'))
                && !after.is_some_and(char::is_alphanumeric) =>
            {
                open = false;
                continue;
            }
            ':' if !(before.is_some_and(|c| c.is_ascii_digit())
                && after.is_some_and(|c| c.is_ascii_digit())) =>
            {
                if !out.ends_with(',') {
                    out.push(',');
                }
                continue;
            }
            _ => {}
        }
        out.push(c);
    }
    out
}

pub fn prepare(text: &str, rules: &Rules) -> Option<Prepared> {
    let mut text = text.trim().to_owned();
    if has_map(&rules.language) {
        let mapped: String = text
            .chars()
            .filter_map(|c| map_char(c, &rules.language))
            .collect();
        let reduced = mapped.split_whitespace().collect::<Vec<_>>().join(" ");
        text = drop_mark_after_sentence_end(&reduced).trim().to_owned();
    }
    if text.is_empty() {
        return None;
    }
    text = text.replace(['\n', '\r'], " ").replace("  ", " ");
    if rules.remove_semicolons {
        text = text.replace(';', ",");
    }
    let words = text.split_whitespace().count();
    let mut chars = text.chars();
    if let Some(first) = chars.next() {
        text = first.to_uppercase().chain(chars).collect();
    }
    text = end_with_mark(&text);
    if rules.pad_short && words < 5 {
        text = format!("        {text}");
    }
    Some(Prepared { text, words })
}

fn split_after(text: &str, marks: &[char]) -> Vec<String> {
    let mut parts = Vec::new();
    let mut start = 0;
    for (i, c) in text.char_indices() {
        if c.is_whitespace() {
            let before = text[start..i].trim_end_matches(CLOSERS);
            if before.ends_with(marks) {
                parts.push(text[start..i].trim().to_owned());
                start = i;
            }
        }
    }
    parts.push(text[start..].trim().to_owned());
    parts.retain(|p| !p.is_empty());
    parts
}

fn ends_with_decimal(text: &str) -> bool {
    let t = text.trim_end_matches(|c: char| !c.is_alphanumeric() && c != '_');
    let u = t.trim_end_matches(|c: char| c.is_ascii_digit());
    if u.len() == t.len() {
        return false;
    }
    let Some(v) = u.strip_suffix(['.', ',']) else {
        return false;
    };
    v.ends_with(|c: char| c.is_ascii_digit())
}

fn pack(pieces: Vec<String>, limit: usize, count: &dyn Fn(&str) -> usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for piece in pieces {
        if current.is_empty() {
            current = piece;
            continue;
        }
        let joined = format!("{current} {piece}");
        if count(&joined) <= limit {
            current = joined;
        } else {
            out.push(std::mem::replace(&mut current, piece));
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

pub fn chunks(text: &str, limit: usize, count: &dyn Fn(&str) -> usize) -> Vec<String> {
    if count(text) <= limit {
        return vec![text.to_owned()];
    }
    let mut pieces = Vec::new();
    for segment in split_after(text, SENTENCE_MARKS) {
        if count(&segment) <= limit {
            pieces.push(segment);
            continue;
        }
        for part in split_after(&segment, CLAUSE_MARKS) {
            if count(&part) <= limit {
                pieces.push(part);
            } else {
                let words = part.split_whitespace().map(str::to_owned).collect();
                pieces.extend(pack(words, limit, count));
            }
        }
    }
    let mut joined: Vec<String> = Vec::with_capacity(pieces.len());
    let mut pending: Option<String> = None;
    for piece in pieces {
        let piece = match pending.take() {
            Some(before) => format!("{before} {piece}"),
            None => piece,
        };
        if ends_with_decimal(&piece) {
            pending = Some(piece);
        } else {
            joined.push(piece);
        }
    }
    joined.extend(pending);
    pack(joined, limit, count)
}

/// 3 tokens a second, and 2 seconds more.
pub fn max_frames(tokens: usize) -> usize {
    ((tokens + 6) * 25).div_ceil(6)
}

pub fn frames_after_end(words: usize, given: Option<usize>) -> usize {
    given.unwrap_or(if words <= 4 { 5 } else { 3 })
}

#[derive(Debug, Clone)]
pub struct Ending {
    after: usize,
    max: usize,
    end: Option<usize>,
}

impl Ending {
    pub fn new(after: usize, max: usize) -> Ending {
        Ending {
            after,
            max,
            end: None,
        }
    }

    pub fn stop(&mut self, step: usize, logit: f32) -> bool {
        if step >= self.max {
            return true;
        }
        if self.end.is_none() && step >= IGNORED_STEPS && logit > END_THRESHOLD {
            self.end = Some(step);
        }
        self.end.is_some_and(|end| step >= end + self.after)
    }

    pub fn end(&self) -> Option<usize> {
        self.end
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct StateSpec {
    pub input_name: String,
    pub output_name: String,
    pub module: String,
    pub key: String,
    pub dtype: String,
    pub shape: Vec<usize>,
    pub fill: String,
}

fn default_tokenizer() -> String {
    "tokenizer.model".to_owned()
}

#[derive(Debug, Clone, Deserialize)]
pub struct Bundle {
    pub language: String,
    #[serde(default = "default_tokenizer")]
    pub tokenizer_file: String,
    #[serde(default)]
    pub remove_semicolons: bool,
    #[serde(default)]
    pub pad_with_spaces_for_short_inputs: bool,
    pub model_recommended_frames_after_eos: Option<usize>,
    pub max_token_per_chunk: usize,
    pub latent_dim: usize,
    pub conditioning_dim: usize,
    pub samples_per_frame: usize,
    pub flow_lm_state_manifest: Vec<StateSpec>,
    pub mimi_state_manifest: Vec<StateSpec>,
}

impl Bundle {
    pub fn parse(json: &str) -> Result<Bundle, TtsError> {
        serde_json::from_str(json).map_err(|e| engine_error(format!("bundle.json: {e}")))
    }

    pub fn rules(&self) -> Rules {
        Rules {
            language: self.language.clone(),
            remove_semicolons: self.remove_semicolons,
            pad_short: self.pad_with_spaces_for_short_inputs,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Data {
    F32(Vec<f32>),
    I64(Vec<i64>),
    Bool(Vec<bool>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub shape: Vec<usize>,
    pub data: Data,
}

pub fn initial(spec: &StateSpec) -> Result<State, TtsError> {
    let n: usize = spec.shape.iter().product();
    let bad = || {
        engine_error(format!(
            // Not UI text: an error of the model of a voice, for developers.
            "{}: fill {} of {}",
            spec.input_name, spec.fill, spec.dtype
        ))
    };
    if spec.fill == "empty" && n != 0 {
        return Err(bad());
    }
    let data = match (spec.dtype.as_str(), spec.fill.as_str()) {
        ("float32", "nan") => Data::F32(vec![f32::NAN; n]),
        ("float32", "zeros" | "empty") => Data::F32(vec![0.0; n]),
        ("float32", "ones") => Data::F32(vec![1.0; n]),
        ("int64", "zeros" | "empty") => Data::I64(vec![0; n]),
        ("int64", "ones") => Data::I64(vec![1; n]),
        ("bool", "zeros" | "empty") => Data::Bool(vec![false; n]),
        ("bool", "ones") => Data::Bool(vec![true; n]),
        _ => return Err(bad()),
    };
    Ok(State {
        shape: spec.shape.clone(),
        data,
    })
}

fn voice_error(e: impl std::fmt::Display) -> TtsError {
    // Not UI text: an error of the model of a voice, for developers.
    engine_error(format!("the voice file: {e}"))
}

pub fn voice_states(manifest: &[StateSpec], bytes: &[u8]) -> Result<Vec<State>, TtsError> {
    use safetensors::{Dtype, SafeTensors};
    let file = SafeTensors::deserialize(bytes).map_err(voice_error)?;
    let tensor = |name: String| {
        file.tensor(&name)
            .map_err(|e| voice_error(format!("{name}: {e}")))
    };
    manifest
        .iter()
        .map(|spec| match spec.key.as_str() {
            "cache" => {
                let view = tensor(format!("{}/cache", spec.module))?;
                let (have, want) = (view.shape(), &spec.shape);
                let fits = view.dtype() == Dtype::F32
                    && have.len() == 5
                    && want.len() == 5
                    && have[0] == want[0]
                    && have[1] == want[1]
                    && have[2] <= want[2]
                    && have[3] == want[3]
                    && have[4] == want[4];
                if !fits {
                    return Err(voice_error(format!(
                        // Not UI text: an error of the model of a voice, for developers.
                        "{}: shape {have:?}, not {want:?}",
                        spec.module
                    )));
                }
                let src: Vec<f32> = view
                    .data()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|b| f32::from_le_bytes(*b))
                    .collect();
                let mut state = initial(spec)?;
                if let Data::F32(dst) = &mut state.data {
                    let inner = want[3] * want[4];
                    let (len, room) = (have[2] * inner, want[2] * inner);
                    for o in 0..want[0] * want[1] {
                        dst[o * room..o * room + len].copy_from_slice(&src[o * len..(o + 1) * len]);
                    }
                }
                Ok(state)
            }
            "step" => {
                let offset = match tensor(format!("{}/offset", spec.module)) {
                    Ok(view) if view.dtype() == Dtype::I64 && view.data().len() == 8 => {
                        let b = view.data();
                        i64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
                    }
                    // Not UI text: an error of the model of a voice, for developers.
                    Ok(_) => return Err(voice_error(format!("{}: offset", spec.module))),
                    Err(_) => {
                        let view = tensor(format!("{}/current_end", spec.module))?;
                        view.shape().first().copied().unwrap_or(0) as i64
                    }
                };
                Ok(State {
                    shape: spec.shape.clone(),
                    data: Data::I64(vec![offset; spec.shape.iter().product()]),
                })
            }
            _ => initial(spec),
        })
        .collect()
}

pub fn voice_positions(states: &[State]) -> Option<usize> {
    states.iter().find_map(|s| match &s.data {
        Data::I64(v) => v.first().map(|&p| p.max(0) as usize),
        _ => None,
    })
}

pub fn fade_in(samples: &mut [f32]) {
    for (k, s) in samples.iter_mut().take(FADE_IN).enumerate() {
        *s *= k as f32 / (FADE_IN - 1) as f32;
    }
}

/// The same sentence always gives the same audio.
pub fn seed(text: &str) -> u64 {
    ryn_hash::fnv1a_64(text.as_bytes())
}

pub struct Tokenizer(kitoken::Kitoken);

impl Tokenizer {
    pub fn load(path: &Path) -> Result<Tokenizer, TtsError> {
        if !path.is_file() {
            return Err(TtsError::Missing(path.display().to_string()));
        }
        kitoken::Kitoken::from_sentencepiece_file(path)
            .map(Tokenizer)
            // Not UI text: an error of the model of a voice, for developers.
            .map_err(|e| engine_error(format!("tokenizer: {e}")))
    }

    pub fn ids(&self, text: &str) -> Result<Vec<u32>, TtsError> {
        self.0
            .encode(text, false)
            // Not UI text: an error of the model of a voice, for developers.
            .map_err(|e| engine_error(format!("tokenizer: {e}")))
    }
}

fn to_value(state: &State) -> Result<DynValue, TtsError> {
    let shape = state.shape.clone();
    match &state.data {
        Data::F32(v) => Tensor::from_array((shape, v.clone())).map(|t| t.into_dyn()),
        Data::I64(v) => Tensor::from_array((shape, v.clone())).map(|t| t.into_dyn()),
        Data::Bool(v) => Tensor::from_array((shape, v.clone())).map(|t| t.into_dyn()),
    }
    .map_err(engine_error)
}

fn floats(shape: [usize; 3], data: Vec<f32>) -> Result<DynValue, TtsError> {
    Tensor::from_array((shape, data))
        .map(|t| t.into_dyn())
        .map_err(engine_error)
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChunkReport {
    pub tokens: usize,
    pub frames: usize,
    pub end: Option<usize>,
    pub logits: Vec<f32>,
}

pub struct Pocket {
    bundle: Bundle,
    tokenizer: Tokenizer,
    conditioner: Shared,
    main: Shared,
    flow: Shared,
    decoder: Shared,
    voice: Vec<DynValue>,
    mimi: Vec<DynValue>,
    room: usize,
    pub temperature: f32,
    pub reports: Vec<ChunkReport>,
}

impl Pocket {
    pub fn load(folder: &Path, voice: &str) -> Result<Pocket, TtsError> {
        // ONNX Runtime starts first: the voice states below are tensors.
        crate::engine::environment()?;
        let read = |name: &str| {
            std::fs::read(folder.join(name)).map_err(|e| TtsError::Missing(format!("{name}: {e}")))
        };
        let json = String::from_utf8(read("bundle.json")?).map_err(engine_error)?;
        let bundle = Bundle::parse(&json)?;
        let tokenizer = Tokenizer::load(&folder.join(&bundle.tokenizer_file))?;
        let states = voice_states(
            &bundle.flow_lm_state_manifest,
            &read(&format!("{voice}.safetensors"))?,
        )?;
        // Not UI text: an error of the model of a voice, for developers.
        let positions = voice_positions(&states).ok_or_else(|| voice_error("no position"))?;
        let room = (1..CONTEXT)
            .take_while(|&t| positions + t + max_frames(t) <= CONTEXT)
            .last()
            // Not UI text: an error of the model of a voice, for developers.
            .ok_or_else(|| voice_error("the voice fills the context"))?;
        let voice = states.iter().map(to_value).collect::<Result<_, _>>()?;
        let mimi = bundle
            .mimi_state_manifest
            .iter()
            .map(|spec| initial(spec).and_then(|s| to_value(&s)))
            .collect::<Result<_, _>>()?;
        Ok(Pocket {
            conditioner: session(&folder.join(TEXT_CONDITIONER))?,
            main: session(&folder.join(FLOW_LM_MAIN))?,
            flow: session(&folder.join(FLOW_LM_FLOW))?,
            decoder: session(&folder.join(MIMI_DECODER))?,
            bundle,
            tokenizer,
            voice,
            mimi,
            room,
            temperature: TEMPERATURE,
            reports: Vec::new(),
        })
    }

    fn step(
        &self,
        sequence: DynValue,
        text: DynValue,
        states: Vec<SessionInputValue<'_>>,
    ) -> Result<(Vec<f32>, f32, Vec<DynValue>), TtsError> {
        let manifest = &self.bundle.flow_lm_state_manifest;
        let mut inputs: Vec<(Cow<'_, str>, SessionInputValue<'_>)> =
            Vec::with_capacity(2 + manifest.len());
        inputs.push(("sequence".into(), sequence.into()));
        inputs.push(("text_embeddings".into(), text.into()));
        for (spec, value) in manifest.iter().zip(states) {
            inputs.push((spec.input_name.as_str().into(), value));
        }
        let mut session = self.main.lock();
        let mut outputs = session.run(inputs).map_err(engine_error)?;
        let (_, conditioning) = outputs["conditioning"]
            .try_extract_tensor::<f32>()
            .map_err(engine_error)?;
        let conditioning = conditioning.to_vec();
        let (_, eos) = outputs["eos_logit"]
            .try_extract_tensor::<f32>()
            .map_err(engine_error)?;
        let eos = eos.first().copied().unwrap_or(f32::NEG_INFINITY);
        let states = manifest
            .iter()
            .map(|spec| {
                outputs
                    .remove(&spec.output_name)
                    // Not UI text: an error of the model of a voice, for developers.
                    .ok_or_else(|| engine_error(format!("no {}", spec.output_name)))
            })
            .collect::<Result<_, _>>()?;
        Ok((conditioning, eos, states))
    }

    fn frame(&self, conditioning: Vec<f32>, noise: Vec<f32>) -> Result<Vec<f32>, TtsError> {
        let width = conditioning.len();
        let latent = noise.len();
        let mut session = self.flow.lock();
        let outputs = session
            .run(ort::inputs![
                "c" => Tensor::from_array(([1, width], conditioning)).map_err(engine_error)?,
                "s" => Tensor::from_array(([1usize, 1], vec![0.0f32])).map_err(engine_error)?,
                "t" => Tensor::from_array(([1usize, 1], vec![1.0f32])).map_err(engine_error)?,
                "x" => Tensor::from_array(([1, latent], noise.clone())).map_err(engine_error)?,
            ])
            .map_err(engine_error)?;
        let (_, dir) = outputs["flow_dir"]
            .try_extract_tensor::<f32>()
            .map_err(engine_error)?;
        Ok(noise.iter().zip(dir).map(|(x, d)| x + d).collect())
    }

    fn generate(
        &self,
        ids: &[u32],
        words: usize,
        seed: u64,
    ) -> Result<(Vec<f32>, ChunkReport), TtsError> {
        let latent = self.bundle.latent_dim;
        let width = self.bundle.conditioning_dim;
        let tokens: Vec<i64> = ids.iter().map(|&id| i64::from(id)).collect();
        let t = tokens.len();
        let embeddings = {
            let mut session = self.conditioner.lock();
            let mut outputs = session
                .run(ort::inputs![
                    "token_ids" => Tensor::from_array(([1, t], tokens)).map_err(engine_error)?,
                ])
                .map_err(engine_error)?;
            outputs
                .remove("embeddings")
                // Not UI text: an error of the model of a voice, for developers.
                .ok_or_else(|| engine_error("no embeddings"))?
        };
        let voice = self.voice.iter().map(SessionInputValue::from).collect();
        let (_, _, mut states) =
            self.step(floats([1, 0, latent], Vec::new())?, embeddings, voice)?;

        let after = frames_after_end(words, self.bundle.model_recommended_frames_after_eos);
        let mut ending = Ending::new(after, max_frames(t));
        let normal = Normal::new(0.0f32, self.temperature.max(0.0).sqrt()).map_err(engine_error)?;
        let mut rng = StdRng::seed_from_u64(seed);
        let mut frames = Vec::new();
        let mut logits = Vec::new();
        let mut input = vec![f32::NAN; latent];
        for step in 0.. {
            let sequence = floats([1, 1, latent], input)?;
            let text = floats([1, 0, width], Vec::new())?;
            let owned = states.into_iter().map(SessionInputValue::from).collect();
            let (conditioning, eos, next) = self.step(sequence, text, owned)?;
            states = next;
            logits.push(eos);
            if ending.stop(step, eos) {
                break;
            }
            let noise = (0..latent).map(|_| normal.sample(&mut rng)).collect();
            input = self.frame(conditioning, noise)?;
            frames.extend_from_slice(&input);
        }
        let report = ChunkReport {
            tokens: t,
            frames: frames.len() / latent.max(1),
            end: ending.end(),
            logits,
        };
        Ok((frames, report))
    }

    fn decode(&self, frames: &[f32]) -> Result<Vec<f32>, TtsError> {
        let latent = self.bundle.latent_dim;
        let manifest = &self.bundle.mimi_state_manifest;
        let mut audio =
            Vec::with_capacity(frames.len() / latent.max(1) * self.bundle.samples_per_frame);
        let mut states: Option<Vec<DynValue>> = None;
        for block in frames.chunks(DECODE_BLOCK * latent) {
            let n = block.len() / latent;
            let mut inputs: Vec<(Cow<'_, str>, SessionInputValue<'_>)> =
                Vec::with_capacity(1 + manifest.len());
            inputs.push((
                "latent".into(),
                floats([1, n, latent], block.to_vec())?.into(),
            ));
            match states.take() {
                Some(owned) => {
                    for (spec, value) in manifest.iter().zip(owned) {
                        inputs.push((spec.input_name.as_str().into(), value.into()));
                    }
                }
                None => {
                    for (spec, value) in manifest.iter().zip(&self.mimi) {
                        inputs.push((spec.input_name.as_str().into(), value.into()));
                    }
                }
            }
            let mut session = self.decoder.lock();
            let mut outputs = session.run(inputs).map_err(engine_error)?;
            let (_, samples) = outputs["audio_frame"]
                .try_extract_tensor::<f32>()
                .map_err(engine_error)?;
            audio.extend_from_slice(samples);
            states = Some(
                manifest
                    .iter()
                    .map(|spec| {
                        outputs
                            .remove(&spec.output_name)
                            // Not UI text: an error of the model of a voice, for developers.
                            .ok_or_else(|| engine_error(format!("no {}", spec.output_name)))
                    })
                    .collect::<Result<_, _>>()?,
            );
        }
        fade_in(&mut audio);
        Ok(audio)
    }
}

impl Synth for Pocket {
    fn speak(&mut self, text: &str) -> Result<Vec<f32>, TtsError> {
        self.reports.clear();
        let rules = self.bundle.rules();
        let Some(whole) = prepare(&spell_numbers(text, &rules), &rules) else {
            return Ok(Vec::new());
        };
        let count = |t: &str| self.tokenizer.ids(t).map_or(usize::MAX, |ids| ids.len());
        let parts = chunks(&whole.text, self.bundle.max_token_per_chunk, &count);
        let mut audio = Vec::new();
        for part in parts {
            let Some(prepared) = prepare(&part, &rules) else {
                continue;
            };
            let ids = self.tokenizer.ids(&prepared.text)?;
            for ids in ids.chunks(self.room) {
                let (frames, report) = self.generate(ids, prepared.words, seed(&prepared.text))?;
                self.reports.push(report);
                audio.extend(self.decode(&frames)?);
            }
        }
        Ok(audio)
    }

    fn input(&self, text: &str) -> String {
        let rules = self.bundle.rules();
        prepare(&spell_numbers(text, &rules), &rules).map_or_else(String::new, |p| p.text)
    }
}

pub fn load(folder: &Path, voice: &VoiceSpec) -> Result<Box<dyn Synth>, TtsError> {
    Ok(Box::new(Pocket::load(folder, voice.engine_voice)?))
}

#[cfg(test)]
#[path = "pocket_tests.rs"]
mod tests;
