//! The GPU work of the spine atlases and the covers on Metal (docs/engine/render3d.md, "The
//! spine-title atlas"): shared upload buffers, and blits on the timeline of the frames. The
//! CPU work is `src/atlas.rs`.

use std::ffi::c_void;

use metal::{
    BlitCommandEncoder, Buffer, Device, MTLOrigin, MTLPixelFormat, MTLRegion, MTLResourceOptions,
    MTLSize, MTLStorageMode, MTLTextureUsage, Texture, TextureDescriptor,
};

use super::commands::FrameCommands;
use crate::{BookInstance, Error};

/// What the worker thread holds to make upload buffers and cover textures.
pub(crate) type WorkerDevice = Device;

/// The bytes of an image of the worker: a shared buffer.
pub(crate) type UploadBuffer = Buffer;

pub(crate) fn worker_device(device: &Device) -> WorkerDevice {
    device.clone()
}

pub(crate) fn upload_buffer<R>(
    device: &WorkerDevice,
    size: u64,
    fill: impl FnOnce(&mut [u8]) -> R,
) -> (UploadBuffer, R) {
    let buffer = device.new_buffer(
        size,
        MTLResourceOptions::StorageModeShared | MTLResourceOptions::CPUCacheModeWriteCombined,
    );
    let bytes =
        unsafe { std::slice::from_raw_parts_mut(buffer.contents() as *mut u8, size as usize) };
    let r = fill(bytes);
    (buffer, r)
}

/// A cover texture with room for its mipmaps: level 0 is the image.
pub(crate) fn cover_texture(
    device: &WorkerDevice,
    w: usize,
    h: usize,
    rgba: &[u8],
    srgb: bool,
) -> Texture {
    let d = TextureDescriptor::new();
    d.set_pixel_format(if srgb {
        MTLPixelFormat::RGBA8Unorm_sRGB
    } else {
        MTLPixelFormat::RGBA8Unorm
    });
    d.set_width(w as u64);
    d.set_height(h as u64);
    d.set_mipmap_level_count(64 - (w.max(h) as u64).leading_zeros() as u64);
    d.set_usage(MTLTextureUsage::ShaderRead | MTLTextureUsage::RenderTarget);
    d.set_storage_mode(MTLStorageMode::Managed);
    let texture = device.new_texture(&d);
    texture.replace_region(
        MTLRegion {
            origin: MTLOrigin { x: 0, y: 0, z: 0 },
            size: MTLSize {
                width: w as u64,
                height: h as u64,
                depth: 1,
            },
        },
        0,
        rgba.as_ptr() as *const c_void,
        w as u64 * 4,
    );
    texture
}

fn atlas_texture(
    device: &Device,
    format: MTLPixelFormat,
    label: &str,
    (w, h): (u32, u32),
    levels: usize,
) -> (Texture, u64) {
    let d = TextureDescriptor::new();
    d.set_pixel_format(format);
    d.set_width(w as u64);
    d.set_height(h as u64);
    d.set_mipmap_level_count(levels as u64);
    d.set_usage(MTLTextureUsage::ShaderRead);
    d.set_storage_mode(MTLStorageMode::Private);
    let texture = device.new_texture(&d);
    texture.set_label(label);
    let bytes = texture.allocated_size();
    (texture, bytes)
}

/// The R8 texture of the spine-title atlas and the bytes that it takes.
pub(crate) fn title_atlas(device: &Device, w: u32, h: u32, levels: usize) -> (Texture, u64) {
    atlas_texture(
        device,
        MTLPixelFormat::R8Unorm,
        "render3d spine atlas",
        (w, h),
        levels,
    )
}

/// The sRGB texture of the spine image atlas and the bytes that it takes.
pub(crate) fn image_atlas(device: &Device, w: u32, h: u32, levels: usize) -> (Texture, u64) {
    atlas_texture(
        device,
        MTLPixelFormat::RGBA8Unorm_sRGB,
        "render3d spine image atlas",
        (w, h),
        levels,
    )
}

pub(crate) fn cover_mips(
    _device: &Device,
    commands: &mut FrameCommands<'_>,
    texture: &Texture,
) -> Result<(), Error> {
    let blit = commands.new_blit_command_encoder();
    blit.generate_mipmaps(texture);
    blit.end_encoding();
    Ok(())
}

/// The copies of one frame: one blit pass.
pub(crate) struct Uploads<'a> {
    device: &'a Device,
    blit: BlitCommandEncoder,
}

impl<'a> Uploads<'a> {
    pub(crate) fn begin(device: &'a Device, commands: &FrameCommands<'_>) -> Uploads<'a> {
        let blit = commands.new_blit_command_encoder().to_owned();
        blit.set_label("render3d spine uploads");
        Uploads { device, blit }
    }

    /// Encodes the copies of the mip levels of one slot image (`bytes` bytes per pixel) from
    /// `buffer` into `texture`, with level 0 at `origin` in pixels.
    pub(crate) fn levels(
        &self,
        buffer: &UploadBuffer,
        levels: &[(u64, u32, u32)],
        bytes: u32,
        texture: &Texture,
        origin: (u32, u32),
    ) {
        for (level, &(offset, w, h)) in levels.iter().enumerate() {
            self.blit.copy_from_buffer_to_texture(
                buffer,
                offset,
                (w * bytes) as u64,
                (w * h * bytes) as u64,
                MTLSize {
                    width: w as u64,
                    height: h as u64,
                    depth: 1,
                },
                texture,
                0,
                level as u64,
                MTLOrigin {
                    x: (origin.0 >> level) as u64,
                    y: (origin.1 >> level) as u64,
                    z: 0,
                },
                metal::MTLBlitOption::empty(),
            );
        }
    }

    /// Encodes the new `atlas_rect` of each book of `rects` into the book buffer.
    pub(crate) fn rects(&self, book_buffer: &Buffer, rects: &[(u32, [f32; 4])]) {
        let stride = size_of::<BookInstance>() as u64;
        let data: Vec<[f32; 4]> = rects.iter().map(|r| r.1).collect();
        let staging = self.device.new_buffer_with_data(
            data.as_ptr() as *const c_void,
            (data.len() * 16) as u64,
            MTLResourceOptions::StorageModeShared,
        );
        let field = std::mem::offset_of!(BookInstance, atlas_rect) as u64;
        for (k, &(book, _)) in rects.iter().enumerate() {
            self.blit.copy_from_buffer(
                &staging,
                k as u64 * 16,
                book_buffer,
                book as u64 * stride + field,
                16,
            );
        }
    }

    /// Encodes `LOOK_BYTES` of each book of `dirty` from `books` (as the GPU has them, in the
    /// same order) into the book buffer: one copy each.
    pub(crate) fn looks(&self, book_buffer: &Buffer, dirty: &[u32], books: &[BookInstance]) {
        let stride = size_of::<BookInstance>() as u64;
        let staging = self.device.new_buffer_with_data(
            books.as_ptr() as *const c_void,
            books.len() as u64 * stride,
            MTLResourceOptions::StorageModeShared,
        );
        let field = std::mem::offset_of!(BookInstance, color) as u64;
        for (k, &book) in dirty.iter().enumerate() {
            self.blit.copy_from_buffer(
                &staging,
                k as u64 * stride + field,
                book_buffer,
                book as u64 * stride + field,
                crate::atlas::LOOK_BYTES,
            );
        }
    }

    pub(crate) fn finish(self, commands: &mut FrameCommands<'_>) {
        self.blit.end_encoding();
        commands.cut();
    }
}
