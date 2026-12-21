// Bakes the ambient occlusion of a floor once, when the scene is built. A camera above the floor
// renders the height of everything below it; the occlusion of each floor texel then comes from
// the heights around it. The result is an aoMap for the floor, so furniture, bays, and walls
// darken the floor where they stand.

import * as THREE from 'three';
import { LM } from './geometry.js';

const heightMaterial = new THREE.ShaderMaterial({
  vertexShader: /* glsl */ `
    varying float vY;
    void main() {
      vec4 p = vec4(position, 1.0);
      #ifdef USE_INSTANCING
      p = instanceMatrix * p;
      #endif
      vec4 w = modelMatrix * p;
      vY = w.y;
      gl_Position = projectionMatrix * viewMatrix * w;
    }`,
  fragmentShader: /* glsl */ `
    varying float vY;
    void main() { gl_FragColor = vec4(vY, 0.0, 0.0, 1.0); }`,
  side: THREE.DoubleSide,
});

// `rect` is {x0, x1, z0, z1} in world space. `floorY` is the height of the floor. Everything between
// the floor and `topY` counts. Returns a DataTexture for uv1 = ((x - x0) / width, (z - z0) / depth).
export function bakeFloorAO(renderer, group, rect, { floorY = 0, topY = 2.6, texelsPerMetre = 48, radius = 0.55, strength = 0.95 } = {}) {
  // With the light bake (src/gi.js), the light map holds the occlusion of the floor.
  if (LM.faces) return null;
  const wm = rect.x1 - rect.x0, dm = rect.z1 - rect.z0;
  const W = Math.min(1024, Math.round(wm * texelsPerMetre));
  const H = Math.min(2048, Math.round(dm * texelsPerMetre));
  const cam = new THREE.OrthographicCamera(-wm / 2, wm / 2, dm / 2, -dm / 2, 0.01, topY - floorY + 1);
  cam.position.set((rect.x0 + rect.x1) / 2, topY, (rect.z0 + rect.z1) / 2);
  cam.up.set(0, 0, -1);
  cam.lookAt(cam.position.x, floorY, cam.position.z);
  cam.updateMatrixWorld();
  const rt = new THREE.WebGLRenderTarget(W, H, { type: THREE.FloatType, format: THREE.RGBAFormat, minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter });
  const temp = new THREE.Scene();
  const parent = group.parent;
  temp.add(group);
  temp.overrideMaterial = heightMaterial;
  temp.background = null;
  const prevClear = renderer.getClearColor(new THREE.Color());
  const prevAlpha = renderer.getClearAlpha();
  renderer.setClearColor(new THREE.Color(floorY, 0, 0), 1);
  const prevShadow = renderer.shadowMap.enabled;
  renderer.shadowMap.enabled = false;
  renderer.setRenderTarget(rt);
  renderer.render(temp, cam);
  renderer.setRenderTarget(null);
  renderer.shadowMap.enabled = prevShadow;
  renderer.setClearColor(prevClear, prevAlpha);
  temp.remove(group);
  if (parent) parent.add(group);
  const px = new Float32Array(W * H * 4);
  renderer.readRenderTargetPixels(rt, 0, 0, W, H, px);
  rt.dispose();

  // Heights above the floor, indexed so that row r is at z = z0 + (r + 0.5) / H * depth.
  // Framebuffer row 0 is the bottom of the image, which is +z because the camera's up is -z.
  const h = new Float32Array(W * H);
  for (let j = 0; j < H; j++) {
    const r = H - 1 - j;
    for (let i = 0; i < W; i++) h[r * W + i] = Math.max(0, px[(j * W + i) * 4] - floorY);
  }

  // Horizon-based occlusion: in each direction, the steepest rise within the radius.
  const dirs = 12;
  const steps = [0.04, 0.09, 0.16, 0.26, 0.38, radius];
  const ao = new Float32Array(W * H);
  const tx = wm / W, tz = dm / H;
  const offsets = [];
  for (let d = 0; d < dirs; d++) {
    const a = (d / dirs) * Math.PI * 2;
    offsets.push(steps.map((s) => [Math.round((Math.cos(a) * s) / tx), Math.round((Math.sin(a) * s) / tz), s]));
  }
  for (let r = 0; r < H; r++) {
    for (let i = 0; i < W; i++) {
      const h0 = h[r * W + i];
      if (h0 > 0.02) {
        // Under furniture, or under a shelf: mostly closed.
        ao[r * W + i] = 0.45;
        continue;
      }
      let occ = 0;
      for (const ray of offsets) {
        let best = 0;
        for (const [dx, dz, s] of ray) {
          const ii = i + dx, rr = r + dz;
          if (ii < 0 || ii >= W || rr < 0 || rr >= H) continue;
          const rise = h[rr * W + ii] - h0;
          if (rise > 0) best = Math.max(best, rise / Math.hypot(rise, s));
        }
        occ += best;
      }
      ao[r * W + i] = Math.max(0.35, 1 - strength * (occ / dirs));
    }
  }
  // A small blur to soften the edges of the texels.
  const out = new Uint8Array(W * H * 4);
  for (let r = 0; r < H; r++) {
    for (let i = 0; i < W; i++) {
      let s = 0, n = 0;
      for (let dr = -1; dr <= 1; dr++) for (let di = -1; di <= 1; di++) {
        const rr = r + dr, ii = i + di;
        if (rr < 0 || rr >= H || ii < 0 || ii >= W) continue;
        s += ao[rr * W + ii];
        n++;
      }
      const v = Math.round((s / n) * 255);
      const k = (r * W + i) * 4;
      out[k] = out[k + 1] = out[k + 2] = v;
      out[k + 3] = 255;
    }
  }
  const tex = new THREE.DataTexture(out, W, H, THREE.RGBAFormat);
  tex.magFilter = THREE.LinearFilter;
  tex.minFilter = THREE.LinearMipmapLinearFilter;
  tex.generateMipmaps = true;
  tex.channel = 1;
  tex.needsUpdate = true;
  return tex;
}

// Gives a floor mesh the baked occlusion: a uv1 attribute over the rectangle, and the aoMap.
export function applyFloorAO(mesh, tex, rect) {
  if (!tex) return;
  const g = mesh.geometry;
  const pos = g.getAttribute('position');
  const uv1 = new Float32Array(pos.count * 2);
  mesh.updateMatrix();
  const v = new THREE.Vector3();
  for (let i = 0; i < pos.count; i++) {
    v.fromBufferAttribute(pos, i).applyMatrix4(mesh.matrix);
    uv1[i * 2] = (v.x - rect.x0) / (rect.x1 - rect.x0);
    uv1[i * 2 + 1] = (v.z - rect.z0) / (rect.z1 - rect.z0);
  }
  g.setAttribute('uv1', new THREE.BufferAttribute(uv1, 2));
  mesh.material = mesh.material.clone();
  mesh.material.aoMap = tex;
  mesh.material.aoMapIntensity = 1;
  mesh.material.needsUpdate = true;
}
