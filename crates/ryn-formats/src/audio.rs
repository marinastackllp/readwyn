//! symphonia 0.6.1 has no Opus decoder, so a book with Opus reads with a voice.
//! symphonia marks the encoder delay of an MP3 file with a LAME or Xing tag in its packets, but not
//! that of AAC in MP4 (`itunes_gapless`).

use std::io::Cursor;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use ryn_parse::bytes::be_u32;
use ryn_parse::wav::{MAX_CLIP_SECONDS, Wav};
use symphonia::core::codecs::audio::{AudioCodecParameters, AudioDecoder, AudioDecoderOptions};
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::well_known::FORMAT_ID_ISOMP4;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::{MetadataOptions, RawValue};
use symphonia::core::units::{Duration, Time, TimeBase};

/// The highest sample rate that plays. A real narration has 22,050 to 48,000 Hz.
pub const MAX_RATE: u32 = 192_000;

/// The most channels that play. A narration is mono or stereo.
pub const MAX_CHANNELS: usize = 8;

/// The most packets of a clip that do not decode. A real file has none.
pub const MAX_BAD_PACKETS: usize = 100;

/// The most packets of a clip that are of another track or have no data. A clip of
/// [`MAX_CLIP_SECONDS`] beside a video of 60 frames each second has 36,000.
const MAX_SILENT_PACKETS: usize = if cfg!(test) { 2_000 } else { 200_000 };

#[derive(Debug, Clone, PartialEq)]
pub struct Pcm {
    pub samples: Vec<f32>,
    pub rate: u32,
}

/// `begin` and `end` are in milliseconds.
pub fn clip(bytes: &Arc<[u8]>, begin: u64, end: Option<u64>) -> Result<Pcm, String> {
    if let Ok(wav) = Wav::parse(bytes) {
        return Ok(Pcm {
            samples: wav.clip(begin, end),
            rate: wav.rate(),
        });
    }
    guarded(|| decode(bytes, begin, end))
}

pub fn check(bytes: &Arc<[u8]>) -> Result<(), String> {
    if Wav::parse(bytes).is_ok() {
        return Ok(());
    }
    guarded(|| {
        let mut opened = Opened::open(bytes)?;
        match opened.next()? {
            Some(_) => Ok(()),
            None => Err(no_audio()),
        }
    })
}

fn guarded<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    // Not UI text: an error of the audio, for developers.
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| Err("the audio decoder failed".into()))
}

fn no_audio() -> String {
    // Not UI text: an error of the audio, for developers.
    "the file has no audio that plays".to_owned()
}

fn error(e: Error) -> String {
    // Not UI text: an error of the audio, for developers.
    format!("audio: {e}")
}

fn limits(rate: u32, channels: usize) -> Result<(), String> {
    if rate == 0 || rate > MAX_RATE {
        // Not UI text: an error of the audio, for developers.
        return Err(format!(
            "audio: the sample rate {rate} is out of the limits"
        ));
    }
    if channels == 0 || channels > MAX_CHANNELS {
        // Not UI text: an error of the audio, for developers.
        return Err(format!("audio: {channels} channels are out of the limits"));
    }
    Ok(())
}

/// symphonia loops over each sample of a `trun` box, also if the box gives no field for each sample,
/// so that a few bytes can declare 2^32 samples. A real sample has data.
fn runs_fit(bytes: &[u8]) -> bool {
    const FIELDS_OF_EACH_SAMPLE: u32 = 0xF00;
    let mut declared = 0;
    for at in (4..bytes.len()).filter(|&at| bytes[at] == b't' && bytes[at..].starts_with(b"trun")) {
        // 0 is a box to the end of the file, and 1 a box with a size of 64 bits after its name.
        // Another size shows that the four letters are a chance of the audio data.
        let fields = match be_u32(bytes, at - 4) {
            Some(1) => at + 12,
            Some(size) if size == 0 || (8..=bytes.len()).contains(&(size as usize)) => at + 4,
            _ => continue,
        };
        if let (Some(flags), Some(count)) = (be_u32(bytes, fields), be_u32(bytes, fields + 4))
            && flags & FIELDS_OF_EACH_SAMPLE == 0
        {
            declared += u64::from(count);
        }
    }
    declared <= bytes.len() as u64
}

