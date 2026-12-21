//! The audio of a narration (`docs/reading/listening.md`, "Listening in the reader"): one clip of
//! an audio file of a book, decoded to mono samples. The bytes come from the book, so they are
//! untrusted (`docs/security.md`).
//!
//! - PCM WAVE: the reader of `ryn_parse::wav`.
//! - MP3, and AAC in MP4 (the core media types of EPUB 3): the decoders of the crate
//!   `symphonia` (MPL-2.0), with only its features `mp3`, `aac`, and `isomp4`. It decodes
//!   the same way on macOS and on Linux. A decision of the owner.
//! - Opus in Ogg (a media type of EPUB 3.3) and the other formats do not play: symphonia
//!   0.6.1 has no Opus decoder. [`check`] fails, and such a book reads with a voice.
//!
//! The reader looks at the bytes of the file, not at its media type or its name. It decodes
//! only the clip of a part: it seeks to the start of the clip, drops the frames before it,
//! and stops at its end. It mixes the channels to mono. The encoder delay: symphonia takes
//! off the delay of an MP3 file with a LAME or Xing tag, and `itunes_gapless` takes off
//! the delay of AAC in MP4.
//!
//! The fuzz target `audio_clip` of `fuzz/ryn-formats` decodes a clip from any bytes.
//!
//! An error of the decoder gives an error for the clip, never a panic: [`clip`] catches a
//! panic of the decoder and gives it as an error.

use std::io::Cursor;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use ryn_parse::wav::{MAX_CLIP_SECONDS, Wav};
use symphonia::core::codecs::audio::{AudioCodecParameters, AudioDecoder, AudioDecoderOptions};
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::{MetadataOptions, RawValue};
use symphonia::core::units::{Time, TimeBase};

/// The highest sample rate that plays. A real narration has 22,050 to 48,000 Hz
/// (`docs/security.md`).
pub const MAX_RATE: u32 = 192_000;

/// The most channels that play. A narration is mono or stereo (`docs/security.md`).
pub const MAX_CHANNELS: usize = 8;

/// The packets that do not decode before the clip gives an error. A real file has none
/// (`docs/security.md`).
pub const MAX_BAD_PACKETS: usize = 100;

/// The mono samples (-1 to 1) of a clip, at `rate` frames a second.
#[derive(Debug, Clone, PartialEq)]
pub struct Pcm {
    pub samples: Vec<f32>,
    pub rate: u32,
}

/// The mono samples of the clip from `begin` to `end` milliseconds of the audio file
/// `bytes`, at the rate of the file. `None`: to the end of the file. The clip is cut to
/// the file and to [`MAX_CLIP_SECONDS`]. A file that is not PCM WAVE, MP3, or AAC in MP4,
/// or that does not decode, gives an error.
pub fn clip(bytes: &Arc<[u8]>, begin: u64, end: Option<u64>) -> Result<Pcm, String> {
    if let Ok(wav) = Wav::parse(bytes) {
        return Ok(Pcm {
            samples: wav.clip(begin, end),
            rate: wav.rate(),
        });
    }
    guarded(|| decode(bytes, begin, end))
}

/// `Ok` if the audio file `bytes` plays: PCM WAVE, or a file whose first packet decodes
/// within the limits. The core gives no narration for a book whose first audio file fails
/// this check (`BookNarration::open`), so such a book reads with a voice.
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

/// The result of `f`, or an error if the decoder panics.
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

/// `Ok` if a stream with `rate` and `channels` is within the limits.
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

/// A file that symphonia reads: the reader of its container, and the decoder of its
/// first audio track.
struct Opened {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track: u32,
    rate: u32,
    time_base: Option<TimeBase>,
    /// The frames of encoder delay at the start of the decoded audio that symphonia does
    /// not take off: the priming of AAC in MP4 ([`itunes_gapless`]).
    delay: u64,
    /// The frames of the audio without the delay and the padding, if the file gives them.
    valid: Option<u64>,
    /// The packets that did not decode.
    bad: usize,
    /// The interleaved samples of the last packet.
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
        // symphonia takes off the delay that it knows (for example of the LAME tag of MP3).
        let gapless = match known {
            Some(_) => None,
            None => itunes_gapless(&mut *format, rate),
        };
        let decoder = symphonia::default::get_codecs()
            .make_audio_decoder(&params, &AudioDecoderOptions::default())
            .map_err(error)?;
        Ok(Opened {
            format,
            decoder,
            track: id,
            rate,
            time_base,
            delay: gapless.map_or(0, |g| g.0),
            valid: gapless.map(|g| g.1),
            bad: 0,
            buffer: Vec::new(),
        })
    }

    /// The frame at the time `ms`, at the rate of the file.
    fn frame_at(&self, ms: u64) -> u64 {
        let frame = u128::from(ms) * u128::from(self.rate) / 1_000;
        u64::try_from(frame).unwrap_or(u64::MAX)
    }

    /// Moves to the frame `frame` of the decoded audio and gives the frames to drop before it. If the reader
    /// cannot seek, the file opens again and every frame before `frame` is dropped.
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

    /// `ticks` of the time base of the track, in frames.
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

    /// The mono samples of the next packet of the track. `None` at the end of the file.
    fn next(&mut self) -> Result<Option<Vec<f32>>, String> {
        loop {
            let packet = match self.format.next_packet() {
                Ok(Some(packet)) => packet,
                Ok(None) | Err(Error::ResetRequired) => return Ok(None),
                // The end of a file that is cut.
                Err(Error::IoError(_)) => return Ok(None),
                Err(e) => return Err(error(e)),
            };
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
            let mono = self
                .buffer
                .chunks_exact(channels)
                .map(|frame| {
                    let sum: f32 = frame.iter().map(|&v| finite(v)).sum();
                    (sum / channels as f32).clamp(-1.0, 1.0)
                })
                .collect();
            return Ok(Some(mono));
        }
    }
}

/// `v`, or silence for a value that is not finite.
fn finite(v: f32) -> f32 {
    if v.is_finite() { v } else { 0.0 }
}

/// The encoder delay and the valid frames of AAC in MP4 from the iTunes tag `iTunSMPB`,
/// which symphonia does not apply. The tag holds hexadecimal numbers: a zero, the delay,
/// the padding, and the valid frames. A delay over one second is not a real delay, and the
/// tag is not used.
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

/// The clip of a file that symphonia reads.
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
        samples.extend(mono[dropped..].iter().take(room));
    }
    Ok(Pcm {
        samples,
        rate: opened.rate,
    })
}

#[cfg(test)]
#[path = "audio_tests.rs"]
mod tests;
