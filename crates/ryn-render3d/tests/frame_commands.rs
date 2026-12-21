//! The command buffers of a frame (docs/engine/render3d.md, "The command buffers of a frame").
//!
//! The tests of the frame run on every Mac. The tests of the driver run only on the
//! paravirtual Metal driver of a VM (`tools/readwyn-vm test`). Elsewhere they skip with
//! `ryn_test_rules::skip`, and fail if `RYN_REQUIRE_ALL` is set, as `tools/readwyn-vm test`
//! sets it.

#![cfg(target_os = "macos")]

use std::{
    ffi::{CString, c_char, c_void},
    os::unix::process::ExitStatusExt,
    process::Command,
};

use metal::{
    CommandBufferRef, CommandQueue, CompileOptions, Device, MTLCommandBufferStatus, MTLLoadAction,
    MTLPixelFormat, MTLPrimitiveType, MTLStorageMode, MTLStoreAction, MTLTextureUsage,
    RenderPassDescriptor, RenderPipelineDescriptor, RenderPipelineState, TextureDescriptor,
    foreign_types::ForeignTypeRef,
};
use objc::{msg_send, sel, sel_impl};
use ryn_render3d::{
    BookInstance, Camera, Environment, Frame, Image, PixelBufferRing, Renderer, Scene, Settings,
    Sun,
};

const W: u32 = 320;
const H: u32 = 240;

fn scene() -> Scene {
    let books = (0..200)
        .map(|i| BookInstance {
            position: [
                (i % 20) as f32 * 0.04 - 0.4,
                1.2 + (i / 20) as f32 * 0.25,
                -1.5,
            ],
            size: [0.03, 0.2, 0.15],
            color: [0.3 + (i % 7) as f32 * 0.08, 0.3, 0.25],
            roughness: 0.8,
            ..BookInstance::default()
        })
        .collect();
    Scene {
        books,
        sun: Some(Sun {
            direction: [0.15, 0.35, 1.0],
            color: [1.0; 3],
            intensity: 3.0,
            shadow: None,
        }),
        environment: Environment {
            ambient: [0.25; 3],
            ..Environment::default()
        },
        ..Scene::default()
    }
}

fn frame() -> Frame<'static> {
    Frame {
        camera: Camera {
            position: [0.0, 2.0, 0.0],
            ..Camera::default()
        },
        moved_books: &[],
    }
}

fn picture(split: bool) -> Image {
    let mut renderer = Renderer::with_default_device(&scene(), Settings::default()).unwrap();
    renderer.set_split_long_passes(split);
    renderer.render_image_settled(&frame(), W, H).unwrap()
}

#[test]
fn a_frame_in_several_command_buffers_draws_the_same_picture() {
    let (one, several) = (picture(false), picture(true));
    assert!(one.rgba.iter().any(|&c| c > 40), "the picture is black");
    assert!(one.rgba == several.rgba);
}

fn gpu_ms(command_buffer: &CommandBufferRef) -> f64 {
    let start: f64 = unsafe { msg_send![command_buffer, GPUStartTime] };
    let end: f64 = unsafe { msg_send![command_buffer, GPUEndTime] };
    (end - start) * 1000.0
}

#[test]
fn the_gpu_time_of_a_frame_spans_all_its_command_buffers() {
    let mut renderer = Renderer::with_default_device(&scene(), Settings::default()).unwrap();
    let queue = renderer.device().new_command_queue();
    let mut ring = PixelBufferRing::new(W, H).unwrap();

    let last = queue.new_command_buffer();
    renderer
        .encode_frame(last, ring.next_buffer(), &frame())
        .unwrap();
    last.commit();
    last.wait_until_completed();
    let driver = renderer.capabilities().device_name.contains("Paravirtual");
    assert_eq!(renderer.frame_span().is_some(), driver);

    renderer.set_split_long_passes(true);
    let last = queue.new_command_buffer();
    renderer
        .encode_frame(last, ring.next_buffer(), &frame())
        .unwrap();
    let span = renderer.frame_span().expect("a split frame has a span");
    last.commit();
    last.wait_until_completed();
    assert!(span.gpu_ms(last) > 0.0);
    assert!(span.gpu_ms(last) >= gpu_ms(last));
}

// The driver of a VM. `_currentStorage[0]` of its command buffer holds the chunk that the
// encoders write to: the size at byte 16, the write offset at byte 24.

unsafe extern "C" {
    fn object_getClass(object: *const c_void) -> *const c_void;
    fn class_getInstanceVariable(class: *const c_void, name: *const c_char) -> *const c_void;
    fn ivar_getOffset(ivar: *const c_void) -> isize;
}

fn chunk(command_buffer: &CommandBufferRef) -> (u64, u64) {
    let object = command_buffer.as_ptr() as *const c_void;
    let name = CString::new("_currentStorage").unwrap();
    unsafe {
        let ivar = class_getInstanceVariable(object_getClass(object), name.as_ptr());
        assert!(!ivar.is_null(), "the driver has no _currentStorage");
        let storage = (object as *const u8).offset(ivar_getOffset(ivar));
        (
            *(storage.add(16) as *const u64),
            *(storage.add(24) as *const u32) as u64,
        )
    }
}

