// A few simple objects for the empty bays of the grand hall: linen storage boxes, ceramic vases,
// potted plants, and framed prints. Each kind is one InstancedMesh, so that many bays cost only a
// few draw calls.

import * as THREE from 'three';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';
import { makeRng } from './rng.js';
import { slotPlane } from './furniture.js';
import { hasModels } from './props.js';

function vaseGeometry() {
  const prof = [[0, 0], [0.04, 0], [0.055, 0.02], [0.06, 0.06], [0.05, 0.13], [0.028, 0.18], [0.024, 0.21], [0.03, 0.22]];
  return new THREE.LatheGeometry(prof.map(([r, y]) => new THREE.Vector2(r / 0.22, y / 0.22)), 32);
}

// A plant of unit height: the pot (group 0), and the leaves (group 1).
function plantGeometry() {
  const pot = new THREE.CylinderGeometry(0.075, 0.06, 0.12, 24);
  pot.translate(0, 0.06, 0);
  const leaves = [];
  const leaf = new THREE.SphereGeometry(1, 10, 6);
  let s = 11;
  const rnd = () => ((s = (s * 16807) % 2147483647) / 2147483647);
  for (let i = 0; i < 12; i++) {
    const len = 0.09 + rnd() * 0.07;
    const g = leaf.clone();
    g.scale(0.022, len, 0.004);
    g.translate(0, len * 0.9, 0);
    g.rotateZ(0.35 + rnd() * 0.7);
    g.rotateY((i / 12) * Math.PI * 2 + rnd());
    g.translate(0, 0.12, 0);
    leaves.push(g);
  }
  const l = mergeGeometries(leaves);
  return mergeGeometries([pot.toNonIndexed(), l.toNonIndexed()], true);
}

// A framed print of unit size, standing on its lower edge: the frame (group 0), the art (group 1).
function printGeometry() {
  const parts = [];
  const t = 0.07;
  for (const [w, h, x, y] of [[1, t, 0, 0.5 - t / 2], [1, t, 0, -0.5 + t / 2], [t, 1, -0.5 + t / 2, 0], [t, 1, 0.5 - t / 2, 0]]) {
    const b = new THREE.BoxGeometry(w, h, 0.08);
    b.translate(x, y, 0);
    parts.push(b.toNonIndexed());
  }
  const frame = mergeGeometries(parts);
  const art = new THREE.PlaneGeometry(1 - 2 * t - 0.08, 1 - 2 * t - 0.1).toNonIndexed();
  art.translate(0, 0, 0.005);
  const g = mergeGeometries([frame, art], true);
  g.translate(0, 0.5, 0);
  return g;
}

export class Decor {
  // With a `picker` (src/props.js) and the models loaded, the objects are photo-scanned models:
  // baskets instead of linen boxes, ceramics, brass, and small plants.
  constructor(mats, picker = null) {
    this.mats = mats;
    this.picker = picker && hasModels() ? picker : null;
    this.models = new THREE.Group();
    this.items = { box: [], vase: [], glaze: [], plant: [], print: [] };
  }

  add(kind, matrix) {
    this.items[kind].push(matrix);
  }

