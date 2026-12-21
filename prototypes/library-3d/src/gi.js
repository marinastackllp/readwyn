// Baked global illumination. When a scene opens, the GPU path-traces the light of the room once:
// daylight from the sun and the sky through the windows (or the lamps at dusk), with bounces off
// the walls, the floor, the wood, and the books. The result is one texture, the bake atlas:
//
// - A light map for the boxes of the architecture and the bays (src/geometry.js gives each box
//   face a rectangle of the atlas, and the geometry a second set of texture coordinates, `lmUv`).
// - One texel for each vertex of the other static meshes (furniture, plants, models): a vertex
//   bake. Each vertex reads its texel in the vertex shader.
// - Two texels for each book, on its spine at a quarter and at four fifths of its height: the
//   light and the occlusion that the book gets in its place on the shelf.
//
// All texels hold irradiance (light arriving at a surface, before the albedo). A texel is a
// sample: a position and a normal (the G-buffer, made on the CPU). A shader traces rays from each
// sample against a bounding volume hierarchy of the static scene (three-mesh-bvh), in passes:
//
// 1. Indirect light: rays in a cosine-weighted hemisphere. A ray that leaves the building gets the
//    radiance of the sky (an HDR panorama). A ray that hits a surface gets the albedo of that
//    surface times its irradiance of the previous phase (its light map, vertex, or book texel).
// 2. Direct light: one shadow ray to a random point of the sun disk, and one shadow ray to one lamp,
//    chosen in proportion to its contribution.
//
// Three phases give three bounces: each phase reads the denoised result of the phase before. A
// denoiser (an edge-aware wavelet filter that stays inside each face) removes the noise of the
// light map. Nothing of this runs per frame: the materials read the atlas.

import * as THREE from 'three';
import { MeshBVH, MeshBVHUniformStruct, FloatVertexAttributeTexture, BVHShaderGLSL, SAH } from 'three-mesh-bvh';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';
import { LM, FaceRegistry } from './geometry.js';

const params = new URLSearchParams(location.search);
// The bake atlas, shared by every material that reads it (src/look.js, src/books.js).
export const BAKE = { uBakeAtlas: { value: null }, uBakeRef: { value: 1 } };

export const GI = {
  on: params.get('gi') !== '0',
  // The number of passes of each phase (each pass traces 4 indirect rays per texel).
  passes: (params.get('bakepasses') ?? '6,10,40').split(',').map(Number),
};

// Starts the build of a scene: boxes register their light-map faces, lamps their light.
export function beginScene() {
  LM.faces = GI.on ? new FaceRegistry() : null;
  LM.lamps = [];
  LM.glows = [];
  LM.portals = [];
  LM.boxes = [];
}

export function endScene() {
  const out = { faces: LM.faces, lamps: LM.lamps, glows: LM.glows, portals: LM.portals };
  LM.faces = null;
  return out;
}

// --- Static geometry ---

// Replaces each static InstancedMesh of a group (decor, lamps, balusters) by a merged mesh for
// each material, so that each vertex can have its own bake texel.
function flattenInstances(group, skip) {
  const list = [];
  group.traverse((o) => {
    if (o.isInstancedMesh && !skip(o)) list.push(o);
  });
  for (const im of list) {
    const mats = Array.isArray(im.material) ? im.material : [im.material];
    const base = im.geometry.index ? im.geometry.toNonIndexed() : im.geometry;
    const parts = mats.map(() => []);
    const m = new THREE.Matrix4();
    for (let i = 0; i < im.count; i++) {
      im.getMatrixAt(i, m);
      if (m.determinant() === 0) continue;
      const g = base.clone();
      g.applyMatrix4(m);
      if (Array.isArray(im.material) && base.groups.length) {
        base.groups.forEach((gr) => {
          const sub = new THREE.BufferGeometry();
          for (const name of Object.keys(g.attributes)) {
            const a = g.attributes[name];
            sub.setAttribute(name, new THREE.BufferAttribute(a.array.slice(gr.start * a.itemSize, (gr.start + gr.count) * a.itemSize), a.itemSize));
          }
          parts[gr.materialIndex].push(sub);
        });
      } else {
        g.clearGroups();
        parts[0].push(g);
      }
    }
    const parent = im.parent;
    im.updateMatrix();
    parts.forEach((geos, k) => {
      if (!geos.length) return;
      for (const g of geos) for (const name of Object.keys(g.attributes)) if (!['position', 'normal', 'uv'].includes(name)) g.deleteAttribute(name);
      const merged = new THREE.Mesh(mergeGeometries(geos), mats[k]);
      merged.matrix.copy(im.matrix);
      merged.matrix.decompose(merged.position, merged.quaternion, merged.scale);
      merged.castShadow = im.castShadow;
      merged.receiveShadow = true;
      merged.renderOrder = im.renderOrder;
      parent.add(merged);
    });
    parent.remove(im);
    im.geometry.dispose();
  }
}

const isCoarseLevel = (o) => o.parent?.isLOD && o.parent.levels.findIndex((l) => l.object === o) > 0;

// The average colour of a texture, read once from its image.
const avgCache = new WeakMap();
export function textureAverage(tex) {
  if (!tex) return [1, 1, 1];
  if (avgCache.has(tex)) return avgCache.get(tex);
  let out = [0.6, 0.6, 0.6];
  const img = tex.image;
  try {
    const c = document.createElement('canvas');
    c.width = c.height = 16;
    const ctx = c.getContext('2d', { willReadFrequently: true });
    if (img && (img.width || img.data)) {
      if (img.data) {
        // A DataTexture.
        const d = img.data;
        let r = 0, g = 0, b = 0, n = 0;
        const step = Math.max(4, Math.floor(d.length / 4 / 4096) * 4);
        for (let i = 0; i < d.length; i += step) { r += d[i]; g += d[i + 1]; b += d[i + 2]; n++; }
        const s = d instanceof Uint8Array ? 255 : 1;
        out = [r / n / s, g / n / s, b / n / s];
      } else {
        ctx.drawImage(img, 0, 0, 16, 16);
        const d = ctx.getImageData(0, 0, 16, 16).data;
        let r = 0, g = 0, b = 0;
        for (let i = 0; i < d.length; i += 4) { r += d[i]; g += d[i + 1]; b += d[i + 2]; }
        const n = d.length / 4;
        out = [r / n / 255, g / n / 255, b / n / 255];
      }
      if (tex.colorSpace === THREE.SRGBColorSpace) out = out.map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
    }
  } catch (e) { /* keep the default */ }
  avgCache.set(tex, out);
  return out;
}

// The diffuse albedo of a material for the bounce light, in linear RGB.
export function albedoOf(mat) {
  if (mat.userData.albedo) return mat.userData.albedo;
  const c = mat.color ?? new THREE.Color(1, 1, 1);
  const t = mat.userData.tintMap ? [1, 1, 1] : textureAverage(mat.map);
  const metal = mat.metalness ?? 0;
  const k = (1 - metal) + metal * 0.25;
  return [c.r * t[0] * k, c.g * t[1] * k, c.b * t[2] * k].map((v) => Math.min(0.92, v));
}

