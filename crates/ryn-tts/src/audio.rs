//! The audio that Readwyn writes: Ogg Opus files of mono speech at 24 kHz, with the
//! machine-readable mark that the audio is generated (EU AI Act, Article 50).
//!
//! Each file of the audio cache and of an audiobook is one sentence ([`encode`]). Its
//! Opus tags hold:
//!
//! - `AI_GENERATED=true`;
//! - `DIGITAL_SOURCE_TYPE` with the IPTC term for media that a trained model made
//!   ([`DIGITAL_SOURCE_TYPE`]);
//! - `COMMENT` with the same in words;
//! - `VOICE` (the voice) and `MODEL` (the engine and the revision of its model).

use opus_pure::{
    Application, MAX_PACKET_BYTES, MAX_PACKET_SAMPLES, OggOpusReader, OggOpusWriter, OpusEncoder,
    OpusHead, OpusTags, Signal, Trim,
};

/// The sample rate of the audio of every engine, and of the files.
pub const RATE: u32 = 24_000;

/// The bit rate of the files: clear speech at about 14 MB an hour.
pub const BITRATE: i32 = 32_000;

/// The IPTC digital source type of media that a trained algorithm made.
pub const DIGITAL_SOURCE_TYPE: &str =
    "http://cv.iptc.org/newscodes/digitalsourcetype/trainedAlgorithmicMedia";

/// What the tags of a file name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    /// The identifier of the voice, for example `natural-heart`.
    pub voice: String,
    /// The engine and the revision of its model.
    pub model: String,
}

#[derive(Debug)]
pub struct AudioError(pub String);

impl std::fmt::Display for AudioError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for AudioError {}

impl From<opus_pure::Error> for AudioError {
    fn from(e: opus_pure::Error) -> Self {
        // Not UI text: an error of the audio, for developers.
        AudioError(format!("audio: {e}"))
    }
}

/// `seconds` of silence at `rate`.
pub fn silence(rate: u32, seconds: f32) -> Vec<f32> {
    vec![0.0; (rate as f32 * seconds).round() as usize]
}

/// The loudness of each unit after [`tidy`]: the RMS of its voiced windows (−20 dBFS).
pub const TARGET_RMS: f32 = 0.1;
/// The largest sample after [`tidy`].
pub const PEAK: f32 = 0.95;
/// A window of 20 ms is voiced if its RMS is above this (−50 dBFS).
const VOICED: f32 = 0.003;
/// The most and the least gain of [`tidy`].
const GAIN: (f32, f32) = (0.25, 8.0);

/// One unit of speech as Readwyn plays it, whatever the engine (`docs/reading/listening.md`,
/// "The audio"): the silence before the first voiced window is cut to 0.08 s and the
/// silence after the last one to 0.15 s, and the unit is brought to [`TARGET_RMS`] with
/// no sample above [`PEAK`]. A unit without a voiced window stays as it is. Without the
/// tidy, Giovanni and Jürgen are about 10 dB quieter than the other voices, and Giovanni
/// can start with 3 s of silence.
pub fn tidy(pcm: &[f32]) -> Vec<f32> {
    let window = (RATE / 50) as usize;
    let windows: Vec<(usize, f32)> = pcm
        .chunks(window)
        .enumerate()
        .map(|(i, w)| {
            let rms = (w.iter().map(|s| s * s).sum::<f32>() / w.len() as f32).sqrt();
            (i * window, rms)
        })
        .collect();
    let voiced: Vec<&(usize, f32)> = windows.iter().filter(|(_, rms)| *rms > VOICED).collect();
    let (Some(first), Some(last)) = (voiced.first(), voiced.last()) else {
        return pcm.to_vec();
    };
    let before = (0.08 * RATE as f32) as usize;
    let after = (0.15 * RATE as f32) as usize;
    let start = first.0.saturating_sub(before);
    let end = (last.0 + window + after).min(pcm.len());
    let power = voiced.iter().map(|(_, rms)| rms * rms).sum::<f32>() / voiced.len() as f32;
    let mut gain = (TARGET_RMS / power.sqrt()).clamp(GAIN.0, GAIN.1);
    let peak = pcm[start..end].iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if peak * gain > PEAK {
        gain = PEAK / peak;
    }
    pcm[start..end].iter().map(|s| s * gain).collect()
}

/// The Ogg Opus file of `pcm`, mono samples at [`RATE`], with the AI mark.
pub fn encode(pcm: &[f32], mark: &Mark) -> Result<Vec<u8>, AudioError> {
    let rate = RATE as i32;
    let frame = (rate / 50) as usize;
    let mut encoder = OpusEncoder::new(rate, 1, Application::Voip)?;
    encoder.bitrate_bps = BITRATE;
    encoder.signal_type = Some(Signal::Voice);
    let head = OpusHead::for_encoder(&encoder, RATE);
    let mut tags = OpusTags::new();
    // Not UI text: a tag of an audio file that Readwyn writes: the name of the app.
    tags.vendor = "Readwyn".to_owned();
    tags.push("AI_GENERATED", "true")?;
    tags.push("DIGITAL_SOURCE_TYPE", DIGITAL_SOURCE_TYPE)?;
    tags.push(
        "COMMENT",
        // Not UI text: a tag of an audio file that Readwyn writes: the file keeps one language.
        "AI-generated speech: synthesized by Readwyn with a neural voice.",
    )?;
    tags.push("VOICE", &mark.voice)?;
    tags.push("MODEL", &mark.model)?;

    let ticks = 48_000 / RATE as usize;
    let total = pcm.len();
    let frames = (total + (head.pre_skip as usize).div_ceil(ticks)).div_ceil(frame);
    let final_granule = u64::from(head.pre_skip) + (total * ticks) as u64;
    let mut writer = OggOpusWriter::with_tags(Vec::new(), head, tags)?;
    let mut packet = vec![0u8; MAX_PACKET_BYTES];
    let mut block = vec![0.0f32; frame];
    for i in 0..frames {
        let start = (i * frame).min(total);
        let end = (start + frame).min(total);
        block[..end - start].copy_from_slice(&pcm[start..end]);
        block[end - start..].fill(0.0);
        let n = encoder.encode(&block, frame, &mut packet)?;
        if i + 1 == frames {
            let duration = final_granule.saturating_sub(writer.granule() as u64);
            writer.write_packet_with_duration(&packet[..n], duration as u32)?;
        } else {
            writer.write_packet(&packet[..n])?;
        }
    }
    Ok(writer.finish()?)
}

