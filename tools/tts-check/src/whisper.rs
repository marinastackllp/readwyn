//! Speech recognition with Whisper on candle: greedy decoding, the language forced, no
//! timestamps.

use std::collections::HashMap;
use std::path::Path;

use candle_core::{D, DType, Device, IndexOp, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::whisper::{self as w, Config, audio, model::Whisper};

use crate::decoder::Decoder;

/// The sample rate of the input.
pub const RATE: u32 = w::SAMPLE_RATE as u32;

pub struct Recognizer {
    model: Whisper,
    decoder: Decoder,
    config: Config,
    device: Device,
    filters: Vec<f32>,
    vocab: Vec<String>,
    special: HashMap<String, u32>,
    eot: u32,
    bias: Tensor,
    /// The token embedding, transposed and contiguous: the logits of a step are
    /// `x · embeddingᵀ`. candle's `final_linear` transposes the matrix of 51866 × 1280 at
    /// each step, which took about 1 s a token on the CPU.
    unembed: Tensor,
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// The device: Metal on macOS if it starts, else the CPU.
pub fn device() -> Device {
    #[cfg(target_os = "macos")]
    if let Ok(d) = Device::new_metal(0) {
        return d;
    }
    Device::Cpu
}

/// The mel filters of Whisper: the triangles of the Slaney mel scale over the bins of an
/// FFT of 400 samples at 16 kHz, with the area of each triangle normalized. Row-major,
/// `n_mels` rows of 201 bins.
pub fn mel_filters(n_mels: usize) -> Vec<f32> {
    let sr = f64::from(RATE);
    let n_fft = w::N_FFT;
    let bins = n_fft / 2 + 1;
    let f_sp = 200.0 / 3.0;
    let min_log_hz = 1000.0;
    let min_log_mel = min_log_hz / f_sp;
    let logstep = 6.4f64.ln() / 27.0;
    let hz_to_mel = |f: f64| {
        if f >= min_log_hz {
            min_log_mel + (f / min_log_hz).ln() / logstep
        } else {
            f / f_sp
        }
    };
    let mel_to_hz = |m: f64| {
        if m >= min_log_mel {
            min_log_hz * (logstep * (m - min_log_mel)).exp()
        } else {
            f_sp * m
        }
    };
    let top = hz_to_mel(sr / 2.0);
    let points: Vec<f64> = (0..n_mels + 2)
        .map(|i| mel_to_hz(top * i as f64 / (n_mels + 1) as f64))
        .collect();
    let mut out = vec![0f32; n_mels * bins];
    for m in 0..n_mels {
        let (lo, mid, hi) = (points[m], points[m + 1], points[m + 2]);
        let norm = 2.0 / (hi - lo);
        for k in 0..bins {
            let f = k as f64 * sr / n_fft as f64;
            let up = (f - lo) / (mid - lo);
            let down = (hi - f) / (hi - mid);
            out[m * bins + k] = (up.min(down).max(0.0) * norm) as f32;
        }
    }
    out
}

/// The byte of each character of the byte-level BPE of Whisper.
fn byte_of_char() -> HashMap<char, u8> {
    let mut map = HashMap::new();
    let mut extra = 0u32;
    for b in 0..=255u8 {
        let printable = (b'!'..=b'~').contains(&b) || (0xA1..=0xAC).contains(&b) || b >= 0xAE;
        let c = if printable {
            char::from(b)
        } else {
            extra += 1;
            char::from_u32(255 + extra).unwrap_or('\u{FFFD}')
        };
        map.insert(c, b);
    }
    map
}

impl Recognizer {
    pub fn load(dir: &Path, device: Device) -> Result<Recognizer, String> {
        let read = |name: &str| {
            std::fs::read(dir.join(name)).map_err(|e| format!("{}: {e}", dir.join(name).display()))
        };
        let config: Config = serde_json::from_slice(&read("config.json")?).map_err(err)?;
        let tokenizer: serde_json::Value =
            serde_json::from_slice(&read("tokenizer.json")?).map_err(err)?;
        let mut ids: Vec<(String, u32)> = Vec::new();
        if let Some(vocab) = tokenizer["model"]["vocab"].as_object() {
            for (k, v) in vocab {
                if let Some(id) = v.as_u64() {
                    ids.push((k.clone(), id as u32));
                }
            }
        }
        let mut special = HashMap::new();
        for t in tokenizer["added_tokens"].as_array().into_iter().flatten() {
            if let (Some(c), Some(id)) = (t["content"].as_str(), t["id"].as_u64()) {
                ids.push((c.to_owned(), id as u32));
                special.insert(c.to_owned(), id as u32);
            }
        }
        let size = ids.iter().map(|(_, i)| *i as usize + 1).max().unwrap_or(0);
        let mut vocab = vec![String::new(); size.max(config.vocab_size)];
        for (s, i) in ids {
            vocab[i as usize] = s;
        }
        let eot = *special
            .get(w::EOT_TOKEN)
            .ok_or("the tokenizer has no end of text")?;
        let mut bias = vec![0f32; config.vocab_size];
        for (i, b) in bias.iter_mut().enumerate() {
            if i as u32 > eot || config.suppress_tokens.contains(&(i as u32)) {
                *b = f32::NEG_INFINITY;
            }
        }
        let bias = Tensor::new(bias.as_slice(), &device).map_err(err)?;
        let weights = read("model.safetensors")?;
        let vb =
            VarBuilder::from_buffered_safetensors(weights, DType::F32, &device).map_err(err)?;
        let model = Whisper::load(&vb, config.clone()).map_err(err)?;
        let unembed = vb
            .get(
                (config.vocab_size, config.d_model),
                "model.decoder.embed_tokens.weight",
            )
            .and_then(|w| w.t())
            .and_then(|w| w.contiguous())
            .map_err(err)?;
        let decoder = Decoder::load(&vb, &config)?;
        Ok(Recognizer {
            decoder,
            unembed,
            filters: mel_filters(config.num_mel_bins),
            model,
            config,
            device,
            vocab,
            special,
            eot,
            bias,
        })
    }

    fn token(&self, s: &str) -> Result<u32, String> {
        self.special
            .get(s)
            .copied()
            .ok_or_else(|| format!("the tokenizer has no {s}"))
    }

    /// The text of `pcm` (mono at [`RATE`], at most 30 s) in the language `lang`.
    pub fn transcribe(&mut self, pcm: &[f32], lang: &str) -> Result<String, String> {
        self.transcribe_at_most(pcm, lang, usize::MAX)
    }

    /// The text of `pcm` in the language `lang`, with at most `most` tokens: a window
    /// that Whisper hears as a loop ("XXXXXXXX…") stops there.
    pub fn transcribe_at_most(
        &mut self,
        pcm: &[f32],
        lang: &str,
        most: usize,
    ) -> Result<String, String> {
        let n_mels = self.config.num_mel_bins;
        let mel = audio::pcm_to_mel(&self.config, pcm, &self.filters);
        let frames = mel.len() / n_mels;
        let mel = Tensor::from_vec(mel, (1, n_mels, frames), &self.device)
            .and_then(|t| t.narrow(2, 0, w::N_FRAMES.min(frames)))
            .map_err(err)?;
        let features = self.model.encoder.forward(&mel, true).map_err(err)?;
        let mut tokens = vec![
            self.token(w::SOT_TOKEN)?,
            self.token(&format!("<|{lang}|>"))?,
            self.token(w::TRANSCRIBE_TOKEN)?,
            self.token(w::NO_TIMESTAMPS_TOKEN)?,
        ];
        let prompt = tokens.len();
        let most = most.min(self.config.max_target_positions / 2);
        self.decoder.start(&features)?;
        for &token in &tokens[..prompt - 1] {
            self.decoder.step(token, &self.device)?;
        }
        for _ in 0..most {
            let last = tokens[tokens.len() - 1];
            let hidden = self.decoder.step(last, &self.device)?;
            let logits = hidden
                .i(0)
                .and_then(|x| x.matmul(&self.unembed))
                .and_then(|l| l.i(0))
                .and_then(|l| l.broadcast_add(&self.bias))
                .map_err(err)?;
            let next = logits
                .argmax(D::Minus1)
                .and_then(|t| t.to_scalar::<u32>())
                .map_err(err)?;
            if next == self.eot {
                break;
            }
            tokens.push(next);
        }
        Ok(self.decode(&tokens[prompt..]))
    }

    fn decode(&self, tokens: &[u32]) -> String {
        let bytes_of = byte_of_char();
        let mut bytes = Vec::new();
        for &t in tokens {
            if t >= self.eot {
                continue;
            }
            for c in self
                .vocab
                .get(t as usize)
                .map(String::as_str)
                .unwrap_or("")
                .chars()
            {
                if let Some(&b) = bytes_of.get(&c) {
                    bytes.push(b);
                }
            }
        }
        String::from_utf8_lossy(&bytes).trim().to_owned()
    }
}

#[cfg(test)]
#[path = "whisper_tests.rs"]
mod tests;
