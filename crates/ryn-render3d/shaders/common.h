// The shared types and the lighting of the 3D library renderer (docs/engine/render3d.md).
// Each struct has the layout of the Rust struct of the same name, with or without `Gpu`,
// in src/gpu.rs or src/scene.rs.

#pragma once
#include <metal_stdlib>
using namespace metal;

// Vertex buffer indices.
#define VERTICES 0
#define INSTANCES 1
#define FRAME 2
#define BOOK_DRAW 3
#define MARKERS 4
#define CONTACTS 5
#define BOOK_MESH 6
#define BOOK_LIST 7
// Fragment buffer indices.
#define FRAG_FRAME 0
#define FRAG_MATERIAL 1
#define FRAG_LAMPS 2
#define FRAG_POST 3
#define FRAG_BOOKS 4
#define FRAG_BOOK_DRAW 5
#define FRAG_BOOK_LIGHT 6
#define FRAG_PROBES 7
#define FRAG_REFL 8
// Texture indices.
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
// The baked light samples of one book (docs/engine/render3d.md, "Baked light").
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

// The grid of the irradiance probes: the first probe and the spacing (w), and the
// number of probes along each axis.
struct ProbeGrid {
  float4 origin;
  uint4 dims;
};

struct FrameUniforms {
  float4x4 view_proj;
  float4x4 sun_view_proj;
  float4 camera_position;
  float4 sun_direction; // w: 1 if there is a sun
  float4 sun_color;
  float4 ambient;       // w: 1 if the cube maps give the indirect light
  float4 shadow;        // x: filter, y: texel size, z: normal offset, w: depth bias
  float4 env;           // x: intensity, y: last prefiltered mip, z: lamp count, w: exposure (0: none)
  float4 gi;            // x: 1 if the light is baked, y: the weight of the baked light (fade), z: 1 with the fine detail
  ProbeGrid probes;
  // The screen-space occlusion: x: strength (a power; 0: off), y: occlusion pixels per render pixel,
  // z, w: a and b of the depth (distance = b / (depth + a)).
  float4 ao;
  float4 ao_area; // xy: the size of the occlusion area in pixels
  float4 refl;      // xyz: the origin of the grid of the reflection probes, w: its cell (0: off)
  float4 refl_dims; // x: the last mip of the reflection probes, yzw: the cells of the grid
};

// A reflection probe (docs/engine/render3d.md, "Reflection probes").
struct ReflProbe {
  float4 capture; // w: 1 when its cube map is drawn
  float4 lo;      // w: the border with the probe before it, along the room (or far away)
  float4 hi;      // w: the border with the probe after it
};

struct MaterialUniforms {
  float4 base_color;
  float4 emissive;   // w: the large-scale variation
  float4 params; // roughness, metalness, normal scale, light-map intensity
  uint4 maps;    // has normal map, has light map, double sided, lighting (0 old, 1 baked map, 2 probes)
  uint4 kinds;   // has ORM map, view panorama, planks, decal
  float4 extra;  // bevel radius, alpha cutoff, panorama turn, plank tone spread
  float4 planks; // width, shortest, longest, texture size; of a window view: x the pull
};

struct Lamp {
  float4 position_range;
  float4 color;     // w: 0 point, 1 spot
  float4 direction; // w: cosine of the outer angle
  float4 params;    // x: cosine of the inner angle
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
  uint cover; // 1: the front (+x) shows the cover texture
  uint moved; // 1: a moved book: the probes light it
  uint mesh;  // 1: the modelled mesh of the book (docs/engine/render3d.md, "The book mesh"); 0: the box
  uint list;  // 1: the instance is the place of the book in the list of the visible books (BOOK_LIST)
  float hand; // a moved book: 0 on the shelf to 1 in the hand (docs/engine/render3d.md, "Moved books")
  packed_float3 light_shift; // a moved book: the shift of the point where its light is sampled
  float open; // a moved book: the angle of its front board, opened about the joint (radians)
  uint page;  // a moved book: what the leaves show from TEX_PAGE (PAGE_TITLE, PAGE_SPREAD, PAGE_LEFT)
  float share; // a moved book with the pages of the reader: the share of the page block read
  // A moved book that lies on a surface with a light map: the light-map coordinates of a
  // point are (dot(under_u.xyz, (x, z, 1)), dot(under_v.xyz, (x, z, 1))); under_u.w: the
  // height of the surface; under_v.w: the share of its light (0: the probes).
  packed_float4 under_u;
  packed_float4 under_v;
};

// One vertex of the template of the book mesh (src/book_mesh.rs): the position in mm is
// anchor × size + (dot(x, s), dot(y, s), dot(z, s)) for the shape s of the book (boards,
// overhang, round, corner).
struct BookMeshVertex {
  packed_float3 anchor;
  uint face; // the face of the box (0 to 5) + the part × 8
  float4 x;
  float4 y;
  float4 z;
};

