// The light bake (docs/engine/render3d.md, "Baked light"): compute kernels that trace rays through
// the bounding-volume hierarchy of the scene and gather the light of each light-map texel,
// each book sample, and each probe direction. The translation of shaders/bake.metal with
// the software tracer only: wgpu has no ray queries on every GPU of Linux (docs/engine/render3d.md,
// "Linux").
//
// Every invocation bakes one point with a fixed sequence of samples: the result does not
// depend on the dispatch, so that a bake is deterministic.
//
// The tables of the scene (the triangles with their light-map coordinates, the materials,
// the emitters, the books, the lamps, and the geometry of the triangles) are one table of
// vec4 (`scene`), at the bases of `params.scene_a` and `params.scene_b`: the limits of
// WebGPU allow 8 storage buffers in one stage. The hierarchy and the tables are textures of
// RGBA32Float, 8192 values a row (`table_xy`): they grow with the triangles, and a storage
// binding of lavapipe holds 128 MiB.

// position.w: the kind (0 texel, 1 book sample, 2 probe direction); normal.w: for a texel,
// x | y << 16.
struct BakePoint {
  position: vec4<f32>,
  normal: vec4<f32>,
}

struct BakeParams {
  sun_direction: vec4<f32>, // w: 1 if there is a sun
  sun_color: vec4<f32>,     // rgb: irradiance; w: the cosine of the half angle of the sun
  sky: vec4<f32>,           // rgb: the radiance of the sky
  misc: vec4<f32>,          // x: lamp radius, y: ray offset, z: page albedo, w: the share of the indirect light
  counts: vec4<u32>,        // x: lamps, y: gather samples, z: pass, w: first point
  sizes: vec4<u32>,         // x: points, y: shadow samples, z: atlas width, w: atlas height
  bases: vec4<u32>,         // x: the first book point, y: the first probe point, z: the first ray of this batch, w: the rays of a batch
  emitters: vec4<u32>,      // x: emissive triangles, y: their samples for each point
  probes: ProbeGrid,
  sky_zenith: vec4<f32>,    // rgb: the sky straight up; w: 1 if the sky has a gradient
  sky_ground: vec4<f32>,    // rgb: the light from below the horizon
  scene_a: vec4<u32>,       // the bases in `scene` (in vec4): the triangles, the materials, the emitters, the books
  scene_b: vec4<u32>,       // the lamps, the geometry of the triangles
}

@group(0) @binding(0) var<storage, read> points: array<BakePoint>;
@group(0) @binding(1) var<uniform> params: BakeParams;
// A node of the stackless hierarchy (src/light/bvh.rs, SkipNode): (min, leaf bits),
// (max, skip).
@group(0) @binding(2) var nodes_table: texture_2d<f32>;
// A primitive: a = (v0, id), b = (e1, -), c = (e2, -) of a triangle; a = (centre, id with
// bit 31), b = (half size, -), c = rotation of a book box.
@group(0) @binding(3) var prims_table: texture_2d<f32>;
@group(0) @binding(4) var scene_table: texture_2d<f32>;
@group(0) @binding(5) var<storage, read> previous: array<vec4<f32>>;
@group(0) @binding(6) var<storage, read> direct_in: array<vec4<f32>>;
@group(0) @binding(7) var<storage, read_write> out: array<vec4<f32>>;
@group(0) @binding(8) var<storage, read_write> acc: array<vec4<f32>>;
@group(0) @binding(9) var atlas_in: texture_2d<f32>;
// filter::linear, address::clamp_to_edge.
@group(0) @binding(10) var s_linear: sampler;
@group(0) @binding(11) var<storage, read_write> contact_out: array<f32>;
// The count of the contact and the scatter kernels, or the step of the denoise.
@group(0) @binding(12) var<uniform> small: vec4<u32>;
@group(0) @binding(13) var atlas_w: texture_storage_2d<rgba16float, write>;
@group(0) @binding(14) var src: texture_2d<f32>;
@group(0) @binding(15) var charts: texture_2d<u32>;

const TRI_LIGHT_MAP: u32 = 1u;
const TRI_DOUBLE_SIDED: u32 = 2u;
const TRI_PROBES: u32 = 4u;
const BOX_BIT: u32 = 0x80000000u;
const T_MIN: f32 = 1e-4;

fn point_kind(pt: BakePoint) -> u32 { return bitcast<u32>(pt.position.w); }

