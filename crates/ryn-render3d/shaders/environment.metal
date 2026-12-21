// The environment light: the prefiltered specular cube map and the diffuse irradiance cube
// map, filtered once from the cube map that the renderer draws from the probe
// (docs/engine/render3d.md, "Environment").

#include "common.h"

inline float2 hammersley(uint i, uint count) {
  return float2(float(i) / float(count), float(reverse_bits(i)) * 2.3283064365386963e-10);
}

inline float3 tangent_to_world(float3 v, float3 n) {
  float3 up = abs(n.y) < 0.999 ? float3(0.0, 1.0, 0.0) : float3(1.0, 0.0, 0.0);
  float3 t = normalize(cross(up, n));
  float3 b = cross(n, t);
  return t * v.x + b * v.y + n * v.z;
}

// The GGX-filtered light for one roughness, with the view along the normal. The samples
// read a mip of the source whose texels match their solid angle, so that few samples give
// a smooth result.
fragment float4 prefilter_fragment(FullscreenOut in [[stage_in]],
                                   texturecube<float> source [[texture(TEX_SOURCE)]],
                                   constant FilterUniforms &u [[buffer(FRAG_POST)]]) {
  constexpr sampler cube(filter::linear, mip_filter::linear);
  float3 n = cube_direction(int(u.params.x), in.uv);
  float roughness = u.params.y;
  if (roughness < 0.01) {
    return float4(source.sample(cube, n, level(0.0)).rgb, 1.0);
  }
  float a = roughness * roughness;
  const uint count = 96;
  float texel_solid_angle = 4.0 * M_PI_F / (6.0 * u.params.z * u.params.z);
  float last_mip = u.params.w - 1.0;
  float3 sum = float3(0.0);
  float weight = 0.0;
  for (uint i = 0; i < count; i++) {
    float2 xi = hammersley(i, count);
    float phi = 2.0 * M_PI_F * xi.x;
    float cos_theta = sqrt((1.0 - xi.y) / (1.0 + (a * a - 1.0) * xi.y));
    float sin_theta = sqrt(1.0 - cos_theta * cos_theta);
    float3 h = tangent_to_world(float3(cos(phi) * sin_theta, sin(phi) * sin_theta, cos_theta), n);
    float3 l = normalize(2.0 * dot(n, h) * h - n);
    float n_dot_l = dot(n, l);
    if (n_dot_l > 0.0) {
      float pdf = d_ggx(saturate(dot(n, h)), a) * 0.25 + 1e-4;
      float sample_solid_angle = 1.0 / (float(count) * pdf);
      float mip = clamp(0.5 * log2(sample_solid_angle / texel_solid_angle) + 1.0, 0.0, last_mip);
      sum += source.sample(cube, l, level(mip)).rgb * n_dot_l;
      weight += n_dot_l;
    }
  }
  return float4(sum / max(weight, 1e-4), 1.0);
}

// The cosine-weighted mean of the light over the hemisphere around the normal: the
// irradiance divided by π, so that the diffuse light is this value times the albedo.
fragment float4 irradiance_fragment(FullscreenOut in [[stage_in]],
                                    texturecube<float> source [[texture(TEX_SOURCE)]],
                                    constant FilterUniforms &u [[buffer(FRAG_POST)]]) {
  constexpr sampler cube(filter::linear, mip_filter::linear);
  float3 n = cube_direction(int(u.params.x), in.uv);
  const uint phi_steps = 48;
  const uint theta_steps = 16;
  float count = float(phi_steps * theta_steps);
  float texel_solid_angle = 4.0 * M_PI_F / (6.0 * u.params.z * u.params.z);
  float mip = clamp(0.5 * log2(2.0 * M_PI_F / count / texel_solid_angle) + 1.0, 0.0, u.params.w - 1.0);
  float3 sum = float3(0.0);
  for (uint i = 0; i < phi_steps; i++) {
    float phi = (float(i) + 0.5) * 2.0 * M_PI_F / float(phi_steps);
    for (uint j = 0; j < theta_steps; j++) {
      float theta = (float(j) + 0.5) * 0.5 * M_PI_F / float(theta_steps);
      float3 d = float3(cos(phi) * sin(theta), sin(phi) * sin(theta), cos(theta));
      sum += source.sample(cube, tangent_to_world(d, n), level(mip)).rgb * cos(theta) * sin(theta);
    }
  }
  return float4(M_PI_F * sum / count, 1.0);
}
