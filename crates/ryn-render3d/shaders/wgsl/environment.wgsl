// The environment light: the prefiltered specular cube map and the diffuse irradiance cube
// map, filtered from the cube map that the renderer draws from the probe. The translation
// of shaders/environment.metal (docs/engine/render3d.md, "Environment").

@group(0) @binding(0) var<uniform> filter_u: FilterUniforms;
@group(0) @binding(1) var source: texture_cube<f32>;
// filter::linear, mip_filter::linear.
@group(0) @binding(2) var s_cube: sampler;

fn hammersley(i: u32, count: u32) -> vec2<f32> {
  return vec2<f32>(f32(i) / f32(count), f32(reverseBits(i)) * 2.3283064365386963e-10);
}

fn tangent_to_world(v: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
  let up = select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), abs(n.y) < 0.999);
  let t = normalize(cross(up, n));
  let b = cross(n, t);
  return t * v.x + b * v.y + n * v.z;
}

// The GGX-filtered light for one roughness, with the view along the normal.
@fragment
fn prefilter_fragment(in: FullscreenOut) -> @location(0) vec4<f32> {
  let n = cube_direction(i32(filter_u.params.x), in.uv);
  let roughness = filter_u.params.y;
  if (roughness < 0.01) {
    return vec4<f32>(textureSampleLevel(source, s_cube, n, 0.0).rgb, 1.0);
  }
  let a = roughness * roughness;
  let count = 96u;
  let texel_solid_angle = 4.0 * PI / (6.0 * filter_u.params.z * filter_u.params.z);
  let last_mip = filter_u.params.w - 1.0;
  var sum = vec3<f32>(0.0);
  var weight = 0.0;
  for (var i = 0u; i < count; i++) {
    let xi = hammersley(i, count);
    let phi = 2.0 * PI * xi.x;
    let cos_theta = sqrt((1.0 - xi.y) / (1.0 + (a * a - 1.0) * xi.y));
    let sin_theta = sqrt(1.0 - cos_theta * cos_theta);
    let h = tangent_to_world(vec3<f32>(cos(phi) * sin_theta, sin(phi) * sin_theta, cos_theta), n);
    let l = normalize(2.0 * dot(n, h) * h - n);
    let n_dot_l = dot(n, l);
    if (n_dot_l > 0.0) {
      let pdf = d_ggx(saturate(dot(n, h)), a) * 0.25 + 1e-4;
      let sample_solid_angle = 1.0 / (f32(count) * pdf);
      let mip = clamp(0.5 * log2(sample_solid_angle / texel_solid_angle) + 1.0, 0.0, last_mip);
      sum += textureSampleLevel(source, s_cube, l, mip).rgb * n_dot_l;
      weight += n_dot_l;
    }
  }
  return vec4<f32>(sum / max(weight, 1e-4), 1.0);
}

// The cosine-weighted mean of the light over the hemisphere around the normal.
@fragment
fn irradiance_fragment(in: FullscreenOut) -> @location(0) vec4<f32> {
  let n = cube_direction(i32(filter_u.params.x), in.uv);
  let phi_steps = 48u;
  let theta_steps = 16u;
  let count = f32(phi_steps * theta_steps);
  let texel_solid_angle = 4.0 * PI / (6.0 * filter_u.params.z * filter_u.params.z);
  let mip = clamp(0.5 * log2(2.0 * PI / count / texel_solid_angle) + 1.0, 0.0, filter_u.params.w - 1.0);
  var sum = vec3<f32>(0.0);
  for (var i = 0u; i < phi_steps; i++) {
    let phi = (f32(i) + 0.5) * 2.0 * PI / f32(phi_steps);
    for (var j = 0u; j < theta_steps; j++) {
      let theta = (f32(j) + 0.5) * 0.5 * PI / f32(theta_steps);
      let d = vec3<f32>(cos(phi) * sin(theta), sin(phi) * sin(theta), cos(theta));
      sum += textureSampleLevel(source, s_cube, tangent_to_world(d, n), mip).rgb * cos(theta) * sin(theta);
    }
  }
  return vec4<f32>(PI * sum / count, 1.0);
}