// The value i of a table is at (i mod 8192, i / 8192): `TABLE_WIDTH` of
// src/wgpu_backend/baker.rs.
fn table_xy(i: u32) -> vec2<u32> { return vec2<u32>(i & 8191u, i >> 13u); }
fn node_value(i: u32) -> vec4<f32> { return textureLoad(nodes_table, table_xy(i), 0); }
fn prim_value(i: u32) -> vec4<f32> { return textureLoad(prims_table, table_xy(i), 0); }
fn scene_value(i: u32) -> vec4<f32> { return textureLoad(scene_table, table_xy(i), 0); }

// The tables of `scene`.
struct BakeTri {
  uv0: vec2<f32>,
  uv1: vec2<f32>,
  uv2: vec2<f32>,
  material: u32,
  flags: u32, // 1: light map, 2: double sided, 4: probes
}

fn tri_at(i: u32) -> BakeTri {
  let a = scene_value(params.scene_a.x + i * 2u);
  let b = scene_value(params.scene_a.x + i * 2u + 1u);
  var t: BakeTri;
  t.uv0 = a.xy;
  t.uv1 = a.zw;
  t.uv2 = b.xy;
  t.material = bitcast<u32>(b.z);
  t.flags = bitcast<u32>(b.w);
  return t;
}

fn material_albedo(m: u32) -> vec3<f32> { return scene_value(params.scene_a.y + m * 2u).rgb; }
fn material_emissive(m: u32) -> vec3<f32> { return scene_value(params.scene_a.y + m * 2u + 1u).rgb; }

// An emissive triangle: its triangle, the sum of the weights up to and with it, its area.
struct Emitter {
  tri: u32,
  cdf: f32,
  area: f32,
}

fn emitter_at(i: u32) -> Emitter {
  let v = scene_value(params.scene_a.z + i);
  var e: Emitter;
  e.tri = bitcast<u32>(v.x);
  e.cdf = v.y;
  e.area = v.z;
  return e;
}

struct Book {
  position: vec3<f32>,
  rotation: vec4<f32>,
  size: vec3<f32>,
  color: vec3<f32>,
}

fn book_at(i: u32) -> Book {
  let base = params.scene_a.w + i * 6u;
  var b: Book;
  b.position = scene_value(base).xyz;
  b.rotation = scene_value(base + 1u);
  b.size = scene_value(base + 2u).xyz;
  b.color = scene_value(base + 3u).xyz;
  return b;
}

fn lamp_at(i: u32) -> Lamp {
  let base = params.scene_b.x + i * 4u;
  var l: Lamp;
  l.position_range = scene_value(base);
  l.color = scene_value(base + 1u);
  l.direction = scene_value(base + 2u);
  l.params = scene_value(base + 3u);
  return l;
}

// The geometry of a triangle in the order of the triangles: v0, e1, e2.
struct Prim {
  a: vec4<f32>,
  b: vec4<f32>,
  c: vec4<f32>,
}

fn geometry_at(i: u32) -> Prim {
  let base = params.scene_b.y + i * 3u;
  var p: Prim;
  p.a = scene_value(base);
  p.b = scene_value(base + 1u);
  p.c = scene_value(base + 2u);
  return p;
}

fn prim_at(i: u32) -> Prim {
  var p: Prim;
  p.a = prim_value(i * 3u);
  p.b = prim_value(i * 3u + 1u);
  p.c = prim_value(i * 3u + 2u);
  return p;
}

// The radiance of the sky in the direction `d`.
fn sky_radiance(d: vec3<f32>) -> vec3<f32> {
  if (params.sky_zenith.w < 0.5) {
    return params.sky.rgb;
  }
  if (d.y >= 0.0) {
    return mix(params.sky.rgb, params.sky_zenith.rgb, sqrt(saturate(d.y)));
  }
  return mix(params.sky.rgb, params.sky_ground.rgb, saturate(-d.y * 6.0));
}

// What a ray hit (see `Hit` in shaders/bake.metal).
struct Hit {
  t: f32,
  id: u32,
  bary: vec2<f32>,
  front: bool,
  face: u32,
  local: vec3<f32>,
  normal: vec3<f32>,
  found: bool,
}

fn safe_inverse(d: vec3<f32>) -> vec3<f32> {
  let s = select(vec3<f32>(1.0), vec3<f32>(-1.0), d < vec3<f32>(0.0));
  return 1.0 / select(d, s * 1e-20, abs(d) < vec3<f32>(1e-20));
}

