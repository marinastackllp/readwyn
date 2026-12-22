// The scene passes: static meshes, the instanced books, the markers, the contact shadows,
// the decals, their shadow-map passes, and the depth of the screen-space occlusion. The
// translation of shaders/scene.metal and of the lighting of shaders/common.h
// (docs/engine/render3d.md, "Passes" and "Linux").
//
// One pipeline layout serves every pipeline of this file (src/wgpu_backend/gpu.rs,
// `SceneLayouts`): group 0 the values of the pass, group 1 the material and its textures,
// group 2 the geometry of the draw.

@group(0) @binding(0) var<uniform> frame: FrameUniforms;
@group(0) @binding(1) var<uniform> lamps: Lamps;
@group(0) @binding(2) var shadow_map: texture_depth_2d;
@group(0) @binding(3) var prefiltered: texture_cube<f32>;
@group(0) @binding(4) var irradiance: texture_cube<f32>;
@group(0) @binding(5) var refl_cubes: texture_cube_array<f32>;
@group(0) @binding(6) var refl_grid: texture_3d<u32>;
@group(0) @binding(7) var<storage, read> refl_probes: array<ReflProbe>;
@group(0) @binding(8) var spine_atlas: texture_2d<f32>;
@group(0) @binding(9) var noise_map: texture_2d<f32>;
@group(0) @binding(10) var ao_map: texture_2d<f32>;
@group(0) @binding(11) var<storage, read> book_light_data: array<vec2<u32>>;
@group(0) @binding(12) var<storage, read> probe_data: array<vec2<u32>>;
@group(0) @binding(13) var<uniform> book_u: BookUniforms;
// filter::linear, mip_filter::linear, address::repeat, max_anisotropy(8).
@group(0) @binding(14) var s_aniso8: sampler;
// The same with max_anisotropy(2).
@group(0) @binding(15) var s_aniso2: sampler;
// filter::linear, mip_filter::linear, address::repeat.
@group(0) @binding(16) var s_repeat: sampler;
// filter::linear, address::clamp_to_edge, no mipmaps (level 0).
@group(0) @binding(17) var s_clamp: sampler;
// filter::nearest, address::clamp_to_edge.
@group(0) @binding(18) var s_nearest: sampler;
// The comparison of the shadow map: linear, clamp_to_edge, less_equal.
@group(0) @binding(19) var s_shadow: sampler_comparison;
// The cube maps: filter::linear, mip_filter::linear.
@group(0) @binding(20) var s_cube: sampler;
// filter::linear, mip_filter::linear, address::clamp_to_edge, max_anisotropy(4).
@group(0) @binding(21) var s_clamp_aniso4: sampler;
// filter::linear, mip_filter::linear, address::clamp_to_edge.
@group(0) @binding(22) var s_clamp_mip: sampler;
// The spine image atlas (docs/engine/render3d.md, "The spine image atlas").
@group(0) @binding(23) var spine_images: texture_2d<f32>;

@group(1) @binding(0) var<uniform> material: MaterialUniforms;
@group(1) @binding(1) var base_map: texture_2d<f32>;
@group(1) @binding(2) var normal_map: texture_2d<f32>;
@group(1) @binding(3) var emissive_map: texture_2d<f32>;
@group(1) @binding(4) var light_map: texture_2d<f32>;
@group(1) @binding(5) var orm_map: texture_2d<f32>;
@group(1) @binding(6) var cover_map: texture_2d<f32>;
@group(1) @binding(7) var page_map: texture_2d<f32>;

// BookMeshVertex of src/book_mesh.rs (64 bytes): the position in mm is anchor × size +
// (dot(x, s), dot(y, s), dot(z, s)) for the shape s of the book.
struct BookMeshVertex {
  ax: f32, ay: f32, az: f32,
  face: u32, // the face of the box (0 to 5) + the part × 8
  x: vec4<f32>,
  y: vec4<f32>,
  z: vec4<f32>,
}

// Binding 0 of the geometry group is free: the meshes read their vertices as attributes
// (`MeshIn`).
// BookInstance of src/scene.rs: six vec4 for each book.
@group(2) @binding(1) var<storage, read> books: array<vec4<f32>>;
@group(2) @binding(2) var<uniform> draw: BookDraw;
@group(2) @binding(3) var<storage, read> markers: array<u32>;
// One half float for each book.
@group(2) @binding(4) var<storage, read> contacts: array<u32>;
@group(2) @binding(5) var<storage, read> book_mesh: array<BookMeshVertex>;
@group(2) @binding(6) var<storage, read> book_list: array<u32>;

// A book instance, read from six aligned vec4 loads.
struct Book {
  position: vec3<f32>,
  occlusion: f32,
  rotation: vec4<f32>,
  size: vec3<f32>,
  roughness: f32,
  color: vec3<f32>,
  style: u32,
  band_color: vec3<f32>,
  flags: u32,
  atlas_rect: vec4<f32>,
}

fn book_at(i: u32) -> Book {
  let r0 = books[i * 6u];
  let r1 = books[i * 6u + 1u];
  let r2 = books[i * 6u + 2u];
  let r3 = books[i * 6u + 3u];
  let r4 = books[i * 6u + 4u];
  var b: Book;
  b.position = r0.xyz;
  b.occlusion = r0.w;
  b.rotation = r1;
  b.size = r2.xyz;
  b.roughness = r2.w;
  b.color = r3.xyz;
  b.style = bitcast<u32>(r3.w);
  b.band_color = r4.xyz;
  b.flags = bitcast<u32>(r4.w);
  b.atlas_rect = books[i * 6u + 5u];
  return b;
}

fn draw_light_shift() -> vec3<f32> {
  return vec3<f32>(draw.light_shift_x, draw.light_shift_y, draw.light_shift_z);
}

// ---------------------------------------------------------------------------------------
// The lighting (shaders/common.h).

struct SurfaceParams {
  position: vec3<f32>,
  normal: vec3<f32>,
  albedo: vec3<f32>,
  roughness: f32,
  metalness: f32,
  emissive: vec3<f32>,
  occlusion: vec3<f32>,
  light_map: vec3<f32>,
  has_light_map: bool,
  baked: bool,
  baked_light: vec3<f32>,
  sun_visibility: f32,
  baked_lamps: bool,
  fast_shadow: bool,
  sun_known: bool,
  ssao: f32,
  sun_contact: f32,
  reflection: f32,
  local: bool,
  local_specular: vec3<f32>,
  local_irradiance: f32,
}

fn surface_defaults() -> SurfaceParams {
  var s: SurfaceParams;
  s.position = vec3<f32>(0.0);
  s.normal = vec3<f32>(0.0, 1.0, 0.0);
  s.albedo = vec3<f32>(0.0);
  s.roughness = 1.0;
  s.metalness = 0.0;
  s.emissive = vec3<f32>(0.0);
  s.occlusion = vec3<f32>(1.0);
  s.light_map = vec3<f32>(0.0);
  s.has_light_map = false;
  s.baked = false;
  s.baked_light = vec3<f32>(0.0);
  s.sun_visibility = 1.0;
  s.baked_lamps = false;
  s.fast_shadow = false;
  s.sun_known = false;
  s.ssao = 1.0;
  s.sun_contact = 1.0;
  s.reflection = 1.0;
  s.local = false;
  s.local_specular = vec3<f32>(0.0);
  s.local_irradiance = 0.0;
  return s;
}

// The screen-space occlusion at the fragment `pos`: the blurred occlusion of the
// half-resolution pass, upsampled with the weights of the four nearest texels by their
// distance.
fn ssao_apply(sp: ptr<function, SurfaceParams>, pos: vec4<f32>) {
  if (frame.ao.x <= 0.0) {
    return;
  }
  let size = vec2<f32>(textureDimensions(ao_map, 0));
  let uv = min(pos.xy * frame.ao.y, frame.ao_area.xy - 0.5) / size;
  var a: vec2<f32>;
  if (frame.gi.z > 0.5) {
    let t = frame.ao.w / (pos.z + frame.ao.z);
    let q = uv * size - 0.5;
    let fr = fract(q);
    let c = (floor(q) + 1.0) / size;
    // Gather order: (0, 1), (1, 1), (1, 0), (0, 0) of the 2 × 2 texels.
    let occ = textureGather(0, ao_map, s_nearest, c);
    let dist = textureGather(1, ao_map, s_nearest, c);
    let sun = textureGather(2, ao_map, s_nearest, c);
    let w = vec4<f32>((1.0 - fr.x) * fr.y, fr.x * fr.y, fr.x * (1.0 - fr.y), (1.0 - fr.x) * (1.0 - fr.y));
    let match_ = saturate(vec4<f32>(1.0) - abs(dist - t) / (0.04 * t + 0.02));
    let wm = w * (match_ + 1e-3);
    let sum = wm.x + wm.y + wm.z + wm.w;
    a = vec2<f32>(dot(occ, wm), dot(sun, wm)) / sum;
  } else {
    a = textureSampleLevel(ao_map, s_clamp, uv, 0.0).xz;
  }
  (*sp).ssao = pow(saturate(a.x), frame.ao.x);
  (*sp).sun_contact = saturate(a.y);
}

// Specular anti-aliasing (the normal variance of Kaplanyan et al., 2016).
fn specular_aa(s: ptr<function, SurfaceParams>) {
  let dx = dpdx((*s).normal);
  let dy = dpdy((*s).normal);
  let variance = 0.25 * (dot(dx, dx) + dot(dy, dy));
  let widen = min(2.0 * variance, 0.18);
  let a = (*s).roughness * (*s).roughness;
  (*s).roughness = sqrt(sqrt(saturate(a * a + widen)));
}

// The baked light of a book face at `local` (the position in the box, -0.5 to 0.5). The
// samples: 0 to 3 on the spine (+z) from the tail to the head, 4 the head (+y), 5 the
// front cover (+x), 6 the back cover (-x), 7 the fore-edge (-z) and the tail.
fn book_light(book: u32, face: u32, local: vec3<f32>) -> vec4<f32> {
  let base = book * BOOK_LIGHT_SAMPLES;
  switch (face) {
    case 0u: {
      let f = clamp((local.y + 0.4) / 0.26666667, 0.0, 3.0);
      let i = min(u32(f), 2u);
      return mix(half4_of(book_light_data[base + i]), half4_of(book_light_data[base + i + 1u]), f - f32(i));
    }
    case 4u: { return half4_of(book_light_data[base + 4u]); }
    case 2u: { return half4_of(book_light_data[base + 5u]); }
    case 3u: { return half4_of(book_light_data[base + 6u]); }
    default: { return half4_of(book_light_data[base + 7u]); }
  }
}

// The light of the probes at `p` for the normal `n` (irradiance / π).
fn probe_light(g: ProbeGrid, p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
  if (g.dims.x == 0u) {
    return vec3<f32>(0.0);
  }
  let spacing = g.origin.w;
  let dims = vec3<i32>(g.dims.xyz);
  let c = clamp((p + n * spacing * 0.35 - g.origin.xyz) / spacing, vec3<f32>(0.0), vec3<f32>(dims - 1));
  let i0 = min(vec3<i32>(floor(c)), max(dims - 2, vec3<i32>(0)));
  let f = saturate(c - vec3<f32>(i0));
  let n2 = n * n;
  let side = vec3<u32>(select(0u, 1u, n.x < 0.0), select(2u, 3u, n.y < 0.0), select(4u, 5u, n.z < 0.0));
  var sum = vec3<f32>(0.0);
  var weight = 0.0;
  for (var k = 0u; k < 8u; k++) {
    let o = vec3<i32>(i32(k & 1u), i32((k >> 1u) & 1u), i32((k >> 2u) & 1u));
    let q = min(i0 + o, dims - 1);
    let t = select(1.0 - f, f, o != vec3<i32>(0));
    var w = t.x * t.y * t.z;
    let idx = (u32(q.z) * u32(dims.y) + u32(q.y)) * u32(dims.x) + u32(q.x);
    let pr = idx * 6u;
    let valid = half4_of(probe_data[pr]).w;
    w *= valid * valid + 1e-4;
    let light = n2.x * half4_of(probe_data[pr + side.x]).xyz + n2.y * half4_of(probe_data[pr + side.y]).xyz +
                n2.z * half4_of(probe_data[pr + side.z]).xyz;
    sum += light * w;
    weight += w;
  }
  return sum / max(weight, 1e-6);
}

