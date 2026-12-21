// The look of the scenes: the baked light (src/gi.js) on the materials, the view out of the
// windows, the Light and Dark schemes, and the image (tone mapping, bloom, vignette, grain).
//
// The main pass renders into a multisampled HDR target. The materials write a reversibly
// compressed colour (c / (1 + max(c)), after the exposure), so that the multisample resolve
// averages in a range close to the display: the edges of bright windows stay smooth. The final
// pass expands the colour again, adds the bloom, and tone-maps with AgX.

import * as THREE from 'three';
import { GI, BAKE, beginScene as giBegin, endScene as giEnd, bake, splitSun } from './gi.js';
import { assets, loadSky } from './assets.js';
import { PROPS, propRects } from './props.js';
import { contactLayer, boxRects } from './contact.js';
import { LM } from './geometry.js';
import { resetArt } from './textures.js';

const params = new URLSearchParams(location.search);

// --- Shader chunks: baked irradiance instead of the diffuse light of the environment map ---
THREE.ShaderChunk.lights_fragment_maps = THREE.ShaderChunk.lights_fragment_maps
  .replace(/\t#if defined\( USE_ENVMAP \) && defined\( STANDARD \) && defined\( ENVMAP_TYPE_CUBE_UV \)\n\t\tiblIrradiance \+= getIBLIrradiance\( geometryNormal \);\n\t#endif/,
    '\t#ifdef BAKED_IRR\n\t\tirradiance += BAKED_IRR * giGain;\n\t#elif defined( USE_ENVMAP ) && defined( STANDARD ) && defined( ENVMAP_TYPE_CUBE_UV )\n\t\tiblIrradiance += getIBLIrradiance( geometryNormal );\n\t#endif')
  + '\n#ifdef BAKED_IRR\n\tradiance *= clamp( dot( BAKED_IRR, vec3( 0.2126, 0.7152, 0.0722 ) ) / uBakeRef, 0.04, 1.0 );\n#endif\n';
if (!THREE.ShaderChunk.lights_fragment_maps.includes('BAKED_IRR * giGain')) console.error('look.js: the chunk lights_fragment_maps did not patch');
// The reversible compression of the main pass (renderer.toneMapping = CustomToneMapping).
THREE.ShaderChunk.tonemapping_pars_fragment = THREE.ShaderChunk.tonemapping_pars_fragment.replace(
  'vec3 CustomToneMapping( vec3 color ) { return color; }',
  'vec3 CustomToneMapping( vec3 color ) { color = clamp( color * toneMappingExposure, 0.0, 256.0 ); return color / ( 1.0 + max( max( color.r, color.g ), color.b ) ); }');

const VERT_PARS = /* glsl */ `
uniform sampler2D uBakeAtlas;
varying vec3 vGiWorld;
#ifdef BAKE_LM
attribute vec2 lmUv;
varying vec2 vLmUv;
#endif
#ifdef BAKE_VTX
attribute vec2 bakeTexel;
varying vec3 vBakedIrr;
#endif
#ifdef BEVEL
attribute vec4 edge;
attribute vec4 tanA;
varying vec4 vEdge;
varying vec3 vTanA;
varying vec3 vTanB;
#endif
#ifdef FLOOR_PLANKS
varying vec2 vPlank;
#endif
`;

const VERT_MAIN = /* glsl */ `
vGiWorld = (modelMatrix * vec4(transformed, 1.0)).xyz;
#ifdef BAKE_LM
vLmUv = lmUv;
#endif
#ifdef BAKE_VTX
vBakedIrr = texelFetch(uBakeAtlas, ivec2(bakeTexel), 0).rgb;
#endif
#ifdef BEVEL
vEdge = edge;
vTanA = normalize(normalMatrix * tanA.xyz);
vTanB = cross(normalize(normalMatrix * objectNormal), vTanA) * tanA.w;
#endif
#ifdef FLOOR_PLANKS
vPlank = uv;
#endif
`;

const FRAG_PARS = /* glsl */ `
uniform sampler2D uBakeAtlas;
uniform float uBakeRef;
varying vec3 vGiWorld;
float giGain;
#ifdef BAKE_LM
varying vec2 vLmUv;
#define BAKED_IRR texture2D(uBakeAtlas, vLmUv).rgb
#endif
#ifdef BAKE_VTX
varying vec3 vBakedIrr;
#define BAKED_IRR vBakedIrr
#endif
#ifdef BEVEL
varying vec4 vEdge;
varying vec3 vTanA;
varying vec3 vTanB;
#endif
#ifdef FLOOR_PLANKS
varying vec2 vPlank;
#endif
float giHash(vec2 p) { vec3 p3 = fract(vec3(p.xyx) * 0.1031); p3 += dot(p3, p3.yzx + 33.33); return fract((p3.x + p3.y) * p3.z); }
`;

