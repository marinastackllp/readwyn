// Checks the movement of the prototype without a browser:
//   node prototypes/library-3d/movement.mjs [speed] [sweep] [traces] [fuzz] [--scene=hall:60000] [--quick]
// Without a part, it runs all four parts:
// - speed: the walking and the running speed, the time to full speed, and the time to stop, at
//   60 Hz and at 120 Hz frames; the turn rate, the jump, and the mouse look.
// - sweep: in each tier and on each floor of the hall, the player walks and strafes into every
//   wall, bay, piece of furniture, railing, doorway, and stair from many angles.
// - traces: the recorded play sessions of traces/*.json, at 60 Hz and at 120 Hz.
// - fuzz: random walks with random keys and turns from random places.
// Every frame is checked (src/trace.js, checkFrames): never inside a solid, never stuck while a
// key is held and the way is open, never through a floor, no sudden jump of the camera position
// or direction, and a smooth eye height.

import { readFileSync, readdirSync } from 'node:fs';
import { generateBooks } from './src/generate.js';
import { sortBooks } from './src/order.js';
import { measure } from './src/physical.js';
import { planNook, planHome, planGallery, planHall } from './src/plan.js';
import { World } from './src/world.js';
import { Player, MOVE_KEYS, EYE, WALK, RUN, TURN, LOOK, JUMP_HEIGHT, PITCH_MAX } from './src/player.js';
import { Glide } from './src/glide.js';
import { nookWorld, homeWorld, galleryWorld, hallWorld, placeRoomBays } from './src/solids.js';
import { roomBookPath, roomGlidePath, bookTarget, galleryPaths, hallPaths, settleView } from './src/views.js';
import { TraceRunner, anchors, recordFrame, checkFrames, walkTimes } from './src/trace.js';
import { makeRng } from './src/rng.js';

const args = process.argv.slice(2);
const parts = args.filter((a) => !a.startsWith('--'));
const want = (p) => !parts.length || parts.includes(p);
const quick = args.includes('--quick');
const onlyScene = args.find((a) => a.startsWith('--scene='))?.slice(8);