fn shadow_tap(uv: vec2<f32>, depth: f32) -> f32 {
  return textureSampleCompareLevel(shadow_map, s_shadow, uv, depth);
}

// 1 where the sun reaches the point, 0 in full shadow (see `sun_visibility` in
// shaders/common.h).
fn sun_visibility(position: vec3<f32>, normal: vec3<f32>, fast: bool, outside: f32, needed: bool,
                  few: bool) -> f32 {
  var mode = select(frame.shadow.x, min(frame.shadow.x, 1.0), fast);
  if (needed && frame.shadow.y > 0.0) {
    mode = max(mode, 1.0);
  }
  if (mode < 0.5) {
    return outside;
  }
  let clip = frame.sun_view_proj * vec4<f32>(position + normal * frame.shadow.z, 1.0);
  let ndc = clip.xyz / clip.w;
  let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
  if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0)) || ndc.z > 1.0) {
    return outside;
  }
  let depth = ndc.z - frame.shadow.w;
  if (mode < 1.5) {
    return shadow_tap(uv, depth);
  }
  var sum = 0.0;
  let radius = 2.5 * frame.shadow.y;
  if (few) {
    for (var i = 0; i < 4; i++) {
      let o = vec2<f32>(select(-0.75, 0.75, (i & 1) != 0), select(-0.75, 0.75, (i & 2) != 0));
      sum += shadow_tap(uv + o * radius, depth);
    }
    if (sum < 0.01 || sum > 3.99) {
      return sum * 0.25;
    }
  }
  for (var i = 0; i < 16; i++) {
    sum += shadow_tap(uv + POISSON16[i] * radius, depth);
  }
  return select(sum / 16.0, sum / 20.0, few);
}

// The visibility of the sun on a book in the hand (docs/engine/render3d.md, "Moved books").
fn held_sun_visibility(position: vec3<f32>, normal: vec3<f32>) -> f32 {
  if (frame.shadow.y <= 0.0) {
    return 1.0;
  }
  let clip = frame.sun_view_proj * vec4<f32>(position + normal * frame.shadow.z, 1.0);
  let ndc = clip.xyz / clip.w;
  let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
  if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0)) || ndc.z > 1.0) {
    return 1.0;
  }
  let depth = ndc.z - frame.shadow.w;
  let radius = 2.5 * frame.shadow.y * select(1.0, 3.0, frame.shadow.x < 0.5);
  var sum = 0.0;
  for (var i = 0; i < 4; i++) {
    let o = vec2<f32>(select(-0.75, 0.75, (i & 1) != 0), select(-0.75, 0.75, (i & 2) != 0));
    sum += shadow_tap(uv + o * radius, depth);
  }
  if (sum < 0.01 || sum > 3.99) {
    return sum * 0.25;
  }
  for (var i = 0; i < 16; i++) {
    sum += shadow_tap(uv + POISSON16[i] * radius, depth);
  }
  return sum / 20.0;
}

// The colour of a surface lit by the sun, the lamps, and the environment.
fn shade_one(s: SurfaceParams) -> vec3<f32> {
  let n = s.normal;
  let v = normalize(frame.camera_position.xyz - s.position);
  let roughness = clamp(s.roughness, 0.045, 1.0);
  let a = roughness * roughness;
  let diffuse_color = s.albedo * (1.0 - s.metalness);
  let f0 = mix(vec3<f32>(0.04), s.albedo, s.metalness);
  var color = s.emissive;

  if (frame.sun_direction.w > 0.5) {
    let l = frame.sun_direction.xyz;
    if (dot(n, l) > 0.0) {
      var visible: f32;
      if (s.baked || s.sun_known) {
        visible = s.sun_visibility;
      } else {
        visible = sun_visibility(s.position, n, s.fast_shadow, 1.0, false, false);
      }
      visible *= s.sun_contact;
      if (visible > 0.0) {
        color += direct_light(n, v, l, frame.sun_color.rgb * visible, diffuse_color, f0, a);
      }
    }
  }

  let lamp_count = i32(frame.env.z);
  let lamp_specular_only = s.baked && s.baked_lamps;
  if (!(lamp_specular_only && roughness > 0.8) && s.reflection <= 1.0) {
    let lamp_diffuse = select(diffuse_color, vec3<f32>(0.0), lamp_specular_only);
    var lamp_light = vec3<f32>(0.0);
    var unshadowed = 0.0;
    for (var i = 0; i < lamp_count; i++) {
      let lamp = lamps.l[i];
      let d = lamp.position_range.xyz - s.position;
      let dist2 = max(dot(d, d), 1e-4);
      let l = d * inverseSqrt(dist2);
      let range = lamp.position_range.w;
      let ratio = dist2 / (range * range);
      let window = saturate(1.0 - ratio * ratio);
      var falloff = window * window / dist2;
      if (lamp.color.w > 0.5) {
        falloff *= smoothstep(lamp.direction.w, lamp.params.x, dot(-l, lamp.direction.xyz));
      }
      if (falloff > 0.0) {
        lamp_light += direct_light(n, v, l, lamp.color.rgb * falloff, lamp_diffuse, f0, a);
        unshadowed += luminance(lamp.color.rgb) * falloff * saturate(dot(n, l));
      }
    }
    if (lamp_specular_only) {
      lamp_light *= saturate(luminance(s.baked_light) * PI / max(unshadowed, 1e-6));
    }
    color += lamp_light;
  }

  let n_dot_v = max(dot(n, v), 1e-4);
  let ab = env_brdf(roughness, n_dot_v);
  let specular_color = f0 * ab.x + ab.y;
  var diffuse_light: vec3<f32>;
  var specular_light: vec3<f32>;
  if (frame.ambient.w > 0.5) {
    diffuse_light = textureSample(irradiance, s_cube, n).rgb * frame.env.x;
    if (s.local) {
      specular_light = s.local_specular * frame.env.x;
    } else {
      let r = reflect(-v, n);
      specular_light = textureSampleLevel(prefiltered, s_cube, r, roughness * frame.env.y).rgb * frame.env.x;
    }
  } else {
    diffuse_light = frame.ambient.rgb;
    specular_light = frame.ambient.rgb;
  }
  if (s.baked) {
    let probe = select(luminance(diffuse_light), s.local_irradiance * frame.env.x, s.local);
    let ratio = luminance(s.baked_light) / max(probe, 1e-4);
    specular_light *= saturate(ratio);
    diffuse_light = s.baked_light;
  } else if (s.has_light_map) {
    diffuse_light = s.light_map;
  }
  var ssao_diffuse = vec3<f32>(1.0);
  var ssao_specular = 1.0;
  if (s.ssao < 1.0) {
    ssao_diffuse = ao_multi_bounce(s.ssao, diffuse_color);
    ssao_specular = s.ssao;
  }
  color += (diffuse_light * diffuse_color * ssao_diffuse +
            specular_light * specular_color * ssao_specular * s.reflection) * s.occlusion;
  return color;
}

// `shade_one`, and while the baked light fades in (`frame.gi.y` below 1), mixed with the
// light without the bake.
fn shade(s: SurfaceParams) -> vec3<f32> {
  var c = shade_one(s);
  if (s.baked && frame.gi.y < 0.999) {
    var old = s;
    old.baked = false;
    old.fast_shadow = true;
    old.sun_known = true;
    c = mix(shade_one(old), c, frame.gi.y);
  }
  return c;
}

// The reflection of one probe (see shaders/common.h).
fn probe_reflection(s: ptr<function, SurfaceParams>, r: vec3<f32>, slice: u32) -> vec4<f32> {
  let pr = refl_probes[slice];
  let inv = 1.0 / select(r, vec3<f32>(1e-6), abs(r) < vec3<f32>(1e-6));
  let t = (select(pr.lo.xyz, pr.hi.xyz, r > vec3<f32>(0.0)) - (*s).position) * inv;
  let hit = max(min(t.x, min(t.y, t.z)), 0.0);
  let d = (*s).position + r * hit - pr.capture.xyz;
  let roughness = clamp((*s).roughness, 0.045, 1.0);
  let dir = normalize(mix(d, r * max(length(d), 1e-3), roughness * roughness));
  let specular = textureSampleLevel(refl_cubes, s_cube, dir, i32(slice), roughness * frame.refl_dims.x).rgb;
  let around = textureSampleLevel(refl_cubes, s_cube, (*s).normal, i32(slice), frame.refl_dims.x).rgb;
  return vec4<f32>(specular, luminance(around));
}

// The reflection of the probes of the room (see shaders/common.h): near the border of two
// parts of one room, their probes blend.
const PROBE_BLEND: f32 = 1.5;
fn local_reflection(s: ptr<function, SurfaceParams>, v: vec3<f32>) -> bool {
  if (frame.refl.w <= 0.0) {
    return false;
  }
  let c = ((*s).position + (*s).normal * 0.2 - frame.refl.xyz) / frame.refl.w;
  let dims = vec3<i32>(frame.refl_dims.yzw);
  let ci = vec3<i32>(floor(c));
  if (any(ci < vec3<i32>(0)) || any(ci >= dims)) {
    return false;
  }
  let id = textureLoad(refl_grid, ci, 0).r;
  if (id == 0u) {
    return false;
  }
  let pr = refl_probes[id - 1u];
  if (pr.capture.w < 0.5) {
    return false;
  }
  let r = reflect(-v, (*s).normal);
  var l = probe_reflection(s, r, id - 1u);
  let size = pr.hi.xyz - pr.lo.xyz;
  let along = select((*s).position.z, (*s).position.x, size.x >= size.z);
  let before = 1.0 - smoothstep(-PROBE_BLEND, PROBE_BLEND, along - pr.lo.w);
  let after = smoothstep(-PROBE_BLEND, PROBE_BLEND, along - pr.hi.w);
  let other = max(before, after);
  if (other > 0.0) {
    let next = select(id, id - 2u, before > after);
    if (refl_probes[next].capture.w > 0.5) {
      l = mix(l, probe_reflection(s, r, next), other);
    }
  }
  (*s).local_specular = l.rgb;
  (*s).local_irradiance = l.a;
  (*s).local = true;
  return true;
}

struct MeshOut {
  @builtin(position) position: vec4<f32>,
  @location(0) world: vec3<f32>,
  @location(1) normal: vec3<f32>,
  @location(2) uv: vec2<f32>,
  // Inside the triangle, as in Metal: no dots on a thin rail and on the bands of a spine.
  @location(3) @interpolate(perspective, centroid) uv2: vec2<f32>,
  @location(4) color: vec3<f32>,
  @location(5) @interpolate(perspective, centroid) tint: vec3<f32>,
  @location(6) edge: vec4<f32>,
}

// A vertex of a mesh: `MeshVertex` of src/gpu.rs as the attributes of the vertex buffer
// (`MESH_VERTEX_LAYOUT` of src/wgpu_backend/gpu.rs). Metal reads it from a buffer; a storage
// binding of all vertices can be larger than a GPU of Linux binds.
struct MeshIn {
  @location(0) position: vec3<f32>,
  @location(1) normal: vec3<f32>,
  @location(2) uv: vec2<f32>,
  @location(3) uv2: vec2<f32>,
  @location(4) color: u32,
  @location(5) tint: u32,
  @location(6) edge: vec4<f32>,
}

@vertex
fn mesh_vertex(v: MeshIn) -> MeshOut {
  var out: MeshOut;
  out.world = v.position;
  out.position = frame.view_proj * vec4<f32>(out.world, 1.0);
  out.normal = v.normal;
  out.uv = v.uv;
  out.uv2 = v.uv2;
  out.color = unpack4x8unorm(v.color).rgb;
  out.tint = unpack4x8unorm(v.tint).rgb * (255.0 / 127.5);
  out.edge = v.edge;
  return out;
}

@vertex
fn mesh_shadow_vertex(@location(0) position: vec3<f32>) -> @builtin(position) vec4<f32> {
  return frame.view_proj * vec4<f32>(position, 1.0);
}