/// The skip reason of the tests of the driver on another GPU.
const NO_DRIVER: &str = "the GPU is not the paravirtual Metal driver of a VM";

struct Driver {
    queue: CommandQueue,
    pipeline: RenderPipelineState,
    pass: metal::RenderPassDescriptor,
}

fn driver() -> Option<Driver> {
    let device = Device::system_default()?;
    if !device.name().contains("Paravirtual") {
        return None;
    }
    let source = "#include <metal_stdlib>\nusing namespace metal;\n\
        vertex float4 v() { return float4(0, 0, 0, 1); }\n\
        fragment float4 f() { return float4(1); }\n";
    let library = device
        .new_library_with_source(source, &CompileOptions::new())
        .unwrap();
    let descriptor = RenderPipelineDescriptor::new();
    descriptor.set_vertex_function(Some(&library.get_function("v", None).unwrap()));
    descriptor.set_fragment_function(Some(&library.get_function("f", None).unwrap()));
    descriptor
        .color_attachments()
        .object_at(0)
        .unwrap()
        .set_pixel_format(MTLPixelFormat::BGRA8Unorm);
    let target = TextureDescriptor::new();
    target.set_width(16);
    target.set_height(16);
    target.set_pixel_format(MTLPixelFormat::BGRA8Unorm);
    target.set_storage_mode(MTLStorageMode::Private);
    target.set_usage(MTLTextureUsage::RenderTarget);
    let target = device.new_texture(&target);
    let pass = RenderPassDescriptor::new().to_owned();
    let color = pass.color_attachments().object_at(0).unwrap();
    color.set_texture(Some(&target));
    color.set_load_action(MTLLoadAction::Clear);
    color.set_store_action(MTLStoreAction::Store);
    Some(Driver {
        queue: device.new_command_queue(),
        pipeline: device.new_render_pipeline_state(&descriptor).unwrap(),
        pass,
    })
}

impl Driver {
    /// A render pass that ends with `left` bytes of its chunk free. A draw takes 16 bytes,
    /// a draw with a base instance 20.
    fn fill(&self, command_buffer: &CommandBufferRef, left: u64) {
        let encoder = command_buffer.new_render_command_encoder(&self.pass);
        encoder.set_render_pipeline_state(&self.pipeline);
        loop {
            let (size, offset) = chunk(command_buffer);
            match size - left - offset {
                0 => break,
                rest if rest % 16 == 0 => {
                    encoder.draw_primitives(MTLPrimitiveType::Point, 0, 1);
                }
                _ => encoder.draw_primitives_instanced_base_instance(
                    MTLPrimitiveType::Point,
                    0,
                    1,
                    2,
                    1,
                ),
            }
        }
        encoder.end_encoding();
    }

    fn pass(&self, command_buffer: &CommandBufferRef) {
        let encoder = command_buffer.new_render_command_encoder(&self.pass);
        encoder.set_render_pipeline_state(&self.pipeline);
        encoder.draw_primitives(MTLPrimitiveType::Point, 0, 1);
        encoder.end_encoding();
    }
}

/// The exit of this test binary with one pass that ends `left` bytes before the end of its
/// chunk and a second pass in the same command buffer. The driver aborts the process, so
/// the two passes run in a child.
fn two_passes_in_a_child(left: u64) -> std::process::ExitStatus {
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child_two_passes", "--nocapture", "--ignored"])
        .env("RYN_CHUNK_LEFT", left.to_string())
        .output()
        .unwrap()
        .status
}

#[test]
#[ignore = "a child of a test: the child of the tests of the driver"]
fn child_two_passes() {
    let driver = driver().expect("the paravirtual driver");
    let left: u64 = std::env::var("RYN_CHUNK_LEFT").unwrap().parse().unwrap();
    let command_buffer = driver.queue.new_command_buffer();
    driver.fill(command_buffer, left);
    driver.pass(command_buffer);
    command_buffer.commit();
    command_buffer.wait_until_completed();
}

/// If this test fails, Apple fixed the driver: `set_split_long_passes` can go.
#[test]
fn the_driver_aborts_at_a_pass_after_a_full_chunk() {
    if driver().is_none() {
        ryn_test_rules::skip(NO_DRIVER);
        return;
    }
    for left in [0, 4] {
        assert_eq!(
            two_passes_in_a_child(left).signal(),
            Some(6),
            "{left} bytes left"
        );
    }
    assert!(two_passes_in_a_child(8).success());
}

#[test]
fn a_new_command_buffer_after_a_full_chunk_is_safe() {
    let Some(driver) = driver() else {
        ryn_test_rules::skip(NO_DRIVER);
        return;
    };
    for left in [0, 4] {
        let full = driver.queue.new_command_buffer();
        driver.fill(full, left);
        full.commit();
        let next = driver.queue.new_command_buffer();
        driver.pass(next);
        next.commit();
        next.wait_until_completed();
        assert_eq!(next.status(), MTLCommandBufferStatus::Completed);
    }
}