// Floor planks of 0.15 m: each row has its own joints, each plank its own part of the veneer, its
// own tone and its own sheen, and a fine groove between planks.
const PLANK_MAP = /* glsl */ `
float plankRough = 1.0;
#ifdef FLOOR_PLANKS
{
  const float PW = 0.15;
  vec2 fu = vPlank;
  float row = floor(fu.y / PW);
  float plen = mix(0.9, 2.1, giHash(vec2(row, 7.1)));
  float xs = fu.x + giHash(vec2(row, 3.3)) * plen;
  float k = floor(xs / plen);
  vec2 id = vec2(row, k);
  float h1 = giHash(id + 0.17), h2 = giHash(id + 17.3), h3 = giHash(id + 31.7), h4 = giHash(id + 5.9);
  vec2 local = vec2(xs - k * plen, fu.y - row * PW);
  // The veneer has its grain along v: the plank's length runs along v. Neighbouring rows take
  // their u offset from different halves of the range, and neighbouring planks of a row step their
  // v offset by the golden ratio, so that no two neighbours show the same part of the veneer.
  float uOff = mod(row, 2.0) * 0.4 + h1 * 0.36;
  float vOff = fract(k * 0.618034 + h2 * 0.3) * 3.0;
  vec2 tuv = vec2(local.y + uOff, local.x * 0.97 + vOff);
  vec2 dx = dFdx(fu.yx), dy = dFdy(fu.yx);
  vec4 tex = textureGrad(map, tuv, dx, dy);
  float tone = 0.82 + 0.3 * h3;
  diffuseColor.rgb *= tex.rgb * tone * mix(vec3(1.0), vec3(1.04, 0.98, 0.92), h4);
  float gw = 0.0012 + 0.7 * max(fwidth(fu.x), fwidth(fu.y));
  float edgeD = min(min(local.y, PW - local.y), min(local.x, plen - local.x) * 1.0);
  diffuseColor.rgb *= mix(0.74, 1.0, smoothstep(0.0, gw, edgeD));
  plankRough = mix(0.8, 1.25, h2) * mix(1.6, 1.0, smoothstep(0.0, gw * 2.0, edgeD));
}
#elif defined( TINT_MAP )
{
  vec4 tex = texture2D(map, vMapUv);
  float l = dot(tex.rgb, vec3(0.2126, 0.7152, 0.0722));
  diffuseColor.rgb *= mix(vec3(1.0), vec3(l / TINT_REF), TINT_MAP);
}
#else
#include <map_fragment>
#endif
`;

const BEVEL_NORMAL = /* glsl */ `
#ifdef BEVEL
{
  // Rounded edges of about 3 mm: the normal bends toward the edge. Far away, the bevel widens to
  // a pixel and fades, so that it does not flicker.
  float r = 0.003;
  float ra = max(r, fwidth(vEdge.x) * 1.5), rb = max(r, fwidth(vEdge.y) * 1.5);
  float da = min(vEdge.x, vEdge.z - vEdge.x), db = min(vEdge.y, vEdge.w - vEdge.y);
  float sa = vEdge.x < 0.5 * vEdge.z ? -1.0 : 1.0, sb = vEdge.y < 0.5 * vEdge.w ? -1.0 : 1.0;
  float wa = (1.0 - smoothstep(0.0, ra, da)) * (r / ra), wb = (1.0 - smoothstep(0.0, rb, db)) * (r / rb);
  if (vEdge.z < 4.0 * r) wa = 0.0;
  if (vEdge.w < 4.0 * r) wb = 0.0;
  normal = normalize(normal + (vTanA * sa * wa + vTanB * sb * wb) * 1.4);
  giGain = 1.0 + 0.18 * max(wa, wb);
}
#endif
`;

// A material that reads the bake atlas: 'lm' (light map, `lmUv`) or 'vtx' (vertex texels).
const giClones = new WeakMap();
const giBase = new WeakMap();
export function giMaterial(src, mode) {
  src = giBase.get(src) ?? src;
  if (!giClones.has(src)) giClones.set(src, {});
  const cache = giClones.get(src);
  if (cache[mode]) return cache[mode];
  const m = src.clone();
  const o = src.userData;
  giBase.set(m, src);
  // Only the boxes of src/geometry.js carry a colour (their tone) for each vertex.
  m.vertexColors = mode === 'lm';
  const defs = [`#define BAKE_${mode.toUpperCase()}`];
  if (params.get('gidebug') === '1') defs.push('#define GI_DEBUG');
  if (o.floor && mode === 'lm') defs.push('#define FLOOR_PLANKS');
  if (o.bevel && mode === 'lm') defs.push('#define BEVEL');
  if (o.tintMap && src.map) defs.push(`#define TINT_MAP ${o.tintMap.toFixed(3)}`, `#define TINT_REF ${(o.tintRef ?? 0.5).toFixed(4)}`);
  m.onBeforeCompile = (shader) => {
    shader.uniforms.uBakeAtlas = BAKE.uBakeAtlas;
    shader.uniforms.uBakeRef = BAKE.uBakeRef;
    shader.vertexShader = defs.join('\n') + '\n' + VERT_PARS + shader.vertexShader.replace('#include <fog_vertex>', '#include <fog_vertex>\n' + VERT_MAIN);
    shader.fragmentShader = defs.join('\n') + '\n' + FRAG_PARS + shader.fragmentShader
      .replace('void main() {', 'void main() {\n\tgiGain = 1.0;')
      .replace('#include <map_fragment>', PLANK_MAP)
      .replace('#include <color_fragment>', '#include <color_fragment>\n#ifdef GI_DEBUG\n\tdiffuseColor.rgb = vec3(0.6);\n#endif')
      .replace('#include <roughnessmap_fragment>', '#include <roughnessmap_fragment>\n\troughnessFactor = clamp(roughnessFactor * plankRough, 0.04, 1.0);')
      .replace('#include <normal_fragment_maps>', '#include <normal_fragment_maps>\n' + BEVEL_NORMAL);
  };
  m.customProgramCacheKey = () => `gi|${defs.join('|')}`;
  cache[mode] = m;
  return m;
}

