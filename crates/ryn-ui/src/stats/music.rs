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

/// CC0 (`crates/ryn-ui/assets/music/README.md`).
pub const TRACK: &[u8] = include_bytes!("../../assets/music/year-in-review.mp3");
pub const VOLUME: f32 = 0.5;
/// In seconds.
const FADE_IN: f32 = 0.6;
/// In seconds: short, so that no click ends the sound.
const FADE_PAUSE: f32 = 0.25;
/// In seconds.
const FADE_CLOSE: f32 = 1.0;
const CLOSE_POLL: Duration = Duration::from_millis(20);
/// The device closes after it also if the device stopped asking for frames.
const CLOSE_WAIT: Duration = Duration::from_millis(1_500);

pub struct Track {
    pub frames: Vec<[f32; 2]>,
    pub rate: u32,
}

/// The decoder is here because `ryn-ui` cannot depend on `ryn-formats` (`tests/checks/boundary.rs`).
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
            Err(Error::DecodeError(_)) => continue,
            Err(e) => return Err(error(e)),
        };
        let channels = decoded.spec().channels().count().max(1);
        decoded.copy_to_vec_interleaved(&mut buffer);
        if channels == 2 {
            frames.extend_from_slice(buffer.as_chunks::<2>().0);
        } else {
            frames.extend(buffer.chunks_exact(channels).map(|frame| {
                let left = frame[0];
                [left, frame.get(1).copied().unwrap_or(left)]
            }));
        }
    }
    Ok(Track { frames, rate })
}

#[derive(Default)]
pub struct Deck {
    track: Option<Arc<Track>>,
    rate: u32,
    /// In frames of the track.
    place: f64,
    gain: f32,
    music: Option<Music>,
    closed: bool,
}

impl Deck {
    pub fn load(&mut self, track: Arc<Track>, rate: u32) {
        self.track = Some(track);
        self.rate = rate.max(1);
    }

    pub fn set(&mut self, music: Music) {
        self.music = Some(music);
    }

    pub fn close(&mut self) {
        self.closed = true;
    }

    pub fn silent(&self) -> bool {
        self.gain <= 0.0
    }

    #[cfg(test)]
    pub fn place(&self) -> f64 {
        self.place
    }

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
                continue;
            }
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

pub struct StoryMusic {
    deck: Arc<Mutex<Deck>>,
    _stop: Sender<()>,
}

impl StoryMusic {
    pub fn start() -> Option<StoryMusic> {
        let deck = Arc::new(Mutex::new(Deck::default()));
        let (stop, stopped) = channel::<()>();
        let played = deck.clone();
        std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name("Year in review music".to_owned())
            .spawn(move || {
                let filled = played.clone();
                // Before the decoder, which takes most of the time: a computer without a sound
                // output plays nothing. The deck is silent until its track loads.
                let Some((stream, rate)) =
                    crate::sound::output(move |data, channels| filled.lock().fill(data, channels))
                else {
                    return;
                };
                let Ok(track) = decode(TRACK) else {
                    return;
                };
                played.lock().load(Arc::new(track), rate);
                // Waits until the player drops.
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
