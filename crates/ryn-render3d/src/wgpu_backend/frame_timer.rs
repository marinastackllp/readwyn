use super::gpu::{Gpu, mapped_bytes};

const TICKS: u64 = 2 * wgpu::QUERY_SIZE as u64;

pub(crate) struct FrameTimer {
    queries: wgpu::QuerySet,
    resolved: wgpu::Buffer,
    read: wgpu::Buffer,
    tick: f32,
}

impl FrameTimer {
    pub fn start(gpu: &Gpu, encoder: &mut wgpu::CommandEncoder) -> Option<FrameTimer> {
        let tick = gpu.tick?;
        let queries = gpu.device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("render3d frame time"),
            ty: wgpu::QueryType::Timestamp,
            count: 2,
        });
        let buffer = |usage| {
            gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("render3d frame time"),
                size: TICKS,
                usage,
                mapped_at_creation: false,
            })
        };
        encoder.write_timestamp(&queries, 0);
        Some(FrameTimer {
            queries,
            resolved: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            read: buffer(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST),
            tick,
        })
    }

    pub fn end(&self, encoder: &mut wgpu::CommandEncoder) {
        encoder.write_timestamp(&self.queries, 1);
        encoder.resolve_query_set(&self.queries, 0..2, &self.resolved, 0);
        encoder.copy_buffer_to_buffer(&self.resolved, 0, &self.read, 0, TICKS);
    }

    /// Call it after the submission. `sink` gets milliseconds.
    pub fn read(self, gpu: &Gpu, sink: impl FnOnce(f64) + Send + 'static) {
        let FrameTimer { read, tick, .. } = self;
        let (mapped, lost) = (read.clone(), gpu.lost.clone());
        read.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            if let Some(ticks) = mapped_bytes(&mapped, &lost, r) {
                sink(elapsed_ms(&ticks, tick));
            }
        });
    }
}

fn elapsed_ms(ticks: &[u8], tick: f32) -> f64 {
    let (ticks, _) = ticks.as_chunks::<8>();
    let [start, end] = [0, 1].map(|i| u64::from_le_bytes(ticks[i]));
    end.saturating_sub(start) as f64 * f64::from(tick) / 1e6
}

#[cfg(test)]
#[path = "frame_timer_tests.rs"]
mod tests;
