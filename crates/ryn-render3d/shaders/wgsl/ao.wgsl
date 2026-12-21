// The screen-space ambient occlusion (docs/engine/render3d.md, "Screen-space occlusion"): the
// horizon-based occlusion of each pixel and the blur over the 4 × 4 pattern of its
// directions. The translation of shaders/ao.metal; the depth pass is `ao_depth_fragment`
// in scene.wgsl.

// The values of the occlusion passes (AoUniforms of src/gpu.rs).
struct AoUniforms {
  proj: vec4<f32>,   // x: 1 / proj[0][0], y: 1 / proj[1][1], z, w: a and b of the depth
  area: vec4<f32>,   // xy: the size of the occlusion area in pixels, zw: 1 / that size
  params: vec4<f32>, // x: radius (m), y: the largest radius in pixels, z: pixels per metre at 1 m, w: falloff
  fade: vec4<f32>,   // x, y: the distances over which the occlusion fades out; z: the vertical shift of the lens
  sun: vec4<f32>,    // xyz: toward the sun in view space, w: 1 if the frame has a sun
}

@group(0) @binding(0) var<uniform> u: AoUniforms;
@group(0) @binding(1) var source: texture_2d<f32>;

// The distance along the view axis where nothing is drawn.
const AO_FAR: f32 = 1.0e4;

fn ao_view(p: vec2<f32>, t: f32) -> vec3<f32> {
  let ndc = vec2<f32>(p.x * u.area.z * 2.0 - 1.0, 1.0 - p.y * u.area.w * 2.0);
  return vec3<f32>(ndc.x * u.proj.x * t, (ndc.y + u.fade.z) * u.proj.y * t, -t);
}

fn ao_point(p: vec2<i32>) -> vec3<f32> {
  let q = clamp(p, vec2<i32>(0), vec2<i32>(u.area.xy) - 1);
  return ao_view(vec2<f32>(q) + 0.5, textureLoad(source, q, 0).r);
}

// A 4 × 4 ordered dither: the direction and the step offset of each pixel.
const BAYER4 = array<f32, 16>(0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0,
                              3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);

fn fast_acos(x: f32) -> f32 {
  let ax = abs(x);
  let r = (-0.156583 * ax + HALF_PI) * sqrt(max(1.0 - ax, 0.0));
  return select(PI - r, r, x >= 0.0);
}

const AO_SLICES: i32 = 2;
const AO_STEPS: i32 = 4;

// The pixel of the occlusion area where the view-space point q shows.
fn ao_pixel(q: vec3<f32>) -> vec2<f32> {
  let t = -q.z;
  let ndc = vec2<f32>(q.x / (u.proj.x * t), q.y / (u.proj.y * t) - u.fade.z);
  return vec2<f32>((ndc.x + 1.0) * 0.5 * u.area.x, (1.0 - ndc.y) * 0.5 * u.area.y);
}

const SUN_STEPS: i32 = 12;
const SUN_REACH: f32 = 1.2;
const SUN_THICKNESS: f32 = 0.12;

// The screen-space shadow of the sun (docs/engine/render3d.md, "Screen-space occlusion").
fn sun_contact(p: vec3<f32>, n: vec3<f32>, t: f32, k: u32) -> f32 {
  let l = u.sun.xyz;
  if (u.sun.w < 0.5 || dot(n, l) <= 0.0) {
    return 1.0;
  }
  let jitter = fract(BAYER4[(k * 11u + 3u) & 15u] / 16.0 + 0.03125);
  let start = p + n * (0.004 + 0.002 * t);
  var shadow = 0.0;
  for (var i = 0; i < SUN_STEPS; i++) {
    let f = (f32(i) + jitter) / f32(SUN_STEPS);
    let d = SUN_REACH * f * f + 0.01;
    let q = start + l * d;
    if (q.z > -0.05) {
      break;
    }
    let px = ao_pixel(q);
    if (any(px < vec2<f32>(0.0)) || any(px >= u.area.xy)) {
      break;
    }
    let ts = textureLoad(source, vec2<i32>(px), 0).r;
    let behind = -q.z - ts;
    if (behind > 0.01 && behind < SUN_THICKNESS + 0.02 * d) {
      shadow = max(shadow, 1.0 - f * 0.5);
    }
  }
  return 1.0 - shadow;
}