fn hash21(p: vec2<f32>) -> f32 {
  var p3 = fract(vec3<f32>(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

// The normal from a tangent-space normal map, with the derivatives of the position and the
// texture coordinates given. The y of the screen grows downward in wgpu as in Metal: the
// frame of the usual formula (y up) turns around.
fn perturb_normal_d(n: vec3<f32>, dp1: vec3<f32>, dp2: vec3<f32>, duv1: vec2<f32>, duv2: vec2<f32>,
                    map: vec3<f32>, scale: f32) -> vec3<f32> {
  let dp2perp = cross(dp2, n);
  let dp1perp = cross(n, dp1);
  let t = -(dp2perp * duv1.x + dp1perp * duv2.x);
  let b = -(dp2perp * duv1.y + dp1perp * duv2.y);
  let len = max(dot(t, t), dot(b, b));
  if (len < 1e-20) {
    return n;
  }
  let inv = inverseSqrt(len);
  let m = vec3<f32>(map.xy * scale, map.z);
  return normalize(t * inv * m.x - b * inv * m.y + n * m.z);
}

// A floor of planks (docs/engine/render3d.md, "Planks").
struct Plank {
  uv: vec2<f32>,
  tint: vec3<f32>,
  groove: f32,
  rough: f32,
}

fn plank_at(fu: vec2<f32>) -> Plank {
  let m = material;
  let width = m.planks.x;
  let row = floor(fu.y / width);
  let length_ = mix(m.planks.y, m.planks.z, hash21(vec2<f32>(row, 7.1)));
  let xs = fu.x + hash21(vec2<f32>(row, 3.3)) * length_;
  let k = floor(xs / length_);
  let id = vec2<f32>(row, k);
  let h1 = hash21(id + 0.17);
  let h2 = hash21(id + 17.3);
  let h3 = hash21(id + 31.7);
  let h4 = hash21(id + 5.9);
  let local = vec2<f32>(xs - k * length_, fu.y - row * width);
  let size = m.planks.w;
  let u_off = (row % 2.0) * 0.45 * size + h1 * 0.4 * size;
  let v_off = fract(k * 0.618034 + h2 * 0.3) * size;
  var pl: Plank;
  pl.uv = vec2<f32>(local.y + u_off, local.x * 0.97 + v_off) / size;
  if (h4 > 0.5) {
    pl.uv.y = -pl.uv.y;
  }
  let tone = m.extra.w;
  pl.tint = (1.0 - tone + 2.0 * tone * h3) * mix(vec3<f32>(1.0), vec3<f32>(1.04, 0.98, 0.92), h4);
  let gw = 0.0012 + 0.7 * max(fwidth(fu.x), fwidth(fu.y));
  let edge = min(min(local.y, width - local.y), min(local.x, length_ - local.x));
  let g = smoothstep(0.0, gw, edge);
  pl.groove = mix(0.72, 1.0, g);
  pl.rough = mix(0.8, 1.25, h2) * mix(1.5, 1.0, smoothstep(0.0, gw * 2.0, edge));
  return pl;
}

// The rounded edges of a face (docs/engine/render3d.md, "Bevelled edges").
fn bevel_normal(n: vec3<f32>, p: vec3<f32>, edge: vec4<f32>, radius: f32) -> vec3<f32> {
  // The derivatives first, in uniform control flow.
  let dp1 = dpdx(p);
  let dp2 = dpdy(p);
  let duv1 = dpdx(edge.xy);
  let duv2 = dpdy(edge.xy);
  if (radius <= 0.0 || edge.z <= 0.0 || edge.w <= 0.0) {
    return n;
  }
  let ra = max(radius, (abs(duv1.x) + abs(duv2.x)) * 1.5);
  let rb = max(radius, (abs(duv1.y) + abs(duv2.y)) * 1.5);
  let da = min(edge.x, edge.z - edge.x);
  let db = min(edge.y, edge.w - edge.y);
  let near_a = da < ra && edge.z >= 4.0 * radius;
  let near_b = db < rb && edge.w >= 4.0 * radius;
  if (!near_a && !near_b) {
    return n;
  }
  let dp2perp = cross(dp2, n);
  let dp1perp = cross(n, dp1);
  var ta = -(dp2perp * duv1.x + dp1perp * duv2.x);
  var tb = -(dp2perp * duv1.y + dp1perp * duv2.y);
  if (dot(ta, ta) < 1e-20 || dot(tb, tb) < 1e-20) {
    return n;
  }
  ta = normalize(ta);
  tb = normalize(tb);
  let sa = select(1.0, -1.0, edge.x < 0.5 * edge.z);
  let sb = select(1.0, -1.0, edge.y < 0.5 * edge.w);
  let ka = radius / ra;
  let kb = radius / rb;
  let wa = select(0.0, (1.0 - smoothstep(0.0, ra, da)) * ka * ka, near_a);
  let wb = select(0.0, (1.0 - smoothstep(0.0, rb, db)) * kb * kb, near_b);
  return normalize(n + (ta * sa * wa + tb * sb * wb) * 1.1);
}

// A cubic B-spline sample of the light map from four bilinear taps.
fn light_map_sample(uv: vec2<f32>) -> vec4<f32> {
  let size = vec2<f32>(textureDimensions(light_map, 0));
  let p = uv * size - 0.5;
  let i = floor(p);
  let f = p - i;
  let f2 = f * f;
  let f3 = f2 * f;
  let w0 = (1.0 - 3.0 * f + 3.0 * f2 - f3) / 6.0;
  let w1 = (4.0 - 6.0 * f2 + 3.0 * f3) / 6.0;
  let w2 = (1.0 + 3.0 * f + 3.0 * f2 - 3.0 * f3) / 6.0;
  let w3 = f3 / 6.0;
  let g0 = w0 + w1;
  let g1 = w2 + w3;
  let h0 = (w1 / g0 - 1.0 + i + 0.5) / size;
  let h1 = (w3 / g1 + 1.0 + i + 0.5) / size;
  return g0.y * (g0.x * textureSampleLevel(light_map, s_clamp, vec2<f32>(h0.x, h0.y), 0.0) +
                 g1.x * textureSampleLevel(light_map, s_clamp, vec2<f32>(h1.x, h0.y), 0.0)) +
         g1.y * (g0.x * textureSampleLevel(light_map, s_clamp, vec2<f32>(h0.x, h1.y), 0.0) +
                 g1.x * textureSampleLevel(light_map, s_clamp, vec2<f32>(h1.x, h1.y), 0.0));
}

// See shaders/scene.metal.
fn glow_pull(m: MaterialUniforms) -> f32 {
  if (m.kinds.z != 0u) { return 1.0; }
  return min(1.0, m.planks.x / max(luminance(m.emissive.rgb) * frame.env.w, 1e-6));
}

// The surface of a mesh. `cutout`: the material cuts away the fragments whose alpha is below
// its cutoff (leaves).
fn mesh_shade(in: MeshOut, front: bool, cutout: bool) -> vec4<f32> {
  let m = material;
  var n = normalize(in.normal);
  if (!front) {
    n = -n;
  }
  var uv = in.uv;
  var frame_uv = in.uv;
  var tint = in.tint;
  var groove = 1.0;
  var rough_factor = 1.0;
  if (m.kinds.z != 0u) {
    let pl = plank_at(in.uv);
    uv = pl.uv;
    frame_uv = in.uv.yx / m.planks.w;
    tint *= pl.tint;
    groove = pl.groove;
    rough_factor = pl.rough;
  }
  let gx = dpdx(frame_uv);
  let gy = dpdy(frame_uv);
  let base = textureSampleGrad(base_map, s_aniso8, uv, gx, gy);
  if (cutout && base.a < m.extra.y) {
    discard;
  }
  // The derivatives of the normal map come first, in uniform control flow.
  let dp1 = dpdx(in.world);
  let dp2 = dpdy(in.world);
  if (m.maps.x != 0u) {
    let texels = max(length(gx), length(gy)) * f32(textureDimensions(normal_map, 0).x);
    let relief = 1.0 - smoothstep(6.0, 24.0, texels);
    if (relief > 0.0) {
      let map = textureSampleGrad(normal_map, s_aniso2, uv, gx, gy).xyz * 2.0 - 1.0;
      n = perturb_normal_d(n, dp1, dp2, gx, gy, map, m.params.z * relief);
    }
  }
  n = bevel_normal(n, in.world, in.edge, m.extra.x);
  var orm = vec3<f32>(1.0);
  if (m.kinds.x != 0u) {
    orm = textureSampleGrad(orm_map, s_aniso2, uv, gx, gy).rgb;
  }
  var s = surface_defaults();
  s.position = in.world;
  s.normal = n;
  s.albedo = m.base_color.rgb * base.rgb * tint * groove;
  s.roughness = saturate(m.params.x * orm.g * rough_factor);
  if (m.emissive.w > 0.0 && frame.gi.z > 0.5) {
    // Large-scale variation (docs/engine/render3d.md, "Variation").
    let an = abs(normalize(in.normal));
    var wp: vec2<f32>;
    if (an.y > max(an.x, an.z)) {
      wp = in.world.xz;
    } else if (an.x > an.z) {
      wp = in.world.zy;
    } else {
      wp = in.world.xy;
    }
    let v = textureSample(noise_map, s_repeat, wp * (64.0 / 3.0 / 256.0) + 0.37).a - 0.5;
    let k = m.emissive.w;
    s.albedo *= max(1.0 + k * v * 3.0, 0.0);
    s.roughness = saturate(s.roughness * (1.0 + k * v * 1.8));
  }
  s.metalness = m.params.y * orm.b;
  if (m.kinds.y != 0u) {
    // The view out of a window: a panorama far away, by the direction from the camera.
    let d = normalize(in.world - frame.camera_position.xyz);
    let c = cos(m.extra.z);
    let sn = sin(m.extra.z);
    let r = vec3<f32>(c * d.x - sn * d.z, d.y, sn * d.x + c * d.z);
    let puv = vec2<f32>(atan2(r.z, r.x) * 0.15915494 + 0.5,
                        clamp(acos(clamp(r.y, -1.0, 1.0)) - m.extra.w, 0.0, PI) * 0.31830989);
    let w = length(fwidth(r));
    s.emissive = m.emissive.rgb *
                 textureSampleGrad(emissive_map, s_aniso8, puv, vec2<f32>(w * 0.16, 0.0), vec2<f32>(0.0, w * 0.32)).rgb;
    s.emissive *= glow_pull(m);
    s.emissive = mix(s.emissive, luminance(s.emissive) * vec3<f32>(0.92, 0.98, 1.1), 0.22);
    s.reflection = 2.0;
    s.emissive *= 0.9;
  } else {
    s.emissive = m.emissive.rgb * textureSampleGrad(emissive_map, s_aniso8, uv, gx, gy).rgb * glow_pull(m);
  }
  s.occlusion = in.color * orm.r;
  s.has_light_map = m.maps.y != 0u;
  if (s.has_light_map) {
    s.light_map = textureSample(light_map, s_aniso8, in.uv2).rgb * m.params.w;
  }
  let lm_size = vec2<f32>(textureDimensions(light_map, 0));
  let lm_texels = fwidth(in.uv2 * lm_size);
  if (frame.gi.x > 0.5 && m.maps.w == 1u) {
    // The baked light map: the diffuse light without the sun, and the sun's visibility.
    var e: vec4<f32>;
    if (max(lm_texels.x, lm_texels.y) > 0.25) {
      e = textureSampleLevel(light_map, s_clamp, in.uv2, 0.0);
    } else {
      e = light_map_sample(in.uv2);
    }
    s.baked = true;
    s.baked_lamps = true;
    let gn = normalize(in.normal) * select(-1.0, 1.0, front);
    s.baked_light = e.rgb * bent_light(n, gn);
    s.sun_visibility = saturate(e.a);
    if (frame.sun_direction.w > 0.5 && dot(gn, frame.sun_direction.xyz) > 0.0) {
      let map = sun_visibility(in.world, gn, false, -1.0, false, true);
      if (map >= 0.0) {
        s.sun_visibility = map;
      }
    }
    s.occlusion = vec3<f32>(orm.r);
  } else if (frame.gi.x > 0.5 && m.maps.w == 2u) {
    let gn = normalize(in.normal) * select(-1.0, 1.0, front);
    s.baked = true;
    s.baked_lamps = true;
    s.baked_light = probe_light(frame.probes, in.world, gn);
    s.sun_visibility = sun_visibility(in.world, gn, false, 1.0, true, false);
    s.occlusion = vec3<f32>(orm.r);
  }
  ssao_apply(&s, in.position);
  if (frame.gi.z > 0.5) {
    specular_aa(&s);
  }
  if (frame.ambient.w > 0.5 && (s.baked || m.kinds.y != 0u) && s.roughness < 0.8) {
    local_reflection(&s, normalize(frame.camera_position.xyz - s.position));
  }
  return vec4<f32>(shade(s), 1.0);
}

@fragment
fn mesh_fragment(in: MeshOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
  return mesh_shade(in, front, false);
}

@fragment
fn mesh_cutout_fragment(in: MeshOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
  return mesh_shade(in, front, true);
}

// A decal (docs/engine/render3d.md, "Decals"): the colour under it times mix(1, base colour, the red
// channel of its texture times the red tint of its vertices).
@fragment
fn decal_fragment(in: MeshOut) -> @location(0) vec4<f32> {
  let k = saturate(textureSample(base_map, s_clamp_mip, in.uv).r * in.tint.r);
  return vec4<f32>(mix(vec3<f32>(1.0), material.base_color.rgb, k), 1.0);
}

// ---------------------------------------------------------------------------------------
// The books: one unit box, instanced. Each face is two triangles of the 36 vertices.

// For each face (+z, -z, +x, -x, +y, -y): a corner, and the two edges from it.
const FACE_CORNER = array<vec3<f32>, 6>(vec3<f32>(-0.5, -0.5, 0.5), vec3<f32>(0.5, -0.5, -0.5),
                                        vec3<f32>(0.5, -0.5, 0.5), vec3<f32>(-0.5, -0.5, -0.5),
                                        vec3<f32>(-0.5, 0.5, 0.5), vec3<f32>(-0.5, -0.5, -0.5));
const FACE_U = array<vec3<f32>, 6>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 0.0, -1.0),
                                   vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(1.0, 0.0, 0.0));
const FACE_V = array<vec3<f32>, 6>(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, 1.0, 0.0),
                                   vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, 0.0, -1.0), vec3<f32>(0.0, 0.0, 1.0));
