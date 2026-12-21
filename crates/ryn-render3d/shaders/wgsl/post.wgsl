// The full-screen passes: the tone map of the HDR render into the BGRA8 output, the upscale,
// the lens, and the metering of the view. The translation of shaders/post.metal
// (docs/engine/render3d.md, "Tone map", "Lens", and "Linux"). The tone map in tile memory of an
// Apple GPU has no counterpart: the renderer of wgpu always runs the tone-map pass.
//
// One layout serves the fragment passes: the values, the picture, the second picture (the
// bloom of the lens pass), and a linear sampler without mipmaps.

@group(0) @binding(0) var<uniform> post: PostUniforms;
@group(0) @binding(1) var source: texture_2d<f32>;
@group(0) @binding(2) var source2: texture_2d<f32>;
// filter::linear, address::clamp_to_edge, level 0.
@group(0) @binding(3) var s_linear: sampler;
// The multisampled HDR picture of the tone map of the samples (a layout of its own: the
// values and this picture).
@group(0) @binding(4) var source_samples: texture_multisampled_2d<f32>;

// The Khronos PBR Neutral tone map, with a toe that keeps the hue.
fn neutral(c0: vec3<f32>) -> vec3<f32> {
  let start = 0.8 - 0.04;
  let desaturation = 0.15;
  var c = c0;
  let x = min(c.r, min(c.g, c.b));
  let offset = select(0.04, x - 6.25 * x * x, x < 0.08);
  var peak = max(c.r, max(c.g, c.b));
  c *= select(1.0, 1.0 - offset / peak, peak > 0.0);
  peak = max(c.r, max(c.g, c.b));
  if (peak < start) {
    return c;
  }
  let d = 1.0 - start;
  let new_peak = 1.0 - d * d / (peak + d - start);
  c *= new_peak / peak;
  let g = 1.0 - 1.0 / (desaturation * (peak - new_peak) + 1.0);
  return mix(c, vec3<f32>(new_peak), g);
}

// The ACES filmic fit of Narkowicz.
fn aces(x0: vec3<f32>) -> vec3<f32> {
  let x = max(x0, vec3<f32>(0.0));
  return saturate((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14));
}

// AgX (docs/engine/render3d.md, "Tone map"); the same as `tone_map::agx` on the CPU.
fn agx(color: vec3<f32>) -> vec3<f32> {
  let srgb_to_2020 = mat3x3<f32>(vec3<f32>(0.6274, 0.0691, 0.0164), vec3<f32>(0.3293, 0.9195, 0.0880),
                                 vec3<f32>(0.0433, 0.0113, 0.8956));
  let rec2020_to_srgb = mat3x3<f32>(vec3<f32>(1.6605, -0.1246, -0.0182), vec3<f32>(-0.5876, 1.1329, -0.1006),
                                    vec3<f32>(-0.0728, -0.0083, 1.1187));
  let inset = mat3x3<f32>(vec3<f32>(0.856627153315983, 0.137318972929847, 0.11189821299995),
                          vec3<f32>(0.0951212405381588, 0.761241990602591, 0.0767994186031903),
                          vec3<f32>(0.0482516061458583, 0.101439036467562, 0.811302368396859));
  let outset = mat3x3<f32>(vec3<f32>(1.1271005818144368, -0.1413297634984383, -0.14132976349843826),
                           vec3<f32>(-0.11060664309660323, 1.157823702216272, -0.11060664309660294),
                           vec3<f32>(-0.016493938717834573, -0.016493938717834257, 1.2519364065950405));
  let min_ev = -12.47393;
  let max_ev = 4.026069;
  var c = inset * (srgb_to_2020 * color);
  c = clamp((log2(max(c, vec3<f32>(1e-10))) - min_ev) / (max_ev - min_ev), vec3<f32>(0.0), vec3<f32>(1.0));
  let x2 = c * c;
  let x4 = x2 * x2;
  c = 15.5 * x4 * x2 - 40.14 * x4 * c + 31.96 * x4 - 6.868 * x2 * c + 0.4298 * x2 + 0.1191 * c - 0.00232;
  c = pow(max(outset * c, vec3<f32>(0.0)), vec3<f32>(2.2));
  return saturate(rec2020_to_srgb * c);
}