// --- The cache of baked atlases (IndexedDB). `bakecache=0` turns it off. Bump BAKE_VERSION
// when the bake changes. ---
const BAKE_VERSION = 'v12';
function cacheDb() {
  if (params.get('bakecache') === '0' || typeof indexedDB === 'undefined') return Promise.resolve(null);
  return new Promise((resolve) => {
    try {
      const req = indexedDB.open('library3d-bake', 1);
      req.onupgradeneeded = () => req.result.createObjectStore('atlas');
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => resolve(null);
    } catch { resolve(null); }
  });
}
async function cacheGet(key) {
  const db = await cacheDb();
  if (!db) return null;
  return new Promise((resolve) => {
    const r = db.transaction('atlas').objectStore('atlas').get(key);
    r.onsuccess = () => resolve(r.result ?? null);
    r.onerror = () => resolve(null);
  });
}
async function cachePut(key, data) {
  const db = await cacheDb();
  if (!db) return;
  await new Promise((resolve) => {
    try {
      const tx = db.transaction('atlas', 'readwrite');
      tx.objectStore('atlas').put(data, key);
      tx.oncomplete = tx.onerror = tx.onabort = () => resolve();
    } catch { resolve(); }
  });
}

// --- The bake ---

const VERT = /* glsl */ `
in vec3 position;
void main() { gl_Position = vec4(position.xy, 0.0, 1.0); }
`;

