// The full-screen passes: the tone map of the HDR render into the BGRA8 output
// (docs/engine/render3d.md, "Tone map").

#include "common.h"

// One triangle that covers the target. `uv` is (0, 0) at the top left.
vertex FullscreenOut fullscreen_vertex(uint vid [[vertex_id]]) {
  float2 p = float2(float((vid << 1) & 2), float(vid & 2));
  FullscreenOut out;
  out.position = float4(p * 2.0 - 1.0, 0.0, 1.0);
  out.uv = float2(p.x, 1.0 - p.y);
  return out;
}

// The Khronos PBR Neutral tone map, with a toe that keeps the hue: the offset of the darkest
// channel comes off the brightest channel, and the same share off the others.
inline float3 neutral(float3 c) {
  const float start = 0.8 - 0.04;
  const float desaturation = 0.15;
  float x = min(c.r, min(c.g, c.b));
  float offset = x < 0.08 ? x - 6.25 * x * x : 0.04;
  float peak = max(c.r, max(c.g, c.b));
  c *= peak > 0.0 ? 1.0 - offset / peak : 1.0;
  peak = max(c.r, max(c.g, c.b));
  if (peak < start) {
    return c;
  }
  const float d = 1.0 - start;
  float new_peak = 1.0 - d * d / (peak + d - start);
  c *= new_peak / peak;
  float g = 1.0 - 1.0 / (desaturation * (peak - new_peak) + 1.0);
  return mix(c, float3(new_peak), g);
}

// The ACES filmic fit of Narkowicz.
inline float3 aces(float3 x) {
  x = max(x, 0.0);
  return saturate((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14));
}

// AgX (docs/engine/render3d.md, "Tone map"); the same as `tone_map::agx` on the CPU.
inline float3 agx(float3 color) {
  const float3x3 srgb_to_2020 = float3x3(float3(0.6274, 0.0691, 0.0164), float3(0.3293, 0.9195, 0.0880),
                                         float3(0.0433, 0.0113, 0.8956));
  const float3x3 rec2020_to_srgb = float3x3(float3(1.6605, -0.1246, -0.0182), float3(-0.5876, 1.1329, -0.1006),
                                            float3(-0.0728, -0.0083, 1.1187));
  const float3x3 inset = float3x3(float3(0.856627153315983, 0.137318972929847, 0.11189821299995),
                                  float3(0.0951212405381588, 0.761241990602591, 0.0767994186031903),
                                  float3(0.0482516061458583, 0.101439036467562, 0.811302368396859));
  const float3x3 outset = float3x3(float3(1.1271005818144368, -0.1413297634984383, -0.14132976349843826),
                                   float3(-0.11060664309660323, 1.157823702216272, -0.11060664309660294),
                                   float3(-0.016493938717834573, -0.016493938717834257, 1.2519364065950405));
  const float min_ev = -12.47393, max_ev = 4.026069;
  float3 c = inset * (srgb_to_2020 * color);
  c = clamp((log2(max(c, 1e-10)) - min_ev) / (max_ev - min_ev), 0.0, 1.0);
  float3 x2 = c * c;
  float3 x4 = x2 * x2;
  c = 15.5 * x4 * x2 - 40.14 * x4 * c + 31.96 * x4 - 6.868 * x2 * c + 0.4298 * x2 + 0.1191 * c - 0.00232;
  c = pow(max(outset * c, 0.0), 2.2);
  return saturate(rec2020_to_srgb * c);
}

