// The automatic realism checks of the page (realism.mjs runs them in headless Chrome). Each check
// reads the scene and the image of a fixed view:
//   - repeats: no view shows two objects with the same model, turn, and size;
//   - floating: each object stands on something (a ray down finds a surface within 1 cm), and the
//     image is darker next to its base than a little farther away;
//   - placement: no two touching boards of one BoxBuilder, no two neighbouring floor planks, and
//     no two neighbouring books have the same placement of their texture;
//   - windows: the window views of a view have detail (they are not flat);
//   - shimmer: a slow sideways move does not make the edges flicker.
// The page loads this module only for the checks: `await import('./src/realism.js')`.

import * as THREE from 'three';
import { computeBoundsTree, acceleratedRaycast } from 'three-mesh-bvh';
import { PROPS } from './props.js';
import { LM } from './geometry.js';

THREE.Mesh.prototype.raycast = acceleratedRaycast;

const app = () => window.__app;

// The limits of the checks.
export const LIMITS = {
  sameYaw: 0.035, // 2 degrees
  sameScale: 0.015,
  visiblePixels: 60, // of a 480 × 300 image
  floatGap: 0.01,
  contactRatio: 0.985, // the base ring is at least 1.5 % darker than the outer ring
  contactShare: 0.75, // of the objects of a view that stand on the floor or a table
  samePlacement: 0.02,
  // The share of window pixels on an edge (a gradient over 5 % of the brightness plus 20 steps).
  // Measured on five views: a window of one flat colour, pale or dark, 0.2 to 1.7 %; the views by
  // day 3.2 % (a clerestory that shows only sky) to 17 %, at dusk 16 to 22 %.
  windowEdges: 0.025,
  // The mean and the 99th percentile of the second difference over time at edges, in 8-bit
  // steps, for a turn of a fifth of a pixel a frame. Measured on the gallery of the 60,000-book
  // hall: 8.9 and 66 with 4 × MSAA, 18.4 and 162 without (msaa=0).
  shimmer: 10,
  shimmerP99: 120,
};

const meshesOf = (o) => {
  const list = [];
  o.traverse((m) => { if (m.isMesh && m.visible) list.push(m); });
  return list;
};

// Renders the scene with each mesh in a flat colour that `colourOf(mesh)` gives (null: black), into
// a w × h target, and returns the pixels (RGBA8, rows from the bottom).
function flatRender(camera, w, h, colourOf, { depth = false } = {}) {
  const { renderer, scene } = app();
  const saved = new Map();
  const hidden = [];
  const black = new THREE.MeshBasicMaterial({ color: 0x000000 });
  // The depth image: the window depth of each pixel in a float target.
  const depthMat = new THREE.ShaderMaterial({
    vertexShader: '#include <common>\nvoid main() {\n#include <begin_vertex>\n#include <project_vertex>\n}',
    fragmentShader: 'void main() { gl_FragColor = vec4(gl_FragCoord.z, 0.0, 0.0, 1.0); }',
    side: THREE.DoubleSide,
  });
  const mats = new Map();
  scene.traverse((o) => {
    if (o.isMesh) {
      saved.set(o, o.material);
      if (depth) { o.material = depthMat; return; }
      const c = colourOf(o);
      if (c === null) { o.material = black; return; }
      let m = mats.get(c);
      if (!m) {
        m = new THREE.MeshBasicMaterial({ toneMapped: false });
        m.color.setRGB(((c >> 16) & 255) / 255, ((c >> 8) & 255) / 255, (c & 255) / 255, THREE.LinearSRGBColorSpace);
        mats.set(c, m);
      }
      o.material = m;
    } else if ((o.isLine || o.isPoints || o.isSprite) && o.visible) {
      o.visible = false;
      hidden.push(o);
    }
  });
  const bg = scene.background, fog = scene.fog;
  scene.background = depth ? new THREE.Color(1, 1, 1) : new THREE.Color(0, 0, 0);
  scene.fog = null;
  const rt = new THREE.WebGLRenderTarget(w, h, depth ? { type: THREE.FloatType } : {});
  renderer.setRenderTarget(rt);
  renderer.clear();
  renderer.render(scene, camera);
  const px = depth ? new Float32Array(w * h * 4) : new Uint8Array(w * h * 4);
  renderer.readRenderTargetPixels(rt, 0, 0, w, h, px);
  renderer.setRenderTarget(null);
  rt.dispose();
  for (const [o, m] of saved) o.material = m;
  for (const o of hidden) o.visible = true;
  scene.background = bg;
  scene.fog = fog;
  black.dispose();
  depthMat.dispose();
  for (const m of mats.values()) m.dispose();
  return px;
}

