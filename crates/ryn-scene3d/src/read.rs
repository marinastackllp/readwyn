//! "Read" in the 3D library (`docs/library/3d.md`, "Reading at a table"): the user carries
//! the book in the hand to the nearest place to read (`Library3d::route_to_read` of the
//! layout), sits down, lays the book on the top, and opens its front cover (in an
//! armchair, opens it in the hands); then the colour of the reader washes over the frame
//! and the reader opens. Without a place near, the book opens in the hand. With Reduce
//! Motion, a fade replaces the walk and the opening.
//!
//! "‹ Back" from the reader plays the read in reverse ([`Return`]): the colour goes away,
//! the cover closes, the user picks the book up, stands up, walks back the same way, and
//! puts the book back on its shelf where they clicked "Read".
//!
//! The motion is that of a person: the book comes down from the face to a carry position
//! low in the view ([`LOWER_TIME`]); the body turns toward the way first and walks at a
//! human pace ([`Walk`]: about 1.3 m/s on a short way, at most 2.4 m/s on the longest); at the stand point
//! the user sits down along a curve ([`Sit`]) while the book goes onto the table
//! ([`LAY_TIME`]); the cover opens ([`OPEN_TIME`]); the view stays on the open pages
//! ([`HOLD_TIME`]); and the wash takes [`ENTER_TIME`]. A stand point 1.5 to 3 m away takes
//! about 3.6 to 4.6 s in all, the farthest place at most [`READ_MAX`].

use std::f64::consts::PI;

use ryn_library3d::layout::ReadingPlace;
use ryn_library3d::movement::player::{CROUCH_EYE, EYE_CLEARANCE, TIPTOE_EYE};
use ryn_library3d::movement::walk::WALK_PITCH;
use ryn_library3d::movement::{EYE, Fade, Glide, GlideOptions, Pose, Sit, Vec3, Walk, angle_delta};
use ryn_render3d::{BookInstance, MovedBook};

use crate::{Library3d, Quat, TAKE_OUT_TIME, f3, hold_pose, quat_frame, quat_slerp};

pub const LOWER_TIME: f64 = 0.45;
/// The sit down starts this long before the walk stops: the last step goes into it.
pub const SIT_OVERLAP: f64 = 0.25;
/// The book starts to go down on the table at this share of the sit down.
pub const LAY_START: f64 = 0.35;
pub const LAY_TIME: f64 = 0.45;
pub const OPEN_TIME: f64 = 0.45;
pub const HOLD_TIME: f64 = 0.25;
pub const ENTER_TIME: f64 = 0.3;
/// Without a table: the time that the book takes to the middle of the view.
pub const SETTLE_TIME: f64 = 0.35;
/// With Reduce Motion: the time that the view stays on the open book.
pub const STILL_TIME: f64 = 0.35;
/// The share of the way to the book that the camera goes while the reader opens.
pub const ENTER_CLOSER: f64 = 0.45;
/// The angle of the front cover opened in the hand: 160°.
pub const HAND_OPEN: f64 = PI * 0.89;
pub const HAND_READ: f64 = 0.42;
/// The book carried on the walk, in the right hand at the chest: the middle of the book
/// this far in front of the eye, to the right, and below it, along the body (not the
/// head). Its front cover faces the user, its head tilted away by [`CARRY_TILT`].
pub const CARRY_FORWARD: f64 = 0.40;
pub const CARRY_RIGHT: f64 = 0.16;
pub const CARRY_DOWN: f64 = 0.27;
pub const CARRY_TILT: f64 = 35.0 * PI / 180.0;
/// The share of a look down below the pitch of the walk that the carried book follows. The
/// book thus stays low in the view and does not float over the table.
pub const CARRY_FOLLOW: f64 = 0.6;
/// Near the end of the walk to an armchair, the view looks at its seat: this far below the
/// eye of the seated reader.
pub const ARMCHAIR_SEAT_BELOW_EYE: f64 = 0.6;
/// The longest read: the walk to the farthest place to read behind the user (about
/// 6.4 s at most 2.4 m/s), the sit down with a half turn, and the rest: about 8.5 s.
pub const READ_MAX: f64 = 8.6;
/// The time of the colour of the reader going away at the start of a return from the
/// reader ([`Library3d::return_from`]): 0.3 s, while the camera goes back to the seat.
pub const UNWASH_TIME: f64 = 0.3;
pub const PUT_TIME: f64 = 0.6;
/// "‹ Back": the time of the last turn to the shelf, and of the change of the eye height
/// to the stance of the click: this, and [`SETTLE_TURN`] more for a half turn.
pub const SETTLE_BACK: f64 = 0.5;
pub const SETTLE_TURN: f64 = 0.3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The walk to the place to read and the start of the sit down, or the book to the
    /// middle of the view.
    Walk,
    /// The book goes down on the table, or into the hands.
    Lay,
    /// The cover opens, and the view stays on the open book.
    Open,
    Enter,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Times {
    sit: f64,
    lay: f64,
    open: f64,
    enter: f64,
    end: f64,
}

