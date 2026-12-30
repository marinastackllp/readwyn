//! The AI mark in the Opus tags is the machine-readable mark of the EU AI Act, Article 50.

use opus_pure::{
    Application, MAX_PACKET_BYTES, MAX_PACKET_SAMPLES, OggOpusReader, OggOpusWriter, OpusEncoder,
    OpusHead, OpusTags, Signal, Trim,
};

pub const RATE: u32 = 24_000;

pub const BITRATE: i32 = 32_000;

pub const DIGITAL_SOURCE_TYPE: &str =
    "http://cv.iptc.org/newscodes/digitalsourcetype/trainedAlgorithmicMedia";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    pub voice: String,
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

pub fn silence(rate: u32, seconds: f32) -> Vec<f32> {
    vec![0.0; (rate as f32 * seconds).round() as usize]
}

pub const TARGET_RMS: f32 = 0.1;
pub const PEAK: f32 = 0.95;
const VOICED: f32 = 0.003;
const GAIN: (f32, f32) = (0.25, 8.0);

/// Without this, Giovanni and Jürgen are about 10 dB quieter than the other voices, and Giovanni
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

pub fn tags(bytes: &[u8]) -> Result<OpusTags, AudioError> {
    Ok(OggOpusReader::new(bytes)?.tags().clone())
}

pub fn is_marked(bytes: &[u8]) -> bool {
    tags(bytes).is_ok_and(|t| {
        t.get("AI_GENERATED") == Some("true")
            && t.get("DIGITAL_SOURCE_TYPE") == Some(DIGITAL_SOURCE_TYPE)
    })
}

/// Speech of the engines has nothing above 12 kHz, so only a rate below 24 kHz needs a filter.
/// Without it, the hiss of "s" and "sh" folds down into the sounds of speech.
pub fn resample(pcm: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to || pcm.is_empty() {
        return pcm.to_vec();
    }
    if to < from && to < RATE {
        return low_pass(pcm, from, to);
    }
    let len = (pcm.len() as u64 * u64::from(to) / u64::from(from)) as usize;
    let step = f64::from(from) / f64::from(to);
    let last = pcm.len() - 1;
    (0..len)
        .map(|n| {
            let x = n as f64 * step;
            let i = x as usize;
            let t = (x - i as f64) as f32;
            let (p0, p1) = (pcm[i.saturating_sub(1).min(last)], pcm[i.min(last)]);
            let (p2, p3) = (pcm[(i + 1).min(last)], pcm[(i + 2).min(last)]);
            p1 + 0.5
                * t
                * (p2 - p0
                    + t * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3 + t * (3.0 * (p1 - p2) + p3 - p0)))
        })
        .collect()
}

fn low_pass(pcm: &[f32], from: u32, to: u32) -> Vec<f32> {
    let ratio = f64::from(to) / f64::from(from);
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