struct BookUniforms {
  float4 accent; // rgb: the accent colour of the slips (linear)
  float4 spine;  // x: where the spine images begin to fade into the far colour, y: where they end (m)
};

struct PostUniforms {
  float4 params; // x: exposure, y: curve (0 neutral, 1 ACES, 2 AgX), zw: render area
  float4 grade;  // x: contrast, y: saturation, z: vignette, w: grain
  float4 white;  // rgb: white balance, w: aspect ratio
  float4 lens;   // x: bloom, y: chromatic aberration, z: distortion, w: zoom of the distortion
  float4 bloom;  // xy: the area of the source (0 to 1), zw: the size of a source texel (uv)
  float4 tone;   // x: the saturation of the darkest tones, y: the softness of the lens (pixels),
                 // z: 1 for a bilinear upscale (a render scale below 0.5)
};

struct FilterUniforms {
  float4 params; // x: face, y: roughness, z: source face size, w: source mip count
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
  // Multiplies the indirect light: baked occlusion.
  float3 occlusion;
  // Replaces the diffuse light of the environment if `has_light_map`.
  float3 light_map;
  bool has_light_map;
  // The baked light (docs/engine/render3d.md, "Baked light"): the diffuse light of everything
  // but the sun (as irradiance / π), the visibility of the sun, and whether the baked
  // light holds the diffuse light of the lamps.
  bool baked;
  float3 baked_light;
  float sun_visibility;
  bool baked_lamps;
  // The shadow map with one filtered tap: the light without the bake while the baked light
  // fades in, so that the fade costs little.
  bool fast_shadow;
  // `sun_visibility` holds the visibility of the sun also without `baked`: the light
  // without the bake while the baked light fades in keeps the baked shadows.
  bool sun_known;
  // The screen-space occlusion of the indirect light (1: none), and the screen-space
  // shadow of the sun (1: none).
  float ssao;
  float sun_contact;
  // A factor of the reflection of the environment: 2 for the two panes of a window.
  float reflection;
  // The reflection of the probe of the room (docs/engine/render3d.md, "Reflection probes"), and
  // the luminance of the light of that probe from the side of the normal.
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

// The screen-space occlusion at the fragment `pos` ([[position]]): the blurred occlusion of
// the half-resolution pass, upsampled with the weights of the four nearest texels by their
// distance, so that the occlusion of a far wall does not bleed onto the edge of a near
// book (docs/engine/render3d.md, "Screen-space occlusion").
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
    // The fine detail: the four nearest texels, each by its bilinear weight times the match
    // of its distance with the distance of the fragment, so that the occlusion of a near
    // object does not leave a bright rim on the dark corner behind it (and the other way
    // round). One bilinear sample (without the fine detail) leaves a bright rim of 1 to 2
    // occlusion texels there.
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
  // The strength is a power: above 1 it deepens the occlusion.
  sp.ssao = pow(saturate(a.x), f.ao.x);
  sp.sun_contact = saturate(a.y);
}

// Specular anti-aliasing (the normal variance of Kaplanyan et al., "Stable Specular
// Highlights", 2016): where the normal changes within a pixel (a bevel, the weave, a rounded
// spine far away), the roughness grows by that change, so that a highlight does not break
// into bright speckles that come and go.
inline void specular_aa(thread SurfaceParams &s) {
  float3 dx = dfdx(s.normal);
  float3 dy = dfdy(s.normal);
  float variance = 0.25 * (dot(dx, dx) + dot(dy, dy));
  float widen = min(2.0 * variance, 0.18);
  float a = s.roughness * s.roughness;
  s.roughness = sqrt(sqrt(saturate(a * a + widen)));
}

// The baked light of a point is the irradiance on its geometric surface: it does not see
// the fine relief of a normal map, a rounded edge, or the round back of a book. Most of the
// light of a room comes from in front of a surface, so a normal turned away from the
// geometric normal `gn` receives less: about 0.8 of it at 37°. The relief then shows in
// the diffuse light too, not only in the highlights.
inline float bent_light(float3 n, float3 gn) {
  return saturate(0.35 + 0.65 * dot(n, gn));
}

// The occlusion of the light that bounces between the surfaces of a crevice: brighter
// surfaces lose less light (Jimenez et al. 2016, the fit of the multiple bounces).
inline float3 ao_multi_bounce(float v, float3 albedo) {
  float3 a = 2.0404 * albedo - 0.3324;
  float3 b = -4.7951 * albedo + 0.6417;
  float3 c = 2.7552 * albedo + 0.6903;
  return max(float3(v), ((v * a + b) * v + c) * v);
}

// The baked light of a book face at `local` (the position in the box, -0.5 to 0.5). The
// samples: 0 to 3 on the spine (+z) from the tail to the head, 4 the head (+y), 5 the
// front cover (+x), 6 the back cover (-x), 7 the fore-edge (-z) and the tail.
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