fn grain_hash(p: vec2<f32>) -> f32 {
  var p3 = fract(vec3<f32>(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

// The exposure, the white balance, the vignette, the curve, the contrast and the colour of
// the grade, and the grain.
fn develop(hdr: vec3<f32>, uv: vec2<f32>, pixel: vec2<f32>) -> vec3<f32> {
  let p = post;
  var c = hdr * p.params.x * p.white.rgb;
  if (p.grade.z > 0.0) {
    var q = uv - 0.5;
    q.x *= p.white.w;
    c *= mix(1.0, smoothstep(1.25, 0.25, length(q)), p.grade.z);
  }
  if (p.params.y < 0.5) {
    c = neutral(c);
  } else if (p.params.y < 1.5) {
    c = aces(c);
  } else {
    c = agx(c);
  }
  let l = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
  let sat = p.grade.y * mix(p.tone.x, 1.0, smoothstep(0.0, 0.12, l));
  c = max(l + (c - l) * sat, vec3<f32>(0.0));
  c = pow(c, vec3<f32>(p.grade.x));
  if (p.grade.w > 0.0) {
    let n = grain_hash(pixel) + grain_hash(pixel + 17.17) - 1.0;
    c += c * n * p.grade.w;
  }
  return c;
}

fn srgb_encode(c0: vec3<f32>) -> vec3<f32> {
  let c = saturate(c0);
  return select(1.055 * pow(c, vec3<f32>(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3<f32>(0.0031308));
}

fn srgb_decode(c: vec3<f32>) -> vec3<f32> {
  return select(pow((c + 0.055) / 1.055, vec3<f32>(2.4)), c / 12.92, c <= vec3<f32>(0.04045));
}

// A Mitchell-Netravali (bicubic) sample of the render area of `t`: five bilinear samples
// (see `sample_area` in shaders/post.metal).
fn sample_area(t: texture_2d<f32>, uv: vec2<f32>, area: vec2<f32>, bilinear: bool) -> vec3<f32> {
  let size = vec2<f32>(textureDimensions(t, 0));
  let inv = 1.0 / size;
  let lo = 0.5 * inv;
  let hi = area - 0.5 * inv;
  if (all(area >= vec2<f32>(0.9999))) {
    return textureSampleLevel(t, s_linear, uv, 0.0).rgb;
  }
  if (bilinear) {
    return textureSampleLevel(t, s_linear, clamp(uv * area, lo, hi), 0.0).rgb;
  }
  let pos = uv * area * size;
  let tc = floor(pos - 0.5) + 0.5;
  let f = pos - tc;
  let h = 1.0 + f;
  let g = 1.0 - f;
  let e = 2.0 - f;
  let w0 = (h * (h * (-7.0 / 3.0 * h + 12.0) - 20.0) + 32.0 / 3.0) / 6.0;
  let w1 = (f * f * (7.0 * f - 12.0) + 16.0 / 3.0) / 6.0;
  let w2 = (g * g * (7.0 * g - 12.0) + 16.0 / 3.0) / 6.0;
  let w3 = (e * (e * (-7.0 / 3.0 * e + 12.0) - 20.0) + 32.0 / 3.0) / 6.0;
  let w12 = w1 + w2;
  let c0 = clamp((tc - 1.0) * inv, lo, hi);
  let c12 = clamp((tc + w2 / w12) * inv, lo, hi);
  let c3 = clamp((tc + 2.0) * inv, lo, hi);
  var r = textureSampleLevel(t, s_linear, vec2<f32>(c12.x, c0.y), 0.0).rgb * (w12.x * w0.y);
  r += textureSampleLevel(t, s_linear, vec2<f32>(c0.x, c12.y), 0.0).rgb * (w0.x * w12.y);
  r += textureSampleLevel(t, s_linear, c12, 0.0).rgb * (w12.x * w12.y);
  r += textureSampleLevel(t, s_linear, vec2<f32>(c3.x, c12.y), 0.0).rgb * (w3.x * w12.y);
  r += textureSampleLevel(t, s_linear, vec2<f32>(c12.x, c3.y), 0.0).rgb * (w12.x * w3.y);
  let sum = w12.x * (w0.y + w12.y + w3.y) + w12.y * (w0.x + w3.x);
  return max(r / sum, vec3<f32>(0.0));
}

// The tone map of the HDR picture into the output; params.zw: the render area.
@fragment
fn tone_map_fragment(in: FullscreenOut) -> @location(0) vec4<f32> {
  let c = develop(sample_area(source, in.uv, post.params.zw, post.tone.z > 0.5), in.uv, in.position.xy);
  return vec4<f32>(srgb_encode(c), 1.0);
}

// The tone map of a render scale below 1: each pixel of the render area (the viewport of the
// pass) into the same pixel of a picture, which the upscale or the lens then scales into the
// output. It takes the place of the tone map in tile memory of Metal
// (`tone_map_tile_fragment` in shaders/post.metal), so that the upscale interpolates the
// tone-mapped values, as on macOS.
@fragment
fn tone_map_area_fragment(in: FullscreenOut) -> @location(0) vec4<f32> {
  let hdr = textureLoad(source, vec2<i32>(in.position.xy), 0).rgb;
  return vec4<f32>(srgb_encode(develop(hdr, in.uv, in.position.xy)), 1.0);
}

// The tone map of a multisampled picture: each sample of the pixel, tone-mapped, then the
// mean of the tone-mapped (sRGB) samples. Metal tone-maps the samples in tile memory and
// then resolves them, so that an edge between a bright and a dark surface stays smooth; a
// resolve of the HDR samples before the tone map draws the edge harder.
@fragment
fn tone_map_samples_fragment(in: FullscreenOut) -> @location(0) vec4<f32> {
  let p = vec2<i32>(in.position.xy);
  let n = textureNumSamples(source_samples);
  var sum = vec3<f32>(0.0);
  for (var i = 0u; i < n; i++) {
    let hdr = textureLoad(source_samples, p, i32(i)).rgb;
    sum += srgb_encode(develop(hdr, in.uv, in.position.xy));
  }
  return vec4<f32>(sum / f32(n), 1.0);
}

// The upscale of the tone-mapped picture of a render scale below 1 into the output.
@fragment
fn upscale_fragment(in: FullscreenOut) -> @location(0) vec4<f32> {
  return vec4<f32>(saturate(sample_area(source, in.uv, post.params.zw, post.tone.z > 0.5)), 1.0);
}

// The first step of the bloom: the bright parts of the tone-mapped picture, at a quarter of
// its size.
@fragment
fn bloom_bright_fragment(in: FullscreenOut) -> @location(0) vec4<f32> {
  let uv = in.uv * post.bloom.xy;
  let t = post.bloom.zw;
  let hi = post.bloom.xy - t;
  var sum = vec3<f32>(0.0);
  for (var k = 0; k < 4; k++) {
    let o = vec2<f32>(select(-1.0, 1.0, (k & 1) != 0), select(-1.0, 1.0, (k & 2) != 0)) * t;
    let c = srgb_decode(textureSampleLevel(source, s_linear, clamp(uv + o, t, hi), 0.0).rgb);
    let peak = max(c.r, max(c.g, c.b));
    sum += c * smoothstep(0.45, 0.95, peak);
  }
  return vec4<f32>(sum * 0.25, 1.0);
}

// A step down the bloom chain: half the size, four bilinear samples.
@fragment
fn bloom_down_fragment(in: FullscreenOut) -> @location(0) vec4<f32> {
  let uv = in.uv * post.bloom.xy;
  let t = post.bloom.zw;
  let hi = post.bloom.xy - t * 0.5;
  var sum = vec3<f32>(0.0);
  for (var k = 0; k < 4; k++) {
    let o = vec2<f32>(select(-1.0, 1.0, (k & 1) != 0), select(-1.0, 1.0, (k & 2) != 0)) * t;
    sum += textureSampleLevel(source, s_linear, clamp(uv + o, t * 0.5, hi), 0.0).rgb;
  }
  return vec4<f32>(sum * 0.25, 1.0);
}

// A step up the bloom chain: a 3 × 3 tent of the smaller level, added (blending) to the
// larger level.
@fragment
fn bloom_up_fragment(in: FullscreenOut) -> @location(0) vec4<f32> {
  let uv = in.uv * post.bloom.xy;
  let t = post.bloom.zw;
  let hi = post.bloom.xy - t * 0.5;
  var sum = vec3<f32>(0.0);
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let w = select(1.0, 2.0, x == 0) * select(1.0, 2.0, y == 0);
      sum += textureSampleLevel(source, s_linear, clamp(uv + vec2<f32>(f32(x), f32(y)) * t, t * 0.5, hi), 0.0).rgb * w;
    }
  }
  return vec4<f32>(sum / 16.0, 1.0);
}

// The place in the picture that the lens shows at `uv` of the output, for a colour of
// `spread`.
fn lens_uv(uv: vec2<f32>, spread: f32) -> vec2<f32> {
  let q = uv - 0.5;
  let qa = vec2<f32>(q.x * post.white.w, q.y);
  let r2 = dot(qa, qa) / (0.25 * (post.white.w * post.white.w + 1.0));
  let k = (1.0 + post.lens.z * r2) * post.lens.w * (1.0 + spread);
  return 0.5 + q * k;
}

// The lens over the tone-mapped picture into the output, and the upscale of a render scale
// below 1. params.zw: the render area of the picture.
@fragment
fn lens_fragment(in: FullscreenOut) -> @location(0) vec4<f32> {
  let area = post.params.zw;
  let size = vec2<f32>(textureDimensions(source, 0)) * area;
  let ca = post.lens.y;
  let plain = ca == 0.0 && post.lens.z == 0.0;
  var g_uv = in.uv;
  var r_uv = in.uv;
  if (!plain) {
    g_uv = lens_uv(in.uv, 0.0);
    r_uv = lens_uv(in.uv, -ca);
  }
  var c: vec3<f32>;
  if (post.tone.y > 0.0 && all(area >= vec2<f32>(0.9999))) {
    let d = post.tone.y * 0.5 / vec2<f32>(textureDimensions(source, 0));
    c = 0.25 * (sample_area(source, g_uv + vec2<f32>(-d.x, -d.y), area, false) +
                sample_area(source, g_uv + vec2<f32>(d.x, -d.y), area, false) +
                sample_area(source, g_uv + vec2<f32>(-d.x, d.y), area, false) +
                sample_area(source, g_uv + vec2<f32>(d.x, d.y), area, false));
  } else if (length((r_uv - g_uv) * size) < 0.33) {
    c = sample_area(source, g_uv, area, post.tone.z > 0.5);
  } else {
    let b_uv = lens_uv(in.uv, ca);
    let bilinear = post.tone.z > 0.5;
    c = vec3<f32>(sample_area(source, r_uv, area, bilinear).r,
                  sample_area(source, g_uv, area, bilinear).g,
                  sample_area(source, b_uv, area, bilinear).b);
  }
  if (post.lens.x > 0.0) {
    let glow = textureSampleLevel(source2, s_linear,
                                  clamp(g_uv * post.bloom.xy, post.bloom.zw * 0.5, post.bloom.xy - post.bloom.zw * 0.5), 0.0).rgb;
    c = srgb_encode(srgb_decode(saturate(c)) + glow * post.lens.x);
  }
  return vec4<f32>(saturate(c), 1.0);
}
