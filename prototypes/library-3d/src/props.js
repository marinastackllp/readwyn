// The objects of the rooms from photo-scanned models (src/assets.js): plants, ceramics, baskets,
// armchairs, side tables, and the small things on tables. Each placement varies the model, the
// turn, and the size, and every placement is logged (`PROPS.list`), so that the realism checks
// can prove that no view shows the same object twice with the same orientation and scale.

import * as THREE from 'three';
import { assets, model } from './assets.js';
import { makeRng } from './rng.js';

export const PROPS = { list: [] };

export const hasModels = () => assets.ok && Object.keys(assets.models).length > 0;

// A copy of one sub-mesh group of a model (for the plants of the pachira model, which holds four
// plants side by side), standing at the origin.
function part(name, filter) {
  const src = assets.models[name];
  if (!src) return null;
  const g = new THREE.Group();
  src.updateMatrixWorld(true);
  src.traverse((o) => {
    if (o.isMesh && filter(o.name)) {
      const m = new THREE.Mesh(o.geometry, o.material);
      m.applyMatrix4(o.matrixWorld);
      m.castShadow = m.receiveShadow = true;
      g.add(m);
    }
  });
  const box = new THREE.Box3().setFromObject(g);
  const c = box.getCenter(new THREE.Vector3());
  for (const m of g.children) m.position.sub(new THREE.Vector3(c.x, box.min.y, c.z));
  return g;
}

// Removes the heavy sub-meshes that hardly show (pebbles, dirt) and puts a disc of soil instead.
function lighten(g, soilY, soilR) {
  const drop = [];
  g.traverse((o) => { if (o.isMesh && /pebbles|dirt/.test(o.name)) drop.push(o); });
  for (const o of drop) o.parent.remove(o);
  if (drop.length) {
    const soil = new THREE.Mesh(new THREE.CircleGeometry(soilR, 24).rotateX(-Math.PI / 2), SOIL);
    soil.position.y = soilY;
    g.add(soil);
  }
  return g;
}

const SOIL = new THREE.MeshStandardMaterial({ color: 0x4a3a2c, roughness: 1 });
const POT_WHITE = new THREE.MeshStandardMaterial({ color: 0xe8e4dc, roughness: 0.35 });
const POT_GREY = new THREE.MeshStandardMaterial({ color: 0x8f8b84, roughness: 0.6 });

// A turned pot of radius r and height h: a ceramic planter for the plants that come without one.
function pot(r, h, mat) {
  const prof = [[0, 0], [r * 0.78, 0], [r * 0.82, h * 0.04], [r, h * 0.92], [r * 1.04, h], [r * 0.95, h], [r * 0.9, h * 0.75], [0, h * 0.75]];
  const g = new THREE.Mesh(new THREE.LatheGeometry(prof.map(([x, y]) => new THREE.Vector2(x, y)), 40), mat);
  g.castShadow = g.receiveShadow = true;
  return g;
}

// The plant variants: [maker, natural height in metres].
const PLANTS = {
  fig: () => lighten(model('potted_plant_01'), 0.5, 0.2),
  monstera: () => lighten(model('potted_plant_02'), 0.31, 0.2),
  aloe: () => model('potted_plant_04'),
  pachiraA: () => potted('pachira_aquatica_01', 'a', POT_WHITE, 0.17, 0.3),
  pachiraB: () => potted('pachira_aquatica_01', 'b', POT_GREY, 0.14, 0.22),
  pachiraC: () => potted('pachira_aquatica_01', 'c', POT_WHITE, 0.24, 0.36),
  pachiraD: () => potted('pachira_aquatica_01', 'd', 'clay', 0.22, 0.32),
};

function potted(name, letter, potMat, r, h) {
  const tree = part(name, (n) => n.endsWith('_' + letter));
  if (!tree) return null;
  const g = new THREE.Group();
  let p;
  if (potMat === 'clay') {
    p = model('planter_pot_clay', { height: h });
  } else {
    p = pot(r, h, potMat);
  }
  g.add(p);
  // The soil sits a little below the rim, inside the pot.
  const soil = new THREE.Mesh(new THREE.CircleGeometry(r * 0.86, 24).rotateX(-Math.PI / 2), SOIL);
  soil.position.y = h * 0.78;
  g.add(soil);
  tree.position.y = h * 0.8;
  g.add(tree);
  return g;
}

