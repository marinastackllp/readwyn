use super::{
    out_of_memory_tests::{draw, renderer},
    *,
};
use crate::AdaptiveQuality;

fn level_after_frames(device: &Device) -> u32 {
    let mut renderer = renderer(device);
    // The time to the next poll, however short, is over this budget.
    renderer.set_adaptive_quality(Some(AdaptiveQuality {
        frame_budget_ms: f32::MIN_POSITIVE,
        ..AdaptiveQuality::default()
    }));
    for _ in 0..20 {
        draw(&mut renderer, device).unwrap();
        renderer.poll();
    }
    renderer.quality_state().unwrap().level
}

#[test]
fn the_wait_for_the_next_paint_does_not_lower_the_detail() {
    let with_timestamps = Device::without_gpu(|_| ());
    assert!(with_timestamps.0.tick.is_some());
    let mut without_timestamps = Device::without_gpu(|_| ());
    Arc::get_mut(&mut without_timestamps.0).unwrap().tick = None;
    assert_eq!(level_after_frames(&with_timestamps), 0);
    assert_eq!(level_after_frames(&without_timestamps), 0, "no timestamps");
}