  // Styles one empty bay. `seed` picks the objects. `density` is 'full' (boxes on the two lowest
  // shelves and three objects) or 'light' (boxes on the lowest shelf and one object, or nothing).
  // `skip` lists shelves that already hold something.
  dressBay(bay, seed, density = 'full', skip = []) {
    const rng = makeRng(seed * 7919 + 13);
    const rot = Math.atan2(bay.normal.x, bay.normal.z);
    const q = new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(0, 1, 0), rot);
    const put = (kind, x, shelf, z, sx, sy, sz, extraQ = null) => {
      const p = bay.point(x, bay.shelves[shelf].y, z);
      if (this.picker && kind !== 'print') {
        let obj = null;
        if (kind === 'box') obj = this.picker.basket(p, rot, sx * 0.92);
        else if (kind === 'plant') obj = this.picker.plant(p, Math.min(0.26, bay.shelves[shelf].clear - 0.03), 'shelf');
        else obj = this.picker.vessel(p, Math.min(sy, bay.shelves[shelf].clear - 0.03));
        if (obj) {
          this.models.add(obj);
          return;
        }
      }
      const qq = extraQ ? q.clone().multiply(extraQ) : q;
      this.add(kind, new THREE.Matrix4().compose(p, qq, new THREE.Vector3(sx, sy, sz)));
    };
    const light = density === 'light';
    for (const shelf of light ? [0] : [0, 1]) {
      if (skip.includes(shelf)) continue;
      const h = Math.min(0.22, bay.shelves[shelf].clear - 0.04);
      put('box', 0.24, shelf, -0.16, 0.4, h, 0.27);
      put('box', 0.66, shelf, -0.16, 0.4, h, 0.27);
    }
    let plan = rng.pick([
      { 3: 'plant', 4: 'print', 5: 'vase' },
      { 2: 'vase', 4: 'plant', 5: 'print' },
      { 3: 'print', 5: 'plant', 6: 'vase' },
      { 2: 'plant', 4: 'vase', 6: 'print' },
    ]);
    if (light) {
      // One object in two bays out of three.
      const entries = Object.entries(plan);
      plan = rng.chance(0.67) ? Object.fromEntries([entries[rng.int(0, entries.length - 1)]]) : {};
    }
    for (const [shelf, kind] of Object.entries(plan)) {
      const s = Number(shelf);
      if (skip.includes(s)) continue;
      const x = rng.range(0.25, 0.65);
      if (kind === 'vase') {
        const h = rng.range(0.16, 0.24);
        put(rng.chance(0.5) ? 'vase' : 'glaze', x, s, -0.15, h, h, h);
        if (rng.chance(0.5)) {
          const h2 = h * 0.7;
          put('vase', Math.min(0.78, x + 0.13), s, -0.17, h2, h2, h2);
        }
      } else if (kind === 'plant') {
        const k = rng.range(1.0, 1.3);
        put('plant', x, s, -0.15, k, k * 0.22, k);
      } else {
        const w = rng.range(0.2, 0.26);
        put('print', x, s, -0.27, w, w * 1.25, 0.25, new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(1, 0, 0), -0.12));
      }
    }
  }

  build() {
    const m = this.mats;
    const group = new THREE.Group();
    group.add(this.models);
    const make = (geo, mat, list) => {
      if (!list.length) return;
      const im = new THREE.InstancedMesh(geo, mat, list.length);
      list.forEach((mx, i) => im.setMatrixAt(i, mx));
      im.castShadow = true;
      im.receiveShadow = true;
      group.add(im);
    };
    const box = new RoundedBoxGeometry(1, 1, 1, 2, 0.03);
    box.translate(0, 0.5, 0);
    make(box, m.linen, this.items.box);
    make(vaseGeometry(), m.ceramic, this.items.vase);
    make(vaseGeometry(), m.glaze, this.items.glaze);
    make(plantGeometry(), [m.ceramic, m.leaf], this.items.plant);
    // Each print shows its own artwork.
    for (const mx of this.items.print) {
      const g = printGeometry();
      const art = slotPlane(1, 1);
      const uv = g.attributes.uv;
      const auv = art.attributes.uv;
      const [u0, v0] = [auv.getX(2), auv.getY(2)], [u1, v1] = [auv.getX(1), auv.getY(1)];
      const start = g.groups[1].start;
      for (let i = start; i < start + g.groups[1].count; i++) {
        uv.setXY(i, u0 + (u1 - u0) * uv.getX(i), v0 + (v1 - v0) * uv.getY(i));
      }
      const pm = new THREE.Mesh(g, [m.oak, m.print]);
      pm.applyMatrix4(mx);
      pm.castShadow = pm.receiveShadow = true;
      group.add(pm);
    }
    return group;
  }
}