// --- The view out of the windows ---
// Glass with faint reflections of the room (the environment map), and behind it the photograph of
// the sky panorama, looked up by the direction from the camera: the view is far away, so it needs
// no geometry. The panorama turns with the scene, so that its sun stands where the bake put it.
const VIEW = { rot: { value: 0 }, scale: { value: 1 }, map: { value: null }, tint: { value: new THREE.Color(1, 1, 1) }, fill: { value: new THREE.Color(0, 0, 0) } };

export function viewMaterial() {
  // The glass passes about 75 % of the view and reflects the room (its environment map) with a
  // little more than plain glass, as double glazing does.
  const m = new THREE.MeshStandardMaterial({ color: 0x000000, roughness: 0.05, metalness: 0, emissive: 0xffffff, side: THREE.DoubleSide, envMapIntensity: 2.2 });
  m.userData.windowView = true;
  m.onBeforeCompile = (shader) => {
    shader.uniforms.uViewRot = VIEW.rot;
    shader.uniforms.uViewScale = VIEW.scale;
    shader.uniforms.uViewMap = VIEW.map;
    shader.uniforms.uViewTint = VIEW.tint;
    shader.uniforms.uViewFill = VIEW.fill;
    shader.vertexShader = 'varying vec3 vViewWorld;\n' + shader.vertexShader.replace('#include <fog_vertex>', '#include <fog_vertex>\nvViewWorld = (modelMatrix * vec4(transformed, 1.0)).xyz;');
    shader.fragmentShader = 'varying vec3 vViewWorld;\nuniform float uViewRot;\nuniform float uViewScale;\nuniform sampler2D uViewMap;\nuniform vec3 uViewTint;\nuniform vec3 uViewFill;\n' + shader.fragmentShader.replace('#include <emissivemap_fragment>', /* glsl */ `
      {
        vec3 d = normalize(vViewWorld - cameraPosition);
        float c = cos(uViewRot), s = sin(uViewRot);
        vec3 r = vec3(c * d.x - s * d.z, d.y, s * d.x + c * d.z);
        vec2 uv = vec2(atan(r.z, r.x) * 0.15915494 + 0.5, asin(clamp(r.y, -1.0, 1.0)) * 0.31830989 + 0.5);
        // The seam of the panorama: the derivatives of u jump there, so they come from the direction.
        vec2 g = vec2(length(fwidth(r)) * 0.16, length(fwidth(r)) * 0.32);
        // At dusk, the blue of the sky also glows in the haze between the trees (uViewFill).
        totalEmissiveRadiance = (textureGrad(uViewMap, uv, vec2(g.x, 0.0), vec2(0.0, g.y)).rgb * uViewTint + uViewFill * smoothstep(-0.2, 0.3, r.y)) * uViewScale;
      }`);
  };
  m.customProgramCacheKey = () => 'window-view';
  return m;
}

// --- The image ---
const QUAD = new THREE.BufferGeometry();
QUAD.setAttribute('position', new THREE.Float32BufferAttribute([-1, -1, 0, 3, -1, 0, -1, 3, 0], 3));
const ORTHO = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
function pass(frag, uniforms) {
  const mat = new THREE.ShaderMaterial({
    uniforms, vertexShader: 'varying vec2 vUv; void main() { vUv = position.xy * 0.5 + 0.5; gl_Position = vec4(position.xy, 0.0, 1.0); }',
    fragmentShader: frag, depthTest: false, depthWrite: false, toneMapped: false,
  });
  const mesh = new THREE.Mesh(QUAD, mat);
  mesh.frustumCulled = false;
  const scene = new THREE.Scene();
  scene.add(mesh);
  return { scene, mat };
}

const EXPAND = 'vec3 expand(vec3 c) { return c / max(1.0 - max(max(c.r, c.g), c.b), 1e-3); }';

const DOWN = pass(/* glsl */ `
  uniform sampler2D src; uniform vec2 texel; uniform float prefilter; uniform float threshold;
  varying vec2 vUv;
  ${EXPAND}
  vec3 fetch(vec2 uv) { vec3 c = texture2D(src, uv).rgb; return prefilter > 0.5 ? expand(c) : c; }
  void main() {
    vec2 t = texel;
    vec3 a = fetch(vUv + t * vec2(-1.0, -1.0)), b = fetch(vUv + t * vec2(1.0, -1.0));
    vec3 c = fetch(vUv + t * vec2(-1.0, 1.0)), d = fetch(vUv + t * vec2(1.0, 1.0));
    vec3 e = fetch(vUv);
    vec3 col = (a + b + c + d) * 0.125 + e * 0.5;
    if (any(isnan(col)) || any(isinf(col))) col = vec3(0.0);
    if (prefilter > 0.5) {
      float l = max(max(col.r, col.g), col.b);
      float soft = clamp(l - threshold * 0.5, 0.0, threshold);
      soft = soft * soft / (4.0 * threshold + 1e-4);
      col *= max(soft, l - threshold) / max(l, 1e-4);
    }
    gl_FragColor = vec4(col, 1.0);
  }`, { src: { value: null }, texel: { value: new THREE.Vector2() }, prefilter: { value: 0 }, threshold: { value: 1 } });