struct Opened {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track: u32,
    rate: u32,
    time_base: Option<TimeBase>,
    /// In frames. Only the delay that symphonia does not mark.
    delay: u64,
    valid: Option<u64>,
    /// In frames. `None` if the end that symphonia trims to is not the end of the audio: an estimate,
    /// or the end of the first of joined files.
    padding: Option<usize>,
    /// The audio after that end: only padding, if it is no longer than `padding`.
    after_end: Vec<f32>,
    bad: usize,
    silent: usize,
    buffer: Vec<f32>,
}

impl Opened {
    fn open(bytes: &Arc<[u8]>) -> Result<Opened, String> {
        let source =
            MediaSourceStream::new(Box::new(Cursor::new(bytes.clone())), Default::default());
        let mut format = symphonia::default::get_probe()
            .probe(
                &Hint::new(),
                source,
                FormatOptions::default(),
                MetadataOptions::default(),
            )
            .map_err(error)?;
        if format.format_info().format == FORMAT_ID_ISOMP4 && !runs_fit(bytes) {
            // Not UI text: an error of the audio, for developers.
            return Err("audio: the file declares more samples than it has bytes".to_owned());
        }
        let track = format
            .default_track(TrackType::Audio)
            .ok_or_else(no_audio)?;
        let params: AudioCodecParameters = track
            .codec_params
            .as_ref()
            .and_then(|p| p.audio())
            .ok_or_else(no_audio)?
            .clone();
        let rate = params.sample_rate.unwrap_or(0);
        let channels = params.channels.as_ref().map_or(0, |c| c.count());
        limits(rate, channels)?;
        let (id, time_base, known) = (track.id, track.time_base, track.delay);
        let padding = track.padding.map(|frames| frames as usize);
        let gapless = match known {
            Some(_) => None,
            None => itunes_gapless(&mut *format, rate),
        };
        let decoder = symphonia::default::get_codecs()
            .make_audio_decoder(&params, &AudioDecoderOptions::default().gapless(false))
            .map_err(error)?;
        Ok(Opened {
            format,
            decoder,
            track: id,
            rate,
            time_base,
            delay: gapless.map_or(0, |g| g.0),
            valid: gapless.map(|g| g.1),
            padding,
            after_end: Vec::new(),
            bad: 0,
            silent: 0,
            buffer: Vec::new(),
        })
    }

    fn frame_at(&self, ms: u64) -> u64 {
        let frame = u128::from(ms) * u128::from(self.rate) / 1_000;
        u64::try_from(frame).unwrap_or(u64::MAX)
    }

    /// Returns the frames to drop before `frame`.
    fn seek(&mut self, bytes: &Arc<[u8]>, frame: u64) -> Result<u64, String> {
        if frame == 0 {
            return Ok(0);
        }
        let nanos = u128::from(frame) * 1_000_000_000 / u128::from(self.rate);
        let to = SeekTo::Time {
            time: Time::from_nanos_u64(u64::try_from(nanos).unwrap_or(u64::MAX)),
            track_id: Some(self.track),
        };
        match self.format.seek(SeekMode::Accurate, to) {
            Ok(seeked) => {
                self.decoder.reset();
                let ticks = seeked
                    .required_ts
                    .get()
                    .saturating_sub(seeked.actual_ts.get())
                    .max(0) as u64;
                Ok(self.ticks_to_frames(ticks))
            }
            Err(_) => {
                *self = Opened::open(bytes)?;
                Ok(frame)
            }
        }
    }

    fn ticks_to_frames(&self, ticks: u64) -> u64 {
        match self.time_base {
            Some(base) => {
                let frames =
                    u128::from(ticks) * u128::from(base.numer.get()) * u128::from(self.rate)
                        / u128::from(base.denom.get());
                u64::try_from(frames).unwrap_or(u64::MAX)
            }
            None => ticks,
        }
    }

    fn frames(&self, duration: Duration) -> usize {
        usize::try_from(self.ticks_to_frames(duration.get())).unwrap_or(usize::MAX)
    }

