//! The data that the CPU gives the shaders. Each struct has the layout of the struct of the
//! same name without `Gpu` in `shaders/common.h` (`AoUniforms`: `shaders/ao.metal`); the tests
//! at the end check the sizes.

use crate::math::Mat4;

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct MeshVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub uv2: [f32; 2],
    pub color: [u8; 4],
    /// The tint of the base colour: rgb × 2 / 255.
    pub tint: [u8; 4],
    /// The rounded edges: the place in the face (a, b) and the size of the face (metres).
    pub edge: [f32; 4],
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct FrameUniforms {
    pub view_proj: Mat4,
    pub sun_view_proj: Mat4,
    /// xyz: the camera position.
    pub camera_position: [f32; 4],
    /// xyz: toward the sun; w: 1 if there is a sun.
    pub sun_direction: [f32; 4],
    /// rgb: colour × intensity.
    pub sun_color: [f32; 4],
    /// rgb: flat indirect light; w: 1 if the cube maps give the indirect light.
    pub ambient: [f32; 4],
    /// x: filter (0 off, 1 hard, 2 soft); y: texel size; z: normal offset (m); w: depth bias.
    pub shadow: [f32; 4],
    /// x: environment intensity; y: the last mip of the prefiltered map; z: lamp count;
    /// w: the exposure of the picture (0 in the passes of the environment).
    pub env: [f32; 4],
    /// x: 1 if the light is baked; y: the weight of the baked light while it fades in.
    pub gi: [f32; 4],
    pub probes: ProbeGridGpu,
    /// The screen-space occlusion: x: strength (0: off); y: occlusion pixels per render
    /// pixel; z, w: a and b of the depth (distance = b / (depth + a)).
    pub ao: [f32; 4],
    /// xy: the size of the occlusion area in pixels.
    pub ao_area: [f32; 4],
    /// The grid of the reflection probes: xyz its origin, w the size of a cell (0: no
    /// reflection probes in this pass).
    pub refl: [f32; 4],
    /// x: the last mip of the reflection probes; yzw: the cells of the grid along x, y, z.
    pub refl_dims: [f32; 4],
}

/// One reflection probe on the GPU (`ReflProbe` in `shaders/common.h`).
#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct ReflProbeGpu {
    /// xyz: the capture point; w: 1 when its cube map is drawn.
    pub capture: [f32; 4],
    pub min: [f32; 4],
    pub max: [f32; 4],
}

/// The values of the passes of the screen-space occlusion (`AoUniforms` in
/// `shaders/ao.metal`).
#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct AoUniforms {
    /// x: 1 / proj[0][0]; y: 1 / proj[1][1]; z, w: a and b of the depth.
    pub proj: [f32; 4],
    /// xy: the size of the occlusion area in pixels; zw: 1 / that size.
    pub area: [f32; 4],
    /// x: the radius (m); y: the largest radius in pixels; z: pixels per metre at 1 m;
    /// w: the part of the radius over which a sample fades out.
    pub params: [f32; 4],
    /// x, y: the distances over which the occlusion fades out; z: the vertical shift of the
    /// lens.
    pub fade: [f32; 4],
    /// xyz: toward the sun in view space; w: 1 if the frame has a sun (the screen-space
    /// shadow of the sun).
    pub sun: [f32; 4],
}

/// The grid of the irradiance probes (`ProbeGrid` in `shaders/common.h`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ProbeGridGpu {
    /// xyz: the first probe; w: the spacing.
    pub origin: [f32; 4],
    /// The probes along x, y, and z; 0: no probes.
    pub dims: [u32; 4],
}

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct MaterialUniforms {
    pub base_color: [f32; 4],
    pub emissive: [f32; 4],
    /// roughness, metalness, normal scale, light-map intensity.
    pub params: [f32; 4],
    /// Has a normal map, has a light map, double sided, baked lighting (0 none, 1 the baked
    /// light map, 2 the probes).
    pub maps: [u32; 4],
    /// Has an ORM map, the emissive map is a view panorama, the texture coordinates lay
    /// planks, a decal.
    pub kinds: [u32; 4],
    /// The bevel radius (m), the alpha cutoff (0: none), the turn of the panorama, the tone
    /// spread of the planks.
    pub extra: [f32; 4],
    /// The planks: width, shortest, longest (m), the size of the textures (m).
    pub planks: [f32; 4],
}

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct GpuLamp {
    /// xyz: position; w: range.
    pub position_range: [f32; 4],
    /// rgb: colour × intensity; w: 0 point, 1 spot.
    pub color: [f32; 4],
    /// xyz: the direction of the cone; w: cosine of the outer angle.
    pub direction: [f32; 4],
    /// x: cosine of the inner angle.
    pub params: [f32; 4],
}

