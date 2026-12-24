use std::sync::atomic::Ordering;

use parking_lot::Mutex;

use super::{
    super::gpu::{kept_or_new, mapped_bytes},
    out_of_memory_tests::{draw, encode, renderer},
    *,
};

fn gpu() -> Result<Arc<Gpu>, Error> {
    Ok(Device::without_gpu(|_| ()).0)
}

#[test]
fn a_lost_device_fails_its_frames_and_the_next_renderer_gets_a_new_device() {
    let kept = Mutex::new(None);
    let lost = Device(kept_or_new(&kept, gpu).unwrap());
    assert!(Arc::ptr_eq(&lost.0, &kept_or_new(&kept, gpu).unwrap()));
    let mut old = renderer(&lost);
    let old_target = new_pixel_buffer_on(&lost.0, 64, 64).unwrap();
    draw(&mut old, &lost).unwrap();

    old.poll();
    lost.0.device.destroy();
    old.poll();
    assert!(encode(&mut old, &old_target, &[]).is_err());
    assert!(new_pixel_buffer_on(&lost.0, 64, 64).is_err());

    let device = Device(kept_or_new(&kept, gpu).unwrap());
    let mut new = renderer(&device);
    assert!(encode(&mut new, &old_target, &[]).is_err());
    let target = new_pixel_buffer_on(&device.0, 64, 64).unwrap();
    encode(&mut new, &target, &[]).unwrap().commit();
    target.read_async();
    assert!(target.take_bgra().is_some());
}

#[test]
fn a_mapped_buffer_that_the_loss_of_the_device_destroyed_gives_no_bytes() {
    let gpu = gpu().unwrap();
    let read = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 16,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    assert!(gpu.read_buffer(&read).is_ok());
    read.destroy();
    gpu.lost.store(true, Ordering::Release);
    assert_eq!(mapped_bytes(&read, &gpu.lost, Ok(())), None);
}
