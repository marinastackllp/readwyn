use super::*;

#[test]
fn a_table_whose_write_fails_fails_the_bake() {
    let gpu = Device::without_gpu(|_| {}).0;
    let table = |usage| {
        let descriptor = wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: 2,
                height: 2,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba32Float,
            usage,
            view_formats: &[],
        };
        filled_texture(&gpu, "a test table", &descriptor, &[0; 64])
    };
    use wgpu::TextureUsages as U;
    table(U::TEXTURE_BINDING | U::COPY_DST).unwrap();
    // Without `COPY_DST`, the GPU makes the texture and refuses its write.
    let failure = table(U::TEXTURE_BINDING).unwrap_err();
    assert!(failure.0.starts_with("a test table"), "{}", failure.0);
}

#[test]
fn a_failure_on_another_thread_does_not_fail_the_bake() {
    let gpu = Device::without_gpu(|l| l.max_buffer_size = 1024).0;
    let on_another_thread = gpu.checked("the bake", || {
        std::thread::scope(|scope| {
            let frame = scope.spawn(|| storage(&gpu, &[0; 2048]).is_err());
            frame.join().unwrap()
        })
    });
    assert!(on_another_thread.unwrap());
}
