use super::{
    out_of_memory_tests::{draw, renderer},
    *,
};
use crate::AdaptiveQuality;

#[test]
fn the_wait_for_the_next_paint_does_not_lower_the_detail() {
    let device = Device::without_gpu(|_| ());
    let mut renderer = renderer(&device);
    renderer.set_adaptive_quality(Some(AdaptiveQuality::for_refresh_rate(60.0)));
    for _ in 0..20 {
        draw(&mut renderer, &device).unwrap();
        std::thread::sleep(Duration::from_millis(20));
        renderer.poll();
    }
    let state = renderer.quality_state().unwrap();
    assert_eq!(state.level, 0, "{state:?}");
}
