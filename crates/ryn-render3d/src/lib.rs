//! The renderer of the 3D library.
//!
//! [`Renderer::new`] uploads a [`Scene`] once. [`Renderer::encode_frame`] encodes one [`Frame`]
//! into a command buffer, with a BGRA8 pixel buffer of a [`PixelBufferRing`] as the target. In the
//! app on macOS, GPUI's `Window::set_metal_frame_encoder` gives that command buffer, and the view
//! paints the pixel buffer with `Window::paint_surface`.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod book_mesh;
pub mod light;
mod lod;
pub mod math;
pub mod quality;
pub mod scene;
pub mod text;
pub mod tone_map;

mod atlas;
mod gpu;
#[cfg(target_os = "macos")]
mod metal_backend;
mod renderer;
#[cfg(target_os = "macos")]
mod spine;
#[cfg(any(not(target_os = "macos"), test))]
mod spine_cosmic;
mod spine_image;
mod spine_layout;
#[cfg(not(target_os = "macos"))]
mod wgpu_backend;

#[cfg(target_os = "macos")]
use metal_backend as backend;
#[cfg(target_os = "macos")]
use spine as spine_draw;
#[cfg(not(target_os = "macos"))]
use spine_cosmic as spine_draw;
#[cfg(not(target_os = "macos"))]
use wgpu_backend as backend;

pub use atlas::{SpineAtlasConfig, SpineStatus};
pub use light::{LightBake, LightStatus};
pub use math::Camera;
pub use quality::{AdaptiveQuality, QualityState};
pub use renderer::{
    Capabilities, Frame, FrameStats, MAX_MOVED_BOOKS, Occlusion, OpenPages, PassTime,
    PixelBufferRing, Renderer,
};
pub use scene::*;
#[cfg(not(target_os = "macos"))]
pub use spine_cosmic::shape_line;
pub use spine_draw::draw_text;
pub use text::{SpineFonts, TextRun};
pub use tone_map::ToneMap;

#[cfg(target_os = "macos")]
pub use metal_backend::{
    commands::FrameSpan, renderer::read_pixel_buffer, surface::new_pixel_buffer,
};

#[cfg(not(target_os = "macos"))]
pub use wgpu_backend::gpu::{
    CommandBufferRef, CommandQueue, Device, PixelBuffer, new_pixel_buffer, read_pixel_buffer,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// From 0.25 to 1.
    pub render_scale: f32,
    /// 1 or 4. The renderer uses 1 if the GPU has no 4× MSAA.
    pub msaa_samples: u32,
    pub shadows: ShadowQuality,
    pub ambient_occlusion: bool,
    pub fine_detail: bool,
    pub occlusion_culling: bool,
    pub max_lamps: u32,
    pub exposure: f32,
    /// From 0 (one exposure for the whole scene) to 1 (each room for its own light level). It needs
    /// the baked light and `Scene::interior`.
    pub room_metering: f32,
    pub view_metering: f32,
    pub view_key: f32,
    pub tone_map: ToneMap,
    pub grade: Grade,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grade {
    pub contrast: f32,
    pub saturation: f32,
    pub shadow_saturation: f32,
    pub white_balance: [f32; 3],
    pub vignette: f32,
    pub grain: f32,
    pub bloom: f32,
    pub chromatic_aberration: f32,
    pub distortion: f32,
    /// In output pixels. It works only at the full render scale: below it, the cubic upscale is
    /// soft enough.
    pub softness: f32,
}

impl Grade {
    pub fn lens(&self) -> bool {
        self.bloom > 0.0
            || self.chromatic_aberration > 0.0
            || self.distortion != 0.0
            || self.softness > 0.0
    }
}

impl Default for Grade {
    fn default() -> Self {
        Grade {
            contrast: 1.0,
            saturation: 1.0,
            shadow_saturation: 1.0,
            white_balance: [1.0; 3],
            vignette: 0.0,
            grain: 0.0,
            bloom: 0.0,
            chromatic_aberration: 0.0,
            distortion: 0.0,
            softness: 0.0,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            render_scale: 1.0,
            msaa_samples: 4,
            shadows: ShadowQuality::Soft,
            ambient_occlusion: true,
            fine_detail: true,
            occlusion_culling: true,
            max_lamps: MAX_LAMPS as u32,
            exposure: 1.0,
            room_metering: 0.0,
            view_metering: 0.0,
            view_key: 0.18,
            tone_map: ToneMap::Neutral,
            grade: Grade::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShadowQuality {
    #[default]
    Soft,
    Hard,
    Off,
}

/// RGBA8 in sRGB, rows from the top.
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Image {
    pub(crate) fn from_bgra(width: u32, height: u32, mut pixels: Vec<u8>) -> Image {
        for px in pixels.chunks_exact_mut(4) {
            px.swap(0, 2);
        }
        Image {
            width,
            height,
            rgba: pixels,
        }
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * self.width + x) * 4) as usize;
        [
            self.rgba[i],
            self.rgba[i + 1],
            self.rgba[i + 2],
            self.rgba[i + 3],
        ]
    }

    pub fn save_png(&self, path: &std::path::Path) -> std::io::Result<()> {
        let file = std::io::BufWriter::new(std::fs::File::create(path)?);
        let mut encoder = png::Encoder::new(file, self.width, self.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(std::io::Error::other)?;
        writer
            .write_image_data(&self.rgba)
            .map_err(std::io::Error::other)?;
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}