fn hit_box(o: vec3<f32>, inv: vec3<f32>, lo: vec3<f32>, hi: vec3<f32>, t_max: f32) -> bool {
  let t0 = (lo - o) * inv;
  let t1 = (hi - o) * inv;
  let tn = min(t0, t1);
  let tf = max(t0, t1);
  let near = max(max(tn.x, tn.y), max(tn.z, T_MIN));
  let far = min(min(tf.x, tf.y), min(tf.z, t_max));
  return near <= far;
}

fn quat_conjugate(q: vec4<f32>) -> vec4<f32> { return vec4<f32>(-q.xyz, q.w); }

// Tests one primitive of the hierarchy: a hit with `found` if it is nearer than `t_best`.
// The functions of the tracer take and give a `Hit` by value: lavapipe crashed on a pointer
// to a function variable that two calls of `trace` passed (docs/engine/render3d.md, "Linux").
fn hit_prim(p: Prim, o: vec3<f32>, d: vec3<f32>, t_best: f32) -> Hit {
  var hit: Hit;
  hit.found = false;
  let id = bitcast<u32>(p.a.w);
  if ((id & BOX_BIT) == 0u) {
    let e1 = p.b.xyz;
    let e2 = p.c.xyz;
    let pv = cross(d, e2);
    let det = dot(e1, pv);
    if (abs(det) < 1e-14) {
      return hit;
    }
    let inv = 1.0 / det;
    let s = o - p.a.xyz;
    let u = dot(s, pv) * inv;
    if (u < 0.0 || u > 1.0) {
      return hit;
    }
    let q = cross(s, e1);
    let v = dot(d, q) * inv;
    if (v < 0.0 || u + v > 1.0) {
      return hit;
    }
    let t = dot(e2, q) * inv;
    if (t <= T_MIN || t >= t_best) {
      return hit;
    }
    hit.t = t;
    hit.id = id;
    hit.bary = vec2<f32>(u, v);
    hit.front = det > 0.0;
    hit.found = true;
    return hit;
  }
  // An oriented box, in its own frame.
  let qc = quat_conjugate(p.c);
  let lo = quat_rotate(qc, o - p.a.xyz);
  let ld = quat_rotate(qc, d);
  let h = p.b.xyz;
  let inv = safe_inverse(ld);
  let t0 = (-h - lo) * inv;
  let t1 = (h - lo) * inv;
  let tn = min(t0, t1);
  let tf = max(t0, t1);
  let near = max(max(tn.x, tn.y), tn.z);
  let far = min(min(tf.x, tf.y), tf.z);
  if (far < near || far <= T_MIN) {
    return hit;
  }
  let front = near > T_MIN;
  let t = select(far, near, front);
  if (t >= t_best) {
    return hit;
  }
  hit.t = t;
  hit.id = id;
  hit.front = front;
  hit.found = true;
  return hit;
}

// The software tracer: a stackless walk of the hierarchy. A node that the ray misses, and a
// leaf, continue at `skip`.
fn trace(o: vec3<f32>, d: vec3<f32>, t_max: f32, any_hit: bool) -> Hit {
  var best: Hit;
  best.t = t_max;
  best.id = 0xffffffffu;
  best.found = false;
  let inv = safe_inverse(d);
  var node = 0u;
  loop {
    if (node == 0xffffffffu) {
      break;
    }
    let n0 = node_value(node * 2u);
    let n1 = node_value(node * 2u + 1u);
    let leaf = bitcast<u32>(n0.w);
    let skip = bitcast<u32>(n1.w);
    if (!hit_box(o, inv, n0.xyz, n1.xyz, best.t)) {
      node = skip;
      continue;
    }
    if ((leaf & 0x80000000u) == 0u) {
      node += 1u;
      continue;
    }
    let first = leaf & 0x07ffffffu;
    let last = first + ((leaf >> 27u) & 15u) + 1u;
    for (var i = first; i < last; i++) {
      let h = hit_prim(prim_at(i), o, d, best.t);
      if (h.found) {
        best = h;
        if (any_hit) {
          return best;
        }
      }
    }
    node = skip;
  }
  return best;
}

