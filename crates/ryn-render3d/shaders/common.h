// Each struct has the layout of the Rust struct of the same name, with or without `Gpu`, in
// src/gpu.rs or src/scene.rs.

#pragma once
#include <metal_stdlib>
using namespace metal;

#define VERTICES 0
#define INSTANCES 1
#define FRAME 2
#define BOOK_DRAW 3
#define MARKERS 4
#define CONTACTS 5
#define BOOK_MESH 6
#define BOOK_LIST 7
#define FRAG_FRAME 0
#define FRAG_MATERIAL 1
#define FRAG_LAMPS 2
#define FRAG_POST 3
#define FRAG_BOOKS 4
#define FRAG_BOOK_DRAW 5
#define FRAG_BOOK_LIGHT 6
#define FRAG_PROBES 7
#define FRAG_REFL 8
#define TEX_BASE 0
#define TEX_NORMAL 1
#define TEX_EMISSIVE 2
#define TEX_LIGHT_MAP 3
#define TEX_SHADOW 4
#define TEX_PREFILTERED 5
#define TEX_IRRADIANCE 6
#define TEX_SPINE_ATLAS 7
#define TEX_COVER 8
#define TEX_NOISE 9
#define TEX_ORM 10
#define TEX_AO 11
#define TEX_REFL 12
#define TEX_REFL_GRID 13
#define TEX_PAGE 14
#define TEX_SPINE_IMAGES 15
#define TEX_SOURCE 0

#define MAX_LAMPS 8
#define BOOK_LIGHT_SAMPLES 8

struct MeshVertex {
  packed_float3 position;
  packed_float3 normal;
  float2 uv;
  float2 uv2;
  uchar4 color;
  uchar4 tint;
  float4 edge;
};

struct ProbeGrid {
  float4 origin;
  uint4 dims;
};

struct FrameUniforms {
  float4x4 view_proj;
  float4x4 sun_view_proj;
  float4 camera_position;
  float4 sun_direction;
  float4 sun_color;
  float4 ambient;
  float4 shadow;
  float4 env;
  float4 gi;            // x: 1 if the light is baked, y: the weight of the baked light, z: 1 with the fine detail
  ProbeGrid probes;
  float4 ao;
  float4 ao_area;
  float4 refl;
  float4 refl_dims;
};

struct ReflProbe {
  float4 capture;
  float4 lo;      // w: the border with the probe before it, along the room (or far away)
  float4 hi;      // w: the border with the probe after it
};

struct MaterialUniforms {
  float4 base_color;
  float4 emissive;   // w: the large-scale variation
  float4 params;
  uint4 maps;
  uint4 kinds;
  float4 extra;
  float4 planks;
};

struct Lamp {
  float4 position_range;
  float4 color;
  float4 direction;
  float4 params;
};

struct BookInstance {
  packed_float3 position;
  float occlusion;
  float4 rotation;
  packed_float3 size;
  float roughness;
  packed_float3 color;
  uint style;
  packed_float3 band_color;
  uint flags;
  float4 atlas_rect;
};

struct BookDraw {
  uint hidden[8];
  uint hidden_count;
  uint cover;
  uint moved;
  uint mesh;
  uint list;
  float hand;
  packed_float3 light_shift;
  float open;
  uint page;
  float share;
  packed_float4 under_u;
  packed_float4 under_v;
};

struct BookMeshVertex {
  packed_float3 anchor;
  uint face;
  float4 x;
  float4 y;
  float4 z;
};

struct BookUniforms {
  float4 accent;
  float4 spine;
};

struct PostUniforms {
  float4 params;
  float4 grade;
  float4 white;
  float4 lens;
  float4 bloom;
  float4 tone;
                 // tone.z: 1 for a bilinear upscale (a render scale below 0.5)
};

struct FilterUniforms {
  float4 params;
};

struct FullscreenOut {
  float4 position [[position]];
  float2 uv;
};

inline float3 quat_rotate(float4 q, float3 v) {
  float3 t = 2.0 * cross(q.xyz, v);
  return v + q.w * t + cross(q.xyz, t);
}

