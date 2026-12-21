// Recorded input traces and their checks, without three.js, so that Node (movement.mjs) and the
// page (main.js, `run=NAME`) play the same traces.
//
// A trace (traces/*.json) is {name, about, scenes, start, do}. `scenes` lists where it plays, for
// example ["nook:22", "hall:60000"], or ["all"]. `start` is an anchor (see `anchors`). `do` is a
// list of actions that play one after the other, like a person at the keyboard and the mouse:
//
// | Action | What it does |
// |---|---|
// | {"press": ["KeyW", "ShiftLeft"]} | Presses keys and holds them. |
// | {"release": ["KeyW"]} or {"release": "all"} | Lets keys up. |
// | {"wait": 1.5} | Waits 1.5 s. |
// | {"turn": 90, "over": 0.4, "pitch": -10} | Moves the mouse: 90° to the left (negative: right) and 10° down, over 0.4 s, in whole pixels. |
// | {"face": "door0", "over": 0.4} | Turns with the mouse toward an anchor or a point [x, z]. |
// | {"walkTo": "stairfoot", "run": true, "within": 0.5} | Holds W (and Shift) and steers with the mouse toward an anchor or a point until it is near. |
// | {"jump": true} | Taps Space. |
// | {"glide": 0.9, "interrupt": 0.8, "key": "KeyW"} | Glides to a book (a fraction of the books, an index, "first", or "last"); with `interrupt`, presses `key` after that time, which stops the glide. |
// | {"room": 3} | Glides to a room or a run (as a click on its sign). |
// | {"search": 0.5} | Searches for a book: glides to it, then takes it out. |
// | {"take": "aimed"} or {"take": 120} | Takes out the book under the crosshair, or a given book. |
// | {"putBack": true} | Puts the book back. |
//
// The app is an adapter with: keyDown(code), keyUp(code), mouse(dx, dy), pose(), lookSpeed,
// anchor(name), glideToBook(i), glideToRoom(k), search(i), take(i | 'aimed'), putBack(), gliding,
// taking, bookCount, roomCount.

import { EYE, LOOK, RUN, WALK, TURN, JUMP_HEIGHT, GRAVITY } from './player.js';
import { GLIDE_TURN } from './glide.js';
import { PLAYER } from './world.js';
import { SPAWN, floorStart } from './solids.js';
import { BAY } from './dims.js';

const wrap = (a) => a - 2 * Math.PI * Math.round(a / (2 * Math.PI));
const smooth = (t) => (t <= 0 ? 0 : t >= 1 ? 1 : t * t * (3 - 2 * t));
const DEG = Math.PI / 180;