// The normal of the hit, and for a book its face and the position in its box.
fn complete_hit(found: Hit, o: vec3<f32>, d: vec3<f32>) -> Hit {
  var hit = found;
  if ((hit.id & BOX_BIT) == 0u) {
    let p = geometry_at(hit.id);
    let fn_ = normalize(cross(p.b.xyz, p.c.xyz));
    hit.normal = select(-fn_, fn_, hit.front);
    return hit;
  }
  let b = book_at(hit.id & ~BOX_BIT);
  let size = max(b.size, vec3<f32>(1e-6));
  let rel = quat_rotate(quat_conjugate(b.rotation), o + d * hit.t - b.position) / size;
  let a = abs(rel);
  var axis = 2u;
  if (a.x >= a.y && a.x >= a.z) {
    axis = 0u;
  } else if (a.y >= a.z) {
    axis = 1u;
  }
  let sgn = select(-1.0, 1.0, rel[axis] >= 0.0);
  if (axis == 2u) {
    hit.face = select(1u, 0u, sgn > 0.0);
  } else if (axis == 0u) {
    hit.face = select(3u, 2u, sgn > 0.0);
  } else {
    hit.face = select(5u, 4u, sgn > 0.0);
  }
  hit.local = clamp(rel, vec3<f32>(-0.5), vec3<f32>(0.5));
  // No write to a component by a dynamic index: FXC of DirectX 12 refuses it ("array
  // reference cannot be used as an l-value", docs/engine/render3d.md, "Windows").
  let nl = select(vec3<f32>(0.0), vec3<f32>(sgn), vec3<u32>(0u, 1u, 2u) == vec3<u32>(axis));
  hit.normal = quat_rotate(b.rotation, nl);
  return hit;
}

fn hash_bake(x0: u32) -> u32 {
  var x = x0;
  x ^= x >> 16u;
  x *= 0x7feb352du;
  x ^= x >> 15u;
  x *= 0x846ca68bu;
  x ^= x >> 16u;
  return x;
}

// Point i of n of a 2D low-discrepancy set, rotated by a random offset for each point.
fn sample2(i: u32, n: u32, rot: vec2<f32>) -> vec2<f32> {
  let u = vec2<f32>((f32(i) + 0.5) / f32(n), f32(reverseBits(i)) * 2.3283064365386963e-10);
  return fract(u + rot);
}

fn rotation(point: u32, salt: u32) -> vec2<f32> {
  let h1 = hash_bake(point * 0x9e3779b9u + salt * 0x85ebca6bu + 7u);
  let h2 = hash_bake(h1 ^ 0x68bc21ebu);
  return vec2<f32>(f32(h1 >> 8u), f32(h2 >> 8u)) * (1.0 / 16777216.0);
}

fn basis_to_world(v: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
  let up = select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), abs(n.y) < 0.999);
  let t = normalize(cross(up, n));
  let b = cross(n, t);
  return t * v.x + b * v.y + n * v.z;
}

fn cosine_direction(u: vec2<f32>, n: vec3<f32>) -> vec3<f32> {
  let r = sqrt(u.x);
  let phi = 2.0 * PI * u.y;
  return basis_to_world(vec3<f32>(r * cos(phi), r * sin(phi), sqrt(max(0.0, 1.0 - u.x))), n);
}

fn cone_direction(u: vec2<f32>, axis: vec3<f32>, cos_max: f32) -> vec3<f32> {
  let c = 1.0 - u.x * (1.0 - cos_max);
  let s = sqrt(max(0.0, 1.0 - c * c));
  let phi = 2.0 * PI * u.y;
  return basis_to_world(vec3<f32>(s * cos(phi), s * sin(phi), c), axis);
}

// ---------------------------------------------------------------------------------------
// The direct light: the visibility of the sun, and the lamps with their shadows.

fn sun_visible(o: vec3<f32>, n: vec3<f32>, point: u32) -> f32 {
  let l = params.sun_direction.xyz;
  if (params.sun_direction.w < 0.5 || dot(n, l) <= 0.0) {
    return 0.0;
  }
  let count = params.sizes.y;
  let rot = rotation(point, 1u);
  var seen = 0u;
  for (var i = 0u; i < count; i++) {
    let d = cone_direction(sample2(i, count, rot), l, params.sun_color.w);
    if (!trace(o, d, 1e6, true).found) {
      seen++;
    }
  }
  return f32(seen) / f32(count);
}