// The final image of the page for `camera`, as luminance in 8-bit steps (rows from the bottom).
function finalImage(camera) {
  const { renderer, look } = app();
  look.render(app().scene, camera);
  const gl = renderer.getContext();
  const w = gl.drawingBufferWidth, h = gl.drawingBufferHeight;
  const px = new Uint8Array(w * h * 4);
  gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, px);
  const lum = new Float32Array(w * h);
  for (let i = 0; i < w * h; i++) lum[i] = 0.2126 * px[i * 4] + 0.7152 * px[i * 4 + 1] + 0.0722 * px[i * 4 + 2];
  return { w, h, lum };
}

function cameraFor(pose) {
  const cam = app().camera.clone();
  if (pose !== null && pose !== undefined) {
    if (!Number.isFinite(pose.x)) throw new Error('a pose needs x, y, z, yaw, and pitch');
    cam.position.set(pose.x, pose.y, pose.z);
    cam.rotation.set(pose.pitch, pose.yaw, 0, 'YXZ');
  }
  cam.updateMatrixWorld(true);
  return cam;
}

// --- Repeats ---

// The props that a camera sees: the number of pixels of each in a 480 × 300 image.
function visibleProps(camera) {
  return withProps(() => visiblePropsNow(camera));
}

function visiblePropsNow(camera) {
  const index = new Map();
  PROPS.list.forEach((p, i) => { for (const m of meshesOf(p.object)) index.set(m, i + 1); });
  const W = 480, H = 300;
  const px = flatRender(camera, W, H, (m) => index.get(m) ?? null);
  const count = new Map();
  for (let i = 0; i < W * H; i++) {
    const id = (px[i * 4] << 16) | (px[i * 4 + 1] << 8) | px[i * 4 + 2];
    if (id) count.set(id - 1, (count.get(id - 1) ?? 0) + 1);
  }
  return [...count.entries()].filter(([, n]) => n >= LIMITS.visiblePixels).map(([i]) => i);
}

const sameTurn = (a, b) => {
  const d = Math.abs(((a - b) % (Math.PI * 2) + Math.PI * 3) % (Math.PI * 2) - Math.PI);
  return d < LIMITS.sameYaw;
};

function repeatsIn(ids) {
  const out = [];
  for (let a = 0; a < ids.length; a++) {
    for (let b = a + 1; b < ids.length; b++) {
      const p = PROPS.list[ids[a]], q = PROPS.list[ids[b]];
      if (p.model !== q.model || (p.variant ?? '') !== (q.variant ?? '')) continue;
      if (sameTurn(p.yaw, q.yaw) && Math.abs(p.scale - q.scale) < LIMITS.sameScale) out.push(`${p.model} at ${p.position.map((v) => v.toFixed(2))} and ${q.position.map((v) => v.toFixed(2))}`);
    }
  }
  return out;
}

export function repeats(poses = [null]) {
  const found = new Set();
  let seen = 0;
  for (const pose of poses) {
    const ids = visibleProps(cameraFor(pose));
    seen = Math.max(seen, ids.length);
    for (const r of repeatsIn(ids)) found.add(r);
  }
  return { poses: poses.length, mostVisible: seen, props: PROPS.list.length, repeats: [...found] };
}

// --- Floating objects and contact ---

