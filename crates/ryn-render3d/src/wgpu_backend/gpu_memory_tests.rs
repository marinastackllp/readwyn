use super::*;

#[test]
fn a_buffer_that_the_gpu_cannot_make_fails_the_bake_and_does_not_panic() {
    let gpu = Device::without_gpu(|_| ()).0;
    let buffer = |usage| gpu.checked("a test buffer", || buffer_with(&gpu, &[1; 64], usage));
    let failure = buffer(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::STORAGE).unwrap_err();
    assert!(failure.0.starts_with("a test buffer"), "{}", failure.0);
    assert!(buffer(wgpu::BufferUsages::STORAGE).is_ok());
}