pub fn gpu_lamp(lamp: &crate::Lamp) -> GpuLamp {
    use crate::{LampKind, math::Vec3};
    let mut gpu = GpuLamp::default();
    {
        let p = lamp.position;
        let c = lamp.color.map(|v| v * lamp.intensity);
        gpu.position_range = [p[0], p[1], p[2], lamp.range.max(0.01)];
        match lamp.kind {
            LampKind::Point => gpu.color = [c[0], c[1], c[2], 0.0],
            LampKind::Spot {
                direction,
                inner_angle,
                outer_angle,
            } => {
                let d = Vec3::from(direction).normalize();
                gpu.color = [c[0], c[1], c[2], 1.0];
                gpu.direction = [d.x, d.y, d.z, outer_angle.cos()];
                gpu.params = [inner_angle.min(outer_angle - 1e-3).cos(), 0.0, 0.0, 0.0];
            }
        }
    }
    gpu
}

/// The books that a draw of the book instances hides: the moved books.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct BookDraw {
    pub hidden: [u32; 8],
    pub hidden_count: u32,
    /// 1: the front of the drawn book (+x) shows the cover texture.
    pub cover: u32,
    /// 1: a moved book: the probes light it.
    pub moved: u32,
    /// 1: the modelled mesh of the book (docs/engine/render3d.md, "The book mesh"); 0: the box.
    pub mesh: u32,
    /// 1: the instance of a vertex is the index of its book in the list of the visible books
    /// (`BOOK_LIST`, docs/engine/render3d.md, "Occlusion culling"); 0: the index of the book.
    pub list: u32,
    /// A moved book: how far it is in the hand (0 to 1), and the shift of the point where
    /// its light is sampled (`MovedBook::in_hand`).
    pub hand: f32,
    pub light_shift: [f32; 3],
    /// A moved book: the angle of its front board, opened about the joint beside the spine
    /// (docs/engine/render3d.md, "The open book"); 0 is closed.
    pub open: f32,
    /// A moved book: what the leaves of the open book show from `TEX_PAGE`
    /// (docs/engine/render3d.md, "The open book"): 1 the first printed page; 2 the pages of the
    /// reader, the right page in the right half, plus 4 if the left half has a page.
    pub page: u32,
    /// A moved book with the pages of the reader: the share of the page block read.
    pub share: f32,
    /// A moved book that lies on a surface with a light map: the light-map coordinates of
    /// the point (x, y, z) are (under_u · (x, z, 1), under_v · (x, z, 1)); `under_u.w` is the
    /// height of the surface, `under_v.w` the share of its light (0: the probes).
    pub under_u: [f32; 4],
    pub under_v: [f32; 4],
}

impl BookDraw {
    /// A draw that hides no book and shows no cover.
    pub const PLAIN: BookDraw = BookDraw {
        hidden: [u32::MAX; 8],
        hidden_count: 0,
        cover: 0,
        moved: 0,
        mesh: 0,
        list: 0,
        hand: 0.0,
        light_shift: [0.0; 3],
        open: 0.0,
        page: 0,
        share: 0.0,
        under_u: [0.0; 4],
        under_v: [0.0; 4],
    };
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct BookUniforms {
    /// rgb: the accent colour of the slips, linear.
    pub accent: [f32; 4],
    /// x: the distance in metres where the spine images begin to fade into the far colour
    /// of their books; y: where they end, `SpineAtlasConfig::max_distance` (docs/engine/render3d.md,
    /// "The spine image atlas").
    pub spine: [f32; 4],
}

/// The fade of the spine images of [`BookUniforms::spine`]: over the last metre before the
/// largest distance of the atlas.
pub(crate) fn spine_fade(max_distance: f32) -> [f32; 4] {
    [
        (max_distance - 1.0).max(0.0),
        max_distance.max(1e-3),
        0.0,
        0.0,
    ]
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct PostUniforms {
    /// x: exposure; y: curve (0 neutral, 1 ACES, 2 AgX); zw: the render area.
    pub params: [f32; 4],
    /// x: contrast; y: saturation; z: vignette; w: grain.
    pub grade: [f32; 4],
    /// rgb: the white balance; w: the aspect ratio of the picture.
    pub white: [f32; 4],
    /// x: bloom; y: chromatic aberration; z: distortion; w: the zoom that keeps the corners
    /// of the distorted picture in the frame.
    pub lens: [f32; 4],
    /// xy: the area of the source of a bloom pass (0 to 1); zw: the size of a texel of the
    /// source in texture coordinates.
    pub bloom: [f32; 4],
    /// x: the saturation of the darkest tones; y: the softness of the lens in output pixels.
    pub tone: [f32; 4],
}

/// The values of a pass that filters the environment cube map.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct FilterUniforms {
    /// x: face; y: roughness; z: size of a face of the source; w: mip count of the source.
    pub params: [f32; 4],
}

#[cfg(test)]
#[path = "gpu_tests.rs"]
mod tests;
