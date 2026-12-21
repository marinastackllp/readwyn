//! The GPU work of the renderer of the systems other than macOS (Linux, Windows): wgpu over
//! Vulkan or DirectX 12,
//! with the shaders of `shaders/wgsl` (docs/engine/render3d.md, "Linux"). It has the types of the
//! Metal shape of the API that the tests and the tools use (`Device`, `CommandQueue`,
//! `CommandBufferRef`, `PixelBuffer`, `PixelBufferRing`). The CPU work is `src/renderer/`,
//! `src/atlas.rs`, and `src/light/`.

pub(crate) mod atlas;
pub(crate) mod baker;
pub(crate) mod gpu;
pub(crate) mod mips;
pub(crate) mod renderer;

pub(crate) use gpu::{
    CommandBufferRef, Device, Device as DeviceRef, HDR_FORMAT, PixelBuffer, new_pixel_buffer,
};
pub(crate) use renderer::{
    GpuState, SETTLE_TIME, bloom_level, buffer_with, clear_rects, copy_books, cube_mips,
    default_device, dummy_depth, environment_textures, grid_texture, mip_levels, new_ao_targets,
    new_cull_slot, noise_texture, occluder_depth, picture_texture, read_culling,
    reflection_textures, scene_texture, shadow_texture, solid_texture, texture_mips,
    write_cull_slot,
};
pub(crate) use wgpu::{Buffer, Texture, TextureFormat as PixelFormat};

/// The target of the last pass of a frame.
pub(crate) type Output = wgpu::TextureView;

pub(crate) struct Commands<'a> {
    pub(crate) encoder: &'a mut wgpu::CommandEncoder,
}
