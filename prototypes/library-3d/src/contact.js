// Contact shadows: soft dark rectangles on the floors and tables, just around the base of each
// thing that stands there. The baked light (src/gi.js) has texels of 3 to 10 cm, and the
// screen-space occlusion (src/look.js) has a radius of 35 cm: neither shows the thin dark line
// where a bookcase, a table leg, or a vase meets the surface. A real-time renderer of a game does
// the same with decals or capsule shadows.
//
// Each rectangle is a quad a little larger than the base. Its shader computes the distance from
// the base rectangle in metres and fades the shadow over a margin; all quads of a scene are one
// mesh with one draw call. The quads write no depth and do not take part in the bake.

import * as THREE from 'three';

const VERT = /* glsl */ `
attribute vec2 aLocal;
attribute vec2 aHalf;
attribute vec2 aParam;
varying vec2 vLocal;
varying vec2 vHalf;
varying vec2 vParam;
void main() {
  vLocal = aLocal;
  vHalf = aHalf;
  vParam = aParam;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}`;

const FRAG = /* glsl */ `
varying vec2 vLocal;
varying vec2 vHalf;
varying vec2 vParam;
void main() {
  // The distance from the base: 0 inside, growing outside.
  vec2 q = max(abs(vLocal) - vHalf, 0.0);
  float d = length(q);
  float a = 1.0 - smoothstep(0.0, vParam.x, d);
  gl_FragColor = vec4(0.0, 0.0, 0.0, vParam.y * a * a);
}`;

// `rects` is a list of {x, y, z, hx, hz, margin, strength}: the centre of the base (y: the
// surface), its half sizes, the width of the fade in metres, and the darkness at the base (0 to 1).
export function contactLayer(rects) {
  const n = rects.length;
  const pos = new Float32Array(n * 4 * 3);
  const local = new Float32Array(n * 4 * 2);
  const half = new Float32Array(n * 4 * 2);
  const param = new Float32Array(n * 4 * 2);
  const idx = new Uint32Array(n * 6);
  rects.forEach((r, i) => {
    const ex = r.hx + r.margin, ez = r.hz + r.margin;
    const corners = [[-ex, -ez], [ex, -ez], [ex, ez], [-ex, ez]];
    corners.forEach(([dx, dz], k) => {
      const v = i * 4 + k;
      pos.set([r.x + dx, r.y + 0.0015, r.z + dz], v * 3);
      local.set([dx, dz], v * 2);
      half.set([r.hx, r.hz], v * 2);
      param.set([r.margin, r.strength], v * 2);
    });
    idx.set([i * 4, i * 4 + 2, i * 4 + 1, i * 4, i * 4 + 3, i * 4 + 2], i * 6);
  });
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.BufferAttribute(pos, 3));
  g.setAttribute('aLocal', new THREE.BufferAttribute(local, 2));
  g.setAttribute('aHalf', new THREE.BufferAttribute(half, 2));
  g.setAttribute('aParam', new THREE.BufferAttribute(param, 2));
  g.setIndex(new THREE.BufferAttribute(idx, 1));
  g.computeBoundingSphere();
  const m = new THREE.Mesh(g, new THREE.ShaderMaterial({
    vertexShader: VERT,
    fragmentShader: FRAG,
    transparent: true,
    depthWrite: false,
    polygonOffset: true,
    polygonOffsetFactor: -2,
    polygonOffsetUnits: -2,
  }));
  m.userData.noBake = true;
  m.userData.contactShadow = true;
  m.renderOrder = 1;
  m.frustumCulled = false;
  return m;
}

// The rectangles for the boxes of the BoxBuilders (src/geometry.js, LM.boxes) that stand on a
// floor: a floor is the top of a box wider than 3 m in both directions. Walls get a wide, light
// shadow (the dark corner where a wall meets the floor), furniture a narrow, darker one.
export function boxRects(boxes) {
  const floors = new Set();
  for (const b of boxes) {
    if (b.max[0] - b.min[0] > 3 && b.max[2] - b.min[2] > 3 && b.max[1] - b.min[1] < 0.6) floors.add(Math.round(b.max[1] * 1000));
  }
  const out = [];
  for (const b of boxes) {
    const h = b.max[1] - b.min[1];
    if (h < 0.015) continue;
    if (!floors.has(Math.round(b.min[1] * 1000))) continue;
    if (b.max[0] - b.min[0] > 3 && b.max[2] - b.min[2] > 3) continue;
    const tall = h > 2.4;
    out.push({
      x: (b.min[0] + b.max[0]) / 2, y: b.min[1], z: (b.min[2] + b.max[2]) / 2,
      hx: (b.max[0] - b.min[0]) / 2, hz: (b.max[2] - b.min[2]) / 2,
      margin: tall ? 0.16 : Math.min(0.1, Math.max(0.025, h * 0.12)),
      strength: tall ? 0.18 : 0.42,
    });
  }
  return out;
}
