//! The music of year in review: one CC0 track that loops under the story. It fades in when the
//! story plays, stops at its place when the story pauses, keeps playing on the last card, and fades
//! out when the story closes.
//!
//! The track decodes on a thread of its own when the story opens, and the output device
//! opens on that thread. When the story closes, the music fades out, then the thread ends
//! and the device closes. If no device opens (a VM without a sound card), the story is
//! silent.
//!
//! The app embeds the file, so it stays small: MP3 at 64 kbit/s
//! (`crates/ryn-ui/assets/music/README.md`). symphonia of the workspace decodes MP3 with the
//! features that the narration already uses: the app adds no decoder. symphonia takes off
//! the delay and the padding of the encoder from its LAME tag, so the decoded track has the
//! length of the downloaded file, and the loop has no gap at its end. The music plays
//! through `crate::sound::output`, the output device that the cues of the 3D library also
//! use.
//!
//! The decoder of the track is here, not in `ryn_formats::audio`. Reason: `ryn-ui` cannot
//! depend on `ryn-formats` (`crates/ryn-ui/tests/boundary.rs`). The narration of a book is
//! mono and untrusted; the track is stereo and part of the app.

use std::io::Cursor;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use ryn_view::stats::Music;
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

/// The track: `crates/ryn-ui/assets/music/year-in-review.mp3`, CC0 (its `README.md`).
pub const TRACK: &[u8] = include_bytes!("../../assets/music/year-in-review.mp3");
/// The loudest gain of the music: it stays under the cues and the voices.
pub const VOLUME: f32 = 0.5;
/// The fade when the music starts or plays again, in seconds.
const FADE_IN: f32 = 0.6;
/// The fade when the story pauses, in seconds: short, so that no click ends the sound.
const FADE_PAUSE: f32 = 0.25;
/// The fade when the story closes, in seconds.
const FADE_CLOSE: f32 = 1.0;
/// How often the thread of a closed story looks whether the fade has ended.
const CLOSE_POLL: Duration = Duration::from_millis(20);
/// The longest wait for the fade of a closed story: the device closes after it also if
/// the device stopped asking for frames.
const CLOSE_WAIT: Duration = Duration::from_millis(1_500);

/// The decoded track: stereo frames at `rate`.
pub struct Track {
    pub frames: Vec<[f32; 2]>,
    pub rate: u32,
}

/// Decodes the MP3 `bytes` to stereo frames. symphonia takes off the delay and the padding
/// of the encoder that the LAME tag gives, so the loop has no gap.
///
/// The decoder is here, not in `ryn_formats::audio`: `ryn-ui` cannot depend on
/// `ryn-formats` (`tests/boundary.rs`), and the narration of a book is mono and untrusted,
/// while this track is stereo and part of the app.
pub fn decode(bytes: &'static [u8]) -> Result<Track, String> {
    // Not UI text: an error of the music, for developers.
    let error = |e: Error| format!("music: {e}");
    let source = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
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
        // Not UI text: an error of the music, for developers.
        .ok_or("music: no audio track")?;
    let params = track
        .codec_params
        .as_ref()
        .and_then(|p| p.audio())
        // Not UI text: an error of the music, for developers.
        .ok_or("music: no audio track")?
        .clone();
    let id = track.id;
    // Not UI text: an error of the music, for developers.
    let rate = params.sample_rate.ok_or("music: no sample rate")?;
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(&params, &AudioDecoderOptions::default())
        .map_err(error)?;
    let mut frames = Vec::new();
    let mut buffer: Vec<f32> = Vec::new();
    loop {
        let packet = match format.next_packet() {
            Ok(Some(packet)) => packet,
            Ok(None) | Err(Error::ResetRequired | Error::IoError(_)) => break,
            Err(e) => return Err(error(e)),
        };
        if packet.track_id != id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(decoded) => decoded,
            // A packet that does not decode is a moment of silence, not the end.
            Err(Error::DecodeError(_)) => continue,
            Err(e) => return Err(error(e)),
        };
        let channels = decoded.spec().channels().count().max(1);
        decoded.copy_to_vec_interleaved(&mut buffer);
        frames.extend(buffer.chunks_exact(channels).map(|frame| {
            let left = frame[0];
            [left, frame.get(1).copied().unwrap_or(left)]
        }));
    }
    Ok(Track { frames, rate })
}