// Named places of each scene: feet at (x, y, z), and a yaw (0 looks along -z, π/2 along -x).
export function anchors(name, plan) {
  const a = { spawn: { ...SPAWN[name] } };
  if (name === 'nook') {
    a.shelf = { x: -0.85, y: 0, z: -0.95, yaw: 0 };
    a.chair = { x: 1.6, y: 0, z: 1.3, yaw: 0.75 };
    a.corner = { x: -1.7, y: 0, z: 1.5, yaw: 0 };
  } else if (name === 'home') {
    a.shelf = { x: -0.9, y: 0, z: -1.5, yaw: 0 };
    a.ladder = { x: 1.25, y: 0, z: 0.0, yaw: 0 };
    a.window = { x: 2.3, y: 0, z: -1.6, yaw: -Math.PI / 2 };
  } else if (name === 'gallery') {
    const G = plan.geometry, hw = G.halfWidth, D = BAY.depth;
    a.aisle = { x: hw - D - 1.45, y: 0, z: 1.5, yaw: Math.PI };
    a.aisleR = { x: -(hw - D - 1.45), y: 0, z: 1.5, yaw: Math.PI };
    a.far = { x: 0, y: 0, z: G.length - 4.0, yaw: 0 };
    a.run0 = { x: hw - D - 1.1, y: 0, z: plan.runs[0].z, yaw: -Math.PI / 2 };
    a.middle = { x: 0, y: 0, z: plan.tables.length ? plan.tables[0].z - plan.tables[0].length / 2 - 1.25 : 2, yaw: Math.PI };
    const last = plan.tables.at(-1);
    a.crossLast = { x: 0, y: 0, z: last ? last.z + last.length / 2 + 1.25 : 3, yaw: 0 };
    a.aisleFar = { x: hw - D - 1.45, y: 0, z: G.length - 4.5, yaw: 0 };
    a.aisleRFar = { x: -(hw - D - 1.45), y: 0, z: G.length - 4.5, yaw: 0 };
  } else if (name === 'hall') {
    const H = plan.geometry;
    const zc = (i) => H.zWall(i) + H.wall + H.roomWidth / 2;
    a.door0 = { x: H.nave - 2.5, y: 0, z: zc(0), yaw: -Math.PI / 2 };
    a.room0 = { x: H.front + 1.0, y: 0, z: zc(0) - 1.6, yaw: -Math.PI / 2 };
    a.back0 = { x: H.back - 1.0, y: 0, z: zc(0) - 2.2, yaw: -Math.PI / 2 };
    a.door1R = { x: -(H.nave - 2.5), y: 0, z: zc(1), yaw: Math.PI / 2 };
    a.room1R = { x: -(H.front + 1.0), y: 0, z: zc(1) + 1.6, yaw: Math.PI / 2 };
    a.end = { x: 0, y: 0, z: (H.floors > 1 ? H.zBridge : H.z1) - 1.5, yaw: Math.PI };
    for (let f = 1; f < H.floors; f++) {
      a[`gallery${f}`] = floorStart(plan, f);
      a[`door0f${f}`] = { x: H.nave - 1.5, y: f * H.storey, z: zc(0), yaw: -Math.PI / 2 };
      a[`room0f${f}`] = { x: H.front + 1.0, y: f * H.storey, z: zc(0) - 1.6, yaw: -Math.PI / 2 };
      a[`bridge${f}`] = { x: (H.spine + H.stairHalf) / 2, y: f * H.storey, z: (H.zBridge + H.zs) / 2, yaw: Math.PI };
    }
    if (H.floors > 1) {
      const xa = -(H.spine + H.stairHalf) / 2, xb = -xa;
      a.stairfoot = { x: xa, y: 0, z: H.zs - 1.5, yaw: Math.PI };
      a.stairA = { x: xa, y: 0, z: H.zs - 0.5, yaw: Math.PI };
      a.landing = { x: 0, y: H.storey / 2, z: H.ze + H.landing / 2, yaw: 0 };
      a.landingA = { x: xa, y: H.storey / 2, z: H.ze + H.landing / 2, yaw: Math.PI };
      a.landingB = { x: xb, y: H.storey / 2, z: H.ze + H.landing / 2, yaw: 0 };
      a.topB = { x: xb, y: H.storey, z: H.zs - 0.6, yaw: 0 };
    }
  }
  return a;
}

const bookIndex = (spec, count) => {
  if (spec === 'first') return 0;
  if (spec === 'last') return count - 1;
  if (typeof spec === 'number' && spec < 1) return Math.min(count - 1, Math.floor(spec * count));
  return Math.min(count - 1, Math.max(0, Math.round(spec)));
};

export class TraceRunner {
  constructor(trace, app) {
    this.trace = trace;
    this.app = app;
    this.queue = trace.do.slice();
    this.cur = null;
    this.time = 0;
    this.done = false;
    this.failures = [];
    this.held = new Set();
    this.rem = { x: 0, y: 0 };
  }

  // Mouse pixels for a turn of `yaw` and `pitch` radians, in whole pixels like a real mouse.
  mouseFor(yaw, pitch) {
    const k = LOOK * (this.app.lookSpeed ?? 1);
    this.rem.x += -yaw / k;
    this.rem.y += -pitch / k;
    const dx = Math.trunc(this.rem.x), dy = Math.trunc(this.rem.y);
    this.rem.x -= dx;
    this.rem.y -= dy;
    if (dx || dy) this.app.mouse(dx, dy);
  }

  down(code) {
    this.held.add(code);
    this.app.keyDown(code);
  }

  up(code) {
    this.held.delete(code);
    this.app.keyUp(code);
  }

  point(target) {
    if (Array.isArray(target)) return { x: target[0], z: target[1] };
    const p = this.app.anchor(target);
    if (!p) throw new Error(`no anchor ${target}`);
    return p;
  }

  // One frame: plays the actions that are due, before the app updates.
  frame(dt) {
    if (this.done) return;
    this.time += dt;
    for (let guard = 0; guard < 64; guard++) {
      if (!this.cur) {
        if (!this.queue.length) {
          this.done = true;
          return;
        }
        this.cur = this.begin(this.queue.shift());
        if (this.cur(0)) { this.cur = null; continue; }
        return;
      }
      if (this.cur(dt)) { this.cur = null; dt = 0; continue; }
      return;
    }
  }

