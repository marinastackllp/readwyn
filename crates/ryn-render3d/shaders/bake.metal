// The light bake (docs/engine/render3d.md, "Baked light"): compute kernels that trace rays
// through the bounding-volume hierarchy of the scene and gather the light of each
// light-map texel, each book sample, and each probe direction.
//
// Every thread bakes one point with a fixed sequence of samples: the result does not
// depend on the dispatch, so that a bake is deterministic.

#include "common.h"
#include <metal_raytracing>

using namespace metal::raytracing;

// A node of the stackless hierarchy (src/light/bvh.rs, SkipNode): depth-first, so that the
// first child of an inner node is the next node; `skip` is the node after the subtree.
struct BvhNode {
  packed_float3 min;
  uint leaf; // bit 31: a leaf; bits 27 to 30: the count - 1; bits 0 to 26: the first primitive
  packed_float3 max;
  uint skip;
};

// A triangle: a = (v0, id), b = (e1, -), c = (e2, -). A book box: a = (centre, id with
// bit 31), b = (half size, -), c = rotation.
struct Prim {
  float4 a;
  float4 b;
  float4 c;
};

// The light-map coordinates of a triangle, its material, and its flags.
struct BakeTri {
  float2 uv0;
  float2 uv1;
  float2 uv2;
  uint material;
  uint flags; // 1: light map, 2: double sided, 4: probes
};

struct BakeMaterial {
  float4 albedo;
  float4 emissive;
};

// position.w: the kind (0 texel, 1 book sample, 2 probe direction); normal.w: for a texel,
// x | y << 16.
struct BakePoint {
  float4 position;
  float4 normal;
};

inline uint point_kind(BakePoint pt) { return as_type<uint>(pt.position.w); }

struct BakeParams {
  float4 sun_direction; // w: 1 if there is a sun
  float4 sun_color;     // rgb: irradiance; w: the cosine of the half angle of the sun
  float4 sky;           // rgb: the radiance of the sky
  float4 misc;          // x: lamp radius, y: ray offset, z: page albedo, w: the share of the
                        // indirect light (LightBake::indirect)
  uint4 counts;         // x: lamps, y: gather samples, z: pass, w: first point
  uint4 sizes;          // x: points, y: shadow samples, z: atlas width, w: atlas height
  uint4 bases;          // x: the first book point, y: the first probe point, z: the first ray
                        // of this batch, w: the rays of a batch
  uint4 emitters;       // x: emissive triangles, y: their samples for each point
  ProbeGrid probes;
  float4 sky_zenith;    // rgb: the sky straight up; w: 1 if the sky has a gradient
  float4 sky_ground;    // rgb: the light from below the horizon
};

// The radiance of the sky in the direction `d`: `sky` everywhere, or the gradient from the
// zenith to the horizon (`sky`) and to the ground.
inline float3 sky_radiance(constant BakeParams &p, float3 d) {
  if (p.sky_zenith.w < 0.5) {
    return p.sky.rgb;
  }
  if (d.y >= 0.0) {
    return mix(p.sky.rgb, p.sky_zenith.rgb, sqrt(saturate(d.y)));
  }
  return mix(p.sky.rgb, p.sky_ground.rgb, saturate(-d.y * 6.0));
}

// An emissive triangle for the samples of the direct light: its triangle (in the order of
// BakeTri) and the sum of the weights (area × luminance) up to and with it.
struct Emitter {
  uint tri;
  float cdf;
  float area;
  float pad;
};

#define TRI_LIGHT_MAP 1u
#define TRI_DOUBLE_SIDED 2u
#define TRI_PROBES 4u
#define BOX_BIT 0x80000000u
#define T_MIN 1e-4

// What a ray hit. The tracers fill `t`, `id` (a triangle, or BOX_BIT | a book), `bary` (of
// a triangle), and `front`; `complete_hit` adds the normal, and the face and the position
// in the box of a book.
struct Hit {
  float t;
  uint id;
  float2 bary;
  bool front;
  uint face;
  float3 local;
  // The normal of the surface on the side of the ray's origin.
  float3 normal;
};

inline float3 safe_inverse(float3 d) {
  float3 s = select(float3(1.0), float3(-1.0), d < 0.0);
  return 1.0 / select(d, s * 1e-20, abs(d) < 1e-20);
}

