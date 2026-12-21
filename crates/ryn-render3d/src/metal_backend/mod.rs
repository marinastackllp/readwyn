//! The GPU work of the renderer of macOS: Metal, with the shaders of `shaders/`
//! (docs/engine/render3d.md). The CPU work is `src/renderer/`, `src/atlas.rs`, and
//! `src/light/`.

pub(crate) mod atlas;
pub(crate) mod baker;
pub(crate) mod commands;
pub(crate) mod index;
pub(crate) mod pass_timer;
pub(crate) mod renderer;
pub(crate) mod surface;

pub(crate) use commands::FrameCommands as Commands;
pub(crate) use metal::{
    Buffer, CommandBufferRef, Device, DeviceRef, MTLPixelFormat as PixelFormat, Texture,
};
pub(crate) use renderer::{
    GpuState, HDR_FORMAT, SETTLE_TIME, bloom_level, buffer_with, clear_rects, copy_books,
    cube_mips, default_device, dummy_depth, environment_textures, grid_texture, mip_levels,
    new_ao_targets, new_cull_slot, noise_texture, occluder_depth, picture_texture, read_culling,
    reflection_textures, scene_texture, shadow_texture, solid_texture, texture_mips,
    write_cull_slot,
};
pub(crate) use surface::new_pixel_buffer;

/// The target of the last pass of a frame.
pub(crate) type Output = Texture;
pub(crate) type PixelBuffer = core_video::pixel_buffer::CVPixelBuffer;

const METALLIB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/render3d.metallib"));

fn shader_library(device: &Device) -> Result<metal::Library, crate::Error> {
    device
        .new_library_with_data(METALLIB)
        .map_err(|e| crate::Error(format!("the shader library does not load: {e}")))
}

fn kernel(
    device: &Device,
    library: &metal::Library,
    name: &str,
) -> Result<metal::ComputePipelineState, crate::Error> {
    let f = library
        .get_function(name, None)
        .map_err(|e| crate::Error(format!("no kernel {name}: {e}")))?;
    device
        .new_compute_pipeline_state_with_function(&f)
        .map_err(|e| crate::Error(format!("kernel {name}: {e}")))
}

fn gpu_time_ms(command_buffer: &CommandBufferRef) -> f64 {
    use objc::{msg_send, sel, sel_impl};
    let start: f64 = unsafe { msg_send![command_buffer, GPUStartTime] };
    let end: f64 = unsafe { msg_send![command_buffer, GPUEndTime] };
    (end - start) * 1000.0
}