const FACE_NORMAL = array<vec3<f32>, 6>(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 0.0, -1.0), vec3<f32>(1.0, 0.0, 0.0),
                                        vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, -1.0, 0.0));
const QUAD_CORNER = array<vec2<f32>, 6>(vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0),
                                        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0), vec2<f32>(0.0, 1.0));

struct BookOut {
  @builtin(position) position: vec4<f32>,
  // The position in the box, from -0.5 to 0.5 on each axis.
  @location(0) local: vec3<f32>,
  @location(1) @interpolate(flat) index: u32,
  @location(2) @interpolate(flat) face: u32,
}

// The parts of the book mesh (src/book_mesh.rs, `part`).
const PART_BOX: u32 = 0u;
const PART_SPINE: u32 = 1u;
const PART_CAP: u32 = 2u;
const PART_LINING: u32 = 3u;
const PART_COVER: u32 = 4u;
const PART_EDGE: u32 = 5u;
const PART_INNER: u32 = 6u;
const PART_PAGES: u32 = 7u;
const PART_LEAF: u32 = 8u;
const PART_READ_LEAF: u32 = 9u;
const PART_READ_PAGES: u32 = 10u;

// BookDraw::page: what the leaves of an open book show from the page map.
const PAGE_TITLE: u32 = 1u;
const PAGE_SPREAD: u32 = 2u;
const PAGE_LEFT: u32 = 4u;

fn style_hard(s: u32) -> bool { return ((s >> 6u) & 1u) != 0u; }
fn style_flat_back(s: u32) -> bool { return ((s >> 14u) & 1u) != 0u; }

// The shape of a book in mm (as BookShape::of in src/book_mesh.rs).
fn book_shape(style: u32, size_mm: vec3<f32>) -> vec4<f32> {
  let t = size_mm.x;
  let d = size_mm.z;
  var s: vec4<f32>;
  if (style_hard(style)) {
    let flat_ = style_flat_back(style);
    s = vec4<f32>(min(t * 0.2, 2.4), 3.0, select(clamp(t * 0.11, 0.6, 3.5), 0.3, flat_), select(0.9, 1.6, flat_));
  } else {
    s = vec4<f32>(0.35, 0.0, min(t * 0.02, 0.5), 1.2);
  }
  return vec4<f32>(min(s.x, t * 0.25), min(s.y, d * 0.03), min(s.z, d * 0.05), min(s.w, t * 0.18));
}

// The open book (docs/engine/render3d.md, "The open book"), in mm from the centre of the book.
struct OpenShape {
  angle: f32,
  hinge: f32,
  joint: f32,
  split: f32,
  read: bool,
  squash: f32,
}

fn open_shape(style: u32, mm: vec3<f32>, open: f32, share: f32) -> OpenShape {
  let s = book_shape(style, mm);
  let block = max(mm.x - 2.0 * s.x, 0.0);
  var o: OpenShape;
  o.read = share > 0.0 && block > 0.6;
  let thick = select(0.0, clamp(share * block, 0.3, block - 0.3), o.read);
  o.joint = mm.z * 0.5 - s.z - s.w;
  o.split = mm.x * 0.5 - s.x - thick;
  o.hinge = select(mm.x * 0.5, max(mm.x * 0.5 - thick, 0.0), o.read);
  o.angle = open;
  if (o.read && open > PI) {
    let rest = asin(min(mm.x / max(mm.z, 0.01), 0.4));
    let tilt = asin(clamp(2.0 * o.hinge / max(mm.z, 0.01), 0.0, 0.4));
    o.angle = PI + saturate((open - PI) / max(rest, 1e-4)) * tilt;
  }
  o.squash = mix(1.0, (o.hinge + 0.5 * mm.x) / max(mm.x, 0.01), saturate(o.angle / PI));
  return o;
}

fn closed_shape(mm: vec3<f32>) -> OpenShape {
  var o: OpenShape;
  o.angle = 0.0;
  o.hinge = 0.5 * mm.x;
  o.joint = 0.5 * mm.z;
  o.split = mm.x;
  o.read = false;
  o.squash = 1.0;
  return o;
}

fn draw_shape(style: u32, mm: vec3<f32>) -> OpenShape {
  if (draw.moved != 0u) {
    return open_shape(style, mm, draw.open, draw.share);
  }
  return closed_shape(mm);
}

fn turns(part: u32, local: vec3<f32>) -> bool {
  return (local.x > 0.0 && (part == PART_COVER || part == PART_INNER || part == PART_EDGE)) ||
         part == PART_READ_LEAF || part == PART_READ_PAGES;
}

fn board_turn(part: u32, local: vec3<f32>, angle: f32) -> vec4<f32> {
  if (!turns(part, local) || angle == 0.0) {
    return vec4<f32>(0.0, 0.0, 0.0, 1.0);
  }
  let h = -0.5 * angle;
  return vec4<f32>(0.0, sin(h), 0.0, cos(h));
}

fn board_local(local: vec3<f32>, mm: vec3<f32>, o: OpenShape, board: vec4<f32>) -> vec3<f32> {
  if (board.w == 1.0) {
    return local;
  }
  let hinge = vec3<f32>(o.hinge, 0.0, o.joint);
  return (hinge + quat_rotate(board, local * mm - hinge)) / mm;
}

fn open_local(part: u32, mm: vec3<f32>, o: OpenShape, local: ptr<function, vec3<f32>>) -> bool {
  let split = o.split / mm.x;
  if (part == PART_PAGES || part == PART_LEAF) {
    (*local).x = min((*local).x, split);
  } else if (part == PART_READ_LEAF || part == PART_READ_PAGES) {
    if (!o.read) {
      return false;
    }
    (*local).x = max((*local).x, split);
  } else if (part == PART_SPINE || part == PART_CAP || part == PART_LINING) {
    (*local).x = -0.5 + ((*local).x + 0.5) * o.squash;
  }
  return true;
}

// What the book shader knows about one fragment of a book.
struct BookIn {
  world: vec3<f32>,
  normal: vec3<f32>,
  local: vec3<f32>,
  face: u32,
  part: u32,
  size: vec3<f32>,
  color: vec3<f32>,
  band_color: vec3<f32>,
  roughness: f32,
  occlusion: f32,
  style: u32,
  flags: u32,
  atlas_rect: vec4<f32>,
  rotation: vec4<f32>,
  cover: u32,
  page: u32,
  index: u32,
  moved: u32,
  light_shift: vec3<f32>,
  board: vec4<f32>,
  open: OpenShape,
}

fn book_in(out: BookOut) -> BookIn {
  let b = book_at(out.index);
  var in: BookIn;
  in.local = out.local;
  in.face = out.face & 7u;
  in.part = out.face >> 3u;
  in.size = b.size;
  in.rotation = b.rotation;
  let mm = in.size * 1000.0;
  in.open = draw_shape(b.style, mm);
  in.board = board_turn(in.part, out.local, in.open.angle);
  let local = board_local(out.local, mm, in.open, in.board);
  in.world = b.position + quat_rotate(b.rotation, local * in.size);
  in.normal = quat_rotate(b.rotation, quat_rotate(in.board, FACE_NORMAL[in.face]));
  in.occlusion = b.occlusion;
  in.roughness = b.roughness;
  in.color = b.color;
  in.style = b.style;
  in.band_color = b.band_color;
  in.flags = b.flags;
  in.atlas_rect = b.atlas_rect;
  in.cover = draw.cover;
  in.page = draw.page;
  in.index = out.index;
  in.moved = draw.moved;
  in.light_shift = draw_light_shift();
  return in;
}

// The depth of a book in the hand (docs/engine/render3d.md, "Moved books").
const HAND_DEPTH: f32 = 0.02;
fn in_hand(position: vec4<f32>) -> vec4<f32> {
  var p = position;
  if (draw.moved != 0u && draw.hand > 0.0) {
    let front = p.w - (p.w - p.z) * HAND_DEPTH;
    p.z = mix(p.z, front, draw.hand);
  }
  return p;
}

fn book_local(vid: u32, face: ptr<function, u32>) -> vec3<f32> {
  *face = vid / 6u;
  let c = QUAD_CORNER[vid % 6u];
  return FACE_CORNER[*face] + FACE_U[*face] * c.x + FACE_V[*face] * c.y;
}

fn is_hidden(index: u32) -> bool {
  for (var i = 0u; i < draw.hidden_count; i++) {
    if (draw.hidden[i / 4u][i % 4u] == index) {
      return true;
    }
  }
  return false;
}

// The level of detail of the book mesh: the full shape nearer than MESH_NEAR metres, the box
// beyond MESH_FAR (renderer.rs, MESH_DISTANCE).
const MESH_NEAR: f32 = 3.0;
const MESH_FAR: f32 = 4.5;

@vertex
fn book_vertex(@builtin(vertex_index) vid: u32, @builtin(instance_index) instance: u32) -> BookOut {
  var iid = instance;
  if (draw.list != 0u) {
    iid = book_list[instance];
  }
  let b = book_at(iid);
  var out: BookOut;
  var face: u32;
  var local: vec3<f32>;
  let size = b.size;
  if (draw.mesh != 0u) {
    let v = book_mesh[vid];
    let mm = size * 1000.0;
    var k = 1.0;
    if (draw.moved == 0u) {
      k = 1.0 - smoothstep(MESH_NEAR, MESH_FAR, distance(frame.camera_position.xyz, b.position));
    }
    let s = book_shape(b.style, mm) * k;
    local = (vec3<f32>(v.ax, v.ay, v.az) * mm + vec3<f32>(dot(v.x, s), dot(v.y, s), dot(v.z, s))) / mm;
    face = v.face;
  } else {
    local = book_local(vid, &face);
  }
  let mm = size * 1000.0;
  let o = draw_shape(b.style, mm);
  let placed = open_local(face >> 3u, mm, o, &local);
  let board = board_turn(face >> 3u, local, o.angle);
  let turned = board_local(local, mm, o, board);
  let world = b.position + quat_rotate(b.rotation, turned * size);
  out.position = in_hand(frame.view_proj * vec4<f32>(world, 1.0));
  // A moved book is drawn by its own draw: here it collapses to a point and draws nothing.
  if (is_hidden(iid) || !placed) {
    out.position = vec4<f32>(0.0, 0.0, -1.0, 1.0);
  }
  out.local = local;
  out.index = iid;
  out.face = face;
  return out;
}

