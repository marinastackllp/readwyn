//! The renderer of the 3D library (docs/engine/render3d.md).
//!
//! The scene logic fills a [`Scene`]; [`Renderer::new`] uploads it once and creates every
//! pipeline state. Each frame, [`Renderer::encode_frame`] encodes the render of one
//! [`Frame`] (the camera and a few moved books) into a command buffer, with a BGRA8 pixel
//! buffer of a [`PixelBufferRing`] as the target. In the app on macOS, GPUI's
//! `Window::set_metal_frame_encoder` gives that command buffer, and the view paints the
//! pixel buffer with `Window::paint_surface`. [`Renderer::render_image`] renders offscreen
//! into an [`Image`], for tests and screenshots.
//!
//! `src/renderer/`, `src/atlas.rs`, and `src/light/` hold the CPU work of both backends.
//! `backend` is `src/metal_backend/` on macOS and `src/wgpu_backend/` on the other systems.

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

/// The quality settings of the renderer. The app lowers them on a slow Mac: first the
/// shadows, then the render scale (docs/engine/render3d.md, "Quality").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// The size of the 3D render relative to the output, from 0.25 to 1. A render scale
    /// below 1 draws the scene pass into the top-left part of the render targets (the render
    /// area), and an upscale pass (or the tone-map pass) samples the render area into the
    /// output.
    pub render_scale: f32,
    /// Samples per pixel: 1 or 4. The renderer uses 1 if the GPU has no 4× MSAA.
    pub msaa_samples: u32,
    pub shadows: ShadowQuality,
    /// The screen-space occlusion of the indirect light: the darker contact of objects,
    /// shelf backs, and crevices, finer than the baked light (docs/engine/render3d.md,
    /// "Screen-space occlusion"). The baked light holds the occlusion of shapes of 10 cm and
    /// more. The screen-space occlusion adds the finer contact: the foot of a chair, the gap
    /// between a book and the shelf above it, the back corners of a bay, the edge of a rug.
    /// It multiplies the indirect light only: the baked light (with the light of the lamps)
    /// and the reflections of the environment probe and the reflection probes. The direct
    /// sun keeps its baked shadow; with [`Settings::fine_detail`], it also takes the
    /// screen-space shadow of the sun. The adaptive quality turns it off after the shadows
    /// and before the render scale falls.
    pub ambient_occlusion: bool,
    /// The fine detail of the full quality: the large-scale variation of the materials and
    /// the screen-space shadow of the sun (docs/engine/render3d.md, "Variation" and "Screen-space
    /// occlusion"). The adaptive quality turns it off first, with the lens.
    pub fine_detail: bool,
    /// The occlusion culling of the models and the books behind the walls (docs/engine/render3d.md,
    /// "Occlusion culling"). It does not change the picture: a render with and without it
    /// differs by at most 1 of 255 in a few pixels, as two renders without it do. On by
    /// default.
    pub occlusion_culling: bool,
    /// The lamps that a frame lights directly, at most [`MAX_LAMPS`]: the nearest to the
    /// camera (docs/engine/render3d.md, "Lamps"). With the baked light they add their highlights.
    /// The lowest level of the adaptive quality takes 4.
    pub max_lamps: u32,
    /// The factor of the HDR colour in the tone-map pass, before the curve of `tone_map`.
    pub exposure: f32,
    /// How much the exposure follows the room of the camera, from 0 (one exposure for the
    /// whole scene) to 1 (each room exposed for its own light level). It needs the baked
    /// light and `Scene::interior` (docs/engine/render3d.md, "Exposure").
    pub room_metering: f32,
    /// How much the exposure follows the picture itself, from 0 to 1: a camera that meters
    /// what it sees, centre-weighted, so that the mean of the view comes to `view_key`
    /// (docs/engine/render3d.md, "Exposure"). Each sample of the metering is clamped, so that
    /// a burnt-out window does not count more than white. A close view of a dark bay, a view
    /// into a dim room, and the book in the hand at dusk are then exposed for what they
    /// show, as an automatic exposure does it. 0: off.
    pub view_metering: f32,
    /// The centre-weighted geometric mean of the linear luminance that the view metering
    /// aims at.
    pub view_key: f32,
    pub tone_map: ToneMap,
    /// The look of the picture after the exposure: contrast, colour, white balance, vignette,
    /// and grain (docs/engine/render3d.md, "Tone map"). The default changes nothing. The white
    /// balance and the vignette come before the curve; the saturation of the shadows, the
    /// saturation, the contrast, and the grain after it. The grain is fixed on the output
    /// pixels and does not move from frame to frame. The lens comes after the tone map.
    pub grade: Grade,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grade {
    /// The power of the tone-mapped value (1: none; above 1: more contrast).
    pub contrast: f32,
    /// The saturation around the luminance (1: none).
    pub saturation: f32,
    /// The saturation of the darkest tones, from 0 (grey) to 1 (none): the shadows of a
    /// photograph are less saturated than its middle tones, so that a dark corner of a warm
    /// room stays a neutral warm, not orange or olive. It fades out from a tone-mapped
    /// luminance of 0 to 0.12.
    pub shadow_saturation: f32,
    /// The factors of the linear colour before the tone map.
    pub white_balance: [f32; 3],
    /// The darkening of the corners, from 0 (none) to 1.
    pub vignette: f32,
    /// The strength of a fixed sensor grain (0: none; 0.03 is faint).
    pub grain: f32,
    /// The glow of the bright parts, as the glass of a lens spreads them (0: none; 0.1 is
    /// soft). See docs/engine/render3d.md, "Lens".
    pub bloom: f32,
    /// The lateral chromatic aberration: red is this much larger than green at the corners,
    /// and blue this much smaller (0: none; 0.001 is faint). Where the fringe is less than a
    /// third of a pixel (the middle of the frame), the lens pass takes one sample of the
    /// picture.
    pub chromatic_aberration: f32,
    /// A barrel distortion: the picture at the corners moves this much outward relative to
    /// the middle (0: none; 0.02 is slight). The picture zooms in so that the corners stay.
    pub distortion: f32,
    /// The softness of a real lens, in output pixels (0: none; 0.5 is slight): the lens pass
    /// takes four samples this far apart, so that an edge spreads over about two pixels as
    /// in a photograph, not one as in a render. It works only at the full render scale:
    /// below it, the cubic upscale is soft enough.
    pub softness: f32,
}

impl Grade {
    /// True if the frame has a lens pass: the bloom, the chromatic aberration, the
    /// distortion, or the softness is above 0 (docs/engine/render3d.md, "Lens"). At a render
    /// scale below 1, the lens pass replaces the upscale pass (the same cubic samples), so
    /// there it costs only the bloom chain. At the full render scale it is a pass of its own.
    /// The adaptive quality turns the lens off first, and it stays off at every lower level.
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
    /// 16 filtered taps on a Poisson disc, with a comparison sampler: soft edges. The
    /// surfaces with a baked light take 4 filtered taps on the corners of a square as wide as
    /// the disc, and the 16 taps of the disc only where the 4 disagree (the edge of a shadow).
    #[default]
    Soft,
    /// One filtered tap: hard edges, cheaper.
    Hard,
    /// No shadows: the sun lights everything that faces it. With the baked light, the
    /// baked visibility of the sun stays.
    Off,
}

/// An RGBA8 image in sRGB, rows from the top: the result of an offscreen render.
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
