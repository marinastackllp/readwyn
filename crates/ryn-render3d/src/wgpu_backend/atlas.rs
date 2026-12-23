//! wgpu copies a write of the queue before the commands of the next submission, so a frame that is
//! submitted already sees the old slots.

use std::sync::Arc;

use wgpu::{Buffer, Texture};

use super::{
    Commands,
    gpu::{Device, Gpu, bytes_of},
};
use crate::{BookInstance, Error, atlas::LOOK_BYTES};

pub(crate) type WorkerDevice = Arc<Gpu>;

pub(crate) type UploadBuffer = Vec<u8>;

pub(crate) fn worker_device(device: &Device) -> WorkerDevice {
    device.0.clone()
}

pub(crate) fn upload_buffer<R>(
    _gpu: &WorkerDevice,
    size: u64,
    fill: impl FnOnce(&mut [u8]) -> R,
) -> (UploadBuffer, R) {
    let mut bytes = vec![0u8; size as usize];
    let r = fill(&mut bytes);
    (bytes, r)
}

pub(crate) fn cover_texture(
    gpu: &WorkerDevice,
    w: usize,
    h: usize,
    rgba: &[u8],
    srgb: bool,
) -> Texture {
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("render3d cover"),
        size: wgpu::Extent3d {
            width: w as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        mip_level_count: 64 - (w.max(h) as u64).leading_zeros(),
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: if srgb {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        },
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        rgba,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(w as u32 * 4),
            rows_per_image: Some(h as u32),
        },
        wgpu::Extent3d {
            width: w as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
    );
    texture
}

fn texture_bytes(w: u32, h: u32, levels: usize, bytes: u32) -> u64 {
    (0..levels)
        .map(|l| (w as u64 >> l).max(1) * (h as u64 >> l).max(1) * bytes as u64)
        .sum()
}

fn atlas_texture(
    device: &Device,
    format: wgpu::TextureFormat,
    label: &str,
    (w, h): (u32, u32),
    levels: usize,
) -> Texture {
    device.0.device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: levels as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

pub(crate) fn title_atlas(device: &Device, w: u32, h: u32, levels: usize) -> (Texture, u64) {
    let texture = atlas_texture(
        device,
        wgpu::TextureFormat::R8Unorm,
        "render3d spine atlas",
        (w, h),
        levels,
    );
    (texture, texture_bytes(w, h, levels, 1))
}

pub(crate) fn image_atlas(device: &Device, w: u32, h: u32, levels: usize) -> (Texture, u64) {
    let texture = atlas_texture(
        device,
        wgpu::TextureFormat::Rgba8UnormSrgb,
        "render3d spine image atlas",
        (w, h),
        levels,
    );
    (texture, texture_bytes(w, h, levels, 4))
}

pub(crate) fn cover_mips(
    device: &Device,
    commands: &mut Commands<'_>,
    texture: &Texture,
) -> Result<(), Error> {
    super::mips::generate(&device.0, commands.encoder, texture)
}

pub(crate) struct Uploads<'a> {
    queue: &'a wgpu::Queue,
}

impl<'a> Uploads<'a> {
    pub(crate) fn begin(device: &'a Device, _commands: &Commands<'_>) -> Uploads<'a> {
        Uploads {
            queue: &device.0.queue,
        }
    }

    pub(crate) fn levels(
        &self,
        buffer: &UploadBuffer,
        levels: &[(u64, u32, u32)],
        bytes: u32,
        texture: &Texture,
        origin: (u32, u32),
    ) {
        for (level, &(offset, w, h)) in levels.iter().enumerate() {
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture,
                    mip_level: level as u32,
                    origin: wgpu::Origin3d {
                        x: origin.0 >> level,
                        y: origin.1 >> level,
                        z: 0,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &buffer[offset as usize..offset as usize + (w * h * bytes) as usize],
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(w * bytes),
                    rows_per_image: Some(h),
                },
                wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
            );
        }
    }

    pub(crate) fn rects(&self, book_buffer: &Buffer, rects: &[(u32, [f32; 4])]) {
        let stride = size_of::<BookInstance>() as u64;
        let field = std::mem::offset_of!(BookInstance, atlas_rect) as u64;
        for (book, rect) in rects {
            self.queue
                .write_buffer(book_buffer, *book as u64 * stride + field, bytes_of(rect));
        }
    }

    pub(crate) fn looks(&self, book_buffer: &Buffer, dirty: &[u32], books: &[BookInstance]) {
        let stride = size_of::<BookInstance>() as u64;
        let field = std::mem::offset_of!(BookInstance, color);
        for (b, &book) in books.iter().zip(dirty) {
            self.queue.write_buffer(
                book_buffer,
                book as u64 * stride + field as u64,
                &bytes_of(b)[field..field + LOOK_BYTES as usize],
            );
        }
    }

    pub(crate) fn finish(self, _commands: &mut Commands<'_>) {}
}