@vertex
fn book_shadow_vertex(@builtin(vertex_index) vid: u32, @builtin(instance_index) iid: u32) -> @builtin(position) vec4<f32> {
  let b = book_at(iid);
  var face: u32;
  let local = book_local(vid, &face);
  let world = b.position + quat_rotate(b.rotation, local * b.size);
  return frame.view_proj * vec4<f32>(world, 1.0);
}

// ---------------------------------------------------------------------------------------
// The spine shader (docs/engine/render3d.md, "The spine"). Lengths are in millimetres of the book.

fn style_bands(s: u32) -> u32 { return s & 7u; }
fn style_material(s: u32) -> u32 { return (s >> 4u) & 3u; }
fn style_jacket(s: u32) -> bool { return ((s >> 7u) & 1u) != 0u; }
fn style_foil(s: u32) -> bool { return ((s >> 8u) & 1u) != 0u; }
fn style_ink(s: u32) -> u32 { return (s >> 9u) & 3u; }
fn style_wear(s: u32) -> f32 { return f32((s >> 16u) & 15u) / 15.0; }
fn style_fade(s: u32) -> f32 { return f32((s >> 20u) & 15u) / 15.0; }
fn style_seed(s: u32) -> u32 { return s >> 24u; }
// The kind of the spine image (bits 3 and 15): 0 none, 1 a ground, 2 printed.
fn style_image(s: u32) -> u32 { return ((s >> 3u) & 1u) | ((s >> 14u) & 2u); }
// The bit of BookInstance::flags of a spine without text: no print blocks far away.
const FLAG_NO_PRINT: u32 = 4u;

fn hash_u(x0: u32) -> u32 {
  var x = x0;
  x ^= x >> 16u;
  x *= 0x7feb352du;
  x ^= x >> 15u;
  x *= 0x846ca68bu;
  x ^= x >> 16u;
  return x;
}

fn rand01(seed: u32, salt: u32) -> f32 {
  return f32(hash_u(seed * 0x9e3779b9u + salt * 0x85ebca6bu + 1u) >> 8u) * (1.0 / 16777216.0);
}

// Value noise in [0, 1) from the noise texture. One unit of `p` is one texel.
fn vnoise(p: vec2<f32>, seed: u32) -> f32 {
  let offset = fract(vec2<f32>(f32(seed) * 0.6180339, f32(seed) * 0.7548777)) * 256.0;
  return textureSample(noise_map, s_repeat, (p + offset) * (1.0 / 256.0)).r;
}

// 1 inside [a, b], 0 outside, with an edge of one pixel (`fw` mm).
fn band01(x: f32, a: f32, b: f32, fw: f32) -> f32 {
  return saturate((x - a) / fw + 0.5) * saturate((b - x) / fw + 0.5);
}

// The weight of a detail with a period of `period` mm.
fn detail(period: f32, fw: f32) -> f32 {
  return saturate((period / fw - 2.0) * 0.5);
}

// The bands of a spine style; `rib_slope` is the slope of the raised bands along the spine.
fn spine_bands(bands: u32, from_bottom: f32, from_top: f32, h: f32, fw: f32, rib_slope: ptr<function, f32>) -> f32 {
  var band = 0.0;
  *rib_slope = 0.0;
  if (bands == 1u) {
    band = band01(from_top, 11.0, 12.2, fw) + band01(from_top, 13.4, 14.0, fw) +
           band01(from_bottom, 11.0, 12.2, fw) + band01(from_bottom, 13.4, 14.0, fw);
  } else if (bands == 2u) {
    band = band01(from_top, -1.0, min(34.0, h * 0.15), fw);
  } else if (bands == 3u) {
    let bh = min(24.0, h * 0.11);
    band = band01(from_top, -1.0, bh, fw) + band01(from_bottom, -1.0, bh, fw);
  } else if (bands == 4u) {
    for (var i = 0; i < 5; i++) {
      let c = h * (0.2 + 0.16 * f32(i));
      band += band01(from_top, c - 2.7, c - 2.1, fw) + band01(from_top, c + 2.1, c + 2.7, fw);
      let d = (from_top - c) / 1.7;
      *rib_slope += select(0.0, 2.0 * d / 1.7, abs(d) < 1.0);
    }
  } else if (bands == 5u) {
    band = band01(from_bottom, -1.0, min(30.0, h * 0.14), fw);
  }
  return saturate(band);
}

// The lengths at the head and the tail that the bands take (as src/spine.rs, band_margins).
fn band_margins(bands: u32, h: f32) -> vec2<f32> {
  switch (bands) {
    case 1u: { return vec2<f32>(17.0, 17.0); }
    case 2u: { return vec2<f32>(min(34.0, h * 0.15) + 4.0, 9.0); }
    case 3u: { return vec2<f32>(min(24.0, h * 0.11) + 4.0); }
    case 4u: { return vec2<f32>(h * 0.2 + 3.0, h * 0.16); }
    case 5u: { return vec2<f32>(9.0, min(30.0, h * 0.14) + 4.0); }
    default: { return vec2<f32>(9.0, 9.0); }
  }
}

// The ink of the title: the band colour, off-white, near black, or gold.
fn ink_color(ink: u32, band: vec3<f32>) -> vec3<f32> {
  switch (ink) {
    case 1u: { return vec3<f32>(0.86, 0.82, 0.72); }
    case 2u: { return vec3<f32>(0.018, 0.016, 0.014); }
    case 3u: { return vec3<f32>(1.0, 0.74, 0.32); }
    default: { return band; }
  }
}

// The tone of the paper of the pages: white to cream, yellower with wear.
fn page_tone(seed: u32, wear: f32) -> vec3<f32> {
  let t = rand01(seed, 21u);
  let c = mix(vec3<f32>(0.80, 0.78, 0.72), vec3<f32>(0.78, 0.70, 0.55), t * t);
  return mix(c, vec3<f32>(0.68, 0.57, 0.39), wear * 0.45);
}

// The grain of a cover material at `p` (mm on the face).
fn cover_grain(kind: u32, p: vec2<f32>, fw: f32, seed: u32, albedo: ptr<function, vec3<f32>>,
               rough: ptr<function, f32>, slope: ptr<function, vec2<f32>>) {
  if (kind == 1u) {
    *albedo *= 0.93 + 0.13 * vnoise(p * 0.11, seed + 7u) +
               0.12 * detail(1.6, fw) * (vnoise(p * 0.62, seed + 8u) - 0.5) +
               0.14 * detail(5.0, fw) * (vnoise(p * vec2<f32>(0.25, 0.16), seed + 12u) - 0.5);
    if (fw < 1.0) {
      let d = detail(0.55, fw);
      let k = 11.4;
      let sn = vec2<f32>(sin(p.x * k), sin(p.y * k));
      let cs = vec2<f32>(cos(p.x * k), cos(p.y * k));
      let slub = vnoise(p * vec2<f32>(0.5, 3.0), seed) - 0.5;
      *albedo *= 1.0 + d * 0.07 * sn.x * sn.y + detail(2.0, fw) * 0.1 * slub;
      *slope += d * 0.04 * k * vec2<f32>(cs.x * sn.y, sn.x * cs.y);
    }
  } else if (kind == 2u) {
    *albedo *= 0.84 + 0.2 * vnoise(p * 0.2, seed + 5u);
    if (fw < 1.5) {
      let d = detail(1.2, fw);
      let pebble = smoothstep(0.35, 0.72, vnoise(p * 1.4, seed));
      *albedo *= 1.0 + d * 0.1 * (pebble - 0.5);
      *rough = mix(*rough, min(*rough * 1.3, 1.0), d * (1.0 - pebble));
    }
  } else {
    *albedo *= 0.965 + 0.07 * vnoise(p * vec2<f32>(0.12, 0.03), seed + 9u) +
               0.05 * detail(1.6, fw) * (vnoise(p * 0.55, seed + 10u) - 0.5) +
               0.06 * detail(5.0, fw) * (vnoise(p * vec2<f32>(0.3, 0.1), seed + 13u) - 0.5);
  }
}

// The texture of a block of pages, seen on its edges.
fn pages_texture(across: f32, along: f32, fw: f32, seed: u32, tone0: vec3<f32>) -> vec3<f32> {
  let tone = tone0 * (0.96 + 0.08 * vnoise(vec2<f32>(across * 0.3, along * 0.04), seed + 71u));
  if (fw >= 2.5) {
    return tone;
  }
  let sig = smoothstep(0.06, 0.0, abs(fract(across / 3.1 + rand01(seed, 5u)) - 0.5) - 0.44);
  var lines = -0.16 * sig * detail(3.1, fw);
  if (fw < 1.0) {
    let sheets = vnoise(vec2<f32>(across * 6.0, along * 0.05), seed) - 0.5;
    lines += 0.22 * sheets * detail(0.3, fw);
  }
  return tone * (1.0 + lines);
}

fn quat_conj(q: vec4<f32>) -> vec4<f32> { return vec4<f32>(-q.xyz, q.w); }

const PAPERS = array<vec3<f32>, 5>(vec3<f32>(0.30, 0.05, 0.04), vec3<f32>(0.05, 0.08, 0.20),
                                   vec3<f32>(0.06, 0.15, 0.08), vec3<f32>(0.50, 0.34, 0.11),
                                   vec3<f32>(0.22, 0.25, 0.28));