// The irradiance of the lamps at `o` with the normal `n`, with soft shadows.
fn lamp_light(o: vec3<f32>, n: vec3<f32>, point: u32) -> vec3<f32> {
  var sum = vec3<f32>(0.0);
  let count = max(params.sizes.y / 2u, 4u);
  for (var k = 0u; k < params.counts.x; k++) {
    let lamp = lamp_at(k);
    let d = lamp.position_range.xyz - o;
    let dist2 = max(dot(d, d), 1e-4);
    let l = d * inverseSqrt(dist2);
    let range = lamp.position_range.w;
    let ratio = dist2 / (range * range);
    let window = saturate(1.0 - ratio * ratio);
    var falloff = window * window / dist2;
    if (lamp.color.w > 0.5) {
      falloff *= smoothstep(lamp.direction.w, lamp.params.x, dot(-l, lamp.direction.xyz));
    }
    let cosine = dot(n, l);
    if (falloff <= 0.0 || cosine <= 0.0) {
      continue;
    }
    let rot = rotation(point, 101u + k);
    var seen = 0u;
    for (var i = 0u; i < count; i++) {
      let u = sample2(i, count, rot);
      let r = params.misc.x * sqrt(u.x);
      let phi = 2.0 * PI * u.y;
      let aim = lamp.position_range.xyz + basis_to_world(vec3<f32>(r * cos(phi), r * sin(phi), 0.0), l);
      let to = aim - o;
      let len = length(to);
      if (!trace(o, to / len, len - 1e-3, true).found) {
        seen++;
      }
    }
    sum += lamp.color.rgb * falloff * cosine * (f32(seen) / f32(count));
  }
  return sum;
}

// The irradiance of the emissive surfaces at `o` (see `emitter_light` in shaders/bake.metal).
fn emitter_light(o: vec3<f32>, n: vec3<f32>, point: u32) -> vec3<f32> {
  let count = params.emitters.x;
  let samples = params.emitters.y;
  if (count == 0u || samples == 0u) {
    return vec3<f32>(0.0);
  }
  let total = emitter_at(count - 1u).cdf;
  let rot = rotation(point, 211u);
  var sum = vec3<f32>(0.0);
  for (var i = 0u; i < samples; i++) {
    let u = sample2(i, samples, rot);
    let aim = u.x * total;
    var lo = 0u;
    var hi = count - 1u;
    loop {
      if (lo >= hi) {
        break;
      }
      let mid = (lo + hi) / 2u;
      if (emitter_at(mid).cdf < aim) {
        lo = mid + 1u;
      } else {
        hi = mid;
      }
    }
    let e = emitter_at(lo);
    var before = 0.0;
    if (lo > 0u) {
      before = emitter_at(lo - 1u).cdf;
    }
    let weight = e.cdf - before;
    let ux = saturate((aim - before) / max(weight, 1e-12));
    let uy = fract(u.y + f32(i) * 0.6180339);
    let su = sqrt(ux);
    let bary = vec2<f32>(1.0 - su, uy * su);
    let g = geometry_at(e.tri);
    let q = g.a.xyz + g.b.xyz * bary.x + g.c.xyz * bary.y;
    let ne = normalize(cross(g.b.xyz, g.c.xyz));
    let to = q - o;
    let d2 = max(dot(to, to), 1e-4);
    let d = sqrt(d2);
    let w = to / d;
    let cos_r = dot(n, w);
    let t = tri_at(e.tri);
    var cos_e = dot(ne, -w);
    if ((t.flags & TRI_DOUBLE_SIDED) != 0u) {
      cos_e = abs(cos_e);
    }
    if (cos_r <= 0.0 || cos_e <= 0.0) {
      continue;
    }
    if (trace(o, w, d - 2e-3, true).found) {
      continue;
    }
    let pdf = weight / total / e.area;
    sum += material_emissive(t.material) * cos_r * cos_e / (d2 * pdf);
  }
  return sum / f32(samples);
}

// The origin of the rays of a point (`o`, off the surface) and its normal (`n`).
struct PointFrame {
  o: vec3<f32>,
  n: vec3<f32>,
}

fn point_frame(pt: BakePoint) -> PointFrame {
  var f: PointFrame;
  f.n = normalize(pt.normal.xyz);
  f.o = pt.position.xyz + f.n * params.misc.y;
  return f;
}

@compute @workgroup_size(64)
fn bake_direct(@builtin(global_invocation_id) gid: vec3<u32>) {
  let tid = gid.x;
  if (tid >= params.sizes.x) {
    return;
  }
  let index = params.counts.w + tid;
  let frame = point_frame(points[index]);
  let o = frame.o;
  let n = frame.n;
  let vis = sun_visible(o, n, index);
  let e = lamp_light(o, n, index) + emitter_light(o, n, index);
  out[index] = vec4<f32>(e / PI, vis);
}

