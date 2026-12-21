// The metering of the view (docs/engine/render3d.md, "Exposure"): the centre-weighted mean of the
// log luminance of the picture, over a grid of 32 × 18 samples, without the exposure of the
// frame. The translation of `meter_kernel` in shaders/post.metal. One workgroup of 64
// invocations takes 9 samples each (the limits of WebGPU allow 256 invocations, fewer than
// the 576 of the Metal threadgroup); the sum is the same up to the rounding of its order.
// p.x: the exposure of the frame, p.yz: the area of the picture (0 to 1).

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var<storage, read_write> meter_out: array<f32>;
@group(0) @binding(2) var<uniform> meter_p: vec4<f32>;
@group(0) @binding(3) var s_linear: sampler;

var<workgroup> sums: array<vec2<f32>, 64>;

fn srgb_decode_m(c: vec3<f32>) -> vec3<f32> {
  return select(pow((c + 0.055) / 1.055, vec3<f32>(2.4)), c / 12.92, c <= vec3<f32>(0.04045));
}

@compute @workgroup_size(64)
fn meter_kernel(@builtin(local_invocation_index) index: u32) {
  var acc = vec2<f32>(0.0);
  for (var k = 0u; k < 9u; k++) {
    let sample_ = index * 9u + k;
    let tid = vec2<u32>(sample_ % 32u, sample_ / 32u);
    let q = (vec2<f32>(tid) + 0.5) / vec2<f32>(32.0, 18.0);
    let c = srgb_decode_m(textureSampleLevel(picture, s_linear, q * meter_p.yz, 0.0).rgb);
    let l = clamp(dot(c, vec3<f32>(0.2126, 0.7152, 0.0722)), 1e-4, 0.92);
    let d = q - 0.5;
    let w = exp(-5.0 * dot(d, d));
    acc += vec2<f32>(log(l) * w, w);
  }
  sums[index] = acc;
  workgroupBarrier();
  if (index == 0u) {
    var t = vec2<f32>(0.0);
    for (var i = 0u; i < 64u; i++) {
      t += sums[i];
    }
    meter_out[0] = t.x / t.y - log(max(meter_p.x, 1e-6));
  }
}
