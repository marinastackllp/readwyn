use super::*;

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
    assert!(gpu.bake_check().is_ok());
}