// ---------------------------------------------------------------------------------------
// The gather: the light that reaches a point from the sky and from the surfaces around it,
// with the light of the surfaces from the pass before.

// The baked light of a book face from the results of the pass before (see `book_light` in
// shaders/common.h).
fn book_light_prev(book: u32, face: u32, local: vec3<f32>) -> vec4<f32> {
  let base = params.bases.x + book * BOOK_LIGHT_SAMPLES;
  switch (face) {
    case 0u: {
      let f = clamp((local.y + 0.4) / 0.26666667, 0.0, 3.0);
      let i = min(u32(f), 2u);
      return mix(previous[base + i], previous[base + i + 1u], f - f32(i));
    }
    case 4u: { return previous[base + 4u]; }
    case 2u: { return previous[base + 5u]; }
    case 3u: { return previous[base + 6u]; }
    default: { return previous[base + 7u]; }
  }
}

// The light of the probes from the results of the pass before (see `probe_light` in
// shaders/common.h).
fn probe_light_prev(g: ProbeGrid, p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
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
    let pr = params.bases.y + idx * 6u;
    let valid = previous[pr].w;
    w *= valid * valid + 1e-4;
    let light = n2.x * previous[pr + side.x].xyz + n2.y * previous[pr + side.y].xyz +
                n2.z * previous[pr + side.z].xyz;
    sum += light * w;
    weight += w;
  }
  return sum / max(weight, 1e-6);
}

// `shadow`: the hit needs a shadow ray toward the sun from `shadow_origin`; if the ray sees
// the sky, `sun` adds to `light`. The gather traces that ray, not `radiance_at`: lavapipe
// crashed on a second `trace` in the loop of the gather (docs/engine/render3d.md, "Linux").
struct Radiance {
  light: vec3<f32>,
  backface: bool,
  shadow: bool,
  shadow_origin: vec3<f32>,
  sun: vec3<f32>,
}

// The light that leaves the surface of a hit toward the ray (radiance).
fn radiance_at(hit: Hit, o: vec3<f32>, d: vec3<f32>) -> Radiance {
  var r: Radiance;
  r.backface = false;
  r.shadow = false;
  r.light = vec3<f32>(0.0);
  let l = params.sun_direction.xyz;
  let sun_on = params.sun_direction.w;
  if ((hit.id & BOX_BIT) != 0u) {
    if (!hit.front) {
      r.backface = true;
      return r;
    }
    let book = hit.id & ~BOX_BIT;
    let b = book_at(book);
    var albedo = vec3<f32>(params.misc.z);
    if (hit.face == 0u || hit.face == 2u || hit.face == 3u) {
      albedo = b.color;
    }
    let e = book_light_prev(book, hit.face, hit.local);
    let light = e.rgb + params.sun_color.rgb * e.a * saturate(dot(hit.normal, l)) * sun_on / PI;
    r.light = albedo * light;
    return r;
  }
  let tri = tri_at(hit.id);
  if (!hit.front && (tri.flags & TRI_DOUBLE_SIDED) == 0u) {
    r.backface = true;
    return r;
  }
  let pos = o + d * hit.t;
  var light: vec3<f32>;
  if ((tri.flags & TRI_LIGHT_MAP) != 0u) {
    let w = 1.0 - hit.bary.x - hit.bary.y;
    let uv = tri.uv0 * w + tri.uv1 * hit.bary.x + tri.uv2 * hit.bary.y;
    let e = textureSampleLevel(atlas_in, s_linear, uv, 0.0);
    light = max(e.rgb, vec3<f32>(0.0)) + params.sun_color.rgb * max(e.a, 0.0) * saturate(dot(hit.normal, l)) * sun_on / PI;
  } else {
    // A mesh of the probes: their light, and the sun with one shadow ray.
    light = probe_light_prev(params.probes, pos, hit.normal);
    let cosine = dot(hit.normal, l);
    if (sun_on > 0.5 && cosine > 0.0) {
      r.shadow = true;
      r.shadow_origin = pos + hit.normal * params.misc.y;
      r.sun = material_albedo(tri.material) * params.sun_color.rgb * cosine / PI;
    }
  }
  r.light = material_albedo(tri.material) * light;
  return r;
}