  // Returns the step function of an action: called each frame with dt, true when the action ends.
  begin(act) {
    const app = this.app;
    let t = 0;
    if (act.press) return () => { for (const c of [act.press].flat()) this.down(c); return true; };
    if (act.release) return () => {
      for (const c of act.release === 'all' ? [...this.held] : [act.release].flat()) this.up(c);
      return true;
    };
    if (act.wait !== undefined) return (dt) => (t += dt) >= act.wait - 1e-9;
    if (act.turn !== undefined || act.face !== undefined) {
      const over = act.over ?? 0.35;
      let yaw = (act.turn ?? 0) * DEG, pitch = (act.pitch ?? 0) * DEG;
      if (act.face !== undefined) {
        const p = app.pose(), q = this.point(act.face);
        yaw = wrap(Math.atan2(-(q.x - p.x), -(q.z - p.z)) - p.yaw);
        pitch = -p.pitch;
      }
      let done = 0;
      return (dt) => {
        t += dt;
        const s = smooth(t / over);
        this.mouseFor((s - done) * yaw, (s - done) * pitch);
        done = s;
        return t >= over;
      };
    }
    if (act.walkTo !== undefined) {
      const target = this.point(act.walkTo);
      const within = act.within ?? 0.5, timeout = act.timeout ?? 30, maxTurn = (act.maxTurn ?? 240) * DEG;
      let started = false;
      return (dt) => {
        if (!started) {
          this.down('KeyW');
          if (act.run) this.down('ShiftLeft');
          started = true;
        }
        t += dt;
        const p = app.pose();
        const dx = target.x - p.x, dz = target.z - p.z;
        if (Math.hypot(dx, dz) < within || t > timeout) {
          if (t > timeout) this.failures.push(`walkTo ${JSON.stringify(act.walkTo)} did not arrive in ${timeout} s (at ${p.x.toFixed(2)}, ${p.z.toFixed(2)})`);
          this.up('KeyW');
          if (act.run) this.up('ShiftLeft');
          return true;
        }
        const e = wrap(Math.atan2(-dx, -dz) - p.yaw);
        const rate = Math.max(-maxTurn, Math.min(maxTurn, e * 6));
        this.mouseFor(rate * dt, 0);
        return false;
      };
    }
    if (act.jump) return (dt) => {
      if (t === 0 && !this.held.has('Space')) this.down('Space');
      t += dt;
      if (t >= 0.1) { this.up('Space'); return true; }
      return false;
    };
    if (act.glide !== undefined) {
      let started = false;
      return (dt) => {
        if (!started) { app.glideToBook(bookIndex(act.glide, app.bookCount)); started = true; return false; }
        t += dt;
        if (act.interrupt !== undefined && t >= act.interrupt) { this.down(act.key ?? 'KeyW'); return true; }
        return !app.gliding;
      };
    }
    if (act.room !== undefined) {
      let started = false;
      return (dt) => {
        if (!started) { app.glideToRoom(Math.min(app.roomCount - 1, act.room)); started = true; return false; }
        t += dt;
        if (act.interrupt !== undefined && t >= act.interrupt) { this.down(act.key ?? 'KeyW'); return true; }
        return !app.gliding;
      };
    }
    if (act.search !== undefined) {
      let started = false;
      return (dt) => {
        if (!started) { app.search(bookIndex(act.search, app.bookCount)); started = true; return false; }
        t += dt;
        return !app.gliding && app.taking;
      };
    }
    if (act.take !== undefined) return () => { app.take(act.take === 'aimed' ? 'aimed' : bookIndex(act.take, app.bookCount)); return true; };
    if (act.putBack) return () => { app.putBack(); return true; };
    if (act.mark) return () => true;
    throw new Error(`unknown action ${JSON.stringify(act)}`);
  }
}

// --- Frames and their checks ---

