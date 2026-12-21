//! The sound cues of the 3D library (`docs/library/3d.md`, "Sound cues"): a short sound at
//! the edge of a shelf, at the end of a run or a room, and at a door to the next place.
//! The sound comes from the side of the thing (`ryn_library3d::layout::pan`).
//!
//! The cues are made here from sine waves: no sound files. The output device opens on a
//! thread of its own at the first cue, and closes 2 s after the last one, so that no
//! stream runs while no cue plays. If no device opens (a VM without a sound card), the
//! cues are silent.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

use parking_lot::Mutex;

/// The loudest sample of a cue.
pub const VOLUME: f32 = 0.22;
/// The device closes this long after the last cue.
const IDLE: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    /// A soft high tick: the edge of a shelf, and the top and the bottom shelf.
    Edge,
    /// A low knock in two steps down: the end of a run or a room; nothing further.
    End,
    /// Two rising notes: a door to the next place.
    Door,
}

/// A note of `hz` for `seconds`, with a fast start and an exponential decay.
fn note(rate: u32, hz: f32, seconds: f32, decay: f32, out: &mut Vec<f32>) {
    let n = (seconds * rate as f32) as usize;
    let attack = (0.004 * rate as f32).max(1.0);
    for i in 0..n {
        let t = i as f32 / rate as f32;
        let rise = (i as f32 / attack).min(1.0);
        // The end fades to 0 over the last 10 %, so that no click ends the note.
        let fall = ((n - i) as f32 / (n as f32 * 0.1)).min(1.0);
        let envelope = rise * fall * (-t * decay).exp();
        out.push(VOLUME * envelope * (std::f32::consts::TAU * hz * t).sin());
    }
}

/// The mono samples of a cue at `rate`.
pub fn samples(cue: Cue, rate: u32) -> Vec<f32> {
    let mut out = Vec::new();
    match cue {
        Cue::Edge => note(rate, 1_400.0, 0.04, 60.0, &mut out),
        Cue::End => {
            note(rate, 330.0, 0.07, 18.0, &mut out);
            note(rate, 220.0, 0.11, 14.0, &mut out);
        }
        Cue::Door => {
            note(rate, 523.0, 0.13, 8.0, &mut out);
            note(rate, 784.0, 0.22, 7.0, &mut out);
        }
    }
    out
}

/// The gains of the left and the right side for `pan` (-1 left, 1 right): equal power.
pub fn gains(pan: f64) -> (f32, f32) {
    let angle = (pan.clamp(-1.0, 1.0) + 1.0) * std::f64::consts::FRAC_PI_4;
    let (l, r) = (angle.cos() as f32, angle.sin() as f32);
    (
        if l.abs() < 1e-7 { 0.0 } else { l },
        if r.abs() < 1e-7 { 0.0 } else { r },
    )
}

/// The stereo frames that wait for the device. Cues that overlap add up.
#[derive(Default)]
struct Mix {
    frames: VecDeque<[f32; 2]>,
}

impl Mix {
    fn add(&mut self, samples: &[f32], pan: f64) {
        let (l, r) = gains(pan);
        for (i, s) in samples.iter().enumerate() {
            match self.frames.get_mut(i) {
                Some(f) => {
                    f[0] += s * l;
                    f[1] += s * r;
                }
                None => self.frames.push_back([s * l, s * r]),
            }
        }
    }

    /// Fills `out` (frames of `channels` samples): the left and the right in the first two
    /// channels, their mean on a mono device, then silence.
    fn fill(&mut self, out: &mut [f32], channels: usize) {
        let channels = channels.max(1);
        for frame in out.chunks_mut(channels) {
            let [l, r] = self.frames.pop_front().unwrap_or([0.0, 0.0]);
            frame.fill(0.0);
            if channels == 1 {
                frame[0] = (l + r) / 2.0;
            } else {
                frame[0] = l;
                frame[1] = r;
            }
        }
    }
}

/// The player of the cues of one view. The thread of the device ends when the player
/// drops.
#[derive(Default)]
pub struct Cues {
    send: Option<Sender<(Cue, f64)>>,
}

impl Cues {
    /// Plays `cue` from the side `pan`.
    pub fn play(&mut self, cue: Cue, pan: f64) {
        if self.send.is_none() {
            let (send, receive) = channel();
            let started = std::thread::Builder::new()
                // Not UI text: the name of a thread.
                .name("3D library cues".to_owned())
                .spawn(move || serve(receive));
            if started.is_err() {
                return;
            }
            self.send = Some(send);
        }
        if let Some(send) = &self.send
            && send.send((cue, pan)).is_err()
        {
            self.send = None;
        }
    }
}

/// The thread of the device: opens it at a cue, and closes it after [`IDLE`] without one.
fn serve(receive: Receiver<(Cue, f64)>) {
    while let Ok(first) = receive.recv() {
        let mix = Arc::new(Mutex::new(Mix::default()));
        let filled = mix.clone();
        let Some((stream, rate)) =
            crate::sound::output(move |data, channels| filled.lock().fill(data, channels))
        else {
            // No device: the cues are silent.
            continue;
        };
        let mut next = Some(first);
        loop {
            if let Some((cue, pan)) = next.take() {
                mix.lock().add(&samples(cue, rate), pan);
            }
            match receive.recv_timeout(IDLE) {
                Ok(cue) => next = Some(cue),
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
        drop(stream);
    }
}

#[cfg(test)]
#[path = "cues_tests.rs"]
mod tests;