// Logs an object that a scene placed by itself (a chair, an open book), for the checks. The
// variant tells apart objects of one model that look different (another cover colour).
export function logProp(obj, model, { variant = null } = {}) {
  obj.updateMatrixWorld(true);
  const position = obj.getWorldPosition(new THREE.Vector3());
  const yaw = obj.rotation.y;
  PROPS.list.push({ model, variant, position: position.toArray(), yaw: +yaw.toFixed(3), scale: +obj.scale.x.toFixed(3), object: obj, surfaceY: position.y });
  return obj;
}

// Moves `obj` down (or up) until it rests on `target`: rays from five points of the bottom of its
// box find the surface below.
function dropOnto(obj, target) {
  obj.updateMatrixWorld(true);
  target.updateMatrixWorld(true);
  const box = new THREE.Box3().setFromObject(obj);
  const c = box.getCenter(new THREE.Vector3());
  const sx = (box.max.x - box.min.x) * 0.3, sz = (box.max.z - box.min.z) * 0.3;
  const rc = new THREE.Raycaster();
  let best = Infinity;
  for (const [dx, dz] of [[0, 0], [-sx, -sz], [sx, -sz], [-sx, sz], [sx, sz]]) {
    rc.set(new THREE.Vector3(c.x + dx, box.min.y + 0.1, c.z + dz), new THREE.Vector3(0, -1, 0));
    const hit = rc.intersectObject(target, true)[0];
    if (hit) best = Math.min(best, hit.distance - 0.1);
  }
  if (best < Infinity) {
    obj.position.y -= best + 0.004;
    const rec = PROPS.list.find((p) => p.object === obj);
    if (rec) rec.position[1] = obj.position.y;
  }
}

// Places a prop: turns it by `yaw`, scales it, puts it at `position`, logs it, and returns it.
function place(obj, name, { position, yaw = 0, scale = 1 }) {
  obj.scale.multiplyScalar(scale);
  obj.rotation.y = yaw;
  obj.position.copy(position);
  obj.userData.prop = { model: name, yaw, scale };
  obj.traverse((o) => { if (o.isMesh) { o.castShadow = o.receiveShadow = true; } });
  PROPS.list.push({ model: name, position: position.toArray(), yaw: +yaw.toFixed(3), scale: +scale.toFixed(3), object: obj, surfaceY: position.y });
  return obj;
}

// A source of varied choices for one scene: each kind cycles through its variants in a shuffled
// order, with a random turn and size, so that neighbouring objects differ.
export class PropPicker {
  constructor(seed = 1) {
    this.rng = makeRng(seed);
    this.queues = {};
  }

  next(kind, variants) {
    if (!this.queues[kind]?.length) {
      const list = [...variants];
      for (let i = list.length - 1; i > 0; i--) {
        const j = Math.floor(this.rng.next() * (i + 1));
        [list[i], list[j]] = [list[j], list[i]];
      }
      this.queues[kind] = list;
    }
    return this.queues[kind].pop();
  }

  // A plant of about `height` metres: 'floor' (large) or 'shelf' (small).
  plant(position, height, kind = 'floor') {
    const names = kind === 'shelf' ? ['aloe', 'pachiraB', 'monstera'] : ['fig', 'monstera', 'pachiraA', 'pachiraC', 'pachiraD'];
    const name = this.next('plant-' + kind, names);
    const obj = PLANTS[name]();
    if (!obj) return null;
    const h = new THREE.Box3().setFromObject(obj).getSize(new THREE.Vector3()).y;
    const scale = (height / h) * this.rng.range(0.9, 1.1);
    return place(obj, name, { position, yaw: this.rng.range(0, Math.PI * 2), scale });
  }

