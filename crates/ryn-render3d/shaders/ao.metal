#include "common.h"

struct AoUniforms {
  float4 proj;
  float4 area;
  float4 params;
  float4 fade;
  float4 sun;
};

#define AO_FAR 1.0e4

fragment float ao_depth_fragment(float4 pos [[position]], constant FrameUniforms &f [[buffer(FRAG_FRAME)]]) {
  return f.ao.w / (pos.z + f.ao.z);
}

inline float3 ao_view(float2 p, float t, constant AoUniforms &u) {
  float2 ndc = float2(p.x * u.area.z * 2.0 - 1.0, 1.0 - p.y * u.area.w * 2.0);
  return float3(ndc.x * u.proj.x * t, (ndc.y + u.fade.z) * u.proj.y * t, -t);
}

inline float3 ao_point(texture2d<float> depth, int2 p, constant AoUniforms &u) {
  int2 q = clamp(p, int2(0), int2(u.area.xy) - 1);
  return ao_view(float2(q) + 0.5, depth.read(uint2(q)).r, u);
}

// Fixed on the screen, so that a still camera shows a still picture. The blur averages one whole 4
// × 4 pattern.
constant float bayer4[16] = {0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0,
                             3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0};

inline float fast_acos(float x) {
  float ax = abs(x);
  float r = (-0.156583 * ax + M_PI_2_F) * sqrt(max(1.0 - ax, 0.0));
  return x >= 0.0 ? r : M_PI_F - r;
}

#define AO_SLICES 2
#define AO_STEPS 4

struct AoOut {
  float4 value [[color(0)]]; // x: the visibility, y: the distance, z: the visibility of the sun
};

inline float2 ao_pixel(float3 q, constant AoUniforms &u) {
  float t = -q.z;
  float2 ndc = float2(q.x / (u.proj.x * t), q.y / (u.proj.y * t) - u.fade.z);
  return float2((ndc.x + 1.0) * 0.5 * u.area.x, (1.0 - ndc.y) * 0.5 * u.area.y);
}

#define SUN_STEPS 12
#define SUN_REACH 1.2
#define SUN_THICKNESS 0.12

inline float sun_contact(float3 p, float3 n, float t, uint k, texture2d<float> depth,
                         constant AoUniforms &u) {
  float3 l = u.sun.xyz;
  if (u.sun.w < 0.5 || dot(n, l) <= 0.0) {
    return 1.0;
  }
  float jitter = fract(bayer4[(k * 11u + 3u) & 15u] / 16.0 + 0.03125);
  float3 start = p + n * (0.004 + 0.002 * t);
  float shadow = 0.0;
  for (int i = 0; i < SUN_STEPS; i++) {
    float f = (float(i) + jitter) / float(SUN_STEPS);
    float d = SUN_REACH * f * f + 0.01;
    float3 q = start + l * d;
    if (q.z > -0.05) {
      break;
    }
    float2 px = ao_pixel(q, u);
    if (any(px < 0.0) || any(px >= u.area.xy)) {
      break;
    }
    float ts = depth.read(uint2(px)).r;
    float behind = -q.z - ts;
    if (behind > 0.01 && behind < SUN_THICKNESS + 0.02 * d) {
      shadow = max(shadow, 1.0 - f * 0.5);
    }
  }
  return 1.0 - shadow;
}