inline bool hit_box(float3 o, float3 inv, float3 lo, float3 hi, float t_max) {
  float3 t0 = (lo - o) * inv;
  float3 t1 = (hi - o) * inv;
  float3 tn = min(t0, t1);
  float3 tf = max(t0, t1);
  float near = max(max(tn.x, tn.y), max(tn.z, T_MIN));
  float far = min(min(tf.x, tf.y), min(tf.z, t_max));
  return near <= far;
}

inline float4 quat_conjugate(float4 q) { return float4(-q.xyz, q.w); }

// Tests one primitive of the software hierarchy; updates `hit` if it is nearer.
inline bool hit_prim(Prim p, float3 o, float3 d, thread Hit &hit) {
  uint id = as_type<uint>(p.a.w);
  if ((id & BOX_BIT) == 0u) {
    float3 e1 = p.b.xyz;
    float3 e2 = p.c.xyz;
    float3 pv = cross(d, e2);
    float det = dot(e1, pv);
    if (abs(det) < 1e-14) {
      return false;
    }
    float inv = 1.0 / det;
    float3 s = o - p.a.xyz;
    float u = dot(s, pv) * inv;
    if (u < 0.0 || u > 1.0) {
      return false;
    }
    float3 q = cross(s, e1);
    float v = dot(d, q) * inv;
    if (v < 0.0 || u + v > 1.0) {
      return false;
    }
    float t = dot(e2, q) * inv;
    if (t <= T_MIN || t >= hit.t) {
      return false;
    }
    hit.t = t;
    hit.id = id;
    hit.bary = float2(u, v);
    hit.front = det > 0.0;
    return true;
  }
  // An oriented box, in its own frame.
  float4 qc = quat_conjugate(p.c);
  float3 lo = quat_rotate(qc, o - p.a.xyz);
  float3 ld = quat_rotate(qc, d);
  float3 h = p.b.xyz;
  float3 inv = safe_inverse(ld);
  float3 t0 = (-h - lo) * inv;
  float3 t1 = (h - lo) * inv;
  float3 tn = min(t0, t1);
  float3 tf = max(t0, t1);
  float near = max(max(tn.x, tn.y), tn.z);
  float far = min(min(tf.x, tf.y), tf.z);
  if (far < near || far <= T_MIN) {
    return false;
  }
  bool front = near > T_MIN;
  float t = front ? near : far;
  if (t >= hit.t) {
    return false;
  }
  hit.t = t;
  hit.id = id;
  hit.front = front;
  return true;
}

// The software tracer: a stackless walk of the hierarchy. A node that the ray misses, and
// a leaf, continue at `skip`. It works on every Metal GPU.
struct SoftTracer {
  device const BvhNode *nodes;
  device const Prim *prims;

  bool trace(float3 o, float3 d, float t_max, bool any, thread Hit &hit) const {
    hit.t = t_max;
    hit.id = 0xffffffffu;
    float3 inv = safe_inverse(d);
    bool found = false;
    uint node = 0u;
    while (node != 0xffffffffu) {
      BvhNode n = nodes[node];
      if (!hit_box(o, inv, float3(n.min), float3(n.max), hit.t)) {
        node = n.skip;
        continue;
      }
      if ((n.leaf & 0x80000000u) == 0u) {
        node += 1u;
        continue;
      }
      uint first = n.leaf & 0x07ffffffu;
      uint last = first + ((n.leaf >> 27) & 15u) + 1u;
      for (uint i = first; i < last; i++) {
        if (hit_prim(prims[i], o, d, hit)) {
          found = true;
          if (any) {
            return true;
          }
        }
      }
      node = n.skip;
    }
    return found;
  }
};

// The hardware tracer: Metal ray tracing over an instance acceleration structure.
// Instance 0 holds the triangles of the meshes; instance 1 + i is book i, a unit box of 12
// triangles in the order of the book faces (+z, -z, +x, -x, +y, -y).
struct HardTracer {
  instance_acceleration_structure accel;

