use std::{sync::Arc, time::Instant};

use super::*;
use crate::{LightBake, MovedBook, Scene};

const LARGEST: u32 = 4096;

fn device() -> Device {
    Device::without_gpu(|l| l.max_texture_dimension_2d = LARGEST)
}

fn scene(texture_width: u32) -> Scene {
    let pixels = vec![255; texture_width as usize * 4];
    Scene {
        textures: vec![crate::Texture::rgba(
            texture_width,
            1,
            pixels,
            ColorSpace::Linear,
        )],
        meshes: vec![crate::Mesh::cuboid([0.0; 3], [1.0; 3], 0)],
        materials: vec![crate::Material::default()],
        books: vec![BookInstance::default()],
        ..Scene::default()
    }
}

#[test]
fn a_scene_that_the_gpu_cannot_hold_gives_no_renderer() {
    let device = device();
    assert!(Renderer::new(&device, &scene(LARGEST), Settings::default()).is_ok());
    assert!(Renderer::new(&device, &scene(LARGEST + 1), Settings::default()).is_err());
}

pub(super) fn renderer(device: &Device) -> Renderer {
    let mut renderer = Renderer::new(device, &scene(1), Settings::default()).unwrap();
    renderer.set_light_bake(LightBake {
        enabled: false,
        ..LightBake::default()
    });
    renderer
}

pub(super) fn draw(renderer: &mut Renderer, device: &Device) -> Result<(), Error> {
    draw_with(renderer, device, &[])
}

fn draw_with(
    renderer: &mut Renderer,
    device: &Device,
    moved_books: &[MovedBook],
) -> Result<(), Error> {
    let target = new_pixel_buffer_on(&device.0, 64, 64)?;
    encode(renderer, &target, moved_books)?.commit();
    Ok(())
}

pub(super) fn encode(
    renderer: &mut Renderer,
    target: &PixelBuffer,
    moved_books: &[MovedBook],
) -> Result<CommandBufferRef, Error> {
    let commands = CommandBufferRef::new(renderer.device.0.clone());
    let frame = Frame {
        camera: Camera::default(),
        moved_books,
    };
    renderer.encode_frame(&commands, target, &frame)?;
    Ok(commands)
}

fn replace_white_with_a_failed_texture(renderer: &mut Renderer, device: &Device) -> Texture {
    let failed = picture_texture(device, HDR_FORMAT, LARGEST as u64 + 1, 1);
    std::mem::replace(&mut renderer.white, failed)
}

#[test]
fn a_frame_that_the_gpu_refuses_is_an_error() {
    let device = device();
    let mut renderer = renderer(&device);
    draw(&mut renderer, &device).unwrap();
    renderer.check_submission().unwrap();
    let white = replace_white_with_a_failed_texture(&mut renderer, &device);
    assert!(draw(&mut renderer, &device).is_err());
    renderer.white = white;
    draw(&mut renderer, &device).unwrap();
}

#[test]
fn the_frame_after_a_refused_first_frame_draws_the_mip_levels_and_the_shadows() {
    let device = device();
    let mut renderer = renderer(&device);
    let white = replace_white_with_a_failed_texture(&mut renderer, &device);
    assert!(draw(&mut renderer, &device).is_err());
    assert!(renderer.textures_need_mips && renderer.lighting_pending);
    renderer.white = white;
    draw(&mut renderer, &device).unwrap();
    assert!(!renderer.textures_need_mips && !renderer.lighting_pending);
}

#[test]
fn a_frame_whose_pipeline_fails_keeps_its_mip_levels_and_its_shadows_for_the_next_frame() {
    // The kernel of the metering has 64 invocations in a group.
    let device = Device::without_gpu(|l| l.max_compute_invocations_per_workgroup = 63);
    let mut renderer = renderer(&device);
    renderer.set_settings(Settings {
        view_metering: 1.0,
        ..Settings::default()
    });
    let failure = loop {
        if let Err(e) = draw(&mut renderer, &device) {
            break e;
        }
        assert!(renderer.frame_number < 100);
    };
    assert!(
        failure.0.starts_with("kernel meter_kernel"),
        "{}",
        failure.0
    );
    assert!(renderer.textures_need_mips && renderer.lighting_pending);
}

#[test]
fn a_frame_that_the_gpu_refuses_at_the_submission_is_an_error_of_the_next_frame() {
    let device = device();
    let mut renderer = renderer(&device);
    let target = new_pixel_buffer_on(&device.0, 64, 64).unwrap();
    let commands = encode(&mut renderer, &target, &[]).unwrap();
    target.0.texture.destroy();
    commands.commit();
    assert!(draw(&mut renderer, &device).is_err());
    assert!(renderer.textures_need_mips && renderer.lighting_pending);
    draw(&mut renderer, &device).unwrap();
    assert!(!renderer.textures_need_mips && !renderer.lighting_pending);
}

#[test]
fn a_cover_gets_its_mip_levels_again_after_a_refused_frame() {
    let device = device();
    let mut renderer = renderer(&device);
    let cover = crate::Texture::rgba(64, 64, vec![255; 64 * 64 * 4], ColorSpace::Srgb);
    renderer.set_cover(0, Some(cover));
    let moved = [MovedBook::new(0, BookInstance::default())];
    let start = Instant::now();
    while !renderer.covers.is_ready(0, false) {
        assert!(start.elapsed().as_secs() < 30);
        draw_with(&mut renderer, &device, &moved).unwrap();
    }
    assert!(!renderer.covers.needs_mips(0));
    let white = replace_white_with_a_failed_texture(&mut renderer, &device);
    assert!(draw_with(&mut renderer, &device, &moved).is_err());
    assert!(renderer.covers.needs_mips(0));
    renderer.white = white;
    draw_with(&mut renderer, &device, &moved).unwrap();
    assert!(!renderer.covers.needs_mips(0));
}

#[test]
fn the_queue_drops_the_completed_buffers_behind_one_of_a_refused_frame() {
    let device = device();
    let queue = device.new_command_queue();
    let without_buffers = Arc::strong_count(&device.0);
    queue.new_command_buffer();
    for _ in 0..200 {
        queue.new_command_buffer().commit();
    }
    let kept = Arc::strong_count(&device.0) - without_buffers;
    assert!(kept < 100, "{kept} buffers");
}

#[test]
fn a_target_that_the_gpu_cannot_make_is_an_error() {
    let gpu = device().0;
    assert!(new_pixel_buffer_on(&gpu, LARGEST, 1).is_ok());
    assert!(new_pixel_buffer_on(&gpu, LARGEST + 1, 1).is_err());
}