const TRACE_FRAG = /* glsl */ `${params.get('skyconst') ? '#define SKY_CONST' : ''}
precision highp float;
precision highp int;
precision highp usampler2D;
precision highp isampler2D;
precision highp sampler2D;
${BVHShaderGLSL.common_functions}
${BVHShaderGLSL.bvh_struct_definitions}
${BVHShaderGLSL.bvh_ray_functions}
uniform BVH bvh;
uniform sampler2D gPos;
uniform sampler2D gNor;
uniform sampler2D albedoTex;
uniform sampler2D refTex;
uniform sampler2D prevE;
uniform sampler2D accA;
uniform sampler2D accB;
uniform float sampleCount;
uniform uint seed;
uniform sampler2D sky;
uniform float skyRot;
uniform float skyScale;
uniform vec3 sunDir;
uniform vec3 sunE;
uniform float sunCos;
uniform sampler2D lamps;
uniform int lampCount;
uniform vec3 groundAlbedo;
uniform sampler2D portals;
uniform int portalCount;
layout(location = 0) out vec4 outA;
layout(location = 1) out vec4 outB;

uint pcg(uint v) {
  uint state = v * 747796405u + 2891336453u;
  uint word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
  return (word >> 22u) ^ word;
}
uint rngState;
float rand() { rngState = pcg(rngState); return float(rngState) / 4294967296.0; }
// A low-discrepancy sequence (R2) over all the samples of a phase, turned by a fixed random offset
// for each texel (Cranley-Patterson rotation): the samples of one texel spread evenly over the
// square, which removes much of the noise for the same number of rays.
vec2 texelShift;
vec2 r2(uint i) {
  return fract(texelShift + vec2(0.7548776662, 0.5698402910) * float(i));
}

vec3 skyRadiance(vec3 d) {
  float c = cos(skyRot), s = sin(skyRot);
  vec3 r = vec3(c * d.x - s * d.z, d.y, s * d.x + c * d.z);
  vec2 uv = vec2(atan(r.z, r.x) * 0.15915494 + 0.5, asin(clamp(r.y, -1.0, 1.0)) * 0.31830989 + 0.5);
#ifdef SKY_CONST
  return vec3(1.0) * skyScale;
#endif
  return texture(sky, uv).rgb * skyScale;
}

void onb(vec3 n, out vec3 t, out vec3 b) {
  float s = n.z >= 0.0 ? 1.0 : -1.0;
  float a = -1.0 / (s + n.z);
  float k = n.x * n.y * a;
  t = vec3(1.0 + s * n.x * n.x * a, s * k, -s * n.x);
  b = vec3(k, s + n.y * n.y * a, -n.y);
}

// The irradiance of the previous phase at a hit point.
vec3 hitIrradiance(uvec4 fi, vec3 bary) {
  vec4 r0 = texelFetch1D(refTex, fi.x);
  vec4 r1 = texelFetch1D(refTex, fi.y);
  vec4 r2 = texelFetch1D(refTex, fi.z);
  if (r0.x < 0.5) {
    vec2 uv = bary.x * r0.yz + bary.y * r1.yz + bary.z * r2.yz;
    return texture(prevE, uv).rgb;
  }
  return bary.x * texelFetch(prevE, ivec2(r0.yz), 0).rgb + bary.y * texelFetch(prevE, ivec2(r1.yz), 0).rgb + bary.z * texelFetch(prevE, ivec2(r2.yz), 0).rgb;
}

bool occluded(vec3 o, vec3 d, float maxDist) {
  uvec4 fi; vec3 fn; vec3 bc; float side; float dist;
  bool hit = bvhIntersectFirstHit(bvh, o, d, fi, fn, bc, side, dist);
  return hit && dist < maxDist;
}

void main() {
  ivec2 px = ivec2(gl_FragCoord.xy);
  vec4 gp = texelFetch(gPos, px, 0);
  vec4 gn = texelFetch(gNor, px, 0);
  vec4 prevA = texelFetch(accA, px, 0);
  vec4 prevB = texelFetch(accB, px, 0);
  if (dot(gn.xyz, gn.xyz) < 0.5) { outA = vec4(0.0); outB = vec4(0.0); return; }
  uint t0 = pcg(uint(px.x) * 9781u + pcg(uint(px.y) + 7u));
  texelShift = vec2(float(pcg(t0)), float(pcg(t0 + 1u))) / 4294967296.0;
  rngState = pcg(t0 + seed * 26699u);
  vec3 n = normalize(gn.xyz);
  vec3 o = gp.xyz + n * 0.002;
  vec3 t, b;
  onb(n, t, b);
  // Indirect light: 4 cosine-weighted rays.
  vec3 sumL = vec3(0.0);
  float backs = 0.0;
  for (int k = 0; k < 4; k++) {
    vec2 u = r2(uint(sampleCount) * 4u + uint(k));
    float u1 = u.x, u2 = u.y;
    float r = sqrt(u1), phi = 6.2831853 * u2;
    vec3 d = normalize(t * (r * cos(phi)) + b * (r * sin(phi)) + n * sqrt(max(0.0, 1.0 - u1)));
    uvec4 fi; vec3 fn; vec3 bc; float side; float dist;
    bool hit = bvhIntersectFirstHit(bvh, o, d, fi, fn, bc, side, dist);
    if (!hit) {
      // With portals, the light of the sky comes from the portal samples below.
      if (portalCount == 0) sumL += skyRadiance(d);
    } else {
      vec4 a0 = texelFetch1D(albedoTex, fi.x);
      bool twoSided = a0.w > 0.5;
      if (side > 0.0 || twoSided) {
        vec3 alb = bc.x * a0.rgb + bc.y * texelFetch1D(albedoTex, fi.y).rgb + bc.z * texelFetch1D(albedoTex, fi.z).rgb;
        vec3 Lb = alb * 0.31830989 * hitIrradiance(fi, bc);
        // A ray that hits a very bright texel (a firefly) is clamped.
        sumL += Lb * min(1.0, 4.0 / max(1e-4, max(max(Lb.r, Lb.g), Lb.b)));
      } else {
        // A back face: either a seam where two boxes meet, or the inside of a solid (a sample
        // that lies inside another box). Dark either way; the validity tells them apart.
        backs += 1.0;
      }
    }
  }
  vec3 indirect = 3.14159265 * sumL / 4.0;
  // The sky through the windows: points on the openings (portals), chosen in proportion to the
  // solid angle under which each opening appears.
  if (portalCount > 0) {
    float total = 0.0;
    for (int i = 0; i < portalCount; i++) {
      vec3 p0 = texelFetch(portals, ivec2(0, i), 0).xyz, pu = texelFetch(portals, ivec2(1, i), 0).xyz, pv = texelFetch(portals, ivec2(2, i), 0).xyz;
      vec3 cr = cross(pu, pv);
      float A = length(cr);
      vec3 dc = p0 + 0.5 * pu + 0.5 * pv - o;
      float d2 = dot(dc, dc);
      float r = inversesqrt(d2);
      total += A * max(dot(n, dc) * r, 0.05) * max(abs(dot(cr / A, dc)) * r, 0.05) / max(d2, A * 0.3);
    }
    for (int k = 0; k < 2; k++) {
      float pick = rand() * total;
      for (int i = 0; i < portalCount; i++) {
        vec3 p0 = texelFetch(portals, ivec2(0, i), 0).xyz, pu = texelFetch(portals, ivec2(1, i), 0).xyz, pv = texelFetch(portals, ivec2(2, i), 0).xyz;
        vec3 cr = cross(pu, pv);
        float A = length(cr);
        vec3 dc = p0 + 0.5 * pu + 0.5 * pv - o;
        float d2 = dot(dc, dc);
        float r = inversesqrt(d2);
        float w = A * max(dot(n, dc) * r, 0.05) * max(abs(dot(cr / A, dc)) * r, 0.05) / max(d2, A * 0.3);
        pick -= w;
        if (pick <= 0.0 || i == portalCount - 1) {
          vec2 uq = r2(uint(sampleCount) * 2u + uint(k) + 37u);
          vec3 q = p0 + uq.x * pu + uq.y * pv;
          vec3 dq = q - o;
          float dist = length(dq);
          vec3 dir = dq / dist;
          float cs = dot(n, dir);
          float cp = abs(dot(cr / A, dir));
          if (cs > 0.0 && w > 0.0 && !occluded(o, dir, dist - 0.002)) {
            vec3 Ep = skyRadiance(dir) * cs * cp * A / (dist * dist) * total / w * 0.5;
            indirect += Ep * min(1.0, 12.0 / max(1e-4, max(max(Ep.r, Ep.g), Ep.b)));
          }
          break;
        }
      }
    }
  }
  // Direct light: the sun.
  vec3 direct = vec3(0.0);
  if (sunE.x + sunE.y + sunE.z > 0.0) {
    float u1 = rand(), u2 = rand();
    float cosT = mix(1.0, sunCos, u1);
    float sinT = sqrt(max(0.0, 1.0 - cosT * cosT));
    vec3 st, sb;
    onb(sunDir, st, sb);
    vec3 d = normalize(st * (sinT * cos(6.2831853 * u2)) + sb * (sinT * sin(6.2831853 * u2)) + sunDir * cosT);
    float ndl = dot(n, d);
    if (ndl > 0.0 && !occluded(o, d, 1e9)) direct += sunE * ndl;
  }
  // Direct light: one lamp, chosen in proportion to its unshadowed contribution.
  if (lampCount > 0) {
    float total = 0.0;
    for (int i = 0; i < lampCount; i++) {
      vec4 lp = texelFetch(lamps, ivec2(0, i), 0);
      vec4 lc = texelFetch(lamps, ivec2(1, i), 0);
      vec3 dl = lp.xyz - o;
      float d2 = max(dot(dl, dl), lp.w * lp.w);
      float c = max(0.05, dot(n, dl) * inversesqrt(d2));
      total += (lc.r + lc.g + lc.b) * c / d2;
    }
    float pick = rand() * total;
    for (int i = 0; i < lampCount; i++) {
      vec4 lp = texelFetch(lamps, ivec2(0, i), 0);
      vec4 lc = texelFetch(lamps, ivec2(1, i), 0);
      vec3 dl = lp.xyz - o;
      float d2 = max(dot(dl, dl), lp.w * lp.w);
      float c = max(0.05, dot(n, dl) * inversesqrt(d2));
      float w = (lc.r + lc.g + lc.b) * c / d2;
      pick -= w;
      if (pick <= 0.0 || i == lampCount - 1) {
        // A random point of the bulb.
        float z = rand() * 2.0 - 1.0, ph = rand() * 6.2831853;
        vec3 q = lp.xyz + lp.w * vec3(sqrt(1.0 - z * z) * cos(ph), z, sqrt(1.0 - z * z) * sin(ph)) * 0.8;
        vec3 dq = q - o;
        float dist = length(dq);
        vec3 dir = dq / dist;
        float ndl = dot(n, dir);
        // lc.w > 0.5: a lamp under a shade that lets light out only downward (cosine lobe). dir
        // points from the surface to the lamp: a surface below the lamp has dir.y > 0.
        float lobe = lc.w > 0.5 ? max(0.0, dir.y) * 2.0 + 0.04 : 1.0;
        if (ndl > 0.0 && w > 0.0 && !occluded(o, dir, dist - lp.w)) {
          vec3 e = lc.rgb * lobe * ndl / max(dist * dist, lp.w * lp.w);
          direct += e * total / w;
        }
        break;
      }
    }
  }
  if (any(isnan(indirect)) || any(isinf(indirect))) indirect = vec3(0.0);
  if (any(isnan(direct)) || any(isinf(direct))) direct = vec3(0.0);
  float valid = 1.0 - backs / 4.0;
  float k = 1.0 / (sampleCount + 1.0);
  outA = vec4(mix(prevA.rgb, indirect, k), mix(prevA.a, valid, k));
  outB = vec4(mix(prevB.rgb, direct, k), mix(prevB.a, valid, k));
}
`;