const UP = pass(/* glsl */ `
  uniform sampler2D src; uniform sampler2D base; uniform vec2 texel; uniform float radius;
  varying vec2 vUv;
  void main() {
    vec2 t = texel * radius;
    vec3 c = texture2D(src, vUv + vec2(-t.x, -t.y)).rgb + texture2D(src, vUv + vec2(t.x, -t.y)).rgb
           + texture2D(src, vUv + vec2(-t.x, t.y)).rgb + texture2D(src, vUv + vec2(t.x, t.y)).rgb;
    c = c * 0.25;
    gl_FragColor = vec4(texture2D(base, vUv).rgb + c, 1.0);
  }`, { src: { value: null }, base: { value: null }, texel: { value: new THREE.Vector2() }, radius: { value: 1 } });

const FINAL = pass(/* glsl */ `
  #define DEBUG_NAN ${params.get('nan') ? 1 : 0}
  uniform sampler2D scene; uniform sampler2D bloom; uniform sampler2D aoTex; uniform float aoStrength; uniform float bloomStrength; uniform vec2 res;
  uniform float vignette; uniform float grain; uniform float saturation; uniform float contrast; uniform vec3 whiteBalance;
  varying vec2 vUv;
  ${EXPAND}
  const mat3 LINEAR_SRGB_TO_LINEAR_REC2020_ = mat3(vec3(0.6274, 0.0691, 0.0164), vec3(0.3293, 0.9195, 0.0880), vec3(0.0433, 0.0113, 0.8956));
  const mat3 LINEAR_REC2020_TO_LINEAR_SRGB_ = mat3(vec3(1.6605, -0.1246, -0.0182), vec3(-0.5876, 1.1329, -0.1006), vec3(-0.0728, -0.0083, 1.1187));
  vec3 agxContrast(vec3 x) { vec3 x2 = x * x; vec3 x4 = x2 * x2; return 15.5 * x4 * x2 - 40.14 * x4 * x + 31.96 * x4 - 6.868 * x2 * x + 0.4298 * x2 + 0.1191 * x - 0.00232; }
  vec3 agx(vec3 color) {
    const mat3 inset = mat3(vec3(0.856627153315983, 0.137318972929847, 0.11189821299995), vec3(0.0951212405381588, 0.761241990602591, 0.0767994186031903), vec3(0.0482516061458583, 0.101439036467562, 0.811302368396859));
    const mat3 outset = mat3(vec3(1.1271005818144368, -0.1413297634984383, -0.14132976349843826), vec3(-0.11060664309660323, 1.157823702216272, -0.11060664309660294), vec3(-0.016493938717834573, -0.016493938717834257, 1.2519364065950405));
    const float minEv = -12.47393, maxEv = 4.026069;
    color = LINEAR_SRGB_TO_LINEAR_REC2020_ * color;
    color = inset * color;
    color = max(color, 1e-10);
    color = clamp((log2(color) - minEv) / (maxEv - minEv), 0.0, 1.0);
    color = agxContrast(color);
    // The look: a little more contrast and colour than plain AgX.
    float l = dot(color, vec3(0.2126, 0.7152, 0.0722));
    color = l + (color - l) * saturation;
    color = pow(max(color, 0.0), vec3(contrast));
    color = outset * color;
    color = pow(max(vec3(0.0), color), vec3(2.2));
    color = LINEAR_REC2020_TO_LINEAR_SRGB_ * color;
    return clamp(color, 0.0, 1.0);
  }
  float hash(vec2 p) { vec3 p3 = fract(vec3(p.xyx) * 0.1031); p3 += dot(p3, p3.yzx + 33.33); return fract((p3.x + p3.y) * p3.z); }
  void main() {
    vec3 c = expand(texture2D(scene, vUv).rgb);
    #if ${params.get('dof') === '0' || params.get('ao') === '0' ? 0 : 1}
    {
      // Depth of field of a camera of 35 mm at f/5.6, focused on the middle of the image (the
      // nearest of three depths there). The occlusion image holds the linear depth.
      float zf = min(min(texture2D(aoTex, vec2(0.5)).y, texture2D(aoTex, vec2(0.46, 0.5)).y), texture2D(aoTex, vec2(0.54, 0.5)).y);
      float z0 = texture2D(aoTex, vUv).y;
      float k = 0.0046 * res.y;
      float coc = min(5.0, k * abs(1.0 / zf - 1.0 / z0));
      if (coc > 0.6) {
        vec3 sum = c;
        float wsum = 1.0;
        for (int i = 0; i < 12; i++) {
          float t = (float(i) + 0.5) / 12.0;
          float a = float(i) * 2.3999632;
          vec2 o = vec2(cos(a), sin(a)) * sqrt(t) * coc / res;
          float zq = texture2D(aoTex, vUv + o).y;
          // A sharp thing in front does not spread into the blur behind it.
          float w = zq < z0 - 0.1 ? clamp(k * abs(1.0 / zf - 1.0 / zq) / coc, 0.0, 1.0) : 1.0;
          sum += expand(texture2D(scene, vUv + o).rgb) * w;
          wsum += w;
        }
        c = sum / wsum;
      }
    }
    #endif
    if (any(isnan(c)) || any(isinf(c))) c = vec3(1.0, 0.0, 1.0) * float(DEBUG_NAN);
    c *= mix(1.0, texture2D(aoTex, vUv).x, aoStrength);
    #if ${params.get('ao') === 'show' ? 1 : 0}
    c = vec3(texture2D(aoTex, vUv).x * 0.18);
    #endif
    c += texture2D(bloom, vUv).rgb * bloomStrength;
    c *= whiteBalance;
    vec2 q = vUv - 0.5;
    q.x *= res.x / res.y;
    c *= mix(1.0, smoothstep(1.25, 0.25, length(q)), vignette);
    c = agx(c);
    // Sensor grain, fixed in the image, and dither against banding.
    float n = hash(gl_FragCoord.xy) + hash(gl_FragCoord.xy + 17.17) - 1.0;
    c += c * n * grain;
    c = mix(12.92 * c, 1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, step(0.0031308, c));
    c += (hash(gl_FragCoord.xy * 1.37 + 3.1) - 0.5) / 255.0;
    gl_FragColor = vec4(c, 1.0);
  }`, {
  scene: { value: null }, bloom: { value: null }, aoTex: { value: null }, aoStrength: { value: params.get('ao') === '0' ? 0 : 0.85 }, bloomStrength: { value: 0.04 }, res: { value: new THREE.Vector2() },
  vignette: { value: 0.32 }, grain: { value: 0.035 }, saturation: { value: 1.12 }, contrast: { value: 1.14 }, whiteBalance: { value: new THREE.Vector3(1, 1, 1) },
});

