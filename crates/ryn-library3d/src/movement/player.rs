//! The player: first-person movement with collision, and the camera that follows it
//! (`docs/library/3d.md`, "Camera and movement").
//!
//! The simulation runs in fixed steps of [`TICK`], whatever the frame rate. The camera
//! interpolates between the last two steps, so the movement is the same at 60 Hz, at
//! 120 Hz, and with uneven frames.

use std::f64::consts::PI;

use super::world::World;
use super::{EYE, HEIGHT, STEP, Vec3, spring};

pub const WALK_SPEED: f64 = 1.5;
/// The speed with Shift.
pub const RUN_SPEED: f64 = 3.0;
pub const TURN_SPEED: f64 = 120.0 * PI / 180.0;
pub const JUMP_HEIGHT: f64 = 0.46;
pub const GRAVITY: f64 = 9.81;
pub const TICK: f64 = 1.0 / 240.0;
/// The view stops 1° short of straight up and straight down.
pub const MAX_PITCH: f64 = 89.0 * PI / 180.0;
/// The default look speed: the turn of the view for one point of mouse movement.
pub const LOOK_SPEED: f64 = 0.0022;

/// The rate of the speed toward the speed of the keys while a key is held. The speed
/// follows a critically damped curve: it starts with no jerk, has no overshoot, and
/// reaches 95 % after 4.74 / rate seconds (0.2 s).
pub const START_RATE: f64 = 23.7;
/// The rate when no key is held: the speed falls to 5 % in 0.15 s.
pub const STOP_RATE: f64 = 31.6;
/// The rate in the air: a jump keeps most of its speed.
pub const AIR_RATE: f64 = 4.0;
/// The camera height after a step up or down goes through two filters: a first-order lag
/// with this rate, then a critically damped spring with [`CAMERA_RATE`]. The camera rises
/// smoothly over a stair: its speed and its acceleration have no jump at a step, and it
/// does not overshoot at the top. Together they lag about 0.18 s behind the feet.
pub const CAMERA_LAG_RATE: f64 = 20.0;
pub const CAMERA_RATE: f64 = 15.0;
/// After a long stall, the simulation catches up by at most this time, so that it does
/// not fall behind for ever.
pub const MAX_CATCH_UP: f64 = 0.25;
/// The height of the eye above the feet in a crouch (C): a person who squats on the heels
/// with the back upright, to read the bottom shelves.
pub const CROUCH_EYE: f64 = 1.0;
/// The height of the eye above the feet on tiptoe (V): the heels 8 cm up, and the back and
/// the neck stretched about 5 cm, to read the top shelves.
pub const TIPTOE_EYE: f64 = 1.78;
/// A tiptoe keeps the eye this far under a solid above it, as the head keeps the eye
/// 0.15 m under a ceiling while the player stands ([`HEIGHT`] − [`EYE`]).
pub const HEAD_ROOM: f64 = HEIGHT - EYE;
/// A tiptoe that would rise less than this does not happen.
pub const MIN_TIPTOE: f64 = 0.02;
/// The eye never comes nearer than this to a solid above it: more than the near plane of
/// the camera (5 cm), so that the camera never sees through a shelf.
pub const EYE_CLEARANCE: f64 = 0.06;
/// The change of the eye height between the stances goes through two filters, as a step
/// does: a first-order lag with this rate, then a critically damped spring with
/// [`STANCE_RATE`]. A crouch reaches 95 % in about 0.63 s, at most 1.8 m/s and 15 m/s²:
/// a person goes down and up at about this pace.
pub const STANCE_LAG_RATE: f64 = 10.0;
pub const STANCE_RATE: f64 = 10.0;

/// The keys that are down, as the UI maps them: W and the up arrow walk forward, S and the
/// down arrow walk back, A and D walk to the side, the left and right arrows turn. C
/// (`crouch`) and V (`tiptoe`) change the stance when they go down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Input {
    pub forward: bool,
    pub back: bool,
    pub left: bool,
    pub right: bool,
    pub turn_left: bool,
    pub turn_right: bool,
    pub run: bool,
    pub jump: bool,
    pub crouch: bool,
    pub tiptoe: bool,
}