// One frame of a recording: the camera pose and the state of the player after the frame.
export function recordFrame(rec, { t, dt, pose, player, world, gliding, glideMax, taking, mouseYaw, mousePitch }) {
  const feet = player.y;
  const wish = player.wish();
  const wishing = !gliding && !taking && (wish.x !== 0 || wish.z !== 0);
  let open = false, pen = 0;
  if (!gliding) {
    pen = world.penetration(player.x, player.z, feet);
    if (wishing) {
      const m = Math.hypot(wish.x, wish.z);
      open = world.penetration(player.x + (wish.x / m) * 0.05, player.z + (wish.z / m) * 0.05, feet) === 0;
    }
  }
  const inFloor = !gliding && world.groundAt(player.x, player.z, feet + PLAYER.step - 0.01) > feet + 0.002;
  // A glide keeps the camera 0.15 m from every solid.
  const gpen = gliding ? world.penetration(pose.x, pose.z, pose.y - EYE, 0.15) : 0;
  rec.push({
    t, dt, x: pose.x, y: pose.y, z: pose.z, yaw: pose.yaw, pitch: pose.pitch,
    feet, onGround: player.onGround, landings: player.landings, speed: player.speed, wish: Math.hypot(wish.x, wish.z), wx: wish.x, wz: wish.z, wishing, open, pen, inFloor, gpen,
    gliding, glideMax: glideMax ?? 0, taking, mouseYaw: mouseYaw ?? 0, mousePitch: mousePitch ?? 0,
  });
}

const JUMP_AIR = (2 * Math.sqrt(2 * GRAVITY * JUMP_HEIGHT)) / GRAVITY;

// Checks a recording. Returns {failures: [...], stats}.
export function checkFrames(rec, { label = '' } = {}) {
  const fail = [];
  const add = (i, msg) => {
    if (fail.length < 40) fail.push(`${label} t=${rec[i].t.toFixed(3)} s: ${msg}`);
    else if (fail.length === 40) fail.push(`${label}: more failures`);
  };
  let stuckSince = null, airSince = null;
  // The highest speed that a frame may have: the running speed, or the speed of a glide that a key
  // stopped, as it fades.
  let cap = RUN;
  const stats = { frames: rec.length, maxPen: 0, maxEyeAcc: 0, stuck: 0, jumps: 0, maxSpeed: 0, overshoot: 0 };
  // Frames near a jump or a landing, where the eye may change its vertical speed at once.
  const ballistic = rec.map((r) => !r.onGround);
  const nearBallistic = (i) => {
    for (let k = Math.max(0, i - 4); k <= Math.min(rec.length - 1, i + 4); k++) if (ballistic[k]) return true;
    return false;
  };
  for (let i = 0; i < rec.length; i++) {
    const r = rec[i], p = rec[i - 1];
    const player = !r.gliding && !r.taking;
    if (player && r.pen > 0.001) add(i, `inside a solid by ${(r.pen * 1000).toFixed(1)} mm at (${r.x.toFixed(2)}, ${r.z.toFixed(2)})`);
    stats.maxPen = Math.max(stats.maxPen, player ? r.pen : 0);
    if (r.gpen > 0.01) add(i, `the glide passes ${(r.gpen * 100).toFixed(0)} cm into a solid at (${r.x.toFixed(2)}, ${r.y.toFixed(2)}, ${r.z.toFixed(2)})`);
    if (r.inFloor) add(i, `the feet are inside a floor at (${r.x.toFixed(2)}, ${r.feet.toFixed(2)}, ${r.z.toFixed(2)})`);
    if (r.feet < -0.01) add(i, `the feet fell below the floor (${r.feet.toFixed(2)})`);
    cap = r.gliding ? Math.max(RUN, r.glideMax) : Math.max(RUN, cap * Math.exp(-4 * r.dt));
    if (player && r.onGround) stats.maxSpeed = Math.max(stats.maxSpeed, r.speed);
    if (player && r.onGround && r.speed > cap * 1.01) add(i, `speed ${r.speed.toFixed(2)} m/s is above the running speed (or the fading speed of a glide)`);
    // A fall: in the air longer than a jump.
    if (!r.onGround && !r.gliding) {
      // A landing and a new jump within one frame start a new time in the air.
      if (p && r.landings !== p.landings) airSince = r.t - r.dt;
      airSince ??= r.t - r.dt;
      if (r.t - airSince > JUMP_AIR + 0.08) { add(i, `in the air for ${(r.t - airSince).toFixed(2)} s: a fall`); airSince = Infinity; }
    } else airSince = null;
    // Stuck: a movement key is held, the way is open, and the player does not move.
    if (player && r.wishing && r.open && r.onGround && r.speed < 0.05) {
      stuckSince ??= r.t;
      if (r.t - stuckSince > 0.1) { add(i, `stuck at (${r.x.toFixed(2)}, ${r.z.toFixed(2)}) while a key is held and the way is open`); stats.stuck++; stuckSince = Infinity; }
    } else stuckSince = null;
    if (!p) continue;
    const dt = r.dt;
    // Sudden jumps of the camera position.
    const dh = Math.hypot(r.x - p.x, r.z - p.z), dv = Math.abs(r.y - p.y);
    const glide = r.gliding || p.gliding;
    const maxH = glide ? Math.max(r.glideMax, p.glideMax, RUN) * 1.1 * dt + 0.003 : cap * 1.05 * dt + 0.002;
    // A jump (3 m/s) from a stair that the eye climbs (up to 1.5 m/s).
    const maxV = glide ? Math.max(r.glideMax, p.glideMax, RUN) * 1.1 * dt + 0.003 : 4.8 * dt + 0.002;
    if (dh > maxH || dv > maxV) { add(i, `the camera jumped by ${(dh * 100).toFixed(1)} cm across and ${(dv * 100).toFixed(1)} cm up or down in one frame`); stats.jumps++; }
    // Sudden turns: beyond the mouse and the turning keys.
    const dyaw = Math.abs(r.yaw - p.yaw - r.mouseYaw), dpitch = Math.abs(r.pitch - p.pitch - r.mousePitch);
    const maxYaw = glide ? GLIDE_TURN * 1.05 * dt + 1e-4 : TURN * 1.05 * dt + 1e-4;
    if (dyaw > maxYaw || (!glide && dpitch > 1e-4)) add(i, `the view turned by ${(dyaw / DEG).toFixed(1)}° in one frame without the mouse`);
    // The height of the eye changes smoothly on the ground: no jolt on a stair, no bounce.
    const n = rec[i + 1];
    if (n && !r.gliding && !p.gliding && !n.gliding && !nearBallistic(i) && Math.abs(n.dt - dt) < 1e-6) {
      const acc = (n.y - 2 * r.y + p.y) / (dt * dt);
      stats.maxEyeAcc = Math.max(stats.maxEyeAcc, Math.abs(acc));
      if (Math.abs(acc) > 12) add(i, `the eye height jolts: ${acc.toFixed(1)} m/s²`);
    }
    if (player && r.onGround && !nearBallistic(i)) {
      // Overshoot: the eye leaves the range of the floor heights of the last half second.
      let lo = Infinity, hi = -Infinity;
      for (let k = i; k >= 0 && rec[k].t > r.t - 0.5; k--) { lo = Math.min(lo, rec[k].feet); hi = Math.max(hi, rec[k].feet); }
      const over = Math.max(r.y - (hi + EYE), lo + EYE - r.y, 0);
      stats.overshoot = Math.max(stats.overshoot, over);
      if (over > 0.002) add(i, `the eye bounces ${(over * 1000).toFixed(1)} mm past the floor height`);
    }
  }
  return { failures: fail, stats };
}