// The gallery and the hall merge their props into one mesh for each material (src/geometry.js,
// mergeByMaterial). For the checks, the objects themselves stand in the scene instead, for the
// time of `fn`.
function withProps(fn) {
  const scene = app().scene;
  const rootOf = (o) => { while (o.parent) o = o.parent; return o; };
  const temp = new THREE.Group();
  const moved = [];
  for (const p of PROPS.list) {
    if (rootOf(p.object) === scene) continue;
    moved.push([p.object, p.object.parent]);
    temp.add(p.object);
  }
  const hidden = [];
  scene.traverse((o) => { if (o.userData.mergedProps && o.visible) { o.visible = false; hidden.push(o); } });
  scene.add(temp);
  temp.updateMatrixWorld(true);
  try {
    return fn();
  } finally {
    scene.remove(temp);
    for (const [o, parent] of moved) parent ? parent.add(o) : temp.remove(o);
    for (const o of hidden) o.visible = true;
  }
}

let supports = null;
function supportMeshes(exclude) {
  if (!supports) {
    supports = [];
    app().scene.traverse((o) => {
      if (!o.isMesh || o.material?.userData?.windowView || o.userData.contactShadow) return;
      for (let p = o; p; p = p.parent) if (!p.visible) return;
      let box;
      if (o.isInstancedMesh) {
        o.computeBoundingBox();
        box = o.boundingBox.clone();
      } else {
        if (!o.geometry.boundingBox) o.geometry.computeBoundingBox();
        box = o.geometry.boundingBox.clone();
      }
      box.applyMatrix4(o.matrixWorld);
      supports.push({ mesh: o, box });
    });
  }
  return supports.filter((c) => !exclude.has(c.mesh));
}

// The gap under an object: the shortest distance from the bottom of its box down to a surface, over
// five points of its footprint.
function gapUnder(obj) {
  const box = new THREE.Box3().setFromObject(obj);
  const own = new Set(meshesOf(obj));
  const rc = new THREE.Raycaster();
  rc.firstHitOnly = true;
  let best = Infinity;
  const c = box.getCenter(new THREE.Vector3());
  const sx = (box.max.x - box.min.x) * 0.3, sz = (box.max.z - box.min.z) * 0.3;
  for (const [dx, dz] of [[0, 0], [-sx, -sz], [sx, -sz], [-sx, sz], [sx, sz]]) {
    const o = new THREE.Vector3(c.x + dx, box.min.y + 0.01, c.z + dz);
    const cands = supportMeshes(own).filter((s) => s.box.min.y <= o.y && s.box.max.y >= o.y - 2 && o.x >= s.box.min.x - 0.01 && o.x <= s.box.max.x + 0.01 && o.z >= s.box.min.z - 0.01 && o.z <= s.box.max.z + 0.01);
    rc.set(o, new THREE.Vector3(0, -1, 0));
    rc.far = 2;
    for (const s of cands) {
      if (!s.mesh.isInstancedMesh && !s.mesh.geometry.boundsTree) s.mesh.geometry.boundsTree = computeBoundsTree.call(s.mesh.geometry);
      const hit = rc.intersectObject(s.mesh, false)[0];
      if (hit) best = Math.min(best, hit.distance - 0.01);
    }
  }
  return { box, gap: Math.max(0, best) };
}

export function floating() {
  return withProps(() => {
  supports = null;
  const out = [];
  for (const p of PROPS.list) {
    if (p.hangs) continue;
    const { gap } = gapUnder(p.object);
    if (!(gap <= LIMITS.floatGap)) out.push(`${p.model}${p.variant ? ':' + p.variant : ''} at ${p.position.map((v) => v.toFixed(2))}: ${gap === Infinity ? 'nothing below' : (gap * 100).toFixed(1) + ' cm'}`);
  }
  return { props: PROPS.list.length, floating: out };
  });
}