// A bounce runs in batches of rays: `acc` holds the sum of the batches before (rgb) and the
// rays that saw a back face, plus `NEAR_COUNT` times the rays that ended within `NEAR_REACH`.
const NEAR_REACH: f32 = 0.06;
const NEAR_COUNT: f32 = 4096.0;

@compute @workgroup_size(64)
fn bake_gather(@builtin(global_invocation_id) gid: vec3<u32>) {
  let tid = gid.x;
  if (tid >= params.sizes.x) {
    return;
  }
  let index = params.counts.w + tid;
  let pt = points[index];
  let frame = point_frame(pt);
  let o = frame.o;
  let n = frame.n;
  var count = params.counts.y;
  if (point_kind(pt) == 1u) {
    count = max(params.counts.y / 2u, 16u);
  }
  let rot = rotation(index, 1000u + params.counts.z);
  let first_ray = params.bases.z;
  let last_ray = min(first_ray + params.bases.w, count);
  var partial = vec4<f32>(0.0);
  if (first_ray != 0u) {
    partial = acc[index];
  }
  var sum = partial.rgb;
  var near = u32(partial.w / NEAR_COUNT);
  var back = u32(partial.w - f32(near) * NEAR_COUNT);
  // One call of `trace` for the rays of the gather and for their shadow rays: a shadow ray
  // runs in the step after the ray of its hit.
  var i = first_ray;
  var shadow = false;
  var shadow_origin = vec3<f32>(0.0);
  var shadow_sun = vec3<f32>(0.0);
  loop {
    if (!shadow && i >= last_ray) {
      break;
    }
    var ro = o;
    var rd = params.sun_direction.xyz;
    if (!shadow) {
      rd = cosine_direction(sample2(i, count, rot), n);
    } else {
      ro = shadow_origin;
    }
    let found = trace(ro, rd, 1e6, shadow);
    if (shadow) {
      if (!found.found) {
        sum += shadow_sun * params.misc.w;
      }
      shadow = false;
      continue;
    }
    i++;
    if (!found.found) {
      sum += sky_radiance(rd);
      continue;
    }
    let hit = complete_hit(found, o, rd);
    let r = radiance_at(hit, o, rd);
    sum += r.light * params.misc.w;
    back += select(0u, 1u, r.backface);
    near += select(0u, 1u, found.t < NEAR_REACH);
    if (r.shadow) {
      shadow = true;
      shadow_origin = r.shadow_origin;
      shadow_sun = r.sun;
    }
  }
  if (first_ray + params.bases.w < params.counts.y) {
    acc[index] = vec4<f32>(sum, f32(back) + f32(near) * NEAR_COUNT);
    return;
  }
  let dl = direct_in[index];
  let gathered = sum / f32(count);
  let back_fraction = f32(back) / f32(count);
  if (point_kind(pt) == 2u) {
    out[index] = vec4<f32>(dl.rgb + gathered, 1.0 - back_fraction);
  } else if (point_kind(pt) == 0u && (back_fraction > 0.25 || near * 5u > count * 4u)) {
    out[index] = vec4<f32>(0.0, 0.0, 0.0, -1.0);
  } else {
    out[index] = vec4<f32>(dl.rgb + gathered, dl.a);
  }
}

// ---------------------------------------------------------------------------------------
// The contact of each book: how far the surface under the book reaches in front of its
// spine, in steps of 4 mm up to 32 mm.

@compute @workgroup_size(64)
fn bake_contact(@builtin(global_invocation_id) gid: vec3<u32>) {
  let b = gid.x;
  if (b >= small.x) {
    return;
  }
  let bk = book_at(b);
  let size = bk.size;
  let down = quat_rotate(bk.rotation, vec3<f32>(0.0, -1.0, 0.0));
  let forward = quat_rotate(bk.rotation, vec3<f32>(0.0, 0.0, 1.0));
  let foot = bk.position + quat_rotate(bk.rotation, vec3<f32>(0.0, -0.5 * size.y, 0.5 * size.z));
  var reach = 0.0;
  for (var k = 1u; k <= 8u; k++) {
    let d = 0.004 * f32(k);
    if (!trace(foot + forward * d - down * 0.003, down, 0.008, true).found) {
      break;
    }
    reach = d;
  }
  contact_out[b] = reach;
}

// ---------------------------------------------------------------------------------------
// The atlas: the texel results into the light map, the dilation of the empty texels, and
// the filter of the noise.