struct SurfaceParams {
  float3 position;
  float3 normal;
  float3 albedo;
  float roughness;
  float metalness;
  float3 emissive;
  float3 occlusion;
  float3 light_map;
  bool has_light_map;
  // `baked_light` is irradiance / π, without the sun.
  bool baked;
  float3 baked_light;
  float sun_visibility;
  bool baked_lamps;
  bool fast_shadow;
  bool sun_known;
  float ssao;
  float sun_contact;
  float reflection;
  bool local;
  float3 local_specular;
  float local_irradiance;
};

inline SurfaceParams surface_defaults() {
  SurfaceParams s;
  s.position = float3(0.0);
  s.normal = float3(0.0, 1.0, 0.0);
  s.albedo = float3(0.0);
  s.roughness = 1.0;
  s.metalness = 0.0;
  s.emissive = float3(0.0);
  s.occlusion = float3(1.0);
  s.light_map = float3(0.0);
  s.has_light_map = false;
  s.baked = false;
  s.baked_light = float3(0.0);
  s.sun_visibility = 1.0;
  s.baked_lamps = false;
  s.fast_shadow = false;
  s.sun_known = false;
  s.ssao = 1.0;
  s.sun_contact = 1.0;
  s.reflection = 1.0;
  s.local = false;
  s.local_specular = float3(0.0);
  s.local_irradiance = 0.0;
  return s;
}

inline void ssao_apply(thread SurfaceParams &sp, float4 pos, constant FrameUniforms &f,
                       texture2d<float> ao) {
  if (f.ao.x <= 0.0) {
    return;
  }
  constexpr sampler s(filter::linear, address::clamp_to_edge);
  float2 size = float2(ao.get_width(), ao.get_height());
  float2 uv = min(pos.xy * f.ao.y, f.ao_area.xy - 0.5) / size;
  float2 a;
  if (f.gi.z > 0.5) {
    // One bilinear sample leaves a bright rim of 1 to 2 occlusion texels where a near object meets
    // a dark corner behind it.
    constexpr sampler g(filter::nearest, address::clamp_to_edge);
    float t = f.ao.w / (pos.z + f.ao.z);
    float2 q = uv * size - 0.5;
    float2 fr = fract(q);
    float2 c = (floor(q) + 1.0) / size;
    // Gather order: (0, 1), (1, 1), (1, 0), (0, 0) of the 2 × 2 texels.
    float4 occ = ao.gather(g, c, int2(0), component::x);
    float4 dist = ao.gather(g, c, int2(0), component::y);
    float4 sun = ao.gather(g, c, int2(0), component::z);
    float4 w = float4((1.0 - fr.x) * fr.y, fr.x * fr.y, fr.x * (1.0 - fr.y), (1.0 - fr.x) * (1.0 - fr.y));
    float4 match = saturate(1.0 - abs(dist - t) / (0.04 * t + 0.02));
    float4 wm = w * (match + 1e-3);
    float sum = wm.x + wm.y + wm.z + wm.w;
    a = float2(dot(occ, wm), dot(sun, wm)) / sum;
  } else {
    a = ao.sample(s, uv).xz;
  }
  sp.ssao = pow(saturate(a.x), f.ao.x);
  sp.sun_contact = saturate(a.y);
}

inline void specular_aa(thread SurfaceParams &s) {
  float3 dx = dfdx(s.normal);
  float3 dy = dfdy(s.normal);
  float variance = 0.25 * (dot(dx, dx) + dot(dy, dy));
  float widen = min(2.0 * variance, 0.18);
  float a = s.roughness * s.roughness;
  s.roughness = sqrt(sqrt(saturate(a * a + widen)));
}

// The baked light knows only the geometric surface. Without this factor it does not show the relief
// of a normal map.
inline float bent_light(float3 n, float3 gn) {
  return saturate(0.35 + 0.65 * dot(n, gn));
}

// The fit of the multiple bounces of Jimenez et al. 2016 (GTAO).
inline float3 ao_multi_bounce(float v, float3 albedo) {
  float3 a = 2.0404 * albedo - 0.3324;
  float3 b = -4.7951 * albedo + 0.6417;
  float3 c = 2.7552 * albedo + 0.6903;
  return max(float3(v), ((v * a + b) * v + c) * v);
}