  // A vessel on a shelf or a table, about `height` metres tall.
  vessel(position, height) {
    const name = this.next('vessel', ['ceramic_vase_01', 'ceramic_vase_02', 'ceramic_vase_03', 'ceramic_vase_04', 'antique_ceramic_vase_01', 'brass_vase_03', 'brass_pot_01', 'wooden_bowl_01', 'jug_01']);
    const flat = name === 'wooden_bowl_01' || name === 'brass_pot_01' || name === 'jug_01';
    const obj = model(name, { height: flat ? height * 0.55 : height });
    if (!obj) return null;
    return place(obj, name, { position, yaw: this.rng.range(0, Math.PI * 2), scale: this.rng.range(0.92, 1.08) });
  }

  // A basket for a low shelf, turned to face `yaw`.
  basket(position, yaw, width) {
    const name = this.next('basket', ['wicker_basket_01', 'wicker_basket_02']);
    const obj = model(name);
    if (!obj) return null;
    const s = width / obj.userData.size.x;
    // Baskets stand in a row on the shelves: each takes one of 7 turns (0.045 rad apart) and one of
    // 3 sizes (3 % apart) in turn, so that no two in a view stand the same way.
    const n = (this.baskets = (this.baskets ?? -1) + 1);
    return place(obj, name, { position, yaw: yaw + (((n * 3) % 7) - 3) * 0.045, scale: s * (0.95 + (Math.floor(n / 7) % 3) * 0.03) });
  }

  // An armchair facing `yaw` (a model chair faces +z).
  armchair(position, yaw) {
    const name = this.next('armchair', ['modern_arm_chair_01', 'mid_century_lounge_chair']);
    const obj = model(name, { height: name === 'modern_arm_chair_01' ? 0.86 : 0.98 });
    if (!obj) return null;
    return place(obj, name, { position, yaw: yaw + this.rng.range(-0.08, 0.08), scale: 1 });
  }

  sideTable(position, yaw = 0) {
    const obj = model('side_table_01', { height: 0.5 });
    if (!obj) return null;
    return place(obj, 'side_table_01', { position, yaw: yaw + this.rng.range(-0.3, 0.3), scale: 1 });
  }

  ottoman(position, yaw = 0) {
    const obj = model('Ottoman_01', { height: 0.42 });
    if (!obj) return null;
    return place(obj, 'Ottoman_01', { position, yaw, scale: this.rng.range(0.95, 1.02) });
  }

  // A pillow at `position`. With `on` (an armchair), the pillow drops onto it.
  pillow(position, yaw, on = null) {
    const src = part('throw_pillows_01', (n) => true);
    if (!src) return null;
    // The model holds two pillows side by side; one of them leans on the back of a chair.
    const obj = place(src, 'throw_pillows_01', { position, yaw, scale: 0.75 });
    if (on) dropOnto(obj, on);
    return obj;
  }

  // A small thing on a table: spectacles, a magnifying glass, a notepad, or a stack of paper.
  tableThing(position, yaw) {
    const name = this.next('thing', ['round_spectacles', 'magnifying_glass_01', 'office_notepads:a4_stack', 'office_notepads:yellow_pad', 'office_notepads:note_stack']);
    let obj;
    if (name.includes(':')) {
      const [m, p] = name.split(':');
      obj = part(m, (n) => n.endsWith(p));
    } else {
      obj = model(name);
      if (name === 'magnifying_glass_01') obj.rotation.x = -Math.PI / 2;
    }
    if (!obj) return null;
    const g = new THREE.Group();
    g.add(obj);
    if (name === 'magnifying_glass_01') obj.position.y = 0.015;
    return place(g, name, { position, yaw: yaw + this.rng.range(-0.5, 0.5), scale: 1 });
  }
}

