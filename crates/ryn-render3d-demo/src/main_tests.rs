use ryn_render3d::{LightStatus, Settings};

use crate::demo::ready_renderer;

#[test]
fn a_benchmark_starts_after_the_light_bake() {
    let status = ready_renderer(Settings::default()).light_status();
    assert!(
        matches!(status, LightStatus::Ready { .. }),
        "the light is {status:?} at the first timed frame"
    );
}