template <typename T>
inline float4 book_light(device const T *data, uint book, uint face, float3 local) {
  uint base = book * BOOK_LIGHT_SAMPLES;
  switch (face) {
  case 0u: {
    float f = clamp((local.y + 0.4) / 0.26666667, 0.0, 3.0);
    uint i = min(uint(f), 2u);
    return mix(float4(data[base + i]), float4(data[base + i + 1]), f - float(i));
  }
  case 4u: return float4(data[base + 4]);
  case 2u: return float4(data[base + 5]);
  case 3u: return float4(data[base + 6]);
  default: return float4(data[base + 7]);
  }
}

template <typename T>
inline float3 probe_light(device const T *data, ProbeGrid g, float3 p, float3 n) {
  if (g.dims.x == 0u) {
    return float3(0.0);
  }
  float spacing = g.origin.w;
  int3 dims = int3(g.dims.xyz);
  float3 c = clamp((p + n * spacing * 0.35 - g.origin.xyz) / spacing, float3(0.0), float3(dims - 1));
  int3 i0 = min(int3(floor(c)), max(dims - 2, int3(0)));
  float3 f = saturate(c - float3(i0));
  float3 n2 = n * n;
  uint3 side = uint3(n.x < 0.0 ? 1u : 0u, n.y < 0.0 ? 3u : 2u, n.z < 0.0 ? 5u : 4u);
  float3 sum = float3(0.0);
  float weight = 0.0;
  for (uint k = 0; k < 8u; k++) {
    int3 o = int3(k & 1u, (k >> 1) & 1u, (k >> 2) & 1u);
    int3 q = min(i0 + o, dims - 1);
    float3 t = select(1.0 - f, f, o != 0);
    float w = t.x * t.y * t.z;
    uint idx = (uint(q.z) * uint(dims.y) + uint(q.y)) * uint(dims.x) + uint(q.x);
    device const T *pr = data + idx * 6u;
    float valid = float(pr[0].w);
    w *= valid * valid + 1e-4;
    float3 light = n2.x * float3(pr[side.x].xyz) + n2.y * float3(pr[side.y].xyz) +
                   n2.z * float3(pr[side.z].xyz);
    sum += light * w;
    weight += w;
  }
  return sum / max(weight, 1e-6);
}

inline float d_ggx(float n_dot_h, float a) {
  float a2 = a * a;
  float d = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
  return a2 / (M_PI_F * d * d);
}

inline float v_smith_ggx(float n_dot_v, float n_dot_l, float a) {
  float a2 = a * a;
  float gv = n_dot_l * sqrt(n_dot_v * n_dot_v * (1.0 - a2) + a2);
  float gl = n_dot_v * sqrt(n_dot_l * n_dot_l * (1.0 - a2) + a2);
  return 0.5 / max(gv + gl, 1e-5);
}

inline float3 f_schlick(float3 f0, float v_dot_h) {
  return f0 + (1.0 - f0) * pow(1.0 - v_dot_h, 5.0);
}

inline float3 direct_light(float3 n, float3 v, float3 l, float3 irradiance,
                           float3 diffuse_color, float3 f0, float a) {
  float n_dot_l = dot(n, l);
  if (n_dot_l <= 0.0) {
    return float3(0.0);
  }
  float3 h = normalize(v + l);
  float n_dot_v = max(dot(n, v), 1e-4);
  float n_dot_h = saturate(dot(n, h));
  float v_dot_h = saturate(dot(v, h));
  float3 specular = f_schlick(f0, v_dot_h) * d_ggx(n_dot_h, a) * v_smith_ggx(n_dot_v, n_dot_l, a);
  return (diffuse_color / M_PI_F + specular) * irradiance * n_dot_l;
}

// The analytic fit of Karis ("Physically Based Shading on Mobile").
inline float2 env_brdf(float roughness, float n_dot_v) {
  const float4 c0 = float4(-1.0, -0.0275, -0.572, 0.022);
  const float4 c1 = float4(1.0, 0.0425, 1.04, -0.04);
  float4 r = roughness * c0 + c1;
  float a004 = min(r.x * r.x, exp2(-9.28 * n_dot_v)) * r.x + r.y;
  return float2(-1.04, 1.04) * a004 + r.zw;
}