// The contact check of one view: for each object that stands in the view, the image just outside
// its footprint is darker than a ring a little farther out. Only the samples that the camera sees
// (by the depth image) count.
export function contact(pose = null) {
  const cam = cameraFor(pose);
  const img = finalImage(cam);
  const W = img.w, H = img.h;
  const dpx = flatRender(cam, W, H, null, { depth: true });
  const near = cam.near, far = cam.far;
  const viewDist = (d) => (near * far) / (far - d * (far - near));
  const unpack = (i) => dpx[i * 4];
  const visible = visibleProps(cam);
  const v = new THREE.Vector3();
  const sample = (x, y, z) => {
    v.set(x, y, z).project(cam);
    if (v.z < -1 || v.z > 1 || Math.abs(v.x) > 1 || Math.abs(v.y) > 1) return null;
    const px = Math.floor((v.x * 0.5 + 0.5) * W), py = Math.floor((v.y * 0.5 + 0.5) * H);
    const i = py * W + px;
    const want = viewDist(v.z * 0.5 + 0.5), got = viewDist(unpack(i));
    if (Math.abs(want - got) > 0.02 + want * 0.004) return null;
    return img.lum[i];
  };
  supports = null;
  const rows = withProps(() => contactRows(visible, sample));
  const passed = rows.filter((r) => r.pass).length;
  return { objects: rows.length, passed, share: rows.length ? +(passed / rows.length).toFixed(2) : 1, pass: !rows.length || passed / rows.length >= LIMITS.contactShare, rows };
}

function contactRows(visible, sample) {
  const rows = [];
  const med = (a) => a.sort((x, y) => x - y)[Math.floor(a.length / 2)];
  for (const id of visible) {
    const p = PROPS.list[id];
    if (p.hangs || !p.rects?.length) continue;
    // The feet of an object with legs, or its one base.
    // The feet of an object with legs, or its base and its widest part (the faint shade under a
    // whole chair does not count).
    const rects = p.rects.filter((r) => r.strength > 0.3);
    const ring = (r, k0, k1) => {
      const vals = [];
      for (const k of [k0, (k0 + k1) / 2, k1]) {
        const ex = r.hx + k, ez = r.hz + k;
        const per = 4 * (ex + ez);
        for (let a = 0; a < 32; a++) {
          let t = (a / 32) * per;
          let x, z;
          if (t < 2 * ex) { x = -ex + t; z = -ez; } else if ((t -= 2 * ex) < 2 * ez) { x = ex; z = -ez + t; } else if ((t -= 2 * ez) < 2 * ex) { x = ex - t; z = ez; } else { t -= 2 * ex; x = -ex; z = ez - t; }
          const s = sample(r.x + x, r.y + 0.002, r.z + z);
          if (s !== null) vals.push(s);
        }
      }
      return vals;
    };
    const inner = [], outer = [];
    for (const r of rects) {
      inner.push(...ring(r, 0.004, 0.25 * r.margin + 0.004));
      outer.push(...ring(r, 1.4 * r.margin + 0.02, 2.0 * r.margin + 0.04));
    }
    if (inner.length < 12 || outer.length < 12) continue;
    const ratio = med(inner) / Math.max(1, med(outer));
    rows.push({ model: p.model, ratio: +ratio.toFixed(3), pass: ratio <= LIMITS.contactRatio });
  }
  return rows;
}

// --- Texture placement ---

const fr = Math.fround;
function hash2(x, y) {
  // The same hash as giHash of src/look.js, in single precision.
  let p3 = [x * 0.1031, y * 0.1031, x * 0.1031].map((v) => fr(v - Math.floor(v)));
  const d = fr(p3[0] * (p3[1] + 33.33) + p3[1] * (p3[2] + 33.33) + p3[2] * (p3[0] + 33.33));
  p3 = p3.map((v) => fr(v + d));
  const r = fr((p3[0] + p3[1]) * p3[2]);
  return r - Math.floor(r);
}