  bool trace(float3 o, float3 d, float t_max, bool any, thread Hit &hit) const {
    intersector<triangle_data, instancing> isect;
    isect.assume_geometry_type(geometry_type::triangle);
    isect.force_opacity(forced_opacity::opaque);
    isect.set_triangle_cull_mode(triangle_cull_mode::none);
    // The intersector names the winding of the front faces the other way round from the
    // counter-clockwise front faces of the scene: with `clockwise`, the hardware and the
    // software tracer agree (tests/light.rs).
    isect.set_triangle_front_facing_winding(winding::clockwise);
    isect.accept_any_intersection(any);
    ray r(o, d, T_MIN, t_max);
    intersection_result<triangle_data, instancing> res = isect.intersect(r, accel);
    if (res.type == intersection_type::none) {
      hit.t = t_max;
      hit.id = 0xffffffffu;
      return false;
    }
    hit.t = res.distance;
    hit.front = res.triangle_front_facing;
    if (res.instance_id == 0u) {
      hit.id = res.primitive_id;
      hit.bary = res.triangle_barycentric_coord;
    } else {
      hit.id = BOX_BIT | (res.instance_id - 1u);
    }
    return true;
  }
};

// The normal of the hit, and for a book its face and the position in its box.
inline void complete_hit(thread Hit &hit, float3 o, float3 d, device const Prim *tri_geometry,
                         device const BookInstance *books) {
  if ((hit.id & BOX_BIT) == 0u) {
    Prim p = tri_geometry[hit.id];
    float3 fn = normalize(cross(p.b.xyz, p.c.xyz));
    hit.normal = hit.front ? fn : -fn;
    return;
  }
  BookInstance b = books[hit.id & ~BOX_BIT];
  float3 size = max(float3(b.size), float3(1e-6));
  float3 rel = quat_rotate(quat_conjugate(b.rotation), o + d * hit.t - float3(b.position)) / size;
  float3 a = abs(rel);
  uint axis = a.x >= a.y && a.x >= a.z ? 0u : (a.y >= a.z ? 1u : 2u);
  float sgn = rel[axis] >= 0.0 ? 1.0 : -1.0;
  // The faces in the order of the book shader: +z, -z, +x, -x, +y, -y.
  hit.face = axis == 2u ? (sgn > 0.0 ? 0u : 1u)
                        : (axis == 0u ? (sgn > 0.0 ? 2u : 3u) : (sgn > 0.0 ? 4u : 5u));
  hit.local = clamp(rel, -0.5, 0.5);
  float3 nl = float3(0.0);
  nl[axis] = sgn;
  hit.normal = quat_rotate(b.rotation, nl);
}

inline uint hash_bake(uint x) {
  x ^= x >> 16;
  x *= 0x7feb352du;
  x ^= x >> 15;
  x *= 0x846ca68bu;
  x ^= x >> 16;
  return x;
}

// Point i of n of a 2D low-discrepancy set, rotated by a random offset for each point.
inline float2 sample2(uint i, uint n, float2 rot) {
  float2 u = float2((float(i) + 0.5) / float(n), float(reverse_bits(i)) * 2.3283064365386963e-10);
  return fract(u + rot);
}

inline float2 rotation(uint point, uint salt) {
  uint h1 = hash_bake(point * 0x9e3779b9u + salt * 0x85ebca6bu + 7u);
  uint h2 = hash_bake(h1 ^ 0x68bc21ebu);
  return float2(float(h1 >> 8), float(h2 >> 8)) * (1.0 / 16777216.0);
}

inline float3 basis_to_world(float3 v, float3 n) {
  float3 up = abs(n.y) < 0.999 ? float3(0.0, 1.0, 0.0) : float3(1.0, 0.0, 0.0);
  float3 t = normalize(cross(up, n));
  float3 b = cross(n, t);
  return t * v.x + b * v.y + n * v.z;
}

inline float3 cosine_direction(float2 u, float3 n) {
  float r = sqrt(u.x);
  float phi = 2.0 * M_PI_F * u.y;
  return basis_to_world(float3(r * cos(phi), r * sin(phi), sqrt(max(0.0, 1.0 - u.x))), n);
}

inline float3 cone_direction(float2 u, float3 axis, float cos_max) {
  float c = 1.0 - u.x * (1.0 - cos_max);
  float s = sqrt(max(0.0, 1.0 - c * c));
  float phi = 2.0 * M_PI_F * u.y;
  return basis_to_world(float3(s * cos(phi), s * sin(phi), c), axis);
}

// ---------------------------------------------------------------------------------------
// The direct light: the visibility of the sun, and the lamps with their shadows.