impl Times {
    /// The times after the walk: the sit down overlaps the stop of the walk, the book goes
    /// down during the sit, the cover opens when both are over.
    fn new(wait: f64, walk: f64, sit: f64) -> Times {
        let sit_start = wait + (walk - SIT_OVERLAP).max(0.0);
        let lay = (sit_start + LAY_START * sit).max(wait + LOWER_TIME);
        let open = (lay + LAY_TIME).max(sit_start + sit);
        let enter = open + OPEN_TIME + HOLD_TIME;
        Times {
            sit: sit_start,
            lay,
            open,
            enter,
            end: enter + ENTER_TIME,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Read {
    pub slot: usize,
    /// Where the user stood when they clicked "Read": "‹ Back" from the reader returns
    /// there.
    pub from: Pose,
    pub place: Option<ReadingPlace>,
    /// The time since the take-out began, at the click: a take-out that is not over goes
    /// on in the hand.
    take_time: f64,
    /// The rest of that take-out: the walk starts when the book is in the hand.
    wait: f64,
    reduce_motion: bool,
    /// The way-points of the walk to the stand point, at eye height.
    ways: Vec<Vec3>,
    walk: Option<Walk>,
    sit: Option<Sit>,
    /// The start of the sit down and of each phase after the walk, and the end.
    sit_start: f64,
    lay: f64,
    open: f64,
    enter: f64,
    end: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReadFrame {
    pub phase: Phase,
    pub pose: Pose,
    pub book: BookInstance,
    /// The angle of the front cover of the book (radians; 0 is closed).
    pub open: f32,
    /// The cover of the fade of Reduce Motion: 0 is the clear view, 1 black.
    pub black: f64,
    /// The colour of the reader over the frame: 0 none, 1 all.
    pub wash: f64,
    /// The strength of the contact shadow of the book on the table (`MovedBook::lying`):
    /// it comes in over the last quarter of the way down.
    pub lying: f64,
    /// How far the book is in the hand (`MovedBook::hand`): 1 on the walk, so that it draws
    /// in front of the room; 0 on the table, as it goes down.
    pub hand: f64,
}

/// Where the user goes when a movement key stops a read or a return.
#[derive(Debug, Clone)]
pub struct Cancel {
    pub pose: Pose,
    /// From the seat: the camera stands up to the stand point first.
    pub stand_up: Option<Glide>,
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn v3(p: [f32; 3]) -> Vec3 {
    Vec3::new(p[0] as f64, p[1] as f64, p[2] as f64)
}

fn q64(q: [f32; 4]) -> Quat {
    q.map(f64::from)
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

fn unit(v: Vec3) -> Vec3 {
    v * (1.0 / v.length().max(1e-12))
}

/// The pose `walk` moved by what `sit` did since its start `sit_from`: two motions that
/// overlap, as the last step of a walk goes into a sit down.
fn superpose(walk: Pose, sit: Pose, sit_from: Pose) -> Pose {
    Pose {
        eye: walk.eye + (sit.eye - sit_from.eye),
        yaw: walk.yaw + angle_delta(sit_from.yaw, sit.yaw),
        pitch: walk.pitch + (sit.pitch - sit_from.pitch),
    }
}

/// The angle at which an open cover rests on the table: a little over half a turn, so
/// that its fore-edge lies on the top, a book thickness below the spine.
pub fn open_on_table(size: [f32; 3]) -> f64 {
    PI + (f64::from(size[0]) / f64::from(size[2]).max(0.01))
        .min(0.4)
        .asin()
}

impl Read {
    pub fn duration(&self) -> f64 {
        self.end
    }

    pub fn at_table(&self) -> bool {
        self.place.is_some()
    }

    /// The time when the feet start to move on the walk.
    pub fn walk_begin(&self) -> f64 {
        self.wait + self.walk.as_ref().map_or(0.0, Walk::begin)
    }

    pub fn sit_start(&self) -> f64 {
        self.sit_start
    }

    pub fn lay_start(&self) -> f64 {
        self.lay
    }

    pub fn phase(&self, t: f64) -> Phase {
        if t >= self.end {
            Phase::Done
        } else if t >= self.enter {
            Phase::Enter
        } else if t >= self.open {
            Phase::Open
        } else if t >= self.lay {
            Phase::Lay
        } else {
            Phase::Walk
        }
    }

    fn walk_pose(&self, t: f64) -> Pose {
        let (Some(walk), Some(sit)) = (&self.walk, &self.sit) else {
            return self.from;
        };
        let w = walk.pose_at((t - self.wait).max(0.0));
        if t <= self.sit_start {
            return w;
        }
        let s = sit.pose_at(t - self.sit_start);
        if t - self.wait >= walk.duration() {
            s
        } else {
            superpose(w, s, sit.from)
        }
    }
}

impl Library3d {
    /// "Read" on the book at `slot` from the pose of the click `from`. The route goes to the
    /// nearest place to read (`route_to_read` of the layout); a click in a crouch or on
    /// tiptoe looks for a place on the same floor. The head does not bob on the walk, and
    /// the walk of the player has no bob either.
    ///
    /// - If no place to read is near (for example on the stair), the book comes to the
    ///   middle of the view in 0.35 s ([`SETTLE_TIME`]). Its front cover opens to 160° in
    ///   the hand ([`OPEN_TIME`], 0.45 s). The view stays for 0.25 s ([`HOLD_TIME`]), and
    ///   the wash takes it into the reader ([`ENTER_TIME`], 0.3 s): 1.35 s in all.
    /// - With Reduce Motion (`reduce_motion`), the read has no walk and no opening. The view
    ///   fades out at the position of the user (`Fade::OUT`, 0.18 s), cuts to the seat with
    ///   the book open on the table (or in the hands, or in the hand), and fades in
    ///   (`Fade::BACK`, 0.24 s). The view stays for 0.35 s ([`STILL_TIME`]), and the wash
    ///   takes 0.3 s: about 1.1 s in all.
    pub fn read(&self, slot: usize, from: Pose, take_time: f64, reduce_motion: bool) -> Read {
        // The eye of a standing user at the place of the click: a click in a crouch or on
        // tiptoe looks for a place on the same floor.
        let standing = self
            .world()
            .ground(
                from.eye.x,
                from.eye.z,
                from.eye.y - CROUCH_EYE + EYE_CLEARANCE,
            )
            .filter(|floor| from.eye.y - floor <= TIPTOE_EYE + EYE_CLEARANCE)
            .map_or(from.eye, |floor| {
                Vec3::new(from.eye.x, floor + EYE, from.eye.z)
            });
        let route = self.layout.route_to_read(standing);
        let place = route.as_ref().map(|r| self.layout.reading_places[r.place]);
        let wait = (TAKE_OUT_TIME - take_time).max(0.0);
        let mut ways = Vec::new();
        let (mut walk, mut sit) = (None, None);
        let times = match (&route, &place, reduce_motion) {
            (Some(r), Some(p), false) => {
                ways = r.route.waypoints[..r.route.waypoints.len() - 1].to_vec();
                let seated = p.seated();
                let at = if p.in_hands() {
                    p.eye - Vec3::new(0.0, ARMCHAIR_SEAT_BELOW_EYE, 0.0)
                } else {
                    p.look
                };
                let end = Pose::looking_at(p.stand, at);
                let w = Walk::new(from, &ways, end.yaw).ending_pitch(end.pitch);
                let s = Sit::down(w.end(), seated);
                let times = Times::new(wait, w.duration(), s.duration());
                (walk, sit) = (Some(w), Some(s));
                times
            }
            (_, _, false) => {
                let lay = wait + SETTLE_TIME;
                let enter = lay + OPEN_TIME + HOLD_TIME;
                Times {
                    sit: lay,
                    lay,
                    open: lay,
                    enter,
                    end: enter + ENTER_TIME,
                }
            }
            (_, _, true) => {
                let lay = wait + Fade::OUT;
                let enter = lay + Fade::BACK + STILL_TIME;
                Times {
                    sit: lay,
                    lay,
                    open: lay,
                    enter,
                    end: enter + ENTER_TIME,
                }
            }
        };
        Read {
            slot,
            from,
            place,
            take_time,
            wait,
            reduce_motion,
            ways,
            walk,
            sit,
            sit_start: times.sit,
            lay: times.lay,
            open: times.open,
            enter: times.enter,
            end: times.end,
        }
    }

    /// The book lying on the top of the place to read, its front cover up, its head away
    /// from the reader, and its spine at the spot: the cover opens over the spine to the
    /// left.
    fn on_table(&self, slot: usize, place: &ReadingPlace) -> (Vec3, Quat) {
        let size = self.instance(slot).size;
        let up = Vec3::new(0.0, 1.0, 0.0);
        let head = place.facing;
        let left = place.right() * -1.0;
        let q = quat_frame(up, head, left);
        let centre = place.spot - left * (f64::from(size[2]) / 2.0)
            + up * (f64::from(size[0]) / 2.0 + 0.0015);
        (centre, q)
    }

    /// The book open in the hands of a reader in an armchair: the middle of its spine at
    /// `ReadingPlace::hold`, its pages tilted toward the eye, its head up.
    fn in_hands(&self, slot: usize, place: &ReadingPlace) -> (Vec3, Quat) {
        let size = self.instance(slot).size;
        let spine = place.book();
        let x = unit(place.eye - spine);
        let up = Vec3::new(0.0, 1.0, 0.0);
        let y = unit(up - x * x.dot(up));
        let z = cross(x, y);
        (spine - z * (f64::from(size[2]) / 2.0), quat_frame(x, y, z))
    }

    fn at_place(&self, slot: usize, place: &ReadingPlace) -> (Vec3, Quat) {
        if place.in_hands() {
            self.in_hands(slot, place)
        } else {
            self.on_table(slot, place)
        }
    }

    fn open_angle(&self, slot: usize, place: &ReadingPlace) -> f64 {
        if place.in_hands() {
            HAND_OPEN
        } else {
            open_on_table(self.instance(slot).size)
        }
    }

    /// The book at `slot` as a read leaves it at the place to read `place`: on the top,
    /// its front cover open to the table, with its contact shadow; or open in the hands.
    /// The seated view of the place is `place.seated()`.
    pub fn open_at(&self, slot: usize, place: &ReadingPlace) -> MovedBook {
        let mut instance = self.instance(slot);
        let (p, q) = self.at_place(slot, place);
        instance.position = f3(p);
        instance.rotation = q.map(|v| v as f32);
        let open = self.open_angle(slot, place) as f32;
        if place.in_hands() {
            self.held(slot, instance, &place.seated(), 1.0)
                .opened(open, 0.0)
        } else {
            MovedBook::new(slot as u32, instance).opened(open, 1.0)
        }
    }

    /// The book carried on the walk with the camera at `pose`: in the right hand at the
    /// chest, low in the view, its front cover toward the user and its head tilted away.
    /// It follows the body (the yaw), and only a part of a look down ([`CARRY_FOLLOW`]).
    pub fn carry_pose(&self, pose: &Pose) -> (Vec3, Quat) {
        let (sy, cy) = pose.yaw.sin_cos();
        let flat = Vec3::new(-sy, 0.0, -cy);
        let right = Vec3::new(cy, 0.0, -sy);
        // When the head looks down more than on the walk (at the table, while sitting
        // down), the arm lowers the book with it, so that it stays low in the view and does
        // not float in the middle of it over the table.
        let lower = (pose.pitch - WALK_PITCH).min(0.0) * CARRY_FOLLOW;
        let (sl, cl) = lower.sin_cos();
        let level = Vec3::new(0.0, 1.0, 0.0);
        let forward = flat * cl + level * sl;
        let up = level * cl - flat * sl;
        let pos = pose.eye + forward * CARRY_FORWARD + right * CARRY_RIGHT - up * CARRY_DOWN;
        let (s, c) = CARRY_TILT.sin_cos();
        let x = forward * -c + up * s;
        let y = up * c + forward * s;
        (pos, quat_frame(x, y, cross(x, y)))
    }

    fn in_hand(&self, slot: usize, eye: &Pose, distance: f64) -> (Vec3, Quat) {
        let size = self.instance(slot).size;
        let (_, q) = hold_pose(eye);
        let (sy, cy) = eye.yaw.sin_cos();
        let right = Vec3::new(cy, 0.0, -sy);
        let look = eye.direction();
        let pos = eye.eye + look * distance + right * (f64::from(size[2]) / 2.0)
            - Vec3::new(0.0, 0.03, 0.0);
        (pos, q)
    }

    fn carried(&self, read: &Read, pose: &Pose, t: f64) -> BookInstance {
        self.taken_out(read.slot, pose, read.take_time + t)
    }

    pub fn read_frame(&self, read: &Read, t: f64) -> ReadFrame {
        let phase = read.phase(t);
        let mut instance = self.instance(read.slot);
        let wash = if t >= read.end {
            1.0
        } else {
            ((t - read.enter).max(0.0) / ENTER_TIME).min(1.0).powi(2)
        };
        let place_book = |instance: &mut BookInstance, (p, q): (Vec3, Quat)| {
            instance.position = f3(p);
            instance.rotation = q.map(|v| v as f32);
        };
        let mut black = 0.0;
        let mut lying = 0.0;
        // As the take-out has it: the book comes to the hand over the bring.
        let in_hand = smooth((read.take_time + t - crate::SLIDE_TIME) / crate::BRING_TIME);
        let mut hand = in_hand;
        let (pose, open) = match (&read.place, read.reduce_motion) {
            (Some(place), false) => {
                let mut pose = read.walk_pose(t);
                if phase == Phase::Enter || phase == Phase::Done {
                    let book = place.book();
                    let k = smooth((t - read.enter) / ENTER_TIME) * ENTER_CLOSER;
                    pose = Pose::looking_at(
                        place.eye.lerp(book, k),
                        place.look.lerp(book, k / ENTER_CLOSER),
                    );
                }
                let held = self.carried(read, &pose, t);
                let (cp, cq) = self.carry_pose(&pose);
                let kl = smooth((t - read.wait) / LOWER_TIME);
                let p = v3(held.position).lerp(cp, kl);
                let q = quat_slerp(q64(held.rotation), cq, kl);
                // Then onto the table in a low arc, so that it does not slide over the top,
                // or into the hands.
                let (tp, tq) = self.at_place(read.slot, place);
                let k = smooth((t - read.lay) / LAY_TIME);
                let lift = if place.in_hands() {
                    0.0
                } else {
                    0.04 * (PI * k).sin()
                };
                let p = p.lerp(tp, k) + Vec3::new(0.0, lift, 0.0);
                let q = quat_slerp(q, tq, k);
                place_book(&mut instance, (p, q));
                if !place.in_hands() {
                    lying = smooth((((t - read.lay) / LAY_TIME).clamp(0.0, 1.0) - 0.75) / 0.25);
                    hand = in_hand * (1.0 - k);
                }
                let full = self.open_angle(read.slot, place);
                (pose, full * smooth((t - read.open) / OPEN_TIME))
            }
            (None, false) => {
                let pose = read.from;
                let carried = self.carried(read, &pose, t);
                let closer = smooth((t - read.enter) / ENTER_TIME) * ENTER_CLOSER;
                let (hp, hq) = self.in_hand(read.slot, &pose, HAND_READ * (1.0 - closer));
                let k = smooth((t - read.wait) / SETTLE_TIME);
                let p = v3(carried.position).lerp(hp, k);
                let q = quat_slerp(q64(carried.rotation), hq, k);
                place_book(&mut instance, (p, q));
                (pose, HAND_OPEN * smooth((t - read.open) / OPEN_TIME))
            }
            (place, true) => {
                let cut = read.wait + Fade::OUT;
                if t < cut {
                    black = smooth((t - read.wait) / Fade::OUT);
                    let carried = self.carried(read, &read.from, t);
                    instance.position = carried.position;
                    instance.rotation = carried.rotation;
                    (read.from, 0.0)
                } else {
                    black = 1.0 - smooth((t - cut) / Fade::BACK);
                    match place {
                        Some(place) => {
                            place_book(&mut instance, self.at_place(read.slot, place));
                            if place.in_hands() {
                                hand = 1.0;
                            } else {
                                lying = 1.0;
                                hand = 0.0;
                            }
                            (place.seated(), self.open_angle(read.slot, place))
                        }
                        None => {
                            place_book(
                                &mut instance,
                                self.in_hand(read.slot, &read.from, HAND_READ),
                            );
                            (read.from, HAND_OPEN)
                        }
                    }
                }
            }
        };
        ReadFrame {
            phase,
            pose,
            book: instance,
            open: open as f32,
            black,
            wash,
            lying,
            hand,
        }
    }

    /// The book of a frame for the renderer: in the hand on the walk (it draws in front of
    /// the room, and takes the light in front of a solid next to the eye), on the table as
    /// it goes down, its front board open, with its contact shadow on the table.
    pub fn frame_moved(&self, slot: usize, f: &ReadFrame) -> MovedBook {
        self.held(slot, f.book, &f.pose, f.hand)
            .opened(f.open, f.lying as f32)
    }

    pub fn read_moved(&self, read: &Read, t: f64) -> MovedBook {
        self.frame_moved(read.slot, &self.read_frame(read, t))
    }

    /// The book at `slot` for the renderer on its way back to its shelf from the frame
    /// `from` of a stopped read or return, at the share `u` of the put-back (see
    /// [`Library3d::returning`]): it leaves the hand as it leaves the eye.
    pub fn returning_moved(&self, slot: usize, from: &ReadFrame, eye: &Pose, u: f64) -> MovedBook {
        let (instance, open) = self.returning(slot, &from.book, from.open, u);
        let hand = from.hand * (1.0 - smooth(u / 0.6));
        self.held(slot, instance, eye, hand).opened(open, 0.0)
    }

    fn stand_up_glide(now: Pose, place: &ReadingPlace) -> Cancel {
        let ahead = Vec3::new(place.spot.x, place.stand.y, place.spot.z);
        let glide = Glide::new(
            now,
            &[place.stand],
            ahead,
            GlideOptions {
                min_speed: 2.0,
                max_speed: 3.0,
                cruise_time: 0.5,
                ramp_time: 0.25,
                turn_time: 0.0,
            },
        );
        let pose = glide.pose_at(glide.duration());
        Cancel {
            pose,
            stand_up: Some(glide),
        }
    }

    /// Where the user goes when a movement key stops `read` at the time `t`: on the walk,
    /// the user stops where the camera is, as a key stops a glide; once they sit down, the
    /// camera stands up to the stand point, facing the table.
    pub fn cancel_read(&self, read: &Read, t: f64) -> Cancel {
        let now = self.read_frame(read, t).pose;
        match &read.place {
            Some(place) if t >= read.sit_start || read.reduce_motion => {
                Self::stand_up_glide(now, place)
            }
            _ => Cancel {
                pose: now,
                stand_up: None,
            },
        }
    }

    /// The book at `slot` on its way back to its shelf from `from` (a book that a read
    /// left out of the hand), with its cover `open`, at the share `u` of the put-back: it
    /// comes to the front of its place in the first 60 %, its cover closing, and slides in.
    pub fn returning(
        &self,
        slot: usize,
        from: &BookInstance,
        open: f32,
        u: f64,
    ) -> (BookInstance, f32) {
        let mut instance = self.instance(slot);
        let shelf_p = v3(instance.position);
        let shelf_q = q64(instance.rotation);
        let tr = self.layout.book_transform(slot);
        let slid = tr.centre + tr.normal * crate::SLIDE;
        let bring = 1.0 - crate::SLIDE_TIME / TAKE_OUT_TIME;
        if u >= 1.0 {
            return (instance, 0.0);
        }
        let (p, q) = if u < bring {
            let k = smooth(u / bring);
            (
                v3(from.position).lerp(slid, k),
                quat_slerp(q64(from.rotation), shelf_q, k),
            )
        } else {
            let k = smooth((u - bring) / (1.0 - bring));
            (slid.lerp(shelf_p, k), shelf_q)
        };
        instance.position = f3(p);
        instance.rotation = q.map(|v| v as f32);
        let open = f64::from(open) * (1.0 - smooth(u / (bring * 0.8)));
        (instance, open as f32)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReturnPhase {
    Unwash,
    Close,
    Stand,
    Walk,
    Done,
}

/// "‹ Back" from the reader after a read: the read in reverse, to the pose of the click
/// with the book on its shelf (`docs/library/3d.md`, "Reading at a table").
#[derive(Debug, Clone)]
pub struct Return {
    pub slot: usize,
    pub from: Pose,
    pub place: Option<ReadingPlace>,
    reduce_motion: bool,
    /// The last frame of the read: the return starts there.
    start: ReadFrame,
    stand: Option<Sit>,
    walk: Option<Walk>,
    settle_from: Pose,
    settle_time: f64,
    /// The start of the closing of the cover, of the pick up, of the stand up, of the
    /// walk back, of the last turn, and of the put-back, and the end.
    close: f64,
    pick: f64,
    stand_start: f64,
    walk_start: f64,
    settle: f64,
    put: f64,
    end: f64,
}

impl Return {
    pub fn duration(&self) -> f64 {
        self.end
    }

    /// The time when the feet start to move on the walk back.
    pub fn walk_begin(&self) -> f64 {
        self.walk_start + self.walk.as_ref().map_or(0.0, Walk::begin)
    }

    pub fn walk_end(&self) -> f64 {
        self.walk_start + self.walk.as_ref().map_or(0.0, Walk::duration)
    }

    pub fn walking(&self, t: f64) -> bool {
        self.walk.is_some() && t >= self.walk_begin() && t <= self.walk_end()
    }

    pub fn phase(&self, t: f64) -> ReturnPhase {
        if t >= self.end {
            ReturnPhase::Done
        } else if t >= self.walk_start && self.walk.is_some() {
            ReturnPhase::Walk
        } else if t >= self.pick {
            ReturnPhase::Stand
        } else if t >= self.close {
            ReturnPhase::Close
        } else {
            ReturnPhase::Unwash
        }
    }

    fn back_pose(&self, t: f64) -> Pose {
        let (Some(stand), Some(walk)) = (&self.stand, &self.walk) else {
            return self.from;
        };
        if t >= self.end {
            return self.from;
        }
        let s = stand.pose_at(t - self.stand_start);
        if t <= self.walk_start {
            return s;
        }
        let w = walk.pose_at(t - self.walk_start);
        let mut pose = if t - self.stand_start < stand.duration() {
            superpose(s, w, walk.pose_at(0.0))
        } else {
            w
        };
        if t > self.settle {
            let k = smooth((t - self.settle) / self.settle_time);
            let a = self.settle_from;
            let settled = Pose {
                eye: Vec3::new(a.eye.x, a.eye.y + (self.from.eye.y - a.eye.y) * k, a.eye.z),
                yaw: a.yaw + angle_delta(a.yaw, self.from.yaw) * k,
                pitch: a.pitch + (self.from.pitch - a.pitch) * k,
            };
            pose = superpose(pose, settled, a);
        }
        pose
    }
}

impl Library3d {
    /// "‹ Back" from the reader after `read`: the return to the pose of the click, the book
    /// to its shelf.
    ///
    /// - The view starts as the read left it: the seated view, 45 % nearer to the book
    ///   ([`ENTER_CLOSER`]), the book open on the table (or in the hands) under the colour of
    ///   the reader. The colour goes away in 0.3 s ([`UNWASH_TIME`]), while the camera goes
    ///   back to the seat.
    /// - The walk back follows the route of the read in reverse, with the walk of the read,
    ///   to the position of the click. Then the view turns to the exact view of the click,
    ///   and the eye goes to its height ([`SETTLE_BACK`], [`SETTLE_TURN`]): a crouch or a
    ///   tiptoe at the shelf thus comes back.
    /// - If the book opened in the hand (no place to read was near), the colour goes away
    ///   (0.3 s), the book closes in the hand and goes back to its shelf: about 1.2 s.
    /// - With Reduce Motion, the colour goes away over the seated view (0.3 s). The view
    ///   fades out (0.18 s), cuts to the position of the click with the book on its shelf,
    ///   and fades in (0.24 s).
    pub fn return_from(&self, read: &Read, reduce_motion: bool) -> Return {
        let start = self.read_frame(read, read.duration());
        let mut ret = Return {
            slot: read.slot,
            from: read.from,
            place: read.place,
            reduce_motion,
            start,
            stand: None,
            walk: None,
            settle_from: read.from,
            settle_time: 0.0,
            close: UNWASH_TIME,
            pick: UNWASH_TIME,
            stand_start: UNWASH_TIME,
            walk_start: UNWASH_TIME,
            settle: UNWASH_TIME,
            put: UNWASH_TIME,
            end: UNWASH_TIME,
        };
        if reduce_motion {
            ret.end = UNWASH_TIME + Fade::OUT + Fade::BACK;
            return ret;
        }
        let Some(place) = &read.place else {
            ret.pick = UNWASH_TIME + OPEN_TIME;
            ret.put = UNWASH_TIME + OPEN_TIME * 0.7;
            ret.stand_start = ret.put;
            ret.walk_start = ret.put;
            ret.settle = ret.put;
            ret.end = ret.put + PUT_TIME;
            return ret;
        };
        let height = place.stand.y;
        let mut back: Vec<Vec3> = read.ways.iter().rev().skip(1).copied().collect();
        back.push(Vec3::new(read.from.eye.x, height, read.from.eye.z));
        let probe = Walk::new(
            Pose {
                eye: place.stand,
                yaw: 0.0,
                pitch: WALK_PITCH,
            },
            &back,
            read.from.yaw,
        );
        let standing = Pose {
            eye: place.stand,
            yaw: probe.way_yaw(0.0),
            pitch: WALK_PITCH,
        };
        let stand = Sit::up(place.seated(), standing);
        let walk = Walk::new(standing, &back, read.from.yaw).ending_pitch(read.from.pitch);
        ret.close = UNWASH_TIME;
        ret.pick = UNWASH_TIME + OPEN_TIME * 0.9;
        ret.stand_start = ret.pick + LAY_TIME * 0.3;
        ret.walk_start = ret.stand_start + stand.duration() - SIT_OVERLAP;
        ret.settle_from = walk.end();
        let turn = angle_delta(ret.settle_from.yaw, read.from.yaw).abs();
        ret.settle_time = SETTLE_BACK + SETTLE_TURN * turn / PI;
        ret.settle = ret.walk_start + walk.duration() - SIT_OVERLAP;
        ret.put = ret.settle + 0.15;
        ret.end = (ret.settle + ret.settle_time).max(ret.put + PUT_TIME);
        ret.stand = Some(stand);
        ret.walk = Some(walk);
        ret
    }

    pub fn return_frame(&self, ret: &Return, t: f64) -> ReadFrame {
        let start = &ret.start;
        let u = (t / UNWASH_TIME).clamp(0.0, 1.0);
        let wash = (1.0 - u).powi(2);
        let phase = match ret.phase(t) {
            ReturnPhase::Unwash => Phase::Enter,
            ReturnPhase::Close => Phase::Open,
            ReturnPhase::Stand => Phase::Lay,
            ReturnPhase::Walk => Phase::Walk,
            ReturnPhase::Done => Phase::Done,
        };
        let mut frame = ReadFrame {
            phase,
            wash,
            black: 0.0,
            ..*start
        };
        let shelf = self.instance(ret.slot);
        if ret.reduce_motion {
            let cut = UNWASH_TIME + Fade::OUT;
            if t < cut {
                frame.black = smooth((t - UNWASH_TIME) / Fade::OUT);
            } else {
                frame.black = 1.0 - smooth((t - cut) / Fade::BACK);
                frame.pose = ret.from;
                frame.book = shelf;
                frame.open = 0.0;
                frame.hand = 0.0;
                frame.lying = 0.0;
            }
            return frame;
        }
        let Some(place) = &ret.place else {
            let closer = (1.0 - smooth(u)) * ENTER_CLOSER;
            let (hp, hq) = self.in_hand(ret.slot, &ret.from, HAND_READ * (1.0 - closer));
            let mut book = shelf;
            book.position = f3(hp);
            book.rotation = hq.map(|v| v as f32);
            let open = HAND_OPEN * (1.0 - smooth((t - ret.close) / OPEN_TIME));
            let k = (t - ret.put) / PUT_TIME;
            let (book, open) = if k > 0.0 {
                self.returning(ret.slot, &book, open as f32, k)
            } else {
                (book, open as f32)
            };
            frame.pose = ret.from;
            frame.book = book;
            frame.open = open;
            frame.hand = start.hand * (1.0 - smooth(k / 0.6));
            return frame;
        };
        let pose = if t < UNWASH_TIME {
            let book = place.book();
            let k = (1.0 - smooth(u)) * ENTER_CLOSER;
            Pose::looking_at(
                place.eye.lerp(book, k),
                place.look.lerp(book, k / ENTER_CLOSER),
            )
        } else {
            ret.back_pose(t)
        };
        let full = f64::from(start.open);
        let open = full * (1.0 - smooth((t - ret.close) / OPEN_TIME));
        let (cp, cq) = self.carry_pose(&pose);
        let raw = ((t - ret.pick) / LAY_TIME).clamp(0.0, 1.0);
        let k = smooth(raw);
        let lift = if place.in_hands() {
            0.0
        } else {
            0.04 * (PI * k).sin()
        };
        let mut book = start.book;
        let p = v3(start.book.position).lerp(cp, k) + Vec3::new(0.0, lift, 0.0);
        let q = quat_slerp(q64(start.book.rotation), cq, k);
        book.position = f3(p);
        book.rotation = q.map(|v| v as f32);
        let mut hand = if place.in_hands() { 1.0 } else { k };
        let lying = if place.in_hands() {
            0.0
        } else {
            1.0 - smooth(raw / 0.25)
        };
        let put = (t - ret.put) / PUT_TIME;
        let (book, open) = if put > 0.0 {
            hand *= 1.0 - smooth(put / 0.6);
            self.returning(ret.slot, &book, open as f32, put)
        } else {
            (book, open as f32)
        };
        frame.pose = if t >= ret.end { ret.from } else { pose };
        frame.book = book;
        frame.open = open;
        frame.hand = if t >= ret.end { 0.0 } else { hand };
        frame.lying = lying;
        frame
    }

    pub fn return_moved(&self, ret: &Return, t: f64) -> MovedBook {
        self.frame_moved(ret.slot, &self.return_frame(ret, t))
    }

    /// Where the user goes when a movement key stops `ret` at the time `t`: seated or
    /// standing up, the camera stands up to the stand point; on the walk back, the user
    /// stops where the camera is.
    pub fn cancel_return(&self, ret: &Return, t: f64) -> Cancel {
        let now = self.return_frame(ret, t).pose;
        match &ret.place {
            Some(place) if ret.walk.is_some() && t < ret.walk_start => {
                Self::stand_up_glide(now, place)
            }
            Some(place) if ret.reduce_motion && t < UNWASH_TIME + Fade::OUT => {
                Self::stand_up_glide(now, place)
            }
            _ => Cancel {
                pose: now,
                stand_up: None,
            },
        }
    }
}

#[cfg(test)]
#[path = "read_tests.rs"]
mod tests;
