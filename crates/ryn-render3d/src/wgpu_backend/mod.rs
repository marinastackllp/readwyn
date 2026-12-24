pub(crate) mod atlas;
pub(crate) mod baker;
mod frame_timer;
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

pub(crate) fn checked<T>(
    device: &Device,
    what: &str,
    make: impl FnOnce() -> T,
) -> Result<T, crate::Error> {
    device.0.checked(what, make)
}

pub(crate) type Output = wgpu::TextureView;

pub(crate) struct Commands<'a> {
    pub(crate) encoder: &'a mut wgpu::CommandEncoder,
}
