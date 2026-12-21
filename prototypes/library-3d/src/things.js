// Original, procedural objects with real detail: an oak chair with tapered legs and a bent
// plywood back, an open book, and a stack of closed books. They make the tables look used.

import * as THREE from 'three';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';
import { makeRng } from './rng.js';

const clean = (g) => {
  const n = g.index ? g.toNonIndexed() : g;
  for (const k of Object.keys(n.attributes)) if (!['position', 'normal', 'uv'].includes(k)) n.deleteAttribute(k);
  return n;
};

// A box subdivided along x and bent around the vertical axis with radius R (a plywood back).
function bentSlab(w, h, t, R) {
  const g = new THREE.BoxGeometry(w, h, t, 16, 1, 1);
  const p = g.attributes.position;
  for (let i = 0; i < p.count; i++) {
    const x = p.getX(i), z = p.getZ(i);
    const a = x / R;
    p.setXYZ(i, (R + z) * Math.sin(a), p.getY(i), (R + z) * Math.cos(a) - R);
  }
  g.computeVertexNormals();
  return g;
}

let chairGeo = null;
// One chair: seat 0.45 m high, facing +z. Two variants of the back rail height.
export function chairGeometry() {
  if (chairGeo) return chairGeo;
  const parts = [];
  const leg = (x, z, h, splay) => {
    const g = new THREE.CylinderGeometry(0.017, 0.012, h, 14);
    g.translate(0, h / 2, 0);
    g.rotateX(splay[0]);
    g.rotateZ(splay[1]);
    g.translate(x, 0, z);
    parts.push(clean(g));
  };
  for (const [sx, sz] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) leg(sx * 0.18, sz * 0.17, 0.445, [sz * 0.05, -sx * 0.05]);
  const seat = new RoundedBoxGeometry(0.44, 0.028, 0.42, 3, 0.011);
  seat.translate(0, 0.457, 0);
  parts.push(clean(seat));
  // Rails under the seat.
  for (const sz of [-1, 1]) {
    const r = new THREE.BoxGeometry(0.34, 0.035, 0.02);
    r.translate(0, 0.415, sz * 0.17);
    parts.push(clean(r));
  }
  // Back posts and the bent back.
  for (const sx of [-1, 1]) {
    const g = new THREE.CylinderGeometry(0.014, 0.016, 0.36, 12);
    g.translate(sx * 0.18, 0.47 + 0.18, -0.19);
    g.rotateX(-0.08);
    parts.push(clean(g));
  }
  const back = bentSlab(0.42, 0.11, 0.016, 0.42);
  back.rotateX(-0.12);
  back.translate(0, 0.77, -0.225);
  parts.push(clean(back));
  chairGeo = mergeGeometries(parts);
  chairGeo.computeBoundingBox();
  return chairGeo;
}

export function chair(mat) {
  const m = new THREE.Mesh(chairGeometry(), mat);
  m.castShadow = m.receiveShadow = true;
  return m;
}

// Paper with lines of text, for open books and notes.
let pageTex = null;
function pageTexture() {
  if (pageTex) return pageTex;
  const c = document.createElement('canvas');
  c.width = 512;
  c.height = 384;
  const ctx = c.getContext('2d');
  ctx.fillStyle = '#f1ebdc';
  ctx.fillRect(0, 0, 512, 384);
  const rng = makeRng(77);
  for (const x0 of [26, 282]) {
    for (let y = 30; y < 360; y += 11) {
      if (rng.chance(0.06)) continue;
      let x = x0;
      const end = x0 + 204 - (rng.chance(0.15) ? rng.range(20, 120) : 0);
      while (x < end) {
        const w = rng.range(6, 28);
        ctx.fillStyle = `rgba(40,36,32,${rng.range(0.45, 0.7)})`;
        ctx.fillRect(x, y, Math.min(w, end - x), 2.2);
        x += w + rng.range(3, 5);
      }
    }
  }
  pageTex = new THREE.CanvasTexture(c);
  pageTex.colorSpace = THREE.SRGBColorSpace;
  pageTex.anisotropy = 8;
  return pageTex;
}

const COVERS = ['#7b2f2a', '#2f4a5c', '#3f5a3c', '#c9b48a', '#1f2a33', '#8a5a2b', '#5b4a6e', '#d8cfbd'];
const pageMat = new THREE.MeshStandardMaterial({ color: 0xece4d2, roughness: 0.9 });
let openPageMat = null;

// An open book lying on a table: a cover and two curved page blocks, about 0.31 × 0.22 m.
export function openBook(seed) {
  const rng = makeRng(seed * 31 + 7);
  openPageMat ??= new THREE.MeshStandardMaterial({ map: pageTexture(), roughness: 0.85 });
  const coverMat = new THREE.MeshStandardMaterial({ color: rng.pick(COVERS), roughness: 0.7 });
  const g = new THREE.Group();
  const cover = new THREE.Mesh(new RoundedBoxGeometry(0.32, 0.005, 0.225, 2, 0.002), coverMat);
  cover.position.y = 0.0025;
  g.add(cover);
  for (const side of [-1, 1]) {
    // The pages bulge up toward the spine.
    const geo = new THREE.BoxGeometry(0.15, 0.014, 0.21, 12, 1, 1);
    const p = geo.attributes.position;
    for (let i = 0; i < p.count; i++) {
      const x = p.getX(i);
      const u = (x + 0.075) / 0.15; // 0 at the spine side for side = 1
      const lift = 0.012 * Math.sin(Math.PI * Math.min(1, (side > 0 ? 1 - u : u) * 1.1));
      p.setY(i, p.getY(i) + lift * (p.getY(i) > 0 ? 1 : 0.4));
    }
    geo.computeVertexNormals();
    // The top face shows text: map its uv to one half of the page texture.
    const uv = geo.attributes.uv;
    const n = geo.attributes.normal;
    for (let i = 0; i < uv.count; i++) {
      if (n.getY(i) > 0.5) uv.setX(i, side > 0 ? 0.5 + uv.getX(i) * 0.5 : uv.getX(i) * 0.5);
    }
    const mats = [pageMat, pageMat, openPageMat, pageMat, pageMat, pageMat];
    const m = new THREE.Mesh(geo, mats);
    m.position.set(side * 0.077, 0.012, 0);
    g.add(m);
  }
  g.traverse((o) => { if (o.isMesh) o.castShadow = o.receiveShadow = true; });
  return g;
}

// A stack of 2 to 4 closed books lying on a table.
export function bookStack(seed) {
  const rng = makeRng(seed * 53 + 11);
  const g = new THREE.Group();
  let y = 0;
  const n = rng.int(2, 4);
  for (let k = 0; k < n; k++) {
    const w = rng.range(0.14, 0.2), d = rng.range(0.2, 0.26), t = rng.range(0.018, 0.04);
    const coverMat = new THREE.MeshStandardMaterial({ color: rng.pick(COVERS), roughness: rng.range(0.5, 0.85) });
    const cover = new THREE.Mesh(new RoundedBoxGeometry(w, t, d, 2, 0.003), coverMat);
    const pages = new THREE.Mesh(new THREE.BoxGeometry(w - 0.006, t - 0.004, d - 0.008), pageMat);
    pages.position.x = 0.004;
    const b = new THREE.Group();
    b.add(cover, pages);
    b.position.set(rng.range(-0.012, 0.012), y + t / 2, rng.range(-0.012, 0.012));
    b.rotation.y = rng.range(-0.25, 0.25);
    g.add(b);
    y += t;
  }
  g.traverse((o) => { if (o.isMesh) o.castShadow = o.receiveShadow = true; });
  return g;
}