// A Gaussian blur inside the light map, one direction at a time: it mixes only texels of the same
// face, weighted by their validity (a texel inside a solid has none). Dense taps: a sparse
// (à-trous) filter leaves a comb of stripes near the edges of a face.
const FILTER_FRAG = /* glsl */ `
precision highp float;
uniform sampler2D src;
uniform sampler2D gPos;
uniform sampler2D gNor;
uniform ivec2 dir;
uniform float sigma;
uniform float lumSigma;
out vec4 outC;
void main() {
  ivec2 px = ivec2(gl_FragCoord.xy);
  vec4 c0 = texelFetch(src, px, 0);
  vec4 g0 = texelFetch(gPos, px, 0);
  vec4 n0 = texelFetch(gNor, px, 0);
  // Vertex and book samples, unused texels, and texels inside a solid stay as they are.
  if (n0.w > 0.5 || dot(n0.xyz, n0.xyz) < 0.5 || c0.a < 0.5) { outC = c0; return; }
  float l0 = dot(c0.rgb, vec3(0.2126, 0.7152, 0.0722));
  vec3 sum = c0.rgb;
  float wsum = 1.0;
  ivec2 size = textureSize(src, 0);
  int R = int(ceil(sigma * 2.5));
  // Walks out from the texel in both directions and stops at the edge of the face or at a texel
  // inside a solid, so that light never crosses a wall that cuts a face (the outside part of a
  // face that runs on beyond a wall is often in full sun).
  for (int side = -1; side <= 1; side += 2) {
    for (int k = 1; k <= 8; k++) {
      if (k > R) break;
      ivec2 q = px + dir * k * side;
      if (q.x < 0 || q.y < 0 || q.x >= size.x || q.y >= size.y) break;
      if (texelFetch(gPos, q, 0).w != g0.w) break;
      vec4 c = texelFetch(src, q, 0);
      if (c.a < 0.5) break;
      float w = exp(-float(k * k) / (2.0 * sigma * sigma));
      if (lumSigma > 0.0) {
        float l = dot(c.rgb, vec3(0.2126, 0.7152, 0.0722));
        w *= exp(-abs(l - l0) / (lumSigma * (l0 + l + 0.02)));
      }
      sum += c.rgb * w;
      wsum += w;
    }
  }
  outC = vec4(sum / wsum, c0.a);
}
`;

const ADD_FRAG = /* glsl */ `
precision highp float;
uniform sampler2D a;
uniform sampler2D b;
out vec4 outC;
void main() {
  ivec2 px = ivec2(gl_FragCoord.xy);
  outC = vec4(texelFetch(a, px, 0).rgb + texelFetch(b, px, 0).rgb, 1.0);
}
`;

function fullscreen(frag, uniforms) {
  const geo = new THREE.BufferGeometry();
  geo.setAttribute('position', new THREE.Float32BufferAttribute([-1, -1, 0, 3, -1, 0, -1, 3, 0], 3));
  const mat = new THREE.RawShaderMaterial({ vertexShader: VERT, fragmentShader: frag, uniforms, glslVersion: THREE.GLSL3, depthTest: false, depthWrite: false });
  const mesh = new THREE.Mesh(geo, mat);
  mesh.frustumCulled = false;
  const scene = new THREE.Scene();
  scene.add(mesh);
  return { scene, mesh, mat };
}

const camera = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);

function floatTarget(w, h, { count = 1, half = false, linear = false } = {}) {
  return new THREE.WebGLRenderTarget(w, h, {
    count, type: half ? THREE.HalfFloatType : THREE.FloatType, format: THREE.RGBAFormat,
    minFilter: linear ? THREE.LinearFilter : THREE.NearestFilter, magFilter: linear ? THREE.LinearFilter : THREE.NearestFilter,
    depthBuffer: false, generateMipmaps: false,
  });
}

// Sky: an equirectangular HDR panorama. Returns the sky without the sun (for the bake), the
// direction of the sun, and its irradiance at normal incidence.
export function splitSun(texture, { threshold = 40 } = {}) {
  const img = texture.image;
  const W = img.width, H = img.height;
  const src = img.data;
  const toF = src instanceof Uint16Array ? THREE.DataUtils.fromHalfFloat : (v) => v;
  const out = new Float32Array(W * H * 4);
  const lum = new Float32Array(W * H);
  for (let i = 0; i < W * H; i++) {
    const r = toF(src[i * 4]), g = toF(src[i * 4 + 1]), b = toF(src[i * 4 + 2]);
    out[i * 4] = r; out[i * 4 + 1] = g; out[i * 4 + 2] = b; out[i * 4 + 3] = 1;
    lum[i] = 0.2126 * r + 0.7152 * g + 0.0722 * b;
  }
  const sorted = Float32Array.from(lum).sort();
  const median = sorted[Math.floor(sorted.length * 0.5)];
  const cut = Math.max(median * threshold, sorted[Math.floor(sorted.length * 0.9995)]);
  const E = [0, 0, 0];
  const dir = new THREE.Vector3();
  let wsum = 0;
  const flip = texture.flipY;
  for (let y = 0; y < H; y++) {
    // Row y of the data is at the top of the image when the texture is flipped on upload.
    const v = flip ? 1 - (y + 0.5) / H : (y + 0.5) / H;
    const lat = (v - 0.5) * Math.PI;
    const omega = (2 * Math.PI / W) * (Math.PI / H) * Math.cos(lat);
    for (let x = 0; x < W; x++) {
      const i = y * W + x;
      if (lum[i] <= cut) continue;
      const k = cut / lum[i];
      const lon = ((x + 0.5) / W - 0.5) * 2 * Math.PI;
      for (let c = 0; c < 3; c++) {
        E[c] += out[i * 4 + c] * (1 - k) * omega;
        out[i * 4 + c] *= k;
      }
      const w = lum[i] * omega;
      dir.x += Math.cos(lat) * Math.cos(lon) * w;
      dir.y += Math.sin(lat) * w;
      dir.z += Math.cos(lat) * Math.sin(lon) * w;
      wsum += w;
    }
  }
  const tex = new THREE.DataTexture(out, W, H, THREE.RGBAFormat, THREE.FloatType);
  tex.flipY = false;
  // The data rows run from the bottom (v = 0) when flipY was false; with a flipped source, the
  // rows of `out` follow the source rows, so the texture must be flipped in the same way.
  if (flip) {
    const rows = new Float32Array(out.length);
    for (let y = 0; y < H; y++) rows.set(out.subarray(y * W * 4, (y + 1) * W * 4), (H - 1 - y) * W * 4);
    tex.image.data = rows;
  }
  tex.wrapS = THREE.RepeatWrapping;
  tex.minFilter = tex.magFilter = THREE.LinearFilter;
  tex.needsUpdate = true;
  if (wsum > 0) dir.normalize();
  return { sky: tex, sunDir: dir, sunE: E, median };
}

