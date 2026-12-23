use crate::PassTime;
use metal::{
    CounterSampleBuffer, CounterSampleBufferDescriptor, DeviceRef, MTLCounterSamplingPoint,
    MTLStorageMode, NSRange, RenderPassDescriptorRef,
};
use objc::{msg_send, runtime::Object, sel, sel_impl};
use parking_lot::Mutex;

const SAMPLES: u64 = 4 * 64;

pub(crate) struct PassTimer {
    buffer: CounterSampleBuffer,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    passes: Vec<String>,
    calibration: (u64, u64),
}

impl PassTimer {
    pub fn new(device: &DeviceRef) -> Option<PassTimer> {
        if !device.supports_counter_sampling(MTLCounterSamplingPoint::AtStageBoundary) {
            return None;
        }
        let set = device
            .counter_sets()
            .into_iter()
            .find(|s| s.name().eq_ignore_ascii_case("timestamp"))?;
        let descriptor = CounterSampleBufferDescriptor::new();
        descriptor.set_counter_set(&set);
        descriptor.set_sample_count(SAMPLES);
        descriptor.set_storage_mode(MTLStorageMode::Shared);
        descriptor.set_label("render3d pass times");
        let buffer = device
            .new_counter_sample_buffer_with_descriptor(&descriptor)
            .ok()?;
        let (mut cpu, mut gpu) = (0, 0);
        device.sample_timestamps(&mut cpu, &mut gpu);
        Some(PassTimer {
            buffer,
            state: Mutex::new(State {
                passes: Vec::new(),
                calibration: (cpu, gpu),
            }),
        })
    }

    pub fn begin_frame(&self) {
        self.state.lock().passes.clear();
    }

    pub fn attach(&self, pass: &RenderPassDescriptorRef, label: &str) {
        let mut state = self.state.lock();
        let first = 4 * state.passes.len() as u64;
        if first + 4 > SAMPLES {
            return;
        }
        state.passes.push(label.to_string());
        let a = pass
            .sample_buffer_attachments()
            .object_at(0)
            .expect("index 0 is one of the 4 sample buffer slots of Metal");
        a.set_sample_buffer(&self.buffer);
        a.set_start_of_vertex_sample_index(first);
        a.set_end_of_vertex_sample_index(first + 1);
        a.set_start_of_fragment_sample_index(first + 2);
        a.set_end_of_fragment_sample_index(first + 3);
    }

    pub fn resolve(&self, device: &DeviceRef) -> Vec<PassTime> {
        let state = self.state.lock();
        let count = 4 * state.passes.len() as u64;
        if count == 0 {
            return Vec::new();
        }
        let range = NSRange::new(0, count);
        let data: *mut Object = unsafe { msg_send![&*self.buffer, resolveCounterRange: range] };
        if data.is_null() {
            return Vec::new();
        }
        let bytes: *const u64 = unsafe { msg_send![data, bytes] };
        let len: u64 = unsafe { msg_send![data, length] };
        if len < count * 8 {
            return Vec::new();
        }
        let ticks = unsafe { std::slice::from_raw_parts(bytes, count as usize) };
        let (mut cpu, mut gpu) = (0, 0);
        device.sample_timestamps(&mut cpu, &mut gpu);
        let (cpu0, gpu0) = state.calibration;
        let ns_per_tick = if gpu > gpu0 && cpu > cpu0 {
            (cpu - cpu0) as f64 / (gpu - gpu0) as f64
        } else {
            1.0
        };
        let ms = |a: u64, b: u64| b.saturating_sub(a) as f64 * ns_per_tick / 1e6;
        state
            .passes
            .iter()
            .enumerate()
            .map(|(i, label)| {
                let t = &ticks[4 * i..4 * i + 4];
                PassTime {
                    label: label.clone(),
                    vertex_ms: ms(t[0], t[1]),
                    fragment_ms: ms(t[2], t[3]),
                    total_ms: ms(t[0].min(t[2]), t[1].max(t[3])),
                }
            })
            .collect()
    }
}