@fragment
fn ao_fragment(in: FullscreenOut) -> @location(0) vec4<f32> {
  let pix = vec2<i32>(in.position.xy);
  let t = textureLoad(source, pix, 0).r;
  if (t >= AO_FAR * 0.5) {
    return vec4<f32>(1.0, AO_FAR, 1.0, 0.0);
  }
  let p = ao_view(vec2<f32>(pix) + 0.5, t);
  let l = ao_point(pix - vec2<i32>(1, 0));
  let r = ao_point(pix + vec2<i32>(1, 0));
  let tp = ao_point(pix - vec2<i32>(0, 1));
  let bt = ao_point(pix + vec2<i32>(0, 1));
  // At the edge of the area one neighbour is the pixel itself: its step is zero, and the
  // normal of a zero step is NaN (Vulkan gave the first row and column no light). There the
  // normal takes the other neighbour.
  let last = vec2<i32>(u.area.xy) - 1;
  let dx = select(select(p - l, r - p, abs(r.z - p.z) < abs(p.z - l.z) || pix.x <= 0), p - l, pix.x >= last.x);
  let dy = select(select(p - tp, bt - p, abs(bt.z - p.z) < abs(p.z - tp.z) || pix.y <= 0), p - tp, pix.y >= last.y);
  var n = normalize(cross(dy, dx));
  let v = normalize(-p);
  if (dot(n, v) < 0.0) {
    n = -n;
  }

  let k = u32(pix.x & 3) + u32(pix.y & 3) * 4u;
  let far = smoothstep(u.fade.x, u.fade.y, t);
  let sun = mix(sun_contact(p, n, t, k), 1.0, far);
  let radius = u.params.x;
  let radius_px = min(radius * u.params.z / t, u.params.y);
  if (radius_px < 1.0 || t >= u.fade.y) {
    return vec4<f32>(1.0, t, sun, 0.0);
  }
  let noise_dir = BAYER4[k] / 16.0;
  let noise_step = fract(BAYER4[(k * 7u + 5u) & 15u] / 16.0 + 0.03125);
  let step_px = radius_px / f32(AO_STEPS);
  let falloff_from = radius * (1.0 - u.params.w);
  let falloff_mul = -1.0 / max(radius * u.params.w, 1e-4);

  var visibility = 0.0;
  for (var s = 0; s < AO_SLICES; s++) {
    let phi = (f32(s) + noise_dir) * PI / f32(AO_SLICES);
    let dir = vec2<f32>(cos(phi), sin(phi));
    // The direction of the slice in view space: the screen's y points down.
    let dir3 = vec3<f32>(dir.x, -dir.y, 0.0);
    let ortho = dir3 - dot(dir3, v) * v;
    let axis = normalize(cross(dir3, v));
    let pn = n - axis * dot(n, axis);
    let pn_len = length(pn);
    if (pn_len < 1e-4) {
      visibility += 1.0;
      continue;
    }
    let cos_n = clamp(dot(pn, v) / pn_len, -1.0, 1.0);
    let ang_n = select(1.0, -1.0, dot(ortho, pn) < 0.0) * fast_acos(cos_n);
    let low0 = cos(ang_n + HALF_PI);
    let low1 = cos(ang_n - HALF_PI);
    var h0 = low0;
    var h1 = low1;
    for (var j = 0; j < AO_STEPS; j++) {
      let o = (f32(j) + noise_step) * step_px + 1.0;
      let off = dir * o;
      let s0 = ao_point(vec2<i32>(vec2<f32>(pix) + 0.5 + off)) - p;
      let s1 = ao_point(vec2<i32>(vec2<f32>(pix) + 0.5 - off)) - p;
      let l0 = length(s0);
      let l1 = length(s1);
      let c0 = dot(s0, v) / max(l0, 1e-5);
      let c1 = dot(s1, v) / max(l1, 1e-5);
      let w0 = saturate((l0 - falloff_from) * falloff_mul + 1.0);
      let w1 = saturate((l1 - falloff_from) * falloff_mul + 1.0);
      h0 = max(h0, mix(low0, c0, w0));
      h1 = max(h1, mix(low1, c1, w1));
    }
    var a1 = fast_acos(h0);
    var a0 = -fast_acos(h1);
    a0 = ang_n + max(a0 - ang_n, -HALF_PI);
    a1 = ang_n + min(a1 - ang_n, HALF_PI);
    let sin_n = sin(ang_n);
    let arc0 = (cos_n + 2.0 * a0 * sin_n - cos(2.0 * a0 - ang_n)) * 0.25;
    let arc1 = (cos_n + 2.0 * a1 * sin_n - cos(2.0 * a1 - ang_n)) * 0.25;
    visibility += pn_len * (arc0 + arc1);
  }
  return vec4<f32>(mix(saturate(visibility / f32(AO_SLICES)), 1.0, far), t, sun, 0.0);
}

// The blur over the 4 × 4 pattern: the mean of the neighbours at a similar distance.
@fragment
fn ao_blur_fragment(in: FullscreenOut) -> @location(0) vec4<f32> {
  let pix = vec2<i32>(in.position.xy);
  let hi = vec2<i32>(u.area.xy) - 1;
  let c = textureLoad(source, pix, 0);
  var sum = vec2<f32>(0.0);
  var weight = 0.0;
  for (var y = -2; y < 2; y++) {
    for (var x = -2; x < 2; x++) {
      let s = textureLoad(source, clamp(pix + vec2<i32>(x, y), vec2<i32>(0), hi), 0);
      let w = saturate(1.0 - abs(s.y - c.y) / (0.04 * c.y + 0.01));
      sum += s.xz * w;
      weight += w;
    }
  }
  var m = c.xz;
  if (weight > 0.0) {
    m = sum / weight;
  }
  return vec4<f32>(m.x, c.y, m.y, 0.0);
}