// Bakes the light of a scene. `sky` is {sky, sunDir, sunE} (sunDir rotated already), `skyRot`
// turns the panorama about the vertical axis. Returns the atlas and a dispose function.
export async function bake(ctx, renderer, { filterA = [2.2, 1.2], filterB = [0.8], cacheKey = null, faces, lamps = [], portals = null, sky, skyRot = 0, skyScale = 1, sunScale = 1, onProgress = () => {}, texel = 0.04 }) {
  const t0 = performance.now();
  const group = ctx.group;
  const bookGroup = ctx.bookSet?.group;
  const isBook = (o) => { for (let p = o; p; p = p.parent) if (p === bookGroup) return true; return false; };
  flattenInstances(group, isBook);
  group.updateMatrixWorld(true);

  // The meshes of the bake.
  const lmMeshes = [], vMeshes = [];
  group.traverse((o) => {
    if (!o.isMesh || isBook(o) || o.userData.noBake) return;
    const mats = Array.isArray(o.material) ? o.material : [o.material];
    if (mats.every((m) => !m.visible || m.isMeshBasicMaterial || m.isShaderMaterial || m.isRawShaderMaterial)) return;
    if (o.geometry.attributes.lmFace) lmMeshes.push(o);
    else vMeshes.push(o);
  });

  const W = 2048;
  const faceList = faces?.list ?? [];
  const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
  const len = (v) => Math.hypot(v[0], v[1], v[2]);
  const pv = new THREE.Vector3(), nv = new THREE.Vector3();

  // --- Vertex samples, deduplicated by position and normal within each mesh. ---
  const vSamples = [];
  const vMap = [];
  for (const m of vMeshes) {
    let g = m.geometry;
    if (g.userData.bakeOwner && g.userData.bakeOwner !== m) {
      g = g.clone();
      m.geometry = g;
    }
    g.userData.bakeOwner = m;
    const pos = g.attributes.position, nor = g.attributes.normal;
    const nm = new THREE.Matrix3().getNormalMatrix(m.matrixWorld);
    if (!g.boundingSphere) g.computeBoundingSphere();
    const scale = m.matrixWorld.getMaxScaleOnAxis();
    // About 2,000 samples at most for one mesh.
    // A large mesh (a plant, or the merged furniture of a hall) shares one sample among the
    // vertices of a cell of 1.5 cm with about the same normal; a larger cell would join parts
    // that touch (the top of a leg and the seat above it).
    const cell = pos.count > 20000 ? 0.015 : 0.002;
    const nq = pos.count > 20000 ? 4 : 8;
    const keyMap = new Map();
    const idx = new Int32Array(pos.count);
    for (let i = 0; i < pos.count; i++) {
      pv.fromBufferAttribute(pos, i).applyMatrix4(m.matrixWorld);
      if (nor) nv.fromBufferAttribute(nor, i).applyMatrix3(nm).normalize();
      else nv.set(0, 1, 0);
      const key = `${Math.round(pv.x / cell)},${Math.round(pv.y / cell)},${Math.round(pv.z / cell)},${Math.round(nv.x * nq)},${Math.round(nv.y * nq)},${Math.round(nv.z * nq)}`;
      let s = keyMap.get(key);
      if (s === undefined) {
        s = vSamples.length;
        vSamples.push([pv.x, pv.y, pv.z, nv.x, nv.y, nv.z]);
        keyMap.set(key, s);
      }
      idx[i] = s;
    }
    vMap.push(idx);
  }
  const bs = ctx.bookSet;
  const nBooks = bs ? bs.count : 0;

  // --- The BVH of the static scene. Each vertex has an albedo and a source of its irradiance:
  // [0, face, s, t] (a light-map face), [1, sample] (a vertex sample), or [2, book] (a book). ---
  const geos = [];
  const pushGeo = (geo, albedo, src, twoSided) => {
    const n = geo.attributes.position.count;
    const al = new Float32Array(n * 4);
    for (let i = 0; i < n; i++) al.set([albedo[0], albedo[1], albedo[2], twoSided ? 1 : 0], i * 4);
    const g = new THREE.BufferGeometry();
    g.setAttribute('position', geo.attributes.position);
    g.setAttribute('albedo', new THREE.BufferAttribute(al, 4));
    g.setAttribute('ref', new THREE.BufferAttribute(src, 4));
    geos.push(g);
  };
  const forEachGroup = (m, fn) => {
    const g = m.geometry;
    const mats = Array.isArray(m.material) ? m.material : [m.material];
    const groups = Array.isArray(m.material) && g.groups.length ? g.groups : [{ start: 0, count: g.index ? g.index.count : g.attributes.position.count, materialIndex: 0 }];
    for (const gr of groups) {
      const mat = mats[gr.materialIndex];
      if (!mat || !mat.visible || mat.isMeshBasicMaterial || mat.isShaderMaterial) continue;
      fn(gr, mat);
    }
  };
  // World positions and the given attributes for the triangles of one group, non-indexed.
  const triangles = (m, gr, attrs) => {
    const g = m.geometry;
    const index = g.index;
    const pos = g.attributes.position;
    const out = new Float32Array(gr.count * 3);
    const outs = attrs.map(([, size]) => new Float32Array(gr.count * size));
    for (let k = 0; k < gr.count; k++) {
      const vi = index ? index.getX(gr.start + k) : gr.start + k;
      pv.fromBufferAttribute(pos, vi).applyMatrix4(m.matrixWorld);
      out.set([pv.x, pv.y, pv.z], k * 3);
      attrs.forEach(([fn, size], a) => outs[a].set(fn(vi), k * size));
    }
    const geo = new THREE.BufferGeometry();
    geo.setAttribute('position', new THREE.BufferAttribute(out, 3));
    return { geo, outs };
  };
  for (const m of lmMeshes) {
    if (isCoarseLevel(m)) continue;
    const g = m.geometry;
    const fa = g.attributes.lmFace, st = g.attributes.lmST, col = g.attributes.color;
    forEachGroup(m, (gr, mat) => {
      const alb = albedoOf(mat);
      const { geo, outs } = triangles(m, gr, [[(vi) => [0, fa.getX(vi), st.getX(vi), st.getY(vi)], 4], [(vi) => (col ? [col.getX(vi)] : [1]), 1]]);
      const tone = outs[1].reduce((s, v) => s + v, 0) / Math.max(1, outs[1].length);
      pushGeo(geo, alb.map((v) => v * tone), outs[0], mat.side === THREE.DoubleSide);
    });
  }
  vMeshes.forEach((m, k) => {
    const idx = vMap[k];
    forEachGroup(m, (gr, mat) => {
      const { geo, outs } = triangles(m, gr, [[(vi) => [1, idx[vi], 0, 0], 4]]);
      pushGeo(geo, albedoOf(mat), outs[0], mat.side === THREE.DoubleSide);
    });
  });
  // The books as blocks: one box for each run of books on a shelf.
  if (bs) {
    const runs = new Map();
    bs.placements.forEach((p, i) => {
      if (!runs.has(p.shelf)) runs.set(p.shelf, []);
      runs.get(p.shelf).push(i);
    });
    const blockGeo = new THREE.BoxGeometry(1, 1, 1).toNonIndexed();
    for (const [shelf, list] of runs) {
      list.sort((a, b) => bs.placements[a].x - bs.placements[b].x);
      let start = 0;
      for (let k = 1; k <= list.length; k++) {
        const prev = bs.placements[list[k - 1]];
        const cur = k < list.length ? bs.placements[list[k]] : null;
        if (cur && cur.x - cur.book.w / 2 - (prev.x + prev.book.w / 2) < 0.03) continue;
        const ids = list.slice(start, k);
        start = k;
        const ps = ids.map((i) => bs.placements[i]);
        const x0 = Math.min(...ps.map((p) => p.x - p.book.w / 2));
        const x1 = Math.max(...ps.map((p) => p.x + p.book.w / 2));
        const hs = ps.map((p) => p.book.h).sort((a, b) => a - b);
        const ds = ps.map((p) => p.book.d).sort((a, b) => a - b);
        const h = hs[Math.floor(hs.length / 2)] * 0.96, d = ds[Math.floor(ds.length / 2)];
        const inset = ps[0].inset ?? 0.012;
        const local = new THREE.Matrix4().compose(new THREE.Vector3((x0 + x1) / 2, shelf.y + h / 2, -inset - d / 2), new THREE.Quaternion(), new THREE.Vector3(x1 - x0, h, d));
        const world = new THREE.Matrix4().multiplyMatrices(shelf.bay.matrix, local);
        const g = blockGeo.clone();
        g.applyMatrix4(world);
        const mid = ids[Math.floor(ids.length / 2)];
        const src = new Float32Array(g.attributes.position.count * 4);
        for (let i = 0; i < g.attributes.position.count; i++) src.set([2, mid, 0, 0], i * 4);
        const tone = 0.22;
        pushGeo(g, [tone, tone * 0.92, tone * 0.85], src, false);
      }
    }
  }
  const bvhGeo = mergeGeometries(geos);
  const tBvh0 = performance.now();
  const bvh = new MeshBVH(bvhGeo, { strategy: SAH, maxLeafTris: 4 });
  const tBvh = performance.now() - tBvh0;

  // --- Faces that need no light: inside a solid, or outside the building. Rays from a few points
  // of each face tell: a face is dead when every point sees only back faces or only the sky. ---
  const tCull0 = performance.now();
  const ray = new THREE.Ray();
  const dirs = [];
  for (let k = 0; k < 10; k++) {
    const u = (k + 0.5) / 10, phi = k * 2.39996;
    const r = Math.sqrt(u);
    dirs.push([r * Math.cos(phi), r * Math.sin(phi), Math.sqrt(1 - u)]);
  }
  const dead = new Uint8Array(faceList.length);
  // A grid of 4 × 4 points: a long face that is mostly inside a wall (the soffit of a window
  // whose box runs along the whole wall) stays alive if one point sees the room.
  const pts = [[0.5, 0.5]];
  for (const a of [0.125, 0.375, 0.625, 0.875]) for (const b of [0.125, 0.375, 0.625, 0.875]) pts.push([a, b]);
  const ta = new THREE.Vector3(), tb = new THREE.Vector3(), nn = new THREE.Vector3();
  if (!params.has('nocull')) {
    faceList.forEach((f, i) => {
      nn.set(...f.n);
      ta.set(...sub(f.p10, f.p00)).normalize();
      tb.crossVectors(nn, ta);
      let alive = false;
      for (const [s, t] of pts) {
        let backs = 0, misses = 0;
        for (let c = 0; c < 3; c++) pv.setComponent(c, (1 - s) * (1 - t) * f.p00[c] + s * (1 - t) * f.p10[c] + (1 - s) * t * f.p01[c] + s * t * f.p11[c]);
        pv.addScaledVector(nn, 0.003);
        for (const [dx, dy, dz] of dirs) {
          ray.origin.copy(pv);
          ray.direction.set(0, 0, 0).addScaledVector(ta, dx).addScaledVector(tb, dy).addScaledVector(nn, dz).normalize();
          const hit = bvh.raycastFirst(ray, THREE.DoubleSide);
          if (!hit) misses++;
          else if (hit.face.normal.dot(ray.direction) > 0) backs++;
        }
        if (backs < dirs.length * 0.9 && misses < dirs.length * 0.95) { alive = true; break; }
      }
      dead[i] = alive ? 0 : 1;
    });
  }
  const tCull = performance.now() - tCull0;

  // --- Atlas layout ---
  const extra = vSamples.length + nBooks * 2;
  const extraRows = Math.ceil(extra / W) + 1;
  // Chooses the texel size so that the faces fit. The first row starts after a dead texel at (0, 0).
  let size = texel;
  let layout;
  for (let attempt = 0; attempt < 30; attempt++) {
    layout = packFaces(faceList, size, W, dead);
    if (layout.height + extraRows <= W) break;
    size *= 1.12;
  }
  const H = Math.min(W, Math.max(64, layout.height + extraRows));
  const N = W * H;
  const gpos = new Float32Array(N * 4);
  const gnor = new Float32Array(N * 4);
  // Light-map texels.
  for (let f = 0; f < faceList.length; f++) {
    const face = faceList[f];
    const r = layout.rects[f];
    if (!r) continue;
    const ea = sub(face.p10, face.p00), eb = sub(face.p01, face.p00);
    const la = len(ea), lb = len(eb);
    const ia = Math.min(0.25, 0.002 / Math.max(la, 1e-4)), ib = Math.min(0.25, 0.002 / Math.max(lb, 1e-4));
    for (let gy = 0; gy < r.ny + 2; gy++) {
      const j = Math.min(r.ny - 1, Math.max(0, gy - 1));
      const t = ib + (1 - 2 * ib) * (r.ny > 1 ? j / (r.ny - 1) : 0.5);
      for (let gx = 0; gx < r.nx + 2; gx++) {
        const i = Math.min(r.nx - 1, Math.max(0, gx - 1));
        const s = ia + (1 - 2 * ia) * (r.nx > 1 ? i / (r.nx - 1) : 0.5);
        const k = ((r.y + gy) * W + r.x + gx) * 4;
        for (let c = 0; c < 3; c++) {
          gpos[k + c] = (1 - s) * (1 - t) * face.p00[c] + s * (1 - t) * face.p10[c] + (1 - s) * t * face.p01[c] + s * t * face.p11[c];
          gnor[k + c] = face.n[c];
        }
        gpos[k + 3] = f;
        gnor[k + 3] = 0;
      }
    }
  }
  // Vertex and book texels, after the faces.
  let cursor = (layout.height + 1) * W;
  const texelOf = (k) => [k % W, Math.floor(k / W)];
  const vBase = cursor;
  vSamples.forEach((s, k) => {
    const o = (vBase + k) * 4;
    gpos.set([s[0], s[1], s[2], -1 - k], o);
    gnor.set([s[3], s[4], s[5], 1], o);
  });
  cursor += vSamples.length;
  const bookBase = cursor;
  if (bs) {
    const m = new THREE.Matrix4();
    const p = new THREE.Vector3();
    for (let i = 0; i < nBooks; i++) {
      const pl = bs.placements[i];
      const nrm = pl.bay.normal;
      m.copy(bs.matrices[i]);
      for (let h = 0; h < 2; h++) {
        // On the spine, but at least at the front of the shelf, so that a book that stands back
        // does not sample inside the block of its neighbours.
        p.set(0, h ? 0.3 : -0.25, 0.5).applyMatrix4(m);
        const front = pl.bay.normal.dot(new THREE.Vector3().subVectors(pl.bay.origin, p));
        p.addScaledVector(nrm, Math.max(0, front) + 0.004);
        const o = (bookBase + i * 2 + h) * 4;
        gpos.set([p.x, p.y, p.z, -1e6 - i], o);
        gnor.set([nrm.x, nrm.y, nrm.z, 1], o);
      }
    }
  }
  // The light-map coordinates of a face point; a dead face reads the dead texel (0, 0).
  const lmUvOf = (f, s, t, out, o) => {
    const r = layout.rects[f];
    if (f < 0 || !r) { out[o] = 0.5 / W; out[o + 1] = 0.5 / H; return; }
    out[o] = (r.x + 1 + s * (r.nx - 1) + 0.5) / W;
    out[o + 1] = (r.y + 1 + t * (r.ny - 1) + 0.5) / H;
  };
  for (const m of lmMeshes) {
    const g = m.geometry;
    const fa = g.attributes.lmFace, st = g.attributes.lmST;
    const uv2 = new Float32Array(fa.count * 2);
    for (let i = 0; i < fa.count; i++) lmUvOf(fa.getX(i), st.getX(i), st.getY(i), uv2, i * 2);
    g.setAttribute('lmUv', new THREE.BufferAttribute(uv2, 2));
  }
  vMeshes.forEach((m, k) => {
    const idx = vMap[k];
    const a = new Float32Array(idx.length * 2);
    for (let i = 0; i < idx.length; i++) {
      const [x, y] = texelOf(vBase + idx[i]);
      a[i * 2] = x;
      a[i * 2 + 1] = y;
    }
    m.geometry.setAttribute('bakeTexel', new THREE.BufferAttribute(a, 2));
  });
  if (bs) {
    const a = new Float32Array(nBooks * 4);
    for (let i = 0; i < nBooks; i++) {
      const [x0, y0] = texelOf(bookBase + i * 2);
      const [x1, y1] = texelOf(bookBase + i * 2 + 1);
      a.set([x0, y0, x1, y1], i * 4);
    }
    bs.mesh.geometry.setAttribute('aBake', new THREE.InstancedBufferAttribute(a, 4));
  }
  // The irradiance lookups of the BVH vertices, now that the atlas is laid out.
  {
    const ref = bvhGeo.attributes.ref.array;
    const tmp = [0, 0];
    for (let i = 0; i < ref.length; i += 4) {
      const kind = ref[i];
      if (kind === 0) {
        lmUvOf(ref[i + 1], ref[i + 2], ref[i + 3], tmp, 0);
        ref[i + 1] = tmp[0];
        ref[i + 2] = tmp[1];
      } else {
        const [x, y] = texelOf(kind === 1 ? vBase + ref[i + 1] : bookBase + ref[i + 1] * 2);
        ref[i] = 1;
        ref[i + 1] = x;
        ref[i + 2] = y;
      }
      ref[i + 3] = 0;
    }
  }
  const bvhStruct = new MeshBVHUniformStruct();
  bvhStruct.updateFrom(bvh);
  const albedoTex = new FloatVertexAttributeTexture();
  albedoTex.updateFrom(bvhGeo.attributes.albedo);
  const refTex = new FloatVertexAttributeTexture();
  refTex.updateFrom(bvhGeo.attributes.ref);

  // --- The cache: an atlas baked before for the same scene, scheme, and layout (IndexedDB) ---
  // A fingerprint of the geometry, so that a change of a scene never reads a stale bake.
  let fp = 0;
  faceList.forEach((f, i) => { fp = (fp + (f.p00[0] * 3.1 + f.p00[1] * 5.7 + f.p00[2] * 7.3 + f.p11[0] * 1.3 + f.p11[2] * 2.9) * ((i % 97) + 1)) % 1e9; });
  vSamples.forEach((v, i) => { fp = (fp + (v[0] * 3.1 + v[1] * 5.7 + v[2] * 7.3) * ((i % 89) + 1)) % 1e9; });
  const key = cacheKey ? `${BAKE_VERSION}|${cacheKey}|${fp.toFixed(3)}|${bs?.books[0]?.id ?? ''}|${W}x${H}|${faceList.length - dead.reduce((x, y) => x + y, 0)}|${vSamples.length}|${nBooks}|${GI.passes.join(',')}` : null;
  const cached = key ? await cacheGet(key) : null;
  if (cached) {
    const target = floatTarget(W, H, { half: true, linear: true });
    const tex = new THREE.DataTexture(cached, W, H, THREE.RGBAFormat, THREE.HalfFloatType);
    tex.needsUpdate = true;
    const copy = fullscreen(ADD_FRAG, { a: { value: tex }, b: { value: tex } });
    copy.mat.fragmentShader = copy.mat.fragmentShader.replace('texelFetch(a, px, 0).rgb + texelFetch(b, px, 0).rgb', 'texelFetch(a, px, 0).rgb');
    const prevT = renderer.getRenderTarget();
    renderer.setRenderTarget(target);
    renderer.render(copy.scene, camera);
    renderer.setRenderTarget(prevT);
    tex.dispose();
    copy.mat.dispose();
    bvhGeo.dispose();
    const stats = { ms: Math.round(performance.now() - t0), cached: true, atlas: [W, H], texel: +size.toFixed(4), faces: faceList.length, vertexSamples: vSamples.length, books: nBooks };
    return { atlas: target.texture, target, width: W, height: H, stats, layout, faceList, lmMeshes, vMeshes };
  }

  // --- GPU resources ---
  const gPosTex = new THREE.DataTexture(gpos.subarray(0, N * 4), W, H, THREE.RGBAFormat, THREE.FloatType);
  const gNorTex = new THREE.DataTexture(gnor.subarray(0, N * 4), W, H, THREE.RGBAFormat, THREE.FloatType);
  for (const t of [gPosTex, gNorTex]) { t.needsUpdate = true; t.minFilter = t.magFilter = THREE.NearestFilter; }
  const lampData = new Float32Array(Math.max(1, lamps.length) * 2 * 4);
  lamps.forEach((l, i) => {
    lampData.set([l.p[0], l.p[1], l.p[2], l.r], (i * 2) * 4);
    lampData.set([l.c[0], l.c[1], l.c[2], l.down ? 1 : 0], (i * 2 + 1) * 4);
  });
  const lampTex = new THREE.DataTexture(lampData, 2, Math.max(1, lamps.length), THREE.RGBAFormat, THREE.FloatType);
  lampTex.needsUpdate = true;
  const portalList = portals ?? [];
  const portalData = new Float32Array(Math.max(1, portalList.length) * 3 * 4);
  portalList.forEach((p, i) => {
    portalData.set([...p.p, 0], (i * 3) * 4);
    portalData.set([...p.u, 0], (i * 3 + 1) * 4);
    portalData.set([...p.v, 0], (i * 3 + 2) * 4);
  });
  const portalTex = new THREE.DataTexture(portalData, 3, Math.max(1, portalList.length), THREE.RGBAFormat, THREE.FloatType);
  portalTex.needsUpdate = true;

  const acc = [floatTarget(W, H, { count: 2 }), floatTarget(W, H, { count: 2 })];
  const work = [floatTarget(W, H, { half: true }), floatTarget(W, H, { half: true })];
  const dA = floatTarget(W, H, { half: true });
  const dB = floatTarget(W, H, { half: true });
  const finals = [floatTarget(W, H, { half: true, linear: true }), floatTarget(W, H, { half: true, linear: true })];

  const sunE = sky?.sunE ?? [0, 0, 0];
  const trace = fullscreen(TRACE_FRAG, {
    bvh: { value: bvhStruct },
    gPos: { value: gPosTex }, gNor: { value: gNorTex },
    albedoTex: { value: albedoTex }, refTex: { value: refTex },
    prevE: { value: null }, accA: { value: null }, accB: { value: null },
    sampleCount: { value: 0 }, seed: { value: 0 },
    sky: { value: sky?.sky ?? null }, skyRot: { value: skyRot }, skyScale: { value: skyScale },
    sunDir: { value: sky?.sunDir ?? new THREE.Vector3(0, 1, 0) },
    sunE: { value: new THREE.Vector3(...sunE).multiplyScalar(sunScale) },
    sunCos: { value: Math.cos(0.0075) },
    lamps: { value: lampTex }, lampCount: { value: lamps.length },
    portals: { value: portalTex }, portalCount: { value: portalList.length },
    groundAlbedo: { value: new THREE.Vector3(0.2, 0.2, 0.2) },
  });
  const filter = fullscreen(FILTER_FRAG, { src: { value: null }, gPos: { value: gPosTex }, gNor: { value: gNorTex }, dir: { value: new THREE.Vector2(1, 0) }, sigma: { value: 1 }, lumSigma: { value: 0 } });
  const add = fullscreen(ADD_FRAG, { a: { value: null }, b: { value: null } });

  const prevState = { target: renderer.getRenderTarget(), autoClear: renderer.autoClear, shadow: renderer.shadowMap.autoUpdate, scissorTest: renderer.getScissorTest() };
  renderer.shadowMap.autoUpdate = false;
  renderer.autoClear = false;
  const draw = (pass, target) => {
    renderer.setRenderTarget(target);
    renderer.render(pass.scene, camera);
  };
  // Clears a target to zero.
  const clear = (target) => {
    renderer.setRenderTarget(target);
    renderer.setClearColor(0x000000, 0);
    renderer.clear(true, false, false);
  };
  // Blurs `src` into `out`: one horizontal and one vertical pass for each sigma.
  const filterChain = (src, out, sigmas, lumSigma) => {
    if (params.has('nofilter')) sigmas = [0.01];
    let s = src;
    const passes = sigmas.flatMap((sg) => [[1, 0, sg], [0, 1, sg]]);
    passes.forEach(([dx, dy, sg], k) => {
      const dst = k === passes.length - 1 ? out : work[k % 2];
      filter.mat.uniforms.src.value = s;
      filter.mat.uniforms.dir.value.set(dx, dy);
      filter.mat.uniforms.sigma.value = sg;
      filter.mat.uniforms.lumSigma.value = lumSigma;
      draw(filter, dst);
      s = dst.texture;
    });
  };
  const frame = () => new Promise((r) => setTimeout(r, 0));
  // The rows of the atlas that hold samples, drawn in bands so that no draw takes long.
  const band = Math.max(64, Math.floor(1_200_000 / W));
  clear(finals[0]);
  let prev = finals[0];
  let seed = 1;
  const totalPasses = GI.passes.reduce((a, b) => a + b, 0);
  let done = 0;
  renderer.setScissorTest(true);
  for (let phase = 0; phase < GI.passes.length; phase++) {
    clear(acc[0]);
    clear(acc[1]);
    let a = 0;
    for (let pass = 0; pass < GI.passes[phase]; pass++) {
      const src = acc[a], dst = acc[1 - a];
      trace.mat.uniforms.prevE.value = prev.texture;
      trace.mat.uniforms.accA.value = src.textures[0];
      trace.mat.uniforms.accB.value = src.textures[1];
      trace.mat.uniforms.sampleCount.value = pass;
      trace.mat.uniforms.seed.value = seed++;
      for (let y = 0; y < H; y += band) {
        dst.scissor.set(0, y, W, Math.min(band, H - y));
        dst.scissorTest = true;
        renderer.setRenderTarget(dst);
        renderer.render(trace.scene, camera);
      }
      dst.scissorTest = false;
      a = 1 - a;
      done++;
      onProgress(done / totalPasses);
      // Waits for the GPU now and then, so that the queue does not grow.
      if (pass % 2 === 1) {
        const px = new Float32Array(4);
        renderer.readRenderTargetPixels(dst, 0, 0, 1, 1, px);
        await frame();
      }
    }
    // Denoises the indirect light strongly and the direct light lightly, then adds them.
    const res = acc[a];
    const last = phase === GI.passes.length - 1;
    // The indirect light is smooth: a wide blur. The direct light keeps its edges (sun patches).
    filterChain(res.textures[0], dA, last ? filterA : [2.5], 0);
    filterChain(res.textures[1], dB, filterB, 0.5);
    const out = finals[prev === finals[0] ? 1 : 0];
    add.mat.uniforms.a.value = dA.texture;
    add.mat.uniforms.b.value = dB.texture;
    draw(add, out);
    prev = out;
  }
  renderer.setScissorTest(prevState.scissorTest);
  renderer.setRenderTarget(prevState.target);
  renderer.autoClear = prevState.autoClear;
  renderer.readRenderTargetPixels(prev, 0, 0, 1, 1, new Uint16Array(4));
  // Frees everything but the final atlas.
  if (params.has('keepbake')) window.__bakeDebug = { acc, dA, dB, work };
  else for (const t of [...acc, ...work, dA, dB, finals[0] === prev ? finals[1] : finals[0]]) t.dispose();
  for (const t of [gPosTex, gNorTex, albedoTex, refTex, lampTex, portalTex]) t.dispose();
  bvhStruct.dispose();
  for (const p of [trace, filter, add]) { p.mat.dispose(); p.mesh.geometry.dispose(); }
  const stats = {
    ms: Math.round(performance.now() - t0), bvhMs: Math.round(tBvh), triangles: bvhGeo.attributes.position.count / 3,
    atlas: [W, H], texel: +size.toFixed(4), faces: faceList.length, deadFaces: dead.reduce((a, b) => a + b, 0), cullMs: Math.round(tCull), vertexSamples: vSamples.length, books: nBooks,
    lmMeshes: lmMeshes.length, vMeshes: vMeshes.length, lamps: lamps.length, portals: portalList.length,
  };
  bvhGeo.dispose();
  if (key) {
    const data = new Uint16Array(W * H * 4);
    renderer.readRenderTargetPixels(prev, 0, 0, W, H, data);
    await cachePut(key, data);
  }
  return { atlas: prev.texture, target: prev, width: W, height: H, stats, layout, faceList, lmMeshes, vMeshes };
}

