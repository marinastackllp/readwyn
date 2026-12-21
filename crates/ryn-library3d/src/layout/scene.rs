//! The data of a 3D library that a renderer draws and the movement walks in: the
//! architecture, the furniture, the objects, the brass plates, and the lights. All
//! positions are in metres in world space: x and z on the floor, y up.
//!
//! A `facing` is the turn about y that takes the local +z of a thing (its front) to its
//! direction in the world: (sin facing, 0, cos facing). This is the rotation of the
//! scene, not the yaw of the camera ([`crate::movement::Pose`] looks along -z at yaw 0).

use crate::movement::Vec3;

pub fn facing_vector(facing: f64) -> Vec3 {
    Vec3::new(facing.sin(), 0.0, facing.cos())
}

/// The right direction of a facing: local +x.
pub fn facing_right(facing: f64) -> Vec3 {
    Vec3::new(facing.cos(), 0.0, -facing.sin())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Material {
    /// White plaster: walls, ceilings, parapets.
    Plaster,
    /// Pale birch: the bays and the built-in shelving.
    Birch,
    /// Light oak: trim, frames, beams, tables, steps.
    Oak,
    Floor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    Floor,
    Ceiling,
    Beam,
    Skirting,
    Sill,
    WindowFrame,
    /// The surround of a built-in bookcase: stiles, a top cupboard, end panels.
    Surround,
    /// The open shelves and the posts of the upper tier of the home library.
    UpperTier,
    Cornice,
    /// The floor of a gallery of an upper floor of the grand hall.
    Gallery,
    /// The oak edge of a gallery.
    Fascia,
    /// An oak joist under a gallery.
    Joist,
    Bridge,
    Step,
    Landing,
    Parapet,
    /// The wall between the two flights of the stair.
    Spine,
    /// The oak frame inside a room opening.
    DoorFrame,
    /// A block of the building with no room in it (behind the walls of the hall).
    Mass,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slab {
    pub min: Vec3,
    pub max: Vec3,
    pub material: Material,
    pub part: Part,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpeningKind {
    /// A window, with a frame and glass; the view is outside.
    Window,
    /// An opening that the user walks through (the mouth of a room of the grand hall),
    /// with an oak frame.
    Doorway,
}

/// An opening in a wall. `from` and `to` are world coordinates along the long axis of
/// the wall (x for a wall that runs along x, else z); `bottom` and `top` are heights.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Opening {
    pub kind: OpeningKind,
    pub from: f64,
    pub to: f64,
    pub bottom: f64,
    pub top: f64,
}

/// A plaster wall: a box with openings. It runs along x if it is longer in x than in z.
#[derive(Debug, Clone, PartialEq)]
pub struct Wall {
    pub min: Vec3,
    pub max: Vec3,
    /// The unit direction from the wall into the room that it faces (the face where the
    /// skirting and the window frames are).
    pub inward: Vec3,
    pub openings: Vec<Opening>,
}

impl Wall {
    pub fn along_x(&self) -> bool {
        self.max.x - self.min.x >= self.max.z - self.min.z
    }

    /// The boxes of plaster of the wall around its openings.
    pub fn pieces(&self) -> Vec<(Vec3, Vec3)> {
        let ax = self.along_x();
        let (lo, hi) = if ax {
            (self.min.x, self.max.x)
        } else {
            (self.min.z, self.max.z)
        };
        let piece = |a: f64, b: f64, y0: f64, y1: f64| {
            let (mut mn, mut mx) = (self.min, self.max);
            if ax {
                mn.x = a;
                mx.x = b;
            } else {
                mn.z = a;
                mx.z = b;
            }
            mn.y = y0;
            mx.y = y1;
            (mn, mx)
        };
        let mut openings = self.openings.clone();
        openings.sort_by(|a, b| a.from.total_cmp(&b.from));
        let mut out = Vec::new();
        let mut at = lo;
        for o in &openings {
            if o.from > at + 1e-9 {
                out.push(piece(at, o.from, self.min.y, self.max.y));
            }
            if o.bottom > self.min.y + 1e-9 {
                out.push(piece(o.from, o.to, self.min.y, o.bottom));
            }
            if o.top < self.max.y - 1e-9 {
                out.push(piece(o.from, o.to, o.top, self.max.y));
            }
            at = at.max(o.to);
        }
        if hi > at + 1e-9 {
            out.push(piece(at, hi, self.min.y, self.max.y));
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// Sky over treetops (the high windows of the nook, the home library, and the hall).
    Sky,
    /// Birches, spruces, and a meadow (the tall windows of the gallery library).
    Landscape,
}

/// A window: the glass rectangle in its wall, for the light and the frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Window {
    pub centre: Vec3,
    pub width: f64,
    pub height: f64,
    /// The unit direction into the room.
    pub inward: Vec3,
    /// The depth of the reveal: the thickness of the wall.
    pub depth: f64,
    /// The upright bars of the frame between the panes.
    pub mullions: usize,
    /// The bars across, as heights above the bottom of the glass.
    pub transoms: Vec<f64>,
    pub view: View,
}

/// A closed oak door on the face of a wall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Door {
    /// The middle of its foot.
    pub position: Vec3,
    pub width: f64,
    pub height: f64,
    /// The facing of the face of the door (into the room).
    pub facing: f64,
    pub double: bool,
}

/// A space of the library: its floor rectangle and its ceiling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Room {
    pub kind: RoomKind,
    pub floor: usize,
    /// The floor rectangle at the height of the floor.
    pub min: Vec3,
    /// The far corner at the height of the ceiling.
    pub max: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomKind {
    Nook,
    Home,
    Gallery,
    /// The hall of the grand hall, with all its floors.
    Hall,
    /// A book room of the grand hall: an index into [`super::Library3d::places`].
    BookRoom(usize),
    /// A reading room of the grand hall: an index into [`super::Library3d::places`].
    ReadingRoom(usize),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flight {
    /// The floor rectangle of the flight, from the height of its foot to its top.
    pub min: Vec3,
    pub max: Vec3,
    /// The direction in which the flight climbs: +1 along +z, -1 along -z.
    pub climbs: f64,
    pub steps: usize,
    /// The height of one step.
    pub rise: f64,
    /// The depth of one step.
    pub going: f64,
    /// The height of the foot and of the top.
    pub foot: f64,
    pub top: f64,
}

/// A railing of brass balusters with an oak handrail, from `from` to `to` at the height
/// of the floor under it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Railing {
    pub from: Vec3,
    pub to: Vec3,
    pub height: f64,
}

/// The seats of a reading table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seats {
    /// An oak bench on each long side.
    Benches,
    /// Oak chairs on both long sides, pulled out a little.
    Chairs,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FurnitureKind {
    /// A long oak table with its seats. `size` is the table with its seats.
    ReadingTable {
        seats: Seats,
        chairs_per_side: usize,
    },
    /// An oak bench along a wall of the hall.
    Bench,
    Armchair,
    /// A brass floor lamp with a linen shade. Its light is in
    /// [`Architecture::lamps`].
    FloorLamp,
    /// A round oak side table.
    SideTable,
    /// A low wool rug.
    Rug,
    /// The oak library ladder of the home library. It leans from its foot (`position`)
    /// to the rail; `size.y` is the height of the rail.
    Ladder,
    /// A brass rail along the shelving; `size.x` is its length, `position` its middle.
    Rail,
    /// A writing desk against a wall, with its chair pulled out in front of it (local +z).
    /// `size` is the desk; the solid takes the chair too.
    Desk,
    /// An oak card catalogue of small drawers against a wall.
    Cabinet,
    /// A tiled stove in a corner.
    Stove,
    /// A low round table among armchairs; `size.x` is its diameter.
    LowTable,
    /// A low oak bookcase against a wall, with the owner's other books: not books of the
    /// library, and not in its order (the renderer draws them as things).
    Bookcase,
    /// A sofa for two or three; `size` is its width, the height of its back, and its depth.
    Sofa,
    /// An oak coat stand with coats, a scarf, and a hat on its hooks.
    CoatStand,
    /// A stand of umbrellas by a door.
    UmbrellaStand,
    /// A cork notice board in an oak frame on a wall, with notices pinned to it. Unlike the
    /// other furniture, `position` is the middle of the board on the face of the wall.
    NoticeBoard,
    /// An oak trolley of returned books on castors.
    Trolley,
    /// A rack of magazines on sloped shelves against a wall.
    MagazineRack,
    /// A small step stool by the shelves.
    Stool,
}

/// A piece of furniture: its kind, the middle of its foot, its facing, and its size
/// (width along local x, height, depth along local z).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Furniture {
    pub kind: FurnitureKind,
    pub position: Vec3,
    pub facing: f64,
    pub size: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ObjectKind {
    /// A plant in a ceramic pot. The large ones stand on the floor.
    Plant,
    /// A pale ceramic vase or bowl.
    Vase,
    /// A vase with a coloured glaze.
    GlazedVase,
    /// A framed print: on a shelf, leaning back, or on a wall.
    Print,
    /// A linen storage box on a low shelf.
    StorageBox,
    /// A bookend of thin dark steel on a shelf without books.
    Bookend,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    /// On a shelf of a bay without books there.
    Shelf {
        bay: usize,
        shelf: usize,
    },
    Floor,
    /// On a wall, `position` is the middle of the object.
    Wall,
    Table,
}

/// A place that holds an object. The renderer chooses the model; the kind, the size, and
/// `seed` say what fits there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObjectSlot {
    pub kind: ObjectKind,
    pub spot: Spot,
    /// The middle of the foot of the object, or of the object on a wall.
    pub position: Vec3,
    pub facing: f64,
    /// The size of the object: width, height, depth.
    pub size: Vec3,
    /// The turn back about local x (a print that leans against the back of a shelf).
    pub tilt: f64,
    /// A value fixed by the layout, so that neighbouring objects differ.
    pub seed: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LampKind {
    Floor,
    /// A brass lamp on a reading table.
    Table,
    /// A brass pendant from the ceiling.
    Pendant,
}

/// A lamp: the place of its light. A pendant hangs from `ceiling`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lamp {
    pub kind: LampKind,
    pub position: Vec3,
    pub ceiling: Option<f64>,
}

/// The daylight of a space: one directional light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sun {
    /// The unit direction from the scene toward the sun.
    pub direction: Vec3,
    /// The point that the shadow map centres on, and its half size.
    pub target: Vec3,
    pub extent: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Architecture {
    pub rooms: Vec<Room>,
    pub walls: Vec<Wall>,
    /// The boxes that are not walls: floors, ceilings, beams, trim, galleries, stairs.
    pub slabs: Vec<Slab>,
    pub windows: Vec<Window>,
    pub doors: Vec<Door>,
    pub flights: Vec<Flight>,
    pub railings: Vec<Railing>,
    pub furniture: Vec<Furniture>,
    pub lamps: Vec<Lamp>,
    pub sun: Sun,
}

impl Architecture {
    pub(crate) fn new() -> Architecture {
        Architecture {
            rooms: Vec::new(),
            walls: Vec::new(),
            slabs: Vec::new(),
            windows: Vec::new(),
            doors: Vec::new(),
            flights: Vec::new(),
            railings: Vec::new(),
            furniture: Vec::new(),
            lamps: Vec::new(),
            sun: Sun {
                direction: Vec3::new(0.0, 1.0, 0.0),
                target: Vec3::ZERO,
                extent: 5.0,
            },
        }
    }

    pub(crate) fn slab(&mut self, min: Vec3, max: Vec3, material: Material, part: Part) {
        self.slabs.push(Slab {
            min,
            max,
            material,
            part,
        });
    }

    pub(crate) fn wall(&mut self, min: Vec3, max: Vec3, inward: Vec3) -> usize {
        self.walls.push(Wall {
            min,
            max,
            inward,
            openings: Vec::new(),
        });
        self.walls.len() - 1
    }

    pub(crate) fn sun_from(&mut self, position: Vec3, target: Vec3, extent: f64) {
        let d = position - target;
        self.sun = Sun {
            direction: d * (1.0 / d.length()),
            target,
            extent,
        };
    }

    pub(crate) fn furniture(
        &mut self,
        kind: FurnitureKind,
        position: Vec3,
        facing: f64,
        size: Vec3,
    ) {
        self.furniture.push(Furniture {
            kind,
            position,
            facing,
            size,
        });
    }

    /// A floor lamp at `position`, turned by `facing`, with its light under the shade.
    pub(crate) fn floor_lamp(&mut self, position: Vec3, facing: f64) {
        self.furniture(
            FurnitureKind::FloorLamp,
            position,
            facing,
            Vec3::new(0.62, 1.55, 0.38),
        );
        // The shade hangs 0.42 m out along the local x of the lamp.
        let r = facing_right(facing);
        self.lamps.push(Lamp {
            kind: LampKind::Floor,
            position: position + r * 0.42 + Vec3::new(0.0, 1.36, 0.0),
            ceiling: None,
        });
    }

    /// A reading table at (`cx`, `cz`) on a floor at `y`, `length` long, along x or z.
    /// Returns its floor rectangle with the seats.
    pub(crate) fn reading_table(
        &mut self,
        cx: f64,
        cz: f64,
        y: f64,
        length: f64,
        along_x: bool,
        seats: Seats,
    ) -> [f64; 4] {
        let half = 1.04;
        let chairs = (length / 0.75).floor().max(2.0) as usize;
        self.furniture(
            FurnitureKind::ReadingTable {
                seats,
                chairs_per_side: if seats == Seats::Chairs { chairs } else { 0 },
            },
            Vec3::new(cx, y, cz),
            if along_x {
                std::f64::consts::FRAC_PI_2
            } else {
                0.0
            },
            Vec3::new(2.0 * half, 0.76, length),
        );
        let n = (length / 1.1).round().max(2.0) as usize;
        for k in 0..n {
            let v = -length / 2.0 + length * (k as f64 + 0.5) / n as f64;
            // The foot of the lamp stands on the top of the table.
            let p = if along_x {
                Vec3::new(cx + v, y + 0.76, cz)
            } else {
                Vec3::new(cx, y + 0.76, cz + v)
            };
            self.lamps.push(Lamp {
                kind: LampKind::Table,
                position: p + Vec3::new(0.0, 0.33, 0.0),
                ceiling: None,
            });
        }
        let l = length / 2.0;
        if along_x {
            [cx - l - 0.02, cz - half, cx + l + 0.02, cz + half]
        } else {
            [cx - half, cz - l - 0.02, cx + half, cz + l + 0.02]
        }
    }

    pub(crate) fn pendant(&mut self, x: f64, z: f64, ceiling: f64, shade: f64) {
        self.lamps.push(Lamp {
            kind: LampKind::Pendant,
            position: Vec3::new(x, shade, z),
            ceiling: Some(ceiling),
        });
    }
}

#[cfg(test)]
#[path = "scene_tests.rs"]
mod tests;