function planks() {
  // Rows of planks: each plank of a row and each plank of the next row that it touches.
  const PW = 0.15;
  const bad = [];
  let pairs = 0;
  const fract = (x) => x - Math.floor(x);
  const offset = (row, k) => [(((row % 2) + 2) % 2) * 0.4 + hash2(row + 0.17, k + 0.17) * 0.36, fract(k * 0.618034 + hash2(row + 17.3, k + 17.3) * 0.3) * 3.0];
  const same = (a, b) => Math.abs(a[0] - b[0]) < LIMITS.samePlacement && Math.abs(a[1] - b[1]) < LIMITS.samePlacement;
  for (let row = -60; row < 60; row++) {
    const plen = 0.9 + 1.2 * hash2(row, 7.1);
    for (let k = -30; k < 30; k++) {
      pairs++;
      if (same(offset(row, k), offset(row, k + 1))) bad.push(`plank ${row}/${k} and ${row}/${k + 1}`);
      // The planks of the next row beside this one.
      const plen2 = 0.9 + 1.2 * hash2(row + 1, 7.1);
      const s1 = hash2(row, 3.3) * plen, s2 = hash2(row + 1, 3.3) * plen2;
      const x0 = k * plen - s1, x1 = x0 + plen;
      for (let j = Math.floor((x0 + s2) / plen2); j <= Math.floor((x1 + s2) / plen2); j++) {
        pairs++;
        if (same(offset(row, k), offset(row + 1, j))) bad.push(`plank ${row}/${k} and ${row + 1}/${j}`);
      }
    }
  }
  void PW;
  return { pairs, same: bad };
}

function boards() {
  const list = LM.boxes ?? [];
  const bad = [];
  let pairs = 0;
  // A grid of 0.5 m cells for the search of touching boxes.
  const grid = new Map();
  const key = (x, y, z) => `${x},${y},${z}`;
  list.forEach((b, i) => {
    for (let x = Math.floor(b.min[0] / 0.5); x <= Math.floor(b.max[0] / 0.5); x++)
      for (let y = Math.floor(b.min[1] / 0.5); y <= Math.floor(b.max[1] / 0.5); y++)
        for (let z = Math.floor(b.min[2] / 0.5); z <= Math.floor(b.max[2] / 0.5); z++) {
          const k = key(x, y, z);
          if (!grid.has(k)) grid.set(k, []);
          grid.get(k).push(i);
        }
  });
  const done = new Set();
  for (const cell of grid.values()) {
    for (let a = 0; a < cell.length; a++) {
      for (let b = a + 1; b < cell.length; b++) {
        const i = Math.min(cell[a], cell[b]), j = Math.max(cell[a], cell[b]);
        const pk = i * 1e7 + j;
        if (done.has(pk)) continue;
        done.add(pk);
        const p = list[i], q = list[j];
        if (p.builder !== q.builder) continue;
        // They touch: they overlap or meet within 2 mm on every axis.
        let touch = true;
        for (let ax = 0; ax < 3; ax++) if (p.min[ax] > q.max[ax] + 0.002 || q.min[ax] > p.max[ax] + 0.002) touch = false;
        if (!touch) continue;
        pairs++;
        if (Math.abs(p.uv[0] - q.uv[0]) < LIMITS.samePlacement && Math.abs(p.uv[1] - q.uv[1]) < LIMITS.samePlacement) bad.push(`boxes at ${p.min.map((v) => v.toFixed(2))} and ${q.min.map((v) => v.toFixed(2))}`);
      }
    }
  }
  return { boxes: list.length, pairs, same: bad };
}

function books() {
  const set = app().current.bookSet;
  const g = set.mesh?.geometry ?? set.group.children.find((c) => c.isInstancedMesh)?.geometry;
  const attrs = ['aMat', 'aBand', 'aRect', 'aExtra'].map((n) => g.attributes[n]);
  const bad = [];
  let pairs = 0;
  const pl = set.placements;
  for (let i = 1; i < pl.length; i++) {
    if (pl[i].shelf !== pl[i - 1].shelf) continue;
    pairs++;
    let same = true;
    for (const a of attrs) {
      for (let c = 0; c < a.itemSize; c++) if (Math.abs(a.array[i * a.itemSize + c] - a.array[(i - 1) * a.itemSize + c]) > 1e-4) same = false;
    }
    // A spine of its own in the atlas makes a book differ from its neighbour.
    if (attrs[2].array[i * 4] >= 0 && attrs[2].array[i * 4] !== attrs[2].array[(i - 1) * 4]) same = false;
    if (same) bad.push(`books ${i - 1} and ${i}`);
  }
  return { pairs, same: bad };
}