// The surface of a book at one fragment (see `book_surface` in shaders/scene.metal). `spine`
// is true for the pipeline of the spine faces, false for the other five faces.
fn book_surface(in: BookIn, spine: bool) -> SurfaceParams {
  let st = in.style;
  let bands = style_bands(st);
  let hard = style_hard(st);
  let jacket = style_jacket(st);
  let foil = style_foil(st);
  let ink_kind = style_ink(st);
  let wear = style_wear(st);
  let fade = style_fade(st);
  let seed = style_seed(st);
  let kind = select(style_material(st), 0u, jacket);

  let sz = in.size * 1000.0;
  let W = sz.x;
  let H = sz.y;
  let D = sz.z;
  let shp = book_shape(st, sz);
  let m = (in.local + 0.5) * sz;
  let face = in.face;
  var uv: vec2<f32>;
  if (face == 0u) {
    uv = vec2<f32>(m.x, m.y);
  } else if (face == 1u) {
    uv = vec2<f32>(W - m.x, m.y);
  } else if (face == 2u) {
    uv = vec2<f32>(D - m.z, m.y);
  } else if (face == 3u) {
    uv = vec2<f32>(m.z, m.y);
  } else {
    uv = vec2<f32>(m.x, m.z);
  }
  let fw2 = fwidth(uv);
  let fw = max(max(fw2.x, fw2.y), 1e-3);

  let base = in.color;
  var albedo = base;
  var rough = in.roughness;
  var metal = 0.0;
  var slope = vec2<f32>(0.0);
  var ao = 1.0;
  var nl = FACE_NORMAL[face];
  let ink = ink_color(ink_kind, in.band_color);
  let metal_ink = ink_kind == 3u || (foil && ink_kind == 0u);

  if (spine) {
    let from_top = H - m.y;
    let r = in.atlas_rect;
    // The spine image: the albedo, without bands, faded into the far colour of the book
    // over the last metre of the atlas.
    let image = style_image(st);
    var rib_slope = 0.0;
    var band = 0.0;
    if (image == 0u) {
      band = spine_bands(bands, m.y, from_top, H, fw, &rib_slope);
      albedo = mix(base, in.band_color, band);
    } else if (r.x >= 0.0) {
      let isz = vec2<f32>(textureDimensions(spine_images, 0));
      var iuv = vec2<f32>(mix(r.x, r.z, in.local.x + 0.5), mix(r.y, r.w, 0.5 - in.local.y));
      iuv = clamp(iuv, r.xy + 0.25 / isz, r.zw - 0.25 / isz);
      let far = smoothstep(book_u.spine.x, book_u.spine.y,
                           distance(frame.camera_position.xyz, in.world));
      albedo = mix(textureSample(spine_images, s_clamp_aniso4, iuv).rgb, base, far);
    }
    cover_grain(kind, uv, fw, seed, &albedo, &rough, &slope);
    if (foil || bands == 4u) {
      metal = max(metal, band * 0.55);
      rough = mix(rough, 0.3, band);
    }
    slope.y += rib_slope * 1.1 * detail(1.0, fw);
    let faded = 0.4 * fade * smoothstep(H * 0.25, H, m.y);
    let grey = dot(albedo, vec3<f32>(0.3, 0.55, 0.15));
    albedo = mix(albedo, grey * 0.85 + 0.06 + albedo * 0.25, faded);

    // The title: none over a printed image, which has its own.
    let print = image != 2u;
    if (r.x >= 0.0 && print) {
      let auv = vec2<f32>(mix(r.x, r.z, in.local.x + 0.5), mix(r.y, r.w, 0.5 - in.local.y));
      var c = textureSample(spine_atlas, s_clamp_aniso4, auv).r;
      if (wear > 0.0) {
        c *= 1.0 - wear * 0.55 * smoothstep(0.55, 0.9, vnoise(uv * vec2<f32>(0.8, 0.5), seed + 11u));
      }
      albedo = mix(albedo, ink, c);
      slope *= 1.0 - c;
      if (metal_ink) {
        metal = mix(metal, 0.55, c);
        rough = mix(rough, 0.28, c);
      }
    } else if (r.x < 0.0 && print && (in.flags & FLAG_NO_PRINT) == 0u) {
      // The print of a far spine: the title as a broken strip of words, and the author as a
      // short block at the tail.
      let mg = band_margins(bands, H);
      let end = H - mg.y - 6.0 - 22.0 * step(13.0, W);
      let strip = band01(abs(m.x - W * 0.5), -1.0, W * 0.18, fw) *
                  band01(from_top, mg.x + 4.0, mg.x + 4.0 + (end - mg.x - 4.0) * (0.55 + 0.4 * rand01(seed, 27u)), fw);
      let words = 0.55 + 0.45 * smoothstep(0.2, 0.4, vnoise(vec2<f32>(from_top * 0.05, 5.0), seed + 65u));
      let author = band01(abs(m.x - W * 0.5), -1.0, W * 0.12, fw) *
                   band01(from_top, end + 6.0, end + 18.0, fw) * step(13.0, W);
      albedo = mix(albedo, ink, (0.3 * strip * words + 0.25 * author) * smoothstep(0.8, 3.0, fw));
    }

    let xn = in.local.x * 2.0;
    if (wear <= 0.0) {
    } else if (hard) {
      let edge = min(from_top, m.y);
      let fray = (1.0 - smoothstep(0.3, 0.8 + 1.8 * wear, edge)) *
                 (0.35 + 0.4 * vnoise(uv * vec2<f32>(0.12, 0.3), seed + 17u));
      let rub = smoothstep(0.82, 1.0, abs(xn)) * vnoise(uv * vec2<f32>(0.5, 0.15), seed + 19u);
      let bare = vec3<f32>(0.42, 0.39, 0.34) * (0.6 + 0.4 * dot(base, vec3<f32>(0.33)));
      albedo = mix(albedo, mix(albedo, bare, 0.8), saturate(wear * (fray * 1.2 + rub * 0.7)));
    } else if (kind == 0u) {
      let creases = i32(wear * 4.0 + 0.5);
      let lw = 0.4;
      let cover = saturate(lw / fw);
      let pale = 0.05 + 0.13 * sqrt(saturate(luminance(base)));
      for (var i = 0; i < creases; i++) {
        let salt = 30u + u32(i);
        let xc = W * (0.2 + 0.6 * rand01(seed, salt));
        let wiggle = (vnoise(vec2<f32>(m.y * 0.04, f32(i) * 7.0), seed) - 0.5) * 2.0;
        let dist = abs(m.x - xc - wiggle);
        let on = smoothstep(0.35, 0.6, vnoise(vec2<f32>(m.y * 0.025, f32(i) * 3.0), seed + 23u));
        let line = (1.0 - smoothstep(0.5 * max(lw, fw), max(lw, fw), dist)) * on * cover;
        albedo = mix(albedo, mix(albedo, vec3<f32>(0.74, 0.72, 0.68), pale), line);
      }
      let rub = smoothstep(0.86, 1.0, abs(xn)) *
                smoothstep(0.3, 0.8, vnoise(uv * vec2<f32>(0.5, 0.025), seed + 19u));
      albedo = mix(albedo, mix(albedo, vec3<f32>(0.76, 0.74, 0.70), 0.35), saturate(wear * rub));
    }
    albedo *= (1.0 - 0.07 * (0.3 + wear) * (1.0 - smoothstep(0.0, 22.0, from_top))) *
              (0.97 + 0.06 * vnoise(uv * vec2<f32>(0.05, 0.02), seed + 61u));
    if (!hard) {
      let wave = vnoise(vec2<f32>(m.y * 0.025, 3.0), seed + 63u) - 0.5;
      slope.x += (0.03 + 0.12 * wear) * wave * detail(8.0, fw);
    }
    if (jacket && wear > 0.0) {
      let chip = (1.0 - smoothstep(0.2, 1.2, from_top)) *
                 step(0.72, vnoise(vec2<f32>(m.x * 0.8, 0.0), seed + 29u)) * wear;
      albedo = mix(albedo, vec3<f32>(0.75, 0.73, 0.68), chip);
    }

    // The normal of the outline of the spine (src/book_mesh.rs).
    let half_w = max(W * 0.5 - shp.w, 0.1);
    let xm = in.local.x * W;
    var bend = atan(2.0 * shp.z * clamp(xm, -half_w, half_w) / (half_w * half_w));
    if (abs(xm) > half_w) {
      let c = saturate((abs(xm) - half_w) / max(shp.w, 0.01));
      let a_end = abs(bend);
      bend = sign(xm) * (a_end + asin(c) * (1.0 - a_end / HALF_PI));
    }
    nl = vec3<f32>(sin(bend), 0.0, cos(bend));
    if (hard) {
      ao *= 1.0 - 0.25 * pow(abs(xn), 4.0);
    }
  } else if (in.part == PART_PAGES || in.part == PART_READ_PAGES) {
    let fore = face == 1u;
    let chord = D - (shp.z + shp.w + shp.x);
    let q = uv;
    let edge_x = min(q.x - shp.x, W - shp.x - q.x);
    let tone = page_tone(seed, wear);
    albedo = pages_texture(q.x, q.y, fw, seed, tone);
    if (face == 4u) {
      let back = saturate(1.0 - q.y / max(D * 0.8, 1.0));
      let dust = (0.1 + 0.15 * wear) * back * (0.6 + 0.4 * vnoise(q * 0.2, seed + 31u));
      albedo = mix(albedo, vec3<f32>(0.42, 0.40, 0.37), dust);
    }
    rough = 0.9;
    let depth = shp.y + 0.5;
    ao *= mix(0.55, 1.0, smoothstep(0.0, depth * 1.2, edge_x));
    if (fore) {
      let edge_y = min(q.y - shp.y, H - shp.y - q.y);
      ao *= mix(0.6, 1.0, smoothstep(0.0, depth, edge_y));
      let t = (q.x / W) * 2.0 - 1.0;
      albedo *= 0.93 + 0.07 * t * t;
    } else if (hard) {
      let hb = band01(q.y, chord - 1.4, chord + 1.0, fw);
      let stripes = step(0.5, fract(q.x / 1.1));
      let hbc = mix(in.band_color, vec3<f32>(0.78, 0.74, 0.64), stripes * detail(1.1, fw));
      albedo = mix(albedo, hbc, hb);
      ao *= mix(0.7, 1.0, smoothstep(0.0, 2.0, chord - q.y));
    }
  } else if (in.part == PART_EDGE || in.part == PART_CAP) {
    var edge = base * 0.8;
    var outer = min(uv.x, W - uv.x);
    if (in.part == PART_CAP) {
      let half_w = max(W * 0.5 - shp.w, 0.1);
      let s = clamp((m.x - W * 0.5) / half_w, -1.0, 1.0);
      outer = D - shp.z * s * s - m.z;
    }
    if (jacket) {
      edge = mix(mix(base, vec3<f32>(0.78, 0.75, 0.68), 0.35), mix(base, vec3<f32>(0.05), 0.6),
                 smoothstep(0.3, 0.45, outer));
    } else if (!hard) {
      edge = mix(base, vec3<f32>(0.78, 0.76, 0.70), 0.5);
    }
    albedo = edge;
    cover_grain(kind, uv, fw, seed, &albedo, &rough, &slope);
    if (hard && wear > 0.0) {
      let rub = smoothstep(0.45, 0.85, vnoise(uv * vec2<f32>(0.6, 0.6), seed + 37u));
      albedo = mix(albedo, vec3<f32>(0.36, 0.34, 0.30) * (0.7 + 0.3 * dot(base, vec3<f32>(0.33))),
                   saturate(wear * rub * 0.8));
    }
    if (in.part == PART_CAP) {
      ao *= 0.85;
    }
  } else if (in.part == PART_LEAF || in.part == PART_READ_LEAF) {
    albedo = page_tone(seed, wear) * 1.05;
    let joint = D - shp.z - shp.w;
    let right = in.part == PART_LEAF;
    let across = select(m.z - shp.y, joint - m.z, right);
    let puv = saturate(vec2<f32>(across / max(joint - shp.y, 1.0),
                                 (H - shp.y - m.y) / max(H - 2.0 * shp.y, 1.0)));
    if (right && (in.page & PAGE_TITLE) != 0u) {
      albedo *= textureSample(page_map, s_clamp_aniso4, puv).rgb;
    } else if ((in.page & PAGE_SPREAD) != 0u && (right || (in.page & PAGE_LEFT) != 0u)) {
      albedo *= textureSample(page_map, s_clamp_aniso4,
                              vec2<f32>(select(0.5 * puv.x, 0.5 + 0.5 * puv.x, right), puv.y)).rgb;
    }
    rough = 0.85;
    let gutter = (D - shp.z - shp.w) - m.z;
    ao *= mix(0.5, 1.0, smoothstep(0.0, 16.0, gutter));
    let edge = min(min(m.y, H - m.y), m.z);
    ao *= mix(0.8, 1.0, smoothstep(0.0, 2.0 + shp.y, edge));
  } else if (in.part == PART_INNER) {
    let pick = rand01(seed, 81u);
    let cream = mix(page_tone(seed, wear), vec3<f32>(0.80, 0.73, 0.58), 0.45);
    if (in.moved == 0u) {
      albedo = mix(page_tone(seed, wear) * 0.9, base, 0.25);
    } else if (hard) {
      if (pick < 0.5) {
        albedo = cream;
      } else {
        let paper = mix(PAPERS[u32(rand01(seed, 82u) * 5.0) % 5u], in.band_color, 0.35);
        if (pick < 0.8) {
          albedo = paper;
        } else {
          let q = vec2<f32>(D - m.z, m.y) / 9.0;
          let c = abs(fract(q + vec2<f32>(0.5 * floor(q.y), 0.0)) - 0.5);
          let motif = 1.0 - smoothstep(0.24, 0.24 + fw / 9.0, c.x + c.y);
          albedo = mix(cream, paper, 0.12 + 0.75 * motif * detail(9.0, fw));
        }
      }
      let turn = min(min(m.y, H - m.y), m.z);
      albedo = mix(base * 0.9, albedo, smoothstep(4.0 - 0.5 * fw, 4.0 + 0.5 * fw, turn));
    } else {
      albedo = select(mix(base, vec3<f32>(0.80, 0.79, 0.76), 0.25), vec3<f32>(0.80, 0.79, 0.76), pick < 0.8);
    }
    albedo *= 0.985 + 0.03 * vnoise(uv * 0.07, seed + 85u);
    if (in.board.w != 1.0 && !in.open.read &&
        (in.page & (PAGE_SPREAD | PAGE_LEFT)) == (PAGE_SPREAD | PAGE_LEFT)) {
      let joint = D - shp.z - shp.w;
      let puv = vec2<f32>((m.z - shp.y) / max(joint - shp.y, 1.0),
                          (H - shp.y - m.y) / max(H - 2.0 * shp.y, 1.0));
      if (all(puv >= vec2<f32>(0.0)) && all(puv <= vec2<f32>(1.0))) {
        albedo = page_tone(seed, wear) * 1.05 * textureSample(page_map, s_clamp_aniso4, vec2<f32>(0.5 * puv.x, puv.y)).rgb;
      }
    }
    rough = 0.85;
    let d = min(min(H - m.y, m.y), m.z);
    ao *= select(0.95, mix(0.45, 0.9, saturate(d / max(shp.y, 0.5))), in.board.w == 1.0);
  } else if (in.part == PART_LINING) {
    let stripes = step(0.5, fract(uv.x / 1.1));
    albedo = mix(in.band_color, vec3<f32>(0.78, 0.74, 0.64), stripes * detail(1.1, fw)) * 0.8;
    ao *= 0.6;
  } else if (in.part == PART_BOX && (face >= 4u || face == 1u)) {
    // The head, the tail, and the fore-edge of a far box.
    let fore = face == 1u;
    let tb = select(0.35, 2.4, hard);
    let over = select(0.0, 3.0, hard);
    let back_ = select(0.5, 3.2, hard);
    var lo: vec2<f32>;
    var hi: vec2<f32>;
    if (fore) {
      lo = vec2<f32>(tb, over);
      hi = vec2<f32>(W - tb, H - over);
    } else {
      lo = vec2<f32>(tb, over);
      hi = vec2<f32>(W - tb, D - back_);
    }
    let v = quat_rotate(quat_conj(in.rotation), frame.camera_position.xyz - in.world);
    var vf: vec3<f32>;
    if (fore) {
      vf = vec3<f32>(-v.x, v.y, -v.z);
    } else if (face == 4u) {
      vf = vec3<f32>(v.x, v.z, v.y);
    } else {
      vf = vec3<f32>(v.x, v.z, -v.y);
    }
    let p = uv;
    let opening = all(p > lo) && all(p < hi);
    if (!opening) {
      var edge = base * 0.8;
      if (jacket) {
        var outer: f32;
        if (fore) {
          outer = min(p.x, W - p.x);
        } else {
          outer = min(min(p.x, W - p.x), D - p.y);
        }
        edge = mix(base * 0.8, mix(base, vec3<f32>(0.05), 0.65), step(0.35, outer));
      } else if (!hard) {
        edge = mix(base, vec3<f32>(0.78, 0.76, 0.70), 0.5);
      }
      albedo = edge;
      cover_grain(kind, uv, fw, seed, &albedo, &rough, &slope);
    } else {
      var q = p;
      if (over > 0.0) {
        q = p - vf.xy / max(vf.z, 1e-3) * over;
      }
      if (all(q > lo) && all(q < hi)) {
        let tone = page_tone(seed, wear);
        var pages = pages_texture(q.x, q.y, fw, seed, tone);
        if (face == 4u) {
          let back = saturate(1.0 - q.y / max(D * 0.8, 1.0));
          let dust = (0.1 + 0.15 * wear) * back * (0.6 + 0.4 * vnoise(q * 0.2, seed + 31u));
          pages = mix(pages, vec3<f32>(0.42, 0.40, 0.37), dust);
        }
        albedo = pages;
        rough = 0.9;
        let edge_d = min(min(q.x - lo.x, hi.x - q.x), min(q.y - lo.y, hi.y - q.y));
        if (hard) {
          ao *= mix(0.45, 1.0, smoothstep(0.0, 3.0, edge_d));
          if (!fore) {
            let hb = band01(q.y, hi.y - 1.6, hi.y + 2.0, fw);
            let stripes = step(0.5, fract(q.x / 1.1));
            let hbc = mix(in.band_color, vec3<f32>(0.78, 0.74, 0.64), stripes * detail(1.1, fw));
            albedo = mix(albedo, hbc, hb);
          }
        } else {
          ao *= mix(0.8, 1.0, smoothstep(0.0, 1.0, edge_d));
        }
        if (fore) {
          let t = (q.x / W) * 2.0 - 1.0;
          albedo *= 0.93 + 0.07 * t * t;
        }
      } else {
        albedo = mix(base, vec3<f32>(0.72, 0.68, 0.60), 0.5) * 0.5;
        ao *= 0.45;
      }
    }
  } else {
    // The covers: a little darker than the spine.
    cover_grain(kind, uv, fw, seed, &albedo, &rough, &slope);
    albedo *= 0.94;
    var from_spine = uv.x;
    if (face == 3u) {
      from_spine = D - uv.x;
    }
    if (hard) {
      let g = (from_spine - 7.5) / 1.0;
      let groove = exp(-g * g);
      let dg = -2.0 * g * groove;
      slope.x -= 0.45 * dg * select(-1.0, 1.0, face == 2u) * detail(1.0, fw);
      ao *= 1.0 - 0.2 * groove;
    }
    if (in.cover != 0u && face == 2u) {
      let cuv = vec2<f32>(from_spine / D, 1.0 - m.y / H);
      albedo = textureSample(cover_map, s_clamp_aniso4, cuv).rgb;
      rough = 0.45;
      metal = 0.0;
    }
    let corner = length(vec2<f32>(D - from_spine, min(m.y, H - m.y)));
    let rubbed = (1.0 - smoothstep(0.0, 3.5 + 3.0 * wear, corner)) * wear;
    albedo = mix(albedo, vec3<f32>(0.55, 0.52, 0.47) * (0.5 + dot(base, vec3<f32>(0.5))), rubbed * 0.6);
  }

  // The fine relief tilts the normal against its slope, along the tangents of the face.
  {
    var tu = vec3<f32>(1.0, 0.0, 0.0);
    if (face == 1u) {
      tu = vec3<f32>(-1.0, 0.0, 0.0);
    } else if (face == 2u) {
      tu = vec3<f32>(0.0, 0.0, -1.0);
    } else if (face == 3u) {
      tu = vec3<f32>(0.0, 0.0, 1.0);
    }
    let tv = select(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 1.0, 0.0), face < 4u);
    nl -= tu * slope.x + tv * slope.y;
  }

  // Softened edges of the box.
  {
    let r = select(0.6, 1.1, hard);
    let de = detail(r * 3.0, fw) * 1.2;
    let dist = (0.5 - abs(in.local)) * sz;
    let t = (1.0 - saturate(dist / r)) * de * sign(in.local);
    var keep: vec3<f32>;
    if (face < 2u) {
      keep = vec3<f32>(select(1.0, 0.0, face == 0u), 1.0, 0.0);
    } else if (face < 4u) {
      keep = vec3<f32>(0.0, 1.0, 1.0);
    } else {
      keep = vec3<f32>(1.0, 0.0, 1.0);
    }
    nl = normalize(nl + t * keep);
  }

  // The contact shadow where the book stands.
  if (in.moved == 0u) {
    ao *= mix(0.45, 1.0, smoothstep(0.0, 14.0, m.y));
    if (face == 5u) {
      ao *= 0.4;
    }
  }

  var s = surface_defaults();
  s.position = in.world;
  let n = normalize(quat_rotate(in.rotation, quat_rotate(in.board, nl)));
  s.normal = n;
  s.albedo = albedo;
  s.roughness = rough;
  s.metalness = metal;
  s.occlusion = vec3<f32>(ao);
  return s;
}