/// What the device plays: the track, its place, and the gain of the fade.
#[derive(Default)]
pub struct Deck {
    track: Option<Arc<Track>>,
    /// The rate of the device.
    rate: u32,
    /// The place in the track, in frames of the track.
    place: f64,
    gain: f32,
    music: Option<Music>,
    /// The story closed: the music fades out over `FADE_CLOSE` and does not play again.
    closed: bool,
}

impl Deck {
    /// Gives the deck the decoded track and the rate of the device.
    pub fn load(&mut self, track: Arc<Track>, rate: u32) {
        self.track = Some(track);
        self.rate = rate.max(1);
    }

    pub fn set(&mut self, music: Music) {
        self.music = Some(music);
    }

    /// The story closed: the music fades out.
    pub fn close(&mut self) {
        self.closed = true;
    }

    /// The music makes no sound: its gain is 0.
    pub fn silent(&self) -> bool {
        self.gain <= 0.0
    }

    /// The place in the track, in frames of the track.
    #[cfg(test)]
    pub fn place(&self) -> f64 {
        self.place
    }

    /// Fills `out` (frames of `channels` samples): the left and the right in the first two
    /// channels, their mean on a mono device, then silence.
    pub fn fill(&mut self, out: &mut [f32], channels: usize) {
        let channels = channels.max(1);
        out.fill(0.0);
        let Some(track) = self.track.clone().filter(|t| !t.frames.is_empty()) else {
            return;
        };
        let (target, fade) = match self.music {
            _ if self.closed => (0.0, FADE_CLOSE),
            Some(Music::Plays) => (1.0, FADE_IN),
            Some(Music::Paused) | None => (0.0, FADE_PAUSE),
        };
        let step = 1.0 / (fade * self.rate as f32);
        let speed = f64::from(track.rate) / f64::from(self.rate);
        let length = track.frames.len();
        for frame in out.chunks_mut(channels) {
            self.gain = if self.gain < target {
                (self.gain + step).min(target)
            } else {
                (self.gain - step).max(target)
            };
            if self.gain <= 0.0 {
                // Silent: the track keeps its place.
                continue;
            }
            // The place between two frames of the track: a straight line between them.
            let at = self.place as usize % length;
            let next = (at + 1) % length;
            let part = (self.place - self.place.floor()) as f32;
            let [l0, r0] = track.frames[at];
            let [l1, r1] = track.frames[next];
            let gain = self.gain * VOLUME;
            let left = (l0 + (l1 - l0) * part) * gain;
            let right = (r0 + (r1 - r0) * part) * gain;
            if channels == 1 {
                frame[0] = (left + right) / 2.0;
            } else {
                frame[0] = left;
                frame[1] = right;
            }
            self.place += speed;
            if self.place >= length as f64 {
                self.place -= length as f64;
            }
        }
    }
}

/// The music of one story. When the player drops, the music fades out, then the thread of
/// the device ends.
pub struct StoryMusic {
    deck: Arc<Mutex<Deck>>,
    _stop: Sender<()>,
}

impl StoryMusic {
    /// Decodes the track and opens the device on a thread of its own. `None` if the thread
    /// does not start.
    pub fn start() -> Option<StoryMusic> {
        let deck = Arc::new(Mutex::new(Deck::default()));
        let (stop, stopped) = channel::<()>();
        let played = deck.clone();
        std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name("Year in review music".to_owned())
            .spawn(move || {
                let Ok(track) = decode(TRACK) else {
                    return;
                };
                let filled = played.clone();
                let Some((stream, rate)) =
                    crate::sound::output(move |data, channels| filled.lock().fill(data, channels))
                else {
                    return;
                };
                played.lock().load(Arc::new(track), rate);
                // Waits until the player drops, then for the fade of the close.
                let _ = stopped.recv();
                played.lock().close();
                let deadline = Instant::now() + CLOSE_WAIT;
                while !played.lock().silent() && Instant::now() < deadline {
                    std::thread::sleep(CLOSE_POLL);
                }
                drop(stream);
            })
            .ok()?;
        Some(StoryMusic { deck, _stop: stop })
    }

    pub fn set(&self, music: Music) {
        self.deck.lock().set(music);
    }
}

#[cfg(test)]
#[path = "music_tests.rs"]
mod tests;