template <typename Tracer>
inline float sun_visible(float3 o, float3 n, constant BakeParams &p, Tracer tr, uint point) {
  float3 l = p.sun_direction.xyz;
  if (p.sun_direction.w < 0.5 || dot(n, l) <= 0.0) {
    return 0.0;
  }
  uint count = p.sizes.y;
  float2 rot = rotation(point, 1u);
  uint seen = 0u;
  Hit hit;
  for (uint i = 0; i < count; i++) {
    float3 d = cone_direction(sample2(i, count, rot), l, p.sun_color.w);
    if (!tr.trace(o, d, 1e6, true, hit)) {
      seen++;
    }
  }
  return float(seen) / float(count);
}

// The irradiance of the lamps at `o` with the normal `n`, with soft shadows.
template <typename Tracer>
inline float3 lamp_light(float3 o, float3 n, constant BakeParams &p, constant Lamp *lamps,
                         Tracer tr, uint point) {
  float3 sum = float3(0.0);
  uint count = max(p.sizes.y / 2u, 4u);
  for (uint k = 0; k < p.counts.x; k++) {
    Lamp lamp = lamps[k];
    float3 d = lamp.position_range.xyz - o;
    float dist2 = max(dot(d, d), 1e-4);
    float3 l = d * rsqrt(dist2);
    float range = lamp.position_range.w;
    float ratio = dist2 / (range * range);
    float window = saturate(1.0 - ratio * ratio);
    float falloff = window * window / dist2;
    if (lamp.color.w > 0.5) {
      falloff *= smoothstep(lamp.direction.w, lamp.params.x, dot(-l, lamp.direction.xyz));
    }
    float cosine = dot(n, l);
    if (falloff <= 0.0 || cosine <= 0.0) {
      continue;
    }
    float2 rot = rotation(point, 101u + k);
    uint seen = 0u;
    Hit hit;
    for (uint i = 0; i < count; i++) {
      float2 u = sample2(i, count, rot);
      float r = p.misc.x * sqrt(u.x);
      float phi = 2.0 * M_PI_F * u.y;
      float3 target = lamp.position_range.xyz + basis_to_world(float3(r * cos(phi), r * sin(phi), 0.0), l);
      float3 to = target - o;
      float len = length(to);
      if (!tr.trace(o, to / len, len - 1e-3, true, hit)) {
        seen++;
      }
    }
    sum += lamp.color.rgb * falloff * cosine * (float(seen) / float(count));
  }
  return sum;
}

inline void point_frame(BakePoint pt, constant BakeParams &p, thread float3 &o, thread float3 &n) {
  n = normalize(pt.normal.xyz);
  o = pt.position.xyz + n * p.misc.y;
}

// The irradiance of the emissive surfaces at `o`: samples on the emissive triangles, chosen
// by area times luminance, with a shadow ray each. The bounces do not count emission, so
// that a small bright surface (a lit shade) gives no noise.
template <typename Tracer>
inline float3 emitter_light(float3 o, float3 n, constant BakeParams &p,
                            device const Emitter *emitters, device const BakeTri *tris,
                            device const Prim *geometry, device const BakeMaterial *materials,
                            Tracer tr, uint point) {
  uint count = p.emitters.x;
  uint samples = p.emitters.y;
  if (count == 0u || samples == 0u) {
    return float3(0.0);
  }
  float total = emitters[count - 1u].cdf;
  float2 rot = rotation(point, 211u);
  float3 sum = float3(0.0);
  Hit hit;
  for (uint i = 0; i < samples; i++) {
    float2 u = sample2(i, samples, rot);
    // The triangle: a binary search of the cumulative weights.
    float target = u.x * total;
    uint lo = 0u;
    uint hi = count - 1u;
    while (lo < hi) {
      uint mid = (lo + hi) / 2u;
      if (emitters[mid].cdf < target) {
        lo = mid + 1u;
      } else {
        hi = mid;
      }
    }
    Emitter e = emitters[lo];
    float before = lo > 0u ? emitters[lo - 1u].cdf : 0.0;
    float weight = e.cdf - before;
    // Reuse the fraction of u.x inside the chosen triangle, and a second number from the
    // point index, for the point on the triangle.
    float ux = saturate((target - before) / max(weight, 1e-12));
    float uy = fract(u.y + float(i) * 0.6180339);
    float su = sqrt(ux);
    float2 bary = float2(1.0 - su, uy * su);
    Prim g = geometry[e.tri];
    float3 q = g.a.xyz + g.b.xyz * bary.x + g.c.xyz * bary.y;
    float3 ne = normalize(cross(g.b.xyz, g.c.xyz));
    float3 to = q - o;
    float d2 = max(dot(to, to), 1e-4);
    float d = sqrt(d2);
    float3 w = to / d;
    float cos_r = dot(n, w);
    BakeTri t = tris[e.tri];
    float cos_e = dot(ne, -w);
    if ((t.flags & TRI_DOUBLE_SIDED) != 0u) {
      cos_e = abs(cos_e);
    }
    if (cos_r <= 0.0 || cos_e <= 0.0) {
      continue;
    }
    if (tr.trace(o, w, d - 2e-3, true, hit)) {
      continue;
    }
    float pdf = weight / total / e.area;
    sum += float3(materials[t.material].emissive.rgb) * cos_r * cos_e / (d2 * pdf);
  }
  return sum / float(samples);
}

