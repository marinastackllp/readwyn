// First-person movement, without three.js, so that Node runs the movement checks (movement.mjs).
//
// W, A, S, D and the up and down arrow keys walk. The left and right arrow keys turn. Shift walks
// faster. Space jumps. The mouse looks around (main.js calls `look`).
//
// The movement runs in fixed steps of 1/240 s, so that it is the same at every frame rate. The
// view interpolates between the last two steps. Each frame calls `update(dt)` and then reads
// `view()`: the eye position and the yaw and pitch of the camera.
//
// - The velocity follows the wanted velocity through a critically damped spring: the acceleration
//   starts at zero (no jerk at the start), the user reaches 95 % of the speed in 0.2 s, and stops
//   in 0.15 s (the speed is then below 0.05 m/s, and it becomes zero). A diagonal is not faster.
// - The player is a circle. Each step pushes the circle out of each blocking solid along the
//   contact normal and removes the velocity into the solid, so that the user slides along a wall
//   at an angle and around a corner.
// - The eye follows the feet up and down a step or a ramp through a smoothing offset, so that a
//   stair has no jolt and no bounce. A jump and a fall move the eye directly.

import { PLAYER } from './world.js';

export const EYE = 1.65;
export const HZ = 240;
const H = 1 / HZ;
export const WALK = 1.5;
export const RUN = 3.0;
export const GRAVITY = 9.81;
export const JUMP_HEIGHT = 0.46;
const JUMP = Math.sqrt(2 * GRAVITY * JUMP_HEIGHT);
// The rates of the springs, in 1/s. A critically damped spring reaches 95 % after 4.74 / rate.
// The view is one step (4 ms) behind the movement, and a frame shows the movement up to it.
const GO = 4.74 / 0.185;
// A stop from a walk reaches the stop speed (3.3 % of the walk) after 5.3 / rate.
const STOP = 5.3 / 0.13;
const AIR = 5;
const STOP_SPEED = 0.05;
export const TURN = (120 * Math.PI) / 180;
const TURN_RATE = 4.74 / 0.15;
const EYE_RATE = 18;
// The feet follow a floor down by at most this much; more is a fall.
const SNAP_DOWN = 0.42;
// The most that one step pushes the player out of a solid, beyond the movement of the step.
const PUSH = 0.02;
// The mouse: radians per pixel at look speed 1. The pitch stops short of straight up and down.
export const LOOK = 0.0022;
export const PITCH_MAX = (85 * Math.PI) / 180;
// A press of Space just before a landing still jumps.
const JUMP_BUFFER = 0.12;