const ATLAS_VIEW = pass(/* glsl */ `
  uniform sampler2D src; uniform vec3 view; varying vec2 vUv;
  void main() {
    ivec2 size = textureSize(src, 0);
    vec2 p = vec2(gl_FragCoord.x, gl_FragCoord.y) / view.z + view.xy;
    if (p.x >= float(size.x) || p.y >= float(size.y)) { gl_FragColor = vec4(0.2, 0.0, 0.2, 1.0); return; }
    vec3 c = texelFetch(src, ivec2(p.x, float(size.y) - 1.0 - p.y), 0).rgb; c = c / (c + 0.3); gl_FragColor = vec4(pow(c, vec3(1.0 / 2.2)), 1.0); }`, { src: { value: null }, view: { value: new THREE.Vector3(0, 0, 1) } });

// Contact shadows: a screen-space occlusion at half size, from the depth of the main pass. The
// baked light holds the large-scale occlusion (corners, shelf backs); this pass adds the small
// scale that the light map is too coarse for: under chair legs, objects on shelves, books on a
// table. Radius about 0.3 m; 12 taps on a spiral turned per pixel; then a depth-aware blur.
const AO = pass(/* glsl */ `
  uniform sampler2D depthTex; uniform vec2 res; uniform mat4 projInv; uniform float radius; uniform float proj;
  varying vec2 vUv;
  // The view position of one full-size depth texel. The AO image is half size: a texture lookup at
  // the centre of a half-size pixel falls between four depth texels, and the one that it picks
  // changes from column to column; the normals from such positions show stripes.
  vec3 viewAt(ivec2 q) {
    ivec2 sz = textureSize(depthTex, 0);
    q = clamp(q, ivec2(0), sz - 1);
    float d = texelFetch(depthTex, q, 0).x;
    vec2 uv = (vec2(q) + 0.5) / vec2(sz);
    vec4 p = projInv * vec4(uv * 2.0 - 1.0, d * 2.0 - 1.0, 1.0);
    return p.xyz / p.w;
  }
  vec3 viewPos(vec2 uv) {
    return viewAt(ivec2(uv * vec2(textureSize(depthTex, 0))));
  }
  float hash(vec2 p) { vec3 p3 = fract(vec3(p.xyx) * 0.1031); p3 += dot(p3, p3.yzx + 33.33); return fract((p3.x + p3.y) * p3.z); }
  void main() {
    float d0 = texture2D(depthTex, vUv).x;
    if (d0 >= 1.0) { gl_FragColor = vec4(1.0, 1e4, 0.0, 1.0); return; }
    ivec2 c0 = ivec2(vUv * vec2(textureSize(depthTex, 0)));
    vec3 P = viewAt(c0);
    // The normal from the nearer of the two neighbours on each axis, so that it does not bend
    // across the edge of an object.
    vec3 pr = viewAt(c0 + ivec2(1, 0)) - P, pl = P - viewAt(c0 - ivec2(1, 0));
    vec3 pu = viewAt(c0 + ivec2(0, 1)) - P, pd = P - viewAt(c0 - ivec2(0, 1));
    vec3 ddx = abs(pr.z) < abs(pl.z) ? pr : pl;
    vec3 ddy = abs(pu.z) < abs(pd.z) ? pu : pd;
    vec3 N = normalize(cross(ddx, ddy));
    // The radius on screen, in uv units.
    float rs = radius * proj / max(-P.z, 0.1);
    // A 4 × 4 interleaved rotation: the blur removes its pattern better than white noise.
    ivec2 ip = ivec2(gl_FragCoord.xy) % 4;
    float bayer = float((ip.x * 2 + ip.y * 3 + (ip.x * ip.y) % 3 * 5) % 16) / 16.0;
    float ang = bayer * 6.2831853;
    float occ = 0.0;
    const int TAPS = 16;
    for (int i = 0; i < TAPS; i++) {
      float t = (float(i) + 0.5) / float(TAPS);
      float a = ang + float(i) * 2.3999632;
      vec2 off = vec2(cos(a), sin(a)) * t * rs;
      vec3 Q = viewPos(vUv + off * vec2(res.y / res.x, 1.0));
      vec3 v = Q - P;
      float vv = dot(v, v);
      float vn = dot(v, N);
      // An angle bias (about 6 degrees above the tangent plane): a plane seen at a grazing angle,
      // with its normal from the depth buffer, does not occlude itself in bands.
      occ += max(0.0, vn - 0.1 * sqrt(vv) - 0.004 * (-P.z)) / (vv + 0.003) * max(0.0, 1.0 - vv / (radius * radius * 4.0));
    }
    float ao = clamp(1.0 - 3.0 * occ * radius / float(TAPS), 0.0, 1.0);
    // The linear depth goes with the occlusion for the blur: a half float holds it well, while the
    // window depth near 1 would lose most of its bits.
    gl_FragColor = vec4(ao, -P.z, 0.0, 1.0);
  }`, { depthTex: { value: null }, res: { value: new THREE.Vector2() }, projInv: { value: new THREE.Matrix4() }, radius: { value: 0.35 }, proj: { value: 1 } });