/// The samples of an Ogg Opus file, mono at `rate` (8, 12, 16, 24, or 48 kHz).
pub fn decode(bytes: &[u8], rate: u32) -> Result<Vec<f32>, AudioError> {
    let mut reader = OggOpusReader::new(bytes)?;
    let channels = reader.head().channel_count as usize;
    let rate = rate as i32;
    let mut decoder = reader.head().decoder(rate)?;
    let mut trim = Trim::new(reader.head(), rate, channels)?;
    let mut block = vec![0.0f32; MAX_PACKET_SAMPLES * channels];
    let mut pcm = Vec::new();
    for packet in reader.packets() {
        let packet = packet?;
        let n = decoder.decode(&packet.data, MAX_PACKET_SAMPLES, &mut block)?;
        let kept = trim.keep(&packet, &block[..n * channels]);
        pcm.extend(kept.iter().step_by(channels.max(1)));
    }
    Ok(pcm)
}

/// The tags of an Ogg Opus file.
pub fn tags(bytes: &[u8]) -> Result<OpusTags, AudioError> {
    Ok(OggOpusReader::new(bytes)?.tags().clone())
}

/// True if the file carries the AI mark.
pub fn is_marked(bytes: &[u8]) -> bool {
    tags(bytes).is_ok_and(|t| {
        t.get("AI_GENERATED") == Some("true")
            && t.get("DIGITAL_SOURCE_TYPE") == Some(DIGITAL_SOURCE_TYPE)
    })
}

/// `pcm` at `from` Hz as samples at `to` Hz: cubic interpolation. Speech of the engines
/// has nothing above 12 kHz, so the change between 22.05, 24, 44.1, and 48 kHz needs no
/// filter. A rate below 24 kHz (16 kHz for Whisper) gets a low-pass filter first
/// ([`low_pass`]): without it, the sound above half the new rate (the hiss of "s" and
/// "sh") folds down into the sounds of speech.
pub fn resample(pcm: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to || pcm.is_empty() {
        return pcm.to_vec();
    }
    if to < from && to < RATE {
        return low_pass(pcm, from, to);
    }
    let len = (pcm.len() as u64 * u64::from(to) / u64::from(from)) as usize;
    let step = f64::from(from) / f64::from(to);
    let at = |i: isize| pcm[i.clamp(0, pcm.len() as isize - 1) as usize];
    (0..len)
        .map(|n| {
            let x = n as f64 * step;
            let i = x.floor() as isize;
            let t = (x - x.floor()) as f32;
            let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            // Catmull-Rom.
            p1 + 0.5
                * t
                * (p2 - p0
                    + t * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3 + t * (3.0 * (p1 - p2) + p3 - p0)))
        })
        .collect()
}

/// `pcm` at `from` Hz as samples at the lower rate `to` Hz, through a windowed sinc
/// (Blackman) that keeps the sound below 0.45 of `to` and takes out the sound above half
/// of `to`.
fn low_pass(pcm: &[f32], from: u32, to: u32) -> Vec<f32> {
    let ratio = f64::from(to) / f64::from(from);
    // The edge of the filter in cycles for each sample of `pcm`.
    let edge = 0.45 * ratio;
    let half = (16.0 / ratio).ceil() as isize;
    let len = (pcm.len() as u64 * u64::from(to) / u64::from(from)) as usize;
    let tap = |d: f64| {
        let x = 2.0 * edge * d;
        let sinc = if x == 0.0 {
            1.0
        } else {
            (std::f64::consts::PI * x).sin() / (std::f64::consts::PI * x)
        };
        let w = std::f64::consts::PI * d / half as f64;
        sinc * (0.42 + 0.5 * w.cos() + 0.08 * (2.0 * w).cos())
    };
    (0..len)
        .map(|n| {
            let x = n as f64 / ratio;
            let centre = x.floor() as isize;
            let (mut sum, mut weight) = (0.0, 0.0);
            for k in (centre - half + 1).max(0)..=(centre + half).min(pcm.len() as isize - 1) {
                let d = x - k as f64;
                if d.abs() < half as f64 {
                    let h = tap(d);
                    sum += f64::from(pcm[k as usize]) * h;
                    weight += h;
                }
            }
            if weight == 0.0 {
                0.0
            } else {
                (sum / weight) as f32
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "audio_tests.rs"]
mod tests;
