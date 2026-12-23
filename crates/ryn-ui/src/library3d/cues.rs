use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

use parking_lot::Mutex;

pub const VOLUME: f32 = 0.22;
const IDLE: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    Edge,
    End,
    Door,
}

fn note(rate: u32, hz: f32, seconds: f32, decay: f32, out: &mut Vec<f32>) {
    let n = (seconds * rate as f32) as usize;
    let attack = (0.004 * rate as f32).max(1.0);
    for i in 0..n {
        let t = i as f32 / rate as f32;
        let rise = (i as f32 / attack).min(1.0);
        // Without the fade over the last 10 %, a click ends the note.
        let fall = ((n - i) as f32 / (n as f32 * 0.1)).min(1.0);
        let envelope = rise * fall * (-t * decay).exp();
        out.push(VOLUME * envelope * (std::f32::consts::TAU * hz * t).sin());
    }
}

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

pub fn gains(pan: f64) -> (f32, f32) {
    let angle = (pan.clamp(-1.0, 1.0) + 1.0) * std::f64::consts::FRAC_PI_4;
    let (l, r) = (angle.cos() as f32, angle.sin() as f32);
    (
        if l.abs() < 1e-7 { 0.0 } else { l },
        if r.abs() < 1e-7 { 0.0 } else { r },
    )
}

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

#[derive(Default)]
pub struct Cues {
    send: Option<Sender<(Cue, f64)>>,
}

impl Cues {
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

fn serve(receive: Receiver<(Cue, f64)>) {
    while let Ok(first) = receive.recv() {
        let mix = Arc::new(Mutex::new(Mix::default()));
        let filled = mix.clone();
        let Some((stream, rate)) =
            crate::sound::output(move |data, channels| filled.lock().fill(data, channels))
        else {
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