AO.mat.extensions = { derivatives: true };

const AO_BLUR = pass(/* glsl */ `
  uniform sampler2D src; uniform vec2 dir; uniform float near; uniform float far;
  varying vec2 vUv;
  float lin(float z) { return z; }
  void main() {
    vec4 c = texture2D(src, vUv);
    float z0 = lin(c.y);
    float sum = c.x, w = 1.0;
    for (int i = 1; i <= 4; i++) {
      for (int s = -1; s <= 1; s += 2) {
        vec4 q = texture2D(src, vUv + dir * float(i * s));
        float wz = exp(-abs(lin(q.y) - z0) / (0.03 * z0)) * (1.0 - float(i) / 5.0);
        sum += q.x * wz;
        w += wz;
      }
    }
    gl_FragColor = vec4(sum / w, c.y, 0.0, 1.0);
  }`, { src: { value: null }, dir: { value: new THREE.Vector2() }, near: { value: 0.05 }, far: { value: 100 } });

const SCHEMES = {
  light: { sky: 'day', skyScale: 1, sunScale: 5, lampsOn: false, bloom: 0.022, viewScale: 1.0, key: 0.38, tint: [1, 1, 1] },
  // Dusk: the sky is far darker than by day (the panorama is graded toward a deep blue), and the
  // lamps light the room.
  dark: { sky: 'dusk', skyScale: 0.05, sunScale: 0, lampsOn: true, bloom: 0.05, viewScale: 14.0, key: 0.18, tint: [0.32, 0.45, 0.85], fill: [0.012, 0.03, 0.09] },
};

export class Look {
  constructor(renderer) {
    this.renderer = renderer;
    this.post = params.get('post') !== '0';
    this.scheme = params.get('scheme') === 'dark' ? 'dark' : 'light';
    this.bakes = new Map();
    this.targets = null;
    this.progress = $status();
    if (params.get('hud') === '0') {
      const s = document.createElement('style');
      s.textContent = '#bar, #help, #crosshair, #hover, #fps, #info { display: none !important; }';
      document.head.appendChild(s);
    }
    this.ready = false;
    if (this.post) {
      renderer.toneMapping = THREE.CustomToneMapping;
    }
  }

  get giOn() { return GI.on && assets.ok; }

  beginScene() {
    giBegin();
    PROPS.list = [];
    resetArt();
  }

  endScene() {
    const out = giEnd();
    out.props = PROPS.list;
    return out;
  }