export const MOVE_KEYS = new Set(['KeyW', 'KeyA', 'KeyS', 'KeyD', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Space']);

export class Player {
  constructor(world, { lookSpeed = 1 } = {}) {
    this.world = world;
    this.lookSpeed = lookSpeed;
    this.keys = new Set();
    this.place(0, 0, 0);
  }

  place(x, y, z, yaw = 0, pitch = 0) {
    Object.assign(this, { x, y, z, yaw, pitch, vx: 0, vz: 0, ax: 0, az: 0, vy: 0, turn: 0, turnA: 0, off: 0, offV: 0, onGround: true, jumpAt: -1, time: 0, acc: 0, landings: 0 });
    const g = this.world.groundAt(x, z, y + PLAYER.step);
    if (g > -Infinity && g > y - SNAP_DOWN) this.y = g;
    this.prev = this.snapshot();
  }

  // Takes over from a glide at the camera pose {x, y, z, yaw, pitch}, with the glide's velocity
  // {x, y, z}. The feet go to the floor under the eye; the eye stays where it is and then settles
  // at its height above the floor, so that the camera does not jump.
  takeOver(pose, vel = { x: 0, y: 0, z: 0 }) {
    const feet = pose.y - EYE;
    this.place(pose.x, feet, pose.z, pose.yaw, pose.pitch);
    const g = this.world.groundAt(pose.x, pose.z, feet + PLAYER.step);
    if (g > -Infinity && Math.abs(feet - g) < 0.6) {
      this.y = g;
      this.off = feet - g;
      this.offV = vel.y;
      this.onGround = true;
    } else {
      this.y = feet;
      this.vy = Math.min(0, vel.y);
      this.onGround = false;
    }
    this.vx = vel.x;
    this.vz = vel.z;
    this.prev = this.snapshot();
  }

  keyDown(code) {
    if (code === 'Space' && !this.keys.has('Space')) this.jumpAt = this.time;
    this.keys.add(code);
  }

  keyUp(code) {
    this.keys.delete(code);
  }

  clearKeys() {
    this.keys.clear();
  }

  // A mouse move of (dx, dy) pixels: exact, without smoothing.
  look(dx, dy) {
    const k = LOOK * this.lookSpeed;
    this.yaw -= dx * k;
    this.prev.yaw -= dx * k;
    this.pitch = Math.max(-PITCH_MAX, Math.min(PITCH_MAX, this.pitch - dy * k));
  }

  // The horizontal velocity that the keys ask for.
  wish() {
    const k = this.keys;
    const fwd = (k.has('KeyW') || k.has('ArrowUp') ? 1 : 0) - (k.has('KeyS') || k.has('ArrowDown') ? 1 : 0);
    const side = (k.has('KeyD') ? 1 : 0) - (k.has('KeyA') ? 1 : 0);
    if (!fwd && !side) return { x: 0, z: 0 };
    const sin = Math.sin(this.yaw), cos = Math.cos(this.yaw);
    // Forward is (-sin, -cos); right is (cos, -sin).
    const dx = -sin * fwd + cos * side, dz = -cos * fwd - sin * side;
    const speed = (k.has('ShiftLeft') || k.has('ShiftRight') ? RUN : WALK) / Math.hypot(dx, dz);
    return { x: dx * speed, z: dz * speed };
  }

  get speed() {
    return Math.hypot(this.vx, this.vz);
  }

  snapshot() {
    return { x: this.x, z: this.z, eye: this.y + this.off + EYE, yaw: this.yaw };
  }

  // Advances by one frame of `dt` seconds.
  update(dt) {
    this.acc += Math.min(Math.max(dt, 0), 0.1) * HZ;
    let n = 0;
    while (this.acc >= 1 - 1e-9 && n++ < 30) {
      this.prev = this.snapshot();
      this.step();
      this.acc -= 1;
    }
    this.acc = Math.max(0, Math.min(this.acc, 1));
  }

  // The camera pose of this frame: between the last two steps.
  view() {
    const a = this.acc, p = this.prev, c = this.snapshot();
    const mix = (u, v) => u + (v - u) * a;
    return { x: mix(p.x, c.x), y: mix(p.eye, c.eye), z: mix(p.z, c.z), yaw: mix(p.yaw, c.yaw), pitch: this.pitch };
  }

  step() {
    const k = this.keys;
    const w = this.world;
    this.time += H;

    // Turning with the arrow keys: the turn rate follows the keys through a spring.
    const turnWish = ((k.has('ArrowLeft') ? 1 : 0) - (k.has('ArrowRight') ? 1 : 0)) * TURN;
    this.turnA += (TURN_RATE * TURN_RATE * (turnWish - this.turn) - 2 * TURN_RATE * this.turnA) * H;
    this.turn += this.turnA * H;
    if (!turnWish && Math.abs(this.turn) < 0.02 && Math.abs(this.turnA) < 1) this.turn = this.turnA = 0;
    this.yaw += this.turn * H;

    // Walking: the velocity follows the wanted velocity through a spring.
    const wish = this.wish();
    const wishing = wish.x !== 0 || wish.z !== 0;
    const speed2 = this.vx * this.vx + this.vz * this.vz;
    const rate = !this.onGround ? AIR : wishing && wish.x * wish.x + wish.z * wish.z >= speed2 * 0.999 ? GO : STOP;
    this.ax += (rate * rate * (wish.x - this.vx) - 2 * rate * this.ax) * H;
    this.az += (rate * rate * (wish.z - this.vz) - 2 * rate * this.az) * H;
    this.vx += this.ax * H;
    this.vz += this.az * H;
    // The speed never grows past the wanted speed: a change of the rate of the spring (a jump, a
    // landing, a key) must not make it overshoot.
    const limit = Math.max(Math.hypot(wish.x, wish.z), Math.sqrt(speed2));
    const now = Math.hypot(this.vx, this.vz);
    if (now > limit) {
      this.vx *= limit / now;
      this.vz *= limit / now;
      const along = (this.ax * this.vx + this.az * this.vz) / (limit * limit || 1);
      if (along > 0) {
        this.ax -= along * this.vx;
        this.az -= along * this.vz;
      }
    }
    if (!wishing && this.onGround && speed2 < STOP_SPEED * STOP_SPEED) this.vx = this.vz = this.ax = this.az = 0;

    // Jumping.
    if (this.jumpAt >= 0 && this.time - this.jumpAt <= JUMP_BUFFER + 1e-9 && this.onGround) {
      this.vy = JUMP;
      this.onGround = false;
      this.jumpAt = -1;
    }

    // Moving and sliding: out of each blocking solid along its contact normal.
    this.x += this.vx * H;
    this.z += this.vz * H;
    let budget = PUSH + Math.sqrt(speed2) * H;
    const contacts = [];
    for (let iter = 0; iter < 4 && budget > 0; iter++) {
      w.contacts(this.x, this.z, this.y, PLAYER.radius, contacts);
      if (!contacts.length) break;
      let c = contacts[0];
      for (const o of contacts) if (o.depth > c.depth) c = o;
      const push = Math.min(c.depth + 1e-5, budget);
      budget -= push;
      this.x += c.nx * push;
      this.z += c.nz * push;
      const vn = this.vx * c.nx + this.vz * c.nz;
      if (vn < 0) {
        this.vx -= vn * c.nx;
        this.vz -= vn * c.nz;
      }
      const an = this.ax * c.nx + this.az * c.nz;
      if (an < 0) {
        this.ax -= an * c.nx;
        this.az -= an * c.nz;
      }
    }

    // Up and down: the feet follow the floor, a step, or a ramp; a jump and a fall follow gravity.
    const before = this.y;
    if (this.onGround) {
      const g = w.groundAt(this.x, this.z, this.y + PLAYER.step);
      if (g > -Infinity && g >= this.y - SNAP_DOWN) this.y = g;
      else {
        this.onGround = false;
        this.vy = 0;
      }
    }
    let lifted = 0;
    if (!this.onGround) {
      this.y += this.vy * H - 0.5 * GRAVITY * H * H;
      this.vy -= GRAVITY * H;
      // The feet never go below a walkable surface within a step above them.
      const g = w.groundAt(this.x, this.z, this.y + PLAYER.step);
      if (g > this.y) {
        lifted = g - this.y;
        this.y = g;
        if (this.vy <= 0) {
          this.vy = 0;
          this.onGround = true;
          this.landings++;
        }
      }
    }
    // The eye keeps its height through a change of the floor, then settles.
    const following = this.onGround ? this.y - before : lifted;
    this.off -= following;
    this.off = Math.max(-0.6, Math.min(0.6, this.off));
    this.offV += (-EYE_RATE * EYE_RATE * this.off - 2 * EYE_RATE * this.offV) * H;
    this.off += this.offV * H;
    if (Math.abs(this.off) < 1e-5 && Math.abs(this.offV) < 1e-4) this.off = this.offV = 0;

    // A safety net: never fall out of the world.
    if (this.y < -5) this.place(this.x, 0, this.z, this.yaw, this.pitch);
  }
}
