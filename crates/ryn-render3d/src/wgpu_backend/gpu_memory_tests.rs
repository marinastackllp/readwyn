//! A buffer that the GPU cannot make: on WARP with four 3D libraries at once, "Not enough
//! memory left" made the bake thread panic in the map of a buffer that did not exist (check
//! of 2026-11-26 in the Windows build VM).

use super::*;

/// The usages of the buffer are ones that no buffer can have: the GPU does not make it, as
/// when its memory runs out.
#[test]
fn a_buffer_that_the_gpu_cannot_make_fails_the_bake_and_does_not_panic() {
    let gpu = shared().unwrap();
    let _buffer = gpu.bake_made("a test buffer", || {
        buffer_with(
            &gpu,
            &[1; 64],
            wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::STORAGE,
        )
    });
    let failure = gpu.bake_check().unwrap_err();
    assert!(failure.0.starts_with("a test buffer"), "{}", failure.0);
    // The failure ends one step of the bake, once.
    assert!(gpu.bake_check().is_ok());
}