inline float grain_hash(float2 p) {
  float3 p3 = fract(float3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

// The exposure, the white balance, the vignette, the curve, the contrast and the colour of
// the grade, and the grain. `uv` is the place in the picture, `pixel` the output pixel.
inline float3 develop(float3 hdr, float2 uv, float2 pixel, constant PostUniforms &p) {
  float3 c = hdr * p.params.x * p.white.rgb;
  if (p.grade.z > 0.0) {
    float2 q = uv - 0.5;
    q.x *= p.white.w;
    c *= mix(1.0, smoothstep(1.25, 0.25, length(q)), p.grade.z);
  }
  c = p.params.y < 0.5 ? neutral(c) : (p.params.y < 1.5 ? aces(c) : agx(c));
  float l = dot(c, float3(0.2126, 0.7152, 0.0722));
  // The shadows of a photograph are less saturated than its middle tones.
  float sat = p.grade.y * mix(p.tone.x, 1.0, smoothstep(0.0, 0.12, l));
  c = max(l + (c - l) * sat, 0.0);
  c = pow(c, float3(p.grade.x));
  if (p.grade.w > 0.0) {
    float n = grain_hash(pixel) + grain_hash(pixel + 17.17) - 1.0;
    c += c * n * p.grade.w;
  }
  return c;
}

inline float3 srgb_encode(float3 c) {
  c = saturate(c);
  return select(1.055 * pow(c, 1.0 / 2.4) - 0.055, c * 12.92, c <= 0.0031308);
}

// The Mitchell-Netravali cubic (B = C = 1/3) at a distance x from a texel: sharp, with
// little ringing. A Catmull-Rom cubic rang at edges: a dark side 18 % darker and a bright
// side 3 % brighter along an edge, the halo of a sharpened picture.
inline float2 mitchell(float2 x) {
  x = abs(x);
  float2 x2 = x * x;
  float2 x3 = x2 * x;
  float2 near = (7.0 * x3 - 12.0 * x2 + 16.0 / 3.0) / 6.0;
  float2 far = (-7.0 / 3.0 * x3 + 12.0 * x2 - 20.0 * x + 32.0 / 3.0) / 6.0;
  return select(select(float2(0.0), far, x < 2.0), near, x < 1.0);
}

// A Mitchell-Netravali (bicubic) sample of the render area of `t`: five bilinear samples.
// `area` is the part of the texture that the render scale drew (0 to 1); the samples stay
// in it. The 3 × 3 bilinear samples of the cubic would be exact; the four corners weigh at
// most 0.06 × 0.06 each, so the five others, scaled to their sum, give the same picture
// at little more than half the cost. The weights are the polynomials of `mitchell` at the
// four texels, in Horner form.
inline float3 sample_area(texture2d<float> t, float2 uv, float2 area, bool bilinear) {
  constexpr sampler s(filter::linear, address::clamp_to_edge);
  float2 size = float2(t.get_width(), t.get_height());
  float2 inv = 1.0 / size;
  float2 lo = 0.5 * inv;
  float2 hi = area - 0.5 * inv;
  if (all(area >= 0.9999)) {
    return t.sample(s, uv).rgb;
  }
  if (bilinear) {
    // Below the render scale 0.5 (the lowest levels of the adaptive quality): one bilinear
    // sample. The cubic of five samples costs about 0.5 ms more at 5K, where a frame of
    // these levels takes 4 to 5 ms (docs/engine/render3d.md, "The render scale").
    return t.sample(s, clamp(uv * area, lo, hi)).rgb;
  }
  float2 pos = uv * area * size;
  float2 tc = floor(pos - 0.5) + 0.5;
  float2 f = pos - tc;
  // mitchell(1 + f), mitchell(f), mitchell(1 - f), mitchell(2 - f).
  float2 h = 1.0 + f, g = 1.0 - f, e = 2.0 - f;
  float2 w0 = (h * (h * (-7.0 / 3.0 * h + 12.0) - 20.0) + 32.0 / 3.0) / 6.0;
  float2 w1 = (f * f * (7.0 * f - 12.0) + 16.0 / 3.0) / 6.0;
  float2 w2 = (g * g * (7.0 * g - 12.0) + 16.0 / 3.0) / 6.0;
  float2 w3 = (e * (e * (-7.0 / 3.0 * e + 12.0) - 20.0) + 32.0 / 3.0) / 6.0;
  float2 w12 = w1 + w2;
  float2 c0 = clamp((tc - 1.0) * inv, lo, hi);
  float2 c12 = clamp((tc + w2 / w12) * inv, lo, hi);
  float2 c3 = clamp((tc + 2.0) * inv, lo, hi);
  float3 r = t.sample(s, float2(c12.x, c0.y)).rgb * (w12.x * w0.y);
  r += t.sample(s, float2(c0.x, c12.y)).rgb * (w0.x * w12.y);
  r += t.sample(s, c12).rgb * (w12.x * w12.y);
  r += t.sample(s, float2(c3.x, c12.y)).rgb * (w3.x * w12.y);
  r += t.sample(s, float2(c12.x, c3.y)).rgb * (w12.x * w3.y);
  float sum = w12.x * (w0.y + w12.y + w3.y) + w12.y * (w0.x + w3.x);
  return max(r / sum, 0.0);
}

// The tone map of the HDR picture into the output; params.zw: the render area.
fragment float4 tone_map_fragment(FullscreenOut in [[stage_in]],
                                  texture2d<float> hdr [[texture(TEX_SOURCE)]],
                                  constant PostUniforms &p [[buffer(FRAG_POST)]]) {
  float3 c = develop(sample_area(hdr, in.uv, p.params.zw, p.tone.z > 0.5), in.uv, in.position.xy, p);
  return float4(srgb_encode(c), 1.0);
}

// The upscale of the tone-mapped picture of a render scale below 1 into the output.
fragment float4 upscale_fragment(FullscreenOut in [[stage_in]],
                                 texture2d<float> picture [[texture(TEX_SOURCE)]],
                                 constant PostUniforms &p [[buffer(FRAG_POST)]]) {
  return float4(saturate(sample_area(picture, in.uv, p.params.zw, p.tone.z > 0.5)), 1.0);
}

struct TileToneMapOut {
  float4 color [[color(1)]];
};

// The tone map at the end of the scene pass on an Apple GPU: each sample of the HDR colour
// in tile memory, tone-mapped into the output sample, which the pass then resolves. The
// samples never leave the tile memory, and an edge between a bright and a dark surface
// resolves after the tone map, so that it stays smooth.
fragment TileToneMapOut tone_map_tile_fragment(FullscreenOut in [[stage_in]],
                                               float4 hdr [[color(0)]],
                                               uint sample [[sample_id]],
                                               constant PostUniforms &p [[buffer(FRAG_POST)]]) {
  (void)sample;
  float3 c = develop(hdr.rgb, in.uv, in.position.xy, p);
  TileToneMapOut out;
  out.color = float4(srgb_encode(c), 1.0);
  return out;
}

// The lens (docs/engine/render3d.md, "Lens"): the glow of the bright parts (bloom), the colour
// fringes toward the edges (lateral chromatic aberration), and a slight barrel distortion,
// as the lens of a camera shows them.

inline float3 srgb_decode(float3 c) {
  return select(pow((c + 0.055) / 1.055, 2.4), c / 12.92, c <= 0.04045);
}

// The first step of the bloom: the bright parts of the tone-mapped picture, at a quarter of
// its size. Four bilinear samples cover the 4 × 4 texels of each output texel.
fragment float4 bloom_bright_fragment(FullscreenOut in [[stage_in]],
                                      texture2d<float> source [[texture(TEX_SOURCE)]],
                                      constant PostUniforms &p [[buffer(FRAG_POST)]]) {
  constexpr sampler s(filter::linear, address::clamp_to_edge);
  float2 uv = in.uv * p.bloom.xy;
  float2 t = p.bloom.zw;
  float2 hi = p.bloom.xy - t;
  float3 sum = float3(0.0);
  for (int k = 0; k < 4; k++) {
    float2 o = float2((k & 1) ? 1.0 : -1.0, (k & 2) ? 1.0 : -1.0) * t;
    float3 c = srgb_decode(source.sample(s, clamp(uv + o, t, hi)).rgb);
    // A soft knee: the parts near white glow, the mid tones do not.
    float peak = max(c.r, max(c.g, c.b));
    sum += c * smoothstep(0.45, 0.95, peak);
  }
  return float4(sum * 0.25, 1.0);
}

// A step down the bloom chain: half the size, four bilinear samples (a 4 × 4 box).
fragment float4 bloom_down_fragment(FullscreenOut in [[stage_in]],
                                    texture2d<float> source [[texture(TEX_SOURCE)]],
                                    constant PostUniforms &p [[buffer(FRAG_POST)]]) {
  constexpr sampler s(filter::linear, address::clamp_to_edge);
  float2 uv = in.uv * p.bloom.xy;
  float2 t = p.bloom.zw;
  float2 hi = p.bloom.xy - t * 0.5;
  float3 sum = float3(0.0);
  for (int k = 0; k < 4; k++) {
    float2 o = float2((k & 1) ? 1.0 : -1.0, (k & 2) ? 1.0 : -1.0) * t;
    sum += source.sample(s, clamp(uv + o, t * 0.5, hi)).rgb;
  }
  return float4(sum * 0.25, 1.0);
}

// A step up the bloom chain: a 3 × 3 tent of the smaller level, added (blending) to the
// larger level, so that the glow has a narrow core and a wide halo.
fragment float4 bloom_up_fragment(FullscreenOut in [[stage_in]],
                                  texture2d<float> source [[texture(TEX_SOURCE)]],
                                  constant PostUniforms &p [[buffer(FRAG_POST)]]) {
  constexpr sampler s(filter::linear, address::clamp_to_edge);
  float2 uv = in.uv * p.bloom.xy;
  float2 t = p.bloom.zw;
  float2 hi = p.bloom.xy - t * 0.5;
  float3 sum = float3(0.0);
  for (int y = -1; y <= 1; y++) {
    for (int x = -1; x <= 1; x++) {
      float w = (x == 0 ? 2.0 : 1.0) * (y == 0 ? 2.0 : 1.0);
      sum += source.sample(s, clamp(uv + float2(x, y) * t, t * 0.5, hi)).rgb * w;
    }
  }
  return float4(sum / 16.0, 1.0);
}

// The place in the picture that the lens shows at `uv` of the output, for a colour of
// `spread` (the chromatic aberration: red a little larger than green, blue a little
// smaller). The barrel distortion moves the points toward the edges outward; the zoom keeps
// the corners in the frame.
inline float2 lens_uv(float2 uv, constant PostUniforms &p, float spread) {
  float2 q = uv - 0.5;
  float2 qa = float2(q.x * p.white.w, q.y);
  float r2 = dot(qa, qa) / (0.25 * (p.white.w * p.white.w + 1.0));
  float k = (1.0 + p.lens.z * r2) * p.lens.w * (1.0 + spread);
  return 0.5 + q * k;
}

// The lens over the tone-mapped picture into the output, and the upscale of a render scale
// below 1. params.zw: the render area of the picture.
fragment float4 lens_fragment(FullscreenOut in [[stage_in]],
                              texture2d<float> picture [[texture(TEX_SOURCE)]],
                              texture2d<float> bloom [[texture(TEX_SOURCE + 1)]],
                              constant PostUniforms &p [[buffer(FRAG_POST)]]) {
  float2 area = p.params.zw;
  float2 size = float2(picture.get_width(), picture.get_height()) * area;
  float ca = p.lens.y;
  // Without a distortion and colour fringes, the lens shows the picture where it is.
  bool plain = ca == 0.0 && p.lens.z == 0.0;
  float2 g_uv = plain ? in.uv : lens_uv(in.uv, p, 0.0);
  float3 c;
  // Near the middle the fringe is less than a third of a pixel: one sample.
  // A larger red picture samples nearer the middle.
  float2 r_uv = plain ? g_uv : lens_uv(in.uv, p, -ca);
  if (p.tone.y > 0.0 && all(area >= 0.9999)) {
    // The softness of a real lens: four samples half the softness from the point, each a
    // bilinear mix of four pixels. With it the lens takes no colour fringes. Below the
    // full render scale the upscale is soft enough.
    float2 d = p.tone.y * 0.5 / float2(picture.get_width(), picture.get_height());
    c = 0.25 * (sample_area(picture, g_uv + float2(-d.x, -d.y), area, false) +
                sample_area(picture, g_uv + float2(d.x, -d.y), area, false) +
                sample_area(picture, g_uv + float2(-d.x, d.y), area, false) +
                sample_area(picture, g_uv + float2(d.x, d.y), area, false));
  } else if (length((r_uv - g_uv) * size) < 0.33) {
    c = sample_area(picture, g_uv, area, p.tone.z > 0.5);
  } else {
    float2 b_uv = lens_uv(in.uv, p, ca);
    bool bilinear = p.tone.z > 0.5;
    c = float3(sample_area(picture, r_uv, area, bilinear).r,
               sample_area(picture, g_uv, area, bilinear).g,
               sample_area(picture, b_uv, area, bilinear).b);
  }
  if (p.lens.x > 0.0) {
    constexpr sampler s(filter::linear, address::clamp_to_edge);
    float3 glow = bloom.sample(s, clamp(g_uv * p.bloom.xy, p.bloom.zw * 0.5, p.bloom.xy - p.bloom.zw * 0.5)).rgb;
    c = srgb_encode(srgb_decode(saturate(c)) + glow * p.lens.x);
  }
  return float4(saturate(c), 1.0);
}

// The metering of the view (docs/engine/render3d.md, "Exposure"): the centre-weighted mean of the
// log luminance of the picture, over a grid of 32 × 18 samples (one threadgroup, a thread for
// each sample), without the exposure of the frame. p.x: the exposure of the frame, p.yz:
// the area of the picture (0 to 1).
kernel void meter_kernel(texture2d<float> picture [[texture(0)]], device float *out [[buffer(0)]],
                         constant float4 &p [[buffer(1)]], uint2 tid [[thread_position_in_threadgroup]],
                         uint index [[thread_index_in_threadgroup]]) {
  threadgroup float2 sums[576];
  constexpr sampler s(filter::linear, address::clamp_to_edge);
  float2 q = (float2(tid) + 0.5) / float2(32.0, 18.0);
  float3 c = srgb_decode(picture.sample(s, q * p.yz, level(0)).rgb);
  float l = clamp(dot(c, float3(0.2126, 0.7152, 0.0722)), 1e-4, 0.92);
  float2 d = q - 0.5;
  float w = exp(-5.0 * dot(d, d));
  sums[index] = float2(log(l) * w, w);
  threadgroup_barrier(mem_flags::mem_threadgroup);
  if (index == 0u) {
    float2 t = float2(0.0);
    for (uint i = 0; i < 576u; i++) {
      t += sums[i];
    }
    out[0] = t.x / t.y - log(max(p.x, 1e-6));
  }
}