impl Input {
    /// True if a key that moves or turns the player is down. Such a key stops a glide.
    pub fn moves(&self) -> bool {
        self.forward
            || self.back
            || self.left
            || self.right
            || self.turn_left
            || self.turn_right
            || self.jump
    }

    /// True if a key that moves the player on the floor or jumps is down: such a key ends
    /// a crouch or a tiptoe.
    pub fn walks(&self) -> bool {
        self.forward || self.back || self.left || self.right || self.jump
    }
}

/// How the player stands: the height of the eye. C crouches, or stands up from a crouch; V
/// rises on tiptoe, or stands from a tiptoe. A press changes the stance only on the ground.
/// A movement key stands: Space in a crouch stands up and jumps at once. A turn keeps the
/// stance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Stance {
    /// The eye at [`EYE`].
    #[default]
    Stand,
    /// The eye at [`CROUCH_EYE`].
    Crouch,
    /// The eye at [`TIPTOE_EYE`], or lower under a solid.
    Tiptoe,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pose {
    pub eye: Vec3,
    /// The turn about the vertical axis. 0 looks along -z; a positive yaw turns left.
    pub yaw: f64,
    /// The tilt up (positive) or down.
    pub pitch: f64,
}

impl Pose {
    pub fn direction(&self) -> Vec3 {
        let c = self.pitch.cos();
        Vec3::new(-self.yaw.sin() * c, self.pitch.sin(), -self.yaw.cos() * c)
    }