template <typename Tracer>
inline void direct_point(uint tid, device const BakePoint *points, constant BakeParams &p,
                         constant Lamp *lamps, device const Emitter *emitters,
                         device const BakeTri *tris, device const Prim *geometry,
                         device const BakeMaterial *materials, Tracer tr, device float4 *out) {
  if (tid >= p.sizes.x) {
    return;
  }
  uint index = p.counts.w + tid;
  float3 o;
  float3 n;
  point_frame(points[index], p, o, n);
  float vis = sun_visible(o, n, p, tr, index);
  float3 e = lamp_light(o, n, p, lamps, tr, index) +
             emitter_light(o, n, p, emitters, tris, geometry, materials, tr, index);
  out[index] = float4(e / M_PI_F, vis);
}

kernel void bake_direct(device const BakePoint *points [[buffer(0)]],
                        constant BakeParams &p [[buffer(1)]],
                        device const BvhNode *nodes [[buffer(2)]],
                        device const Prim *prims [[buffer(3)]],
                        constant Lamp *lamps [[buffer(4)]],
                        device float4 *out [[buffer(5)]],
                        device const BakeTri *tris [[buffer(6)]],
                        device const BakeMaterial *materials [[buffer(7)]],
                        device const Prim *tri_geometry [[buffer(10)]],
                        device const Emitter *emitters [[buffer(14)]],
                        uint tid [[thread_position_in_grid]]) {
  SoftTracer tr = {nodes, prims};
  direct_point(tid, points, p, lamps, emitters, tris, tri_geometry, materials, tr, out);
}

kernel void bake_direct_rt(device const BakePoint *points [[buffer(0)]],
                           constant BakeParams &p [[buffer(1)]],
                           constant Lamp *lamps [[buffer(4)]],
                           device float4 *out [[buffer(5)]],
                           device const BakeTri *tris [[buffer(6)]],
                           device const BakeMaterial *materials [[buffer(7)]],
                           device const Prim *tri_geometry [[buffer(10)]],
                           instance_acceleration_structure accel [[buffer(11)]],
                           device const Emitter *emitters [[buffer(14)]],
                           uint tid [[thread_position_in_grid]]) {
  HardTracer tr = {accel};
  direct_point(tid, points, p, lamps, emitters, tris, tri_geometry, materials, tr, out);
}

// ---------------------------------------------------------------------------------------
// The gather: the light that reaches a point from the sky and from the surfaces around it,
// with the light of the surfaces from the pass before.

struct GatherData {
  device const BakeTri *tris;
  device const Prim *tri_geometry;
  device const BakeMaterial *materials;
  device const BookInstance *books;
  device const float4 *previous;
  device const float4 *direct;
};