@compute @workgroup_size(8, 8)
fn atlas_clear(@builtin(global_invocation_id) gid: vec3<u32>) {
  let size = textureDimensions(atlas_w);
  if (gid.x < size.x && gid.y < size.y) {
    textureStore(atlas_w, gid.xy, vec4<f32>(0.0, 0.0, 0.0, -1.0));
  }
}

// The results (`previous`) of the texels into the atlas.
@compute @workgroup_size(64)
fn atlas_scatter(@builtin(global_invocation_id) gid: vec3<u32>) {
  let tid = gid.x;
  if (tid >= small.x) {
    return;
  }
  let target_ = bitcast<u32>(points[tid].normal.w);
  textureStore(atlas_w, vec2<u32>(target_ & 0xffffu, target_ >> 16u), previous[tid]);
}

// An empty texel (alpha < 0) of a chart takes the mean of the full texels of the same chart
// around it.
@compute @workgroup_size(8, 8)
fn atlas_dilate(@builtin(global_invocation_id) gid: vec3<u32>) {
  let size = textureDimensions(src, 0);
  let w = size.x;
  let h = size.y;
  if (gid.x >= w || gid.y >= h) {
    return;
  }
  let c = textureLoad(src, gid.xy, 0);
  let chart = textureLoad(charts, gid.xy, 0).r;
  if (c.a >= 0.0 || chart == 0u) {
    textureStore(atlas_w, gid.xy, c);
    return;
  }
  var sum = vec4<f32>(0.0);
  var n = 0.0;
  for (var dy = -1; dy <= 1; dy++) {
    for (var dx = -1; dx <= 1; dx++) {
      let q = vec2<i32>(gid.xy) + vec2<i32>(dx, dy);
      if (q.x < 0 || q.y < 0 || q.x >= i32(w) || q.y >= i32(h) || (dx == 0 && dy == 0)) {
        continue;
      }
      let v = textureLoad(src, q, 0);
      if (v.a >= 0.0 && textureLoad(charts, q, 0).r == chart) {
        let wgt = select(0.5, 1.0, dx == 0 || dy == 0);
        sum += v * wgt;
        n += wgt;
      }
    }
  }
  if (n > 0.0) {
    textureStore(atlas_w, gid.xy, sum / n);
  } else {
    textureStore(atlas_w, gid.xy, c);
  }
}

const B3 = array<f32, 5>(1.0 / 16.0, 1.0 / 4.0, 3.0 / 8.0, 1.0 / 4.0, 1.0 / 16.0);

// One step of an edge-aware à-trous filter inside each chart: the B3 spline at `small.x`
// texels apart.
@compute @workgroup_size(8, 8)
fn atlas_denoise(@builtin(global_invocation_id) gid: vec3<u32>) {
  let size = textureDimensions(src, 0);
  let w = size.x;
  let h = size.y;
  if (gid.x >= w || gid.y >= h) {
    return;
  }
  let step_ = small.x;
  let c = textureLoad(src, gid.xy, 0);
  let chart = textureLoad(charts, gid.xy, 0).r;
  if (c.a < 0.0 || chart == 0u || (step_ > 1u && (chart >> 31u) != 0u)) {
    textureStore(atlas_w, gid.xy, c);
    return;
  }
  let lc = luminance(c.rgb);
  var sum = vec3<f32>(0.0);
  var wsum = 0.0;
  var asum = 0.0;
  var awsum = 0.0;
  for (var j = -2; j <= 2; j++) {
    for (var i = -2; i <= 2; i++) {
      let q = vec2<i32>(gid.xy) + vec2<i32>(i, j) * i32(step_);
      if (q.x < 0 || q.y < 0 || q.x >= i32(w) || q.y >= i32(h)) {
        continue;
      }
      let v = textureLoad(src, q, 0);
      if (v.a < 0.0 || textureLoad(charts, q, 0).r != chart) {
        continue;
      }
      let wk = B3[i + 2] * B3[j + 2];
      let diff = abs(luminance(v.rgb) - lc) / (0.8 * lc + 0.02);
      let wgt = wk * exp(-diff * diff);
      sum += v.rgb * wgt;
      wsum += wgt;
      if (step_ == 1u && abs(i) <= 1 && abs(j) <= 1) {
        asum += v.a * wk;
        awsum += wk;
      }
    }
  }
  var a = c.a;
  if (awsum > 0.0) {
    a = asum / awsum;
  }
  textureStore(atlas_w, gid.xy, vec4<f32>(sum / max(wsum, 1e-6), a));
}