// Shelf packing of the light-map faces. Each face gets nx × ny texels (one at each end of the
// face, so that the texels span it exactly) and a border of one texel.
function packFaces(faces, texel, W, dead) {
  const rects = new Array(faces.length);
  const order = faces.map((f, i) => {
    if (dead[i]) return null;
    const la = Math.hypot(f.p10[0] - f.p00[0], f.p10[1] - f.p00[1], f.p10[2] - f.p00[2]);
    const lb = Math.hypot(f.p01[0] - f.p00[0], f.p01[1] - f.p00[1], f.p01[2] - f.p00[2]);
    // High surfaces (ceilings, the tops of tall walls) get half the density.
    const high = Math.min(f.p00[1], f.p10[1], f.p01[1]) > 3.6 && (f.p00[1] % 4.8) > 3.6 ? 2 : 1;
    const t = texel * high;
    const nx = Math.max(2, Math.min(W - 2, Math.ceil(la / t) + 1));
    const ny = Math.max(2, Math.min(W - 2, Math.ceil(lb / t) + 1));
    return { i, nx, ny };
  }).filter(Boolean).sort((a, b) => b.ny - a.ny || b.nx - a.nx);
  // Texel (0, 0) stays dead: the dead faces read it.
  let x = 1, y = 0, rowH = 1;
  for (const o of order) {
    const w = o.nx + 2, h = o.ny + 2;
    if (x + w > W) { x = 0; y += rowH; rowH = 0; }
    rects[o.i] = { x, y, nx: o.nx, ny: o.ny };
    x += w;
    rowH = Math.max(rowH, h);
  }
  return { rects, height: y + rowH };
}
