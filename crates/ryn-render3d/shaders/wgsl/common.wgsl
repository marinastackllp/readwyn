// The shared types and functions of the WGSL shaders of the wgpu renderer (Linux): the
// translation of shaders/common.h (docs/engine/render3d.md, "Linux"). The renderer puts this
// file in front of each shader file, so each file has these declarations.
//
// The derivatives and the samples with implicit derivatives run in non-uniform control
// flow, as in the Metal shaders. The derivatives of a quad stay defined there on every GPU
// that the renderer supports.
diagnostic(off, derivative_uniformity);

const PI: f32 = 3.14159265358979;
const HALF_PI: f32 = 1.57079632679490;

const MAX_LAMPS: u32 = 8u;
// The baked light samples of one book (docs/engine/render3d.md, "Baked light").
const BOOK_LIGHT_SAMPLES: u32 = 8u;

// The grid of the irradiance probes: the first probe and the spacing (w), and the number
// of probes along each axis.
struct ProbeGrid {
  origin: vec4<f32>,
  dims: vec4<u32>,
}

// FrameUniforms of src/gpu.rs (336 bytes).
struct FrameUniforms {
  view_proj: mat4x4<f32>,
  sun_view_proj: mat4x4<f32>,
  camera_position: vec4<f32>,
  sun_direction: vec4<f32>, // w: 1 if there is a sun
  sun_color: vec4<f32>,
  ambient: vec4<f32>,       // w: 1 if the cube maps give the indirect light
  shadow: vec4<f32>,        // x: filter, y: texel size, z: normal offset, w: depth bias
  env: vec4<f32>,           // x: intensity, y: last prefiltered mip, z: lamp count, w: exposure
  gi: vec4<f32>,            // x: baked, y: the weight of the baked light, z: the fine detail
  probes: ProbeGrid,
  ao: vec4<f32>,            // x: strength (0: off), y: occlusion pixels per render pixel, z, w: a and b of the depth
  ao_area: vec4<f32>,       // xy: the size of the occlusion area in pixels
  refl: vec4<f32>,          // xyz: the origin of the grid of the reflection probes, w: its cell (0: off)
  refl_dims: vec4<f32>,     // x: the last mip of the reflection probes, yzw: the cells of the grid
}

// A reflection probe (docs/engine/render3d.md, "Reflection probes").
struct ReflProbe {
  capture: vec4<f32>, // w: 1 when its cube map is drawn
  lo: vec4<f32>,
  hi: vec4<f32>,
}

struct MaterialUniforms {
  base_color: vec4<f32>,
  emissive: vec4<f32>, // w: the large-scale variation
  params: vec4<f32>,   // roughness, metalness, normal scale, light-map intensity
  maps: vec4<u32>,     // has normal map, has light map, double sided, lighting (0 none, 1 baked map, 2 probes)
  kinds: vec4<u32>,    // has ORM map, view panorama, planks, decal
  extra: vec4<f32>,    // bevel radius, alpha cutoff, panorama turn, plank tone spread (or panorama lift)
  planks: vec4<f32>,   // width, shortest, longest, texture size; of a window view: x the pull
}

struct Lamp {
  position_range: vec4<f32>,
  color: vec4<f32>,     // w: 0 point, 1 spot
  direction: vec4<f32>, // w: cosine of the outer angle
  params: vec4<f32>,    // x: cosine of the inner angle
}

struct Lamps {
  l: array<Lamp, 8>,
}

// BookDraw of src/gpu.rs (112 bytes). The packed fields of the Rust struct are scalars here,
// so that the uniform layout of WGSL keeps the offsets of the Rust struct.
struct BookDraw {
  hidden: array<vec4<u32>, 2>,
  hidden_count: u32,
  cover: u32,
  moved: u32,
  mesh: u32,
  list: u32,
  hand: f32,
  light_shift_x: f32,
  light_shift_y: f32,
  light_shift_z: f32,
  open: f32,
  page: u32,
  share: f32,
  under_u: vec4<f32>,
  under_v: vec4<f32>,
}

struct BookUniforms {
  accent: vec4<f32>,
  // x: where the spine images begin to fade into the far colour, y: where they end (m)
  spine: vec4<f32>,
}

struct PostUniforms {
  params: vec4<f32>, // x: exposure, y: curve (0 neutral, 1 ACES, 2 AgX), zw: render area
  grade: vec4<f32>,  // x: contrast, y: saturation, z: vignette, w: grain
  white: vec4<f32>,  // rgb: white balance, w: aspect ratio
  lens: vec4<f32>,   // x: bloom, y: chromatic aberration, z: distortion, w: zoom of the distortion
  bloom: vec4<f32>,  // xy: the area of the source (0 to 1), zw: the size of a source texel (uv)
  tone: vec4<f32>,   // x: shadow saturation, y: lens softness (pixels), z: 1 for a bilinear upscale
}

struct FilterUniforms {
  params: vec4<f32>, // x: face, y: roughness, z: source face size, w: source mip count
}

struct FullscreenOut {
  @builtin(position) position: vec4<f32>,
  @location(0) uv: vec2<f32>,
}

// One triangle that covers the target. `uv` is (0, 0) at the top left.
@vertex
fn fullscreen_vertex(@builtin(vertex_index) vid: u32) -> FullscreenOut {
  let p = vec2<f32>(f32((vid << 1u) & 2u), f32(vid & 2u));
  var out: FullscreenOut;
  out.position = vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
  out.uv = vec2<f32>(p.x, 1.0 - p.y);
  return out;
}

