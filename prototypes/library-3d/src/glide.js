// The camera glides along a smooth path to a view, then looks at a target. Without three.js, so
// that Node replays glides (movement.mjs). Any movement key stops the glide and gives the control
// back to the player (Player.takeOver), with the pose and the velocity of the glide.
//
// A pose is {x, y, z, yaw, pitch}: the eye position and the angles of a camera with the order
// 'YXZ' (a yaw of 0 looks along -z). Points are [x, y, z] or {x, y, z}.

const smooth = (a, b, x) => {
  const t = Math.min(1, Math.max(0, (x - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const P = (p) => (Array.isArray(p) ? { x: p[0], y: p[1], z: p[2] } : { x: p.x, y: p.y, z: p.z });
const dist = (a, b) => Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z);
const lerp = (a, b, t) => ({ x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t, z: a.z + (b.z - a.z) * t });
const wrap = (a) => a - 2 * Math.PI * Math.round(a / (2 * Math.PI));

// The fastest turn of the view during a glide, in radians per second. A glide that must turn
// more takes longer.
export const GLIDE_TURN = 4;
// The acceleration of a glide at its start and at its end, in m/s².
const ACCEL = 2.5;

// The yaw and the pitch of a camera that looks along (dx, dy, dz).
export function anglesOf(dx, dy, dz) {
  return { yaw: Math.atan2(-dx, -dz), pitch: Math.atan2(dy, Math.hypot(dx, dz)) };
}

// A centripetal Catmull-Rom curve through the points, with an arc-length table.
class Curve {
  constructor(pts) {
    this.pts = pts;
    const n = pts.length;
    const at = (i) => (i < 0 ? lerp(pts[0], pts[1], -1) : i >= n ? lerp(pts[n - 1], pts[n - 2], -1) : pts[i]);
    this.segs = [];
    for (let i = 0; i < n - 1; i++) this.segs.push([at(i - 1), at(i), at(i + 1), at(i + 2)]);
    // The arc-length table: about one sample every 2 cm.
    const samples = Math.max(64, Math.min(20000, Math.ceil(this.rough() / 0.02)));
    this.u = [0];
    this.len = [0];
    let prev = this.point(0), total = 0;
    for (let k = 1; k <= samples; k++) {
      const p = this.point(k / samples);
      total += dist(prev, p);
      this.u.push(k / samples);
      this.len.push(total);
      prev = p;
    }
    this.length = total;
  }

  rough() {
    let s = 0;
    for (let i = 1; i < this.pts.length; i++) s += dist(this.pts[i - 1], this.pts[i]);
    return s;
  }

  // The point at a curve parameter t in [0, 1] (not by arc length).
  point(t) {
    const m = this.segs.length;
    const f = Math.min(m - 1e-9, Math.max(0, t * m));
    const i = Math.floor(f);
    return catmull(this.segs[i], f - i);
  }

  // The point at a fraction u of the arc length.
  pointAt(u) {
    const target = Math.min(1, Math.max(0, u)) * this.length;
    let lo = 0, hi = this.len.length - 1;
    while (hi - lo > 1) {
      const mid = (lo + hi) >> 1;
      if (this.len[mid] < target) lo = mid;
      else hi = mid;
    }
    const span = this.len[hi] - this.len[lo];
    const k = span > 0 ? (target - this.len[lo]) / span : 0;
    return this.point(this.u[lo] + (this.u[hi] - this.u[lo]) * k);
  }
}

// One segment of a centripetal Catmull-Rom spline (Barry and Goldman), from p1 to p2.
function catmull([p0, p1, p2, p3], s) {
  const knot = (a, b) => Math.max(1e-4, Math.sqrt(dist(a, b)));
  const t0 = 0, t1 = t0 + knot(p0, p1), t2 = t1 + knot(p1, p2), t3 = t2 + knot(p2, p3);
  const t = t1 + (t2 - t1) * s;
  const mix = (a, b, ta, tb) => lerp(a, b, (t - ta) / (tb - ta));
  const a1 = mix(p0, p1, t0, t1), a2 = mix(p1, p2, t1, t2), a3 = mix(p2, p3, t2, t3);
  const b1 = mix(a1, a2, t0, t2), b2 = mix(a2, a3, t1, t3);
  return mix(b1, b2, t1, t2);
}

export class Glide {
  // `from` is the camera pose at the start; `points` are the path to the final view; `target` is
  // the point to look at at the end. `speed` is the cruising speed; a long path cruises faster, so
  // that the glide takes about `maxDuration` seconds.
  constructor(from, points, target, { speed = 3.6, onDone = null, maxDuration = 8 } = {}) {
    const pts = [P(from), ...points.map(P)];
    // Drops points that are too close to the one before; the curve needs distinct points.
    const clean = [pts[0]];
    for (const p of pts.slice(1)) if (dist(p, clean[clean.length - 1]) > 0.05) clean.push(p);
    if (clean.length === 1) clean.push({ ...clean[0], y: clean[0].y + 0.001 });
    // Long straight parts get points every 4 m, so that the curve does not swing wide at a corner
    // between a long part and a short one.
    for (let i = clean.length - 1; i > 0; i--) {
      const a = clean[i - 1], b = clean[i];
      const n = Math.floor(dist(a, b) / 4);
      for (let k = n - 1; k >= 1; k--) clean.splice(i, 0, lerp(a, b, k / n));
    }
    this.curve = new Curve(clean);
    const L = (this.length = this.curve.length);
    this.target = P(target);
    this.start = { yaw: from.yaw, pitch: from.pitch };
    const last = clean[clean.length - 1];
    const end = anglesOf(this.target.x - last.x, this.target.y - last.y, this.target.z - last.z);

    // Samples along the path: the point, and the direction of the view along the path (toward a
    // point up to 2.5 m ahead; the yaw is unwrapped from the start).
    const n = Math.max(2, Math.min(6000, Math.ceil(L / 0.05)));
    const ds = L / n;
    const look = Math.min(2.5, Math.max(0.3, 0.25 * L));
    const at = (s) => this.curve.pointAt(s / L);
    this.s = [];
    this.yaw = [];
    this.pitch = [];
    const follow = L > 0.6;
    let yaw = this.start.yaw, pitch = this.start.pitch;
    for (let i = 0; i <= n; i++) {
      const s = i * ds;
      if (follow) {
        const p = at(s), q = at(Math.min(L, s + look));
        const dx = q.x - p.x, dy = (q.y - p.y) * 0.4, dz = q.z - p.z;
        if (dx * dx + dy * dy + dz * dz > 1e-4) {
          const a = anglesOf(dx, dy, dz);
          yaw = i ? yaw + wrap(a.yaw - yaw) : this.start.yaw + wrap(a.yaw - this.start.yaw);
          pitch = a.pitch;
        }
      }
      this.s.push(s);
      this.yaw.push(yaw);
      this.pitch.push(pitch);
    }
    this.endYaw = this.yaw[n] + wrap(end.yaw - this.yaw[n]);
    this.endPitch = end.pitch;

    // The speed along the path: from rest, at most ACCEL, up to the cruising speed, and slower
    // where the path turns, so that the view along the path turns at most GLIDE_TURN; then to rest.
    const cruise = Math.max(speed, L / Math.max(1, maxDuration - 2));
    const turn = new Float64Array(n + 1);
    for (let i = 0; i <= n; i++) {
      const a = Math.max(0, i - 1), b = Math.min(n, i + 1);
      turn[i] = Math.max(Math.abs(this.yaw[b] - this.yaw[a]), Math.abs(this.pitch[b] - this.pitch[a])) / ((b - a) * ds || 1);
    }
    const w = Math.max(1, Math.round(0.5 / ds));
    const v = new Float64Array(n + 1);
    for (let i = 0; i <= n; i++) {
      let k = 0;
      for (let j = Math.max(0, i - w); j <= Math.min(n, i + w); j++) k = Math.max(k, turn[j]);
      v[i] = Math.min(cruise, (0.85 * GLIDE_TURN) / Math.max(k, 1e-6));
    }
    v[0] = v[n] = 0;
    for (let i = 1; i <= n; i++) v[i] = Math.min(v[i], Math.sqrt(v[i - 1] ** 2 + 2 * ACCEL * ds));
    for (let i = n - 1; i >= 0; i--) v[i] = Math.min(v[i], Math.sqrt(v[i + 1] ** 2 + 2 * ACCEL * ds));
    // A moving average over about 1 m takes the corners out of the speed (no jerk).
    const sm = new Float64Array(n + 1);
    for (let i = 1; i < n; i++) {
      let sum = 0, cnt = 0;
      for (let j = Math.max(0, i - w); j <= Math.min(n, i + w); j++) { sum += v[j]; cnt++; }
      sm[i] = Math.max(0.02, sum / cnt);
    }
    this.t = [0];
    for (let i = 1; i <= n; i++) this.t.push(this.t[i - 1] + (2 * ds) / (sm[i - 1] + sm[i] || 1e-3));
    this.maxSpeed = Math.max(...sm);
    this.duration = Math.max(0.6, this.t[n]);
    if (this.t[n] < 0.6) this.t = this.t.map((t) => (t * 0.6) / (this.t[n] || 1));

    // The view turns from the start to the path at the start, and from the path to the target at
    // the end, in windows long enough for GLIDE_TURN. A glide whose view still turns too fast
    // takes longer.
    const firstTurn = Math.max(Math.abs(this.yaw[0] - this.start.yaw), Math.abs(this.pitch[0] - this.start.pitch));
    const lastTurn = Math.max(Math.abs(this.endYaw - this.yaw[n]), Math.abs(this.endPitch - this.pitch[n]));
    let wIn = (1.5 * firstTurn) / GLIDE_TURN, wOut = (1.5 * lastTurn) / GLIDE_TURN;
    for (let k = 0; k < 16; k++) {
      const D = this.duration;
      this.turnIn = follow ? Math.min(0.45 * D, Math.max(0.3, wIn)) : 0;
      this.turnOut = follow ? Math.min(0.5 * D, Math.max(0.8, wOut)) : D;
      const { rate, at } = this.fastestTurn();
      if (rate <= GLIDE_TURN) break;
      // A window that turns too fast gets longer; if it cannot, the whole glide gets slower.
      const f = Math.max(1.05, (rate / GLIDE_TURN) * 1.02);
      if (at < this.turnIn && this.turnIn < 0.45 * D) wIn = this.turnIn * f;
      else if (at > D - this.turnOut && this.turnOut < 0.5 * D) wOut = this.turnOut * f;
      else {
        this.t = this.t.map((t) => t * f);
        this.duration *= f;
        this.maxSpeed /= f;
      }
    }
    this.time = 0;
    this.onDone = onDone;
    this.done = false;
    this.pose = { ...P(from), yaw: from.yaw, pitch: from.pitch };
    this.velocity = { x: 0, y: 0, z: 0 };
  }

  // The fastest turn of the view, in radians per second, and its time.
  fastestTurn() {
    const steps = Math.min(4000, Math.max(200, Math.ceil(this.duration * 120)));
    const dt = this.duration / steps;
    let prev = this.poseAt(0), rate = 0, at = 0;
    for (let k = 1; k <= steps; k++) {
      const p = this.poseAt(k * dt);
      const r = Math.max(Math.abs(p.yaw - prev.yaw), Math.abs(p.pitch - prev.pitch)) / dt;
      if (r > rate) { rate = r; at = k * dt; }
      prev = p;
    }
    return { rate, at };
  }

  // The pose at time `time` (seconds from the start).
  poseAt(time) {
    const T = this.t, n = T.length - 1;
    const tt = Math.min(Math.max(time, 0), T[n]);
    let lo = 0, hi = n;
    while (hi - lo > 1) {
      const mid = (lo + hi) >> 1;
      if (T[mid] <= tt) lo = mid;
      else hi = mid;
    }
    const k = T[hi] > T[lo] ? (tt - T[lo]) / (T[hi] - T[lo]) : 0;
    const s = this.s[lo] + (this.s[hi] - this.s[lo]) * k;
    const p = this.curve.pointAt(this.length ? s / this.length : 0);
    let yaw = this.yaw[lo] + (this.yaw[hi] - this.yaw[lo]) * k;
    let pitch = this.pitch[lo] + (this.pitch[hi] - this.pitch[lo]) * k;
    const D = this.duration;
    // Looks along the path, then turns to the target near the end.
    if (this.turnIn > 0) {
      const a = smooth(0, this.turnIn, time);
      yaw = this.start.yaw + (yaw - this.start.yaw) * a;
      pitch = this.start.pitch + (pitch - this.start.pitch) * a;
    }
    const b = smooth(D - this.turnOut, D, time);
    yaw += (this.endYaw - yaw) * b;
    pitch += (this.endPitch - pitch) * b;
    return { x: p.x, y: p.y, z: p.z, yaw, pitch };
  }

  // Advances by `dt` seconds. Returns true when the glide is done.
  update(dt) {
    if (this.done) return true;
    const before = this.pose;
    this.time = Math.min(this.duration, this.time + dt);
    this.pose = this.poseAt(this.time);
    if (dt > 0) this.velocity = { x: (this.pose.x - before.x) / dt, y: (this.pose.y - before.y) / dt, z: (this.pose.z - before.z) / dt };
    if (this.time >= this.duration) {
      this.velocity = { x: 0, y: 0, z: 0 };
      this.done = true;
      this.onDone?.();
    }
    return this.done;
  }
}