// The light that leaves the surface of a hit toward the ray (radiance).
template <typename Tracer>
inline float3 radiance_at(Hit hit, float3 o, float3 d, constant BakeParams &p, GatherData g,
                          texture2d<float> atlas, Tracer tr, thread bool &backface) {
  backface = false;
  float3 l = p.sun_direction.xyz;
  float sun_on = p.sun_direction.w;
  if ((hit.id & BOX_BIT) != 0u) {
    if (!hit.front) {
      backface = true;
      return float3(0.0);
    }
    uint book = hit.id & ~BOX_BIT;
    BookInstance b = g.books[book];
    float3 albedo = (hit.face == 0u || hit.face == 2u || hit.face == 3u) ? float3(b.color) : float3(p.misc.z);
    float4 e = book_light(g.previous + p.bases.x, book, hit.face, hit.local);
    float3 light = e.rgb + p.sun_color.rgb * e.a * saturate(dot(hit.normal, l)) * sun_on / M_PI_F;
    return albedo * light;
  }
  BakeTri tri = g.tris[hit.id];
  BakeMaterial m = g.materials[tri.material];
  if (!hit.front && (tri.flags & TRI_DOUBLE_SIDED) == 0u) {
    backface = true;
    return float3(0.0);
  }
  float3 pos = o + d * hit.t;
  float3 light;
  if ((tri.flags & TRI_LIGHT_MAP) != 0u) {
    float w = 1.0 - hit.bary.x - hit.bary.y;
    float2 uv = tri.uv0 * w + tri.uv1 * hit.bary.x + tri.uv2 * hit.bary.y;
    constexpr sampler s(filter::linear, address::clamp_to_edge);
    float4 e = atlas.sample(s, uv, level(0.0));
    light = max(e.rgb, 0.0) + p.sun_color.rgb * max(e.a, 0.0) * saturate(dot(hit.normal, l)) * sun_on / M_PI_F;
  } else {
    // A mesh of the probes: their light, and the sun with one shadow ray.
    light = probe_light(g.previous + p.bases.y, p.probes, pos, hit.normal);
    float cosine = dot(hit.normal, l);
    if (sun_on > 0.5 && cosine > 0.0) {
      Hit shadow;
      if (!tr.trace(pos + hit.normal * p.misc.y, l, 1e6, true, shadow)) {
        light += p.sun_color.rgb * cosine / M_PI_F;
      }
    }
  }
  // The emission of the surface counts in the direct light (emitter_light), not here.
  return float3(m.albedo.rgb) * light;
}

// A ray that ends nearer than this (metres) counts as near, and the place of that count in a
// sum with another count.
constant float NEAR_REACH = 0.06;
constant float NEAR_COUNT = 4096.0;

template <typename Tracer>
// A bounce runs in batches of rays, so that each thread is short and each dispatch fills
// the GPU: `acc` holds the sum of the batches before (rgb) and the rays that saw a back face,
// plus `NEAR_COUNT` times the rays that ended within `NEAR_REACH`.
inline void gather_point(uint tid, device const BakePoint *points, constant BakeParams &p,
                         GatherData g, texture2d<float> atlas, Tracer tr, device float4 *out,
                         device float4 *acc) {
  if (tid >= p.sizes.x) {
    return;
  }
  uint index = p.counts.w + tid;
  BakePoint pt = points[index];
  float3 o;
  float3 n;
  point_frame(pt, p, o, n);
  // A book sample averages its noise with nothing around it, and a little noise reads as
  // the variation of real books: half the rays.
  uint count = point_kind(pt) == 1u ? max(p.counts.y / 2u, 16u) : p.counts.y;
  float2 rot = rotation(index, 1000u + p.counts.z);
  uint first_ray = p.bases.z;
  uint last_ray = min(first_ray + p.bases.w, count);
  float4 partial = first_ray == 0u ? float4(0.0) : acc[index];
  float3 sum = partial.rgb;
  uint near = uint(partial.w / NEAR_COUNT);
  uint back = uint(partial.w - float(near) * NEAR_COUNT);
  for (uint i = first_ray; i < last_ray; i++) {
    float3 d = cosine_direction(sample2(i, count, rot), n);
    Hit hit;
    if (!tr.trace(o, d, 1e6, false, hit)) {
      sum += sky_radiance(p, d);
      continue;
    }
    complete_hit(hit, o, d, g.tri_geometry, g.books);
    bool backface;
    // misc.w: the share of the light of the bounces (LightBake::indirect); the sky keeps all.
    sum += radiance_at(hit, o, d, p, g, atlas, tr, backface) * p.misc.w;
    back += backface ? 1u : 0u;
    near += hit.t < NEAR_REACH ? 1u : 0u;
  }
  if (first_ray + p.bases.w < p.counts.y) {
    acc[index] = float4(sum, float(back) + float(near) * NEAR_COUNT);
    return;
  }
  float4 dl = g.direct[index];
  float3 gathered = sum / float(count);
  float back_fraction = float(back) / float(count);
  if (point_kind(pt) == 2u) {
    out[index] = float4(dl.rgb + gathered, 1.0 - back_fraction);
  } else if (point_kind(pt) == 0u && (back_fraction > 0.25 || near * 5u > count * 4u)) {
    // The texel lies inside a solid (under a wall, inside a book), or in a narrow gap (behind
    // a picture, under a rug), where no eye sees it: the dilation fills it. In a large hall
    // a texel is wide, and its darkness stood as a halo around the picture.
    out[index] = float4(0.0, 0.0, 0.0, -1.0);
  } else {
    out[index] = float4(dl.rgb + gathered, dl.a);
  }
}