fn quat_rotate(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
  let t = 2.0 * cross(q.xyz, v);
  return v + q.w * t + cross(q.xyz, t);
}

fn luminance(c: vec3<f32>) -> f32 {
  return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

// The occlusion of the light that bounces between the surfaces of a crevice: brighter
// surfaces lose less light (Jimenez et al. 2016, the fit of the multiple bounces).
fn ao_multi_bounce(v: f32, albedo: vec3<f32>) -> vec3<f32> {
  let a = 2.0404 * albedo - 0.3324;
  let b = -4.7951 * albedo + 0.6417;
  let c = 2.7552 * albedo + 0.6903;
  return max(vec3<f32>(v), ((v * a + b) * v + c) * v);
}

// The baked light of a point is the irradiance on its geometric surface: a normal turned
// away from the geometric normal `gn` receives less.
fn bent_light(n: vec3<f32>, gn: vec3<f32>) -> f32 {
  return saturate(0.35 + 0.65 * dot(n, gn));
}

fn d_ggx(n_dot_h: f32, a: f32) -> f32 {
  let a2 = a * a;
  let d = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
  return a2 / (PI * d * d);
}

fn v_smith_ggx(n_dot_v: f32, n_dot_l: f32, a: f32) -> f32 {
  let a2 = a * a;
  let gv = n_dot_l * sqrt(n_dot_v * n_dot_v * (1.0 - a2) + a2);
  let gl = n_dot_v * sqrt(n_dot_l * n_dot_l * (1.0 - a2) + a2);
  return 0.5 / max(gv + gl, 1e-5);
}

fn f_schlick(f0: vec3<f32>, v_dot_h: f32) -> vec3<f32> {
  return f0 + (1.0 - f0) * pow(1.0 - v_dot_h, 5.0);
}

// The light that one light of `irradiance` from direction `l` reflects toward `v`.
fn direct_light(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, irradiance: vec3<f32>,
                diffuse_color: vec3<f32>, f0: vec3<f32>, a: f32) -> vec3<f32> {
  let n_dot_l = dot(n, l);
  if (n_dot_l <= 0.0) {
    return vec3<f32>(0.0);
  }
  let h = normalize(v + l);
  let n_dot_v = max(dot(n, v), 1e-4);
  let n_dot_h = saturate(dot(n, h));
  let v_dot_h = saturate(dot(v, h));
  let specular = f_schlick(f0, v_dot_h) * d_ggx(n_dot_h, a) * v_smith_ggx(n_dot_v, n_dot_l, a);
  return (diffuse_color / PI + specular) * irradiance * n_dot_l;
}

// The split-sum factors of the specular environment light, by the analytic fit of Karis
// ("Physically Based Shading on Mobile").
fn env_brdf(roughness: f32, n_dot_v: f32) -> vec2<f32> {
  let c0 = vec4<f32>(-1.0, -0.0275, -0.572, 0.022);
  let c1 = vec4<f32>(1.0, 0.0425, 1.04, -0.04);
  let r = roughness * c0 + c1;
  let a004 = min(r.x * r.x, exp2(-9.28 * n_dot_v)) * r.x + r.y;
  return vec2<f32>(-1.04, 1.04) * a004 + r.zw;
}

const POISSON16 = array<vec2<f32>, 16>(
    vec2<f32>(-0.94201624, -0.39906216), vec2<f32>(0.94558609, -0.76890725),
    vec2<f32>(-0.09418410, -0.92938870), vec2<f32>(0.34495938, 0.29387760),
    vec2<f32>(-0.91588581, 0.45771432), vec2<f32>(-0.81544232, -0.87912464),
    vec2<f32>(-0.38277543, 0.27676845), vec2<f32>(0.97484398, 0.75648379),
    vec2<f32>(0.44323325, -0.97511554), vec2<f32>(0.53742981, -0.47373420),
    vec2<f32>(-0.26496911, -0.41893023), vec2<f32>(0.79197514, 0.19090188),
    vec2<f32>(-0.24188840, 0.99706507), vec2<f32>(-0.81409955, 0.91437590),
    vec2<f32>(0.19984126, 0.78641367), vec2<f32>(0.14383161, -0.14100790));

// The direction of the texel at `uv` (v = 0 at the top row) of a face of a cube map, in the
// face order of Metal and of wgpu: +x, -x, +y, -y, +z, -z.
fn cube_direction(face: i32, uv: vec2<f32>) -> vec3<f32> {
  let sc = uv.x * 2.0 - 1.0;
  let tc = uv.y * 2.0 - 1.0;
  switch (face) {
    case 0: { return normalize(vec3<f32>(1.0, -tc, -sc)); }
    case 1: { return normalize(vec3<f32>(-1.0, -tc, sc)); }
    case 2: { return normalize(vec3<f32>(sc, 1.0, tc)); }
    case 3: { return normalize(vec3<f32>(sc, -1.0, -tc)); }
    case 4: { return normalize(vec3<f32>(sc, -tc, 1.0)); }
    default: { return normalize(vec3<f32>(-sc, -tc, -1.0)); }
  }
}

// A half-float RGBA value of a storage buffer (two words, as `half4` of the Metal shaders).
fn half4_of(v: vec2<u32>) -> vec4<f32> {
  return vec4<f32>(unpack2x16float(v.x), unpack2x16float(v.y));
}

fn half_at(words: u32, i: u32) -> f32 {
  let pair = unpack2x16float(words);
  return select(pair.x, pair.y, (i & 1u) != 0u);
}