// A shoulder for the light of a book (see `book_shoulder` in shaders/scene.metal).
fn book_shoulder(c: vec3<f32>) -> vec3<f32> {
  let k = select(1.0, frame.env.w, frame.env.w > 0.0);
  let l = luminance(c) * k;
  if (l <= 3.0) {
    return c;
  }
  let x = l - 3.0;
  return c * ((3.0 + x / (1.0 + x / 3.0)) / l);
}

// The baked light of a book: its own samples in its place, the probes when it is moved.
fn book_baked_light(s: ptr<function, SurfaceParams>, in: BookIn) {
  if (frame.gi.x < 0.5) {
    (*s).occlusion *= in.occlusion;
    return;
  }
  (*s).baked = true;
  (*s).baked_lamps = true;
  if (in.moved != 0u) {
    let p = (*s).position + in.light_shift;
    (*s).baked_light = probe_light(frame.probes, p, (*s).normal);
    (*s).sun_visibility = held_sun_visibility(p, (*s).normal);
    let w = draw.under_v.w;
    if (w > 0.0) {
      let q = vec3<f32>((*s).position.x, (*s).position.z, 1.0);
      let uv = vec2<f32>(dot(draw.under_u.xyz, q), dot(draw.under_v.xyz, q));
      let e = textureSampleLevel(light_map, s_clamp, uv, 0.0);
      var under = e.rgb * mix(0.5, 1.0, saturate((*s).normal.y));
      var sun_on_top = vec3<f32>(0.0);
      if (frame.sun_direction.w > 0.5) {
        sun_on_top = frame.sun_color.rgb * saturate(e.a) * saturate(frame.sun_direction.y) / PI;
      }
      under += (1.0 - saturate((*s).normal.y)) * 0.5 * 0.4 * (e.rgb + sun_on_top);
      var visible = saturate(e.a);
      if (frame.sun_direction.w > 0.5 && dot((*s).normal, frame.sun_direction.xyz) > 0.0) {
        let map = sun_visibility((*s).position, (*s).normal, false, -1.0, false, true);
        if (map >= 0.0) {
          visible = map;
        }
      }
      (*s).baked_light = mix((*s).baked_light, under, w);
      (*s).sun_visibility = mix((*s).sun_visibility, visible, w);
    }
  } else {
    let e = book_light(in.index, in.face, in.local);
    var l = e.rgb;
    if (in.face == 4u) {
      let top = book_light(in.index, 0u, vec3<f32>(0.0, 0.5, 0.5));
      let from_spine = (0.5 - in.local.z) * in.size.z * 1000.0;
      l = mix(l, max(l, top.rgb * 0.55), exp(-from_spine / 35.0));
    }
    if (in.face == 2u || in.face == 3u) {
      // A side: the part near the head or the spine sees the room, as the head does.
      let in_mm = vec2<f32>(0.5 - in.local.z, 0.5 - in.local.y) * in.size.zy * 1000.0;
      let open = exp(-min(in_mm.x, in_mm.y) / 60.0);
      l = max(l, book_light(in.index, 4u, in.local).rgb * 0.5 * open);
    }
    (*s).baked_light = l * bent_light((*s).normal, in.normal);
    (*s).sun_visibility = saturate(e.a);
    if (frame.sun_direction.w > 0.5 && dot(in.normal, frame.sun_direction.xyz) > 0.0) {
      let map = sun_visibility((*s).position, in.normal, false, -1.0, false, true);
      if (map >= 0.0) {
        (*s).sun_visibility = map;
      }
    }
  }
}

@fragment
fn book_spine_fragment(out: BookOut) -> @location(0) vec4<f32> {
  let in = book_in(out);
  var s = book_surface(in, true);
  book_baked_light(&s, in);
  if (in.moved == 0u) {
    ssao_apply(&s, out.position);
  }
  if (frame.gi.z > 0.5) {
    specular_aa(&s);
  }
  return vec4<f32>(book_shoulder(shade(s)), 1.0);
}

@fragment
fn book_fragment(out: BookOut) -> @location(0) vec4<f32> {
  let in = book_in(out);
  var s = book_surface(in, false);
  book_baked_light(&s, in);
  if (in.moved == 0u) {
    ssao_apply(&s, out.position);
    if (in.face >= 4u) {
      s.ssao = mix(1.0, s.ssao, 0.3);
      s.sun_contact = mix(1.0, s.sun_contact, 0.3);
    } else if (in.face == 2u || in.face == 3u) {
      s.ssao = mix(1.0, s.ssao, 0.5);
    }
  }
  if (frame.gi.z > 0.5) {
    specular_aa(&s);
  }
  return vec4<f32>(book_shoulder(shade(s)), 1.0);
}

// ---------------------------------------------------------------------------------------
// The markers: paper slips that stick out of the head, and ribbons that hang below the book.

