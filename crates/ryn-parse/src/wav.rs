//! Reads the PCM audio of a RIFF WAVE file: the narration of a book with media overlays
//! (`docs/reading/listening.md`, "Listening in the reader"). The bytes come from the book, so they
//! are untrusted (`docs/security.md`).
//!
//! The reader takes integer PCM of 8, 16, 24, or 32 bits and 32-bit float, also in the
//! extensible form, with any number of channels. It mixes the channels to mono. A file
//! with compressed audio (for example MP3 in a WAVE file) gives an error. The fuzz target is
//! `wav_parse` of `fuzz/ryn-formats`.

use crate::bytes::{le_u16, le_u32};

/// The longest clip that [`Wav::clip`] gives, in seconds. A clip of a media overlay is a
/// phrase or a sentence. A clip of a whole chapter plays its first ten minutes, so one clip
/// cannot fill the memory (`docs/security.md`).
pub const MAX_CLIP_SECONDS: u64 = 600;

/// The most chunks that the reader looks at before it finds the format and the data. A
/// real file has two to five (`docs/security.md`).
pub const MAX_CHUNKS: usize = 1_000;

/// The kind of a sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sample {
    /// Integer PCM of this many bytes; 8-bit PCM is unsigned.
    Int(usize),
    Float,
}

/// A parsed WAVE file. It borrows the bytes of the file.
#[derive(Debug, Clone)]
pub struct Wav<'a> {
    rate: u32,
    channels: usize,
    sample: Sample,
    /// The frames of the data chunk, cut to whole frames and to the end of the file.
    data: &'a [u8],
}

impl<'a> Wav<'a> {
    /// Parses the header and finds the data. A file that is not PCM WAVE gives an error.
    pub fn parse(bytes: &'a [u8]) -> Result<Wav<'a>, String> {
        if bytes.get(0..4) != Some(b"RIFF") || bytes.get(8..12) != Some(b"WAVE") {
            return Err("not a WAVE file".to_owned());
        }
        let mut at = 12usize;
        let mut format: Option<(u32, usize, Sample)> = None;
        for _ in 0..MAX_CHUNKS {
            let (Some(id), Some(size)) = (bytes.get(at..at + 4), le_u32(bytes, at + 4)) else {
                return Err("the WAVE file has no data".to_owned());
            };
            let body = at.saturating_add(8);
            let end = body.saturating_add(size as usize).min(bytes.len());
            match id {
                b"fmt " => format = Some(Self::format(&bytes[body..end])?),
                b"data" => {
                    let (rate, channels, sample) =
                        format.ok_or("the WAVE file has its data before its format")?;
                    let frame = channels * sample.bytes();
                    let data = &bytes[body..end];
                    let whole = data.len() - data.len() % frame;
                    return Ok(Wav {
                        rate,
                        channels,
                        sample,
                        data: &data[..whole],
                    });
                }
                _ => {}
            }
            // A chunk of odd size has a pad byte.
            at = end.saturating_add(size as usize % 2);
        }
        Err("the WAVE file has too many chunks".to_owned())
    }

    /// The rate, the channels, and the sample kind of a `fmt ` chunk.
    fn format(fmt: &[u8]) -> Result<(u32, usize, Sample), String> {
        let bad = || "the WAVE format is not readable".to_owned();
        let mut tag = le_u16(fmt, 0).ok_or_else(bad)?;
        let channels = le_u16(fmt, 2).ok_or_else(bad)? as usize;
        let rate = le_u32(fmt, 4).ok_or_else(bad)?;
        let bits = le_u16(fmt, 14).ok_or_else(bad)?;
        if tag == 0xFFFE {
            // WAVE_FORMAT_EXTENSIBLE: the format is the first two bytes of the sub-format.
            tag = le_u16(fmt, 24).ok_or_else(bad)?;
        }
        if channels == 0 || rate == 0 {
            return Err(bad());
        }
        let sample = match (tag, bits) {
            (1, 8 | 16 | 24 | 32) => Sample::Int(bits as usize / 8),
            (3, 32) => Sample::Float,
            (1 | 3, _) => return Err(bad()),
            _ => return Err("the WAVE file holds compressed audio".to_owned()),
        };
        Ok((rate, channels, sample))
    }

    /// The frames (samples of each channel) a second.
    pub fn rate(&self) -> u32 {
        self.rate
    }

    /// The frames of the file.
    pub fn frames(&self) -> usize {
        self.data.len() / (self.channels * self.sample.bytes())
    }

    /// The frame at the time `ms`, in milliseconds.
    fn frame_at(&self, ms: u64) -> usize {
        let frame = u128::from(ms) * u128::from(self.rate) / 1_000;
        usize::try_from(frame)
            .unwrap_or(usize::MAX)
            .min(self.frames())
    }

    /// The mono samples (-1 to 1) of the clip from `begin` to `end` milliseconds, at
    /// [`Wav::rate`]. `None`: to the end of the file. The clip is cut to the file and to
    /// [`MAX_CLIP_SECONDS`].
    pub fn clip(&self, begin: u64, end: Option<u64>) -> Vec<f32> {
        let first = self.frame_at(begin);
        let longest = begin.saturating_add(MAX_CLIP_SECONDS * 1_000);
        let last = self.frame_at(end.unwrap_or(u64::MAX).min(longest));
        let size = self.sample.bytes();
        let frame = self.channels * size;
        (first..last.max(first))
            .map(|f| {
                let start = f * frame;
                let sum: f32 = self.data[start..start + frame]
                    .chunks_exact(size)
                    .map(|s| self.sample.value(s))
                    .sum();
                sum / self.channels as f32
            })
            .collect()
    }
}

impl Sample {
    fn bytes(self) -> usize {
        match self {
            Sample::Int(n) => n,
            Sample::Float => 4,
        }
    }

    /// The value of one sample of `bytes.len()` bytes, -1 to 1.
    fn value(self, bytes: &[u8]) -> f32 {
        match (self, bytes) {
            (Sample::Int(1), [b]) => (f32::from(*b) - 128.0) / 128.0,
            (Sample::Int(2), [a, b]) => f32::from(i16::from_le_bytes([*a, *b])) / 32_768.0,
            (Sample::Int(3), [a, b, c]) => {
                // The three bytes in the top of an i32 keep the sign.
                i32::from_le_bytes([0, *a, *b, *c]) as f32 / 2_147_483_648.0
            }
            (Sample::Int(4), [a, b, c, d]) => {
                i32::from_le_bytes([*a, *b, *c, *d]) as f32 / 2_147_483_648.0
            }
            (Sample::Float, [a, b, c, d]) => {
                let v = f32::from_le_bytes([*a, *b, *c, *d]);
                if v.is_finite() {
                    v.clamp(-1.0, 1.0)
                } else {
                    0.0
                }
            }
            _ => 0.0,
        }
    }
}

#[cfg(test)]
#[path = "wav_tests.rs"]
mod tests;