constant float2 poisson16[16] = {
    float2(-0.94201624, -0.39906216), float2(0.94558609, -0.76890725),
    float2(-0.09418410, -0.92938870), float2(0.34495938, 0.29387760),
    float2(-0.91588581, 0.45771432),  float2(-0.81544232, -0.87912464),
    float2(-0.38277543, 0.27676845),  float2(0.97484398, 0.75648379),
    float2(0.44323325, -0.97511554),  float2(0.53742981, -0.47373420),
    float2(-0.26496911, -0.41893023), float2(0.79197514, 0.19090188),
    float2(-0.24188840, 0.99706507),  float2(-0.81409955, 0.91437590),
    float2(0.19984126, 0.78641367),   float2(0.14383161, -0.14100790)};

// With baked light, the shadow map still gives the crisp shadows: a texel of the light map (4 to 10
// cm) loses a chair leg or a window bar.
// `needed`: the surface has no other visibility of the sun, so it takes one tap also with the
// shadows off.
inline float sun_visibility(float3 position, float3 normal, constant FrameUniforms &f,
                            depth2d<float> shadow_map, bool fast = false, float outside = 1.0,
                            bool needed = false, bool few = false) {
  float mode = fast ? min(f.shadow.x, 1.0) : f.shadow.x;
  if (needed && f.shadow.y > 0.0) {
    mode = max(mode, 1.0);
  }
  if (mode < 0.5) {
    return outside;
  }
  float4 clip = f.sun_view_proj * float4(position + normal * f.shadow.z, 1.0);
  float3 ndc = clip.xyz / clip.w;
  float2 uv = float2(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
  if (any(uv < 0.0) || any(uv > 1.0) || ndc.z > 1.0) {
    return outside;
  }
  float depth = ndc.z - f.shadow.w;
  constexpr sampler s(coord::normalized, filter::linear, address::clamp_to_edge,
                      compare_func::less_equal);
  if (mode < 1.5) {
    return shadow_map.sample_compare(s, uv, depth);
  }
  float sum = 0.0;
  float radius = 2.5 * f.shadow.y;
  if (few) {
    // The corners reach as far as the disc: with a smaller square, the soft band jumps to 0 or 1
    // along the stair steps of the texels.
    for (int i = 0; i < 4; i++) {
      float2 o = float2((i & 1) ? 0.75 : -0.75, (i & 2) ? 0.75 : -0.75);
      sum += shadow_map.sample_compare(s, uv + o * radius, depth);
    }
    if (sum < 0.01 || sum > 3.99) {
      return sum * 0.25;
    }
  }
  for (int i = 0; i < 16; i++) {
    sum += shadow_map.sample_compare(s, uv + poisson16[i] * radius, depth);
  }
  return few ? sum / 20.0 : sum / 16.0;
}

// Without the filter, the room takes the soft visibility of the bake. The disc is then three times
// as wide, so that a window bar draws no hard line over the book.
inline float held_sun_visibility(float3 position, float3 normal, constant FrameUniforms &f,
                                 depth2d<float> shadow_map) {
  if (f.shadow.y <= 0.0) {
    return 1.0;
  }
  float4 clip = f.sun_view_proj * float4(position + normal * f.shadow.z, 1.0);
  float3 ndc = clip.xyz / clip.w;
  float2 uv = float2(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
  if (any(uv < 0.0) || any(uv > 1.0) || ndc.z > 1.0) {
    return 1.0;
  }
  constexpr sampler s(coord::normalized, filter::linear, address::clamp_to_edge,
                      compare_func::less_equal);
  float depth = ndc.z - f.shadow.w;
  float radius = 2.5 * f.shadow.y * (f.shadow.x < 0.5 ? 3.0 : 1.0);
  float sum = 0.0;
  for (int i = 0; i < 4; i++) {
    float2 o = float2((i & 1) ? 0.75 : -0.75, (i & 2) ? 0.75 : -0.75);
    sum += shadow_map.sample_compare(s, uv + o * radius, depth);
  }
  if (sum < 0.01 || sum > 3.99) {
    return sum * 0.25;
  }
  for (int i = 0; i < 16; i++) {
    sum += shadow_map.sample_compare(s, uv + poisson16[i] * radius, depth);
  }
  return sum / 20.0;
}

inline float luminance(float3 c) { return dot(c, float3(0.2126, 0.7152, 0.0722)); }

inline float3 shade_one(SurfaceParams s, constant FrameUniforms &f, constant Lamp *lamps,
                        depth2d<float> shadow_map, texturecube<float> prefiltered,
                        texturecube<float> irradiance) {
  float3 n = s.normal;
  float3 v = normalize(f.camera_position.xyz - s.position);
  float roughness = clamp(s.roughness, 0.045, 1.0);
  float a = roughness * roughness;
  float3 diffuse_color = s.albedo * (1.0 - s.metalness);
  float3 f0 = mix(float3(0.04), s.albedo, s.metalness);
  float3 color = s.emissive;

  if (f.sun_direction.w > 0.5) {
    float3 l = f.sun_direction.xyz;
    if (dot(n, l) > 0.0) {
      float visible = (s.baked || s.sun_known)
                          ? s.sun_visibility
                          : sun_visibility(s.position, n, f, shadow_map, s.fast_shadow);
      visible *= s.sun_contact;
      if (visible > 0.0) {
        color += direct_light(n, v, l, f.sun_color.rgb * visible, diffuse_color, f0, a);
      }
    }
  }

  int lamp_count = int(f.env.z);
  bool lamp_specular_only = s.baked && s.baked_lamps;
  // The glass of a window (`reflection` above 1) takes no highlight: a point light on smooth glass
  // gives a large bright ellipse, not the shape of the lamp.
  if (!(lamp_specular_only && roughness > 0.8) && s.reflection <= 1.0) {
    float3 lamp_diffuse = lamp_specular_only ? float3(0.0) : diffuse_color;
    // The lamps of a frame cast no shadows, so the baked irradiance limits their highlights: a lamp
    // behind a wall puts none on the floor in front of it.
    float3 lamp_light = float3(0.0);
    float unshadowed = 0.0;
    for (int i = 0; i < lamp_count; i++) {
      Lamp lamp = lamps[i];
      float3 d = lamp.position_range.xyz - s.position;
      float dist2 = max(dot(d, d), 1e-4);
      float3 l = d * rsqrt(dist2);
      float range = lamp.position_range.w;
      float ratio = dist2 / (range * range);
      float window = saturate(1.0 - ratio * ratio);
      float falloff = window * window / dist2;
      if (lamp.color.w > 0.5) {
        falloff *= smoothstep(lamp.direction.w, lamp.params.x, dot(-l, lamp.direction.xyz));
      }
      if (falloff > 0.0) {
        lamp_light += direct_light(n, v, l, lamp.color.rgb * falloff, lamp_diffuse, f0, a);
        unshadowed += luminance(lamp.color.rgb) * falloff * saturate(dot(n, l));
      }
    }
    if (lamp_specular_only) {
      lamp_light *= saturate(luminance(s.baked_light) * M_PI_F / max(unshadowed, 1e-6));
    }
    color += lamp_light;
  }

  float n_dot_v = max(dot(n, v), 1e-4);
  float2 ab = env_brdf(roughness, n_dot_v);
  float3 specular_color = f0 * ab.x + ab.y;
  float3 diffuse_light;
  float3 specular_light;
  if (f.ambient.w > 0.5) {
    constexpr sampler cube(filter::linear, mip_filter::linear);
    diffuse_light = irradiance.sample(cube, n).rgb * f.env.x;
    if (s.local) {
      specular_light = s.local_specular * f.env.x;
    } else {
      float3 r = reflect(-v, n);
      specular_light = prefiltered.sample(cube, r, level(roughness * f.env.y)).rgb * f.env.x;
    }
  } else {
    diffuse_light = f.ambient.rgb;
    specular_light = f.ambient.rgb;
  }
  if (s.baked) {
    // The probe reflects one point of the room: where the bake is darker (under a shelf, in a
    // corner), the reflections darken as much.
    float probe = s.local ? s.local_irradiance * f.env.x : luminance(diffuse_light);
    float ratio = luminance(s.baked_light) / max(probe, 1e-4);
    specular_light *= saturate(ratio);
    diffuse_light = s.baked_light;
  } else if (s.has_light_map) {
    diffuse_light = s.light_map;
  }
  float3 ssao_diffuse = float3(1.0);
  float ssao_specular = 1.0;
  if (s.ssao < 1.0) {
    ssao_diffuse = ao_multi_bounce(s.ssao, diffuse_color);
    ssao_specular = s.ssao;
  }
  color += (diffuse_light * diffuse_color * ssao_diffuse +
            specular_light * specular_color * ssao_specular * s.reflection) *
           s.occlusion;
  return color;
}

inline float3 shade(SurfaceParams s, constant FrameUniforms &f, constant Lamp *lamps,
                    depth2d<float> shadow_map, texturecube<float> prefiltered,
                    texturecube<float> irradiance) {
  float3 c = shade_one(s, f, lamps, shadow_map, prefiltered, irradiance);
  if (s.baked && f.gi.y < 0.999) {
    SurfaceParams old = s;
    old.baked = false;
    old.fast_shadow = true;
    old.sun_known = true;
    c = mix(shade_one(old, f, lamps, shadow_map, prefiltered, irradiance), c, f.gi.y);
  }
  return c;
}

inline float4 probe_reflection(thread const SurfaceParams &s, float3 r, ReflProbe pr, uint slice,
                               float mips, texturecube_array<float> cubes) {
  float3 inv = 1.0 / select(r, float3(1e-6), abs(r) < 1e-6);
  float3 t = (select(pr.lo.xyz, pr.hi.xyz, r > 0.0) - s.position) * inv;
  float hit = max(min(t.x, min(t.y, t.z)), 0.0);
  float3 d = s.position + r * hit - pr.capture.xyz;
  float roughness = clamp(s.roughness, 0.045, 1.0);
  float3 dir = normalize(mix(d, r * max(length(d), 1e-3), roughness * roughness));
  constexpr sampler cube(filter::linear, mip_filter::linear);
  return float4(cubes.sample(cube, dir, slice, level(roughness * mips)).rgb,
                luminance(cubes.sample(cube, s.normal, slice, level(mips)).rgb));
}

constant float PROBE_BLEND = 1.5;
inline bool local_reflection(thread SurfaceParams &s, float3 v, constant FrameUniforms &f,
                             constant ReflProbe *probes, texture3d<ushort> grid,
                             texturecube_array<float> cubes) {
  if (f.refl.w <= 0.0) {
    return false;
  }
  float3 c = (s.position + s.normal * 0.2 - f.refl.xyz) / f.refl.w;
  int3 dims = int3(f.refl_dims.yzw);
  int3 ci = int3(floor(c));
  if (any(ci < 0) || any(ci >= dims)) {
    return false;
  }
  uint id = grid.read(uint3(ci)).r;
  if (id == 0u) {
    return false;
  }
  ReflProbe pr = probes[id - 1u];
  if (pr.capture.w < 0.5) {
    return false;
  }
  float3 r = reflect(-v, s.normal);
  float4 l = probe_reflection(s, r, pr, id - 1u, f.refl_dims.x, cubes);
  float3 size = pr.hi.xyz - pr.lo.xyz;
  float along = size.x >= size.z ? s.position.x : s.position.z;
  float before = 1.0 - smoothstep(-PROBE_BLEND, PROBE_BLEND, along - pr.lo.w);
  float after = smoothstep(-PROBE_BLEND, PROBE_BLEND, along - pr.hi.w);
  float other = max(before, after);
  if (other > 0.0) {
    uint next = before > after ? id - 2u : id;
    if (probes[next].capture.w > 0.5) {
      l = mix(l, probe_reflection(s, r, probes[next], next, f.refl_dims.x, cubes), other);
    }
  }
  s.local_specular = l.rgb;
  s.local_irradiance = l.a;
  s.local = true;
  return true;
}

inline float3 cube_direction(int face, float2 uv) {
  float sc = uv.x * 2.0 - 1.0;
  float tc = uv.y * 2.0 - 1.0;
  switch (face) {
  case 0: return normalize(float3(1.0, -tc, -sc));
  case 1: return normalize(float3(-1.0, -tc, sc));
  case 2: return normalize(float3(sc, 1.0, tc));
  case 3: return normalize(float3(sc, -1.0, -tc));
  case 4: return normalize(float3(sc, -tc, 1.0));
  default: return normalize(float3(-sc, -tc, -1.0));
  }
}
