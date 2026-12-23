//! Each struct has the layout of the struct of the same name without `Gpu` in `shaders/common.h`
//! (`AoUniforms`: `shaders/ao.metal`).

use crate::math::Mat4;

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct MeshVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub uv2: [f32; 2],
    pub color: [u8; 4],
    /// The factor of the base colour is rgb × 2 / 255.
    pub tint: [u8; 4],
    /// The place in the face (a, b), then the size of the face, in metres.
    pub edge: [f32; 4],
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct FrameUniforms {
    pub view_proj: Mat4,
    pub sun_view_proj: Mat4,
    pub camera_position: [f32; 4],
    /// xyz: toward the sun; w: 1 if there is a sun.
    pub sun_direction: [f32; 4],
    pub sun_color: [f32; 4],
    /// w: 1 if the cube maps give the indirect light.
    pub ambient: [f32; 4],
    /// x: filter (0 off, 1 hard, 2 soft); y: texel size; z: normal offset (m); w: depth bias.
    pub shadow: [f32; 4],
    /// x: intensity; y: the last mip of the prefiltered map; z: lamp count; w: exposure (0 in the
    /// passes of the environment).
    pub env: [f32; 4],
    pub gi: [f32; 4],
    pub probes: ProbeGridGpu,
    /// x: strength (0: off); y: occlusion pixels per render pixel; z, w: a and b of the depth
    /// (distance = b / (depth + a)).
    pub ao: [f32; 4],
    /// xy: in pixels of the occlusion.
    pub ao_area: [f32; 4],
    /// xyz: the origin of the grid; w: the size of a cell (0: no reflection probes in this pass).
    pub refl: [f32; 4],
    /// x: the last mip; yzw: the cells of the grid along x, y, z.
    pub refl_dims: [f32; 4],
}

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct ReflProbeGpu {
    /// w: 1 when its cube map is drawn.
    pub capture: [f32; 4],
    pub min: [f32; 4],
    pub max: [f32; 4],
}

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct AoUniforms {
    /// x: 1 / proj[0][0]; y: 1 / proj[1][1]; z, w: a and b of the depth.
    pub proj: [f32; 4],
    /// xy: the size in pixels; zw: 1 / that size.
    pub area: [f32; 4],
    /// x: the radius (m); y: the largest radius in pixels; z: pixels per metre at 1 m; w: the part
    /// of the radius over which a sample fades out.
    pub params: [f32; 4],
    /// x, y: the distances over which the occlusion fades out; z: the vertical shift of the lens.
    pub fade: [f32; 4],
    /// xyz: toward the sun in view space; w: 1 if the frame has a sun.
    pub sun: [f32; 4],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ProbeGridGpu {
    /// xyz: the first probe; w: the spacing.
    pub origin: [f32; 4],
    pub dims: [u32; 4],
}

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct MaterialUniforms {
    pub base_color: [f32; 4],
    pub emissive: [f32; 4],
    /// Roughness, metalness, normal scale, light-map intensity.
    pub params: [f32; 4],
    /// Has a normal map, has a light map, double sided, baked lighting (0 none, 1 the light map, 2
    /// the probes).
    pub maps: [u32; 4],
    /// Has an ORM map, the emissive map is a view panorama, planks, a decal.
    pub kinds: [u32; 4],
    /// The bevel radius (m), the alpha cutoff (0: none), the turn of the panorama, the tone spread
    /// of the planks.
    pub extra: [f32; 4],
    /// Width, shortest, longest, the size of the textures (m).
    pub planks: [f32; 4],
}

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct GpuLamp {
    pub position_range: [f32; 4],
    pub color: [f32; 4],
    pub direction: [f32; 4],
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

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct BookDraw {
    pub hidden: [u32; 8],
    pub hidden_count: u32,
    pub cover: u32,
    pub moved: u32,
    pub mesh: u32,
    /// 1: an instance is an index into the list of the visible books (`BOOK_LIST`); 0: the index of
    /// the book.
    pub list: u32,
    pub hand: f32,
    pub light_shift: [f32; 3],
    pub open: f32,
    pub page: u32,
    pub share: f32,
    /// For a moved book on a surface with a light map: the light-map coordinates of (x, y, z) are
    /// (under_u · (x, z, 1), under_v · (x, z, 1)). `under_u.w` is the height of the surface,
    /// `under_v.w` the share of its light (0: the probes).
    pub under_u: [f32; 4],
    pub under_v: [f32; 4],
}

impl BookDraw {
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
    pub accent: [f32; 4],
    pub spine: [f32; 4],
}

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
    /// x: bloom; y: chromatic aberration; z: distortion; w: the zoom that keeps the corners of the
    /// distorted picture in the frame.
    pub lens: [f32; 4],
    /// xy: the area of the source (0 to 1); zw: the size of a source texel in texture coordinates.
    pub bloom: [f32; 4],
    /// x: the saturation of the darkest tones; y: the softness of the lens in output pixels.
    pub tone: [f32; 4],
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct FilterUniforms {
    /// x: face; y: roughness; z: size of a face of the source; w: mip count of the source.
    pub params: [f32; 4],
}

#[cfg(test)]
#[path = "gpu_tests.rs"]
mod tests;