    fn next(&mut self) -> Result<Option<Vec<f32>>, String> {
        loop {
            let packet = match self.format.next_packet() {
                Ok(Some(packet)) => packet,
                Ok(None) | Err(Error::ResetRequired) => return Ok(None),
                Err(Error::IoError(_)) => return Ok(None),
                Err(e) => return Err(error(e)),
            };
            if packet.track_id != self.track || packet.data.is_empty() {
                self.silent += 1;
                if self.silent > MAX_SILENT_PACKETS {
                    // Not UI text: an error of the audio, for developers.
                    return Err("audio: too many packets hold no audio".to_owned());
                }
            }
            if packet.track_id != self.track {
                continue;
            }
            let decoded = match self.decoder.decode(&packet) {
                Ok(decoded) => decoded,
                Err(Error::DecodeError(_) | Error::IoError(_)) => {
                    self.bad += 1;
                    if self.bad > MAX_BAD_PACKETS {
                        // Not UI text: an error of the audio, for developers.
                        return Err("audio: too many packets do not decode".to_owned());
                    }
                    continue;
                }
                Err(e) => return Err(error(e)),
            };
            let spec = decoded.spec();
            let channels = spec.channels().count();
            if spec.rate() != self.rate {
                // Not UI text: an error of the audio, for developers.
                return Err("audio: the sample rate changes".to_owned());
            }
            limits(spec.rate(), channels)?;
            decoded.copy_to_vec_interleaved(&mut self.buffer);
            let mut mono: Vec<f32> = self
                .buffer
                .chunks_exact(channels)
                .map(|frame| {
                    let sum: f32 = frame.iter().map(|&v| finite(v)).sum();
                    (sum / channels as f32).clamp(-1.0, 1.0)
                })
                .collect();
            let start = self.frames(packet.trim_start).min(mono.len());
            mono.drain(..start);
            if let Some(padding) = self.padding {
                let kept = mono.len().saturating_sub(self.frames(packet.trim_end));
                self.after_end.extend(mono.drain(kept..));
                if self.after_end.len() > padding {
                    self.padding = None;
                    mono.append(&mut self.after_end);
                }
            }
            return Ok(Some(mono));
        }
    }
}

fn finite(v: f32) -> f32 {
    if v.is_finite() { v } else { 0.0 }
}

/// `iTunSMPB` holds hexadecimal numbers: a zero, the delay, the padding, and the valid frames. A
/// delay over one second is not real.
fn itunes_gapless(format: &mut dyn FormatReader, rate: u32) -> Option<(u64, u64)> {
    let mut metadata = format.metadata();
    let revision = metadata.skip_to_latest()?;
    let value = revision.media.tags.iter().find_map(|tag| {
        match (&tag.raw.value, tag.raw.key.ends_with("iTunSMPB")) {
            (RawValue::String(value), true) => Some(value.clone()),
            _ => None,
        }
    })?;
    let fields: Vec<u64> = value
        .split_whitespace()
        .map(|field| u64::from_str_radix(field, 16).ok())
        .collect::<Option<_>>()?;
    let (delay, valid) = (*fields.get(1)?, *fields.get(3)?);
    (delay <= u64::from(rate)).then_some((delay, valid))
}

fn decode(bytes: &Arc<[u8]>, begin: u64, end: Option<u64>) -> Result<Pcm, String> {
    let mut opened = Opened::open(bytes)?;
    let first = opened.frame_at(begin);
    let longest = begin.saturating_add(MAX_CLIP_SECONDS * 1_000);
    let mut last = opened.frame_at(end.unwrap_or(u64::MAX).min(longest));
    if let Some(valid) = opened.valid {
        last = last.min(valid);
    }
    let want = usize::try_from(last.saturating_sub(first)).unwrap_or(usize::MAX);
    let delay = opened.delay;
    let mut skip = opened.seek(bytes, first.saturating_add(delay))?;
    let mut samples: Vec<f32> = Vec::new();
    while samples.len() < want {
        let Some(mono) = opened.next()? else {
            break;
        };
        let dropped = usize::try_from(skip).unwrap_or(usize::MAX).min(mono.len());
        skip -= dropped as u64;
        let room = want - samples.len();
        let kept = &mono[dropped..];
        samples.extend_from_slice(&kept[..room.min(kept.len())]);
    }
    Ok(Pcm {
        samples,
        rate: opened.rate,
    })
}

#[cfg(test)]
#[path = "audio_tests.rs"]
mod tests;
