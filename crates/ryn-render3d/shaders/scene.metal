#include "common.h"

struct MeshOut {
  float4 position [[position]];
  float3 world;
  float3 normal;
  float2 uv;
  // `centroid`: outside a thin far face lies the light map of another face, and bright dots stand
  // along a dark rail.
  float2 uv2 [[centroid_perspective]];
  float3 color;
  // `centroid`: where a narrow triangle covers a part of a pixel, the tint at the pixel centre lies
  // far past both ends and gives a black or a white dot.
  float3 tint [[centroid_perspective]];
  float4 edge;
};

vertex MeshOut mesh_vertex(uint vid [[vertex_id]],
                           device const MeshVertex *vertices [[buffer(VERTICES)]],
                           constant FrameUniforms &f [[buffer(FRAME)]]) {
  MeshVertex v = vertices[vid];
  MeshOut out;
  out.world = float3(v.position);
  out.position = f.view_proj * float4(out.world, 1.0);
  out.normal = float3(v.normal);
  out.uv = v.uv;
  out.uv2 = v.uv2;
  out.color = float3(v.color.rgb) / 255.0;
  out.tint = float3(v.tint.rgb) / 127.5;
  out.edge = v.edge;
  return out;
}

vertex float4 mesh_shadow_vertex(uint vid [[vertex_id]],
                                 device const MeshVertex *vertices [[buffer(VERTICES)]],
                                 constant FrameUniforms &f [[buffer(FRAME)]]) {
  return f.view_proj * float4(float3(vertices[vid].position), 1.0);
}

inline void cotangent_frame(float3 n, float3 p, float2 uv, thread float3 &t, thread float3 &b) {
  float3 dp1 = dfdx(p);
  float3 dp2 = dfdy(p);
  float2 duv1 = dfdx(uv);
  float2 duv2 = dfdy(uv);
  float3 dp2perp = cross(dp2, n);
  float3 dp1perp = cross(n, dp1);
  // Metal's y of the screen grows downward: the frame of the usual formula (y up) turns around.
  t = -(dp2perp * duv1.x + dp1perp * duv2.x);
  b = -(dp2perp * duv1.y + dp1perp * duv2.y);
}

inline float3 perturb_normal(float3 n, float3 p, float2 uv, float3 map, float scale) {
  float3 t, b;
  cotangent_frame(n, p, uv, t, b);
  float len = max(dot(t, t), dot(b, b));
  if (len < 1e-20) {
    return n;
  }
  float inv = rsqrt(len);
  float3 m = float3(map.xy * scale, map.z);
  return normalize(t * inv * m.x - b * inv * m.y + n * m.z);
}