export function placement() {
  return { boards: boards(), planks: planks(), books: books() };
}

// --- Window views ---

export function windows(pose = null) {
  const cam = cameraFor(pose);
  const img = finalImage(cam);
  const W = img.w, H = img.h;
  const px = flatRender(cam, W, H, (m) => (m.material?.userData?.windowView ? 0xffffff : null));
  let n = 0, s = 0, s2 = 0, edges = 0;
  for (let y = 1; y < H - 1; y++) {
    for (let x = 1; x < W - 1; x++) {
      const i = y * W + x;
      // Only pixels well inside the glass: the frame and the bars are not the view.
      if (px[i * 4] < 128 || px[(i - 1) * 4] < 128 || px[(i + 1) * 4] < 128 || px[(i - W) * 4] < 128 || px[(i + W) * 4] < 128) continue;
      const l = Math.log(img.lum[i] + 2);
      n++;
      s += l;
      s2 += l * l;
      // An edge relative to the brightness, so that a dark view at dusk counts like a bright one.
      const g = Math.hypot(img.lum[i + 1] - img.lum[i - 1], img.lum[i + W] - img.lum[i - W]);
      if (g > 0.05 * (img.lum[i] + 20)) edges++;
    }
  }
  if (n < 500) return { pixels: n, pass: true, note: 'no window in view' };
  const mean = s / n, sd = Math.sqrt(Math.max(0, s2 / n - mean * mean));
  const edgeShare = edges / n;
  return { pixels: n, contrast: +sd.toFixed(3), edges: +edgeShare.toFixed(3), pass: edgeShare >= LIMITS.windowEdges };
}

// --- Edge shimmer ---

// Turns the camera by `step` radians a frame (about a fifth of a pixel) for `frames` frames and
// measures, at the edges of the image, the mean second difference of each pixel over time: an
// edge that moves smoothly changes its pixels linearly (a small second difference), an aliased
// edge jumps from pixel to pixel and flickers.
export function shimmer(pose = null, { frames = 12, step = 0.00015 } = {}) {
  const cam = cameraFor(pose);
  const yaw0 = cam.rotation.y;
  const imgs = [];
  for (let f = 0; f < frames; f++) {
    cam.rotation.y = yaw0 + f * step;
    cam.updateMatrixWorld(true);
    imgs.push(finalImage(cam));
  }
  const { w, h } = imgs[0];
  let sum = 0, n = 0;
  const all = [];
  for (let f = 1; f < frames - 1; f++) {
    const a = imgs[f - 1].lum, b = imgs[f].lum, c = imgs[f + 1].lum;
    for (let y = 1; y < h - 1; y += 2) {
      for (let x = 1; x < w - 1; x += 2) {
        const i = y * w + x;
        const gx = b[i + 1] - b[i - 1], gy = b[i + w] - b[i - w];
        if (Math.hypot(gx, gy) < 24) continue;
        const d = Math.abs(a[i] - 2 * b[i] + c[i]);
        sum += d;
        n++;
        if (all.length < 400000) all.push(d);
      }
    }
  }
  all.sort((x, y) => x - y);
  const mean = n ? sum / n : 0;
  return { edgePixels: n, mean: +mean.toFixed(2), p99: all.length ? all[Math.floor(all.length * 0.99)] : 0, pass: mean <= LIMITS.shimmer && (all.length ? all[Math.floor(all.length * 0.99)] : 0) <= LIMITS.shimmerP99 };
}

// For probes from DevTools.
export { finalImage, flatRender, cameraFor };