    pub fn looking_at(eye: Vec3, target: Vec3) -> Pose {
        let d = target - eye;
        let flat = d.flat_length();
        let yaw = if flat > 1e-9 { (-d.x).atan2(-d.z) } else { 0.0 };
        Pose {
            eye,
            yaw,
            pitch: d.y.atan2(flat).clamp(-MAX_PITCH, MAX_PITCH),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct State {
    feet: Vec3,
    /// The speed on the floor, and its rate of change.
    vx: f64,
    vz: f64,
    ax: f64,
    az: f64,
    vy: f64,
    on_ground: bool,
    yaw: f64,
    turn: f64,
    turn_rate: f64,
    /// The camera height relative to the eye height over the feet, after a step, and its
    /// rate of change. `camera_lag` is the output of the first filter.
    camera: f64,
    camera_rate: f64,
    camera_lag: f64,
    /// The eye height of the stance relative to [`EYE`], its rate of change, and the
    /// output of its first filter.
    stance: f64,
    stance_rate: f64,
    stance_lag: f64,
}

#[derive(Debug, Clone)]
pub struct Player {
    cur: State,
    prev: State,
    pitch: f64,
    /// The time that the simulation has not run yet: less than one tick.
    clock: f64,
    jump_down: bool,
    /// The last place where the player stood: the player goes back there if it falls out
    /// of the world.
    safe: Vec3,
    stance: Stance,
    /// C and V as the last frame gave them, and a press that the next step takes: a press
    /// counts once, also in a frame that runs no step.
    crouch_down: bool,
    tiptoe_down: bool,
    crouch_pressed: bool,
    tiptoe_pressed: bool,
}

impl Player {
    /// A player with the feet at `feet`, looking along `yaw`. The feet go down to the
    /// ground under them, or up onto a step.
    pub fn new(world: &World, feet: Vec3, yaw: f64) -> Player {
        let mut feet = feet;
        let ground = world.ground(feet.x, feet.z, feet.y + STEP);
        let on_ground = ground.is_some_and(|g| (feet.y - g).abs() <= STEP);
        if on_ground && let Some(g) = ground {
            feet.y = g;
        }
        let state = State {
            feet,
            vx: 0.0,
            vz: 0.0,
            ax: 0.0,
            az: 0.0,
            vy: 0.0,
            on_ground,
            yaw,
            turn: 0.0,
            turn_rate: 0.0,
            camera: 0.0,
            camera_rate: 0.0,
            camera_lag: 0.0,
            stance: 0.0,
            stance_rate: 0.0,
            stance_lag: 0.0,
        };
        Player {
            cur: state,
            prev: state,
            pitch: 0.0,
            clock: 0.0,
            jump_down: false,
            safe: feet,
            stance: Stance::Stand,
            crouch_down: false,
            tiptoe_down: false,
            crouch_pressed: false,
            tiptoe_pressed: false,
        }
    }

    /// The player that takes over from the camera at `pose`, at the end of a glide or when
    /// a key stops it, or after the reader. The camera does not move: the feet go below
    /// the eye, and a small difference to the ground is smoothed like a step. An eye at the
    /// height of a crouch or of a tiptoe above the floor (the user clicked "Read" there)
    /// keeps that stance. If the pose is inside a solid, the player moves to the nearest
    /// free place.
    pub fn take_over(world: &World, pose: Pose) -> Player {
        let eye = pose.eye;
        // The floor under an eye that is lower or higher than a stand.
        let other = world
            .ground(eye.x, eye.z, eye.y - CROUCH_EYE + EYE_CLEARANCE)
            .map(|floor| (floor, eye.y - floor))
            .and_then(|(floor, h)| {
                if (CROUCH_EYE - EYE_CLEARANCE..(CROUCH_EYE + EYE) / 2.0).contains(&h) {
                    Some((floor, Stance::Crouch))
                } else if ((EYE + TIPTOE_EYE) / 2.0..=TIPTOE_EYE + EYE_CLEARANCE).contains(&h) {
                    Some((floor, Stance::Tiptoe))
                } else {
                    None
                }
            });
        let mut feet = match other {
            Some((floor, _)) => Vec3::new(eye.x, floor, eye.z),
            None => eye - Vec3::new(0.0, EYE, 0.0),
        };
        if !world.is_free(feet.x, feet.z, feet.y) {
            feet = nearest_free(world, feet);
        }
        let mut player = Player::new(world, feet, pose.yaw);
        match other {
            Some((_, stance)) => {
                player.stance = stance;
                player.cur.stance = eye.y - player.cur.feet.y - EYE;
                player.cur.stance_lag = player.cur.stance;
            }
            None => {
                player.cur.camera = feet.y - player.cur.feet.y;
                player.cur.camera_lag = player.cur.camera;
            }
        }
        player.prev = player.cur;
        player.pitch = pose.pitch.clamp(-MAX_PITCH, MAX_PITCH);
        player
    }

    /// The feet of the simulation (not interpolated).
    pub fn feet(&self) -> Vec3 {
        self.cur.feet
    }

    pub fn velocity(&self) -> Vec3 {
        Vec3::new(self.cur.vx, self.cur.vy, self.cur.vz)
    }

    pub fn on_ground(&self) -> bool {
        self.cur.on_ground
    }

    /// The stance that the eye goes to.
    pub fn stance(&self) -> Stance {
        self.stance
    }

    /// Turns the view by a mouse movement of (`dx`, `dy`) points, at once and exactly:
    /// no acceleration and no smoothing. `look_speed` is the setting "Look speed" (the
    /// default is [`LOOK_SPEED`]).
    pub fn look(&mut self, dx: f64, dy: f64, look_speed: f64) {
        let d = -dx * look_speed;
        self.cur.yaw += d;
        self.prev.yaw += d;
        self.pitch = (self.pitch - dy * look_speed).clamp(-MAX_PITCH, MAX_PITCH);
    }

    /// One step of the movement. The player is never inside a solid: a step that would put
    /// it inside one (for example a step under a low ceiling) does not happen. A player that
    /// falls out of the world goes back to the last place where it stood.
    pub fn update(&mut self, world: &World, input: &Input, dt: f64) {
        self.crouch_pressed |= input.crouch && !self.crouch_down;
        self.tiptoe_pressed |= input.tiptoe && !self.tiptoe_down;
        (self.crouch_down, self.tiptoe_down) = (input.crouch, input.tiptoe);
        self.clock += dt.max(0.0);
        if self.clock > MAX_CATCH_UP {
            self.clock = MAX_CATCH_UP;
        }
        while self.clock + 1e-9 >= TICK {
            self.clock -= TICK;
            self.prev = self.cur;
            self.tick(world, input);
        }
        self.clock = self.clock.max(0.0);
    }

    /// The camera of the frame: between the last two steps of the simulation.
    pub fn pose(&self) -> Pose {
        let t = (self.clock / TICK).clamp(0.0, 1.0);
        let feet = self.prev.feet.lerp(self.cur.feet, t);
        let camera = self.prev.camera + (self.cur.camera - self.prev.camera) * t;
        let camera = camera + self.prev.stance + (self.cur.stance - self.prev.stance) * t;
        Pose {
            eye: feet + Vec3::new(0.0, EYE + camera, 0.0),
            yaw: self.prev.yaw + (self.cur.yaw - self.prev.yaw) * t,
            pitch: self.pitch,
        }
    }

    fn tick(&mut self, world: &World, input: &Input) {
        let h = TICK;
        let s = &mut self.cur;
        let axis = |plus: bool, minus: bool| f64::from(u8::from(plus)) - f64::from(u8::from(minus));

        let turn_target = axis(input.turn_left, input.turn_right) * TURN_SPEED;
        let rate = if turn_target == 0.0 {
            STOP_RATE
        } else {
            START_RATE
        };
        (s.turn, s.turn_rate) = spring(s.turn, s.turn_rate, turn_target, rate, h);
        if turn_target == 0.0 && s.turn.abs() < 1e-4 && s.turn_rate.abs() < 1e-2 {
            (s.turn, s.turn_rate) = (0.0, 0.0);
        }
        s.yaw += s.turn * h;

        // The speed of the keys: a diagonal is not faster.
        let side = axis(input.right, input.left);
        let ahead = axis(input.forward, input.back);
        let (sin, cos) = s.yaw.sin_cos();
        let (mut tx, mut tz) = (-sin * ahead + cos * side, -cos * ahead - sin * side);
        let len = tx.hypot(tz);
        let speed = if input.run { RUN_SPEED } else { WALK_SPEED };
        if len > 0.0 {
            tx *= speed / len;
            tz *= speed / len;
        }
        let rate = if !s.on_ground {
            AIR_RATE
        } else if len == 0.0 {
            STOP_RATE
        } else {
            START_RATE
        };
        (s.vx, s.ax) = spring(s.vx, s.ax, tx, rate, h);
        (s.vz, s.az) = spring(s.vz, s.az, tz, rate, h);
        if len == 0.0 && s.on_ground && s.vx.hypot(s.vz) < 0.003 && s.ax.hypot(s.az) < 0.05 {
            (s.vx, s.vz, s.ax, s.az) = (0.0, 0.0, 0.0, 0.0);
        }

        let start = s.feet;
        let (mut x, mut z) = (s.feet.x + s.vx * h, s.feet.z + s.vz * h);
        match world.resolve(x, z, s.feet.y) {
            Some((rx, rz, normals)) => {
                (x, z) = (rx, rz);
                for (nx, nz) in normals {
                    let into = s.vx * nx + s.vz * nz;
                    if into < 0.0 {
                        s.vx -= into * nx;
                        s.vz -= into * nz;
                    }
                    let into = s.ax * nx + s.az * nz;
                    if into < 0.0 {
                        s.ax -= into * nx;
                        s.az -= into * nz;
                    }
                }
            }
            None => {
                (x, z) = (start.x, start.z);
                (s.vx, s.vz, s.ax, s.az) = (0.0, 0.0, 0.0, 0.0);
            }
        }
        let mut y = s.feet.y;

        // Up onto a step, or onto a low solid that the player reaches in a jump.
        if let Some(g) = world.ground(x, z, y + STEP)
            && g > y
        {
            s.camera -= g - y;
            s.camera_lag -= g - y;
            y = g;
            if !s.on_ground {
                s.on_ground = true;
                s.vy = 0.0;
            }
        }

        if input.jump && !self.jump_down && s.on_ground {
            s.vy = (2.0 * GRAVITY * JUMP_HEIGHT).sqrt();
            s.on_ground = false;
        }
        self.jump_down = input.jump;

        if s.on_ground {
            match world.ground(x, z, y) {
                Some(g) if y - g <= STEP => {
                    s.camera += y - g;
                    s.camera_lag += y - g;
                    y = g;
                }
                _ => {
                    s.on_ground = false;
                    s.vy = 0.0;
                }
            }
        }
        if !s.on_ground {
            let mut ny = y + s.vy * h - 0.5 * GRAVITY * h * h;
            s.vy -= GRAVITY * h;
            if s.vy > 0.0
                && let Some(c) = world.ceiling(x, z, y + HEIGHT)
                && ny + HEIGHT > c
            {
                ny = c - HEIGHT;
                s.vy = 0.0;
            }
            if let Some(g) = world.ground(x, z, y)
                && ny <= g
            {
                ny = g;
                s.vy = 0.0;
                s.on_ground = true;
            }
            y = ny;
        }

        let feet = Vec3::new(x, y, z);
        if world.is_inside(feet) {
            // A place that the rules above do not cover, for example a step under a low
            // ceiling: the player stays where it was.
            s.feet = start;
            (s.vx, s.vz, s.ax, s.az) = (0.0, 0.0, 0.0, 0.0);
        } else {
            s.feet = feet;
        }
        if s.on_ground {
            self.safe = s.feet;
        } else if s.feet.y < -100.0 {
            s.feet = self.safe;
            s.vy = 0.0;
        }
        s.camera_lag *= (-CAMERA_LAG_RATE * h).exp();
        (s.camera, s.camera_rate) = spring(s.camera, s.camera_rate, s.camera_lag, CAMERA_RATE, h);
        self.stance_tick(world, input);
    }

    /// The stance: C and V when they go down, a key that walks or jumps, and the eye
    /// height that follows it smoothly. A tiptoe stays [`HEAD_ROOM`] under a solid above.
    fn stance_tick(&mut self, world: &World, input: &Input) {
        let h = TICK;
        let s = &mut self.cur;
        let feet = s.feet;
        // The rise that the solids above let a tiptoe have.
        let room = world
            .ceiling(feet.x, feet.z, feet.y + EYE)
            .map_or(f64::INFINITY, |c| c - feet.y - EYE - HEAD_ROOM)
            .max(0.0);
        if s.on_ground {
            if std::mem::take(&mut self.crouch_pressed) {
                self.stance = if self.stance == Stance::Crouch {
                    Stance::Stand
                } else {
                    Stance::Crouch
                };
            }
            if std::mem::take(&mut self.tiptoe_pressed) {
                self.stance = if self.stance == Stance::Tiptoe || room < MIN_TIPTOE {
                    Stance::Stand
                } else {
                    Stance::Tiptoe
                };
            }
        } else {
            (self.crouch_pressed, self.tiptoe_pressed) = (false, false);
        }
        if input.walks() {
            self.stance = Stance::Stand;
        }
        let target = match self.stance {
            Stance::Stand => 0.0,
            Stance::Crouch => CROUCH_EYE - EYE,
            Stance::Tiptoe => (TIPTOE_EYE - EYE).min(room),
        };
        s.stance_lag = target + (s.stance_lag - target) * (-STANCE_LAG_RATE * h).exp();
        (s.stance, s.stance_rate) = spring(s.stance, s.stance_rate, s.stance_lag, STANCE_RATE, h);
        // The eye never goes into a solid above it, also on a walk under a low shelf while
        // the eye still comes down from a tiptoe. The target keeps the head room; this
        // limit, nearer, only acts if the eye comes down too slowly.
        let limit = room + HEAD_ROOM - EYE_CLEARANCE;
        if s.stance > limit {
            s.stance = limit;
            s.stance_lag = s.stance_lag.min(limit);
            s.stance_rate = s.stance_rate.min(0.0);
        }
    }
}

/// The free place nearest to `feet` on rings around it, up to 2 m away.
fn nearest_free(world: &World, feet: Vec3) -> Vec3 {
    for ring in 1..=40 {
        let r = f64::from(ring) * 0.05;
        let n = 8 * ring;
        for k in 0..n {
            let a = f64::from(k) / f64::from(n) * std::f64::consts::TAU;
            let p = Vec3::new(feet.x + r * a.cos(), feet.y, feet.z + r * a.sin());
            if world.is_free(p.x, p.z, p.y) {
                return p;
            }
        }
    }
    feet
}

#[cfg(test)]
#[path = "player_tests.rs"]
mod tests;