  // Bakes the light of a scene (once for each scheme) and puts the materials that read it on the
  // meshes. Call it after the scene is built and before the environment map is captured.
  async prepare(ctx) {
    this.ready = false;
    window.__lookReady = false;
    const scheme = SCHEMES[this.scheme];
    ctx.scheme = this.scheme;
    // The glows of the lamps: lit at dusk only.
    for (const g of ctx.bakeInput?.glows ?? []) {
      g.material.color.copy(scheme.lampsOn ? g.on : g.off);
    }
    if (!this.giOn || !ctx.bakeInput) {
      this.ready = true;
      window.__lookReady = true;
      return;
    }
    const sky = await loadSky(scheme.sky);
    sky.split ??= splitSun(sky.hdr);
    // Turns the panorama so that its sun comes from the direction that the scene wants.
    const want = ctx.sun ? new THREE.Vector3().subVectors(ctx.sun.position, ctx.sun.target.position).normalize() : new THREE.Vector3(1, 1, 0).normalize();
    const azWant = Math.atan2(want.z, want.x);
    const s = sky.split.sunDir;
    const azPano = Math.atan2(s.z, s.x);
    const rot = this.scheme === 'light' ? azPano - azWant : (ctx.duskRot ?? 0);
    // The elevation of the sun comes from the scene (the panorama's own sun is low): the window
    // views do not show the sun, so nobody sees the difference.
    const el = Math.asin(Math.max(-1, Math.min(1, want.y)));
    const sunDir = new THREE.Vector3(Math.cos(el) * Math.cos(azWant), Math.sin(el), Math.cos(el) * Math.sin(azWant));
    // Replaces the old sky planes by the window view.
    if (!ctx.viewDone) {
      const view = viewMaterial();
      ctx.group.traverse((o) => {
        if (o.isMesh && o.material?.map?.userData?.isSky) {
          o.material = view;
          o.userData.noBake = true;
          o.castShadow = o.receiveShadow = false;
        }
      });
      ctx.group.add(contactLayer([...propRects(PROPS.list), ...boxRects(LM.boxes ?? [])]));
      ctx.viewDone = true;
    }
    let baked = ctx.bakes?.[this.scheme];
    if (!baked) {
      const lamps = scheme.lampsOn ? (ctx.bakeInput.lamps ?? []).map(resolveLamp) : [];
      const status = this.progress;
      baked = await bake(ctx, this.renderer, {
        // At dusk the light comes from a few small lamps: more noise, so a wider filter.
        filterA: this.scheme === 'dark' ? [3.2, 1.6] : [2.2, 1.2],
        filterB: this.scheme === 'dark' ? [1.4] : [0.8],
        cacheKey: `${ctx.name}|${ctx.count}|${this.scheme}|${rot.toFixed(4)}|${sunDir.toArray().map((v) => v.toFixed(3)).join(',')}`,
        faces: ctx.bakeInput.faces, lamps, portals: ctx.bakeInput.portals, sky: { sky: sky.split.sky, sunDir, sunE: sky.split.sunE }, skyRot: rot,
        skyScale: scheme.skyScale, sunScale: scheme.sunScale,
        texel: ctx.bakeTexel ?? (ctx.name === 'nook' || ctx.name === 'home' ? 0.035 : 0.05),
        onProgress: (f) => { if (status) status.textContent = `Lighting the room… ${Math.round(f * 100)} %`; },
      });
      if (status) status.textContent = '';
      baked.reference = this.reference(baked);
      ctx.bakes ??= {};
      ctx.bakes[this.scheme] = baked;
      console.log('bake', this.scheme, JSON.stringify(baked.stats), 'ref', baked.reference.toFixed(3), 'sun', JSON.stringify(sky.split.sunE), sunDir.toArray().map((v) => v.toFixed(2)).join(','), 'median', sky.split.median.toFixed(3));
      window.__bake = baked.stats;
    }
    BAKE.uBakeAtlas.value = baked.atlas;
    BAKE.uBakeRef.value = baked.reference;
    for (const m of baked.lmMeshes) m.material = Array.isArray(m.material) ? m.material.map((x) => giMaterial(x, 'lm')) : giMaterial(m.material, 'lm');
    for (const m of baked.vMeshes) m.material = Array.isArray(m.material) ? m.material.map((x) => giMaterial(x, 'vtx')) : giMaterial(m.material, 'vtx');
    // The baked light replaces the real-time lights and shadows.
    ctx.group.traverse((o) => { if (o.isLight) o.visible = false; });
    this.renderer.shadowMap.enabled = false;
    // The exposure follows the light of the room: a room at dusk is darker, but readable.
    const key = scheme.key;
    ctx.exposure = (ctx.exposureScale ?? 1) * key / Math.max(1e-3, baked.reference * 0.5 / Math.PI);
    ctx.envTarget = undefined;
    VIEW.rot.value = rot;
    VIEW.map.value = sky.view;
    VIEW.tint.value.setRGB(...scheme.tint);
    VIEW.fill.value.setRGB(...(scheme.fill ?? [0, 0, 0]));
    // The view in the same units as the bake: the panorama's median radiance.
    VIEW.scale.value = 0.75 * (sky.split.median / 0.18) * scheme.skyScale * scheme.viewScale * (ctx.viewScale ?? 1);
    FINAL.mat.uniforms.bloomStrength.value = scheme.bloom;
    FINAL.mat.uniforms.whiteBalance.value.set(...(this.scheme === 'light' ? [1.0, 0.99, 0.97] : [1.0, 0.94, 0.86]));
    this.ready = true;
    window.__lookReady = true;
  }

  // The typical irradiance of the lit surfaces of the light map: the reference of the exposure and
  // of the specular occlusion.
  reference(baked) {
    const W = baked.width, rows = Math.min(baked.layout.height, baked.height);
    const step = Math.max(1, Math.floor(rows / 48));
    const px = new Uint16Array(W * 4);
    const f = THREE.DataUtils.fromHalfFloat;
    const lums = [];
    for (let y = 0; y < rows; y += step) {
      this.renderer.readRenderTargetPixels(baked.target, 0, y, W, 1, px);
      for (let i = 0; i < W; i += 7) {
        const l = 0.2126 * f(px[i * 4]) + 0.7152 * f(px[i * 4 + 1]) + 0.0722 * f(px[i * 4 + 2]);
        if (l > 0) lums.push(l);
      }
    }
    lums.sort((a, b) => a - b);
    // By day the exposure follows the middle of the room. At dusk it follows the lit parts (the
    // pools of the lamps): the rest of the room falls dark, as in a photograph at dusk.
    const pct = this.scheme === 'dark' ? 0.9 : 0.6;
    return lums.length ? lums[Math.floor(lums.length * pct)] : 1;
  }

  contactShadows(camera) {
    const r = this.renderer;
    const { main, aoA, aoB } = this.targets;
    if (FINAL.mat.uniforms.aoStrength.value === 0) {
      FINAL.mat.uniforms.aoTex.value = null;
      return;
    }
    AO.mat.uniforms.depthTex.value = main.depthTexture;
    AO.mat.uniforms.res.value.set(aoA.width, aoA.height);
    AO.mat.uniforms.projInv.value.copy(camera.projectionMatrixInverse);
    // The uv size of one metre at a distance of one metre, vertically.
    AO.mat.uniforms.proj.value = 0.5 / Math.tan((camera.fov * Math.PI) / 360);
    r.setRenderTarget(aoA);
    r.render(AO.scene, ORTHO);
    AO_BLUR.mat.uniforms.near.value = camera.near;
    AO_BLUR.mat.uniforms.far.value = camera.far;
    AO_BLUR.mat.uniforms.src.value = aoA.texture;
    AO_BLUR.mat.uniforms.dir.value.set(1 / aoA.width, 0);
    r.setRenderTarget(aoB);
    r.render(AO_BLUR.scene, ORTHO);
    AO_BLUR.mat.uniforms.src.value = aoB.texture;
    AO_BLUR.mat.uniforms.dir.value.set(0, 1 / aoA.height);
    r.setRenderTarget(aoA);
    r.render(AO_BLUR.scene, ORTHO);
    FINAL.mat.uniforms.aoTex.value = aoA.texture;
  }

