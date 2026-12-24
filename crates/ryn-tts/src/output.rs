use ryn_text::text;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use parking_lot::Mutex;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Playing {
    pub id: u64,
    /// `played` and `len` are in samples.
    pub played: usize,
    pub len: usize,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum OutputState {
    #[default]
    Works,
    /// It still plays its clips, so listening goes on. A new start opens another output.
    Outdated,
    Lost,
}

pub trait Output: Send + Sync {
    fn rate(&self) -> u32;
    fn push(&self, id: u64, samples: Vec<f32>);
    fn clear(&self);
    fn set_paused(&self, paused: bool);
    fn playing(&self) -> Option<Playing>;
    fn queued(&self) -> Vec<u64>;
    fn state(&self) -> OutputState {
        OutputState::Works
    }
}

#[derive(Default)]
struct Queue {
    clips: VecDeque<(u64, Vec<f32>, usize)>,
    paused: bool,
}

impl Queue {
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

#[derive(Default)]
pub struct Manual {
    queue: Shared,
    rate: u32,
    state: Mutex<OutputState>,
}

impl Manual {
    pub fn new(rate: u32) -> Manual {
        Manual {
            queue: Shared::default(),
            rate,
            state: Mutex::default(),
        }
    }

    pub fn set_state(&self, state: OutputState) {
        *self.state.lock() = state;
    }

    pub fn advance(&self, n: usize) {
        self.queue.0.lock().advance(n);
    }
}

impl Output for Manual {
    fn rate(&self) -> u32 {
        self.rate
    }
    fn state(&self) -> OutputState {
        *self.state.lock()
    }
    forward_queue!();
}

pub struct Clock {
    queue: Shared,
    stop: Arc<AtomicBool>,
    state: OutputState,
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
        Clock {
            queue,
            stop,
            state: OutputState::Works,
        }
    }

    fn in_place_of_a_device() -> Clock {
        let mut clock = Clock::new();
        clock.state = OutputState::Outdated;
        clock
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
    fn state(&self) -> OutputState {
        self.state
    }
    forward_queue!();
}

pub struct Device {
    queue: Shared,
    rate: u32,
    stop: Arc<AtomicBool>,
    state: Arc<Mutex<OutputState>>,
}

impl Device {
    /// The stream has its own thread: a `cpal` stream cannot move between threads on every system.
    pub fn open() -> Result<Device, String> {
        use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
        let queue = Shared::default();
        let stop = Arc::new(AtomicBool::new(false));
        let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<u32, String>>();
        let (q, s) = (queue.clone(), stop.clone());
        let state = Arc::new(Mutex::new(OutputState::Works));
        let (now, seen) = (state.clone(), state.clone());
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
                            move |error| {
                                let mut now = now.lock();
                                *now = (*now).max(state_after(error.kind()));
                            },
                            None,
                        )
                        .map_err(|e| e.to_string())?;
                    stream.play().map_err(|e| e.to_string())?;
                    Ok((stream, rate))
                };
                match open() {
                    Ok((stream, rate)) => {
                        let _ = ready_tx.send(Ok(rate));
                        while !s.load(Ordering::Relaxed) && *seen.lock() != OutputState::Lost {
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
            .map_err(|_| {
                stop.store(true, Ordering::Relaxed);
                text!("tts-output-not-answering").to_owned()
            })??;
        Ok(Device {
            queue,
            rate,
            stop,
            state,
        })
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
    fn state(&self) -> OutputState {
        *self.state.lock()
    }
    forward_queue!();
}

fn state_after(error: cpal::ErrorKind) -> OutputState {
    use cpal::ErrorKind;
    match error {
        ErrorKind::DeviceBusy
        | ErrorKind::DeviceChanged
        | ErrorKind::RealtimeDenied
        | ErrorKind::Xrun => OutputState::Works,
        // Also after a change of the default device of Windows: the stream plays on the old device.
        ErrorKind::StreamInvalidated => OutputState::Outdated,
        _ => OutputState::Lost,
    }
}

fn device_or_clock(opened: Result<Device, String>) -> Arc<dyn Output> {
    match opened {
        Ok(device) => Arc::new(device),
        Err(_) => Arc::new(Clock::in_place_of_a_device()),
    }
}

fn system() -> Arc<dyn Output> {
    device_or_clock(Device::open())
}

type Opener = Box<dyn Fn() -> Arc<dyn Output> + Send + Sync>;

pub struct KeptOutput {
    open: Opener,
    kept: Mutex<Option<Arc<dyn Output>>>,
}

impl Default for KeptOutput {
    fn default() -> Self {
        KeptOutput::opened_with(system)
    }
}

impl KeptOutput {
    pub fn opened_with(open: impl Fn() -> Arc<dyn Output> + Send + Sync + 'static) -> KeptOutput {
        KeptOutput {
            open: Box::new(open),
            kept: Mutex::new(None),
        }
    }

    pub fn set(&self, output: Arc<dyn Output>) {
        *self.kept.lock() = Some(output);
    }

    pub fn opened(&self) -> Option<Arc<dyn Output>> {
        self.kept.lock().clone()
    }

    pub fn get(&self) -> Arc<dyn Output> {
        let working = |kept: &Option<Arc<dyn Output>>| {
            kept.clone().filter(|o| o.state() == OutputState::Works)
        };
        if let Some(output) = working(&self.kept.lock()) {
            return output;
        }
        // An audio system that does not answer holds the open for seconds: open outside the lock.
        let new = (self.open)();
        let mut kept = self.kept.lock();
        working(&kept).unwrap_or_else(|| kept.insert(new).clone())
    }
}

#[cfg(test)]
#[path = "output_tests.rs"]
mod tests;