let failures = 0;
const check = (ok, message, details = []) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${message}`);
  if (!ok) {
    failures++;
    const show = process.env.VERBOSE ? details.length : 12;
    for (const d of details.slice(0, show)) console.log(`       ${d}`);
    if (details.length > show) console.log(`       … ${details.length - show} more`);
  }
};
const f2 = (x) => x.toFixed(2), f3 = (x) => x.toFixed(3);

// --- Scenes in Node: the plan, the solids, the glide views, and the anchors ---

const CONFIGS = [['nook', 22], ['nook', 200], ['home', 600], ['home', 1200], ['gallery', 1201], ['gallery', 3000], ['gallery', 5000], ['hall', 10000], ['hall', 60000]]
  .filter(([n, c]) => !onlyScene || onlyScene === `${n}:${c}` || onlyScene === n);
const PLANS = { nook: planNook, home: planHome, gallery: planGallery, hall: planHall };
const WORLDS = { nook: nookWorld, home: homeWorld, gallery: galleryWorld, hall: hallWorld };
const sceneCache = new Map();

function buildScene(name, count) {
  const key = `${name}:${count}`;
  if (sceneCache.has(key)) return sceneCache.get(key);
  const books = sortBooks(generateBooks(undefined, count));
  for (const b of books) measure(b);
  const plan = placeRoomBays(name, PLANS[name](books));
  const world = WORLDS[name](plan);
  const gp = name === 'gallery' ? galleryPaths(plan) : null;
  const hp = name === 'hall' ? hallPaths(plan) : null;
  const places = name === 'gallery' ? plan.runs : name === 'hall' ? plan.rooms : [];
  const long = name === 'hall' && plan.geometry.floors > 1;
  const sc = {
    key, name, count, plan, world, places,
    floors: name === 'hall' ? plan.geometry.floors : 1,
    storey: name === 'hall' ? plan.geometry.storey : 0,
    anchors: anchors(name, plan),
    viewFor(i, camPos) {
      const p = plan.placements[i];
      const points = gp ? gp.book(p, camPos) : hp ? hp.book(p, camPos) : roomGlidePath(world, camPos, settleView(world, roomBookPath(p)).at(-1));
      return { points, target: bookTarget(p), long };
    },
    viewForRoom(k, camPos) {
      const v = gp ? gp.run(plan.runs[k], camPos) : hp.room(plan.rooms[k], camPos);
      return { ...v, long };
    },
  };
  sceneCache.set(key, sc);
  return sc;
}

// The app of the page, without rendering: the player, the glides, and a book that is taken out.
class NodeApp {
  constructor(sc, { lookSpeed = 1 } = {}) {
    this.sc = sc;
    this.lookSpeed = lookSpeed;
    this.player = new Player(sc.world, { lookSpeed });
    this.glide = null;
    this.then = null;
    this.taking = false;
    this.mouseYaw = this.mousePitch = 0;
  }
  start(a) { this.player.place(a.x, a.y, a.z, a.yaw, a.pitch ?? 0); }
  keyDown(code) {
    if (MOVE_KEYS.has(code)) {
      if (this.glide) this.cancel();
      this.taking = false;
    }
    this.player.keyDown(code);
  }
  keyUp(code) { this.player.keyUp(code); }
  mouse(dx, dy) {
    if (this.glide || this.taking) return;
    const y0 = this.player.yaw, p0 = this.player.pitch;
    this.player.look(dx, dy);
    this.mouseYaw += this.player.yaw - y0;
    this.mousePitch += this.player.pitch - p0;
  }
  pose() { return this.glide ? this.glide.pose : this.player.view(); }
  anchor(n) { return this.sc.anchors[n]; }
  startGlide(view, then) {
    this.taking = false;
    this.glide = new Glide(this.pose(), settleView(this.sc.world, view.points), view.target, view.long ? { speed: 4.5, maxDuration: 18 } : {});
    this.then = then ?? null;
  }
  cancel() {
    this.player.takeOver(this.glide.pose, this.glide.velocity);
    this.glide = null;
    this.then = null;
  }
  glideToBook(i) { this.startGlide(this.sc.viewFor(i, this.pose())); }
  glideToRoom(k) { if (this.sc.places.length) this.startGlide(this.sc.viewForRoom(k, this.pose())); }
  search(i) { this.startGlide(this.sc.viewFor(i, this.pose()), () => { this.taking = true; }); }
  take() { this.taking = true; }
  putBack() { this.taking = false; }
  get gliding() { return !!this.glide; }
  get bookCount() { return this.sc.plan.placements.length; }
  get roomCount() { return this.sc.places.length; }
  frame(dt) {
    if (this.glide) {
      if (this.glide.update(dt)) {
        this.player.takeOver(this.glide.pose);
        const then = this.then;
        this.glide = null;
        this.then = null;
        then?.();
      }
    } else if (!this.taking) this.player.update(dt);
  }
  record(rec, t, dt) {
    const g = this.glide;
    recordFrame(rec, { t, dt, pose: this.pose(), player: this.player, world: this.sc.world, gliding: !!g, glideMax: g ? g.maxSpeed : 0, taking: this.taking, mouseYaw: this.mouseYaw, mousePitch: this.mousePitch });
  }
}

// Plays a trace at a frame rate. `jitter` varies the frame times by up to ±jitter (a fraction).
function play(sc, trace, hz, { start = null, jitter = 0, seed = 1, maxSeconds = 300 } = {}) {
  const app = new NodeApp(sc);
  const a = start ?? sc.anchors[trace.start ?? 'spawn'];
  if (!a) throw new Error(`${trace.name}: no anchor ${trace.start} in ${sc.key}`);
  app.start(a);
  const runner = new TraceRunner(trace, app);
  const rng = makeRng(seed).next;
  const rec = [];
  let t = 0;
  while (!runner.done && t < maxSeconds) {
    const dt = (1 / hz) * (1 + (jitter ? (rng() * 2 - 1) * jitter : 0));
    app.mouseYaw = app.mousePitch = 0;
    runner.frame(dt);
    app.frame(dt);
    t += dt;
    app.record(rec, t, dt);
  }
  return { rec, app, runner };
}

// --- Speed check ---

function speedCheck() {
  console.log('\n# Speed check');
  const open = new World();
  open.box([-500, -1, -500], [500, 0, 500], { name: 'floor' });
  const sc = { world: open, anchors: {}, places: [], plan: { placements: [] } };
  const results = {};
  for (const hz of [60, 120]) {
    const dt = 1 / hz;
    const measureKeys = (keys, hold = 1.5) => {
      const app = new NodeApp(sc);
      app.start({ x: 0, y: 0, z: 0, yaw: 0 });
      const pos = [app.pose()];
      for (const k of keys) app.keyDown(k);
      const frames = Math.round(hold / dt), after = Math.round(0.6 / dt);
      for (let i = 0; i < frames + after; i++) {
        if (i === frames) for (const k of keys) app.keyUp(k);
        app.frame(dt);
        pos.push(app.pose());
      }
      const v = pos.slice(1).map((p, i) => Math.hypot(p.x - pos[i].x, p.z - pos[i].z) / dt);
      const steady = v.slice(frames - Math.round(0.2 / dt), frames).reduce((s, x) => s + x, 0) / Math.round(0.2 / dt);
      const t95 = (v.findIndex((x) => x >= 0.95 * steady) + 1) * dt;
      const t99 = (v.findIndex((x) => x >= 0.99 * steady) + 1) * dt;
      let tStop = null, slide = 0;
      for (let i = frames; i < v.length; i++) {
        slide += v[i] * dt;
        if (v[i] < 1e-6) { tStop = (i - frames) * dt; break; }
      }
      const t98 = (v.slice(frames).findIndex((x) => x < 0.02 * steady)) * dt;
      const acc = v.map((x, i) => (x - (i ? v[i - 1] : 0)) / dt);
      const peak = Math.max(...acc.slice(0, frames));
      return { steady, t95, t99, tStop, t98, slide, firstAcc: acc[0], peakAcc: peak, pos, jitterSteady: Math.max(...v.slice(frames - 30, frames)) - Math.min(...v.slice(frames - 30, frames)) };
    };
    const walk = measureKeys(['KeyW']), run = measureKeys(['KeyW', 'ShiftLeft']);
    const diag = measureKeys(['KeyW', 'KeyD']), diagRun = measureKeys(['KeyW', 'KeyD', 'ShiftLeft']);
    const back = measureKeys(['ArrowDown']);
    results[hz] = { walk, run };
    check(Math.abs(walk.steady - WALK) < 0.01 && Math.abs(run.steady - RUN) < 0.01, `${hz} Hz: walking ${f3(walk.steady)} m/s, running ${f3(run.steady)} m/s (plan: about 1.5 and 3)`);
    check(Math.abs(diag.steady - walk.steady) < 0.005 && Math.abs(diagRun.steady - run.steady) < 0.005, `${hz} Hz: a diagonal is not faster: ${f3(diag.steady)} and ${f3(diagRun.steady)} m/s`);
    check(Math.abs(back.steady - WALK) < 0.01, `${hz} Hz: the down arrow walks back at ${f3(back.steady)} m/s`);
    check(walk.t95 <= 0.22 && run.t95 <= 0.22, `${hz} Hz: full speed (95 %) after ${f3(walk.t95)} s walking, ${f3(run.t95)} s running; 99 % after ${f3(walk.t99)} s (plan: about 0.2 s)`);
    check(walk.tStop !== null && walk.tStop <= 0.17 && run.tStop <= 0.19, `${hz} Hz: stopped after ${f3(walk.tStop)} s walking, ${f3(run.tStop)} s running (below 2 % after ${f3(walk.t98)} s); slide after the key comes up: ${(walk.slide * 100).toFixed(1)} cm walking, ${(run.slide * 100).toFixed(1)} cm running (plan: about 0.15 s)`);
    check(walk.firstAcc < 0.35 * walk.peakAcc, `${hz} Hz: no jerk at the start: the acceleration of the first frame is ${f2(walk.firstAcc)} m/s², the peak ${f2(walk.peakAcc)} m/s²`);
    check(walk.jitterSteady < 1e-6, `${hz} Hz: the speed is steady from frame to frame at full speed (spread ${walk.jitterSteady.toExponential(1)} m/s)`);
    // Turning with the arrow keys.
    {
      const app = new NodeApp(sc);
      app.start({ x: 0, y: 0, z: 0, yaw: 0 });
      app.keyDown('ArrowLeft');
      const yaws = [app.pose().yaw];
      for (let i = 0; i < Math.round(1.5 / dt); i++) { app.frame(dt); yaws.push(app.pose().yaw); }
      const rate = yaws.slice(1).map((y, i) => (y - yaws[i]) / dt);
      const steady = rate.at(-1);
      const t95 = (rate.findIndex((r) => r >= 0.95 * steady) + 1) * dt;
      const moved = Math.hypot(app.pose().x, app.pose().z);
      app.keyUp('ArrowLeft');
      let tStop = 0;
      for (let i = 0; i < 60; i++) { const y0 = app.pose().yaw; app.frame(dt); if (app.pose().yaw === y0) { tStop = i * dt; break; } }
      check(Math.abs((steady * 180) / Math.PI - 120) < 0.5 && t95 < 0.17 && moved < 1e-9, `${hz} Hz: the left arrow turns at ${f2((steady * 180) / Math.PI)}°/s, full rate after ${f3(t95)} s, stops after ${f3(tStop)} s, and does not move the player`);
    }
    // The jump.
    {
      const app = new NodeApp(sc);
      app.start({ x: 0, y: 0, z: 0, yaw: 0 });
      app.keyDown('Space');
      let apex = 0, air = 0;
      for (let i = 0; i < Math.round(1.2 / dt); i++) {
        if (i === 6) app.keyUp('Space');
        app.frame(dt);
        apex = Math.max(apex, app.pose().y - EYE);
        if (!app.player.onGround) air += dt;
      }
      check(Math.abs(apex - JUMP_HEIGHT) < 0.01, `${hz} Hz: a jump reaches ${f3(apex)} m (plan: 0.46 m) and lasts ${f2(air)} s`);
    }
  }
  // The same movement at every frame rate.
  const a = results[60].walk.pos, b = results[120].walk.pos;
  let worst = 0;
  for (let i = 0; i < a.length; i++) {
    const j = i * 2;
    if (j < b.length) worst = Math.max(worst, Math.hypot(a[i].x - b[j].x, a[i].z - b[j].z));
  }
  check(worst < 0.002, `the walk is the same at 60 Hz and 120 Hz: the camera positions differ by at most ${(worst * 1000).toFixed(2)} mm`);
  // The mouse.
  {
    const app = new NodeApp(sc);
    app.start({ x: 0, y: 0, z: 0, yaw: 0 });
    app.mouse(100, 0);
    const exact = Math.abs(app.pose().yaw - -100 * LOOK) < 1e-12;
    const fast = new NodeApp(sc, { lookSpeed: 2 });
    fast.start({ x: 0, y: 0, z: 0, yaw: 0 });
    fast.mouse(100, 0);
    app.mouse(0, -100000);
    const up = app.pose().pitch;
    app.mouse(0, 200000);
    check(exact && Math.abs(fast.pose().yaw - -200 * LOOK) < 1e-12 && Math.abs(up - PITCH_MAX) < 1e-12 && Math.abs(app.pose().pitch + PITCH_MAX) < 1e-12,
      `the mouse turns exactly ${LOOK} rad per pixel (×2 with look=2), at once, and the pitch stops at ±${f2((PITCH_MAX * 180) / Math.PI)}°`);
  }
  return results;
}

// --- Collision sweep ---

// The heights of the floors where a player can stand in a scene.
function levels(sc) {
  const out = [0];
  for (let f = 1; f < sc.floors; f++) out.push(f * sc.storey);
  for (let f = 0; f < sc.floors - 1; f++) out.push(f * sc.storey + sc.storey / 2);
  return out;
}

// The places that a player can reach from the spawn: a flood fill over a grid of 0.2 m cells
// and the floor heights under them. Two neighbour cells connect if both are free for the player
// and their floors differ by less than a step.
function reachable(sc) {
  if (sc.reach) return sc.reach;
  const world = sc.world, G = 0.2;
  const ys = levels(sc);
  const nodes = new Map();
  const key = (ix, iz, g) => `${ix},${iz},${Math.round(g * 50)}`;
  const grounds = (ix, iz) => {
    const x = (ix + 0.5) * G, z = (iz + 0.5) * G;
    const out = new Set();
    for (const lv of ys) {
      const g = world.groundAt(x, z, lv + 0.36);
      if (g > -Infinity && world.penetration(x, z, g) === 0) out.add(g);
    }
    return [...out];
  };
  const queue = [];
  for (const a of Object.values(sc.anchors)) {
    const ix = Math.floor(a.x / G), iz = Math.floor(a.z / G);
    for (const g of grounds(ix, iz)) if (Math.abs(g - a.y) < 0.4) { nodes.set(key(ix, iz, g), g); queue.push([ix, iz, g]); }
  }
  while (queue.length) {
    const [ix, iz, g] = queue.pop();
    for (const [dx, dz] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
      const jx = ix + dx, jz = iz + dz;
      for (const h of grounds(jx, jz)) {
        if (Math.abs(h - g) > 0.36) continue;
        const k = key(jx, jz, h);
        if (nodes.has(k)) continue;
        nodes.set(k, h);
        queue.push([jx, jz, h]);
      }
    }
  }
  sc.reach = (x, z, g) => nodes.has(key(Math.floor(x / G), Math.floor(z / G), g));
  sc.reachCount = nodes.size;
  return sc.reach;
}

function sweep(sc, { approachesPerSide = quick ? 1 : 3, angles = quick ? [-55, 0, 55] : [-70, -45, -20, 0, 20, 45, 70] } = {}) {
  const world = sc.world;
  const reach = reachable(sc);
  const rng = makeRng(7).next;
  const all = [];
  const perFloor = new Map();
  let runs = 0, skipped = 0;
  const DEG = Math.PI / 180;
  const targets = world.solids.filter((s) => s.wall || s.ramp || s.name === 'landing' || s.name === 'bridge' || s.name === 'upper floor');
  for (const s of targets) {
    for (const lv of levels(sc)) {
      if (s.max.y <= lv + 0.01 && !(s.ramp || !s.wall)) continue;
      if (s.min.y >= lv + 1.8) continue;
      // The four sides of the floor rectangle: [point on the side, inward normal, tangent, length].
      const sides = [
        [(t) => [s.min.x, s.min.z + t * (s.max.z - s.min.z)], [1, 0], s.max.z - s.min.z],
        [(t) => [s.max.x, s.min.z + t * (s.max.z - s.min.z)], [-1, 0], s.max.z - s.min.z],
        [(t) => [s.min.x + t * (s.max.x - s.min.x), s.min.z], [0, 1], s.max.x - s.min.x],
        [(t) => [s.min.x + t * (s.max.x - s.min.x), s.max.z], [0, -1], s.max.x - s.min.x],
      ];
      for (const [at, n, len] of sides) {
        const count = Math.min(approachesPerSide, Math.max(1, Math.ceil(len / 0.6)));
        for (let k = 0; k < count; k++) {
          const tt = count === 1 ? 0.5 : (k + 0.15 + rng() * 0.7) / count;
          const [px, pz] = at(tt);
          for (const ang of angles) {
            // The direction of the walk: into the side, turned by the angle.
            const c = Math.cos(ang * DEG), sn = Math.sin(ang * DEG);
            const dx = n[0] * c - n[1] * sn, dz = n[1] * c + n[0] * sn;
            const L = 1.0 + rng() * 0.6;
            const sx = px - dx * L, sz = pz - dz * L;
            const g = world.groundAt(sx, sz, lv + 0.36);
            if (!(g > lv - 0.05 && g <= lv + 0.36) || world.penetration(sx, sz, g) > 0 || !reach(sx, sz, g)) { skipped++; continue; }
            const strafe = runs % 4 === 3;
            const runFast = runs % 2 === 1;
            const yaw = strafe ? Math.atan2(-dz, dx) : Math.atan2(-dx, -dz);
            const hz = runs % 3 === 2 ? 120 : 60;
            const trace = { name: 'sweep', do: [{ press: [strafe ? 'KeyD' : 'KeyW', ...(runFast ? ['ShiftLeft'] : [])] }, { wait: 1.3 }, { release: 'all' }, { wait: 0.25 }] };
            const { rec } = play(sc, trace, hz, { start: { x: sx, y: g, z: sz, yaw } });
            const res = checkFrames(rec, { label: `${s.name} at (${f2(px)}, ${f2(pz)}) level ${f2(lv)} angle ${ang}°${strafe ? ' strafe' : ''}${runFast ? ' run' : ''} ${hz} Hz` });
            runs++;
            const fl = !sc.storey || lv % sc.storey === 0 ? `floor ${Math.round(lv / (sc.storey || 1))}` : `landing ${Math.floor(lv / sc.storey)}`;
            const st = perFloor.get(fl) ?? { runs: 0, fail: 0, maxPen: 0 };
            st.runs++;
            st.maxPen = Math.max(st.maxPen, res.stats.maxPen);
            if (res.failures.length) st.fail++;
            perFloor.set(fl, st);
            all.push(...res.failures.slice(0, 2));
          }
        }
      }
    }
  }
  // Doorways of the hall: from the hall into each room, at angles, aimed at the middle of the
  // opening, and back out.
  let doorRuns = 0, doorMissed = [];
  if (sc.name === 'hall') {
    const H = sc.plan.geometry;
    for (const room of sc.plan.rooms) {
      const s = room.side;
      for (const ang of quick ? [0, 40] : [-50, -25, 0, 25, 50]) {
        for (const offset of [0, 0.9]) {
          const a = ang * DEG;
          const tz = room.z + offset * Math.sign(ang || 1);
          const sx = s * (H.front - 2.6 * Math.cos(a) - 0.3), sz = tz - 2.6 * Math.sin(a);
          const y = room.y;
          const g = world.groundAt(sx, sz, y + 0.36);
          if (!(g > y - 0.05) || world.penetration(sx, sz, g) > 0 || !reach(sx, sz, g)) continue;
          const yaw = Math.atan2(-(s * Math.cos(a)), -Math.sin(a));
          const fast = doorRuns % 2 === 1;
          const trace = { name: 'door', do: [{ press: ['KeyW', ...(fast ? ['ShiftLeft'] : [])] }, { wait: fast ? 1.8 : 3.2 }, { release: 'all' }, { wait: 0.2 }] };
          const { rec, app } = play(sc, trace, doorRuns % 3 === 2 ? 120 : 60, { start: { x: sx, y: g, z: sz, yaw } });
          const res = checkFrames(rec, { label: `doorway of room ${room.index} floor ${room.floor} angle ${ang}° offset ${offset}` });
          all.push(...res.failures.slice(0, 2));
          if (Math.abs(ang) <= 25 && offset === 0 && Math.abs(app.player.x) < H.front + 0.5) doorMissed.push(`room ${room.index} floor ${room.floor} angle ${ang}°: ended at x = ${f2(app.player.x)}`);
          doorRuns++;
        }
      }
    }
  }
  return { runs, skipped, failures: all, perFloor, doorRuns, doorMissed };
}

// --- Random walks ---

function fuzz(sc, seconds, seed) {
  const rng = makeRng(seed).next;
  const world = sc.world;
  // A random free start on a random level.
  const H = sc.plan.geometry;
  const box = sc.name === 'hall' ? [-H.back, H.z0, H.back, H.z1] : sc.name === 'gallery' ? [-H.halfWidth, 0, H.halfWidth, H.length] : sc.name === 'home' ? [-3, -2.6, 3, 2.6] : [-2.2, -2, 2.2, 2];
  const lv = levels(sc);
  let start = null;
  for (let k = 0; k < 500 && !start; k++) {
    const x = box[0] + rng() * (box[2] - box[0]), z = box[1] + rng() * (box[3] - box[1]);
    const y = lv[Math.floor(rng() * lv.length)];
    const g = world.groundAt(x, z, y + 0.36);
    if (g > y - 0.05 && world.penetration(x, z, g) === 0 && reachable(sc)(x, z, g)) start = { x, y: g, z, yaw: rng() * 6.28 };
  }
  const acts = [];
  const keys = ['KeyW', 'KeyW', 'KeyW', 'KeyA', 'KeyD', 'KeyS', 'ArrowUp', 'ArrowLeft', 'ArrowRight'];
  let t = 0;
  while (t < seconds) {
    const hold = 0.1 + rng() * 1.6;
    const ks = [keys[Math.floor(rng() * keys.length)]];
    if (rng() < 0.4) ks.push(keys[Math.floor(rng() * keys.length)]);
    if (rng() < 0.4) ks.push('ShiftLeft');
    acts.push({ press: [...new Set(ks)] });
    if (rng() < 0.5) acts.push({ turn: (rng() * 2 - 1) * 200, over: 0.1 + rng() * 0.5, pitch: (rng() * 2 - 1) * 20 });
    if (rng() < 0.15) acts.push({ jump: true });
    acts.push({ wait: hold });
    if (rng() < 0.7) acts.push({ release: 'all' });
    if (rng() < 0.3) acts.push({ wait: rng() * 0.4 });
    t += hold + 0.3;
  }
  acts.push({ release: 'all' }, { wait: 0.3 });
  const hz = seed % 2 ? 120 : 60;
  const { rec } = play(sc, { name: 'fuzz', do: acts }, hz, { start, jitter: seed % 3 === 0 ? 0.08 : 0, seed });
  return { rec, ...checkFrames(rec, { label: `fuzz ${sc.key} seed ${seed} ${hz} Hz` }) };
}

// --- Main ---

const t0 = Date.now();
if (want('speed')) speedCheck();

if (want('sweep')) {
  console.log('\n# Collision sweep');
  for (const [name, count] of CONFIGS) {
    const sc = buildScene(name, count);
    const t1 = Date.now();
    const r = sweep(sc);
    const floors = [...r.perFloor.entries()].sort((a, b) => a[0].localeCompare(b[0])).map(([f, s]) => `${sc.floors > 1 ? `${f}: ` : ''}${s.runs} walks, deepest overlap ${(s.maxPen * 1000).toFixed(2)} mm`).join('; ');
    check(!r.failures.length, `${sc.key}: ${sc.world.solids.length} solids, ${sc.reachCount} reachable cells; ${floors}${r.doorRuns ? `; ${r.doorRuns} walks through doorways` : ''} (${((Date.now() - t1) / 1000).toFixed(1)} s)`, r.failures);
    if (r.doorRuns) check(!r.doorMissed.length, `${sc.key}: a walk aimed at a doorway goes through it`, r.doorMissed);
  }
}

// --dump=TRACE,SCENE,HZ,T0,T1 prints the frames of one play session between two times.
const dump = args.find((a) => a.startsWith('--dump='))?.slice(7).split(',');
if (dump) {
  const [name, key, hz, t0, t1] = dump;
  const [n, c] = key.split(':');
  const sc = buildScene(n, Number(c));
  // fuzz:SEED dumps a random walk (its frame rate comes from the seed).
  const { rec } = name.startsWith('fuzz:') ? fuzz(sc, quick ? 20 : 60, Number(name.slice(5))) : play(sc, JSON.parse(readFileSync(new URL(`./traces/${name}.json`, import.meta.url), 'utf8')), Number(hz));
  for (const r of rec) if (r.t >= Number(t0) && r.t <= Number(t1)) console.log(JSON.stringify(Object.fromEntries(Object.entries(r).map(([k, v]) => [k, typeof v === 'number' ? +v.toFixed(4) : v]))));
  process.exit(0);
}

if (want('traces')) {
  console.log('\n# Play sessions');
  const dir = new URL('./traces/', import.meta.url);
  const files = readdirSync(dir).filter((f) => f.endsWith('.json')).sort();
  for (const file of files) {
    const trace = JSON.parse(readFileSync(new URL(file, dir), 'utf8'));
    trace.name ??= file.replace(/\.json$/, '');
    const where = trace.scenes.includes('all') ? CONFIGS.map(([n, c]) => `${n}:${c}`) : trace.scenes.filter((k) => CONFIGS.some(([n, c]) => `${n}:${c}` === k));
    for (const key of where) {
      const [n, c] = key.split(':');
      const sc = buildScene(n, Number(c));
      for (const hz of [60, 120]) {
        const { rec, runner } = play(sc, trace, hz);
        const res = checkFrames(rec, { label: `${trace.name} ${key} ${hz} Hz` });
        const times = walkTimes(rec);
        const slowStart = times.starts.filter((s) => s.t95 === null || s.t95 > 0.22 || Math.abs(s.speed - s.target) > 0.02 * s.target);
        const slowStop = times.stops.filter((s) => s.tStop > 0.19);
        const fails = [...runner.failures, ...res.failures, ...slowStart.map((s) => `t=${f2(s.t)} s: a start to ${f2(s.target)} m/s reached ${f2(s.speed)} m/s, 95 % after ${s.t95?.toFixed(3)} s`), ...slowStop.map((s) => `t=${f2(s.t)} s: a stop from ${f2(s.from)} m/s took ${f3(s.tStop)} s`)];
        const startsTxt = times.starts.length ? `${times.starts.length} starts (95 % after at most ${f3(Math.max(...times.starts.map((s) => s.t95 ?? 9)))} s)` : 'no clean start';
        const stopsTxt = times.stops.length ? `${times.stops.length} stops (at most ${f3(Math.max(...times.stops.map((s) => s.tStop)))} s)` : 'no clean stop';
        check(!fails.length, `${trace.name} in ${key} at ${hz} Hz: ${rec.at(-1).t.toFixed(1)} s, ${startsTxt}, ${stopsTxt}, eye ≤ ${res.stats.maxEyeAcc.toFixed(1)} m/s²`, fails);
      }
    }
  }
}

if (want('fuzz')) {
  console.log('\n# Random walks');
  for (const [name, count] of CONFIGS) {
    const sc = buildScene(name, count);
    const fails = [];
    const n = quick ? 2 : 6;
    for (let seed = 1; seed <= n; seed++) fails.push(...fuzz(sc, quick ? 20 : 60, seed + count).failures);
    check(!fails.length, `${sc.key}: ${n} random walks of ${quick ? 20 : 60} s`, fails);
  }
}

console.log(`\n${failures ? `${failures} check(s) failed` : 'all checks passed'} (${((Date.now() - t0) / 1000).toFixed(1)} s)`);
process.exit(failures ? 1 : 0);