struct MarkerOut {
  @builtin(position) position: vec4<f32>,
  @location(0) world: vec3<f32>,
  @location(1) normal: vec3<f32>,
  // x: across the ribbon (-0.5 to 0.5); y: mm from the lower end of the box.
  @location(2) box_: vec2<f32>,
  @location(3) @interpolate(flat) kind: u32,
  @location(4) @interpolate(flat) part: u32,
  @location(5) @interpolate(flat) seed: u32,
  @location(6) @interpolate(flat) occlusion: f32,
  @location(7) @interpolate(flat) book: u32,
  @location(8) @interpolate(flat) moved: u32,
  @location(9) @interpolate(flat) light_shift: vec3<f32>,
}

// The box of part `part` of the marker of a book, in the frame of the book (metres).
struct MarkerBox {
  exists: bool,
  centre: vec3<f32>,
  half_size: vec3<f32>,
  yaw: f32,
}

fn marker_box(b: Book, part: u32) -> MarkerBox {
  var r: MarkerBox;
  r.exists = false;
  r.centre = vec3<f32>(0.0);
  r.half_size = vec3<f32>(0.0);
  r.yaw = 0.0;
  let kind = b.flags & 3u;
  let seed = style_seed(b.style);
  let w = b.size.x;
  let h = b.size.y;
  let d = b.size.z;
  if (kind == 2u || kind == 3u) {
    var out = 0.016 + 0.006 * rand01(seed, 41u);
    let above = b.flags >> 24u;
    if (above > 0u) {
      out = clamp(f32(above) * 0.001 - 0.004, 0.003, out);
    }
    let sh = min(0.075, h * 0.45);
    let sd = min(0.03, d * 0.3);
    let side = select(-1.0, 1.0, rand01(seed, 43u) < 0.5);
    let x = (rand01(seed, 42u) - 0.5) * 0.2 * w;
    let z = d * 0.5 - 0.016 - sd * 0.5;
    let room = max(0.5 * w - abs(x) - 0.0015, 0.0);
    let most = asin(clamp(room / (sd * 0.5), 0.0, 1.0));
    r.yaw = side * min(0.1, most);
    if (part == 0u) {
      let inside = sh - out;
      r.centre = vec3<f32>(x, h * 0.5 - inside * 0.5, z);
      r.half_size = vec3<f32>(0.0002, inside * 0.5, sd * 0.5);
    } else {
      r.centre = vec3<f32>(x, h * 0.5 + out * 0.5, z);
      r.half_size = vec3<f32>(0.0002, out * 0.5, sd * 0.5);
    }
    r.exists = true;
    return r;
  }
  if (kind == 1u) {
    let progress = f32((b.flags >> 8u) & 255u) / 255.0;
    let lead = f32((b.flags >> 16u) & 255u) * 0.001;
    let hang = 0.012 + 0.045 * progress;
    let x = clamp(w * 0.15, -w * 0.5 + 0.004, w * 0.5 - 0.004);
    let t = 0.0003;
    if (part == 0u) {
      let z = select(d * 0.5 - 0.006, d * 0.5 + lead, lead > 0.0);
      let top = select(-h * 0.5 + 0.02, -h * 0.5 + 2.0 * t, lead > 0.0);
      let bottom = -h * 0.5 - hang;
      r.centre = vec3<f32>(x, (top + bottom) * 0.5, z);
      r.half_size = vec3<f32>(0.0035, (top - bottom) * 0.5, t);
      r.exists = true;
      return r;
    }
    if (lead <= 0.0) {
      return r;
    }
    let z0 = d * 0.5 - 0.02;
    let z1 = d * 0.5 + lead + t;
    r.centre = vec3<f32>(x, -h * 0.5 + t, (z0 + z1) * 0.5);
    r.half_size = vec3<f32>(0.0035, t, (z1 - z0) * 0.5);
    r.exists = true;
    return r;
  }
  return r;
}

fn turn_y(v: vec3<f32>, a: f32) -> vec3<f32> {
  let c = cos(a);
  let s = sin(a);
  return vec3<f32>(c * v.x + s * v.z, v.y, -s * v.x + c * v.z);
}

@vertex
fn marker_vertex(@builtin(vertex_index) vid: u32, @builtin(instance_index) iid: u32) -> MarkerOut {
  let index = markers[iid];
  let b = book_at(index);
  let part = vid / 36u;
  var face: u32;
  let unit = book_local(vid % 36u, &face);
  var out: MarkerOut;
  let mb = marker_box(b, part);
  let local = mb.centre + turn_y(unit * 2.0 * mb.half_size, mb.yaw);
  out.world = b.position + quat_rotate(b.rotation, local);
  out.position = in_hand(frame.view_proj * vec4<f32>(out.world, 1.0));
  if (!mb.exists || is_hidden(index)) {
    out.position = vec4<f32>(0.0, 0.0, -1.0, 1.0);
  }
  out.normal = quat_rotate(b.rotation, turn_y(FACE_NORMAL[face], mb.yaw));
  out.box_ = vec2<f32>(unit.x, (unit.y + 0.5) * mb.half_size.y * 2000.0);
  out.kind = b.flags & 3u;
  out.part = part;
  out.seed = style_seed(b.style);
  out.occlusion = b.occlusion;
  out.book = index;
  out.moved = draw.moved;
  out.light_shift = draw_light_shift();
  return out;
}

@vertex
fn marker_shadow_vertex(@builtin(vertex_index) vid: u32, @builtin(instance_index) iid: u32) -> @builtin(position) vec4<f32> {
  let b = book_at(markers[iid]);
  let part = vid / 36u;
  var face: u32;
  let unit = book_local(vid % 36u, &face);
  let mb = marker_box(b, part);
  if (!mb.exists) {
    return vec4<f32>(0.0, 0.0, -1.0, 1.0);
  }
  let local = mb.centre + turn_y(unit * 2.0 * mb.half_size, mb.yaw);
  let world = b.position + quat_rotate(b.rotation, local);
  return frame.view_proj * vec4<f32>(world, 1.0);
}

const RIBBONS = array<vec3<f32>, 4>(vec3<f32>(0.32, 0.025, 0.035), vec3<f32>(0.03, 0.05, 0.16),
                                    vec3<f32>(0.04, 0.12, 0.06), vec3<f32>(0.55, 0.38, 0.12));
const SLIPS = array<vec3<f32>, 4>(vec3<f32>(0.78, 0.72, 0.60), vec3<f32>(0.74, 0.66, 0.50),
                                  vec3<f32>(0.80, 0.77, 0.70), vec3<f32>(0.68, 0.72, 0.66));

@fragment
fn marker_fragment(in: MarkerOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
  var s = surface_defaults();
  s.position = in.world;
  s.normal = normalize(in.normal);
  s.occlusion = vec3<f32>(in.occlusion);
  if (frame.gi.x > 0.5) {
    s.baked = true;
    s.baked_lamps = true;
    s.occlusion = vec3<f32>(1.0);
    if (in.moved != 0u) {
      let p = s.position + in.light_shift;
      s.baked_light = probe_light(frame.probes, p, s.normal);
      s.sun_visibility = held_sun_visibility(p, s.normal);
    } else {
      var e: vec4<f32>;
      if (in.kind == 1u) {
        e = book_light(in.book, 0u, vec3<f32>(0.0, -0.5, 0.5));
      } else {
        e = book_light(in.book, 4u, vec3<f32>(0.0));
        let top = book_light(in.book, 0u, vec3<f32>(0.0, 0.5, 0.5));
        e = vec4<f32>(max(e.rgb, top.rgb * 0.75), max(e.a, top.a * 0.75));
      }
      s.baked_light = e.rgb;
      s.sun_visibility = saturate(e.a);
    }
  }
  if (in.kind == 1u) {
    // A satin ribbon, its end cut in a V.
    if (in.part == 0u && in.box_.y < 4.0 * (1.0 - 2.0 * abs(in.box_.x))) {
      discard;
    }
    let c = RIBBONS[u32(rand01(in.seed, 51u) * 4.0) & 3u];
    let threads = 0.92 + 0.08 * sin(in.box_.x * 60.0);
    s.albedo = c * threads;
    s.roughness = 0.38;
  } else {
    var paper: vec3<f32>;
    if (in.kind == 2u) {
      paper = book_u.accent.rgb;
    } else {
      paper = SLIPS[u32(rand01(in.seed, 52u) * 4.0) & 3u];
    }
    s.albedo = paper;
    s.roughness = 0.85;
  }
  if (!front) {
    s.normal = -s.normal;
  }
  return vec4<f32>(shade(s), 1.0);
}

// ---------------------------------------------------------------------------------------
// The contact shadows of the books in their places (see shaders/scene.metal).

struct ContactOut {
  @builtin(position) position: vec4<f32>,
  @location(0) mm: vec2<f32>,
  @location(1) @interpolate(flat) half_width: f32,
  @location(2) @interpolate(flat) reach: f32,
  @location(3) @interpolate(flat) strength: f32,
}

@vertex
fn contact_vertex(@builtin(vertex_index) vid: u32, @builtin(instance_index) iid: u32) -> ContactOut {
  let b = book_at(iid);
  let reach = half_at(contacts[iid / 2u], iid);
  let size = b.size;
  let margin = 0.008;
  let c = QUAD_CORNER[vid];
  var out: ContactOut;
  if (draw.moved != 0u) {
    let mg = 0.03;
    let d = size.z;
    let beyond = select(0.0, d, draw.open > 1.6);
    let z0 = -0.5 * d;
    let z1 = 0.5 * d + beyond;
    let zc = 0.5 * (z0 + z1);
    let y = mix(-0.5 * size.y - mg, 0.5 * size.y + mg, c.x);
    let z = mix(z0 - mg, z1 + mg, c.y);
    let local = vec3<f32>(-0.5 * size.x - 0.001, y, z);
    out.position = frame.view_proj * vec4<f32>(b.position + quat_rotate(b.rotation, local), 1.0);
    if (reach <= 0.0) {
      out.position = vec4<f32>(0.0, 0.0, -1.0, 1.0);
    }
    out.mm = vec2<f32>(y, z - zc) * 1000.0;
    out.half_width = 0.5 * size.y * 1000.0;
    out.reach = -0.5 * (z1 - z0) * 1000.0;
    out.strength = reach;
    return out;
  }
  let x = mix(-0.5 * size.x - margin, 0.5 * size.x + margin, c.x);
  let z = mix(0.5 * size.z - 0.02, 0.5 * size.z + reach, c.y);
  let local = vec3<f32>(x, -0.5 * size.y + 0.0004, z);
  out.position = frame.view_proj * vec4<f32>(b.position + quat_rotate(b.rotation, local), 1.0);
  if (reach <= 0.0 || is_hidden(iid)) {
    out.position = vec4<f32>(0.0, 0.0, -1.0, 1.0);
  }
  out.mm = vec2<f32>(x, z - 0.5 * size.z) * 1000.0;
  out.half_width = 0.5 * size.x * 1000.0;
  out.reach = reach * 1000.0;
  out.strength = 1.0;
  return out;
}

@fragment
fn contact_fragment(in: ContactOut) -> @location(0) vec4<f32> {
  if (in.reach < 0.0) {
    let out_of = max(abs(in.mm) - vec2<f32>(in.half_width, -in.reach), vec2<f32>(0.0));
    let shade_ = 0.55 * exp(-length(out_of) / 10.0) * in.strength;
    return vec4<f32>(vec3<f32>(1.0 - shade_), 1.0);
  }
  let dx = max(abs(in.mm.x) - in.half_width, 0.0);
  let dz = max(in.mm.y, 0.0);
  let dist = length(vec2<f32>(dx, dz));
  let shade_ = 0.6 * exp(-dist / 5.0) * saturate((in.reach - dz) / 4.0);
  return vec4<f32>(vec3<f32>(1.0 - shade_), 1.0);
}

// ---------------------------------------------------------------------------------------
// The depth pass of the screen-space occlusion (shaders/ao.metal): the distance along the
// view axis of each pixel.

@fragment
fn ao_depth_fragment(@builtin(position) pos: vec4<f32>) -> @location(0) f32 {
  return frame.ao.w / (pos.z + frame.ao.z);
}