// The speeds and the times of each walk from a standstill with an open way, and of each stop.
export function walkTimes(rec) {
  const out = { starts: [], stops: [] };
  for (let i = 1; i < rec.length; i++) {
    const r = rec[i], p = rec[i - 1];
    // A start: the wish goes from zero to a speed while the player stands.
    if (r.wishing && !p.wishing && p.speed < 0.01 && r.onGround) {
      const target = r.wish;
      let t95 = null, end = null, clean = true;
      for (let k = i; k < rec.length && rec[k].t - r.t < 0.6; k++) {
        const q = rec[k];
        // Only a straight walk on open ground: no wall in the way, no turn.
        if (!q.wishing || Math.abs(q.wx - r.wx) + Math.abs(q.wz - r.wz) > 1e-6 || !q.open || !q.onGround || (k > i && Math.abs(q.yaw - rec[k - 1].yaw) > 1e-9)) { clean = false; break; }
        if (t95 === null && q.speed >= 0.95 * target) t95 = q.t - p.t;
        end = q;
      }
      if (clean && end && end.t - r.t > 0.5) out.starts.push({ t: r.t, target, t95, speed: end.speed });
    }
    // A stop: the wish goes to zero while the player walks at a steady speed.
    if (!r.wishing && p.wishing && p.onGround && p.speed > 0.9 * p.wish && !r.gliding && !r.taking) {
      let tStop = null, clean = true, dist = 0;
      for (let k = i; k < rec.length && rec[k].t - r.t < 0.5; k++) {
        const q = rec[k];
        if (q.wishing || q.gliding || q.taking || !q.onGround) { clean = false; break; }
        dist += Math.hypot(q.x - rec[k - 1].x, q.z - rec[k - 1].z);
        if (q.speed === 0) { tStop = q.t - p.t; break; }
      }
      if (clean && tStop !== null) out.stops.push({ t: r.t, from: p.speed, tStop, slide: dist });
    }
  }
  return out;
}

export { WALK, RUN };