fragment AoOut ao_fragment(FullscreenOut in [[stage_in]], texture2d<float> depth [[texture(TEX_SOURCE)]],
                           constant AoUniforms &u [[buffer(FRAG_POST)]]) {
  int2 pix = int2(in.position.xy);
  float t = depth.read(uint2(pix)).r;
  AoOut out;
  if (t >= AO_FAR * 0.5) {
    out.value = float4(1.0, AO_FAR, 1.0, 0.0);
    return out;
  }
  float3 p = ao_view(float2(pix) + 0.5, t, u);
  float3 l = ao_point(depth, pix - int2(1, 0), u), r = ao_point(depth, pix + int2(1, 0), u);
  float3 tp = ao_point(depth, pix - int2(0, 1), u), bt = ao_point(depth, pix + int2(0, 1), u);
  float3 dx = abs(r.z - p.z) < abs(p.z - l.z) ? r - p : p - l;
  float3 dy = abs(bt.z - p.z) < abs(p.z - tp.z) ? bt - p : p - tp;
  float3 n = normalize(cross(dy, dx));
  float3 v = normalize(-p);
  if (dot(n, v) < 0.0) {
    n = -n;
  }

  uint k = uint(pix.x & 3) + uint(pix.y & 3) * 4u;
  float far = smoothstep(u.fade.x, u.fade.y, t);
  float sun = mix(sun_contact(p, n, t, k, depth, u), 1.0, far);
  float radius = u.params.x;
  float radius_px = min(radius * u.params.z / t, u.params.y);
  if (radius_px < 1.0 || t >= u.fade.y) {
    out.value = float4(1.0, t, sun, 0.0);
    return out;
  }
  float noise_dir = bayer4[k] / 16.0;
  float noise_step = fract(bayer4[(k * 7u + 5u) & 15u] / 16.0 + 0.03125);
  float step_px = radius_px / float(AO_STEPS);
  float falloff_from = radius * (1.0 - u.params.w);
  float falloff_mul = -1.0 / max(radius * u.params.w, 1e-4);

  float visibility = 0.0;
  for (int s = 0; s < AO_SLICES; s++) {
    float phi = (float(s) + noise_dir) * M_PI_F / float(AO_SLICES);
    float2 dir = float2(cos(phi), sin(phi));
    float3 dir3 = float3(dir.x, -dir.y, 0.0);
    float3 ortho = dir3 - dot(dir3, v) * v;
    float3 axis = normalize(cross(dir3, v));
    float3 pn = n - axis * dot(n, axis);
    float pn_len = length(pn);
    if (pn_len < 1e-4) {
      visibility += 1.0;
      continue;
    }
    float cos_n = clamp(dot(pn, v) / pn_len, -1.0, 1.0);
    float ang_n = (dot(ortho, pn) < 0.0 ? -1.0 : 1.0) * fast_acos(cos_n);
    float low0 = cos(ang_n + M_PI_2_F);
    float low1 = cos(ang_n - M_PI_2_F);
    float h0 = low0, h1 = low1;
    for (int j = 0; j < AO_STEPS; j++) {
      float o = (float(j) + noise_step) * step_px + 1.0;
      float2 off = dir * o;
      float3 s0 = ao_point(depth, int2(float2(pix) + 0.5 + off), u) - p;
      float3 s1 = ao_point(depth, int2(float2(pix) + 0.5 - off), u) - p;
      float l0 = length(s0), l1 = length(s1);
      float c0 = dot(s0, v) / max(l0, 1e-5);
      float c1 = dot(s1, v) / max(l1, 1e-5);
      float w0 = saturate((l0 - falloff_from) * falloff_mul + 1.0);
      float w1 = saturate((l1 - falloff_from) * falloff_mul + 1.0);
      h0 = max(h0, mix(low0, c0, w0));
      h1 = max(h1, mix(low1, c1, w1));
    }
    // h0 lies on the side of +dir; the angles count from the view vector toward +dir.
    float a1 = fast_acos(h0);
    float a0 = -fast_acos(h1);
    a0 = ang_n + max(a0 - ang_n, -M_PI_2_F);
    a1 = ang_n + min(a1 - ang_n, M_PI_2_F);
    float sin_n = sin(ang_n);
    float arc0 = (cos_n + 2.0 * a0 * sin_n - cos(2.0 * a0 - ang_n)) * 0.25;
    float arc1 = (cos_n + 2.0 * a1 * sin_n - cos(2.0 * a1 - ang_n)) * 0.25;
    visibility += pn_len * (arc0 + arc1);
  }
  out.value = float4(mix(saturate(visibility / float(AO_SLICES)), 1.0, far), t, sun, 0.0);
  return out;
}

fragment AoOut ao_blur_fragment(FullscreenOut in [[stage_in]], texture2d<float> raw [[texture(TEX_SOURCE)]],
                                constant AoUniforms &u [[buffer(FRAG_POST)]]) {
  int2 pix = int2(in.position.xy);
  int2 hi = int2(u.area.xy) - 1;
  float4 c = raw.read(uint2(pix));
  float2 sum = float2(0.0);
  float weight = 0.0;
  for (int y = -2; y < 2; y++) {
    for (int x = -2; x < 2; x++) {
      float4 s = raw.read(uint2(clamp(pix + int2(x, y), int2(0), hi)));
      float w = saturate(1.0 - abs(s.y - c.y) / (0.04 * c.y + 0.01));
      sum += s.xz * w;
      weight += w;
    }
  }
  AoOut out;
  float2 m = weight > 0.0 ? sum / weight : c.xz;
  out.value = float4(m.x, c.y, m.y, 0.0);
  return out;
}