// The base of an object for its contact shadow (src/contact.js): the points within 3 cm of its
// lowest point, grouped in cells of 4 cm. A solid base (a pot, a vase) gives one rectangle; legs
// (a chair, a side table) give one small rectangle for each leg and a faint one for the whole.
export function baseRects(obj) {
  obj.updateMatrixWorld(true);
  const box = new THREE.Box3().setFromObject(obj);
  const lim = box.min.y + 0.03;
  const C = 0.04;
  const cells = new Map();
  const v = new THREE.Vector3();
  obj.traverse((o) => {
    if (!o.isMesh) return;
    const p = o.geometry.attributes.position;
    const step = Math.max(1, Math.floor(p.count / 30000));
    for (let i = 0; i < p.count; i += step) {
      v.fromBufferAttribute(p, i).applyMatrix4(o.matrixWorld);
      if (v.y > lim) continue;
      const k = Math.floor(v.x / C) + ',' + Math.floor(v.z / C);
      let c = cells.get(k);
      if (!c) cells.set(k, (c = { min: [v.x, v.z], max: [v.x, v.z] }));
      c.min[0] = Math.min(c.min[0], v.x); c.min[1] = Math.min(c.min[1], v.z);
      c.max[0] = Math.max(c.max[0], v.x); c.max[1] = Math.max(c.max[1], v.z);
    }
  });
  // Connected groups of cells (8 neighbours).
  const seen = new Set();
  const groups = [];
  for (const k of cells.keys()) {
    if (seen.has(k)) continue;
    const stack = [k];
    seen.add(k);
    const g = { min: [Infinity, Infinity], max: [-Infinity, -Infinity], n: 0 };
    while (stack.length) {
      const q = stack.pop();
      const c = cells.get(q);
      g.n++;
      g.min[0] = Math.min(g.min[0], c.min[0]); g.min[1] = Math.min(g.min[1], c.min[1]);
      g.max[0] = Math.max(g.max[0], c.max[0]); g.max[1] = Math.max(g.max[1], c.max[1]);
      const [cx, cz] = q.split(',').map(Number);
      for (let dx = -1; dx <= 1; dx++) for (let dz = -1; dz <= 1; dz++) {
        const nk = (cx + dx) + ',' + (cz + dz);
        if (cells.has(nk) && !seen.has(nk)) { seen.add(nk); stack.push(nk); }
      }
    }
    groups.push(g);
  }
  const y = box.min.y;
  const rect = (min, max, margin, strength) => ({ x: (min[0] + max[0]) / 2, y, z: (min[1] + max[1]) / 2, hx: Math.max(0.004, (max[0] - min[0]) / 2), hz: Math.max(0.004, (max[1] - min[1]) / 2), margin, strength });
  if (!groups.length) return [];
  const all = { min: [Infinity, Infinity], max: [-Infinity, -Infinity] };
  for (const g of groups) {
    all.min[0] = Math.min(all.min[0], g.min[0]); all.min[1] = Math.min(all.min[1], g.min[1]);
    all.max[0] = Math.max(all.max[0], g.max[0]); all.max[1] = Math.max(all.max[1], g.max[1]);
  }
  const height = box.max.y - box.min.y;
  if (groups.length >= 3) {
    // Legs: a dark spot at each foot and a faint shade under the whole.
    const out = groups.map((g) => rect(g.min, g.max, 0.035, 0.55));
    const w = Math.min(all.max[0] - all.min[0], all.max[1] - all.min[1]);
    out.push({ ...rect(all.min, all.max, Math.max(0.05, w * 0.25), 0.16), hx: (all.max[0] - all.min[0]) * 0.3, hz: (all.max[1] - all.min[1]) * 0.3 });
    return out;
  }
  const w = Math.min(all.max[0] - all.min[0], all.max[1] - all.min[1]);
  // A solid base: the smaller the thing, the closer and darker its contact.
  const out = [rect(all.min, all.max, Math.min(0.08, Math.max(0.015, w * 0.35, height * 0.08)), 0.5)];
  // A thing that is much wider above its base (a flared basket, a bowl) also shades the surface
  // under its widest part.
  const baseArea = (all.max[0] - all.min[0]) * (all.max[1] - all.min[1]);
  const topArea = (box.max.x - box.min.x) * (box.max.z - box.min.z);
  if (baseArea < 0.6 * topArea) out.push(rect([box.min.x, box.min.z], [box.max.x, box.max.z], 0.03, 0.35));
  return out;
}

export function propRects(list) {
  const out = [];
  for (const p of list) {
    if (p.hangs) continue;
    p.rects = baseRects(p.object);
    out.push(...p.rects);
  }
  return out;
}