  setSize(w, h) {
    if (!this.post) return;
    const dpr = this.renderer.getPixelRatio();
    const W = Math.round(w * dpr), H = Math.round(h * dpr);
    if (this.targets && this.targets.W === W && this.targets.H === H) return;
    this.targets?.list.forEach((t) => t.dispose());
    const main = new THREE.WebGLRenderTarget(W, H, { type: THREE.HalfFloatType, samples: Number(params.get('msaa') ?? 4), depthBuffer: true });
    main.depthTexture = new THREE.DepthTexture(W, H, THREE.UnsignedIntType);
    const aoA = new THREE.WebGLRenderTarget(W >> 1, H >> 1, { type: THREE.HalfFloatType, depthBuffer: false });
    const aoB = new THREE.WebGLRenderTarget(W >> 1, H >> 1, { type: THREE.HalfFloatType, depthBuffer: false });
    main.texture.colorSpace = THREE.LinearSRGBColorSpace;
    // Tone mapping (here: the compression) applies to the screen and to XR targets only.
    main.isXRRenderTarget = true;
    // The bloom starts at a quarter of the size: the first pass reads 4 × 4 pixels with 4 taps.
    const levels = [];
    let lw = W >> 1, lh = H >> 1;
    for (let i = 0; i < 4; i++) {
      lw = Math.max(1, lw >> 1);
      lh = Math.max(1, lh >> 1);
      levels.push(new THREE.WebGLRenderTarget(lw, lh, { type: THREE.HalfFloatType, depthBuffer: false }));
    }
    const ups = levels.slice(0, -1).map((l) => new THREE.WebGLRenderTarget(l.width, l.height, { type: THREE.HalfFloatType, depthBuffer: false }));
    this.targets = { W, H, main, levels, ups, aoA, aoB, list: [main, aoA, aoB, ...levels, ...ups] };
  }

  render(scene, camera) {
    const r = this.renderer;
    if (!this.post) {
      r.render(scene, camera);
      return;
    }
    if (!this.targets) this.setSize(window.innerWidth, window.innerHeight);
    if (params.get('gidebug') === 'atlas' && BAKE.uBakeAtlas.value) {
      ATLAS_VIEW.mat.uniforms.src.value = BAKE.uBakeAtlas.value;
      ATLAS_VIEW.mat.uniforms.view.value.set(...(params.get('atlasview') ?? '0,0,1').split(',').map(Number));
      r.setRenderTarget(null);
      r.render(ATLAS_VIEW.scene, ORTHO);
      return;
    }
    const { main, levels, ups, aoA, aoB } = this.targets;
    r.setRenderTarget(main);
    r.render(scene, camera);
    this.contactShadows(camera);
    if (params.get('bloom') === '0') {
      FINAL.mat.uniforms.scene.value = main.texture;
      FINAL.mat.uniforms.bloom.value = levels[levels.length - 1].texture;
      FINAL.mat.uniforms.res.value.set(main.width, main.height);
      r.setRenderTarget(null);
      r.render(FINAL.scene, ORTHO);
      return;
    }
    // Bloom: a chain of half-size images, then back up.
    let src = main.texture, sw = main.width, sh = main.height;
    const autoClear = r.autoClear;
    r.autoClear = false;
    levels.forEach((t, i) => {
      DOWN.mat.uniforms.src.value = src;
      // The first pass samples between pixels, two pixels apart: 4 taps cover 4 × 4 pixels.
      DOWN.mat.uniforms.texel.value.set((i === 0 ? 1.5 : 1) / sw, (i === 0 ? 1.5 : 1) / sh);
      DOWN.mat.uniforms.prefilter.value = i === 0 ? 1 : 0;
      DOWN.mat.uniforms.threshold.value = 1.0;
      r.setRenderTarget(t);
      r.render(DOWN.scene, ORTHO);
      src = t.texture; sw = t.width; sh = t.height;
    });
    let up = levels[levels.length - 1].texture;
    for (let i = levels.length - 2; i >= 0; i--) {
      UP.mat.uniforms.src.value = up;
      UP.mat.uniforms.base.value = levels[i].texture;
      UP.mat.uniforms.texel.value.set(1 / levels[i + 1].width, 1 / levels[i + 1].height);
      r.setRenderTarget(ups[i]);
      r.render(UP.scene, ORTHO);
      up = ups[i].texture;
    }
    r.autoClear = autoClear;
    FINAL.mat.uniforms.scene.value = main.texture;
    FINAL.mat.uniforms.bloom.value = up;
    FINAL.mat.uniforms.res.value.set(main.width, main.height);
    r.setRenderTarget(null);
    r.render(FINAL.scene, ORTHO);
  }
}

function $status() {
  return document.getElementById('status');
}

// A lamp of the registry (src/furniture.js) in world space.
function resolveLamp(l) {
  let p = l.p;
  if (l.obj) {
    l.obj.updateWorldMatrix(true, false);
    const v = new THREE.Vector3(...l.local).applyMatrix4(l.obj.matrixWorld);
    p = [v.x, v.y, v.z];
  }
  return { p, r: l.r, c: l.c, down: l.down };
}