kernel void bake_gather(device const BakePoint *points [[buffer(0)]],
                        constant BakeParams &p [[buffer(1)]],
                        device const BvhNode *nodes [[buffer(2)]],
                        device const Prim *prims [[buffer(3)]],
                        device const BakeTri *tris [[buffer(4)]],
                        device const BakeMaterial *materials [[buffer(5)]],
                        device const BookInstance *books [[buffer(6)]],
                        device const float4 *previous [[buffer(7)]],
                        device const float4 *direct [[buffer(8)]],
                        device float4 *out [[buffer(9)]],
                        device const Prim *tri_geometry [[buffer(10)]],
                        device float4 *acc [[buffer(12)]],
                        texture2d<float> atlas [[texture(0)]],
                        uint tid [[thread_position_in_grid]]) {
  SoftTracer tr = {nodes, prims};
  GatherData g = {tris, tri_geometry, materials, books, previous, direct};
  gather_point(tid, points, p, g, atlas, tr, out, acc);
}

kernel void bake_gather_rt(device const BakePoint *points [[buffer(0)]],
                           constant BakeParams &p [[buffer(1)]],
                           device const BakeTri *tris [[buffer(4)]],
                           device const BakeMaterial *materials [[buffer(5)]],
                           device const BookInstance *books [[buffer(6)]],
                           device const float4 *previous [[buffer(7)]],
                           device const float4 *direct [[buffer(8)]],
                           device float4 *out [[buffer(9)]],
                           device const Prim *tri_geometry [[buffer(10)]],
                           instance_acceleration_structure accel [[buffer(11)]],
                           device float4 *acc [[buffer(12)]],
                           texture2d<float> atlas [[texture(0)]],
                           uint tid [[thread_position_in_grid]]) {
  HardTracer tr = {accel};
  GatherData g = {tris, tri_geometry, materials, books, previous, direct};
  gather_point(tid, points, p, g, atlas, tr, out, acc);
}

// ---------------------------------------------------------------------------------------
// The contact of each book: how far the surface under the book reaches in front of its
// spine, in steps of 4 mm up to 32 mm. The frame darkens that strip (the contact shadow).

template <typename Tracer>
inline void contact_book(uint b, device const BookInstance *books, uint count, Tracer tr,
                         device float *out) {
  if (b >= count) {
    return;
  }
  BookInstance bk = books[b];
  float3 size = float3(bk.size);
  float3 down = quat_rotate(bk.rotation, float3(0.0, -1.0, 0.0));
  float3 forward = quat_rotate(bk.rotation, float3(0.0, 0.0, 1.0));
  float3 foot = float3(bk.position) + quat_rotate(bk.rotation, float3(0.0, -0.5 * size.y, 0.5 * size.z));
  float reach = 0.0;
  Hit hit;
  for (uint k = 1u; k <= 8u; k++) {
    float d = 0.004 * float(k);
    if (!tr.trace(foot + forward * d - down * 0.003, down, 0.008, true, hit)) {
      break;
    }
    reach = d;
  }
  out[b] = reach;
}

kernel void bake_contact(constant uint &count [[buffer(1)]],
                         device const BvhNode *nodes [[buffer(2)]],
                         device const Prim *prims [[buffer(3)]],
                         device const BookInstance *books [[buffer(6)]],
                         device float *out [[buffer(13)]],
                         uint tid [[thread_position_in_grid]]) {
  SoftTracer tr = {nodes, prims};
  contact_book(tid, books, count, tr, out);
}

kernel void bake_contact_rt(constant uint &count [[buffer(1)]],
                            device const BookInstance *books [[buffer(6)]],
                            instance_acceleration_structure accel [[buffer(11)]],
                            device float *out [[buffer(13)]],
                            uint tid [[thread_position_in_grid]]) {
  HardTracer tr = {accel};
  contact_book(tid, books, count, tr, out);
}

// ---------------------------------------------------------------------------------------
// The atlas: the texel results into the light map, the dilation of the empty texels, and
// the filter of the noise.