// The light of the probes at `p` for the normal `n` (irradiance / π): the six directions
// of each of the eight probes around the point, weighted by their validity, so that the
// probes inside solids do not darken the light.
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

// The light that one light of `irradiance` from direction `l` reflects toward `v`.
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

// The split-sum factors of the specular environment light, by the analytic fit of
// Karis ("Physically Based Shading on Mobile").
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

// 1 where the sun reaches the point, 0 in full shadow. With the baked light, a surface that
// faces the sun (a light-mapped surface, or a book in its place) takes the visibility from
// the shadow map where the map covers the point and the shadows are on, so that the
// shadows of chair legs, of window bars on the floor, and of a shelf on the spines below it
// are crisp. Elsewhere, and with `ShadowQuality::Off`, the baked visibility stays. The bake
// alone has the texels of the light map (4 to 10 cm) and a few samples for a book: a chair
// leg, a lamp post, or the gap under a table casts no shadow in it, the edge of a sun patch
// is a blur of its texels, and the shadow of a shelf on the spines below it is a blotch.
// Against shadow acne, the sample point moves along the normal (`f.shadow.z`), the shadow
// pass has a slope-scaled depth bias, and the comparison has a small constant bias
// (`f.shadow.w`). `outside`: the value where the
// shadow map does not cover the point, or the shadows are off. `needed`: the surface has no
// other visibility of the sun (a mesh of the probes, a moved book): with the shadows off, it
// takes the one filtered tap, so that it does not stand in the full sun inside a bay.
// `few`: 4 filtered taps for `ShadowQuality::Soft`, and 16 more only at the edge of a
// shadow (the surfaces with a baked light, which are most of the picture).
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
    // Four taps on the corners of a square, each a 2 × 2 comparison: 16 texels. Only where
    // they disagree (the edge of a shadow) the 16 taps of the disc follow, so that the edge
    // is soft and the cost stays small. The corners reach as far as the disc: with a
    // smaller square, the disc began inside its own edge, and the soft band jumped to 0 or
    // 1 along the stair steps of the texels.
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

// The visibility of the sun on a book in the hand (docs/engine/render3d.md, "Moved books"): the
// soft filter at every quality of the shadows, as the light of the room. Without
// the filter, the room takes the soft visibility of the bake: the disc is three times as
// wide, so that a window bar does not draw a hard dark line over the book. 1 where the map
// does not cover the point.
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
  // As the meshes with `few`: four taps on the corners of a square, and the 16 of the disc
  // only at the edge of a shadow. The book in the hand covers a large part of the view:
  // 16 taps everywhere cost about 0.4 ms of a frame at 5K.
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

// The colour of a surface lit by the sun, the lamps, and the environment. With baked
// light, the sun's visibility and the diffuse light come from the bake, and the lamps add
// only their specular light if the bake holds their diffuse light.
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
  // The bake holds the diffuse light of the lamps: only their highlights remain, and a
  // rough surface has none worth the cost.
  bool lamp_specular_only = s.baked && s.baked_lamps;
  // The glass of a window (`reflection` above 1) takes no highlight of a lamp: the
  // highlight of a point light on smooth glass is a large bright ellipse, not the shape of
  // the lamp.
  if (!(lamp_specular_only && roughness > 0.8) && s.reflection <= 1.0) {
    float3 lamp_diffuse = lamp_specular_only ? float3(0.0) : diffuse_color;
    // The lamps of a frame cast no shadows. With the baked light, the bake knows how much
    // of their light reaches the point: the highlights of all lamps together are at most
    // the baked irradiance over the irradiance of the lamps without shadows, so that a
    // lamp behind a wall puts no highlight on the floor in front of it.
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
    // The probe's reflections are of one point of the room: where the bake is darker
    // than the probe (under a shelf, in a corner), the reflections darken as much.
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

// `shade_one`, and while the baked light fades in (`f.gi.y` below 1), mixed with the
// light without the bake, so that the change does not pop. The scene and book fragments
// call it. Without the baked light, the direct light of the sun and the lamps is Lambert
// diffuse plus GGX specular (`direct_light`), and a lamp falls off with the inverse square
// of the distance, times a window that reaches 0 at its range.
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

// The reflection of one probe: rgb the reflected light, a the mean light around the normal.
// The reflected ray ends on the box of the room, and the cube map of the probe is sampled
// toward that end (the parallax correction). A rough surface reflects a wide cone: its
// direction moves toward the plain reflected ray.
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

// The reflection of the probes of the room at `p` (docs/engine/render3d.md, "Reflection
// probes"): the grid gives the probe of the point a little in front of the surface. Within
// `PROBE_BLEND` of the border of two parts of one room, the two probes blend: else the floor
// changed its tone at a hard line. False if no drawn probe covers the point.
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

// The direction of the texel at `uv` (v = 0 at the top row) of a face of a cube map, in
// Metal's face order: +x, -x, +y, -y, +z, -z.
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