inline float hash21(float2 p) {
  float3 p3 = fract(float3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

inline float3 perturb_normal_d(float3 n, float3 dp1, float3 dp2, float2 duv1, float2 duv2, float3 map,
                               float scale) {
  float3 dp2perp = cross(dp2, n);
  float3 dp1perp = cross(n, dp1);
  float3 t = -(dp2perp * duv1.x + dp1perp * duv2.x);
  float3 b = -(dp2perp * duv1.y + dp1perp * duv2.y);
  float len = max(dot(t, t), dot(b, b));
  if (len < 1e-20) {
    return n;
  }
  float inv = rsqrt(len);
  float3 m = float3(map.xy * scale, map.z);
  return normalize(t * inv * m.x - b * inv * m.y + n * m.z);
}

struct Plank {
  float2 uv;
  float3 tint;
  float groove;
  float rough;
};

inline Plank plank_at(float2 fu, constant MaterialUniforms &m) {
  float width = m.planks.x;
  float row = floor(fu.y / width);
  float length = mix(m.planks.y, m.planks.z, hash21(float2(row, 7.1)));
  float xs = fu.x + hash21(float2(row, 3.3)) * length;
  float k = floor(xs / length);
  float2 id = float2(row, k);
  float h1 = hash21(id + 0.17), h2 = hash21(id + 17.3), h3 = hash21(id + 31.7),
        h4 = hash21(id + 5.9);
  float2 local = float2(xs - k * length, fu.y - row * width);
  float size = m.planks.w;
  float u_off = fmod(row, 2.0) * 0.45 * size + h1 * 0.4 * size;
  float v_off = fract(k * 0.618034 + h2 * 0.3) * size;
  Plank pl;
  pl.uv = float2(local.y + u_off, local.x * 0.97 + v_off) / size;
  if (h4 > 0.5) {
    pl.uv.y = -pl.uv.y;
  }
  float tone = m.extra.w;
  pl.tint = (1.0 - tone + 2.0 * tone * h3) * mix(float3(1.0), float3(1.04, 0.98, 0.92), h4);
  float gw = 0.0012 + 0.7 * max(fwidth(fu.x), fwidth(fu.y));
  float edge = min(min(local.y, width - local.y), min(local.x, length - local.x));
  float g = smoothstep(0.0, gw, edge);
  pl.groove = mix(0.72, 1.0, g);
  pl.rough = mix(0.8, 1.25, h2) * mix(1.5, 1.0, smoothstep(0.0, gw * 2.0, edge));
  return pl;
}

inline float3 bevel_normal(float3 n, float3 p, float4 edge, float radius) {
  if (radius <= 0.0 || edge.z <= 0.0 || edge.w <= 0.0) {
    return n;
  }
  // The derivatives first, in uniform control flow.
  float3 dp1 = dfdx(p);
  float3 dp2 = dfdy(p);
  float2 duv1 = dfdx(edge.xy);
  float2 duv2 = dfdy(edge.xy);
  float ra = max(radius, (abs(duv1.x) + abs(duv2.x)) * 1.5);
  float rb = max(radius, (abs(duv1.y) + abs(duv2.y)) * 1.5);
  float da = min(edge.x, edge.z - edge.x);
  float db = min(edge.y, edge.w - edge.y);
  bool near_a = da < ra && edge.z >= 4.0 * radius;
  bool near_b = db < rb && edge.w >= 4.0 * radius;
  if (!near_a && !near_b) {
    return n;
  }
  float3 dp2perp = cross(dp2, n);
  float3 dp1perp = cross(n, dp1);
  float3 ta = -(dp2perp * duv1.x + dp1perp * duv2.x);
  float3 tb = -(dp2perp * duv1.y + dp1perp * duv2.y);
  if (dot(ta, ta) < 1e-20 || dot(tb, tb) < 1e-20) {
    return n;
  }
  ta = normalize(ta);
  tb = normalize(tb);
  float sa = edge.x < 0.5 * edge.z ? -1.0 : 1.0;
  float sb = edge.y < 0.5 * edge.w ? -1.0 : 1.0;
  float ka = radius / ra, kb = radius / rb;
  float wa = near_a ? (1.0 - smoothstep(0.0, ra, da)) * ka * ka : 0.0;
  float wb = near_b ? (1.0 - smoothstep(0.0, rb, db)) * kb * kb : 0.0;
  return normalize(n + (ta * sa * wa + tb * sb * wb) * 1.1);
}

// A cubic B-spline from four bilinear taps: a bilinear lookup of 10 cm texels shows stair steps
// along the edge of a sun patch.
inline float4 light_map_sample(texture2d<float> t, float2 uv) {
  constexpr sampler ls(filter::linear, address::clamp_to_edge);
  float2 size = float2(t.get_width(), t.get_height());
  float2 p = uv * size - 0.5;
  float2 i = floor(p);
  float2 f = p - i;
  float2 f2 = f * f;
  float2 f3 = f2 * f;
  float2 w0 = (1.0 - 3.0 * f + 3.0 * f2 - f3) / 6.0;
  float2 w1 = (4.0 - 6.0 * f2 + 3.0 * f3) / 6.0;
  float2 w2 = (1.0 + 3.0 * f + 3.0 * f2 - 3.0 * f3) / 6.0;
  float2 w3 = f3 / 6.0;
  float2 g0 = w0 + w1;
  float2 g1 = w2 + w3;
  float2 h0 = (w1 / g0 - 1.0 + i + 0.5) / size;
  float2 h1 = (w3 / g1 + 1.0 + i + 0.5) / size;
  return g0.y * (g0.x * t.sample(ls, float2(h0.x, h0.y)) + g1.x * t.sample(ls, float2(h1.x, h0.y))) +
         g1.y * (g0.x * t.sample(ls, float2(h0.x, h1.y)) + g1.x * t.sample(ls, float2(h1.x, h1.y)));
}

#define MESH_FRAGMENT_ARGS                                                                    \
  MeshOut in [[stage_in]], bool front [[front_facing]],                                       \
      constant FrameUniforms &f [[buffer(FRAG_FRAME)]],                                       \
      constant MaterialUniforms &m [[buffer(FRAG_MATERIAL)]],                                 \
      constant Lamp *lamps [[buffer(FRAG_LAMPS)]], texture2d<float> base_map [[texture(TEX_BASE)]], \
      texture2d<float> normal_map [[texture(TEX_NORMAL)]],                                    \
      texture2d<float> emissive_map [[texture(TEX_EMISSIVE)]],                                \
      texture2d<float> light_map [[texture(TEX_LIGHT_MAP)]],                                  \
      depth2d<float> shadow_map [[texture(TEX_SHADOW)]],                                      \
      texturecube<float> prefiltered [[texture(TEX_PREFILTERED)]],                            \
      texturecube<float> irradiance [[texture(TEX_IRRADIANCE)]],                              \
      texture2d<float> orm_map [[texture(TEX_ORM)]], device const half4 *probes [[buffer(FRAG_PROBES)]], \
      texture2d<float> ao_map [[texture(TEX_AO)]],                                            \
      constant ReflProbe *refl_probes [[buffer(FRAG_REFL)]],                                  \
      texture3d<ushort> refl_grid [[texture(TEX_REFL_GRID)]],                                 \
      texturecube_array<float> refl [[texture(TEX_REFL)]],                                    \
      texture2d<float> nt [[texture(TEX_NOISE)]]

// planks.x is the pull of the glow; for a floor of planks it is the width of its planks.
inline float glow_pull(constant MaterialUniforms &m, constant FrameUniforms &f) {
  if (m.kinds.z != 0u) return 1.0;
  return min(1.0, m.planks.x / max(luminance(m.emissive.rgb) * f.env.w, 1e-6));
}

// `cutout` has its own pipeline: a discard loses the hidden-surface removal of a tiled GPU.
inline float4 mesh_shade(MeshOut in, bool front, constant FrameUniforms &f, constant MaterialUniforms &m,
                         constant Lamp *lamps, texture2d<float> base_map, texture2d<float> normal_map,
                         texture2d<float> emissive_map, texture2d<float> light_map,
                         depth2d<float> shadow_map, texturecube<float> prefiltered,
                         texturecube<float> irradiance, texture2d<float> orm_map,
                         device const half4 *probes, texture2d<float> ao_map,
                         constant ReflProbe *refl_probes, texture3d<ushort> refl_grid,
                         texturecube_array<float> refl, texture2d<float> nt, bool cutout) {
  constexpr sampler ts(filter::linear, mip_filter::linear, address::repeat, max_anisotropy(8));
  float3 n = normalize(in.normal);
  if (!front) {
    n = -n;
  }
  // `frame_uv` is continuous, for the derivatives: `uv` jumps from plank to plank.
  float2 uv = in.uv;
  float2 frame_uv = in.uv;
  float3 tint = in.tint;
  float groove = 1.0;
  float rough_factor = 1.0;
  if (m.kinds.z != 0u) {
    Plank pl = plank_at(in.uv, m);
    uv = pl.uv;
    frame_uv = in.uv.yx / m.planks.w;
    tint *= pl.tint;
    groove = pl.groove;
    rough_factor = pl.rough;
  }
  gradient2d g = gradient2d(dfdx(frame_uv), dfdy(frame_uv));
  float4 base = base_map.sample(ts, uv, g);
  if (cutout && base.a < m.extra.y) {
    discard_fragment();
  }
  if (m.maps.x != 0) {
    float3 dp1 = dfdx(in.world);
    float3 dp2 = dfdy(in.world);
    float2 duv1 = dfdx(frame_uv);
    float2 duv2 = dfdy(frame_uv);
    float texels = max(length(duv1), length(duv2)) * float(normal_map.get_width());
    float relief = 1.0 - smoothstep(6.0, 24.0, texels);
    if (relief > 0.0) {
      constexpr sampler ts2(filter::linear, mip_filter::linear, address::repeat, max_anisotropy(2));
      float3 map = normal_map.sample(ts2, uv, g).xyz * 2.0 - 1.0;
      n = perturb_normal_d(n, dp1, dp2, duv1, duv2, map, m.params.z * relief);
    }
  }
  n = bevel_normal(n, in.world, in.edge, m.extra.x);
  constexpr sampler ts3(filter::linear, mip_filter::linear, address::repeat, max_anisotropy(2));
  float3 orm = m.kinds.x != 0u ? orm_map.sample(ts3, uv, g).rgb : float3(1.0);
  SurfaceParams s = surface_defaults();
  s.position = in.world;
  s.normal = n;
  s.albedo = m.base_color.rgb * base.rgb * tint * groove;
  s.roughness = saturate(m.params.x * orm.g * rough_factor);
  if (m.emissive.w > 0.0 && f.gi.z > 0.5) {
    constexpr sampler ns(filter::linear, mip_filter::linear, address::repeat);
    float3 an = abs(normalize(in.normal));
    float2 wp = an.y > max(an.x, an.z) ? in.world.xz : (an.x > an.z ? in.world.zy : in.world.xy);
    float v = nt.sample(ns, wp * (64.0 / 3.0 / 256.0) + 0.37).a - 0.5;
    float k = m.emissive.w;
    s.albedo *= max(1.0 + k * v * 3.0, 0.0);
    s.roughness = saturate(s.roughness * (1.0 + k * v * 1.8));
  }
  s.metalness = m.params.y * orm.b;
  if (m.kinds.y != 0u) {
    float3 d = normalize(in.world - f.camera_position.xyz);
    float c = cos(m.extra.z), sn = sin(m.extra.z);
    float3 r = float3(c * d.x - sn * d.z, d.y, sn * d.x + c * d.z);
    // extra.w of a window view is the lift, which raises the view.
    float2 puv = float2(atan2(r.z, r.x) * 0.15915494 + 0.5,
                        clamp(acos(clamp(r.y, -1.0, 1.0)) - m.extra.w, 0.0, M_PI_F) * 0.31830989);
    float w = length(fwidth(r));
    s.emissive = m.emissive.rgb *
                 emissive_map.sample(ts, puv, gradient2d(float2(w * 0.16, 0.0), float2(0.0, w * 0.32))).rgb;
    s.emissive *= glow_pull(m, f);
    s.emissive = mix(s.emissive, luminance(s.emissive) * float3(0.92, 0.98, 1.1), 0.22);
    s.reflection = 2.0;
    s.emissive *= 0.9;
  } else {
    s.emissive = m.emissive.rgb * emissive_map.sample(ts, uv, g).rgb * glow_pull(m, f);
  }
  s.occlusion = in.color * orm.r;
  s.has_light_map = m.maps.y != 0;
  s.light_map = s.has_light_map ? light_map.sample(ts, in.uv2).rgb * m.params.w : float3(0.0);
  if (f.gi.x > 0.5 && m.maps.w == 1u) {
    constexpr sampler lsx(filter::linear, address::clamp_to_edge);
    float2 lm_size = float2(light_map.get_width(), light_map.get_height());
    float2 texels = fwidth(in.uv2 * lm_size);
    float4 e = max(texels.x, texels.y) > 0.25 ? light_map.sample(lsx, in.uv2)
                                                : light_map_sample(light_map, in.uv2);
    s.baked = true;
    s.baked_lamps = true;
    float3 gn = normalize(in.normal) * (front ? 1.0 : -1.0);
    s.baked_light = e.rgb * bent_light(n, gn);
    s.sun_visibility = saturate(e.a);
    if (f.sun_direction.w > 0.5 && dot(gn, f.sun_direction.xyz) > 0.0) {
      float map = sun_visibility(in.world, gn, f, shadow_map, false, -1.0, false, true);
      if (map >= 0.0) {
        s.sun_visibility = map;
      }
    }
    s.occlusion = float3(orm.r);
  } else if (f.gi.x > 0.5 && m.maps.w == 2u) {
    float3 gn = normalize(in.normal) * (front ? 1.0 : -1.0);
    s.baked = true;
    s.baked_lamps = true;
    s.baked_light = probe_light(probes, f.probes, in.world, gn);
    s.sun_visibility = sun_visibility(in.world, gn, f, shadow_map, false, 1.0, true);
    s.occlusion = float3(orm.r);
  }
  ssao_apply(s, in.position, f, ao_map);
  if (f.gi.z > 0.5) {
    specular_aa(s);
  }
  if (f.ambient.w > 0.5 && (s.baked || m.kinds.y != 0u) && s.roughness < 0.8) {
    local_reflection(s, normalize(f.camera_position.xyz - s.position), f, refl_probes, refl_grid, refl);
  }
  return float4(shade(s, f, lamps, shadow_map, prefiltered, irradiance), 1.0);
}

fragment float4 mesh_fragment(MESH_FRAGMENT_ARGS) {
  return mesh_shade(in, front, f, m, lamps, base_map, normal_map, emissive_map, light_map, shadow_map,
                    prefiltered, irradiance, orm_map, probes, ao_map, refl_probes, refl_grid, refl,
                    nt, false);
}

fragment float4 mesh_cutout_fragment(MESH_FRAGMENT_ARGS) {
  return mesh_shade(in, front, f, m, lamps, base_map, normal_map, emissive_map, light_map, shadow_map,
                    prefiltered, irradiance, orm_map, probes, ao_map, refl_probes, refl_grid, refl,
                    nt, true);
}

fragment float4 decal_fragment(MeshOut in [[stage_in]],
                               constant MaterialUniforms &m [[buffer(FRAG_MATERIAL)]],
                               texture2d<float> base_map [[texture(TEX_BASE)]]) {
  constexpr sampler ts(filter::linear, mip_filter::linear, address::clamp_to_edge);
  float k = saturate(base_map.sample(ts, in.uv).r * in.tint.r);
  return float4(mix(float3(1.0), m.base_color.rgb, k), 1.0);
}

constant float3 face_corner[6] = {float3(-0.5, -0.5, 0.5), float3(0.5, -0.5, -0.5),
                                  float3(0.5, -0.5, 0.5),  float3(-0.5, -0.5, -0.5),
                                  float3(-0.5, 0.5, 0.5),  float3(-0.5, -0.5, -0.5)};
constant float3 face_u[6] = {float3(1, 0, 0),  float3(-1, 0, 0), float3(0, 0, -1),
                             float3(0, 0, 1),  float3(1, 0, 0),  float3(1, 0, 0)};
constant float3 face_v[6] = {float3(0, 1, 0), float3(0, 1, 0), float3(0, 1, 0),
                             float3(0, 1, 0), float3(0, 0, -1), float3(0, 0, 1)};
constant float3 face_normal[6] = {float3(0, 0, 1),  float3(0, 0, -1), float3(1, 0, 0),
                                  float3(-1, 0, 0), float3(0, 1, 0),  float3(0, -1, 0)};
constant float2 quad_corner[6] = {float2(0, 0), float2(1, 0), float2(1, 1),
                                  float2(0, 0), float2(1, 1), float2(0, 1)};

// Keep it small: the GPU stores the outputs of every vertex of every visible book.
struct BookOut {
  float4 position [[position]];
  float3 local;
  uint index [[flat]];
  uint face [[flat]];
};

// The numbers of `part` in src/book_mesh.rs.
#define PART_BOX 0u
#define PART_SPINE 1u
#define PART_CAP 2u
#define PART_LINING 3u
#define PART_COVER 4u
#define PART_EDGE 5u
#define PART_INNER 6u
#define PART_PAGES 7u
#define PART_LEAF 8u
#define PART_READ_LEAF 9u
#define PART_READ_PAGES 10u

#define PAGE_TITLE 1u
#define PAGE_SPREAD 2u
#define PAGE_LEFT 4u

#define STYLE_HARD_(s) ((((s) >> 6) & 1u) != 0)
#define STYLE_FLAT_BACK(s) ((((s) >> 14) & 1u) != 0)

// In mm: the board, the overhang, the round of the spine, the radius of its corners (as
// `BookShape::of` in src/book_mesh.rs).
inline float4 book_shape(uint style, float3 size_mm) {
  float t = size_mm.x;
  float d = size_mm.z;
  float4 s;
  if (STYLE_HARD_(style)) {
    bool flat = STYLE_FLAT_BACK(style);
    s = float4(min(t * 0.2, 2.4), 3.0, flat ? 0.3 : clamp(t * 0.11, 0.6, 3.5), flat ? 1.6 : 0.9);
  } else {
    s = float4(0.35, 0.0, min(t * 0.02, 0.5), 1.2);
  }
  return float4(min(s.x, t * 0.25), min(s.y, d * 0.03), min(s.z, d * 0.05), min(s.w, t * 0.18));
}

// In mm from the centre of the book.
struct OpenShape {
  float angle;
  float hinge;
  float joint;
  float split;
  bool read;
  float squash;
};

inline OpenShape open_shape(uint style, float3 mm, float open, float share) {
  float4 s = book_shape(style, mm);
  float block = max(mm.x - 2.0 * s.x, 0.0);
  OpenShape o;
  o.read = share > 0.0 && block > 0.6;
  float thick = o.read ? clamp(share * block, 0.3, block - 0.3) : 0.0;
  o.joint = mm.z * 0.5 - s.z - s.w;
  o.split = mm.x * 0.5 - s.x - thick;
  o.hinge = o.read ? max(mm.x * 0.5 - thick, 0.0) : mm.x * 0.5;
  o.angle = open;
  if (o.read && open > M_PI_F) {
    float rest = asin(min(mm.x / max(mm.z, 0.01), 0.4));
    float tilt = asin(clamp(2.0 * o.hinge / max(mm.z, 0.01), 0.0, 0.4));
    o.angle = M_PI_F + saturate((open - M_PI_F) / max(rest, 1e-4)) * tilt;
  }
  o.squash = mix(1.0, (o.hinge + 0.5 * mm.x) / max(mm.x, 0.01), saturate(o.angle / M_PI_F));
  return o;
}

inline OpenShape closed_shape(float3 mm) {
  OpenShape o;
  o.angle = 0.0;
  o.hinge = 0.5 * mm.x;
  o.joint = 0.5 * mm.z;
  o.split = mm.x;
  o.read = false;
  o.squash = 1.0;
  return o;
}

inline OpenShape draw_shape(constant BookDraw &draw, uint style, float3 mm) {
  return draw.moved != 0u ? open_shape(style, mm, draw.open, draw.share) : closed_shape(mm);
}

inline bool turns(uint part, float3 local) {
  return (local.x > 0.0 && (part == PART_COVER || part == PART_INNER || part == PART_EDGE)) ||
         part == PART_READ_LEAF || part == PART_READ_PAGES;
}

inline float4 board_turn(uint part, float3 local, float angle) {
  if (!turns(part, local) || angle == 0.0) {
    return float4(0.0, 0.0, 0.0, 1.0);
  }
  float h = -0.5 * angle;
  return float4(0.0, sin(h), 0.0, cos(h));
}

inline float3 board_local(float3 local, float3 mm, OpenShape o, float4 board) {
  if (board.w == 1.0) {
    return local;
  }
  float3 hinge = float3(o.hinge, 0.0, o.joint);
  return (hinge + quat_rotate(board, local * mm - hinge)) / mm;
}

inline bool open_local(uint part, float3 mm, OpenShape o, thread float3 &local) {
  float split = o.split / mm.x;
  if (part == PART_PAGES || part == PART_LEAF) {
    local.x = min(local.x, split);
  } else if (part == PART_READ_LEAF || part == PART_READ_PAGES) {
    if (!o.read) {
      return false;
    }
    local.x = max(local.x, split);
  } else if (part == PART_SPINE || part == PART_CAP || part == PART_LINING) {
    local.x = -0.5 + (local.x + 0.5) * o.squash;
  }
  return true;
}

struct BookIn {
  float3 world;
  float3 normal;
  float3 local;
  uint face;
  uint part;
  float3 size;
  float3 color;
  float3 band_color;
  float roughness;
  float occlusion;
  uint style;
  uint flags;
  float4 atlas_rect;
  float4 rotation;
  uint cover;
  uint page;
  uint index;
  uint moved;
  float3 light_shift;
  float4 board;
  OpenShape open;
};

// Reads the instance as six aligned float4 loads (the layout of BookInstance).
inline BookIn book_in(BookOut out, device const BookInstance *books, constant BookDraw &draw) {
  device const float4 *raw = reinterpret_cast<device const float4 *>(books) + out.index * 6u;
  float4 r0 = raw[0];
  float4 r1 = raw[1];
  float4 r2 = raw[2];
  float4 r3 = raw[3];
  float4 r4 = raw[4];
  BookIn in;
  in.local = out.local;
  in.face = out.face & 7u;
  in.part = out.face >> 3;
  in.size = r2.xyz;
  in.rotation = r1;
  float3 mm = in.size * 1000.0;
  in.open = draw_shape(draw, as_type<uint>(r3.w), mm);
  in.board = board_turn(in.part, out.local, in.open.angle);
  float3 local = board_local(out.local, mm, in.open, in.board);
  in.world = r0.xyz + quat_rotate(r1, local * in.size);
  in.normal = quat_rotate(r1, quat_rotate(in.board, face_normal[in.face]));
  in.occlusion = r0.w;
  in.roughness = r2.w;
  in.color = r3.xyz;
  in.style = as_type<uint>(r3.w);
  in.band_color = r4.xyz;
  in.flags = as_type<uint>(r4.w);
  in.atlas_rect = raw[5];
  in.cover = draw.cover;
  in.page = draw.page;
  in.index = out.index;
  in.moved = draw.moved;
  in.light_shift = float3(draw.light_shift);
  return in;
}

// Reverse Z puts the near plane at 1. The book goes into the last HAND_DEPTH of the range, so that
// no solid of the room hides it.
#define HAND_DEPTH 0.02
inline float4 in_hand(float4 position, constant BookDraw &draw) {
  if (draw.moved != 0u && draw.hand > 0.0) {
    float front = position.w - (position.w - position.z) * HAND_DEPTH;
    position.z = mix(position.z, front, draw.hand);
  }
  return position;
}

inline float3 book_local(uint vid, thread uint &face) {
  face = vid / 6;
  float2 c = quad_corner[vid % 6];
  return face_corner[face] + face_u[face] * c.x + face_v[face] * c.y;
}

inline bool is_hidden(constant BookDraw &draw, uint index) {
  for (uint i = 0; i < draw.hidden_count; i++) {
    if (draw.hidden[i] == index) {
      return true;
    }
  }
  return false;
}

// In metres. MESH_FAR is MESH_DISTANCE of src/renderer/mod.rs.
#define MESH_NEAR 3.0
#define MESH_FAR 4.5

vertex BookOut book_vertex(uint vid [[vertex_id]], uint instance [[instance_id]],
                           device const BookInstance *books [[buffer(INSTANCES)]],
                           constant FrameUniforms &f [[buffer(FRAME)]],
                           constant BookDraw &draw [[buffer(BOOK_DRAW)]],
                           device const BookMeshVertex *mesh [[buffer(BOOK_MESH)]],
                           device const uint *visible [[buffer(BOOK_LIST)]]) {
  uint iid = draw.list != 0u ? visible[instance] : instance;
  BookInstance b = books[iid];
  BookOut out;
  uint face;
  float3 local;
  float3 size = float3(b.size);
  if (draw.mesh != 0u) {
    BookMeshVertex v = mesh[vid];
    float3 mm = size * 1000.0;
    float k = draw.moved != 0u
                  ? 1.0
                  : 1.0 - smoothstep(MESH_NEAR, MESH_FAR,
                                     distance(f.camera_position.xyz, float3(b.position)));
    float4 s = book_shape(b.style, mm) * k;
    local = (float3(v.anchor) * mm + float3(dot(v.x, s), dot(v.y, s), dot(v.z, s))) / mm;
    face = v.face;
  } else {
    local = book_local(vid, face);
  }
  float3 mm = size * 1000.0;
  OpenShape o = draw_shape(draw, b.style, mm);
  bool placed = open_local(face >> 3, mm, o, local);
  float4 board = board_turn(face >> 3, local, o.angle);
  float3 turned = board_local(local, mm, o, board);
  float3 world = float3(b.position) + quat_rotate(b.rotation, turned * size);
  out.position = in_hand(f.view_proj * float4(world, 1.0), draw);
  if (is_hidden(draw, iid) || !placed) {
    out.position = float4(0.0, 0.0, -1.0, 1.0);
  }
  out.local = local;
  out.index = iid;
  out.face = face;
  return out;
}

vertex float4 book_shadow_vertex(uint vid [[vertex_id]], uint iid [[instance_id]],
                                 device const BookInstance *books [[buffer(INSTANCES)]],
                                 constant FrameUniforms &f [[buffer(FRAME)]]) {
  BookInstance b = books[iid];
  uint face;
  float3 local = book_local(vid, face);
  float3 world = float3(b.position) + quat_rotate(b.rotation, local * float3(b.size));
  return f.view_proj * float4(world, 1.0);
}

// The spine shader. Lengths are in millimetres of the book.

#define STYLE_BANDS(s) ((s) & 7u)
#define STYLE_MATERIAL(s) (((s) >> 4) & 3u)
#define STYLE_HARD(s) ((((s) >> 6) & 1u) != 0)
#define STYLE_JACKET(s) ((((s) >> 7) & 1u) != 0)
#define STYLE_FOIL(s) ((((s) >> 8) & 1u) != 0)
#define STYLE_INK(s) (((s) >> 9) & 3u)
#define STYLE_WEAR(s) (float(((s) >> 16) & 15u) / 15.0)
#define STYLE_FADE(s) (float(((s) >> 20) & 15u) / 15.0)
#define STYLE_SEED(s) ((s) >> 24)
#define STYLE_IMAGE(s) ((((s) >> 3) & 1u) | (((s) >> 14) & 2u))
#define FLAG_NO_PRINT 4u

inline uint hash_u(uint x) {
  x ^= x >> 16;
  x *= 0x7feb352du;
  x ^= x >> 15;
  x *= 0x846ca68bu;
  x ^= x >> 16;
  return x;
}

inline float rand01(uint seed, uint salt) {
  return float(hash_u(seed * 0x9e3779b9u + salt * 0x85ebca6bu + 1u) >> 8) * (1.0 / 16777216.0);
}

inline float vnoise(texture2d<float> nt, float2 p, uint seed) {
  constexpr sampler ns(filter::linear, mip_filter::linear, address::repeat);
  float2 offset = fract(float2(float(seed) * 0.6180339, float(seed) * 0.7548777)) * 256.0;
  return nt.sample(ns, (p + offset) * (1.0 / 256.0)).r;
}

inline float band01(float x, float a, float b, float fw) {
  return saturate((x - a) / fw + 0.5) * saturate((b - x) / fw + 0.5);
}

inline float detail(float period, float fw) {
  return saturate((period / fw - 2.0) * 0.5);
}

inline float spine_bands(uint bands, float from_bottom, float from_top, float h, float fw,
                         thread float &rib_slope) {
  float band = 0.0;
  rib_slope = 0.0;
  if (bands == 1u) {
    band = band01(from_top, 11.0, 12.2, fw) + band01(from_top, 13.4, 14.0, fw) +
           band01(from_bottom, 11.0, 12.2, fw) + band01(from_bottom, 13.4, 14.0, fw);
  } else if (bands == 2u) {
    band = band01(from_top, -1.0, min(34.0, h * 0.15), fw);
  } else if (bands == 3u) {
    float bh = min(24.0, h * 0.11);
    band = band01(from_top, -1.0, bh, fw) + band01(from_bottom, -1.0, bh, fw);
  } else if (bands == 4u) {
    for (int i = 0; i < 5; i++) {
      float c = h * (0.2 + 0.16 * float(i));
      band += band01(from_top, c - 2.7, c - 2.1, fw) + band01(from_top, c + 2.1, c + 2.7, fw);
      float d = (from_top - c) / 1.7;
      rib_slope += abs(d) < 1.0 ? 2.0 * d / 1.7 : 0.0;
    }
  } else if (bands == 5u) {
    band = band01(from_bottom, -1.0, min(30.0, h * 0.14), fw);
  }
  return saturate(band);
}

// The same values as `band_margins` in src/spine_layout.rs.
inline float2 band_margins(uint bands, float h) {
  switch (bands) {
  case 1u: return float2(17.0, 17.0);
  case 2u: return float2(min(34.0, h * 0.15) + 4.0, 9.0);
  case 3u: return float2(min(24.0, h * 0.11) + 4.0);
  case 4u: return float2(h * 0.2 + 3.0, h * 0.16);
  case 5u: return float2(9.0, min(30.0, h * 0.14) + 4.0);
  default: return float2(9.0, 9.0);
  }
}

inline float3 ink_color(uint ink, float3 band) {
  switch (ink) {
  case 1u: return float3(0.86, 0.82, 0.72);
  case 2u: return float3(0.018, 0.016, 0.014);
  case 3u: return float3(1.0, 0.74, 0.32);
  default: return band;
  }
}

inline float3 page_tone(uint seed, float wear) {
  float t = rand01(seed, 21u);
  float3 c = mix(float3(0.80, 0.78, 0.72), float3(0.78, 0.70, 0.55), t * t);
  return mix(c, float3(0.68, 0.57, 0.39), wear * 0.45);
}

inline void cover_grain(texture2d<float> nt, uint kind, float2 p, float fw, uint seed,
                        thread float3 &albedo, thread float &rough, thread float2 &slope) {
  if (kind == 1u) {
    albedo *= 0.93 + 0.13 * vnoise(nt, p * 0.11, seed + 7u) +
              0.12 * detail(1.6, fw) * (vnoise(nt, p * 0.62, seed + 8u) - 0.5) +
              0.14 * detail(5.0, fw) * (vnoise(nt, p * float2(0.25, 0.16), seed + 12u) - 0.5);
    if (fw < 1.0) {
      float d = detail(0.55, fw);
      float k = 11.4;
      float2 sn = float2(sin(p.x * k), sin(p.y * k));
      float2 cs = float2(cos(p.x * k), cos(p.y * k));
      float slub = vnoise(nt, p * float2(0.5, 3.0), seed) - 0.5;
      albedo *= 1.0 + d * 0.07 * sn.x * sn.y + detail(2.0, fw) * 0.1 * slub;
      slope += d * 0.04 * k * float2(cs.x * sn.y, sn.x * cs.y);
    }
  } else if (kind == 2u) {
    albedo *= 0.84 + 0.2 * vnoise(nt, p * 0.2, seed + 5u);
    if (fw < 1.5) {
      float d = detail(1.2, fw);
      float pebble = smoothstep(0.35, 0.72, vnoise(nt, p * 1.4, seed));
      albedo *= 1.0 + d * 0.1 * (pebble - 0.5);
      rough = mix(rough, min(rough * 1.3, 1.0), d * (1.0 - pebble));
    }
  } else {
    albedo *= 0.965 + 0.07 * vnoise(nt, p * float2(0.12, 0.03), seed + 9u) +
              0.05 * detail(1.6, fw) * (vnoise(nt, p * 0.55, seed + 10u) - 0.5) +
              0.06 * detail(5.0, fw) * (vnoise(nt, p * float2(0.3, 0.1), seed + 13u) - 0.5);
  }
}

inline float3 pages_texture(texture2d<float> nt, float across, float along, float fw, uint seed,
                            float3 tone) {
  tone *= 0.96 + 0.08 * vnoise(nt, float2(across * 0.3, along * 0.04), seed + 71u);
  if (fw >= 2.5) {
    return tone;
  }
  float sig = smoothstep(0.06, 0.0, abs(fract(across / 3.1 + rand01(seed, 5u)) - 0.5) - 0.44);
  float lines = -0.16 * sig * detail(3.1, fw);
  if (fw < 1.0) {
    float sheets = vnoise(nt, float2(across * 6.0, along * 0.05), seed) - 0.5;
    lines += 0.22 * sheets * detail(0.3, fw);
  }
  return tone * (1.0 + lines);
}

inline float4 quat_conj(float4 q) { return float4(-q.xyz, q.w); }

template <bool SPINE>
inline SurfaceParams book_surface(BookIn in, constant FrameUniforms &f,
                                  texture2d<float> spine_atlas, texture2d<float> cover_map,
                                  texture2d<float> page_map,
                                  texture2d<float> nt, texture2d<float> spine_images,
                                  float2 image_fade) {
  constexpr sampler ts(filter::linear, mip_filter::linear, address::clamp_to_edge,
                       max_anisotropy(4));
  uint st = in.style;
  uint bands = STYLE_BANDS(st);
  bool hard = STYLE_HARD(st);
  bool jacket = STYLE_JACKET(st);
  bool foil = STYLE_FOIL(st);
  uint ink_kind = STYLE_INK(st);
  float wear = STYLE_WEAR(st);
  float fade = STYLE_FADE(st);
  uint seed = STYLE_SEED(st);
  uint kind = jacket ? 0u : STYLE_MATERIAL(st);

  float3 sz = in.size * 1000.0;
  float W = sz.x;
  float H = sz.y;
  float D = sz.z;
  float4 shp = book_shape(st, sz);
  float3 m = (in.local + 0.5) * sz;
  uint face = in.face;
  float2 uv;
  if (face == 0u) {
    uv = float2(m.x, m.y);
  } else if (face == 1u) {
    uv = float2(W - m.x, m.y);
  } else if (face == 2u) {
    uv = float2(D - m.z, m.y);
  } else if (face == 3u) {
    uv = float2(m.z, m.y);
  } else {
    uv = float2(m.x, m.z);
  }
  float2 fw2 = fwidth(uv);
  float fw = max(max(fw2.x, fw2.y), 1e-3);

  float3 base = in.color;
  float3 albedo = base;
  float rough = in.roughness;
  float metal = 0.0;
  float2 slope = float2(0.0);
  float ao = 1.0;
  float3 nl = face_normal[face];
  float3 ink = ink_color(ink_kind, in.band_color);
  bool metal_ink = ink_kind == 3u || (foil && ink_kind == 0u);

  if (SPINE) {
    float from_top = H - m.y;
    float4 r = in.atlas_rect;
    uint image = STYLE_IMAGE(st);
    float rib_slope = 0.0;
    float band = 0.0;
    if (image == 0u) {
      band = spine_bands(bands, m.y, from_top, H, fw, rib_slope);
      albedo = mix(base, in.band_color, band);
    } else if (r.x >= 0.0) {
      float2 isz = float2(spine_images.get_width(), spine_images.get_height());
      float2 iuv = float2(mix(r.x, r.z, in.local.x + 0.5), mix(r.y, r.w, 0.5 - in.local.y));
      iuv = clamp(iuv, r.xy + 0.25 / isz, r.zw - 0.25 / isz);
      float far = smoothstep(image_fade.x, image_fade.y,
                             distance(f.camera_position.xyz, in.world));
      albedo = mix(spine_images.sample(ts, iuv).rgb, base, far);
    }
    cover_grain(nt, kind, uv, fw, seed, albedo, rough, slope);
    if (foil || bands == 4u) {
      metal = max(metal, band * 0.55);
      rough = mix(rough, 0.3, band);
    }
    slope.y += rib_slope * 1.1 * detail(1.0, fw);
    float faded = 0.4 * fade * smoothstep(H * 0.25, H, m.y);
    float grey = dot(albedo, float3(0.3, 0.55, 0.15));
    albedo = mix(albedo, grey * 0.85 + 0.06 + albedo * 0.25, faded);

    bool print = image != 2u;
    if (r.x >= 0.0 && print) {
      float2 auv = float2(mix(r.x, r.z, in.local.x + 0.5), mix(r.y, r.w, 0.5 - in.local.y));
      float c = spine_atlas.sample(ts, auv).r;
      if (wear > 0.0) {
        c *= 1.0 - wear * 0.55 * smoothstep(0.55, 0.9, vnoise(nt, uv * float2(0.8, 0.5), seed + 11u));
      }
      albedo = mix(albedo, ink, c);
      slope *= 1.0 - c;
      if (metal_ink) {
        metal = mix(metal, 0.55, c);
        rough = mix(rough, 0.28, c);
      }

    } else if (r.x < 0.0 && print && (in.flags & FLAG_NO_PRINT) == 0u) {
      float2 mg = band_margins(bands, H);
      float end = H - mg.y - 6.0 - 22.0 * step(13.0, W);
      float strip = band01(abs(m.x - W * 0.5), -1.0, W * 0.18, fw) *
                    band01(from_top, mg.x + 4.0, mg.x + 4.0 + (end - mg.x - 4.0) *
                    (0.55 + 0.4 * rand01(seed, 27u)), fw);
      float words = 0.55 + 0.45 * smoothstep(0.2, 0.4, vnoise(nt, float2(from_top * 0.05, 5.0), seed + 65u));
      float author = band01(abs(m.x - W * 0.5), -1.0, W * 0.12, fw) *
                     band01(from_top, end + 6.0, end + 18.0, fw) * step(13.0, W);
      albedo = mix(albedo, ink, (0.3 * strip * words + 0.25 * author) * smoothstep(0.8, 3.0, fw));
    }

    float xn = in.local.x * 2.0;
    if (wear <= 0.0) {
    } else if (hard) {
      float edge = min(from_top, m.y);
      float fray = (1.0 - smoothstep(0.3, 0.8 + 1.8 * wear, edge)) *
                   (0.35 + 0.4 * vnoise(nt, uv * float2(0.12, 0.3), seed + 17u));
      float rub = smoothstep(0.82, 1.0, abs(xn)) * vnoise(nt, uv * float2(0.5, 0.15), seed + 19u);
      float3 bare = float3(0.42, 0.39, 0.34) * (0.6 + 0.4 * dot(base, float3(0.33)));
      albedo = mix(albedo, mix(albedo, bare, 0.8), saturate(wear * (fray * 1.2 + rub * 0.7)));
    } else if (kind == 0u) {
      // Not `detail`: that fade hides the creases beyond 40 cm.
      int creases = int(wear * 4.0 + 0.5);
      float lw = 0.4;
      float cover = saturate(lw / fw);
      float pale = 0.05 + 0.13 * sqrt(saturate(luminance(base)));
      for (int i = 0; i < creases; i++) {
        uint salt = 30u + uint(i);
        float xc = W * (0.2 + 0.6 * rand01(seed, salt));
        float wiggle = (vnoise(nt, float2(m.y * 0.04, float(i) * 7.0), seed) - 0.5) * 2.0;
        float dist = abs(m.x - xc - wiggle);
        float on = smoothstep(0.35, 0.6, vnoise(nt, float2(m.y * 0.025, float(i) * 3.0), seed + 23u));
        float line = (1.0 - smoothstep(0.5 * max(lw, fw), max(lw, fw), dist)) * on * cover;
        albedo = mix(albedo, mix(albedo, float3(0.74, 0.72, 0.68), pale), line);
      }
      float rub = smoothstep(0.86, 1.0, abs(xn)) *
                  smoothstep(0.3, 0.8, vnoise(nt, uv * float2(0.5, 0.025), seed + 19u));
      albedo = mix(albedo, mix(albedo, float3(0.76, 0.74, 0.70), 0.35), saturate(wear * rub));
    }
    albedo *= (1.0 - 0.07 * (0.3 + wear) * (1.0 - smoothstep(0.0, 22.0, from_top))) *
              (0.97 + 0.06 * vnoise(nt, uv * float2(0.05, 0.02), seed + 61u));
    if (!hard) {
      float wave = vnoise(nt, float2(m.y * 0.025, 3.0), seed + 63u) - 0.5;
      slope.x += (0.03 + 0.12 * wear) * wave * detail(8.0, fw);
    }
    if (jacket && wear > 0.0) {
      float chip = (1.0 - smoothstep(0.2, 1.2, from_top)) *
                   step(0.72, vnoise(nt, float2(m.x * 0.8, 0.0), seed + 29u)) * wear;
      albedo = mix(albedo, float3(0.75, 0.73, 0.68), chip);
    }

    // The outline of the spine in src/book_mesh.rs: z = -round × s², then a quarter circle of the
    // corner radius.
    float half_w = max(W * 0.5 - shp.w, 0.1);
    float xm = in.local.x * W;
    float bend = atan(2.0 * shp.z * clamp(xm, -half_w, half_w) / (half_w * half_w));
    if (abs(xm) > half_w) {
      float c = saturate((abs(xm) - half_w) / max(shp.w, 0.01));
      float a_end = abs(bend);
      bend = sign(xm) * (a_end + asin(c) * (1.0 - a_end / M_PI_2_F));
    }
    nl = float3(sin(bend), 0.0, cos(bend));
    if (hard) {
      ao *= 1.0 - 0.25 * pow(abs(xn), 4.0);
    }
  } else if (in.part == PART_PAGES || in.part == PART_READ_PAGES) {
    bool fore = face == 1u;
    float chord = D - (shp.z + shp.w + shp.x);
    float2 q = uv;
    float edge_x = min(q.x - shp.x, W - shp.x - q.x);
    float3 tone = page_tone(seed, wear);
    albedo = pages_texture(nt, q.x, q.y, fw, seed, tone);
    if (face == 4u) {
      float back = saturate(1.0 - q.y / max(D * 0.8, 1.0));
      float dust = (0.1 + 0.15 * wear) * back * (0.6 + 0.4 * vnoise(nt, q * 0.2, seed + 31u));
      albedo = mix(albedo, float3(0.42, 0.40, 0.37), dust);
    }
    rough = 0.9;
    float depth = shp.y + 0.5;
    ao *= mix(0.55, 1.0, smoothstep(0.0, depth * 1.2, edge_x));
    if (fore) {
      float edge_y = min(q.y - shp.y, H - shp.y - q.y);
      ao *= mix(0.6, 1.0, smoothstep(0.0, depth, edge_y));
      float t = (q.x / W) * 2.0 - 1.0;
      albedo *= 0.93 + 0.07 * t * t;
    } else if (hard) {
      float hb = band01(q.y, chord - 1.4, chord + 1.0, fw);
      float stripes = step(0.5, fract(q.x / 1.1));
      float3 hbc = mix(in.band_color, float3(0.78, 0.74, 0.64), stripes * detail(1.1, fw));
      albedo = mix(albedo, hbc, hb);
      ao *= mix(0.7, 1.0, smoothstep(0.0, 2.0, chord - q.y));
    }
  } else if (in.part == PART_EDGE || in.part == PART_CAP) {
    float3 edge = base * 0.8;
    float outer = min(uv.x, W - uv.x);
    if (in.part == PART_CAP) {
      float half_w = max(W * 0.5 - shp.w, 0.1);
      float s = clamp((m.x - W * 0.5) / half_w, -1.0, 1.0);
      outer = D - shp.z * s * s - m.z;
    }
    if (jacket) {
      edge = mix(mix(base, float3(0.78, 0.75, 0.68), 0.35), mix(base, float3(0.05), 0.6),
                 smoothstep(0.3, 0.45, outer));
    } else if (!hard) {
      edge = mix(base, float3(0.78, 0.76, 0.70), 0.5);
    }
    albedo = edge;
    cover_grain(nt, kind, uv, fw, seed, albedo, rough, slope);
    if (hard && wear > 0.0) {
      float rub = smoothstep(0.45, 0.85, vnoise(nt, uv * float2(0.6, 0.6), seed + 37u));
      albedo = mix(albedo, float3(0.36, 0.34, 0.30) * (0.7 + 0.3 * dot(base, float3(0.33))),
                   saturate(wear * rub * 0.8));
    }
    if (in.part == PART_CAP) {
      ao *= 0.85;
    }
  } else if (in.part == PART_LEAF || in.part == PART_READ_LEAF) {
    albedo = page_tone(seed, wear) * 1.05;
    float joint = D - shp.z - shp.w;
    bool right = in.part == PART_LEAF;
    float across = right ? joint - m.z : m.z - shp.y;
    float2 puv = saturate(float2(across / max(joint - shp.y, 1.0),
                                 (H - shp.y - m.y) / max(H - 2.0 * shp.y, 1.0)));
    if (right && (in.page & PAGE_TITLE) != 0u) {
      albedo *= page_map.sample(ts, puv).rgb;
    } else if ((in.page & PAGE_SPREAD) != 0u && (right || (in.page & PAGE_LEFT) != 0u)) {
      albedo *= page_map.sample(ts, float2(right ? 0.5 + 0.5 * puv.x : 0.5 * puv.x, puv.y)).rgb;
    }
    rough = 0.85;
    float gutter = (D - shp.z - shp.w) - m.z;
    ao *= mix(0.5, 1.0, smoothstep(0.0, 16.0, gutter));
    float edge = min(min(m.y, H - m.y), m.z);
    ao *= mix(0.8, 1.0, smoothstep(0.0, 2.0 + shp.y, edge));
  } else if (in.part == PART_INNER) {
    float pick = rand01(seed, 81u);
    float3 cream = mix(page_tone(seed, wear), float3(0.80, 0.73, 0.58), 0.45);
    if (in.moved == 0u) {
      albedo = mix(page_tone(seed, wear) * 0.9, base, 0.25);
    } else if (hard) {
      if (pick < 0.5) {
        albedo = cream;
      } else {
        const float3 papers[5] = {float3(0.30, 0.05, 0.04), float3(0.05, 0.08, 0.20),
                                  float3(0.06, 0.15, 0.08), float3(0.50, 0.34, 0.11),
                                  float3(0.22, 0.25, 0.28)};
        float3 paper = mix(papers[uint(rand01(seed, 82u) * 5.0) % 5u], in.band_color, 0.35);
        if (pick < 0.8) {
          albedo = paper;
        } else {
          float2 q = float2(D - m.z, m.y) / 9.0;
          float2 c = abs(fract(q + float2(0.5 * floor(q.y), 0.0)) - 0.5);
          float motif = 1.0 - smoothstep(0.24, 0.24 + fw / 9.0, c.x + c.y);
          albedo = mix(cream, paper, 0.12 + 0.75 * motif * detail(9.0, fw));
        }
      }
      float turn = min(min(m.y, H - m.y), m.z);
      albedo = mix(base * 0.9, albedo, smoothstep(4.0 - 0.5 * fw, 4.0 + 0.5 * fw, turn));
    } else {
      albedo = pick < 0.8 ? float3(0.80, 0.79, 0.76) : mix(base, float3(0.80, 0.79, 0.76), 0.25);
    }
    albedo *= 0.985 + 0.03 * vnoise(nt, uv * 0.07, seed + 85u);
    if (in.board.w != 1.0 && !in.open.read &&
        (in.page & (PAGE_SPREAD | PAGE_LEFT)) == (PAGE_SPREAD | PAGE_LEFT)) {
      float joint = D - shp.z - shp.w;
      float2 puv = float2((m.z - shp.y) / max(joint - shp.y, 1.0),
                          (H - shp.y - m.y) / max(H - 2.0 * shp.y, 1.0));
      if (all(puv >= 0.0) && all(puv <= 1.0)) {
        albedo = page_tone(seed, wear) * 1.05 * page_map.sample(ts, float2(0.5 * puv.x, puv.y)).rgb;
      }
    }
    rough = 0.85;
    float d = min(min(H - m.y, m.y), m.z);
    ao *= in.board.w == 1.0 ? mix(0.45, 0.9, saturate(d / max(shp.y, 0.5))) : 0.95;
  } else if (in.part == PART_LINING) {
    float stripes = step(0.5, fract(uv.x / 1.1));
    albedo = mix(in.band_color, float3(0.78, 0.74, 0.64), stripes * detail(1.1, fw)) * 0.8;
    ao *= 0.6;
  } else if (in.part == PART_BOX && (face >= 4u || face == 1u)) {
    bool fore = face == 1u;
    float tb = hard ? 2.4 : 0.35;
    float over = hard ? 3.0 : 0.0;
    float back = hard ? 3.2 : 0.5;
    float2 lo, hi;
    if (fore) {
      lo = float2(tb, over);
      hi = float2(W - tb, H - over);
    } else {
      lo = float2(tb, over);
      hi = float2(W - tb, D - back);
    }
    float3 v = quat_rotate(quat_conj(in.rotation), f.camera_position.xyz - in.world);
    float3 vf = fore ? float3(-v.x, v.y, -v.z) : (face == 4u ? float3(v.x, v.z, v.y)
                                                             : float3(v.x, v.z, -v.y));
    float2 p = uv;
    bool opening = all(p > lo) && all(p < hi);
    if (!opening) {
      float3 edge = base * 0.8;
      if (jacket) {
        float outer = fore ? min(p.x, W - p.x) : min(min(p.x, W - p.x), D - p.y);
        edge = mix(base * 0.8, mix(base, float3(0.05), 0.65), step(0.35, outer));
      } else if (!hard) {
        edge = mix(base, float3(0.78, 0.76, 0.70), 0.5);
      }
      albedo = edge;
      cover_grain(nt, kind, uv, fw, seed, albedo, rough, slope);
    } else {
      float2 q = p;
      if (over > 0.0) {
        q = p - vf.xy / max(vf.z, 1e-3) * over;
      }
      if (all(q > lo) && all(q < hi)) {
        float3 tone = page_tone(seed, wear);
        float3 pages = fore ? pages_texture(nt, q.x, q.y, fw, seed, tone)
                            : pages_texture(nt, q.x, q.y, fw, seed, tone);
        if (face == 4u) {
          float back = saturate(1.0 - q.y / max(D * 0.8, 1.0));
          float dust = (0.1 + 0.15 * wear) * back * (0.6 + 0.4 * vnoise(nt, q * 0.2, seed + 31u));
          pages = mix(pages, float3(0.42, 0.40, 0.37), dust);
        }
        albedo = pages;
        rough = 0.9;
        float edge_d = min(min(q.x - lo.x, hi.x - q.x), min(q.y - lo.y, hi.y - q.y));
        if (hard) {
          ao *= mix(0.45, 1.0, smoothstep(0.0, 3.0, edge_d));
          if (!fore) {
            float hb = band01(q.y, hi.y - 1.6, hi.y + 2.0, fw);
            float stripes = step(0.5, fract(q.x / 1.1));
            float3 hbc = mix(in.band_color, float3(0.78, 0.74, 0.64), stripes * detail(1.1, fw));
            albedo = mix(albedo, hbc, hb);
          }
        } else {
          ao *= mix(0.8, 1.0, smoothstep(0.0, 1.0, edge_d));
        }
        if (fore) {
          float t = (q.x / W) * 2.0 - 1.0;
          albedo *= 0.93 + 0.07 * t * t;
        }
      } else {
        albedo = mix(base, float3(0.72, 0.68, 0.60), 0.5) * 0.5;
        ao *= 0.45;
      }
    }
  } else {
    cover_grain(nt, kind, uv, fw, seed, albedo, rough, slope);
    albedo *= 0.94;
    float from_spine = uv.x;
    if (face == 3u) {
      from_spine = D - uv.x;
    }
    if (hard) {
      float g = (from_spine - 7.5) / 1.0;
      float groove = exp(-g * g);
      float dg = -2.0 * g * groove;
      slope.x -= 0.45 * dg * (face == 2u ? 1.0 : -1.0) * detail(1.0, fw);
      ao *= 1.0 - 0.2 * groove;
    }
    if (in.cover != 0u && face == 2u) {
      float2 cuv = float2(from_spine / D, 1.0 - m.y / H);
      albedo = cover_map.sample(ts, cuv).rgb;
      rough = 0.45;
      metal = 0.0;
    }
    float corner = length(float2(D - from_spine, min(m.y, H - m.y)));
    float rubbed = (1.0 - smoothstep(0.0, 3.5 + 3.0 * wear, corner)) * wear;
    albedo = mix(albedo, float3(0.55, 0.52, 0.47) * (0.5 + dot(base, float3(0.5))), rubbed * 0.6);
  }

  {
    float3 tu = face == 0u ? float3(1, 0, 0)
              : face == 1u ? float3(-1, 0, 0)
              : face == 2u ? float3(0, 0, -1)
              : face == 3u ? float3(0, 0, 1) : float3(1, 0, 0);
    float3 tv = face < 4u ? float3(0, 1, 0) : float3(0, 0, 1);
    nl -= tu * slope.x + tv * slope.y;
  }

  {
    float r = hard ? 1.1 : 0.6;
    float de = detail(r * 3.0, fw) * 1.2;
    float3 dist = (0.5 - abs(in.local)) * sz;
    float3 t = (1.0 - saturate(dist / r)) * de * sign(in.local);
    float3 keep = face < 2u ? float3(face == 0u ? 0.0 : 1.0, 1.0, 0.0)
                            : (face < 4u ? float3(0.0, 1.0, 1.0) : float3(1.0, 0.0, 1.0));
    nl = normalize(nl + t * keep);
  }

  if (in.moved == 0u) {
    ao *= mix(0.45, 1.0, smoothstep(0.0, 14.0, m.y));
    if (face == 5u) {
      ao *= 0.4;
    }
  }

  SurfaceParams s = surface_defaults();
  s.position = in.world;
  float3 n = normalize(quat_rotate(in.rotation, quat_rotate(in.board, nl)));
  s.normal = n;
  s.albedo = albedo;
  s.roughness = rough;
  s.metalness = metal;
  s.occlusion = float3(ao);
  return s;
}

// With the AgX curve, 3 is about 233 of 255 and the limit 6 is 245: a pale spine in the sun keeps
// the texture of its paper.
inline float3 book_shoulder(float3 c, constant FrameUniforms &f) {
  float k = f.env.w > 0.0 ? f.env.w : 1.0;
  float l = luminance(c) * k;
  if (l <= 3.0) {
    return c;
  }
  float x = l - 3.0;
  return c * ((3.0 + x / (1.0 + x / 3.0)) / l);
}

inline void book_baked_light(thread SurfaceParams &s, BookIn in, constant FrameUniforms &f,
                             constant BookDraw &draw, device const half4 *light,
                             device const half4 *probes, depth2d<float> shadow_map,
                             texture2d<float> light_map) {
  if (f.gi.x < 0.5) {
    s.occlusion *= in.occlusion;
    return;
  }
  s.baked = true;
  s.baked_lamps = true;
  if (in.moved != 0u) {
    float3 p = s.position + in.light_shift;
    s.baked_light = probe_light(probes, f.probes, p, s.normal);
    s.sun_visibility = held_sun_visibility(p, s.normal, f, shadow_map);
    float w = draw.under_v.w;
    if (w > 0.0) {
      // The probes are 0.3 to 0.5 m apart: they give a cover under a lamp twice the light of the
      // table under it.
      constexpr sampler lsx(filter::linear, address::clamp_to_edge);
      float3 q = float3(s.position.x, s.position.z, 1.0);
      float2 uv = float2(dot(float3(draw.under_u.xyz), q), dot(float3(draw.under_v.xyz), q));
      float4 e = light_map.sample(lsx, uv);
      float3 under = e.rgb * mix(0.5, 1.0, saturate(s.normal.y));
      // A side also sees the wooden top (albedo 0.4) in half of its view. Without it, the edges of
      // the pages in a sun patch are a dark band.
      float3 sun_on_top = f.sun_direction.w > 0.5
                              ? f.sun_color.rgb * saturate(e.a) * saturate(f.sun_direction.y) / M_PI_F
                              : float3(0.0);
      under += (1.0 - saturate(s.normal.y)) * 0.5 * 0.4 * (e.rgb + sun_on_top);
      float visible = saturate(e.a);
      if (f.sun_direction.w > 0.5 && dot(s.normal, f.sun_direction.xyz) > 0.0) {
        float map = sun_visibility(s.position, s.normal, f, shadow_map, false, -1.0, false, true);
        if (map >= 0.0) {
          visible = map;
        }
      }
      s.baked_light = mix(s.baked_light, under, w);
      s.sun_visibility = mix(s.sun_visibility, visible, w);
    }
  } else {
    float4 e = book_light(light, in.index, in.face, in.local);
    float3 l = e.rgb;
    if (in.face == 4u) {
      float4 top = book_light(light, in.index, 0u, float3(0.0, 0.5, 0.5));
      float from_spine = (0.5 - in.local.z) * in.size.z * 1000.0;
      l = mix(l, max(l, top.rgb * 0.55), exp(-from_spine / 35.0));
    }
    if (in.face == 2u || in.face == 3u) {
      // The one sample of a side lies between two books: with it alone, the part that shows past
      // the next book is a black plate.
      float2 in_mm = float2(0.5 - in.local.z, 0.5 - in.local.y) * in.size.zy * 1000.0;
      float open = exp(-min(in_mm.x, in_mm.y) / 60.0);
      l = max(l, book_light(light, in.index, 4u, in.local).rgb * 0.5 * open);
    }
    s.baked_light = l * bent_light(s.normal, in.normal);
    s.sun_visibility = saturate(e.a);
    if (f.sun_direction.w > 0.5 && dot(in.normal, f.sun_direction.xyz) > 0.0) {
      float map = sun_visibility(s.position, in.normal, f, shadow_map, false, -1.0, false, true);
      if (map >= 0.0) {
        s.sun_visibility = map;
      }
    }
  }
}

fragment float4 book_spine_fragment(BookOut out [[stage_in]],
                                    device const BookInstance *books [[buffer(FRAG_BOOKS)]],
                                    constant BookDraw &draw [[buffer(FRAG_BOOK_DRAW)]],
                                    constant FrameUniforms &f [[buffer(FRAG_FRAME)]],
                                    constant Lamp *lamps [[buffer(FRAG_LAMPS)]],
                                    depth2d<float> shadow_map [[texture(TEX_SHADOW)]],
                                    texturecube<float> prefiltered [[texture(TEX_PREFILTERED)]],
                                    texturecube<float> irradiance [[texture(TEX_IRRADIANCE)]],
                                    texture2d<float> spine_atlas [[texture(TEX_SPINE_ATLAS)]],
                                    texture2d<float> cover_map [[texture(TEX_COVER)]],
                                    texture2d<float> nt [[texture(TEX_NOISE)]],
                                    texture2d<float> spine_images [[texture(TEX_SPINE_IMAGES)]],
                                    constant BookUniforms &u [[buffer(FRAG_MATERIAL)]],
                                    device const half4 *book_light_data [[buffer(FRAG_BOOK_LIGHT)]],
                                    device const half4 *probes [[buffer(FRAG_PROBES)]],
                                    texture2d<float> ao_map [[texture(TEX_AO)]],
                                    texture2d<float> light_map [[texture(TEX_LIGHT_MAP)]]) {
  BookIn in = book_in(out, books, draw);
  SurfaceParams s = book_surface<true>(in, f, spine_atlas, cover_map, cover_map, nt,
                                       spine_images, u.spine.xy);
  book_baked_light(s, in, f, draw, book_light_data, probes, shadow_map, light_map);
  // The occlusion pass leaves a moved book out: its occlusion would be that of what stands behind
  // it.
  if (in.moved == 0u) {
    ssao_apply(s, out.position, f, ao_map);
  }
  if (f.gi.z > 0.5) {
    specular_aa(s);
  }
  return float4(book_shoulder(shade(s, f, lamps, shadow_map, prefiltered, irradiance), f), 1.0);
}

fragment float4 book_fragment(BookOut out [[stage_in]],
                              device const BookInstance *books [[buffer(FRAG_BOOKS)]],
                              constant BookDraw &draw [[buffer(FRAG_BOOK_DRAW)]],
                              constant FrameUniforms &f [[buffer(FRAG_FRAME)]],
                              constant Lamp *lamps [[buffer(FRAG_LAMPS)]],
                              depth2d<float> shadow_map [[texture(TEX_SHADOW)]],
                              texturecube<float> prefiltered [[texture(TEX_PREFILTERED)]],
                              texturecube<float> irradiance [[texture(TEX_IRRADIANCE)]],
                              texture2d<float> spine_atlas [[texture(TEX_SPINE_ATLAS)]],
                              texture2d<float> cover_map [[texture(TEX_COVER)]],
                              texture2d<float> nt [[texture(TEX_NOISE)]],
                              device const half4 *book_light_data [[buffer(FRAG_BOOK_LIGHT)]],
                              device const half4 *probes [[buffer(FRAG_PROBES)]],
                              texture2d<float> ao_map [[texture(TEX_AO)]],
                              texture2d<float> light_map [[texture(TEX_LIGHT_MAP)]],
                              texture2d<float> page_map [[texture(TEX_PAGE)]]) {
  BookIn in = book_in(out, books, draw);
  SurfaceParams s = book_surface<false>(in, f, spine_atlas, cover_map, page_map, nt,
                                        spine_atlas, float2(5.0, 6.0));
  book_baked_light(s, in, f, draw, book_light_data, probes, shadow_map, light_map);
  // The occlusion pass leaves a moved book out: its occlusion would be that of what stands behind
  // it.
  if (in.moved == 0u) {
    ssao_apply(s, out.position, f, ao_map);
    if (in.face >= 4u) {
      // Seen at a low angle, a texel of the occlusion covers a long strip of the head: the gaps
      // between the books smear over it in dark streaks.
      s.ssao = mix(1.0, s.ssao, 0.3);
      s.sun_contact = mix(1.0, s.sun_contact, 0.3);
    } else if (in.face == 2u || in.face == 3u) {
      s.ssao = mix(1.0, s.ssao, 0.5);
    }
  }
  if (f.gi.z > 0.5) {
    specular_aa(s);
  }
  return float4(book_shoulder(shade(s, f, lamps, shadow_map, prefiltered, irradiance), f), 1.0);
}

struct MarkerOut {
  float4 position [[position]];
  float3 world;
  float3 normal;
  // x: across the ribbon (-0.5 to 0.5), y: mm from the lower end of the box.
  float2 box;
  uint kind [[flat]];
  uint part [[flat]];
  uint seed [[flat]];
  float occlusion [[flat]];
  uint book [[flat]];
  uint moved [[flat]];
  float3 light_shift [[flat]];
};

inline bool marker_box(BookInstance b, uint part, thread float3 &centre, thread float3 &half_size,
                       thread float &yaw) {
  uint kind = b.flags & 3u;
  uint seed = STYLE_SEED(b.style);
  float3 size = float3(b.size);
  float w = size.x;
  float h = size.y;
  float d = size.z;
  yaw = 0.0;
  if (kind == 2u || kind == 3u) {
    float out = 0.016 + 0.006 * rand01(seed, 41u);
    uint above = b.flags >> 24;
    if (above > 0u) {
      out = clamp(float(above) * 0.001 - 0.004, 0.003, out);
    }
    float sh = min(0.075, h * 0.45);
    float sd = min(0.03, d * 0.3);
    float side = rand01(seed, 43u) < 0.5 ? 1.0 : -1.0;
    float x = (rand01(seed, 42u) - 0.5) * 0.2 * w;
    float z = d * 0.5 - 0.016 - sd * 0.5;
    float room = max(0.5 * w - abs(x) - 0.0015, 0.0);
    float most = asin(clamp(room / (sd * 0.5), 0.0, 1.0));
    // One turn for both parts: a part above the head that bends further meets the part inside at a
    // kink.
    yaw = side * min(0.1, most);
    if (part == 0u) {
      float inside = sh - out;
      centre = float3(x, h * 0.5 - inside * 0.5, z);
      half_size = float3(0.0002, inside * 0.5, sd * 0.5);
    } else {
      centre = float3(x, h * 0.5 + out * 0.5, z);
      half_size = float3(0.0002, out * 0.5, sd * 0.5);
    }
    return true;
  }
  if (kind == 1u) {
    float progress = float((b.flags >> 8) & 255u) / 255.0;
    float lead = float((b.flags >> 16) & 255u) * 0.001;
    float hang = 0.012 + 0.045 * progress;
    float x = clamp(w * 0.15, -w * 0.5 + 0.004, w * 0.5 - 0.004);
    float t = 0.0003;
    if (part == 0u) {
      float z = lead > 0.0 ? d * 0.5 + lead : d * 0.5 - 0.006;
      float top = lead > 0.0 ? -h * 0.5 + 2.0 * t : -h * 0.5 + 0.02;
      float bottom = -h * 0.5 - hang;
      centre = float3(x, (top + bottom) * 0.5, z);
      half_size = float3(0.0035, (top - bottom) * 0.5, t);
      return true;
    }
    if (lead <= 0.0) {
      return false;
    }
    float z0 = d * 0.5 - 0.02;
    float z1 = d * 0.5 + lead + t;
    centre = float3(x, -h * 0.5 + t, (z0 + z1) * 0.5);
    half_size = float3(0.0035, t, (z1 - z0) * 0.5);
    return true;
  }
  return false;
}

inline float3 turn_y(float3 v, float a) {
  float c = cos(a);
  float s = sin(a);
  return float3(c * v.x + s * v.z, v.y, -s * v.x + c * v.z);
}

vertex MarkerOut marker_vertex(uint vid [[vertex_id]], uint iid [[instance_id]],
                               device const BookInstance *books [[buffer(INSTANCES)]],
                               device const uint *markers [[buffer(MARKERS)]],
                               constant FrameUniforms &f [[buffer(FRAME)]],
                               constant BookDraw &draw [[buffer(BOOK_DRAW)]]) {
  uint index = markers[iid];
  BookInstance b = books[index];
  uint part = vid / 36u;
  uint face;
  float3 unit = book_local(vid % 36u, face);
  float3 centre;
  float3 half_size;
  float yaw;
  MarkerOut out;
  bool exists = marker_box(b, part, centre, half_size, yaw);
  float3 local = centre + turn_y(unit * 2.0 * half_size, yaw);
  out.world = float3(b.position) + quat_rotate(b.rotation, local);
  out.position = in_hand(f.view_proj * float4(out.world, 1.0), draw);
  if (!exists || is_hidden(draw, index)) {
    out.position = float4(0.0, 0.0, -1.0, 1.0);
  }
  out.normal = quat_rotate(b.rotation, turn_y(face_normal[face], yaw));
  out.box = float2(unit.x, (unit.y + 0.5) * half_size.y * 2000.0);
  out.kind = b.flags & 3u;
  out.part = part;
  out.seed = STYLE_SEED(b.style);
  out.occlusion = b.occlusion;
  out.book = index;
  out.moved = draw.moved;
  out.light_shift = float3(draw.light_shift);
  return out;
}

vertex float4 marker_shadow_vertex(uint vid [[vertex_id]], uint iid [[instance_id]],
                                   device const BookInstance *books [[buffer(INSTANCES)]],
                                   device const uint *markers [[buffer(MARKERS)]],
                                   constant FrameUniforms &f [[buffer(FRAME)]]) {
  BookInstance b = books[markers[iid]];
  uint part = vid / 36u;
  uint face;
  float3 unit = book_local(vid % 36u, face);
  float3 centre;
  float3 half_size;
  float yaw;
  if (!marker_box(b, part, centre, half_size, yaw)) {
    return float4(0.0, 0.0, -1.0, 1.0);
  }
  float3 local = centre + turn_y(unit * 2.0 * half_size, yaw);
  float3 world = float3(b.position) + quat_rotate(b.rotation, local);
  return f.view_proj * float4(world, 1.0);
}

fragment float4 marker_fragment(MarkerOut in [[stage_in]], bool front [[front_facing]],
                                constant FrameUniforms &f [[buffer(FRAG_FRAME)]],
                                constant BookUniforms &u [[buffer(FRAG_MATERIAL)]],
                                constant Lamp *lamps [[buffer(FRAG_LAMPS)]],
                                depth2d<float> shadow_map [[texture(TEX_SHADOW)]],
                                texturecube<float> prefiltered [[texture(TEX_PREFILTERED)]],
                                texturecube<float> irradiance [[texture(TEX_IRRADIANCE)]],
                                device const half4 *book_light_data [[buffer(FRAG_BOOK_LIGHT)]],
                                device const half4 *probes [[buffer(FRAG_PROBES)]],
                                texture2d<float> ao_map [[texture(TEX_AO)]]) {
  // No screen-space occlusion: a slip or a ribbon is thinner than a texel of it, and would take the
  // dark of the gap behind it.
  SurfaceParams s = surface_defaults();
  s.position = in.world;
  s.normal = normalize(in.normal);
  s.occlusion = float3(in.occlusion);
  if (f.gi.x > 0.5) {
    s.baked = true;
    s.baked_lamps = true;
    s.occlusion = float3(1.0);
    if (in.moved != 0u) {
      float3 p = s.position + in.light_shift;
      s.baked_light = probe_light(probes, f.probes, p, s.normal);
      s.sun_visibility = held_sun_visibility(p, s.normal, f, shadow_map);
    } else {
      // The shelf above shades the head sample most: with it alone, the slips at dusk are black
      // tabs.
      float4 e = in.kind == 1u ? book_light(book_light_data, in.book, 0u, float3(0.0, -0.5, 0.5))
                               : book_light(book_light_data, in.book, 4u, float3(0.0));
      if (in.kind != 1u) {
        float4 top = book_light(book_light_data, in.book, 0u, float3(0.0, 0.5, 0.5));
        e = float4(max(e.rgb, top.rgb * 0.75), max(e.a, top.a * 0.75));
      }
      s.baked_light = e.rgb;
      s.sun_visibility = saturate(e.a);
    }
  }
  if (in.kind == 1u) {
    if (in.part == 0u && in.box.y < 4.0 * (1.0 - 2.0 * abs(in.box.x))) {
      discard_fragment();
    }
    const float3 colors[4] = {float3(0.32, 0.025, 0.035), float3(0.03, 0.05, 0.16),
                              float3(0.04, 0.12, 0.06), float3(0.55, 0.38, 0.12)};
    float3 c = colors[uint(rand01(in.seed, 51u) * 4.0) & 3u];
    float threads = 0.92 + 0.08 * sin(in.box.x * 60.0);
    s.albedo = c * threads;
    s.roughness = 0.38;
  } else {
    float3 paper;
    if (in.kind == 2u) {
      paper = u.accent.rgb;
    } else {
      const float3 tones[4] = {float3(0.78, 0.72, 0.60), float3(0.74, 0.66, 0.50),
                               float3(0.80, 0.77, 0.70), float3(0.68, 0.72, 0.66)};
      paper = tones[uint(rand01(in.seed, 52u) * 4.0) & 3u];
    }
    s.albedo = paper;
    s.roughness = 0.85;
  }
  if (!front) {
    s.normal = -s.normal;
  }
  return float4(shade(s, f, lamps, shadow_map, prefiltered, irradiance), 1.0);
}

struct ContactOut {
  float4 position [[position]];
  float2 mm;
  float half_width [[flat]];
  // For a book that lies on a surface: minus the half depth of its outline.
  float reach [[flat]];
  float strength [[flat]];
};

vertex ContactOut contact_vertex(uint vid [[vertex_id]], uint iid [[instance_id]],
                                 device const BookInstance *books [[buffer(INSTANCES)]],
                                 constant FrameUniforms &f [[buffer(FRAME)]],
                                 constant BookDraw &draw [[buffer(BOOK_DRAW)]],
                                 device const half *contacts [[buffer(CONTACTS)]]) {
  BookInstance b = books[iid];
  float reach = float(contacts[iid]);
  float3 size = float3(b.size);
  const float margin = 0.008;
  float2 c = quad_corner[vid];
  ContactOut out;
  if (draw.moved != 0u) {
    // A moved book that lies on its back cover. Here `reach` is the strength of the shadow.
    const float m = 0.03;
    float d = size.z;
    float beyond = draw.open > 1.6 ? d : 0.0;
    float z0 = -0.5 * d;
    float z1 = 0.5 * d + beyond;
    float zc = 0.5 * (z0 + z1);
    float y = mix(-0.5 * size.y - m, 0.5 * size.y + m, c.x);
    float z = mix(z0 - m, z1 + m, c.y);
    float3 local = float3(-0.5 * size.x - 0.001, y, z);
    out.position = f.view_proj * float4(float3(b.position) + quat_rotate(b.rotation, local), 1.0);
    if (reach <= 0.0) {
      out.position = float4(0.0, 0.0, -1.0, 1.0);
    }
    out.mm = float2(y, z - zc) * 1000.0;
    out.half_width = 0.5 * size.y * 1000.0;
    out.reach = -0.5 * (z1 - z0) * 1000.0;
    out.strength = reach;
    return out;
  }
  float x = mix(-0.5 * size.x - margin, 0.5 * size.x + margin, c.x);
  float z = mix(0.5 * size.z - 0.02, 0.5 * size.z + reach, c.y);
  float3 local = float3(x, -0.5 * size.y + 0.0004, z);
  out.position = f.view_proj * float4(float3(b.position) + quat_rotate(b.rotation, local), 1.0);
  if (reach <= 0.0 || is_hidden(draw, iid)) {
    out.position = float4(0.0, 0.0, -1.0, 1.0);
  }
  out.mm = float2(x, z - 0.5 * size.z) * 1000.0;
  out.half_width = 0.5 * size.x * 1000.0;
  out.reach = reach * 1000.0;
  out.strength = 1.0;
  return out;
}

fragment float4 contact_fragment(ContactOut in [[stage_in]]) {
  if (in.reach < 0.0) {
    float2 out_of = max(abs(in.mm) - float2(in.half_width, -in.reach), 0.0);
    float shade = 0.55 * exp(-length(out_of) / 10.0) * in.strength;
    return float4(float3(1.0 - shade), 1.0);
  }
  float dx = max(abs(in.mm.x) - in.half_width, 0.0);
  float dz = max(in.mm.y, 0.0);
  float dist = length(float2(dx, dz));
  float shade = 0.6 * exp(-dist / 5.0) * saturate((in.reach - dz) / 4.0);
  return float4(float3(1.0 - shade), 1.0);
}
