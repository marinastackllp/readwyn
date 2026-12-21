// The mipmaps of a texture (docs/engine/render3d.md, "Linux"): wgpu has no counterpart of the blit
// of Metal that makes them. Each level is the box filter of the level above it: one
// bilinear sample at the middle of each 2 × 2 block. An sRGB texture is filtered in linear
// light: the views of the passes have the sRGB format.

@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var s_linear: sampler;

struct MipOut {
  @builtin(position) position: vec4<f32>,
  @location(0) uv: vec2<f32>,
}

@vertex
fn mip_vertex(@builtin(vertex_index) vid: u32) -> MipOut {
  let p = vec2<f32>(f32((vid << 1u) & 2u), f32(vid & 2u));
  var out: MipOut;
  out.position = vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
  out.uv = vec2<f32>(p.x, 1.0 - p.y);
  return out;
}

@fragment
fn mip_fragment(in: MipOut) -> @location(0) vec4<f32> {
  return textureSampleLevel(source, s_linear, in.uv, 0.0);
}