kernel void atlas_clear(texture2d<float, access::write> atlas [[texture(0)]],
                        uint2 gid [[thread_position_in_grid]]) {
  if (gid.x < atlas.get_width() && gid.y < atlas.get_height()) {
    atlas.write(float4(0.0, 0.0, 0.0, -1.0), gid);
  }
}

kernel void atlas_scatter(device const BakePoint *points [[buffer(0)]],
                          device const float4 *results [[buffer(1)]],
                          constant uint &count [[buffer(2)]],
                          texture2d<float, access::write> atlas [[texture(0)]],
                          uint tid [[thread_position_in_grid]]) {
  if (tid >= count) {
    return;
  }
  uint target = as_type<uint>(points[tid].normal.w);
  atlas.write(results[tid], uint2(target & 0xffffu, target >> 16));
}

// An empty texel (alpha < 0) of a chart takes the mean of the full texels of the same
// chart around it.
kernel void atlas_dilate(texture2d<float, access::read> src [[texture(0)]],
                         texture2d<float, access::write> dst [[texture(1)]],
                         texture2d<uint, access::read> charts [[texture(2)]],
                         uint2 gid [[thread_position_in_grid]]) {
  uint w = src.get_width();
  uint h = src.get_height();
  if (gid.x >= w || gid.y >= h) {
    return;
  }
  float4 c = src.read(gid);
  uint chart = charts.read(gid).r;
  if (c.a >= 0.0 || chart == 0u) {
    dst.write(c, gid);
    return;
  }
  float4 sum = float4(0.0);
  float n = 0.0;
  for (int dy = -1; dy <= 1; dy++) {
    for (int dx = -1; dx <= 1; dx++) {
      int2 q = int2(gid) + int2(dx, dy);
      if (q.x < 0 || q.y < 0 || q.x >= int(w) || q.y >= int(h) || (dx == 0 && dy == 0)) {
        continue;
      }
      float4 v = src.read(uint2(q));
      if (v.a >= 0.0 && charts.read(uint2(q)).r == chart) {
        float wgt = (dx == 0 || dy == 0) ? 1.0 : 0.5;
        sum += v * wgt;
        n += wgt;
      }
    }
  }
  dst.write(n > 0.0 ? sum / n : c, gid);
}

// One step of an edge-aware à-trous filter inside each chart: the B3 spline at `step`
// texels apart. The colour stops at large changes of the light; the sun's visibility
// (alpha) is filtered only in the first step.
kernel void atlas_denoise(texture2d<float, access::read> src [[texture(0)]],
                          texture2d<float, access::write> dst [[texture(1)]],
                          texture2d<uint, access::read> charts [[texture(2)]],
                          constant uint &step [[buffer(0)]],
                          uint2 gid [[thread_position_in_grid]]) {
  uint w = src.get_width();
  uint h = src.get_height();
  if (gid.x >= w || gid.y >= h) {
    return;
  }
  float4 c = src.read(gid);
  uint chart = charts.read(gid).r;
  // A chart that is not flat (the high bit, src/light/unwrap.rs) takes only the first step.
  if (c.a < 0.0 || chart == 0u || (step > 1u && (chart >> 31) != 0u)) {
    dst.write(c, gid);
    return;
  }
  const float k[5] = {1.0 / 16.0, 1.0 / 4.0, 3.0 / 8.0, 1.0 / 4.0, 1.0 / 16.0};
  float lc = luminance(c.rgb);
  float3 sum = float3(0.0);
  float wsum = 0.0;
  float asum = 0.0;
  float awsum = 0.0;
  for (int j = -2; j <= 2; j++) {
    for (int i = -2; i <= 2; i++) {
      int2 q = int2(gid) + int2(i, j) * int(step);
      if (q.x < 0 || q.y < 0 || q.x >= int(w) || q.y >= int(h)) {
        continue;
      }
      float4 v = src.read(uint2(q));
      if (v.a < 0.0 || charts.read(uint2(q)).r != chart) {
        continue;
      }
      float wk = k[i + 2] * k[j + 2];
      float diff = abs(luminance(v.rgb) - lc) / (0.8 * lc + 0.02);
      float wgt = wk * exp(-diff * diff);
      sum += v.rgb * wgt;
      wsum += wgt;
      if (step == 1u && abs(i) <= 1 && abs(j) <= 1) {
        asum += v.a * wk;
        awsum += wk;
      }
    }
  }
  float a = awsum > 0.0 ? asum / awsum : c.a;
  dst.write(float4(sum / max(wsum, 1e-6), a), gid);
}
