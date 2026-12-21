//! The sound output: a queue of clips that plays in order.
//!
//! [`system`] opens the default output device of this computer (CoreAudio on macOS, ALSA
//! on Linux). If no device opens, for example in a VM without a sound card, a clock
//! plays the queue in silence at the speed of real time, so the listening still moves
//! through the book.

use ryn_text::text;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use parking_lot::Mutex;

/// The clip that plays, and how far it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Playing {
    pub id: u64,
    /// The samples of the clip that played.
    pub played: usize,
    /// The samples of the clip.
    pub len: usize,
}

pub trait Output: Send + Sync {
    /// The sample rate of the clips that [`Output::push`] takes.
    fn rate(&self) -> u32;
    /// Adds a clip (mono samples at [`Output::rate`]) to the end of the queue.
    fn push(&self, id: u64, samples: Vec<f32>);
    /// Empties the queue: the clip that plays stops at once.
    fn clear(&self);
    fn set_paused(&self, paused: bool);
    /// The clip that plays. `None` if the queue is empty.
    fn playing(&self) -> Option<Playing>;
    /// The ids of the clips in the queue, the one that plays first.
    fn queued(&self) -> Vec<u64>;
}

#[derive(Default)]
struct Queue {
    clips: VecDeque<(u64, Vec<f32>, usize)>,
    paused: bool,
}

impl Queue {
    /// Fills `out` (frames of `channels` samples) from the queue, and silence after it.
    fn fill(&mut self, out: &mut [f32], channels: usize) {
        let channels = channels.max(1);
        for frame in out.chunks_mut(channels) {
            let mut value = 0.0;
            if !self.paused {
                while let Some((_, clip, pos)) = self.clips.front_mut() {
                    if let Some(&v) = clip.get(*pos) {
                        value = v;
                        *pos += 1;
                        break;
                    }
                    self.clips.pop_front();
                }
            }
            frame.fill(value);
        }
    }

    /// Moves the queue on by `n` samples without sound.
    fn advance(&mut self, mut n: usize) {
        if self.paused {
            return;
        }
        while n > 0 {
            let Some((_, clip, pos)) = self.clips.front_mut() else {
                return;
            };
            let step = n.min(clip.len() - *pos);
            *pos += step;
            n -= step;
            if *pos >= clip.len() {
                self.clips.pop_front();
            }
        }
    }

    fn playing(&self) -> Option<Playing> {
        self.clips.front().map(|(id, clip, pos)| Playing {
            id: *id,
            played: *pos,
            len: clip.len(),
        })
    }
}

/// The part of every output that holds the queue.
#[derive(Default, Clone)]
struct Shared(Arc<Mutex<Queue>>);

impl Shared {
    fn push(&self, id: u64, samples: Vec<f32>) {
        if !samples.is_empty() {
            self.0.lock().clips.push_back((id, samples, 0));
        }
    }
    fn clear(&self) {
        self.0.lock().clips.clear();
    }
    fn set_paused(&self, paused: bool) {
        self.0.lock().paused = paused;
    }
    fn playing(&self) -> Option<Playing> {
        self.0.lock().playing()
    }
    fn queued(&self) -> Vec<u64> {
        self.0.lock().clips.iter().map(|c| c.0).collect()
    }
}

macro_rules! forward_queue {
    () => {
        fn push(&self, id: u64, samples: Vec<f32>) {
            self.queue.push(id, samples)
        }
        fn clear(&self) {
            self.queue.clear()
        }
        fn set_paused(&self, paused: bool) {
            self.queue.set_paused(paused)
        }
        fn playing(&self) -> Option<Playing> {
            self.queue.playing()
        }
        fn queued(&self) -> Vec<u64> {
            self.queue.queued()
        }
    };
}

/// An output for tests: it plays only when the test moves it on.
#[derive(Default)]
pub struct Manual {
    queue: Shared,
    rate: u32,
}

impl Manual {
    pub fn new(rate: u32) -> Manual {
        Manual {
            queue: Shared::default(),
            rate,
        }
    }

    /// Plays `n` samples.
    pub fn advance(&self, n: usize) {
        self.queue.0.lock().advance(n);
    }
}

impl Output for Manual {
    fn rate(&self) -> u32 {
        self.rate
    }
    forward_queue!();
}

/// An output without a device: it plays the queue in silence at the speed of real time.
pub struct Clock {
    queue: Shared,
    stop: Arc<AtomicBool>,
}

const CLOCK_RATE: u32 = 24_000;

impl Clock {
    pub fn new() -> Clock {
        let queue = Shared::default();
        let stop = Arc::new(AtomicBool::new(false));
        let (q, s) = (queue.clone(), stop.clone());
        let _ = std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name("listen clock".to_owned())
            .spawn(move || {
                let mut last = Instant::now();
                while !s.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(20));
                    let now = Instant::now();
                    let n = (now - last).as_secs_f64() * f64::from(CLOCK_RATE);
                    last = now;
                    q.0.lock().advance(n as usize);
                }
            });
        Clock { queue, stop }
    }
}

impl Default for Clock {
    fn default() -> Self {
        Clock::new()
    }
}

impl Drop for Clock {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Output for Clock {
    fn rate(&self) -> u32 {
        CLOCK_RATE
    }
    forward_queue!();
}

/// The default output device of this computer.
pub struct Device {
    queue: Shared,
    rate: u32,
    stop: Arc<AtomicBool>,
}

impl Device {
    /// Opens the default output device. The stream lives on a thread of its own, because
    /// a stream of `cpal` cannot move between threads on every system.
    pub fn open() -> Result<Device, String> {
        use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
        let queue = Shared::default();
        let stop = Arc::new(AtomicBool::new(false));
        let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<u32, String>>();
        let (q, s) = (queue.clone(), stop.clone());
        std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name("listen output".to_owned())
            .spawn(move || {
                let open = || -> Result<(cpal::Stream, u32), String> {
                    let host = cpal::default_host();
                    let device = host
                        .default_output_device()
                        .ok_or_else(|| text!("tts-no-output").to_owned())?;
                    let supported = device.default_output_config().map_err(|e| e.to_string())?;
                    let rate = supported.sample_rate();
                    let config: cpal::StreamConfig = supported.into();
                    let channels = config.channels as usize;
                    let stream = device
                        .build_output_stream(
                            config,
                            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                                q.0.lock().fill(data, channels);
                            },
                            |_err| {},
                            None,
                        )
                        .map_err(|e| e.to_string())?;
                    stream.play().map_err(|e| e.to_string())?;
                    Ok((stream, rate))
                };
                match open() {
                    Ok((stream, rate)) => {
                        let _ = ready_tx.send(Ok(rate));
                        while !s.load(Ordering::Relaxed) {
                            std::thread::park_timeout(Duration::from_millis(250));
                        }
                        drop(stream);
                    }
                    Err(e) => {
                        let _ = ready_tx.send(Err(e));
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        let rate = ready_rx
            .recv_timeout(Duration::from_secs(5))
            .map_err(|_| text!("tts-output-not-answering").to_owned())??;
        Ok(Device { queue, rate, stop })
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Output for Device {
    fn rate(&self) -> u32 {
        self.rate
    }
    forward_queue!();
}

/// The output of this computer: the default device, else a [`Clock`].
pub fn system() -> Arc<dyn Output> {
    match Device::open() {
        Ok(device) => Arc::new(device),
        Err(_) => Arc::new(Clock::new()),
    }
}

#[cfg(test)]
#[path = "output_tests.rs"]
mod tests;
